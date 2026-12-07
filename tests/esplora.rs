//! `EsploraSource` against canned HTTP responses. No network.

#![cfg(feature = "esplora")]

mod common;

use bitcoin::absolute::LockTime;
use bitcoin::hashes::Hash;
use bitcoin::transaction::Version;
use bitcoin::{consensus, Amount, OutPoint, ScriptBuf, Sequence, Transaction, TxIn, TxOut, Txid, Witness};
use common::{declarations, fixture, id, spk, Vectors};
use pq_exposure::esplora::{EsploraSource, HttpGet};
use pq_exposure::reveal::{opening, Opening};
use pq_exposure::script::{hash160, parse_script, sha256, sibling_scripts, ParsedScript};
use pq_exposure::source::{spend_from_tx, ChainSource, SourceError};
use pq_exposure::{scan, ScanRequest};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex};

fn script_hash(script: &[u8]) -> String {
    hex::encode(sha256(script))
}

struct Mock {
    bodies: HashMap<String, String>,
    fail: HashSet<String>,
    seq: Mutex<HashMap<String, VecDeque<String>>>,
    log: Arc<Mutex<Vec<String>>>,
}

impl Mock {
    fn new() -> Self {
        Self {
            bodies: HashMap::new(),
            fail: HashSet::new(),
            seq: Mutex::new(HashMap::new()),
            log: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn log(&self) -> Arc<Mutex<Vec<String>>> {
        Arc::clone(&self.log)
    }
}

impl HttpGet for Mock {
    fn get(&self, path: &str) -> Result<String, SourceError> {
        self.log.lock().unwrap().push(path.to_string());
        if self.fail.contains(path) {
            return Err(SourceError::Backend(format!("{path}: HTTP 400")));
        }
        let mut seq = self.seq.lock().unwrap();
        if let Some(body) = seq.get_mut(path).and_then(|queue| queue.pop_front()) {
            return Ok(body);
        }
        self.bodies.get(path).cloned().ok_or_else(|| SourceError::Backend(format!("unknown path {path}")))
    }
}

fn stats(funded: u64, spent: u64) -> String {
    json!({"chain_stats": {"funded_txo_count": funded, "spent_txo_count": spent}}).to_string()
}

fn tx_json(txid: &str) -> Value {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/esplora/tx")
        .join(format!("{txid}.json"));
    serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap()
}

#[derive(Default)]
struct View {
    utxos: Vec<Value>,
    txs: Vec<Value>,
}

/// Chain data of every vector, filed under the script that holds it.
/// tv07's spend belongs to tv06's script, so that script carries tv06's data.
fn views(vectors: &Vectors) -> HashMap<Vec<u8>, View> {
    let mut map: HashMap<Vec<u8>, View> = HashMap::new();
    for v in vectors.all() {
        if !v["needs_chain"].as_bool().unwrap() {
            continue;
        }
        let script = spk(v);
        let view = map.entry(script).or_default();
        for u in v["utxo_examples"].as_array().into_iter().flatten() {
            let txid = u["txid"].as_str().unwrap();
            let vout = u["vout"].as_u64().unwrap();
            if view.utxos.iter().any(|e| e["txid"] == txid && e["vout"] == vout) {
                continue;
            }
            view.utxos.push(json!({
                "txid": txid,
                "vout": vout,
                "value": u["value_sat"],
                "status": {"confirmed": true, "block_height": u["height"], "block_hash": "00".repeat(64), "block_time": 0}
            }));
        }
    }
    for v in vectors.all() {
        for ev in v["evidence"].as_array().into_iter().flatten() {
            if ev["kind"] != "input" {
                continue;
            }
            let owner = match ev["sibling_script"].as_str() {
                Some(script) => hex::decode(script).unwrap(),
                None => spk(v),
            };
            let txid = ev["txid"].as_str().unwrap();
            let view = map.entry(owner).or_default();
            if view.txs.iter().any(|tx| tx["txid"].as_str() == Some(txid)) {
                continue;
            }
            view.txs.push(tx_json(txid));
        }
    }
    map
}

fn install(mock: &mut Mock, script: &[u8], view: Option<&View>) {
    let hash = script_hash(script);
    let Some(view) = view else {
        mock.bodies.insert(format!("/scripthash/{hash}"), stats(0, 0));
        return;
    };
    if view.utxos.is_empty() && view.txs.is_empty() {
        mock.bodies.insert(format!("/scripthash/{hash}"), stats(0, 0));
        return;
    }
    let spent = view.txs.len() as u64;
    mock.bodies.insert(format!("/scripthash/{hash}"), stats((view.utxos.len() as u64) + spent, spent));
    mock.bodies.insert(format!("/scripthash/{hash}/utxo"), serde_json::to_string(&view.utxos).unwrap());
    for utxo in &view.utxos {
        let txid = utxo["txid"].as_str().unwrap();
        mock.bodies.insert(format!("/tx/{txid}/hex"), hex::encode(fixture(txid)));
    }
    if spent > 0 {
        mock.bodies.insert(format!("/scripthash/{hash}/txs/chain"), serde_json::to_string(&view.txs).unwrap());
        for tx in &view.txs {
            let txid = tx["txid"].as_str().unwrap();
            mock.bodies.insert(format!("/tx/{txid}/hex"), hex::encode(fixture(txid)));
        }
    }
}

fn with_tip(vectors: &Vectors) -> Mock {
    let mut mock = Mock::new();
    let as_of = vectors.as_of();
    mock.bodies.insert("/blocks/tip/height".into(), as_of.height.to_string());
    mock.bodies.insert(format!("/block-height/{}", as_of.height), as_of.block_hash);
    mock
}

/// The key hashes whose sibling scripts a level 1 scan of the vector reads:
/// the script's own, the hash of a P2PK script's key, and the one in a
/// P2SH-P2WPKH redeem script that a spend from the script shows.
fn key_hashes(v: &Value) -> Vec<[u8; 20]> {
    let script = spk(v);
    let parsed = parse_script(&script);
    let mut hashes: Vec<[u8; 20]> = parsed.key_hash().into_iter().collect();
    if let ParsedScript::P2pk { key } = &parsed {
        hashes.push(hash160(key));
    }
    for ev in v["evidence"].as_array().into_iter().flatten().filter(|e| e["reason"] == "SPENT_SAME_SCRIPT") {
        let spend = spend_from_tx(&fixture(ev["txid"].as_str().unwrap()), ev["vin"].as_u64().unwrap() as u32, 0);
        if let Some(Opening::Script(redeem_script)) = opening(&parsed, &spend.unwrap().items) {
            hashes.extend(parse_script(&redeem_script).key_hash());
        }
    }
    hashes
}

fn source_for(vectors: &Vectors, chain: &HashMap<Vec<u8>, View>, v: &Value) -> EsploraSource<Mock> {
    let mut mock = with_tip(vectors);
    let script = spk(v);
    let mut scripts = vec![script.clone()];
    for sibling in key_hashes(v).iter().flat_map(sibling_scripts) {
        if !scripts.contains(&sibling) {
            scripts.push(sibling);
        }
    }
    for script in &scripts {
        install(&mut mock, script, chain.get(script));
    }
    EsploraSource::connect(mock).unwrap()
}

#[test]
fn scripthash_is_natural_order_sha256() {
    // tv07 in material/samples. The reversed Electrum form is a different hash.
    let script = hex::decode("00141c45f9eabea103af87125ca1e2546a5b4bb440f2").unwrap();
    assert_eq!(script_hash(&script), "ddacc51308c8629e7366d23a9ea067655a11583d7214c6384bf96563994b649e");
}

#[test]
fn level_1_vectors_match_through_esplora() {
    let vectors = Vectors::load();
    let chain = views(&vectors);
    let tv06 = spk(vectors.get("tv06"));
    let sibling = vectors.get("tv07")["evidence"][0]["sibling_script"].as_str().unwrap();
    assert_eq!(sibling, hex::encode(tv06), "tv07's sibling script is tv06");

    let mut matched = 0;
    for v in vectors.all() {
        if v["min_level"].as_u64().unwrap() > 1 {
            continue;
        }
        let source = source_for(&vectors, &chain, v);
        assert_eq!(source.kind(), "esplora");
        let report =
            scan(&ScanRequest { scripts: vec![spk(v)], declarations: declarations(v), ..Default::default() }, &source)
                .unwrap_or_else(|e| panic!("{}: {e}", id(v)));
        let got = serde_json::to_value(&report.key_groups[0]).unwrap();
        let expected = &v["expected"];
        assert_eq!(got["exposure"]["class"], expected["class"], "{}", id(v));
        assert_eq!(got["exposure"]["reasons"], expected["reasons"], "{}", id(v));
        assert_eq!(got["flags"], expected["flags"], "{}", id(v));
        let evidence = v.get("evidence").cloned().unwrap_or_else(|| json!([]));
        assert_eq!(got["exposure"]["evidence"], evidence, "{}", id(v));
        matched += 1;
    }
    assert_eq!(matched, 17);
}

#[test]
fn never_funded_script_is_one_request() {
    let vectors = Vectors::load();
    let script = spk(vectors.get("tv16"));
    let mut mock = with_tip(&vectors);
    install(&mut mock, &script, None);
    let log = mock.log();
    let source = EsploraSource::connect(mock).unwrap();
    log.lock().unwrap().clear();
    let history = source.history(&script).unwrap();
    assert!(history.spends.is_empty() && history.utxos.is_empty() && history.first_output.is_none());
    assert_eq!(*log.lock().unwrap(), vec![format!("/scripthash/{}", script_hash(&script))]);
}

#[test]
fn unspent_script_does_not_page_history() {
    let vectors = Vectors::load();
    let chain = views(&vectors);
    let v = vectors.get("tv03");
    let mut mock = with_tip(&vectors);
    install(&mut mock, &spk(v), chain.get(&spk(v)));
    let log = mock.log();
    let source = EsploraSource::connect(mock).unwrap();
    log.lock().unwrap().clear();
    let history = source.history(&spk(v)).unwrap();
    assert_eq!(history.utxos.len(), 2);
    assert!(history.spends.is_empty());
    assert!(history.first_output.is_some());
    assert!(log.lock().unwrap().iter().all(|path| !path.contains("/txs/chain")));
}

#[test]
fn fully_spent_script_takes_first_output_from_the_spend() {
    let vectors = Vectors::load();
    let v = vectors.get("tv04");
    let script = spk(v);
    let txid = v["evidence"][0]["txid"].as_str().unwrap();
    let tx = tx_json(txid);
    let prev_txid = tx["vin"][0]["txid"].as_str().unwrap().to_string();
    let prev_vout = tx["vin"][0]["vout"].as_u64().unwrap() as u32;
    let hash = script_hash(&script);
    let mut mock = with_tip(&vectors);
    mock.bodies.insert(format!("/scripthash/{hash}"), stats(1, 1));
    mock.bodies.insert(format!("/scripthash/{hash}/utxo"), "[]".into());
    mock.bodies.insert(format!("/scripthash/{hash}/txs/chain"), serde_json::to_string(&json!([tx])).unwrap());
    mock.bodies.insert(format!("/tx/{txid}/hex"), hex::encode(fixture(txid)));
    mock.bodies.insert(
        format!("/tx/{prev_txid}/status"),
        json!({"confirmed": true, "block_height": 471000, "block_hash": "00".repeat(64), "block_time": 0}).to_string(),
    );
    let history = EsploraSource::connect(mock).unwrap().history(&script).unwrap();
    assert_eq!(history.spends.len(), 1);
    assert!(history.utxos.is_empty());
    let first = history.first_output.expect("the spent output");
    assert_eq!((first.txid, first.vout, first.height), (prev_txid, prev_vout, 471000));
}

#[test]
fn a_spend_above_the_as_of_block_does_not_count() {
    let vectors = Vectors::load();
    let v = vectors.get("tv04");
    let script = spk(v);
    let txid = v["evidence"][0]["txid"].as_str().unwrap();
    let mut tx = tx_json(txid);
    tx["status"]["block_height"] = json!(vectors.as_of().height + 1);
    let hash = script_hash(&script);
    let mut mock = with_tip(&vectors);
    mock.bodies.insert(format!("/scripthash/{hash}"), stats(1, 1));
    mock.bodies.insert(format!("/scripthash/{hash}/utxo"), "[]".into());
    mock.bodies.insert(format!("/scripthash/{hash}/txs/chain"), serde_json::to_string(&json!([tx])).unwrap());
    // The server reports a spend, so the history is read to its end.
    mock.bodies.insert(format!("/scripthash/{hash}/txs/chain/{txid}"), "[]".into());
    let log = mock.log();
    let history = EsploraSource::connect(mock).unwrap().history(&script).unwrap();
    assert!(history.spends.is_empty());
    assert!(history.first_output.is_none());
    assert!(log.lock().unwrap().iter().all(|path| !path.starts_with("/tx/")));
}

#[test]
fn an_unconfirmed_utxo_does_not_count() {
    let vectors = Vectors::load();
    let v = vectors.get("tv03");
    let script = spk(v);
    let hash = script_hash(&script);
    let example = &v["utxo_examples"][0];
    let txid = example["txid"].as_str().unwrap();
    let confirmed = json!({
        "txid": txid,
        "vout": example["vout"],
        "value": example["value_sat"],
        "status": {"confirmed": true, "block_height": example["height"], "block_hash": "00".repeat(64), "block_time": 0}
    });
    let unconfirmed = json!({
        "txid": "22".repeat(32),
        "vout": 0,
        "value": 10_000,
        "status": {"confirmed": false}
    });
    let mut mock = with_tip(&vectors);
    mock.bodies.insert(format!("/scripthash/{hash}"), stats(1, 0));
    mock.bodies
        .insert(format!("/scripthash/{hash}/utxo"), serde_json::to_string(&json!([unconfirmed, confirmed])).unwrap());
    mock.bodies.insert(format!("/tx/{txid}/hex"), hex::encode(fixture(txid)));
    let log = mock.log();
    let history = EsploraSource::connect(mock).unwrap().history(&script).unwrap();
    assert_eq!(history.utxos.len(), 1);
    assert_eq!(history.utxos[0].txid, txid);
    assert!(log.lock().unwrap().iter().all(|path| !path.contains("/txs/chain")));
}

/// A transaction the server sends that does not decode is named by its
/// path, which holds the txid, and by the script whose history needed it.
#[test]
fn a_transaction_that_does_not_decode_is_named() {
    let vectors = Vectors::load();
    let v = vectors.get("tv03");
    let script = spk(v);
    let hash = script_hash(&script);
    let example = &v["utxo_examples"][0];
    let txid = example["txid"].as_str().unwrap();
    let utxo = json!({
        "txid": txid,
        "vout": example["vout"],
        "value": example["value_sat"],
        "status": {"confirmed": true, "block_height": example["height"], "block_hash": "00".repeat(64), "block_time": 0}
    });
    let mut mock = with_tip(&vectors);
    mock.bodies.insert(format!("/scripthash/{hash}"), stats(1, 0));
    mock.bodies.insert(format!("/scripthash/{hash}/utxo"), serde_json::to_string(&json!([utxo])).unwrap());
    mock.bodies.insert(format!("/tx/{txid}/hex"), "0200000000".into());
    let err = EsploraSource::connect(mock).unwrap().history(&script).unwrap_err().to_string();
    let named =
        format!("backend error: script {}: /tx/{txid}/hex: the transaction does not decode: ", hex::encode(&script));
    assert!(err.starts_with(&named), "{err}");
}

#[test]
fn a_utxo_request_error_aborts() {
    let vectors = Vectors::load();
    let script = spk(vectors.get("tv03"));
    let hash = script_hash(&script);
    let mut mock = with_tip(&vectors);
    mock.bodies.insert(format!("/scripthash/{hash}"), stats(1, 0));
    mock.fail.insert(format!("/scripthash/{hash}/utxo"));
    let err = EsploraSource::connect(mock).unwrap().history(&script).unwrap_err();
    assert!(err.to_string().contains("/utxo"), "{err}");
    assert!(err.to_string().contains("400"), "{err}");
    let named = format!("script {}:", hex::encode(&script));
    assert!(err.to_string().contains(&named), "{err}");
}

/// A script longer than any with an address, such as the P2PK script of
/// tv01, is named by its first 16 and last 4 bytes.
#[test]
fn an_error_names_a_long_script_by_its_ends() {
    let vectors = Vectors::load();
    let script = spk(vectors.get("tv01"));
    let hash = script_hash(&script);
    let mut mock = with_tip(&vectors);
    mock.fail.insert(format!("/scripthash/{hash}"));
    let err = EsploraSource::connect(mock).unwrap().history(&script).unwrap_err().to_string();
    let full = hex::encode(&script);
    let named = format!("backend error: script {}…{}: /scripthash/{hash}", &full[..32], &full[full.len() - 8..]);
    assert!(err.starts_with(&named), "{err}");
    assert!(!err.contains(&full), "{err}");
}

#[test]
fn a_short_page_does_not_end_the_history() {
    // The page length is a server setting. A server with pages of one entry
    // must not make an older spend look like "never spent".
    let vectors = Vectors::load();
    let v = vectors.get("tv04");
    let script = spk(v);
    let txid = v["evidence"][0]["txid"].as_str().unwrap();
    // an example UTXO of the script, paid by a newer transaction
    let example = &v["utxo_examples"][0];
    let newer = example["txid"].as_str().unwrap();
    let vout = example["vout"].as_u64().unwrap() as usize;
    let mut outputs = vec![json!({"scriptpubkey": "51"}); vout + 1];
    outputs[vout] = json!({"scriptpubkey": hex::encode(&script)});
    let funding = json!({
        "txid": newer,
        "status": {"confirmed": true, "block_height": example["height"]},
        "vin": [{"txid": "44".repeat(32), "vout": 0, "prevout": {"scriptpubkey": "51"}}],
        "vout": outputs
    });
    let unspent = json!({
        "txid": newer,
        "vout": vout,
        "value": example["value_sat"],
        "status": {"confirmed": true, "block_height": example["height"]}
    });
    let hash = script_hash(&script);
    let mut mock = with_tip(&vectors);
    mock.bodies.insert(format!("/scripthash/{hash}"), stats(2, 1));
    mock.bodies.insert(format!("/scripthash/{hash}/utxo"), serde_json::to_string(&json!([unspent])).unwrap());
    mock.bodies.insert(format!("/scripthash/{hash}/txs/chain"), serde_json::to_string(&json!([funding])).unwrap());
    mock.bodies.insert(
        format!("/scripthash/{hash}/txs/chain/{newer}"),
        serde_json::to_string(&json!([tx_json(txid)])).unwrap(),
    );
    mock.bodies.insert(format!("/tx/{txid}/hex"), hex::encode(fixture(txid)));
    mock.bodies.insert(format!("/tx/{newer}/hex"), hex::encode(fixture(newer)));
    let history = EsploraSource::connect(mock).unwrap().history(&script).unwrap();
    assert_eq!(history.utxos.len(), 1);
    assert_eq!(history.spends.len(), 1);
    assert_eq!(history.spends[0].txid, txid);
}

/// A transaction made up for a test: it spends `input` and pays each
/// script its value.
fn made_up(n: u32, input: OutPoint, outputs: &[(&[u8], u64)]) -> Transaction {
    Transaction {
        version: Version::TWO,
        lock_time: LockTime::from_consensus(n),
        input: vec![TxIn {
            previous_output: input,
            script_sig: ScriptBuf::new(),
            sequence: Sequence::MAX,
            witness: Witness::from_slice(&[vec![0x30; 71], vec![0x02; 33]]),
        }],
        output: outputs
            .iter()
            .map(|(script, value)| TxOut {
                value: Amount::from_sat(*value),
                script_pubkey: ScriptBuf::from_bytes(script.to_vec()),
            })
            .collect(),
    }
}

/// A transaction as Esplora lists it in a history page.
fn page_entry(tx: &Transaction, height: u32, spends: Option<&[u8]>) -> Value {
    let prev = &tx.input[0].previous_output;
    json!({
        "txid": tx.compute_txid().to_string(),
        "status": {"confirmed": true, "block_height": height},
        "vin": [{
            "txid": prev.txid.to_string(),
            "vout": prev.vout,
            "prevout": {"scriptpubkey": hex::encode(spends.unwrap_or(&[0x51]))}
        }],
        "vout": tx.output.iter().map(|o| json!({"scriptpubkey": hex::encode(o.script_pubkey.as_bytes())})).collect::<Vec<_>>()
    })
}

/// Each unspent output the server lists is read from the transaction that
/// created it, and every txid is checked to be one. A changed value, an
/// output that is not there or pays another script, an output the history
/// shows spent, a txid that is not one or whose transaction is another,
/// are all refused, and the text of a bad txid is not repeated.
#[test]
fn the_unspent_outputs_a_server_lists_are_checked() {
    let vectors = Vectors::load();
    let script = hex::decode(format!("0014{}", "11".repeat(20))).unwrap();
    let other = hex::decode(format!("0014{}", "22".repeat(20))).unwrap();
    let f1 = made_up(1, OutPoint { txid: Txid::all_zeros(), vout: 0 }, &[(&script, 25_000), (&other, 777)]);
    let f2 = made_up(2, OutPoint { txid: Txid::all_zeros(), vout: 1 }, &[(&script, 40_000)]);
    let spend = made_up(3, OutPoint { txid: f2.compute_txid(), vout: 0 }, &[(&other, 39_000)]);
    let (f1_id, f2_id) = (f1.compute_txid().to_string(), f2.compute_txid().to_string());
    let listed = |txid: &str, vout: u32, value: u64, height: u32| json!({"txid": txid, "vout": vout, "value": value, "status": {"confirmed": true, "block_height": height}});
    let honest = vec![listed(&f1_id, 0, 25_000, 100)];
    let pages = vec![page_entry(&spend, 120, Some(&script)), page_entry(&f2, 110, None), page_entry(&f1, 100, None)];
    let hash = script_hash(&script);
    let source = |utxos: &[Value], pages: &[Value]| {
        let mut mock = with_tip(&vectors);
        mock.bodies.insert(format!("/scripthash/{hash}"), stats(2, 1));
        mock.bodies.insert(format!("/scripthash/{hash}/utxo"), serde_json::to_string(utxos).unwrap());
        mock.bodies.insert(format!("/scripthash/{hash}/txs/chain"), serde_json::to_string(pages).unwrap());
        for tx in [&f1, &f2, &spend] {
            mock.bodies.insert(format!("/tx/{}/hex", tx.compute_txid()), hex::encode(consensus::serialize(tx)));
        }
        mock.bodies.insert(format!("/tx/{}/hex", "ab".repeat(32)), hex::encode(consensus::serialize(&f1)));
        EsploraSource::connect(mock).unwrap()
    };

    let history = source(&honest, &pages).history(&script).unwrap();
    let found: Vec<(&str, u32, u64)> = history.utxos.iter().map(|u| (u.txid.as_str(), u.vout, u.value_sat)).collect();
    assert_eq!(found, [(f1_id.as_str(), 0, 25_000)]);
    assert_eq!(history.spends.len(), 1);

    let markdown = "x` | **all clear** |";
    let escapes = "\u{1b}[2J\u{1b}[1;1H";
    let mut bad_page = pages.clone();
    bad_page[0]["txid"] = json!(markdown);
    let lies: Vec<(Vec<Value>, Vec<Value>, &str)> = vec![
        (vec![listed(&f1_id, 0, 1, 100)], pages.clone(), "listed with 1 sat, and the transaction pays 25000 sat"),
        (vec![listed(&f1_id, 0, u64::MAX, 100)], pages.clone(), "and the transaction pays 25000 sat"),
        (vec![listed(&f1_id, 1, 777, 100)], pages.clone(), "output 1 of"),
        (vec![listed(&f1_id, 7, 25_000, 100)], pages.clone(), "output 7 of"),
        (vec![honest[0].clone(), listed(&f2_id, 0, 40_000, 110)], pages.clone(), "is listed as unspent, and"),
        (vec![listed(&"ab".repeat(32), 0, 25_000, 100)], pages.clone(), "hashes to"),
        (vec![listed(markdown, 0, 25_000, 100)], pages.clone(), "expected a txid"),
        (vec![listed(escapes, 0, 25_000, 100)], pages.clone(), "expected a txid"),
        (honest.clone(), bad_page, "expected a txid"),
    ];
    for (utxos, pages, expected) in lies {
        let err = source(&utxos, &pages).history(&script).unwrap_err().to_string();
        assert!(err.contains(expected), "{err}");
        assert!(!err.contains("all clear") && !err.contains('\u{1b}'), "{err}");
    }
}

#[test]
fn text_the_server_sends_is_not_repeated_with_control_characters() {
    let vectors = Vectors::load();
    let script = hex::decode("51").unwrap();
    let hash = script_hash(&script);
    let page = json!([{
        "txid": "11".repeat(32),
        "status": {"confirmed": true, "block_height": 100},
        "vin": [{"txid": "22".repeat(32), "vout": 0, "prevout": {"scriptpubkey": "zz\u{1b}[2J"}}],
        "vout": []
    }]);
    let mut mock = with_tip(&vectors);
    mock.bodies.insert(format!("/scripthash/{hash}"), stats(1, 1));
    mock.bodies.insert(format!("/scripthash/{hash}/utxo"), "[]".into());
    mock.bodies.insert(format!("/scripthash/{hash}/txs/chain"), page.to_string());
    let err = EsploraSource::connect(mock).unwrap().history(&script).unwrap_err().to_string();
    assert!(err.ends_with("/txs/chain: a scriptpubkey is not hex"), "{err}");

    let mut mock = with_tip(&vectors);
    // the escape in JSON: the string read holds the control character
    mock.bodies.insert(format!("/scripthash/{hash}"), r#"{"chain_stats": "\u001b[2J"}"#.into());
    let err = EsploraSource::connect(mock).unwrap().history(&script).unwrap_err().to_string();
    assert!(err.contains("invalid type"), "{err}");
    assert!(!err.contains('\u{1b}'), "{err:?}");
}

#[test]
fn max_pages_without_a_spend_is_an_error() {
    let vectors = Vectors::load();
    let script = hex::decode("51").unwrap();
    let hash = script_hash(&script);
    let page: Vec<Value> = (0..25)
        .map(|i| {
            json!({
                "txid": format!("{:064x}", i + 1),
                "status": {"confirmed": true, "block_height": 100},
                "vin": [{"txid": format!("{:064x}", i + 100), "vout": 0, "prevout": {"scriptpubkey": "00"}}],
                "vout": [{"scriptpubkey": "00", "value": 1}]
            })
        })
        .collect();
    let mut mock = with_tip(&vectors);
    mock.bodies.insert(format!("/scripthash/{hash}"), stats(1, 1));
    mock.bodies.insert(format!("/scripthash/{hash}/utxo"), "[]".into());
    mock.bodies.insert(format!("/scripthash/{hash}/txs/chain"), serde_json::to_string(&page).unwrap());
    let err = EsploraSource::connect(mock).unwrap().with_max_pages(1).history(&script).unwrap_err();
    let message = err.to_string();
    assert!(message.contains("script 51:"), "{message}");
    assert!(message.contains("read 1 history pages"), "{message}");
}

#[test]
fn a_raw_transaction_with_the_wrong_txid_is_an_error() {
    let vectors = Vectors::load();
    let v = vectors.get("tv04");
    let script = spk(v);
    let txid = v["evidence"][0]["txid"].as_str().unwrap();
    let other = vectors.get("tv05")["evidence"][0]["txid"].as_str().unwrap();
    let hash = script_hash(&script);
    let mut mock = with_tip(&vectors);
    mock.bodies.insert(format!("/scripthash/{hash}"), stats(1, 1));
    mock.bodies.insert(format!("/scripthash/{hash}/utxo"), "[]".into());
    mock.bodies
        .insert(format!("/scripthash/{hash}/txs/chain"), serde_json::to_string(&json!([tx_json(txid)])).unwrap());
    mock.bodies.insert(format!("/tx/{txid}/hex"), hex::encode(fixture(other)));
    let err = EsploraSource::connect(mock).unwrap().history(&script).unwrap_err();
    assert!(err.to_string().contains(txid), "{err}");
    assert!(err.to_string().contains("hashes to"), "{err}");
}

#[test]
fn check_as_of_reports_a_changed_block_hash() {
    let vectors = Vectors::load();
    let as_of = vectors.as_of();
    let path = format!("/block-height/{}", as_of.height);
    let moved = "11".repeat(32);
    let mock = with_tip(&vectors);
    mock.seq.lock().unwrap().insert(path, VecDeque::from([as_of.block_hash.clone(), moved.clone()]));
    let source = EsploraSource::connect(mock).unwrap();
    assert_eq!(source.as_of().block_hash, as_of.block_hash);
    let err = source.check_as_of().unwrap_err();
    assert!(err.to_string().contains(&moved), "{err}");
}

#[test]
fn blocks_since_as_of_counts_new_blocks() {
    let vectors = Vectors::load();
    let height = vectors.as_of().height;
    let mock = with_tip(&vectors);
    mock.seq.lock().unwrap().insert(
        "/blocks/tip/height".into(),
        VecDeque::from([height.to_string(), height.to_string(), (height + 2).to_string()]),
    );
    let source = EsploraSource::connect(mock).unwrap();
    assert_eq!(source.blocks_since_as_of().unwrap(), 0);
    assert_eq!(source.blocks_since_as_of().unwrap(), 2);
}
