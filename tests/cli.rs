//! The command-line tool, run against a small Esplora server and a small
//! Electrum server on this machine.
#![cfg(feature = "cli")]

mod common;

use base64::Engine;
use bitcoin::absolute::LockTime;
use bitcoin::hashes::hash160;
use bitcoin::hashes::Hash;
use bitcoin::secp256k1::{PublicKey, Secp256k1, SecretKey};
use bitcoin::transaction::Version;
use bitcoin::{base58, consensus, Amount, OutPoint, ScriptBuf, Sequence, Transaction, TxIn, TxOut, Txid, Witness};
use common::electrum::{spawn_tcp, FakeChain, Quirks};
use pq_exposure::script::sha256;
use pq_exposure::wallet::AccountSpec;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};

const ZPUB: &str =
    "zpub6rFR7y4Q2AijBEqTUquhVz398htDFrtymD9xYYfG1m4wAcvPhXNfE3EfH1r1ADqtfSdVCToUG868RvUUkgDKf31mGDtKsAYz2oz2AGutZYs";
/// The same key as ZPUB, with xpub version bytes.
const XPUB: &str =
    "xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V";
const P2TR: &str = "5120a37c3903c8d0db6512e2b40b0dffa05e5a3ab73603ce8c9c4b7771e5412328f9";
const TIP: u32 = 900_000;

/// One output of `10_000 + n` sat to `script`, in a transaction of its own.
fn funding(n: u8, script: &[u8]) -> Transaction {
    Transaction {
        version: Version::TWO,
        lock_time: LockTime::ZERO,
        input: vec![TxIn {
            previous_output: OutPoint { txid: Txid::from_byte_array([n + 1; 32]), vout: 0 },
            script_sig: ScriptBuf::from_bytes(vec![0x51]),
            sequence: Sequence::MAX,
            witness: Witness::new(),
        }],
        output: vec![TxOut {
            value: Amount::from_sat(10_000 + u64::from(n)),
            script_pubkey: ScriptBuf::from_bytes(script.to_vec()),
        }],
    }
}

/// A funded script: the number that sets its value, and the transaction
/// that pays to it.
struct Funded {
    n: u8,
    tx: Transaction,
}

/// Answers the requests the tool makes, for a chain on which each funded
/// script holds one confirmed unspent output and nothing was ever spent.
/// Every request path is recorded.
struct Server {
    url: String,
    paths: Arc<Mutex<Vec<String>>>,
}

impl Server {
    fn start(funded: &[Vec<u8>]) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let funded: BTreeMap<String, Funded> = funded
            .iter()
            .enumerate()
            .map(|(n, script)| (hex::encode(sha256(script)), Funded { n: n as u8, tx: funding(n as u8, script) }))
            .collect();
        let paths = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&paths);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut request = String::new();
                if reader.read_line(&mut request).is_err() {
                    continue;
                }
                loop {
                    let mut header = String::new();
                    if reader.read_line(&mut header).unwrap_or(0) == 0 || header == "\r\n" {
                        break;
                    }
                }
                let path = request.split_whitespace().nth(1).unwrap_or_default().to_string();
                let (status, body) = respond(&path, &funded);
                log.lock().unwrap().push(path);
                let _ = write!(
                    stream,
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
            }
        });
        Self { url, paths }
    }

    fn paths(&self) -> Vec<String> {
        self.paths.lock().unwrap().clone()
    }
}

fn respond(path: &str, funded: &BTreeMap<String, Funded>) -> (&'static str, String) {
    if path == "/blocks/tip/height" {
        return ("200 OK", TIP.to_string());
    }
    if path == format!("/block-height/{TIP}") {
        return ("200 OK", format!("{:0>64}", "abcd"));
    }
    let parts: Vec<&str> = path.trim_start_matches('/').split('/').collect();
    match parts.as_slice() {
        ["scripthash", hash] => {
            let count = u8::from(funded.contains_key(*hash));
            ("200 OK", format!(r#"{{"chain_stats":{{"funded_txo_count":{count},"spent_txo_count":0}}}}"#))
        }
        ["scripthash", hash, "utxo"] => match funded.get(*hash) {
            Some(f) => (
                "200 OK",
                format!(
                    r#"[{{"txid":"{}","vout":0,"value":{},"status":{{"confirmed":true,"block_height":800000}}}}]"#,
                    f.tx.compute_txid(),
                    10_000 + u64::from(f.n)
                ),
            ),
            None => ("200 OK", "[]".to_string()),
        },
        ["tx", txid, "hex"] => match funded.values().find(|f| f.tx.compute_txid().to_string() == *txid) {
            Some(f) => ("200 OK", hex::encode(consensus::serialize(&f.tx))),
            None => ("404 Not Found", "Transaction not found".to_string()),
        },
        _ => ("404 Not Found", "unknown path".to_string()),
    }
}

fn run(args: &[&str], stdin: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_pq-exposure"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
    child.wait_with_output().unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn a_wallet_is_scanned_without_the_server_seeing_the_key() {
    let wallet = AccountSpec::parse(ZPUB).unwrap();
    let receive = wallet.script_at(0, 0).unwrap();
    let change = wallet.script_at(1, 1).unwrap();
    let p2tr = hex::decode(P2TR).unwrap();
    let server = Server::start(&[receive.clone(), change.clone(), p2tr]);

    let input = format!("# a wallet and one more script\n{ZPUB}\ndeclare XPUB_SHARED\nscript:{P2TR}\n");
    let output = run(&["scan", "--esplora", &server.url, "--delay-ms", "0", "--input", "-"], &input);
    assert!(output.status.success(), "{}", stderr(&output));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();

    let id = wallet.id().unwrap();
    // receive: index 0 used, then 20 unused; change: 0 unused, 1 used, then 20 unused
    let checked = 21 + 22;
    assert_eq!(report["accounts"], json!([{"id": id, "gap_limit": 20, "scripts_checked": checked, "scripts": 2}]));
    assert_eq!(report["declarations"], json!([{"code": "XPUB_SHARED", "account": id}]));
    let groups = report["key_groups"].as_array().unwrap();
    assert_eq!(groups.len(), 3);
    for group in groups {
        let in_wallet =
            group["scripts"] == json!([hex::encode(&receive)]) || group["scripts"] == json!([hex::encode(&change)]);
        if in_wallet {
            assert_eq!(group["accounts"], json!([id]));
            assert_eq!(group["exposure"]["class"], "at_rest_declared");
        } else {
            assert_eq!(group["scripts"], json!([P2TR]));
            assert!(group.get("accounts").is_none());
            assert_eq!(group["exposure"]["class"], "at_rest_by_type");
        }
    }
    assert!(
        stderr(&output).contains(&format!("standard input line 2: account {id}, 2 of {checked} derived scripts used")),
        "{}",
        stderr(&output)
    );

    let paths = server.paths();
    for path in &paths {
        let parts: Vec<&str> = path.trim_start_matches('/').split('/').collect();
        let allowed = match parts.as_slice() {
            ["blocks", "tip", "height"] => true,
            ["block-height", height] => height.parse::<u32>().is_ok(),
            ["scripthash", hash] | ["scripthash", hash, "utxo"] => hash.len() == 64 && hex::decode(hash).is_ok(),
            // the transaction that created an unspent output the server listed
            ["tx", txid, "hex"] => txid.len() == 64 && hex::decode(txid).is_ok(),
            _ => false,
        };
        assert!(allowed, "the server was asked {path}");
    }
    let lookups: Vec<&String> = paths.iter().filter(|p| p.starts_with("/scripthash/")).collect();
    let distinct: BTreeSet<&&String> = lookups.iter().collect();
    assert_eq!(lookups.len(), distinct.len(), "no script is looked up twice");
    // the derived scripts, two sibling scripts for each used key hash, and the P2TR
    let stats = lookups.iter().filter(|p| !p.ends_with("/utxo")).count();
    assert_eq!(stats, checked + 2 * 2 + 1);
}

#[test]
fn the_readable_report_goes_to_standard_output_or_next_to_the_json() {
    let p2tr = hex::decode(P2TR).unwrap();
    let server = Server::start(&[p2tr]);
    let item = format!("script:{P2TR}");

    let output = run(&["scan", "--esplora", &server.url, "--delay-ms", "0", "--format", "markdown", &item], "");
    assert!(output.status.success(), "{}", stderr(&output));
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.starts_with("# Exposure report\n"));
    assert!(
        text.contains("**Exposed at rest:** 0.00010000 BTC in 1 unspent output, 100.0 % of the value scanned."),
        "{text}"
    );

    let path = std::env::temp_dir().join(format!("pq-exposure-cli-{}.md", std::process::id()));
    let file = path.to_str().unwrap();
    let output = run(&["scan", "--esplora", &server.url, "--delay-ms", "0", "--markdown", file, &item], "");
    assert!(output.status.success(), "{}", stderr(&output));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    let written = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert!(written.contains(&format!("Chain state at block {}", report["as_of"]["height"])));
    assert_eq!(written, text, "the same scan gives the same text");
}

#[test]
fn a_feerate_adds_the_plan() {
    let p2tr = hex::decode(P2TR).unwrap();
    let server = Server::start(&[p2tr]);
    let item = format!("script:{P2TR}");
    let output = run(&["scan", "--esplora", &server.url, "--delay-ms", "0", "--feerate", "2.5", &item], "");
    assert!(output.status.success(), "{}", stderr(&output));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["registry_version"], "2026-12");
    assert_eq!(report["parameters"], json!({"feerate_sat_vb": 2.5}));
    let group = &report["key_groups"][0];
    // one P2TR key-path input to P2WPKH: 99 vB, 247.5 sat rounded up
    assert_eq!(
        group["plan"],
        json!({"action": "sweep", "codes": ["EXPOSED_AT_REST"], "rank": 1, "target": "p2wpkh_fresh"})
    );
    assert_eq!(group["options"][0]["est_vbytes"], 99);
    assert_eq!(group["options"][0]["fee_sat"], 248);

    let output = run(
        &["scan", "--esplora", &server.url, "--delay-ms", "0", "--feerate", "2.5", "--format", "markdown", &item],
        "",
    );
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("## Plan\n"), "{text}");
    assert!(text.contains("| 1 | `kg_"), "{text}");

    // a registry from a file replaces the built-in one
    let dir = std::env::temp_dir().join(format!("pq-exposure-registry-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("registry.json");
    let mut registry: Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/spec/registry/2026-12.json")).unwrap(),
    )
    .unwrap();
    registry["registry_version"] = json!("2027-01-test");
    std::fs::write(&file, registry.to_string()).unwrap();
    let path = file.to_str().unwrap();
    let output =
        run(&["scan", "--esplora", &server.url, "--delay-ms", "0", "--feerate", "1", "--registry", path, &item], "");
    assert!(output.status.success(), "{}", stderr(&output));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["registry_version"], "2027-01-test");

    // an older registry, or one whose version has no year and month, is refused
    let refused = [("2026-06", "registry 2026-06 is older than registry 2026-12"), ("next", "does not start with")];
    for (version, expected) in refused {
        registry["registry_version"] = json!(version);
        std::fs::write(&file, registry.to_string()).unwrap();
        let output = run(
            &["scan", "--esplora", &server.url, "--delay-ms", "0", "--feerate", "1", "--registry", path, &item],
            "",
        );
        assert_eq!(output.status.code(), Some(2), "{version}: {}", stderr(&output));
        assert!(stderr(&output).contains(expected), "{version}: {}", stderr(&output));
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_private_key_stops_the_tool_before_any_request() {
    let server = Server::start(&[]);
    let mut data = base58::decode_check(ZPUB).unwrap();
    data[..4].copy_from_slice(&[0x04, 0x88, 0xad, 0xe4]);
    data[45] = 0;
    data[46..].copy_from_slice(&[9; 32]);
    let xprv = base58::encode_check(&data);
    let descriptor = format!("wpkh({xprv}/<0;1>/*)");

    let output = run(&["scan", "--esplora", &server.url, &descriptor], "");
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).starts_with("argument 1: this contains a private key"), "{}", stderr(&output));
    assert!(!stderr(&output).contains(&xprv));
    assert!(server.paths().is_empty());
}

#[test]
fn unreadable_input_is_not_repeated() {
    let server = Server::start(&[]);
    let hex_key = "0000000000000000000000000000000000000000000000000000000000000001";
    let seed = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
    let wif_typo = "5HpHagT65TZzG1PH3CSu63k8DbpvD8s5ip4nEB3kEsreAnchuD1";
    let descriptor = format!("wpkh({hex_key})");
    for text in [seed, hex_key, wif_typo, &descriptor] {
        let from_argument = run(&["scan", "--esplora", &server.url, text], "");
        let from_input = run(&["scan", "--esplora", &server.url, "--input", "-"], &format!("{text}\n"));
        for (output, place) in [(from_argument, "argument 1"), (from_input, "line 1")] {
            assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
            assert!(stderr(&output).contains(place), "{}", stderr(&output));
            for secret in [hex_key, "abandon", wif_typo] {
                assert!(!stderr(&output).contains(secret), "the error repeats the input: {}", stderr(&output));
            }
        }
    }
    assert!(server.paths().is_empty());
}

#[test]
fn bad_input_stops_the_tool_before_any_request() {
    let server = Server::start(&[]);
    let hardened = format!("wpkh({XPUB}/0h/*)");
    let script = format!("script:{P2TR}");
    let missing = std::env::temp_dir().join("pq-exposure-no-such-registry.json");
    let missing = missing.to_str().unwrap();
    let cases: [(Vec<&str>, &str, &str); 6] = [
        (vec!["--declare", "SPENT_SAME_SCRIPT", &script], "", "--declare: SPENT_SAME_SCRIPT cannot be declared"),
        (
            vec!["--input", "-"],
            "declare XPUB_SHARED\n",
            "standard input: line 1: a declaration applies to the item above it",
        ),
        (vec![&hardened], "", "argument 1: a public key cannot derive hardened children"),
        (vec!["--feerate", "1.2345", &script], "", "--feerate: \"1.2345\" is not a feerate"),
        (vec!["--registry", missing, &script], "", "--registry needs --feerate"),
        (vec!["--feerate", "1", "--registry", missing, &script], "", missing),
    ];
    for (extra, stdin, expected) in cases {
        let mut args = vec!["scan", "--esplora", &server.url];
        args.extend(extra);
        let output = run(&args, stdin);
        assert_eq!(output.status.code(), Some(2), "{args:?}: {}", stderr(&output));
        assert!(stderr(&output).starts_with(expected), "{args:?}: {}", stderr(&output));
    }
    assert!(server.paths().is_empty());
}

fn empty_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("pq-exposure-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn the_plan_is_written_as_unsigned_transactions() {
    let p2tr = hex::decode(P2TR).unwrap();
    let server = Server::start(&[p2tr]);
    let dir = empty_dir("batch");
    let to = format!("wpkh([73c5da0a/84h/0h/0h]{XPUB}/0/*)");
    let item = format!("script:{P2TR}");
    let args = [
        "scan",
        "--esplora",
        &server.url,
        "--delay-ms",
        "0",
        "--feerate",
        "2",
        "--to",
        &to,
        "--to-start",
        "5",
        "--max-fee",
        "1000",
        "--psbt-dir",
        dir.to_str().unwrap(),
        &item,
    ];
    let output = run(&args, "");
    assert!(output.status.success(), "{}", stderr(&output));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    let group = report["key_groups"][0]["id"].as_str().unwrap().to_string();
    assert!(stderr(&output).contains("batch: 1 unsigned transaction(s) for 1 key group(s)"), "{}", stderr(&output));

    let batch: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("batch.json")).unwrap()).unwrap();
    let t = &batch["transactions"][0];
    assert_eq!(batch["as_of"], report["as_of"]);
    assert_eq!(batch["destinations"][0]["used"], json!([5]));
    assert_eq!(t["key_group"], group.as_str());
    assert_eq!(
        (t["est_vbytes"].as_u64(), t["fee_sat"].as_u64(), t["value_sat"].as_u64()),
        (Some(99), Some(198), Some(9_802))
    );
    let file = std::fs::read(dir.join(format!("001-{group}-1.psbt"))).unwrap();
    let psbt = base64::engine::general_purpose::STANDARD.decode(t["psbt"].as_str().unwrap()).unwrap();
    assert_eq!(file, psbt, "the file is the PSBT of batch.json");
    let text = std::fs::read_to_string(dir.join("batch.json")).unwrap();
    assert!(!text.contains("xpub") && !text.contains(XPUB), "a batch names the account id, not the key");
    std::fs::remove_dir_all(&dir).unwrap();

    // the server was asked for scripts and transactions only
    let tx_requests = server.paths().iter().filter(|p| p.starts_with("/tx/")).count();
    assert_eq!(tx_requests, 1);
    for path in server.paths() {
        assert!(!path.contains("xpub") && !path.contains("wpkh"), "the server was asked {path}");
    }
}

#[test]
fn building_needs_its_options_before_any_request() {
    let server = Server::start(&[]);
    let script = format!("script:{P2TR}");
    let to = format!("wpkh({XPUB}/0/*)");
    let full = empty_dir("full");
    std::fs::create_dir_all(&full).unwrap();
    std::fs::write(full.join("old.psbt"), b"x").unwrap();
    let full_dir = full.to_str().unwrap().to_string();
    let fresh = empty_dir("unused");
    let dir = fresh.to_str().unwrap();
    let wallet = format!("{ZPUB}\ndeclare XPUB_SHARED\n");
    let cases: Vec<(Vec<&str>, &str, String)> = vec![
        (vec!["--max-fee", "1000", &script], "", "--max-fee needs --to".into()),
        (vec!["--to", &to, "--max-fee", "1000", "--psbt-dir", dir, &script], "", "--to needs --feerate".into()),
        (vec!["--to", &to, "--feerate", "1", "--psbt-dir", dir, &script], "", "--to needs --max-fee".into()),
        (vec!["--to", &to, "--feerate", "1", "--max-fee", "1000", &script], "", "--to needs --psbt-dir".into()),
        (
            vec!["--to", &to, "--feerate", "1", "--max-fee", "1000", "--psbt-dir", &full_dir, &script],
            "",
            format!("--psbt-dir: {full_dir} is not empty"),
        ),
        (
            vec![
                "--to",
                "bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu",
                "--feerate",
                "1",
                "--max-fee",
                "1",
                "--psbt-dir",
                dir,
                &script,
            ],
            "",
            "--to: a destination is a descriptor".into(),
        ),
        (
            vec!["--to", &to, "--feerate", "1", "--max-fee", "1000", "--psbt-dir", dir, "--input", "-"],
            &wallet,
            "--to: a destination uses an extended key of standard input line 1, which is declared XPUB_SHARED".into(),
        ),
    ];
    for (extra, stdin, expected) in cases {
        let mut args = vec!["scan", "--esplora", &server.url];
        args.extend(extra);
        let output = run(&args, stdin);
        assert_eq!(output.status.code(), Some(2), "{args:?}: {}", stderr(&output));
        assert!(stderr(&output).starts_with(&expected), "{args:?}: {}", stderr(&output));
    }
    assert!(server.paths().is_empty());
    assert!(!fresh.exists());
    std::fs::remove_dir_all(&full).unwrap();
}

/// A chain on which a P2WPKH script was spent from, which shows its key,
/// and still holds one output. Returns the chain and the script.
fn spent_p2wpkh() -> (FakeChain, Vec<u8>) {
    let secp = Secp256k1::new();
    let key = PublicKey::from_secret_key(&secp, &SecretKey::from_slice(&[7; 32]).unwrap()).serialize();
    let mut script = vec![0x00, 0x14];
    script.extend_from_slice(&hash160::Hash::hash(&key).to_byte_array());
    let mut chain = FakeChain::new(TIP);
    let first = chain.add(800_000, funding(1, &script));
    chain.add(800_010, funding(2, &script));
    let spend = Transaction {
        version: Version::TWO,
        lock_time: LockTime::ZERO,
        input: vec![TxIn {
            previous_output: OutPoint { txid: first.parse().unwrap(), vout: 0 },
            script_sig: ScriptBuf::new(),
            sequence: Sequence::MAX,
            witness: Witness::from_slice(&[vec![0x30; 71], key.to_vec()]),
        }],
        output: vec![TxOut { value: Amount::from_sat(9_000), script_pubkey: ScriptBuf::from_bytes(vec![0x51]) }],
    };
    chain.add(800_020, spend);
    (chain, script)
}

#[test]
fn a_scan_and_a_build_through_electrum() {
    let (chain, script) = spent_p2wpkh();
    let (address, seen) = spawn_tcp(Arc::new(Mutex::new(chain)), Quirks { notify: true, ..Quirks::default() });
    let dir = empty_dir("electrum-batch");
    let to = format!("wpkh({XPUB}/0/*)");
    let item = format!("script:{}", hex::encode(&script));
    let args = [
        "scan",
        "--electrum",
        &address,
        "--feerate",
        "2",
        "--to",
        &to,
        "--max-fee",
        "1000",
        "--psbt-dir",
        dir.to_str().unwrap(),
        &item,
    ];
    let output = run(&args, "");
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stderr(&output).starts_with(&format!("{address}: FakeElectrum 1.0, block {TIP}\n")), "{}", stderr(&output));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["backend"], json!({"kind": "electrum", "detection_level": 1}));
    assert_eq!(report["as_of"]["height"], TIP);
    let group = &report["key_groups"][0];
    assert_eq!(group["exposure"]["class"], "at_rest_by_history");
    assert_eq!(group["plan"]["action"], "sweep");

    let batch: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("batch.json")).unwrap()).unwrap();
    let t = &batch["transactions"][0];
    assert_eq!(t["inputs"].as_array().unwrap().len(), 1, "the output that is left");
    assert_eq!(t["inputs"][0]["value_sat"], 10_002);
    std::fs::remove_dir_all(&dir).unwrap();

    let methods = seen.lock().unwrap().methods.clone();
    assert_eq!(methods[..2], ["server.version", "blockchain.headers.subscribe"]);
    assert_eq!(methods.last().unwrap(), "blockchain.block.header", "the as-of block is checked at the end");
}

#[test]
fn the_server_name_reaches_the_terminal_without_control_characters() {
    let (mut chain, script) = spent_p2wpkh();
    chain.name = "Evil\u{1b}]0;title\u{7}\u{1b}[2J 1.0".into();
    chain.fail.insert("blockchain.scripthash.get_history".into(), "gone\u{1b}[1;1H\u{1b}[2K".into());
    let (address, _) = spawn_tcp(Arc::new(Mutex::new(chain)), Quirks::default());
    let output = run(&["scan", "--electrum", &address, &format!("script:{}", hex::encode(&script))], "");
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(stderr(&output).contains("Evil]0;title[2J 1.0"), "{}", stderr(&output));
    assert!(stderr(&output).contains("gone[1;1H[2K"), "{}", stderr(&output));
    assert!(!stderr(&output).chars().any(|c| c.is_control() && c != '\n'), "{:?}", stderr(&output));
}

#[test]
fn the_server_options_are_checked_before_any_request() {
    let (address, seen) = spawn_tcp(Arc::new(Mutex::new(FakeChain::new(TIP))), Quirks::default());
    let tls = address.replace("tcp://", "ssl://");
    let script = format!("script:{P2TR}");
    let pin = "AB:".repeat(31) + "CD";
    let cases: Vec<(Vec<&str>, &str)> = vec![
        (vec![&script], "error: the following required arguments were not provided"),
        (vec!["--esplora", "http://127.0.0.1:9", "--electrum", &address, &script], "error: the argument"),
        (
            vec!["--electrum", "127.0.0.1:50001", &script],
            "--electrum: 127.0.0.1:50001: give tcp://HOST:PORT or ssl://HOST:PORT",
        ),
        (
            vec!["--electrum", &address, "--electrum-cert-sha256", &pin, &script],
            "--electrum-cert-sha256 needs an ssl:// address",
        ),
        (
            vec!["--esplora", "http://127.0.0.1:9", "--electrum-cert-sha256", &pin, &script],
            "--electrum-cert-sha256 needs an ssl:// address",
        ),
        (vec!["--electrum", &tls, "--electrum-cert-sha256", "zz", &script], "--electrum-cert-sha256: zz: not hex"),
        (vec!["--electrum", &address, "--max-pages", "3", &script], "--max-pages is for --esplora"),
        (vec!["--esplora", "http://127.0.0.1:9", "--max-txs", "3", &script], "--max-txs is for --electrum"),
    ];
    for (extra, expected) in cases {
        let mut args = vec!["scan"];
        args.extend(extra);
        let output = run(&args, "");
        assert_eq!(output.status.code(), Some(2), "{args:?}: {}", stderr(&output));
        assert!(stderr(&output).starts_with(expected), "{args:?}: {}", stderr(&output));
    }
    assert!(seen.lock().unwrap().methods.is_empty());
}
