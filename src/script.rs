//! scriptPubKey parsing, key validity and the script forms a key can lock.
//!
//! Nothing in this module looks at chain data. What follows from a script
//! alone is its type and, for some types, one reason code. A hashed script
//! gets no reason here: whether its key was revealed is a question for the
//! history (rules C2 and C4).

use crate::taxonomy::Reason;
use bitcoin::hashes::{hash160 as h160, sha256 as s256, Hash};
use bitcoin::secp256k1::{PublicKey, XOnlyPublicKey};

/// RIPEMD-160 of SHA-256, the hash of P2PKH, P2WPKH and P2SH.
pub fn hash160(data: &[u8]) -> [u8; 20] {
    h160::Hash::hash(data).to_byte_array()
}

/// SHA-256, the hash of P2WSH.
pub fn sha256(data: &[u8]) -> [u8; 32] {
    s256::Hash::hash(data).to_byte_array()
}

/// A scriptPubKey with the data the classifier needs from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParsedScript {
    /// `<key> OP_CHECKSIG`. The key has the form of a key; it may still be invalid.
    P2pk {
        /// The key, 33 or 65 bytes.
        key: Vec<u8>,
    },
    /// `OP_DUP OP_HASH160 <key_hash> OP_EQUALVERIFY OP_CHECKSIG`.
    P2pkh {
        /// The hash160 of the key.
        key_hash: [u8; 20],
    },
    /// `OP_HASH160 <script_hash> OP_EQUAL`.
    P2sh {
        /// The hash160 of the redeem script.
        script_hash: [u8; 20],
    },
    /// Witness version 0 with a 20-byte program.
    P2wpkh {
        /// The hash160 of the key.
        key_hash: [u8; 20],
    },
    /// Witness version 0 with a 32-byte program.
    P2wsh {
        /// The SHA-256 of the witness script.
        program: [u8; 32],
    },
    /// Witness version 1 with a 32-byte program (BIP-341).
    P2tr {
        /// The x-only output key, valid or not.
        output_key: [u8; 32],
    },
    /// `m <push>… n OP_CHECKMULTISIG` with 33- or 65-byte pushes, valid or not.
    BareMultisig {
        /// The number of signatures a spend needs.
        m: u8,
        /// The pushes, in script order.
        keys: Vec<Vec<u8>>,
    },
    /// Any other script with a valid key under a signature check: the keys
    /// that `checked_keys` finds, each byte string once, in script order.
    BareOtherKey {
        /// The keys, in script order.
        keys: Vec<Vec<u8>>,
    },
    /// `OP_RETURN` and anything after it: unspendable.
    OpReturn,
    /// Pay-to-anchor.
    P2a,
    /// Witness version 0 with a program that is neither 20 nor 32 bytes (BIP-141: always fails).
    WitnessInvalid,
    /// A witness program this crate does not know: version 2 and up, or
    /// version 1 with a program that is neither 32 bytes nor pay-to-anchor.
    WitnessUnknown {
        /// The witness version.
        version: u8,
    },
    /// Anything else.
    Nonstandard,
}

/// One script operation: the opcode and, for pushes, the pushed bytes.
pub(crate) type Op<'a> = (u8, Option<&'a [u8]>);

/// `None` if a push runs past the end of the script.
pub(crate) fn script_ops(script: &[u8]) -> Option<Vec<Op<'_>>> {
    let mut ops = Vec::new();
    let mut i = 0;
    while i < script.len() {
        let op = script[i];
        i += 1;
        let len = match op {
            0x00 => {
                ops.push((op, Some(&script[i..i])));
                continue;
            }
            0x01..=0x4b => op as usize,
            0x4c..=0x4e => {
                let width = 1 << (op - 0x4c); // 1, 2 or 4 length bytes
                let bytes = script.get(i..i + width)?;
                i += width;
                bytes.iter().rev().fold(0usize, |n, b| (n << 8) | *b as usize)
            }
            _ => {
                ops.push((op, None));
                continue;
            }
        };
        ops.push((op, Some(script.get(i..i.checked_add(len)?)?)));
        i += len;
    }
    Some(ops)
}

/// Length and prefix of a SEC1 public key, hybrid encodings included.
pub fn has_key_form(bytes: &[u8]) -> bool {
    matches!((bytes.len(), bytes.first()), (33, Some(2 | 3)) | (65, Some(4 | 6 | 7)))
}

/// A valid secp256k1 point in SEC1 encoding. A push of the right length that
/// is not a point is data, not a key (spec section 2).
pub fn parse_key(bytes: &[u8]) -> Option<PublicKey> {
    if has_key_form(bytes) {
        PublicKey::from_slice(bytes).ok()
    } else {
        None
    }
}

fn small_int(op: u8) -> Option<u8> {
    (0x51..=0x60).contains(&op).then(|| op - 0x50)
}

const OP_CHECKSIG: u8 = 0xac;
const OP_CHECKSIGVERIFY: u8 = 0xad;
const OP_CHECKMULTISIG: u8 = 0xae;
const OP_CHECKMULTISIGVERIFY: u8 = 0xaf;

/// The valid keys a script checks a signature against (`BARE_OTHER_KEY`),
/// each byte string once, in script order: a key pushed right before
/// `OP_CHECKSIG` or `OP_CHECKSIGVERIFY`, and the keys among the pushes of
/// `m <push>… n` right before `OP_CHECKMULTISIG` or `OP_CHECKMULTISIGVERIFY`.
pub(crate) fn checked_keys(ops: &[Op<'_>]) -> Vec<Vec<u8>> {
    let mut keys: Vec<Vec<u8>> = Vec::new();
    for (i, &(op, _)) in ops.iter().enumerate() {
        let pushes = match op {
            OP_CHECKSIG | OP_CHECKSIGVERIFY => i.checked_sub(1).map(|start| &ops[start..i]),
            OP_CHECKMULTISIG | OP_CHECKMULTISIGVERIFY => multisig_pushes(&ops[..i]),
            _ => None,
        };
        for &(_, data) in pushes.unwrap_or_default() {
            if let Some(key) = data.filter(|d| parse_key(d).is_some()) {
                if !keys.iter().any(|k| k == key) {
                    keys.push(key.to_vec());
                }
            }
        }
    }
    keys
}

/// The `n` pushes of `m <push>… n` at the end of `ops`, where `m` and `n`
/// are `OP_1` to `OP_16` and `m` is at most `n`.
fn multisig_pushes<'s, 'a>(ops: &'s [Op<'a>]) -> Option<&'s [Op<'a>]> {
    let (&(n_op, _), rest) = ops.split_last()?;
    let n = small_int(n_op)?;
    let start = rest.len().checked_sub(usize::from(n))?;
    let (&(m_op, _), _) = rest[..start].split_last()?;
    let m = small_int(m_op)?;
    let pushes = &rest[start..];
    (m <= n && pushes.iter().all(|(_, data)| data.is_some())).then_some(pushes)
}

/// The type of a scriptPubKey and the data the classifier needs from it.
pub fn parse_script(spk: &[u8]) -> ParsedScript {
    use ParsedScript::*;
    let n = spk.len();
    if n > 0 && spk[0] == 0x6a {
        return OpReturn;
    }
    if n == 25 && spk[..3] == [0x76, 0xa9, 0x14] && spk[23..] == [0x88, 0xac] {
        return P2pkh { key_hash: spk[3..23].try_into().unwrap() };
    }
    if n == 23 && spk[..2] == [0xa9, 0x14] && spk[22] == 0x87 {
        return P2sh { script_hash: spk[2..22].try_into().unwrap() };
    }
    if (n == 35 || n == 67) && spk[0] as usize == n - 2 && spk[n - 1] == 0xac && has_key_form(&spk[1..n - 1]) {
        return P2pk { key: spk[1..n - 1].to_vec() };
    }
    // A witness program is a version opcode followed by exactly one push of
    // 2 to 40 bytes. Without the length check every short script starting
    // with OP_0 or OP_1..OP_16 would be taken for one.
    if (4..=42).contains(&n) && spk[1] as usize == n - 2 && (spk[0] == 0 || small_int(spk[0]).is_some()) {
        let version = small_int(spk[0]).unwrap_or(0);
        let program = &spk[2..];
        return match (version, program.len()) {
            (0, 20) => P2wpkh { key_hash: program.try_into().unwrap() },
            (0, 32) => P2wsh { program: program.try_into().unwrap() },
            (0, _) => WitnessInvalid,
            (1, 32) => P2tr { output_key: program.try_into().unwrap() },
            (1, 2) if program == [0x4e, 0x73] => P2a,
            _ => WitnessUnknown { version },
        };
    }
    if let Some(ops) = script_ops(spk) {
        if ops.len() >= 4 && ops[ops.len() - 1].0 == OP_CHECKMULTISIG {
            let pushes = &ops[1..ops.len() - 2];
            if let (Some(m), Some(total)) = (small_int(ops[0].0), small_int(ops[ops.len() - 2].0)) {
                let keys: Option<Vec<Vec<u8>>> = pushes
                    .iter()
                    .map(|(_, data)| data.filter(|d| d.len() == 33 || d.len() == 65).map(<[u8]>::to_vec))
                    .collect();
                if let Some(keys) = keys.filter(|k| k.len() == total as usize) {
                    return BareMultisig { m, keys };
                }
            }
        }
        let keys = checked_keys(&ops);
        if !keys.is_empty() {
            return BareOtherKey { keys };
        }
    }
    Nonstandard
}

impl ParsedScript {
    /// The type as the report writes it in `script_type`, such as `p2wpkh`.
    pub fn type_name(&self) -> &'static str {
        match self {
            Self::P2pk { .. } => "p2pk",
            Self::P2pkh { .. } => "p2pkh",
            Self::P2sh { .. } => "p2sh",
            Self::P2wpkh { .. } => "p2wpkh",
            Self::P2wsh { .. } => "p2wsh",
            Self::P2tr { .. } => "p2tr",
            Self::BareMultisig { .. } => "bare_multisig",
            Self::BareOtherKey { .. } | Self::Nonstandard => "nonstandard",
            Self::OpReturn => "op_return",
            Self::P2a => "p2a",
            Self::WitnessInvalid => "witness_invalid",
            Self::WitnessUnknown { .. } => "witness_unknown",
        }
    }

    /// The reason that follows from the scriptPubKey alone. `None` for the
    /// hashed types, whose reasons come from history and declarations.
    pub fn type_reason(&self) -> Option<Reason> {
        match self {
            Self::P2pk { key } => Some(if parse_key(key).is_some() { Reason::P2pk } else { Reason::Unspendable }),
            Self::BareMultisig { m, .. } => {
                Some(if self.own_keys().len() >= *m as usize { Reason::BareMultisig } else { Reason::Unspendable })
            }
            Self::P2tr { output_key } => Some(if XOnlyPublicKey::from_slice(output_key).is_ok() {
                Reason::P2trOutputKey
            } else {
                Reason::Unspendable
            }),
            Self::BareOtherKey { .. } => Some(Reason::BareOtherKey),
            Self::OpReturn | Self::WitnessInvalid => Some(Reason::Unspendable),
            Self::P2a => Some(Reason::NoEcKey),
            Self::WitnessUnknown { .. } => Some(Reason::UnknownWitnessVersion),
            Self::Nonstandard => Some(Reason::UnparsedScript),
            Self::P2pkh { .. } | Self::P2sh { .. } | Self::P2wpkh { .. } | Self::P2wsh { .. } => None,
        }
    }

    /// A hash hides the key or script until the output is spent.
    pub fn is_hashed(&self) -> bool {
        matches!(self, Self::P2pkh { .. } | Self::P2sh { .. } | Self::P2wpkh { .. } | Self::P2wsh { .. })
    }

    /// The 20-byte key hash of a single-key hashed script.
    pub fn key_hash(&self) -> Option<[u8; 20]> {
        match self {
            Self::P2pkh { key_hash } | Self::P2wpkh { key_hash } => Some(*key_hash),
            _ => None,
        }
    }

    /// Valid public keys that are in the clear in the scriptPubKey.
    pub fn own_keys(&self) -> Vec<PublicKey> {
        match self {
            Self::P2pk { key } => parse_key(key).into_iter().collect(),
            Self::BareMultisig { keys, .. } | Self::BareOtherKey { keys } => {
                keys.iter().filter_map(|k| parse_key(k)).collect()
            }
            _ => Vec::new(),
        }
    }

    /// `(keys_required, keys_total)` where the script alone tells.
    pub fn key_counts(&self) -> Option<(u8, u8)> {
        match self {
            Self::P2pk { .. } | Self::P2pkh { .. } | Self::P2wpkh { .. } | Self::P2tr { .. } => Some((1, 1)),
            Self::BareMultisig { m, keys } => Some((*m, keys.len() as u8)),
            _ => None,
        }
    }
}

/// The P2PKH script of a key hash.
pub fn p2pkh_script(key_hash: &[u8; 20]) -> Vec<u8> {
    [&[0x76, 0xa9, 0x14][..], key_hash, &[0x88, 0xac]].concat()
}

/// The P2WPKH script of a key hash.
pub fn p2wpkh_script(key_hash: &[u8; 20]) -> Vec<u8> {
    [&[0x00, 0x14][..], key_hash].concat()
}

/// The P2SH script of a script hash.
pub fn p2sh_script(script_hash: &[u8; 20]) -> Vec<u8> {
    [&[0xa9, 0x14][..], script_hash, &[0x87]].concat()
}

/// P2SH-P2WPKH: the P2SH script whose redeem script is `0014 <key_hash>`.
pub fn nested_p2wpkh_script(key_hash: &[u8; 20]) -> Vec<u8> {
    p2sh_script(&hash160(&p2wpkh_script(key_hash)))
}

/// The P2PK script of a key of 33 or 65 bytes.
pub fn p2pk_script(key: &[u8]) -> Vec<u8> {
    [&[key.len() as u8][..], key, &[0xac]].concat()
}

/// Rule G2: the single-key scripts that commit to the same key hash.
pub fn sibling_scripts(key_hash: &[u8; 20]) -> [Vec<u8>; 3] {
    [p2pkh_script(key_hash), p2wpkh_script(key_hash), nested_p2wpkh_script(key_hash)]
}

/// The single-key scripts one public key can lock.
pub struct KeyScripts {
    /// The rule G2 siblings of the compressed key's hash: P2PKH, P2WPKH, P2SH-P2WPKH.
    pub compressed_family: [Vec<u8>; 3],
    /// The same three for the hash of the uncompressed key. The two SegWit
    /// forms are non-standard to spend but valid by consensus.
    pub uncompressed_family: [Vec<u8>; 3],
    /// P2PK with the compressed and with the uncompressed key.
    pub p2pk: [Vec<u8>; 2],
}

impl KeyScripts {
    /// All eight scripts: both families, then the two P2PK forms.
    pub fn all(&self) -> impl Iterator<Item = &Vec<u8>> {
        self.compressed_family.iter().chain(&self.uncompressed_family).chain(&self.p2pk)
    }

    /// Are both scripts rule G2 siblings, committing to the same hash of this key?
    pub fn are_siblings(&self, a: &[u8], b: &[u8]) -> bool {
        [&self.compressed_family, &self.uncompressed_family]
            .iter()
            .any(|family| family.iter().any(|s| s == a) && family.iter().any(|s| s == b))
    }
}

/// Rule G3: every single-key script a public key can lock, in both encodings.
pub fn key_scripts(key: &PublicKey) -> KeyScripts {
    let compressed = key.serialize();
    let uncompressed = key.serialize_uncompressed();
    KeyScripts {
        compressed_family: sibling_scripts(&hash160(&compressed)),
        uncompressed_family: sibling_scripts(&hash160(&uncompressed)),
        p2pk: [p2pk_script(&compressed), p2pk_script(&uncompressed)],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const G: &str = "79be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798";
    const GY: &str = "483ada7726a3c4655da4fbfc0e1108a8fd17b448a68554199c47d08ffb10d4b8";

    fn h(s: &str) -> Vec<u8> {
        hex::decode(s).unwrap()
    }

    fn classify(spk: &[u8]) -> (&'static str, Option<Reason>) {
        let p = parse_script(spk);
        (p.type_name(), p.type_reason())
    }

    /// 33 bytes with prefix 02 and x = 5, which is not on the curve.
    fn off_curve_key() -> Vec<u8> {
        let mut k = vec![2u8];
        k.extend([0u8; 31]);
        k.push(5);
        k
    }

    #[test]
    fn key_validity_is_curve_membership_not_length() {
        assert!(parse_key(&h(&format!("02{G}"))).is_some());
        assert!(parse_key(&h(&format!("04{G}{GY}"))).is_some());
        assert!(parse_key(&h(&format!("06{G}{GY}"))).is_some(), "hybrid encoding with matching parity");
        assert!(parse_key(&h(&format!("07{G}{GY}"))).is_none(), "hybrid encoding with wrong parity");
        assert!(parse_key(&off_curve_key()).is_none());
        assert!(parse_key(&[0xe4; 65]).is_none());
    }

    #[test]
    fn p2pk_shape_and_validity_are_separate() {
        assert_eq!(classify(&p2pk_script(&h(&format!("02{G}")))), ("p2pk", Some(Reason::P2pk)));
        assert_eq!(classify(&p2pk_script(&h(&format!("06{G}{GY}")))), ("p2pk", Some(Reason::P2pk)));
        assert_eq!(classify(&p2pk_script(&off_curve_key())), ("p2pk", Some(Reason::Unspendable)));
        let mut junk_hybrid = vec![6u8];
        junk_hybrid.extend([0x11; 64]);
        assert_eq!(classify(&p2pk_script(&junk_hybrid)), ("p2pk", Some(Reason::Unspendable)));
    }

    #[test]
    fn p2tr_needs_a_valid_x_coordinate() {
        let valid = [&[0x51, 0x20][..], &h(G)].concat();
        assert_eq!(classify(&valid), ("p2tr", Some(Reason::P2trOutputKey)));
        let invalid = [&[0x51, 0x20][..], &off_curve_key()[1..]].concat();
        assert_eq!(classify(&invalid), ("p2tr", Some(Reason::Unspendable)));
    }

    #[test]
    fn witness_program_needs_one_push_covering_the_rest() {
        // bare 1-of-1 multisig with a compressed key starts with OP_1 and is 37 bytes long
        let multisig = [&[0x51, 0x21][..], &h(&format!("02{G}")), &[0x51, 0xae]].concat();
        assert_eq!(classify(&multisig), ("bare_multisig", Some(Reason::BareMultisig)));
        assert_eq!(classify(&[0x51, 0x02, 0xaa, 0xbb, 0xac]), ("nonstandard", Some(Reason::UnparsedScript)));
        assert_eq!(classify(&h("51024e73")), ("p2a", Some(Reason::NoEcKey)));
        assert_eq!(classify(&h("00050102030405")), ("witness_invalid", Some(Reason::Unspendable)));
        assert_eq!(classify(&h("5103010203")), ("witness_unknown", Some(Reason::UnknownWitnessVersion)));
    }

    #[test]
    fn multisig_counts_valid_keys_against_m() {
        let key = h(&format!("02{G}"));
        let two_of_two_one_valid = [&[0x52, 0x21][..], &key, &[0x21], &off_curve_key(), &[0x52, 0xae]].concat();
        assert_eq!(classify(&two_of_two_one_valid), ("bare_multisig", Some(Reason::Unspendable)));
        let one_of_two_one_valid = [&[0x51, 0x21][..], &key, &[0x21], &off_curve_key(), &[0x52, 0xae]].concat();
        assert_eq!(classify(&one_of_two_one_valid), ("bare_multisig", Some(Reason::BareMultisig)));
        // the count opcode must match the number of pushes
        let wrong_count = [&[0x51, 0x21][..], &key, &[0x53, 0xae]].concat();
        assert_eq!(classify(&wrong_count), ("nonstandard", Some(Reason::UnparsedScript)));
    }

    #[test]
    fn other_bare_scripts_with_a_checked_key() {
        let key = h(&format!("02{G}"));
        let full = h(&format!("04{G}{GY}"));
        let other_key = |p: &ParsedScript| match p {
            ParsedScript::BareOtherKey { keys } => keys.clone(),
            other => panic!("not BARE_OTHER_KEY: {other:?}"),
        };
        // a key pushed right before OP_CHECKSIG or OP_CHECKSIGVERIFY
        let checksigverify = [&[0x21][..], &key, &[0xad, 0x51]].concat();
        assert_eq!(classify(&checksigverify), ("nonstandard", Some(Reason::BareOtherKey)));
        let pushdata1 = [&[0x4c, 0x21][..], &key, &[0xac]].concat();
        assert_eq!(other_key(&parse_script(&pushdata1)), vec![key.clone()], "P2PK with a longer push");
        let two_keys = [&[0x21][..], &key, &[0xad, 0x41], &full, &[0xac]].concat();
        assert_eq!(other_key(&parse_script(&two_keys)), vec![key.clone(), full.clone()]);
        let same_key_twice = [&[0x21][..], &key, &[0xad, 0x21], &key, &[0xac]].concat();
        assert_eq!(other_key(&parse_script(&same_key_twice)), vec![key.clone()]);
        assert_eq!(parse_script(&two_keys).own_keys().len(), 2, "one public key, both encodings");
        assert_eq!(parse_script(&two_keys).key_counts(), None);
        assert!(!parse_script(&two_keys).is_hashed());
        // the keys of m <push>… n right before OP_CHECKMULTISIG(VERIFY), inside a longer script
        let multisig =
            |m: u8, n: u8, end: u8| [&[0x75, m, 0x21][..], &off_curve_key(), &[0x21], &key, &[n, end, 0x51]].concat();
        assert_eq!(other_key(&parse_script(&multisig(0x51, 0x52, 0xae))), vec![key.clone()]);
        assert_eq!(other_key(&parse_script(&multisig(0x52, 0x52, 0xaf))), vec![key.clone()]);
        // no valid key under a check: still a script the scanner does not understand
        let unparsed = ("nonstandard", Some(Reason::UnparsedScript));
        assert_eq!(classify(&multisig(0x53, 0x52, 0xae)), unparsed, "m above n");
        assert_eq!(classify(&multisig(0x00, 0x52, 0xae)), unparsed, "m is OP_0");
        assert_eq!(classify(&multisig(0x51, 0x53, 0xae)), unparsed, "n is not the number of pushes");
        assert_eq!(classify(&[&[0x4c, 0x21][..], &off_curve_key(), &[0xac]].concat()), unparsed);
        assert_eq!(classify(&[&[0x21][..], &key, &[0x75, 0xac]].concat()), unparsed, "key not right before");
        assert_eq!(classify(&[&[0x21][..], &key, &[0x87]].concat()), unparsed, "key under OP_EQUAL");
        assert_eq!(classify(&[&[0x21][..], &key, &[0xac, 0x05, 0x01]].concat()), unparsed, "truncated push");
        // OP_RETURN and the shapes with a type of their own come first
        assert_eq!(classify(&[&[0x6a, 0x21][..], &key, &[0xac]].concat()), ("op_return", Some(Reason::Unspendable)));
        assert_eq!(classify(&p2pk_script(&key)), ("p2pk", Some(Reason::P2pk)));
    }

    #[test]
    fn degenerate_scripts_do_not_panic() {
        for spk in
            [&[][..], &[0x51], &[0x00], &[0x4c], &[0x4e, 0xff, 0xff, 0xff, 0xff], &[0x21, 0x02], &[0xae], &[0xac]]
        {
            let _ = classify(spk);
        }
        assert_eq!(classify(&[]), ("nonstandard", Some(Reason::UnparsedScript)));
        assert_eq!(classify(&[0x6a]), ("op_return", Some(Reason::Unspendable)));
        assert!(script_ops(&[0x05, 0x01]).is_none(), "truncated push");
    }

    #[test]
    fn hashed_types_have_no_reason_of_their_own() {
        for spk in [p2pkh_script(&[7; 20]), p2wpkh_script(&[7; 20]), p2sh_script(&[7; 20])] {
            let p = parse_script(&spk);
            assert!(p.is_hashed());
            assert_eq!(p.type_reason(), None);
        }
    }

    #[test]
    fn key_scripts_cover_both_encodings() {
        let key = parse_key(&h(&format!("04{G}{GY}"))).unwrap();
        let expanded = key_scripts(&key);
        let scripts: Vec<Vec<u8>> = expanded.all().cloned().collect();
        assert_eq!(scripts.len(), 8);
        let [p2pkh_c, p2wpkh_c, nested_c] = &expanded.compressed_family;
        let [p2pkh_u, p2wpkh_u, _] = &expanded.uncompressed_family;
        assert!(expanded.are_siblings(p2pkh_c, nested_c) && expanded.are_siblings(p2pkh_u, p2wpkh_u));
        assert!(!expanded.are_siblings(p2pkh_c, p2pkh_u), "same key, different hash");
        assert!(!expanded.are_siblings(p2wpkh_c, &expanded.p2pk[0]));
        // the generator point's well-known addresses, as scripts
        assert!(scripts.contains(&h("76a914751e76e8199196d454941c45d1b3a323f1433bd688ac")), "P2PKH, compressed");
        assert!(scripts.contains(&h("76a91491b24bf9f5288532960ac687abb035127b1d28a588ac")), "P2PKH, uncompressed");
        assert!(scripts.contains(&h("0014751e76e8199196d454941c45d1b3a323f1433bd6")), "P2WPKH");
        assert!(scripts.contains(&h("a914bcfeb728b584253d5f3f70bcb780e9ef218a68f487")), "P2SH-P2WPKH");
    }
}
