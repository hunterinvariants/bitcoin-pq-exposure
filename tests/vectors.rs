//! The classifier against the spec's test vectors.

mod common;

use common::{declarations, id, load_chain, load_outside, spk, strings, Vectors};
use pq_exposure::script::parse_script;
use pq_exposure::{scan, KeyGroup, OutputEntry, ScanRequest};
use serde_json::{json, to_value, Value};
use std::collections::BTreeSet;

#[test]
fn script_layer_matches_every_vector() {
    let vectors = Vectors::load();
    assert_eq!(vectors.all().len(), 19);
    for v in vectors.all() {
        let parsed = parse_script(&spk(v));
        let expected = &v["expected"];
        assert_eq!(parsed.type_name(), expected["script_type"], "{}", id(v));
        match parsed.type_reason() {
            Some(reason) => assert!(strings(&expected["reasons"]).contains(&reason.to_string()), "{}", id(v)),
            None => assert!(parsed.is_hashed(), "{}", id(v)),
        }
    }
}

/// Each vector is one script scanned on its own, with only the chain data
/// that belongs to it: its own and that of the other scripts of its key
/// named in `outside_examples`.
#[test]
fn level_1_scan_reproduces_the_vectors() {
    let vectors = Vectors::load();
    let (mut matched, mut beyond_level_1, mut with_outside) = (0, 0, 0);
    for v in vectors.all() {
        let mut source = vectors.source();
        load_chain(&mut source, v);
        load_outside(&mut source, v);
        let request = ScanRequest { scripts: vec![spk(v)], declarations: declarations(v), ..Default::default() };
        let report = scan(&request, &source).unwrap_or_else(|e| panic!("{}: {e}", id(v)));
        assert_eq!(report.key_groups.len(), 1, "{}", id(v));
        let group = &report.key_groups[0];
        let got = to_value(group).unwrap();
        let expected = &v["expected"];

        if v["min_level"].as_u64().unwrap() > 1 {
            // tv09, tv10: without a chain-wide key index a lone script shows no reveal
            assert_eq!(got["exposure"]["class"], "spend_only", "{}", id(v));
            assert_eq!(got["exposure"]["reasons"], json!(["HASHED_NEVER_SHOWN"]), "{}", id(v));
            assert_eq!(got["exposure"]["evidence"], json!([]), "{}", id(v));
            beyond_level_1 += 1;
            continue;
        }
        assert_eq!(got["exposure"]["class"], expected["class"], "{}", id(v));
        assert_eq!(got["exposure"]["reasons"], expected["reasons"], "{}", id(v));
        assert_eq!(got["flags"], expected["flags"], "{}", id(v));
        assert_eq!(got["scenarios"], expected["scenarios"], "{}", id(v));
        let evidence = v.get("evidence").cloned().unwrap_or_else(|| json!([]));
        assert_eq!(got["exposure"]["evidence"], evidence, "{}", id(v));
        let examples = v["utxo_examples"].as_array().map_or(0, Vec::len);
        let (outside, own): (Vec<_>, Vec<_>) = report.outputs.iter().partition(|o| o.outside_scan_set);
        assert_eq!(own.len(), examples, "{}", id(v));
        for output in &report.outputs {
            assert_eq!(output.key_group, group.id, "{}", id(v));
        }
        for output in own {
            assert_eq!(output.script_type, expected["script_type"], "{}", id(v));
        }
        with_outside += check_outside(v, group, &outside) as usize;
        matched += 1;
    }
    assert_eq!((matched, beyond_level_1, with_outside), (17, 2, 4));
}

/// The outputs a lone scan reports outside the scan set are the vector's
/// outside examples, on scripts other than its own. Returns whether there
/// are any.
fn check_outside(v: &Value, group: &KeyGroup, outside: &[&OutputEntry]) -> bool {
    let examples = v["outside_examples"].as_array().cloned().unwrap_or_default();
    let field = |u: &Value, name: &str| u[name].as_str().unwrap().to_string();
    let want: BTreeSet<(String, String)> =
        examples.iter().map(|u| (format!("{}:{}", field(u, "txid"), u["vout"]), field(u, "script_pubkey"))).collect();
    let got: BTreeSet<(String, String)> =
        outside.iter().map(|o| (o.outpoint.clone(), o.script_pubkey.clone())).collect();
    assert_eq!(got, want, "{}", id(v));
    let Some(totals) = &group.outside_scan_set else {
        assert!(examples.is_empty(), "{}", id(v));
        return false;
    };
    let scripts: BTreeSet<String> = examples.iter().map(|u| field(u, "script_pubkey")).collect();
    assert!(!scripts.contains(v["script_pubkey"].as_str().unwrap()), "{}", id(v));
    assert_eq!(totals.scripts.iter().cloned().collect::<BTreeSet<_>>(), scripts, "{}", id(v));
    assert_eq!(totals.utxos, examples.len(), "{}", id(v));
    let value: u64 = examples.iter().map(|u| u["value_sat"].as_u64().unwrap()).sum();
    assert_eq!(totals.value_sat, value, "{}", id(v));
    true
}

#[test]
fn revealed_witness_script_gives_key_counts() {
    let vectors = Vectors::load();
    let v = vectors.get("tv08");
    let mut source = vectors.source();
    load_chain(&mut source, v);
    let report = scan(&common::request(&[spk(v)]), &source).unwrap();
    let attributes = report.key_groups[0].attributes.expect("the 3-of-5 script was revealed");
    assert_eq!((attributes.keys_required, attributes.keys_total), (3, 5));
    assert_eq!(report.key_groups[0].exposure.exposed_since_height, Some(899592));
}

#[test]
fn report_uses_the_spec_field_names() {
    let vectors = Vectors::load();
    let v = vectors.get("tv07");
    let mut source = vectors.source();
    load_chain(&mut source, v);
    let report: Value = to_value(scan(&common::request(&[spk(v)]), &source).unwrap()).unwrap();
    // the exposure vectors of 0.1.0 still apply: sections 4 to 8 did not change
    assert_eq!(report["spec_version"], "0.5.0");
    assert_eq!(report["scenario_set"], "2026-12");
    assert_eq!(report["as_of"]["height"], 978700);
    assert_eq!(report["backend"], json!({"kind": "memory", "detection_level": 1}));
    assert_eq!(report["outputs"][0]["outpoint"], "ea05ae48db1f0186dbb722063cecbcaea3f23ce4c785f3a7b112aa794c1e0d40:0");
    assert_eq!(report["outputs"][0]["value_sat"], 560);
    let group = &report["key_groups"][0];
    assert!(group["id"].as_str().unwrap().starts_with("kg_") && group["id"].as_str().unwrap().len() == 19);
    assert_eq!(group["attributes"], json!({"keys_required": 1, "keys_total": 1}));
    assert_eq!(
        report["summary"]["by_class"]["at_rest_by_history"],
        json!({"key_groups": 1, "utxos": 1, "value_sat": 560})
    );
}
