//! What one input puts on chain (section 10, table of inputs), and its size.

use crate::script::{parse_script, ParsedScript};
use serde::{Deserialize, Serialize};

/// An ECDSA signature with its sighash byte, at the largest size a standard
/// signature can have: DER with a 33-byte r and a low 32-byte s, plus one.
pub const ECDSA_SIGNATURE_BYTES: usize = 72;
/// A BIP-340 signature with the default sighash, which adds no byte.
pub const SCHNORR_SIGNATURE_BYTES: usize = 64;
/// What a P2WPKH key is taken to be when it has not been seen: an
/// uncompressed key cannot be spent from a version 0 witness under standard
/// policy.
pub const COMPRESSED_KEY_BYTES: usize = 33;

/// One item an input puts on chain: a push in the scriptSig or an element of
/// the witness.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    /// An ECDSA signature: [`ECDSA_SIGNATURE_BYTES`].
    EcdsaSignature,
    /// A Schnorr signature: [`SCHNORR_SIGNATURE_BYTES`].
    SchnorrSignature,
    /// Bytes whose length is known: a key, a script, or the empty item that
    /// OP_CHECKMULTISIG takes.
    Bytes(usize),
}

/// The items of one input (section 10, table of inputs).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Template {
    /// The pushes of the scriptSig, in order.
    pub script_sig: Vec<Item>,
    /// The elements of the witness, in order.
    pub witness: Vec<Item>,
}

/// What one input adds to a transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputWeight {
    /// Bytes outside the witness: outpoint, scriptSig with its length, sequence.
    pub base_bytes: u64,
    /// The witness with its item count, or `None` for an input without one.
    pub witness_bytes: Option<u64>,
}

impl InputWeight {
    /// Weight units, counted as in a transaction with a witness for this
    /// input only: `4 × base + witness`.
    pub fn weight(self) -> u64 {
        4 * self.base_bytes + self.witness_bytes.unwrap_or(0)
    }
}

impl Template {
    /// The input with every signature at its largest standard size.
    pub fn weight(&self) -> InputWeight {
        self.weight_with(|item| match item {
            Item::EcdsaSignature => ECDSA_SIGNATURE_BYTES,
            Item::SchnorrSignature => SCHNORR_SIGNATURE_BYTES,
            Item::Bytes(n) => n,
        })
    }

    /// The input with each item as long as `length` says, scriptSig items
    /// first. This is how a template is checked against a real input.
    pub fn weight_with(&self, mut length: impl FnMut(Item) -> usize) -> InputWeight {
        let script_sig: usize = self.script_sig.iter().map(|&item| push_bytes(length(item))).sum();
        let base = 32 + 4 + compact_size(script_sig) + script_sig + 4;
        let witness = (!self.witness.is_empty()).then(|| {
            let items: usize = self
                .witness
                .iter()
                .map(|&item| {
                    let n = length(item);
                    compact_size(n) + n
                })
                .sum();
            (compact_size(self.witness.len()) + items) as u64
        });
        InputWeight { base_bytes: base as u64, witness_bytes: witness }
    }
}

/// Bytes a minimal push of `n` bytes takes in a script.
pub fn push_bytes(n: usize) -> usize {
    match n {
        0 => 1,
        1..=75 => 1 + n,
        76..=255 => 2 + n,
        256..=65_535 => 3 + n,
        _ => 5 + n,
    }
}

/// Bytes of a CompactSize integer.
pub fn compact_size(n: usize) -> usize {
    match n {
        0..=252 => 1,
        253..=0xffff => 3,
        0x1_0000..=0xffff_ffff => 5,
        _ => 9,
    }
}

/// What an input spends, with what its size depends on. In JSON it is
/// written as in the plan vectors: `{"kind": "p2wpkh", "key_bytes": 33}`,
/// with scripts in hex.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum InputKind {
    /// P2PK: one signature, no key.
    P2pk,
    /// P2PKH: a signature and the key.
    P2pkh {
        /// The size of the key, 33 or 65.
        key_bytes: usize,
    },
    /// P2WPKH: a signature and the key, in the witness.
    P2wpkh {
        /// The size of the key, 33 under standard policy.
        key_bytes: usize,
    },
    /// P2SH-P2WPKH: the redeem script in the scriptSig, a signature and the
    /// key in the witness.
    P2shP2wpkh {
        /// The size of the key, 33 under standard policy.
        key_bytes: usize,
    },
    /// Legacy P2SH with this redeem script.
    P2sh {
        /// The redeem script.
        #[serde(with = "hex_bytes")]
        redeem_script: Vec<u8>,
    },
    /// P2SH-P2WSH with this witness script.
    P2shP2wsh {
        /// The witness script.
        #[serde(with = "hex_bytes")]
        witness_script: Vec<u8>,
    },
    /// P2WSH with this witness script.
    P2wsh {
        /// The witness script.
        #[serde(with = "hex_bytes")]
        witness_script: Vec<u8>,
    },
    /// P2TR spent by its key path.
    P2trKeyPath,
    /// Bare multisig: the empty item and this many signatures.
    BareMultisig {
        /// The number of signatures a spend needs.
        required: u8,
    },
}

impl InputKind {
    /// `None` where the cost model cannot say what satisfies the script:
    /// a redeem or witness script that is neither a single key under
    /// OP_CHECKSIG nor a multisig.
    pub fn template(&self) -> Option<Template> {
        use Item::*;
        let (script_sig, witness) = match self {
            Self::P2pk => (vec![EcdsaSignature], vec![]),
            Self::P2pkh { key_bytes } => (vec![EcdsaSignature, Bytes(*key_bytes)], vec![]),
            Self::P2wpkh { key_bytes } => (vec![], vec![EcdsaSignature, Bytes(*key_bytes)]),
            Self::P2shP2wpkh { key_bytes } => (vec![Bytes(22)], vec![EcdsaSignature, Bytes(*key_bytes)]),
            Self::P2sh { redeem_script } => {
                let mut items = satisfaction(redeem_script)?;
                items.push(Bytes(redeem_script.len()));
                (items, vec![])
            }
            Self::P2shP2wsh { witness_script } => {
                let mut items = satisfaction(witness_script)?;
                items.push(Bytes(witness_script.len()));
                (vec![Bytes(34)], items)
            }
            Self::P2wsh { witness_script } => {
                let mut items = satisfaction(witness_script)?;
                items.push(Bytes(witness_script.len()));
                (vec![], items)
            }
            Self::P2trKeyPath => (vec![], vec![SchnorrSignature]),
            Self::BareMultisig { required } => {
                let mut items = vec![Bytes(0)];
                items.extend(std::iter::repeat_n(EcdsaSignature, usize::from(*required)));
                (items, vec![])
            }
        };
        Some(Template { script_sig, witness })
    }
}

/// Bytes as a hex string.
mod hex_bytes {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(bytes: &[u8], s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&hex::encode(bytes))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
        hex::decode(String::deserialize(d)?).map_err(serde::de::Error::custom)
    }
}

/// The items that satisfy a redeem or witness script, before the script.
fn satisfaction(script: &[u8]) -> Option<Vec<Item>> {
    match parse_script(script) {
        ParsedScript::P2pk { .. } => Some(vec![Item::EcdsaSignature]),
        ParsedScript::BareMultisig { m, keys } if m >= 1 && usize::from(m) <= keys.len() => {
            // OP_CHECKMULTISIG takes one item more than it needs
            let mut items = vec![Item::Bytes(0)];
            items.extend(std::iter::repeat_n(Item::EcdsaSignature, usize::from(m)));
            Some(items)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pushes_and_counts_grow_at_their_limits() {
        assert_eq!([0, 1, 75, 76, 255, 256, 520].map(push_bytes), [1, 2, 76, 78, 257, 259, 523]);
        assert_eq!([0, 252, 253, 65_535, 65_536].map(compact_size), [1, 1, 3, 3, 5]);
    }

    #[test]
    fn input_kinds_are_written_as_in_the_plan_vectors() {
        let kinds = [
            (InputKind::P2pk, r#"{"kind":"p2pk"}"#),
            (InputKind::P2shP2wpkh { key_bytes: 33 }, r#"{"kind":"p2sh_p2wpkh","key_bytes":33}"#),
            (InputKind::P2wsh { witness_script: vec![0x51] }, r#"{"kind":"p2wsh","witness_script":"51"}"#),
            (InputKind::P2trKeyPath, r#"{"kind":"p2tr_key_path"}"#),
            (InputKind::BareMultisig { required: 1 }, r#"{"kind":"bare_multisig","required":1}"#),
        ];
        for (kind, json) in kinds {
            assert_eq!(serde_json::to_string(&kind).unwrap(), json);
            assert_eq!(serde_json::from_str::<InputKind>(json).unwrap(), kind);
        }
    }

    #[test]
    fn scripts_without_a_known_satisfaction_have_no_template() {
        let p2pkh_inside = hex::decode("76a914751e76e8199196d454941c45d1b3a323f1433bd688ac").unwrap();
        assert_eq!(InputKind::P2sh { redeem_script: p2pkh_inside }.template(), None);
        let one_of_two = [&[0x51, 0x21][..], &[2; 33], &[0x21], &[3; 33], &[0x52, 0xae]].concat();
        let t = InputKind::P2wsh { witness_script: one_of_two }.template().unwrap();
        assert_eq!(t.witness, vec![Item::Bytes(0), Item::EcdsaSignature, Item::Bytes(71)]);
    }
}
