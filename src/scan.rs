//! The level 1 scan: scripts in, key groups with exposure out.
//!
//! [`scan`] runs in phases, each in its own module:
//!
//! 1. `request` checks what was asked, and `set` reads the history of every
//!    script up to the as-of block (`chain`).
//! 2. `entry` notes what the user's descriptors and each script's own spends
//!    reveal.
//! 3. `set` links the sibling scripts of each key hash (rule G2), and
//!    `sightings` links the scripts every seen key can lock (rule G3) and
//!    records where it was seen.
//! 4. `classify` gives each key group its class, reasons, evidence and flags.
//! 5. `planning` adds the options and the plan when the request carries a
//!    [`Planning`](crate::plan::Planning), and `summary` adds the totals.
//!
//! The report types are in `report`. [`scan_with_data`] also returns what a
//! build of unsigned transactions needs beyond the report.

mod chain;
mod classify;
mod entry;
mod planning;
mod report;
mod request;
mod set;
mod sightings;
mod summary;

#[cfg(feature = "descriptors")]
pub(crate) use chain::{history_as_of, on_chain};
pub use planning::{Coin, ScanData};
pub use report::{
    AccountEcho, ActionTotals, Attributes, Backend, ClassTotals, DeclarationEcho, Evidence, EvidenceKind, Exposure,
    KeyGroup, OutputEntry, OutsideScanSet, Parameters, Report, Summary, DETECTION_LEVEL, SCENARIO_SET, SPEC_VERSION,
};
pub use request::{account_id, Account, AccountScript, Declaration, ScanError, ScanRequest, Target};

use crate::source::ChainSource;
use set::ScanSet;

/// Classifies the scan set against the chain state of `source`.
///
/// The result is deterministic: it does not depend on the order of the
/// request's scripts or declarations.
pub fn scan(request: &ScanRequest, source: &dyn ChainSource) -> Result<Report, ScanError> {
    scan_with_data(request, source).map(|(report, _)| report)
}

/// [`scan`], and what the scan knows beyond the report: the unspent outputs
/// of each key group with what spending them takes, the scan set, and the
/// keys seen.
pub fn scan_with_data(request: &ScanRequest, source: &dyn ChainSource) -> Result<(Report, ScanData), ScanError> {
    let as_of = source.as_of().clone();
    let mut data = ScanData { scripts: request.scan_set(), ..Default::default() };
    let mut set = ScanSet::read(request, source)?;
    set.apply_accounts(&request.accounts)?;
    set.note_own_spends();
    set.link_siblings(source)?;

    let histories = set.histories();
    let sightings = sightings::collect(&histories, &request.accounts);
    sightings::link_keys(&mut set, &sightings);
    let key_bytes = sightings::key_lengths(&sightings, &histories, &request.accounts);
    data.keys = sightings::keys_seen(&sightings);
    set.apply_declarations(&request.declarations);

    let mut key_groups = Vec::new();
    let mut plan_groups = Vec::new();
    let mut outputs = Vec::new();
    for members in set.key_groups() {
        let group = classify::key_group(&members);
        outputs.extend(classify::outputs(&members, &group.id));
        let coins = planning::coins(&members.entries, &key_bytes);
        if request.plan.is_some() {
            plan_groups.push(planning::plan_group(&group, &coins));
        }
        data.coins.insert(group.id.clone(), coins);
        key_groups.push(group);
    }
    if let Some(plan) = &request.plan {
        planning::apply(&mut key_groups, &plan_groups, plan);
    }
    key_groups.sort_by(|a, b| a.id.cmp(&b.id));
    outputs.sort_by(|a, b| a.outpoint.cmp(&b.outpoint));

    let report = Report {
        spec_version: SPEC_VERSION,
        scenario_set: SCENARIO_SET,
        registry_version: request.plan.as_ref().map(|p| p.registry.registry_version.clone()),
        as_of,
        backend: Backend { kind: source.kind(), detection_level: DETECTION_LEVEL },
        parameters: request.plan.as_ref().map(|p| Parameters { feerate_sat_vb: p.feerate }),
        accounts: report::echo_accounts(&request.accounts),
        declarations: report::echo_declarations(&request.declarations),
        outputs,
        summary: summary::summarize(&key_groups),
        key_groups,
    };
    Ok((report, data))
}
