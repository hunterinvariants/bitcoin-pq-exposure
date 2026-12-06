//! Migration targets, the cost model and the plan (spec sections 9 to 11).
//!
//! A plan needs two things the exposure scan does not: a [`Registry`] of
//! targets and a [`Feerate`]. Sizes follow the cost model of section 10:
//! every input is described by a [`Template`] of the items it puts on chain,
//! signatures are counted at the largest size a standard signature can have,
//! and the result is the virtual size of the transaction. A plan never
//! creates keys and never signs. It says what moving each key group costs
//! and in which order to move them.
//!
//! The parts, each in its own module: the registry, the feerate, the input
//! templates, the sweep transactions with their fees, and the planner, which
//! applies the rules of section 11. Everything is used through this module.

mod feerate;
mod planner;
mod registry;
mod sweep;
mod template;

pub use feerate::Feerate;
pub use planner::{plan, Action, GroupPlan, MigrationOption, PlanEntry, PlanGroup, PlanUtxo, Planning};
pub use registry::{CostBasis, Keys, Registry, RegistryEntry, Scenario, TargetStatus};
pub use sweep::{
    batch_sizes, dust_threshold, sweep_cost, transaction_weight, vbytes, SweepCost, DUST_RELAY_SAT_PER_KVB,
    MAX_STANDARD_TX_WEIGHT,
};
pub use template::{
    compact_size, push_bytes, InputKind, InputWeight, Item, Template, COMPRESSED_KEY_BYTES, ECDSA_SIGNATURE_BYTES,
    SCHNORR_SIGNATURE_BYTES,
};
