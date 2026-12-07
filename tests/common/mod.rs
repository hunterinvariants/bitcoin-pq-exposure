//! Loads `spec/test-vectors/v0.1.json` and its fixtures for the integration tests.
#![allow(dead_code)]

use bitcoin::absolute::LockTime;
use bitcoin::hashes::Hash;
use bitcoin::transaction::Version;
use bitcoin::{consensus, Amount, OutPoint, ScriptBuf, Sequence, Transaction, TxIn, TxOut, Witness};
use pq_exposure::source::{AsOf, MemorySource, Utxo};
use pq_exposure::{Declaration, ScanRequest, Target};
use serde_json::Value;
use std::path::PathBuf;

#[cfg(feature = "electrum")]
pub mod electrum;
pub mod live;
#[cfg(feature = "electrum")]
pub mod regtest;

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("spec/test-vectors")
}

pub struct Vectors(Value);

impl Vectors {
    pub fn load() -> Self {
        let text = std::fs::read_to_string(dir().join("v0.1.json")).expect("vector file");
        Self(serde_json::from_str(&text).expect("vector file is JSON"))
    }

    pub fn as_of(&self) -> AsOf {
        AsOf {
            height: self.0["as_of"]["height"].as_u64().unwrap() as u32,
            block_hash: self.0["as_of"]["block_hash"].as_str().unwrap().to_string(),
        }
    }

    pub fn all(&self) -> &Vec<Value> {
        self.0["vectors"].as_array().unwrap()
    }

    /// The vector whose id starts with `prefix`, for example `tv07`.
    pub fn get(&self, prefix: &str) -> &Value {
        self.all().iter().find(|v| id(v).starts_with(prefix)).unwrap_or_else(|| panic!("no vector {prefix}"))
    }

    pub fn source(&self) -> MemorySource {
        MemorySource::new(self.as_of())
    }
}

pub fn id(v: &Value) -> &str {
    v["id"].as_str().unwrap()
}

pub fn spk(v: &Value) -> Vec<u8> {
    hex::decode(v["script_pubkey"].as_str().unwrap()).unwrap()
}

pub fn strings(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().map(|s| s.as_str().unwrap().to_string()).collect()).unwrap_or_default()
}

/// Raw transaction bytes from `fixtures/<txid>.hex`.
pub fn fixture(txid: &str) -> Vec<u8> {
    let path = dir().join("fixtures").join(format!("{txid}.hex"));
    hex::decode(std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("fixture {txid}")).trim()).unwrap()
}

/// Puts what the chain holds for this vector's script into the source: its
/// example UTXOs and, for input evidence, the spending transaction, filed
/// under the script that the input spent. Output evidence belongs to another
/// script and is loaded with that script, if it is part of the test.
pub fn load_chain(source: &mut MemorySource, v: &Value) {
    if !v["needs_chain"].as_bool().unwrap() {
        return;
    }
    for u in v["utxo_examples"].as_array().into_iter().flatten() {
        source.add_utxo(
            &spk(v),
            Utxo {
                txid: u["txid"].as_str().unwrap().to_string(),
                vout: u["vout"].as_u64().unwrap() as u32,
                value_sat: u["value_sat"].as_u64().unwrap(),
                height: u["height"].as_u64().unwrap() as u32,
            },
        );
    }
    for ev in v["evidence"].as_array().into_iter().flatten() {
        if ev["kind"] != "input" {
            continue;
        }
        let spent = ev["sibling_script"].as_str().map(|s| hex::decode(s).unwrap()).unwrap_or_else(|| spk(v));
        let txid = ev["txid"].as_str().unwrap();
        let computed = source
            .add_spend(
                &spent,
                &fixture(txid),
                ev["vin"].as_u64().unwrap() as u32,
                ev["height"].as_u64().unwrap() as u32,
            )
            .unwrap();
        assert_eq!(computed, txid, "fixture does not hash to its txid");
    }
}

/// Puts the vector's outside examples into the source: unspent outputs of
/// other scripts of the same key, which a scan of the vector's script alone
/// reports outside the scan set.
pub fn load_outside(source: &mut MemorySource, v: &Value) {
    for u in v["outside_examples"].as_array().into_iter().flatten() {
        source.add_utxo(
            &hex::decode(u["script_pubkey"].as_str().unwrap()).unwrap(),
            Utxo {
                txid: u["txid"].as_str().unwrap().to_string(),
                vout: u["vout"].as_u64().unwrap() as u32,
                value_sat: u["value_sat"].as_u64().unwrap(),
                height: u["height"].as_u64().unwrap() as u32,
            },
        );
    }
}

pub fn declarations(v: &Value) -> Vec<Declaration> {
    v["declarations"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|d| Declaration {
            code: d["code"].as_str().unwrap().parse().unwrap(),
            target: Target::ScanSet,
            note: None,
        })
        .collect()
}

/// A transaction whose only input carries this witness. The scan reads
/// reveals from the bytes, so nothing else about it has to be real.
pub fn spend_with_witness(items: &[Vec<u8>]) -> Vec<u8> {
    let tx = Transaction {
        version: Version::TWO,
        lock_time: LockTime::ZERO,
        input: vec![TxIn {
            previous_output: OutPoint::null(),
            script_sig: ScriptBuf::new(),
            sequence: Sequence::MAX,
            witness: Witness::from_slice(items),
        }],
        output: vec![TxOut { value: Amount::from_sat(1_000), script_pubkey: ScriptBuf::new() }],
    };
    consensus::serialize(&tx)
}

/// A transaction with one output of `value_sat` to `script`. Its txid
/// depends on `n`.
pub fn funding(n: u32, script: &[u8], value_sat: u64) -> Transaction {
    Transaction {
        version: Version::TWO,
        lock_time: LockTime::ZERO,
        input: vec![TxIn {
            previous_output: OutPoint { txid: bitcoin::Txid::from_byte_array([7; 32]), vout: n },
            script_sig: ScriptBuf::from_bytes(vec![0x51]),
            sequence: Sequence::MAX,
            witness: Witness::new(),
        }],
        output: vec![TxOut {
            value: Amount::from_sat(value_sat),
            script_pubkey: ScriptBuf::from_bytes(script.to_vec()),
        }],
    }
}

pub fn request(scripts: &[Vec<u8>]) -> ScanRequest {
    ScanRequest { scripts: scripts.to_vec(), ..Default::default() }
}
