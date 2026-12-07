//! Unsigned transactions (spec section 13) against
//! `spec/test-vectors/batch-v0.3.json`, and what mainnet outputs cannot
//! show: a group split over two transactions, a backend that sends the
//! wrong transaction, and a build that starts from a scan.

#![cfg(feature = "descriptors")]

mod common;

use bitcoin::absolute::LockTime;
use bitcoin::hashes::Hash;
use bitcoin::psbt::Psbt;
use bitcoin::transaction::Version;
use bitcoin::{consensus, Amount, OutPoint, ScriptBuf, Sequence, Transaction, TxIn, TxOut, Witness};
use common::{fixture, spend_with_witness};
use pq_exposure::build::{self, BuildCode, BuildError, BuildRequest, Destination, SweepGroup};
use pq_exposure::plan::{self, Feerate, InputKind, PlanGroup, PlanUtxo, Planning, Registry};
use pq_exposure::source::{AsOf, MemorySource, SourceError, TransactionSource, Utxo};
use pq_exposure::taxonomy::ExposureClass;
use pq_exposure::wallet::AccountSpec;
use pq_exposure::{scan_with_data, Coin, ScanData, ScanRequest};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::PathBuf;

const BIP84_RECEIVE: &str = "wpkh([73c5da0a/84h/0h/0h]xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V/0/*)";
const BIP84_ZPUB: &str =
    "zpub6rFR7y4Q2AijBEqTUquhVz398htDFrtymD9xYYfG1m4wAcvPhXNfE3EfH1r1ADqtfSdVCToUG868RvUUkgDKf31mGDtKsAYz2oz2AGutZYs";
/// The generator point as a compressed key: a valid key nobody uses for coins.
const KEY: &str = "0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798";

fn vectors() -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("spec/test-vectors/batch-v0.3.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn bytes(v: &Value) -> Vec<u8> {
    hex::decode(v.as_str().unwrap()).unwrap()
}

fn class(name: &str) -> ExposureClass {
    [ExposureClass::AtRestByType, ExposureClass::AtRestByHistory, ExposureClass::AtRestDeclared]
        .into_iter()
        .find(|c| c.as_str() == name)
        .unwrap()
}

fn coin(v: &Value) -> Coin {
    let (txid, vout) = v["outpoint"].as_str().unwrap().split_once(':').unwrap();
    Coin {
        txid: txid.into(),
        vout: vout.parse().unwrap(),
        value_sat: v["value_sat"].as_u64().unwrap(),
        script_pubkey: bytes(&v["script_pubkey"]),
        kind: serde_json::from_value::<Option<InputKind>>(v["input"].clone()).unwrap(),
        redeem_script: v.get("redeem_script").map(bytes),
    }
}

fn planning(sat_per_kvb: u64) -> Planning {
    Planning { registry: Registry::builtin(), feerate: Feerate::from_sat_per_kvb(sat_per_kvb).unwrap() }
}

/// Plans the groups and keeps those the plan sweeps, as the scan would.
fn sweep_groups(groups: &[(PlanGroup, Vec<Coin>)], planning: &Planning) -> Vec<SweepGroup> {
    let plan_groups: Vec<PlanGroup> = groups.iter().map(|(g, _)| g.clone()).collect();
    let plans = plan::plan(&plan_groups, planning);
    groups
        .iter()
        .zip(plans)
        .filter(|(_, p)| p.plan.action == plan::Action::Sweep)
        .map(|((g, coins), p)| SweepGroup {
            id: g.id.clone(),
            rank: p.plan.rank.unwrap(),
            target: p.plan.target.unwrap(),
            keys_total: g.keys_total,
            coins: coins.clone(),
        })
        .collect()
}

fn plan_group(id: &str, class: ExposureClass, keys_total: Option<u8>, coins: &[Coin]) -> PlanGroup {
    PlanGroup {
        id: id.into(),
        class,
        keys_total,
        utxos: coins
            .iter()
            .map(|c| PlanUtxo { txid: c.txid.clone(), vout: c.vout, value_sat: c.value_sat, kind: c.kind.clone() })
            .collect(),
    }
}

fn run_case(vectors: &Value, case: &Value) -> build::Batch {
    let as_of = AsOf {
        height: case["as_of"]["height"].as_u64().unwrap() as u32,
        block_hash: case["as_of"]["block_hash"].as_str().unwrap().into(),
    };
    let mut chain = MemorySource::new(as_of);
    for seen in vectors["seen"].as_array().unwrap() {
        let txid = seen["txid"].as_str().unwrap();
        let vin = seen["vin"].as_u64().unwrap() as u32;
        let height = seen["height"].as_u64().unwrap() as u32;
        assert_eq!(chain.add_spend(&bytes(&seen["script_pubkey"]), &fixture(txid), vin, height).unwrap(), txid);
    }
    let mut data = ScanData::default();
    let mut groups = Vec::new();
    for g in case["groups"].as_array().unwrap() {
        let coins: Vec<Coin> =
            g["coins"].as_array().unwrap().iter().map(|id| coin(&vectors["coins"][id.as_str().unwrap()])).collect();
        for c in &coins {
            assert_eq!(chain.add_transaction(&fixture(&c.txid)).unwrap(), c.txid);
            data.scripts.insert(c.script_pubkey.clone());
        }
        let id = g["id"].as_str().unwrap();
        let keys_total = g["keys_total"].as_u64().map(|n| n as u8);
        groups.push((plan_group(id, class(g["class"].as_str().unwrap()), keys_total, &coins), coins));
    }
    for script in case["scan_set"].as_array().into_iter().flatten() {
        data.scripts.insert(bytes(script));
    }
    for key in case["keys_seen"].as_array().into_iter().flatten() {
        data.keys.insert(bytes(key).try_into().unwrap());
    }
    let planning = planning(case["feerate_sat_kvb"].as_u64().unwrap());
    let sweeps = sweep_groups(&groups, &planning);
    let destinations = case["to"]
        .as_array()
        .unwrap()
        .iter()
        .map(|name| Destination::parse(vectors["destinations"][name.as_str().unwrap()].as_str().unwrap()).unwrap())
        .collect();
    let request = BuildRequest {
        planning,
        destinations,
        first_index: case["first_index"].as_u64().unwrap() as u32,
        max_fee_sat: case["max_fee_sat"].as_u64().unwrap(),
    };
    build::build(&sweeps, &data, &request, &chain, &chain).unwrap()
}

/// Every case builds exactly the batch the vector file holds. With
/// BATCH_VECTORS_OUT=DIR set, each batch the code builds is also written to
/// DIR/<case id>.json.
#[test]
fn the_batch_vectors_hold() {
    let vectors = vectors();
    let out = std::env::var_os("BATCH_VECTORS_OUT").map(PathBuf::from);
    let cases = vectors["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 10);
    let batches: Vec<build::Batch> = cases.iter().map(|case| run_case(&vectors, case)).collect();
    for (case, batch) in cases.iter().zip(&batches) {
        if let Some(dir) = &out {
            let path = dir.join(format!("{}.json", case["id"].as_str().unwrap()));
            std::fs::write(path, serde_json::to_string_pretty(batch).unwrap()).unwrap();
        }
    }
    for (case, batch) in cases.iter().zip(&batches) {
        // made for 0.3.0: a batch carries the version it was built under, and
        // section 13 has not changed since
        let mut expected = case["expected"].clone();
        assert_eq!(expected["spec_version"], vectors["spec_version"], "{}", case["id"]);
        expected["spec_version"] = pq_exposure::SPEC_VERSION.into();
        assert_eq!(serde_json::to_value(batch).unwrap(), expected, "{}", case["id"]);
    }
}

#[test]
fn the_vectors_cover_every_code_and_kind() {
    let vectors = vectors();
    let mut codes = Vec::new();
    let mut kinds = Vec::new();
    for case in vectors["cases"].as_array().unwrap() {
        for n in case["expected"]["not_built"].as_array().unwrap() {
            codes.push(n["code"].as_str().unwrap().to_string());
        }
        for t in case["expected"]["transactions"].as_array().unwrap() {
            for i in t["inputs"].as_array().unwrap() {
                kinds.push(i["input"]["kind"].as_str().unwrap().to_string());
            }
        }
    }
    for code in [BuildCode::NoSize, BuildCode::NoDestination, BuildCode::AboveFeeCap, BuildCode::BelowDust] {
        assert!(codes.iter().any(|c| c == code.as_str()), "{}", code.as_str());
    }
    kinds.sort();
    kinds.dedup();
    assert_eq!(kinds.len(), 9, "{kinds:?}");
}

/// A transaction with one output of `value_sat` to `script`. Its txid
/// depends on `n`.
fn funding(n: u32, script: &[u8], value_sat: u64) -> Transaction {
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

fn p2pkh_of_key() -> Vec<u8> {
    let key = hex::decode(KEY).unwrap();
    [&[0x76, 0xa9, 0x14][..], &pq_exposure::script::hash160(&key), &[0x88, 0xac]].concat()
}

/// Coins of one P2PKH script, each in a funding transaction of its own,
/// added to `chain`.
fn p2pkh_coins(chain: &mut MemorySource, count: u32, value_sat: u64) -> Vec<Coin> {
    let script = p2pkh_of_key();
    (0..count)
        .map(|n| {
            let tx = funding(n, &script, value_sat);
            let txid = chain.add_transaction(&consensus::serialize(&tx)).unwrap();
            Coin {
                txid,
                vout: 0,
                value_sat,
                script_pubkey: script.clone(),
                kind: Some(InputKind::P2pkh { key_bytes: 33 }),
                redeem_script: None,
            }
        })
        .collect()
}

fn request(planning: Planning, max_fee_sat: u64) -> BuildRequest {
    BuildRequest {
        planning,
        destinations: vec![Destination::parse(BIP84_RECEIVE).unwrap()],
        first_index: 0,
        max_fee_sat,
    }
}

fn empty_chain() -> MemorySource {
    MemorySource::new(AsOf { height: 978_799, block_hash: String::new() })
}

/// Rule T1: 700 P2PKH inputs do not fit one standard transaction. The first
/// takes 675, as the plan said, and each pays to an index of its own.
#[test]
fn a_group_too_large_for_one_transaction_is_split() {
    let mut chain = empty_chain();
    let coins = p2pkh_coins(&mut chain, 700, 10_000);
    let planning = planning(1000);
    let group = plan_group("kg_large", ExposureClass::AtRestByHistory, Some(1), &coins);
    let sweeps = sweep_groups(&[(group, coins.clone())], &planning);
    let batch = build::build(&sweeps, &ScanData::default(), &request(planning, 200_000), &chain, &chain).unwrap();

    assert_eq!(batch.transactions.len(), 2);
    let sizes: Vec<usize> = batch.transactions.iter().map(|t| t.inputs.len()).collect();
    assert_eq!(sizes, [675, 25]);
    assert_eq!(batch.destinations[0].used, [0, 1]);
    let mut spent: Vec<String> = Vec::new();
    for (n, t) in batch.transactions.iter().enumerate() {
        assert_eq!((t.number, t.of), (n + 1, 2));
        let psbt = Psbt::deserialize(&t.psbt).unwrap();
        assert_eq!(psbt.unsigned_tx.input.len(), t.inputs.len());
        assert_eq!(psbt.fee().unwrap().to_sat(), t.fee_sat);
        assert_eq!(t.fee_sat, t.est_vbytes, "1 sat/vB");
        assert_eq!(t.value_sat + t.fee_sat, 10_000 * t.inputs.len() as u64);
        spent.extend(t.inputs.iter().map(|i| i.outpoint.clone()));
    }
    spent.sort();
    let mut all: Vec<String> = coins.iter().map(|c| format!("{}:0", c.txid)).collect();
    all.sort();
    assert_eq!(spent, all, "every coin is spent once");
}

/// Rule T1: two groups never share a transaction, and rule T3 gives each
/// transaction its own index, in rank order.
#[test]
fn groups_get_transactions_of_their_own() {
    let mut chain = empty_chain();
    let coins = p2pkh_coins(&mut chain, 3, 50_000);
    let planning = planning(2000);
    let groups = [
        (plan_group("kg_small", ExposureClass::AtRestByHistory, Some(1), &coins[..1]), coins[..1].to_vec()),
        (plan_group("kg_big", ExposureClass::AtRestByHistory, Some(1), &coins[1..]), coins[1..].to_vec()),
    ];
    let sweeps = sweep_groups(&groups, &planning);
    let batch = build::build(&sweeps, &ScanData::default(), &request(planning, 10_000), &chain, &chain).unwrap();
    let order: Vec<(&str, usize, u32)> =
        batch.transactions.iter().map(|t| (t.key_group.as_str(), t.inputs.len(), t.destination.index)).collect();
    assert_eq!(order, [("kg_big", 2, 0), ("kg_small", 1, 1)]);
}

/// The backend is not trusted: a transaction that does not hash to the txid
/// asked for, or an output that is not what the scan reported, stops the
/// build.
#[test]
fn a_backend_that_sends_the_wrong_transaction_is_refused() {
    struct Lying(Vec<u8>);
    impl TransactionSource for Lying {
        fn transaction(&self, _txid: &str) -> Result<Vec<u8>, SourceError> {
            Ok(self.0.clone())
        }
    }
    let mut chain = empty_chain();
    let coins = p2pkh_coins(&mut chain, 2, 50_000);
    let planning = planning(2000);
    let groups = [(plan_group("kg_a", ExposureClass::AtRestByHistory, Some(1), &coins[..1]), coins[..1].to_vec())];
    let sweeps = sweep_groups(&groups, &planning);
    let request = request(planning, 10_000);

    let other = chain.transaction(&coins[1].txid).unwrap();
    let err = build::build(&sweeps, &ScanData::default(), &request, &chain, &Lying(other)).unwrap_err();
    assert!(matches!(&err, BuildError::Mismatch(m) if m.contains("sent transaction")), "{err}");

    let mut richer = sweeps.clone();
    richer[0].coins[0].value_sat += 1;
    let err = build::build(&richer, &ScanData::default(), &request, &chain, &chain).unwrap_err();
    assert!(matches!(&err, BuildError::Mismatch(m) if m.contains("not the one the scan reported")), "{err}");
}

#[test]
fn destinations_are_ranged_watch_only_descriptors() {
    let xpub = "xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V";
    let wsh = format!("wsh(sortedmulti(2,{xpub}/0/*,{xpub}/1/*))");
    assert_eq!(Destination::parse(BIP84_RECEIVE).unwrap().target(), "p2wpkh_fresh");
    assert_eq!(Destination::parse(&wsh).unwrap().target(), "p2wsh_fresh");
    for (text, says) in [
        ("bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu", "a descriptor"),
        (BIP84_ZPUB, "a descriptor"),
        (&format!("wpkh({xpub})"), "ends in /*"),
        (&format!("wpkh({xpub}/<0;1>/*)"), "one derivation path"),
        (&format!("pkh({xpub}/0/*)"), "wpkh() or a wsh()"),
        (&format!("tr({xpub}/0/*)"), "wpkh() or a wsh()"),
        (&format!("wsh(sortedmulti(1,{xpub}/0/*,{KEY}))"), "ends in /*"),
        (&format!("wpkh({xpub}/0/*h)"), "hardened"),
    ] {
        let err = Destination::parse(text).unwrap_err().to_string();
        assert!(err.contains(says), "{text}: {err}");
    }
    let to = Destination::parse(BIP84_RECEIVE).unwrap();
    assert!(to.shares_key_with(&AccountSpec::parse(BIP84_ZPUB).unwrap()));
    let other = "xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8";
    assert!(!to.shares_key_with(&AccountSpec::parse(&format!("wpkh({other}/0/*)")).unwrap()));
}

#[test]
fn a_target_takes_one_destination() {
    let chain = empty_chain();
    let mut request = request(planning(1000), 10_000);
    request.destinations.push(Destination::parse(BIP84_RECEIVE).unwrap());
    let err = build::build(&[], &ScanData::default(), &request, &chain, &chain).unwrap_err();
    assert!(err.to_string().contains("more than one destination"), "{err}");
}

/// From a scan to a PSBT: a P2PKH script whose key a spend showed is swept
/// to a fresh index. The key is now one the scan saw, so a destination with
/// that key would be skipped.
#[test]
fn a_scan_is_built_into_a_batch() {
    let script = p2pkh_of_key();
    let mut chain = empty_chain();
    let spend = spend_with_witness(&[]);
    // the key is shown in the scriptSig of an input that spent the script
    let mut tx: Transaction = consensus::deserialize(&spend).unwrap();
    let sig = [&[0x30, 0x44, 0x02, 0x20][..], &[1; 32], &[0x02, 0x20], &[2; 32], &[0x01]].concat();
    tx.input[0].script_sig = bitcoin::script::Builder::new()
        .push_slice(<&bitcoin::script::PushBytes>::try_from(&sig[..]).unwrap())
        .push_slice(<&bitcoin::script::PushBytes>::try_from(&hex::decode(KEY).unwrap()[..]).unwrap())
        .into_script();
    chain.add_spend(&script, &consensus::serialize(&tx), 0, 900_000).unwrap();
    let funded = funding(1, &script, 80_000);
    let txid = chain.add_transaction(&consensus::serialize(&funded)).unwrap();
    chain.add_utxo(&script, Utxo { txid: txid.clone(), vout: 0, value_sat: 80_000, height: 978_000 });

    let planning = planning(3000);
    let scan_request =
        ScanRequest { scripts: vec![script.clone()], plan: Some(planning.clone()), ..Default::default() };
    let (report, data) = scan_with_data(&scan_request, &chain).unwrap();
    assert!(data.keys.contains(&<[u8; 33]>::try_from(hex::decode(KEY).unwrap()).unwrap()));
    assert!(data.scripts.contains(&script));
    let sweeps = build::sweeps(&report, &data);
    assert_eq!(sweeps.len(), 1);
    assert_eq!(sweeps[0].coins[0].txid, txid);

    let batch = build::build(&sweeps, &data, &request(planning, 10_000), &chain, &chain).unwrap();
    let t = &batch.transactions[0];
    assert_eq!(
        (t.key_group.as_str(), t.rank, t.target.as_str()),
        (report.key_groups[0].id.as_str(), 1, "p2wpkh_fresh")
    );
    assert_eq!(t.inputs[0].outpoint, format!("{txid}:0"));
    let psbt = Psbt::deserialize(&t.psbt).unwrap();
    assert_eq!(psbt.unsigned_tx.lock_time, LockTime::from_height(978_799).unwrap());
    assert_eq!(psbt.inputs[0].non_witness_utxo.as_ref().unwrap(), &funded);
    let by_target: BTreeMap<&str, usize> =
        batch.destinations.iter().map(|d| (d.target.as_str(), d.used.len())).collect();
    assert_eq!(by_target, BTreeMap::from([("p2wpkh_fresh", 1)]));
}
