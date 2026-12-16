//! The cost model and the plan against `spec/test-vectors/plan-v0.2.json`,
//! and a plan made by a real scan of the exposure vectors.

mod common;

use bitcoin::consensus;
use bitcoin::Transaction;
use common::{declarations, fixture, load_chain, spk, Vectors};
use pq_exposure::plan::{
    self, transaction_weight, vbytes, Action, Feerate, InputKind, Item, PlanGroup, PlanUtxo, Planning, Registry,
};
use pq_exposure::source::{MemorySource, Utxo};
use pq_exposure::taxonomy::{ExposureClass, PlanCode};
use pq_exposure::{scan, Declaration, KeyGroup, Report, ScanRequest, Target};
use serde_json::{json, to_value, Value};
use std::path::PathBuf;

fn spec_file(path: &str) -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("spec").join(path);
    serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap()
}

fn plan_vectors() -> Value {
    spec_file("test-vectors/plan-v0.2.json")
}

fn bytes(v: &Value) -> Vec<u8> {
    hex::decode(v.as_str().unwrap()).unwrap()
}

/// An input kind as the vector file writes it.
fn input_kind(v: &Value) -> InputKind {
    let key_bytes = || v["key_bytes"].as_u64().unwrap() as usize;
    match v["kind"].as_str().unwrap() {
        "p2pk" => InputKind::P2pk,
        "p2pkh" => InputKind::P2pkh { key_bytes: key_bytes() },
        "p2wpkh" => InputKind::P2wpkh { key_bytes: key_bytes() },
        "p2sh_p2wpkh" => InputKind::P2shP2wpkh { key_bytes: key_bytes() },
        "p2sh" => InputKind::P2sh { redeem_script: bytes(&v["redeem_script"]) },
        "p2sh_p2wsh" => InputKind::P2shP2wsh { witness_script: bytes(&v["witness_script"]) },
        "p2wsh" => InputKind::P2wsh { witness_script: bytes(&v["witness_script"]) },
        "p2tr_key_path" => InputKind::P2trKeyPath,
        "bare_multisig" => InputKind::BareMultisig { required: v["required"].as_u64().unwrap() as u8 },
        other => panic!("unknown input kind {other}"),
    }
}

fn planning(feerate: &str) -> Planning {
    Planning { registry: Registry::builtin(), feerate: feerate.parse().unwrap() }
}

#[test]
fn the_builtin_registry_is_the_published_one() {
    let file: Registry = serde_json::from_value(spec_file("registry/2026-12.json")).unwrap();
    file.check().unwrap();
    assert_eq!(file, Registry::builtin());
    assert_eq!(plan_vectors()["registry_version"], "2026-12");
}

#[test]
fn a_registry_file_with_unknown_fields_is_refused() {
    let mut file = spec_file("registry/2026-12.json");
    file["entries"][0]["fee_discount"] = json!(1);
    assert!(serde_json::from_value::<Registry>(file).is_err());
}

/// Every input vector is a real input: the template with its real signature
/// lengths weighs what the input weighs, and with the largest signatures what
/// the vector says.
#[test]
fn templates_match_real_inputs() {
    let vectors = plan_vectors();
    let inputs = vectors["inputs"].as_array().unwrap();
    assert_eq!(inputs.len(), 10);
    for v in inputs {
        let name = v["id"].as_str().unwrap();
        let raw = fixture(v["txid"].as_str().unwrap());
        let tx: Transaction = consensus::deserialize(&raw).unwrap();
        assert_eq!(tx.compute_txid().to_string(), v["txid"].as_str().unwrap(), "{name}");
        let txin = &tx.input[v["vin"].as_u64().unwrap() as usize];
        let script_sig = txin.script_sig.len();
        let base = 32 + 4 + plan::compact_size(script_sig) + script_sig + 4;
        let witness = if txin.witness.is_empty() { 0 } else { txin.witness.size() };
        let measured = (4 * base + witness) as u64;
        assert_eq!(measured, v["weight_seen"].as_u64().unwrap(), "{name}");

        let template = input_kind(&v["input"]).template().unwrap_or_else(|| panic!("{name}: no template"));
        let mut seen = v["signature_bytes_seen"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as usize);
        let with_seen = template.weight_with(|item| match item {
            Item::Bytes(n) => n,
            _ => seen.next().unwrap(),
        });
        assert_eq!(with_seen.weight(), measured, "{name}");
        assert_eq!(seen.next(), None, "{name}: every signature is used");
        assert_eq!(template.weight().weight(), v["weight"].as_u64().unwrap(), "{name}");
    }
}

#[test]
fn transactions_match_the_vectors() {
    let registry = Registry::builtin();
    for v in plan_vectors()["transactions"].as_array().unwrap() {
        let name = v["id"].as_str().unwrap();
        let target = registry.entries.iter().find(|e| e.id == v["target"].as_str().unwrap()).unwrap();
        let mut inputs = Vec::new();
        for i in v["inputs"].as_array().unwrap() {
            let weight = input_kind(&i["input"]).template().unwrap().weight();
            inputs.extend(std::iter::repeat_n(weight, i["count"].as_u64().unwrap_or(1) as usize));
        }
        let weight = transaction_weight(&inputs, target.output_script_bytes.unwrap());
        assert_eq!(weight, v["weight"].as_u64().unwrap(), "{name}");
        assert_eq!(vbytes(weight), v["vbytes"].as_u64().unwrap(), "{name}");
    }
}

fn plan_groups(case: &Value) -> Vec<PlanGroup> {
    let mut groups = Vec::new();
    for g in case["groups"].as_array().unwrap() {
        let mut utxos = Vec::new();
        for u in g["utxos"].as_array().unwrap() {
            let kind = u.get("input").map(input_kind);
            let value_sat = u["value_sat"].as_u64().unwrap();
            if let Some(count) = u.get("count") {
                let prefix = u["txid_prefix"].as_str().unwrap();
                for n in 0..count.as_u64().unwrap() {
                    let txid = format!("{prefix}{n:0width$x}", width = 64 - prefix.len());
                    utxos.push(PlanUtxo { txid, vout: 0, value_sat, kind: kind.clone() });
                }
            } else {
                let (txid, vout) = u["outpoint"].as_str().unwrap().split_once(':').unwrap();
                utxos.push(PlanUtxo { txid: txid.into(), vout: vout.parse().unwrap(), value_sat, kind });
            }
        }
        let class = [
            ExposureClass::AtRestByType,
            ExposureClass::AtRestByHistory,
            ExposureClass::AtRestDeclared,
            ExposureClass::SpendOnly,
            ExposureClass::NotApplicable,
            ExposureClass::Unknown,
        ]
        .into_iter()
        .find(|c| c.as_str() == g["class"].as_str().unwrap())
        .unwrap();
        groups.push(PlanGroup {
            id: g["id"].as_str().unwrap().into(),
            class,
            keys_total: g["keys_total"].as_u64().map(|n| n as u8),
            utxos,
        });
    }
    groups
}

#[test]
fn plans_match_the_vectors() {
    for case in plan_vectors()["plans"].as_array().unwrap() {
        let name = case["id"].as_str().unwrap();
        let rate = Feerate::from_sat_per_kvb(case["feerate_sat_kvb"].as_u64().unwrap()).unwrap();
        let groups = plan_groups(case);
        let answers = plan::plan(&groups, &Planning { registry: Registry::builtin(), feerate: rate });
        for (want, got) in case["expected"].as_array().unwrap().iter().zip(&answers) {
            assert_eq!(want["id"], got.id.as_str(), "{name}");
            let flags = if got.uneconomic { json!(["UNECONOMIC"]) } else { json!([]) };
            assert_eq!(flags, want["flags"], "{name} {}", got.id);
            assert_eq!(to_value(&got.options).unwrap(), want["options"], "{name} {}", got.id);
            assert_eq!(to_value(&got.plan).unwrap(), want["plan"], "{name} {}", got.id);
        }
        assert_eq!(answers.len(), case["expected"].as_array().unwrap().len(), "{name}");
    }
}

/// Scans the named exposure vectors together, with a plan.
fn scan_vectors(ids: &[&str], feerate: &str) -> Report {
    let vectors = Vectors::load();
    let mut source = vectors.source();
    let mut request = ScanRequest { plan: Some(planning(feerate)), ..Default::default() };
    for id in ids {
        let v = vectors.get(id);
        load_chain(&mut source, v);
        request.scripts.push(spk(v));
        // a vector's declaration is about its own script
        let own = declarations(v).into_iter().map(|d| Declaration { target: Target::Script(spk(v)), ..d });
        request.declarations.extend(own);
    }
    scan(&request, &source).unwrap()
}

fn only_group(report: &Report) -> &KeyGroup {
    assert_eq!(report.key_groups.len(), 1);
    &report.key_groups[0]
}

#[test]
fn the_example_of_the_spec_is_held_as_uneconomic() {
    // tv07: 560 sat on a P2WPKH script whose key a sibling spend showed
    let report = scan_vectors(&["tv07"], "6");
    let g = only_group(&report);
    assert_eq!(
        to_value(&g.options[0]).unwrap(),
        json!({"target": "p2wpkh_fresh", "status": "standard", "cost_basis": "exact", "transactions": 1, "est_vbytes": 110, "fee_sat": 660})
    );
    assert_eq!(to_value(&g.plan).unwrap(), json!({"action": "hold", "codes": ["HOLD_UNECONOMIC"]}));
    assert_eq!(to_value(&g.flags).unwrap(), json!(["UNECONOMIC"]));
    let report = to_value(&report).unwrap();
    assert_eq!(report["registry_version"], "2026-12");
    assert_eq!(report["parameters"], json!({"feerate_sat_vb": 6}));
    assert_eq!(report["summary"]["by_action"], json!({"hold": {"key_groups": 1, "utxos": 1, "value_sat": 560}}));
}

/// The plan is made for the scan set. Coins of the group's keys outside it
/// are named by a code, whatever the action, and stay out of the options
/// and the totals per action.
#[test]
fn coins_outside_the_scan_set_are_named_and_not_planned() {
    let vectors = Vectors::load();
    let mut source = vectors.source();
    for id in ["tv06", "tv07"] {
        load_chain(&mut source, vectors.get(id));
    }
    let (tv06, tv07) = (spk(vectors.get("tv06")), spk(vectors.get("tv07")));
    let plan_of = |script: &[u8], source: &MemorySource, feerate: &str| {
        let request =
            ScanRequest { scripts: vec![script.to_vec()], plan: Some(planning(feerate)), ..Default::default() };
        scan(&request, source).unwrap()
    };

    // tv07 holds 560 sat, tv06 outside it 1092
    let report = plan_of(&tv07, &source, "6");
    let g = only_group(&report);
    assert_eq!(to_value(&g.plan).unwrap(), json!({"action": "hold", "codes": ["HOLD_UNECONOMIC", "OUTSIDE_SCAN_SET"]}));
    assert_eq!(g.options[0].fee_sat, Some(660), "the sweep of the scan set's one output");
    let json = to_value(&report).unwrap();
    assert_eq!(json["summary"]["by_action"], json!({"hold": {"key_groups": 1, "utxos": 1, "value_sat": 560}}));

    // tv06 is swept, and tv07's output is left to a scan that includes it
    let report = plan_of(&tv06, &source, "1");
    let plan = only_group(&report).plan.clone().unwrap();
    assert_eq!((plan.action, plan.codes), (Action::Sweep, vec![PlanCode::ExposedAtRest, PlanCode::OutsideScanSet]));

    // tv07 without its own output holds nothing in the scan set
    let mut without = vectors.source();
    load_chain(&mut without, vectors.get("tv06"));
    let report = plan_of(&tv07, &without, "6");
    assert_eq!(
        to_value(&only_group(&report).plan).unwrap(),
        json!({"action": "none", "codes": ["NO_UTXO", "OUTSIDE_SCAN_SET"]})
    );

    // scanned together, there is nothing outside
    let request = ScanRequest { scripts: vec![tv06, tv07], plan: Some(planning("1")), ..Default::default() };
    let codes = &only_group(&scan(&request, &source).unwrap()).plan.clone().unwrap().codes;
    assert!(!codes.contains(&PlanCode::OutsideScanSet));
}

#[test]
fn a_revealed_script_is_sized_from_its_spend() {
    // tv08: a P2WSH whose 3-of-5 witness script was shown, holding 130,010 BTC and 546 sat
    let g = scan_vectors(&["tv08"], "10").key_groups[0].clone();
    let spend: Transaction =
        consensus::deserialize(&fixture("7910fdb3063ddd617eee659bfba1852f2e68be80e4e772590be3bcfe2ac944a4")).unwrap();
    let witness_script = spend.input[0].witness.last().unwrap().to_vec();
    let template = InputKind::P2wsh { witness_script }.template().unwrap();
    let input = template.weight();
    let weight = transaction_weight(&[input, input], 34);
    let plan = g.plan.unwrap();
    assert_eq!(plan.target.as_deref(), Some("p2wsh_fresh"), "three keys and more need a script target");
    assert_eq!(plan.rank, Some(1));
    assert!(g.options.iter().all(|o| o.target != "p2wpkh_fresh"));
    assert_eq!(g.options[0].est_vbytes, Some(vbytes(weight)));
    assert_eq!(g.options[0].fee_sat, Some(10 * vbytes(weight)));
}

#[test]
fn the_key_length_comes_from_wherever_the_key_was_seen() {
    // tv09 is the P2PKH script of the uncompressed key in tv01's P2PK output
    let report = scan_vectors(&["tv01", "tv09"], "1");
    let g = only_group(&report);
    assert_eq!(g.exposure.class, ExposureClass::AtRestByType);
    let p2pk = InputKind::P2pk.template().unwrap().weight();
    let p2pkh = InputKind::P2pkh { key_bytes: 65 }.template().unwrap().weight();
    let weight = transaction_weight(&[p2pk, p2pk, p2pkh, p2pkh], 22);
    assert_eq!(g.options[0].est_vbytes, Some(vbytes(weight)));

    // a P2PKH key that was never shown has no known length
    let report = scan_vectors(&["tv11"], "1");
    let g = only_group(&report);
    assert_eq!(to_value(&g.plan).unwrap(), json!({"action": "hold", "codes": ["HOLD_NOT_EXPOSED"]}));
    assert!(g.options.iter().all(|o| o.est_vbytes.is_none()));
}

#[test]
fn a_declared_key_is_swept_after_the_public_ones() {
    // tv13 holds far more than tv04, but its exposure is only declared
    let report = scan_vectors(&["tv04", "tv13", "tv14"], "2");
    let by_script = |prefix: &str| report.key_groups.iter().find(|g| g.scripts[0].starts_with(prefix)).unwrap();
    let declared = by_script("0014");
    let public = by_script("76a9");
    let hidden = by_script("a914");
    assert!(declared.value_sat > public.value_sat);
    assert_eq!(public.plan.as_ref().unwrap().rank, Some(1));
    assert_eq!(declared.plan.as_ref().unwrap().rank, Some(2));
    // tv14: a P2SH whose script is unknown can go only to a target for any script
    assert_eq!(to_value(&hidden.plan).unwrap(), json!({"action": "hold", "codes": ["HOLD_NOT_EXPOSED"]}));
    assert_eq!(hidden.options[0].target, "p2wsh_fresh");
    assert!(hidden.options.iter().all(|o| o.est_vbytes.is_none()));
    let summary = to_value(&report.summary.by_action).unwrap();
    assert_eq!(summary["sweep"]["key_groups"], 2);
    assert_eq!(summary["sweep"]["transactions"], 2);
    assert!(summary["sweep"].get("size_unknown").is_none());
}

/// The cost model has no input for a bare script of no standard shape. Its
/// key is at rest all the same, so the group is swept without a size.
#[test]
fn a_key_under_a_check_in_another_bare_script_is_swept_without_a_size() {
    let vectors = Vectors::load();
    let p2pk = spk(vectors.get("tv01"));
    let other = [&[0x41][..], &p2pk[1..66], &[0xad, 0x51]].concat();
    let mut source = vectors.source();
    source.add_utxo(&other, Utxo { txid: "11".repeat(32), vout: 0, value_sat: 10_000, height: 200_000 });
    let request = ScanRequest { scripts: vec![other], plan: Some(planning("1")), ..Default::default() };
    let report = scan(&request, &source).unwrap();
    let g = only_group(&report);
    assert_eq!(g.exposure.class, ExposureClass::AtRestByType);
    assert_eq!(
        to_value(&g.plan).unwrap(),
        json!({"action": "sweep", "codes": ["EXPOSED_AT_REST", "SIZE_UNKNOWN"], "rank": 1, "target": "p2wsh_fresh"}),
        "without keys_total only a target for any script takes it"
    );
    assert!(g.options.iter().all(|o| o.est_vbytes.is_none() && o.fee_sat.is_none()));
    assert_eq!(to_value(&report).unwrap()["summary"]["by_action"]["sweep"]["size_unknown"], 1);
}

#[test]
fn without_a_feerate_the_report_covers_exposure_only() {
    let vectors = Vectors::load();
    let mut source = vectors.source();
    load_chain(&mut source, vectors.get("tv07"));
    let report = scan(&ScanRequest { scripts: vec![spk(vectors.get("tv07"))], ..Default::default() }, &source).unwrap();
    let json = to_value(&report).unwrap();
    for field in ["registry_version", "parameters"] {
        assert!(json.get(field).is_none(), "{field}");
    }
    assert!(json["key_groups"][0].get("options").is_none());
    assert!(json["key_groups"][0].get("plan").is_none());
    assert!(json["summary"].get("by_action").is_none());
    assert_eq!(json["key_groups"][0]["flags"], json!([]), "UNECONOMIC needs a feerate");
}

#[test]
fn unknown_witness_outputs_do_not_change_existing_sweep_plans() {
    let vectors = Vectors::load();
    let known = vectors.get("tv04");
    let baseline = scan_vectors(&["tv04"], "2");
    let expected = only_group(&baseline);

    assert_eq!(expected.plan.as_ref().unwrap().action, Action::Sweep);

    let scripts = [
        // BIP 360 example.
        spk(vectors.get("tv18")),
        // Golditree bip-p2staddr.md, valid address vector 4.
        hex::decode("522056503ced35b98d06ed13831dfd265977969af1cb5ef75342f1f388c452750e91").unwrap(),
    ];

    for script in scripts {
        let mut source = vectors.source();
        load_chain(&mut source, known);

        source.add_utxo(&script, Utxo { txid: "ab".repeat(32), vout: 0, value_sat: 100_000_000, height: 900_000 });

        let request =
            ScanRequest { scripts: vec![spk(known), script.clone()], plan: Some(planning("2")), ..Default::default() };

        let report = scan(&request, &source).unwrap();
        assert_eq!(report.key_groups.len(), 2);

        let existing = report.key_groups.iter().find(|g| g.id == expected.id).unwrap();
        assert_eq!(existing.plan, expected.plan);

        let unknown = report.key_groups.iter().find(|g| g.scripts.contains(&hex::encode(&script))).unwrap();

        assert_eq!(unknown.exposure.class, ExposureClass::Unknown);
        assert!(unknown.options.is_empty());
        assert_eq!(to_value(&unknown.plan).unwrap(), json!({"action": "review", "codes": ["REVIEW_UNKNOWN"]}));
    }
}
