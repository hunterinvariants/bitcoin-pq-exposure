//! The readable report, and the sample made from the test vectors.

mod common;

use common::{load_chain, load_outside, spk, Vectors};
use pq_exposure::plan::{Planning, Registry};
use pq_exposure::render::{markdown, OUTPOINTS_SHOWN};
use pq_exposure::source::{AsOf, MemorySource, Utxo};
use pq_exposure::taxonomy::Reason;
use pq_exposure::{scan, Declaration, Report, ScanRequest, Target};
use std::path::PathBuf;

/// All 19 vectors in one scan, with the declaration of tv13 made for its
/// script, and a plan at 6 sat/vB. The outside examples of the vectors are
/// on the chain too; those on scripts that are not vectors stay outside the
/// scan set. The note keeps the sample from saying
/// anything about the real owner of that address.
fn vector_report() -> Report {
    let vectors = Vectors::load();
    let mut source = vectors.source();
    let planning = Planning { registry: Registry::builtin(), feerate: "6".parse().unwrap() };
    let mut request = ScanRequest { plan: Some(planning), ..Default::default() };
    for v in vectors.all() {
        load_chain(&mut source, v);
        load_outside(&mut source, v);
        request.scripts.push(spk(v));
        for d in common::declarations(v) {
            let note = Some(format!("invented for test vector {}, says nothing about the owner", common::id(v)));
            request.declarations.push(Declaration { target: Target::Script(spk(v)), note, ..d });
        }
    }
    scan(&request, &source).unwrap()
}

fn samples() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("samples")
}

/// `samples/test-vectors.*` must be what the code produces now. Run with
/// UPDATE_SAMPLES=1 to write them again.
#[test]
fn the_vector_sample_is_current() {
    let report = vector_report();
    let files = [
        ("test-vectors.json", serde_json::to_string_pretty(&report).unwrap() + "\n"),
        ("test-vectors.md", markdown(&report)),
    ];
    for (name, text) in files {
        let path = samples().join(name);
        if std::env::var_os("UPDATE_SAMPLES").is_some() {
            std::fs::write(&path, &text).unwrap();
        }
        let stored = std::fs::read_to_string(&path).unwrap_or_default();
        assert!(stored == text, "{name} is out of date: run UPDATE_SAMPLES=1 cargo test --test render");
    }
}

#[test]
fn the_report_has_every_class_in_order_with_its_evidence() {
    let vectors = Vectors::load();
    let text = markdown(&vector_report());
    let headings: Vec<&str> = text.lines().filter(|l| l.starts_with("### `")).collect();
    assert_eq!(
        headings,
        [
            "### `at_rest_by_type`: the key is in the script itself",
            "### `at_rest_by_history`: the key has appeared on chain",
            "### `at_rest_declared`: the key is known off chain, as declared",
            "### `spend_only`: a hash hides the key until it is spent",
            "### `not_applicable`: no elliptic-curve key controls the output",
            "### `unknown`: the scanner cannot analyse the script",
        ]
    );
    // every evidence transaction of a level 1 vector is named in full
    for id in ["tv04", "tv05", "tv06", "tv08"] {
        let txid = vectors.get(id)["evidence"][0]["txid"].as_str().unwrap();
        assert!(text.contains(&format!("of transaction `{txid}` in block")), "{id}");
    }
    let tv13 = vectors.get("tv13")["address"].as_str().unwrap();
    assert!(text.contains(&format!("- `XPUB_SHARED` for `{tv13}`: \"invented for test vector tv13")));
    assert!(text.contains("**Exposed at rest:**"));
    assert!(text.contains("- `unknown` is never a sign that an output is safe."));
    assert!(text.contains("- `P2PK`: the script is a public key followed by OP_CHECKSIG."));
    assert!(!text.contains("- `MEMPOOL_REVEAL`"), "only codes that occur are explained");
}

#[test]
fn the_plan_comes_before_the_groups_and_names_every_sweep_once() {
    let report = vector_report();
    let text = markdown(&report);
    let plan = text.find("## Plan\n").unwrap();
    assert!(plan < text.find("## Key groups\n").unwrap());
    assert!(text.contains("Registry `2026-12`, feerate 6 sat/vB."));
    let sweeps = report.key_groups.iter().filter(|g| g.plan.as_ref().is_some_and(|p| p.rank.is_some())).count();
    assert!(sweeps > 0);
    let table = &text[text.find("### Sweep, in this order").unwrap()..];
    let rows: Vec<&str> = table.lines().skip(4).take_while(|l| l.starts_with('|')).collect();
    assert_eq!(rows.len(), sweeps);
    for (n, row) in rows.iter().enumerate() {
        assert!(row.starts_with(&format!("| {} | `kg_", n + 1)), "{row}");
    }
    assert!(text.contains("- `HOLD_UNECONOMIC`: "));
    assert!(text.contains("- `UNECONOMIC`: "));
    assert!(text.contains("   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, "));
    assert!(text.contains("`pqb` (nonstandard, vendor): no size"));
}

#[test]
fn an_empty_report_says_so() {
    let source = MemorySource::new(AsOf { height: 1, block_hash: "00".repeat(32) });
    let request = ScanRequest {
        scripts: vec![hex::decode("0014751e76e8199196d454941c45d1b3a323f1433bd6").unwrap()],
        ..Default::default()
    };
    let mut report = scan(&request, &source).unwrap();
    report.key_groups.clear();
    let text = markdown(&report);
    assert!(text.contains("Nothing in the scan set has appeared on chain at this block."));
    assert!(!text.contains("## Key groups"));
}

#[test]
fn long_lists_of_outputs_are_cut() {
    let script = hex::decode("0014751e76e8199196d454941c45d1b3a323f1433bd6").unwrap();
    let mut source = MemorySource::new(AsOf { height: 900_000, block_hash: "00".repeat(32) });
    for n in 0..OUTPOINTS_SHOWN + 2 {
        source.add_utxo(&script, Utxo { txid: hex::encode([n as u8; 32]), vout: 0, value_sat: 1_000, height: 800_000 });
    }
    let request = ScanRequest {
        scripts: vec![script.clone()],
        declarations: vec![Declaration {
            code: Reason::SignedMessage,
            target: Target::ScanSet,
            note: Some("proof of funds".into()),
        }],
        ..Default::default()
    };
    let text = markdown(&scan(&request, &source).unwrap());
    assert!(text.contains(", and 2 more in the JSON report"), "{text}");
    assert!(text.contains("**0.00012000 BTC** in 12 unspent outputs"));
    assert!(!text.contains("1 unspent outputs") && !text.contains("1 key groups"));
    assert!(text.contains("- `SIGNED_MESSAGE` for everything scanned: \"proof of funds\""));
    assert!(text.contains("- Flags: `MULTI_UTXO`"));
    assert!(text.contains("100.0 % of the value scanned"));
}

/// Coins outside the scan set are shown in the summary, with their group
/// and in the plan, and kept out of the totals of the scan set.
#[test]
fn coins_outside_the_scan_set_are_shown_apart() {
    let vectors = Vectors::load();
    let mut source = vectors.source();
    for id in ["tv06", "tv07"] {
        load_chain(&mut source, vectors.get(id));
    }
    let planning = Planning { registry: Registry::builtin(), feerate: "6".parse().unwrap() };
    let request = ScanRequest { scripts: vec![spk(vectors.get("tv07"))], plan: Some(planning), ..Default::default() };
    let text = markdown(&scan(&request, &source).unwrap());
    for expected in [
        "**Outside the scan set:** the keys of 1 key group also hold 0.00001092 BTC in 2 unspent outputs on \
         other scripts, 0.00001092 BTC of it exposed at rest.",
        "| **Total** | | **1** | **1** | **0.00000560 BTC** |",
        "1 key group, 0.00000560 BTC, and 0.00001092 BTC outside the scan set.",
        "   - Outside the scan set: `3M219KR5vEneNb47ewrPfWyb5jQ2DjxRP6`: **0.00001092 BTC** in 2 unspent outputs",
        "   - Plan: `hold` (`HOLD_UNECONOMIC`, `OUTSIDE_SCAN_SET`)",
        "   - Unspent outputs: `ea05ae48db1f0186dbb722063cecbcaea3f23ce4c785f3a7b112aa794c1e0d40:0` (0.00000560 BTC)\n",
        "   - Unspent outputs outside the scan set: \
         `6b1d3aaff63b9c3d7eea91fd2a5b81827077bc96151b3e4fc692c5a6fee3b262:0` (0.00000546 BTC), ",
        "- The keys of 1 key group also hold 0.00001092 BTC on scripts outside the scan set (`OUTSIDE_SCAN_SET`).",
        "- `OUTSIDE_SCAN_SET`: the keys of the group also hold coins on scripts outside the scan set",
    ] {
        assert!(text.contains(expected), "missing: {expected}\n{text}");
    }
}
