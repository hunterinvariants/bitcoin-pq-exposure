//! Classifies Bitcoin outputs by how far their public keys are exposed to an
//! attacker with a quantum computer, following `spec/exposure-taxonomy.md`.

pub mod script;
pub mod taxonomy;
