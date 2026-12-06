//! Classifies Bitcoin outputs by how far their public keys are exposed to an
//! attacker with a quantum computer, following `spec/exposure-taxonomy.md`.
//!
//! The crate implements detection level 1 of that spec. Chain data reaches it
//! through [`source::ChainSource`]. [`source::MemorySource`] holds data it is
//! given. Network code is compiled only with the `esplora` feature, which
//! reads a server you name. Addresses and raw scripts are parsed by [`input`].
//! Output descriptors and extended public keys are read by the `wallet`
//! module, compiled with the `descriptors` feature. It derives scripts
//! locally; a chain source never sees a descriptor or a key. [`render`]
//! writes a report as Markdown.
//!
//! ```
//! use pq_exposure::source::{AsOf, MemorySource};
//! use pq_exposure::{scan, ScanRequest};
//!
//! let source = MemorySource::new(AsOf { height: 978700, block_hash: String::new() });
//! // a P2TR scriptPubKey: the output key is in the script, so it is exposed at rest
//! let p2tr = hex::decode("5120a37c3903c8d0db6512e2b40b0dffa05e5a3ab73603ce8c9c4b7771e5412328f9").unwrap();
//! let report = scan(&ScanRequest { scripts: vec![p2tr], ..Default::default() }, &source).unwrap();
//! assert_eq!(report.key_groups[0].exposure.class.as_str(), "at_rest_by_type");
//! ```
//!
//! Not implemented: `MEMPOOL_REVEAL` (confirmed history only), `BARE_OTHER_KEY`
//! (such scripts are reported as `unknown`, which is never shown as safe),
//! migration options and the plan.

#![forbid(unsafe_code)]

#[cfg(feature = "esplora")]
pub mod esplora;
pub mod input;
pub mod render;
pub mod reveal;
pub mod script;
pub mod source;
pub mod taxonomy;
#[cfg(feature = "descriptors")]
pub mod wallet;

mod scan;

pub use scan::{
    account_id, scan, Account, AccountEcho, AccountScript, Attributes, Backend, ClassTotals, Declaration,
    DeclarationEcho, Evidence, EvidenceKind, Exposure, KeyGroup, OutputEntry, Report, ScanError, ScanRequest,
    Summary, Target, DETECTION_LEVEL, SCENARIO_SET, SPEC_VERSION,
};
