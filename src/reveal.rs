//! What a spending input reveals.
//!
//! A reveal is proven by a hash preimage: if an input carries bytes that hash
//! to the commitment in a scriptPubKey, those bytes are the key or script
//! behind it. No previous-output lookup is needed, and a chain source cannot
//! make the classifier believe in a reveal that is not in the data.

use crate::script::{hash160, parse_key, script_ops, sha256, ParsedScript};
use bitcoin::secp256k1::PublicKey;

/// Every data item an input puts on chain: scriptSig pushes and witness elements.
pub fn input_items(script_sig: &[u8], witness: &[Vec<u8>]) -> Vec<Vec<u8>> {
    let mut items: Vec<Vec<u8>> = witness.to_vec();
    if let Some(ops) = script_ops(script_sig) {
        items.extend(ops.into_iter().filter_map(|(_, data)| data).filter(|d| !d.is_empty()).map(<[u8]>::to_vec));
    }
    items
}

/// The preimage that opens a hashed script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Opening {
    /// The public key of a P2PKH or P2WPKH output.
    Key(Vec<u8>),
    /// The redeem script of a P2SH output or the witness script of a P2WSH
    /// output.
    Script(Vec<u8>),
}

/// Do these items open the commitment of this hashed script?
pub fn opening(script: &ParsedScript, items: &[Vec<u8>]) -> Option<Opening> {
    match script {
        ParsedScript::P2pkh { key_hash } | ParsedScript::P2wpkh { key_hash } => items
            .iter()
            .find(|it| crate::script::has_key_form(it) && hash160(it) == *key_hash)
            .map(|it| Opening::Key(it.clone())),
        ParsedScript::P2sh { script_hash } => {
            items.iter().find(|it| hash160(it) == *script_hash).map(|it| Opening::Script(it.clone()))
        }
        ParsedScript::P2wsh { program } => {
            items.iter().find(|it| sha256(it) == *program).map(|it| Opening::Script(it.clone()))
        }
        _ => None,
    }
}

/// Valid public keys visible in the items: items that are keys, and keys
/// pushed inside items that parse as scripts (redeem and witness scripts).
pub fn keys_shown(items: &[Vec<u8>]) -> Vec<PublicKey> {
    let mut keys = Vec::new();
    let mut add = |bytes: &[u8]| {
        if let Some(key) = parse_key(bytes) {
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
    };
    for item in items {
        add(item);
        if let Some(ops) = script_ops(item) {
            for (_, data) in ops {
                if let Some(data) = data {
                    add(data);
                }
            }
        }
    }
    keys
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script::{nested_p2wpkh_script, p2wpkh_script, parse_script};

    fn key() -> Vec<u8> {
        hex::decode("0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798").unwrap()
    }

    #[test]
    fn nested_segwit_input_opens_the_p2sh_and_shows_the_key() {
        let key_hash = hash160(&key());
        let redeem = p2wpkh_script(&key_hash);
        let script_sig = [&[redeem.len() as u8][..], &redeem].concat();
        let items = input_items(&script_sig, &[vec![0x30; 71], key()]);
        let nested = parse_script(&nested_p2wpkh_script(&key_hash));
        assert_eq!(opening(&nested, &items), Some(Opening::Script(redeem)));
        assert_eq!(keys_shown(&items), vec![parse_key(&key()).unwrap()]);
        // the same items also open the native script of that key hash
        assert_eq!(opening(&parse_script(&p2wpkh_script(&key_hash)), &items), Some(Opening::Key(key())));
    }

    #[test]
    fn unrelated_items_open_nothing() {
        let other = parse_script(&p2wpkh_script(&[9; 20]));
        assert_eq!(opening(&other, &input_items(&[], &[vec![0x30; 71], key()])), None);
    }

    #[test]
    fn keys_inside_a_witness_script_are_shown() {
        let multisig = [&[0x51, 0x21][..], &key(), &[0x51, 0xae]].concat();
        assert_eq!(keys_shown(&[vec![], vec![0x30; 71], multisig]).len(), 1);
    }
}
