//! The key groups, by class, each with the transactions that prove its
//! class, its plan and its unspent outputs.

use super::format::{btc, capitalized, count, grouped, script_label};
use super::meaning::{class_meaning, outcome};
use super::{CLASSES, OUTPOINTS_SHOWN};
use crate::plan::MigrationOption;
use crate::scan::{Evidence, EvidenceKind, KeyGroup, OutputEntry, Report};
use crate::taxonomy::ExposureClass;
use std::collections::BTreeMap;
use std::fmt::Write;

pub(super) fn write_groups(out: &mut String, report: &Report) -> std::fmt::Result {
    if report.key_groups.is_empty() {
        return Ok(());
    }
    let mut outputs: BTreeMap<&str, Vec<&OutputEntry>> = BTreeMap::new();
    for o in &report.outputs {
        outputs.entry(o.key_group.as_str()).or_default().push(o);
    }
    writeln!(out, "## Key groups\n")?;
    writeln!(
        out,
        "All scripts of one key are one key group: a reveal of the key exposes every output in it. \
         Within each class the groups are ordered by value.\n"
    )?;
    for class in CLASSES {
        let mut groups: Vec<&KeyGroup> = report.key_groups.iter().filter(|g| g.exposure.class == class).collect();
        if groups.is_empty() {
            continue;
        }
        groups.sort_by(|a, b| b.value_sat.cmp(&a.value_sat).then_with(|| a.id.cmp(&b.id)));
        let value: u64 = groups.iter().map(|g| g.value_sat).sum();
        let outside: u64 = groups.iter().filter_map(|g| g.outside_scan_set.as_ref()).map(|o| o.value_sat).sum();
        writeln!(out, "### `{}`: {}\n", class.as_str(), class_meaning(class))?;
        let scenarios = groups[0].scenarios;
        let outside = if outside > 0 { format!(", and {} outside the scan set", btc(outside)) } else { String::new() };
        writeln!(
            out,
            "{}, {}{outside}. Long-exposure attack: {}. Short-exposure attack: {}.\n",
            count(groups.len(), "key group"),
            btc(value),
            outcome(scenarios.long_exposure),
            outcome(scenarios.short_exposure)
        )?;
        for (n, g) in groups.iter().enumerate() {
            write_group(out, n + 1, g, outputs.get(g.id.as_str()).map_or(&[][..], |v| v.as_slice()))?;
        }
        writeln!(out)?;
    }
    Ok(())
}

fn write_group(out: &mut String, n: usize, g: &KeyGroup, outputs: &[&OutputEntry]) -> std::fmt::Result {
    let scripts: Vec<String> = g.scripts.iter().map(|s| script_label(s)).collect();
    writeln!(out, "{n}. {}: **{}** in {}", scripts.join(", "), btc(g.value_sat), count(g.utxos, "unspent output"))?;
    let mut about = format!("key group `{}`", g.id);
    for account in &g.accounts {
        let _ = write!(about, ", account `{account}`");
    }
    writeln!(out, "   - {}", capitalized(&about))?;
    if let Some(outside) = &g.outside_scan_set {
        let scripts: Vec<String> = outside.scripts.iter().map(|s| script_label(s)).collect();
        writeln!(
            out,
            "   - Outside the scan set: {}: **{}** in {}",
            scripts.join(", "),
            btc(outside.value_sat),
            count(outside.utxos, "unspent output")
        )?;
    }
    write_exposure(out, g)?;
    write_plan_entry(out, g)?;
    let (outside, inside): (Vec<&OutputEntry>, Vec<&OutputEntry>) = outputs.iter().partition(|o| o.outside_scan_set);
    write_outputs(out, "Unspent outputs", &inside)?;
    write_outputs(out, "Unspent outputs outside the scan set", &outside)
}

/// Reasons, evidence, flags and the keys needed.
fn write_exposure(out: &mut String, g: &KeyGroup) -> std::fmt::Result {
    let reasons: Vec<String> = g.exposure.reasons.iter().map(|r| format!("`{r}`")).collect();
    writeln!(out, "   - Reasons: {}", reasons.join(", "))?;
    for e in &g.exposure.evidence {
        writeln!(out, "   - Evidence for `{}`: {}", e.reason, evidence(e))?;
    }
    if let Some(height) = g.exposure.exposed_since_height {
        writeln!(out, "   - Exposed since block {height}")?;
    }
    if !g.flags.is_empty() {
        let flags: Vec<String> = g.flags.iter().map(|f| format!("`{f}`")).collect();
        writeln!(out, "   - Flags: {}", flags.join(", "))?;
    }
    // An unspendable script's pushes are not keys, whatever its shape.
    let has_keys = g.exposure.class != ExposureClass::NotApplicable;
    if let Some(a) = g.attributes.filter(|a| a.keys_total > 1 && has_keys) {
        writeln!(out, "   - Keys: {} of {} needed to spend", a.keys_required, a.keys_total)?;
    }
    Ok(())
}

/// The group's plan and its options, where there is a plan.
fn write_plan_entry(out: &mut String, g: &KeyGroup) -> std::fmt::Result {
    if let Some(entry) = &g.plan {
        let mut line = format!("   - Plan: `{}`", entry.action.as_str());
        if let Some(rank) = entry.rank {
            let _ = write!(line, ", rank {rank}");
        }
        if let Some(target) = &entry.target {
            let _ = write!(line, ", to `{target}`");
        }
        let codes: Vec<String> = entry.codes.iter().map(|c| format!("`{c}`")).collect();
        writeln!(out, "{line} ({})", codes.join(", "))?;
    }
    if !g.options.is_empty() {
        let options: Vec<String> = g.options.iter().map(option).collect();
        writeln!(out, "   - Options: {}", options.join("; "))?;
    }
    Ok(())
}

/// The first [`OUTPOINTS_SHOWN`] unspent outputs.
fn write_outputs(out: &mut String, label: &str, outputs: &[&OutputEntry]) -> std::fmt::Result {
    if outputs.is_empty() {
        return Ok(());
    }
    let shown: Vec<String> =
        outputs.iter().take(OUTPOINTS_SHOWN).map(|o| format!("`{}` ({})", o.outpoint, btc(o.value_sat))).collect();
    write!(out, "   - {label}: {}", shown.join(", "))?;
    if outputs.len() > OUTPOINTS_SHOWN {
        write!(out, ", and {} more in the JSON report", outputs.len() - OUTPOINTS_SHOWN)?;
    }
    writeln!(out)
}

fn option(o: &MigrationOption) -> String {
    let (status, basis) = (o.status.as_str(), o.cost_basis.as_str());
    match (o.transactions, o.est_vbytes, o.fee_sat) {
        (Some(t), Some(v), Some(f)) => format!(
            "`{}` ({status}, {basis}): {}, {} vB, {} sat",
            o.target,
            count(t, "transaction"),
            grouped(v),
            grouped(f)
        ),
        _ => format!("`{}` ({status}, {basis}): no size", o.target),
    }
}

fn evidence(e: &Evidence) -> String {
    let place = match e.kind {
        EvidenceKind::Input => format!("input {} of transaction `{}`", e.vin.unwrap_or_default(), e.txid),
        EvidenceKind::Output => format!("output {} of transaction `{}`", e.vout.unwrap_or_default(), e.txid),
    };
    match &e.sibling_script {
        Some(sibling) => format!("{place} in block {}, which spent {}", e.height, script_label(sibling)),
        None => format!("{place} in block {}", e.height),
    }
}
