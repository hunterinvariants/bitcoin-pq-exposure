//! Unsigned transactions for the plan (spec section 13).
//!
//! [`build`] turns the `sweep` groups of a plan into PSBTs (BIP-174). Each
//! group moves in transactions of its own to fresh scripts of the holder's
//! watch-only descriptors. The build sees no private key and signs nothing:
//! the holder checks and signs each PSBT on the signer that holds the keys.
//!
//! The parts, each in its own module: `destination` reads the descriptors
//! and finds fresh indexes (rule T3), `group` picks the target and splits a
//! group into transactions with their fees (rules T1, T2 and T5), `psbt`
//! writes one transaction and reads its fee back (rules T4 to T6), and
//! `batch` holds the document that lists them.
//!
//! ```
//! use pq_exposure::build::Destination;
//!
//! let to = Destination::parse("wpkh([73c5da0a/84h/0h/0h]xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V/0/*)").unwrap();
//! assert_eq!(to.target(), "p2wpkh_fresh");
//! // one address on its own is never a destination
//! assert!(Destination::parse("bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu").is_err());
//! ```

mod batch;
mod destination;
mod group;
mod psbt;

pub use batch::{Batch, BatchParameters, BuildCode, BuiltInput, BuiltTransaction, DestinationUse, NotBuilt, Paid};
pub use destination::{Destination, MAX_SKIPPED};

use crate::plan::{Action, Planning, RegistryEntry, TargetStatus};
use crate::scan::{Coin, Report, ScanData, SPEC_VERSION};
use crate::source::{ChainSource, SourceError, TransactionSource};
use destination::Fresh;
use std::collections::BTreeSet;
use std::fmt;

/// What a build is asked.
#[derive(Debug, Clone)]
pub struct BuildRequest {
    /// The registry and the feerate the plan was made with.
    pub planning: Planning,
    /// At most one for each target.
    pub destinations: Vec<Destination>,
    /// The first index tried in every destination.
    pub first_index: u32,
    /// The most one transaction may pay in fees, in sat (rule T5).
    pub max_fee_sat: u64,
}

/// A key group whose plan action is `sweep`, with its unspent outputs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SweepGroup {
    /// The key group's id.
    pub id: String,
    /// Its rank in the plan (rule P3).
    pub rank: usize,
    /// The default target the plan chose.
    pub target: String,
    /// From the group's attributes. `Some(1)` lets single-key targets in.
    pub keys_total: Option<u8>,
    /// Its unspent outputs.
    pub coins: Vec<Coin>,
}

/// Why no batch was written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuildError {
    /// A destination, or the request, cannot be used.
    Request(String),
    /// The chain source failed.
    Source(SourceError),
    /// What the backend returned does not match the scan, or a PSBT does
    /// not pay the fee it was built with.
    Mismatch(String),
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Request(e) => f.write_str(e),
            Self::Source(e) => write!(f, "{e}"),
            Self::Mismatch(e) => write!(f, "refusing to build: {e}"),
        }
    }
}

impl std::error::Error for BuildError {}

impl From<SourceError> for BuildError {
    fn from(e: SourceError) -> Self {
        Self::Source(e)
    }
}

/// The groups of a report that the plan sweeps, in rank order, with their
/// unspent outputs from the same scan.
pub fn sweeps(report: &Report, data: &ScanData) -> Vec<SweepGroup> {
    let mut sweeps: Vec<SweepGroup> = report
        .key_groups
        .iter()
        .filter_map(|group| {
            let plan = group.plan.as_ref().filter(|p| p.action == Action::Sweep)?;
            Some(SweepGroup {
                id: group.id.clone(),
                rank: plan.rank?,
                target: plan.target.clone()?,
                keys_total: group.attributes.map(|a| a.keys_total),
                coins: data.coins.get(&group.id).cloned().unwrap_or_default(),
            })
        })
        .collect();
    sweeps.sort_by(|a, b| (a.rank, &a.id).cmp(&(b.rank, &b.id)));
    sweeps
}

/// Writes the transactions of every sweep group it can, in rank order.
///
/// `data` gives the scan set and the keys the scan saw, which no destination
/// may use (rule T3). `chain` is asked whether a destination has appeared on
/// chain, and `transactions` for every transaction that is spent. A group
/// that cannot be built is listed with its code; an error stops the build.
pub fn build(
    sweeps: &[SweepGroup],
    data: &ScanData,
    request: &BuildRequest,
    chain: &dyn ChainSource,
    transactions: &dyn TransactionSource,
) -> Result<Batch, BuildError> {
    let targets = request.targets()?;
    let as_of = chain.as_of().clone();
    let mut fresh: Vec<Fresh> = request.destinations.iter().map(|d| Fresh::new(d, request.first_index)).collect();
    let mut ordered: Vec<&SweepGroup> = sweeps.iter().collect();
    ordered.sort_by(|a, b| (a.rank, &a.id).cmp(&(b.rank, &b.id)));

    let mut built = Vec::new();
    let mut not_built = Vec::new();
    for group in ordered {
        if group.coins.is_empty() {
            return Err(BuildError::Request(format!("{} is swept but has no unspent output", group.id)));
        }
        let planned = match group::plan(group, request, &targets) {
            Ok(planned) => planned,
            Err(code) => {
                not_built.push(NotBuilt { key_group: group.id.clone(), rank: group.rank, code });
                continue;
            }
        };
        let of = planned.transactions.len();
        for (number, tx) in planned.transactions.iter().enumerate() {
            let destination = fresh[planned.destination].take(chain, data)?;
            let psbt = psbt::unsigned(&tx.coins, &destination, tx.value_sat, as_of.height, transactions)?;
            let fee = psbt::fee_sat(&psbt);
            if fee != Some(tx.fee_sat) || tx.fee_sat > request.max_fee_sat {
                return Err(BuildError::Mismatch(format!(
                    "the PSBT for {} pays {fee:?} sat in fees, not {}",
                    group.id, tx.fee_sat
                )));
            }
            built.push(BuiltTransaction {
                key_group: group.id.clone(),
                rank: group.rank,
                number: number + 1,
                of,
                target: targets[planned.destination].id.clone(),
                inputs: tx.coins.iter().map(BuiltInput::from_coin).collect(),
                destination: Paid {
                    account: request.destinations[planned.destination].account().to_string(),
                    index: destination.index,
                    script_pubkey: hex::encode(&destination.script_pubkey),
                },
                est_vbytes: tx.vbytes,
                fee_sat: tx.fee_sat,
                value_sat: tx.value_sat,
                unsigned_txid: psbt.unsigned_tx.compute_txid().to_string(),
                psbt: psbt.serialize(),
            });
        }
    }

    Ok(Batch {
        spec_version: SPEC_VERSION,
        registry_version: request.planning.registry.registry_version.clone(),
        as_of,
        parameters: BatchParameters { feerate_sat_vb: request.planning.feerate, max_fee_sat: request.max_fee_sat },
        destinations: fresh.into_iter().map(Fresh::into_use).collect(),
        transactions: built,
        not_built,
    })
}

impl BuildRequest {
    /// The registry entry of each destination, in the same order. A target
    /// takes one destination, and the destination's script has the size the
    /// registry gives.
    fn targets(&self) -> Result<Vec<&RegistryEntry>, BuildError> {
        let registry = &self.planning.registry;
        let mut seen = BTreeSet::new();
        let mut targets = Vec::new();
        for d in &self.destinations {
            let id = d.target();
            if !seen.insert(id) {
                return Err(BuildError::Request(format!("more than one destination for {id}")));
            }
            let entry = registry.entries.iter().find(|e| e.id == id).ok_or_else(|| {
                BuildError::Request(format!("registry {} has no target {id}", registry.registry_version))
            })?;
            if entry.status != TargetStatus::Standard || entry.output_script_bytes != Some(d.script_bytes()) {
                return Err(BuildError::Request(format!(
                    "registry {} does not list {id} as a standard target of {} bytes",
                    registry.registry_version,
                    d.script_bytes()
                )));
            }
            targets.push(entry);
        }
        Ok(targets)
    }
}
