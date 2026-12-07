//! An opt-in check of a whole migration on a regtest node, run by you: what a
//! holder does with the tool, from the scan to coins behind fresh keys.
//!
//! The holder's wallet in the node reuses an address of each type but
//! taproot, and is paid to a taproot address, so that four key groups are
//! exposed. `pq-exposure scan` reads the wallet's descriptors through the
//! Electrum server, plans at 2 sat/vB, and writes unsigned transactions that
//! pay to a second wallet of the node. Each input must name its key with the
//! fingerprint and path the holder's wallet derives it from. The holder's
//! wallet signs them, as any signer would, and the node must accept them as
//! they are. Once they are
//! mined, a second scan finds nothing of the holder exposed, and a scan of
//! the second wallet finds the coins behind keys that only their hashes
//! show. Use a node you can throw away.
//!
//! ```text
//! PQ_REGTEST_DATADIR=/tmp/pq-regtest PQ_ELECTRUM_URL=tcp://127.0.0.1:60401 \
//!   cargo test --all-features --test regtest_migration -- --ignored --nocapture
//! ```
//!
//! The node and the server are set up as for `tests/regtest_electrum.rs`.

#![cfg(feature = "cli")]

mod common;

use base64::Engine;
use bitcoin::bip32::{DerivationPath, Fingerprint, KeySource, Xpub};
use bitcoin::psbt::Psbt;
use bitcoin::secp256k1::{PublicKey, XOnlyPublicKey};
use bitcoin::{Address, Network, NetworkKind, Script, ScriptBuf, Sequence};
use common::regtest::{server_from_env, wait_until, Node};
use pq_exposure::electrum::Connection;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;
use std::str::FromStr;

const FEERATE: u64 = 2;
const MAX_FEE: u64 = 5_000;

/// A descriptor of the node as the tool reads it, with mainnet keys: a tpub
/// and the xpub of the same key and chain code derive the same scripts. The
/// checksum is left out, since it covers the text.
fn as_mainnet(descriptor: &str) -> String {
    let mut rest = descriptor.split('#').next().unwrap();
    let mut out = String::new();
    while let Some(at) = rest.find("tpub") {
        let end = rest[at..].find(|c: char| !c.is_ascii_alphanumeric()).map_or(rest.len(), |n| at + n);
        let mut key = Xpub::from_str(&rest[at..end]).unwrap();
        key.network = NetworkKind::Main;
        out.push_str(&rest[..at]);
        out.push_str(&key.to_string());
        rest = &rest[end..];
    }
    out + rest
}

/// The receiving descriptors of a wallet, one of each type, as the node
/// lists them.
fn receiving(node: &Node, wallet: &str) -> Vec<String> {
    let listed = node.json(Some(wallet), &["listdescriptors"]);
    let active = listed["descriptors"].as_array().unwrap().iter().filter(|d| d["active"] == true);
    let (change, receiving): (Vec<&Value>, Vec<&Value>) = active.partition(|d| d["internal"] == true);
    let text = |d: &&Value| d["desc"].as_str().unwrap().split('#').next().unwrap().to_string();
    let change: BTreeSet<String> = change.iter().map(text).collect();
    let receiving: Vec<String> = receiving.iter().map(text).collect();
    for r in &receiving {
        assert_eq!(r.matches("/0/*").count(), 1, "{r}");
        assert!(change.contains(&r.replace("/0/*", "/1/*")), "no change path for {r}");
    }
    assert_eq!(receiving.len(), change.len());
    receiving
}

/// Every script of a wallet: each type with its receiving and change path,
/// as `KEY/<0;1>/*`, with mainnet keys.
fn whole_wallet(node: &Node, wallet: &str) -> Vec<String> {
    receiving(node, wallet).iter().map(|r| as_mainnet(&r.replace("/0/*", "/<0;1>/*"))).collect()
}

/// `pq-exposure scan` through the server of `PQ_ELECTRUM_URL`, and the report.
fn scan(args: &[&str]) -> Value {
    let url = std::env::var("PQ_ELECTRUM_URL").unwrap_or_else(|_| panic!("PQ_ELECTRUM_URL is not set"));
    let mut command = Command::new(env!("CARGO_BIN_EXE_pq-exposure"));
    command.args(["scan", "--electrum", &url]);
    if let Ok(pin) = std::env::var("PQ_ELECTRUM_CERT_SHA256") {
        command.args(["--electrum-cert-sha256", &pin]);
    }
    let out = command.args(args).output().unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "pq-exposure scan: {err}");
    eprint!("{err}");
    serde_json::from_slice(&out.stdout).unwrap()
}

/// The unspent outputs of one class in a report, and their value. A class
/// that no key group has is not in the report.
fn class(report: &Value, name: &str) -> (u64, u64) {
    match report["summary"]["by_class"].get(name) {
        Some(totals) => (totals["utxos"].as_u64().unwrap(), totals["value_sat"].as_u64().unwrap()),
        None => (0, 0),
    }
}

fn sat(btc: &Value) -> u64 {
    (btc.as_f64().unwrap() * 1e8).round() as u64
}

/// The key of a script of the holder's wallet and where the wallet derives
/// it from, as the descriptor that the node gives for its address shows
/// them: `wpkh([fingerprint/path]key)` and alike.
fn wallet_key(node: &Node, script: &Script) -> (String, KeySource) {
    let address = Address::from_script(script, Network::Regtest).unwrap().to_string();
    let info = node.json(Some(&node.holder), &["getaddressinfo", &address]);
    assert_eq!(info["ismine"], true, "{info}");
    let desc = info["desc"].as_str().unwrap();
    let (origin, rest) = desc.split_once('[').and_then(|(_, r)| r.split_once(']')).unwrap();
    let key: String = rest.chars().take_while(char::is_ascii_hexdigit).collect();
    let (fingerprint, path) = origin.split_once('/').unwrap();
    assert_eq!(info["hdmasterfingerprint"], fingerprint, "{info}");
    assert_eq!(info["hdkeypath"], format!("m/{path}"), "{info}");
    (key, (Fingerprint::from_str(fingerprint).unwrap(), DerivationPath::from_str(path).unwrap()))
}

/// Rule T6: each input names the key of the holder's wallet that signs it,
/// with the fingerprint and path the wallet derives it from, and nothing
/// else. A taproot input names its internal key, with no script tree.
fn assert_origins(node: &Node, psbt: &Psbt) {
    for (input, txin) in psbt.inputs.iter().zip(&psbt.unsigned_tx.input) {
        let script = &input.non_witness_utxo.as_ref().unwrap().output[txin.previous_output.vout as usize].script_pubkey;
        let (key, origin) = wallet_key(node, script);
        if script.is_p2tr() {
            let key = XOnlyPublicKey::from_str(&key).unwrap();
            assert_eq!(input.tap_internal_key, Some(key));
            assert_eq!(input.tap_key_origins, BTreeMap::from([(key, (vec![], origin))]));
            assert_eq!(input.tap_merkle_root, None);
            assert!(input.tap_scripts.is_empty() && input.bip32_derivation.is_empty());
        } else {
            let key = PublicKey::from_str(&key).unwrap();
            assert_eq!(input.bip32_derivation, BTreeMap::from([(key, origin)]));
            assert!(input.tap_key_origins.is_empty() && input.tap_internal_key.is_none());
        }
    }
}

#[test]
#[ignore]
fn migration_on_a_regtest_node() {
    let node = Node::from_env();
    let (address, pin) = server_from_env();
    let probe = Connection::open(&address, pin).unwrap_or_else(|e| panic!("{e}"));
    node.mine(110);

    // Address reuse: three payments, and a spend of the first shows the key.
    for kind in ["legacy", "p2sh-segwit", "bech32"] {
        let reused = node.address(kind);
        let mut paid = Vec::new();
        for btc in ["0.021", "0.022", "0.023"] {
            paid.push(node.pay(&reused, btc));
            node.mine(1);
        }
        node.spend(&paid[0]);
        node.mine(1);
    }
    // A taproot output shows its key itself.
    node.pay(&node.address("bech32m"), "0.024");
    // Paid once: the key is behind its hash, and the coins stay.
    node.pay(&node.address("bech32"), "0.025");
    node.mine(1);
    let exposed = 3 * (2_200_000 + 2_300_000) + 2_400_000;

    let vault = node.create_wallet("vault");
    let to = receiving(&node, &vault).into_iter().find(|d| d.starts_with("wpkh(")).map(|d| as_mainnet(&d)).unwrap();
    let holder = whole_wallet(&node, &node.holder);
    assert_eq!(holder.len(), 4, "{holder:?}");
    wait_until(&probe, &node, || true);

    let dir = std::env::temp_dir().join(format!("pq-migration-{}", node.run));
    let (feerate, max_fee) = (FEERATE.to_string(), MAX_FEE.to_string());
    let mut args = vec!["--feerate", &feerate, "--to", &to, "--max-fee", &max_fee, "--psbt-dir", dir.to_str().unwrap()];
    args.extend(holder.iter().map(String::as_str));
    let before = scan(&args);
    assert_eq!(class(&before, "at_rest_by_history"), (6, 3 * (2_200_000 + 2_300_000)));
    assert_eq!(class(&before, "at_rest_by_type"), (1, 2_400_000));
    let sweep = &before["summary"]["by_action"]["sweep"];
    assert_eq!((&sweep["key_groups"], &sweep["transactions"]), (&json!(4), &json!(4)), "{sweep}");

    let batch: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("batch.json")).unwrap()).unwrap();
    assert_eq!(batch["not_built"], json!([]));
    let as_of = before["as_of"]["height"].as_u64().unwrap();
    let (mut spent_from, mut paid_to) = (BTreeSet::new(), BTreeSet::new());
    let (mut moved, mut fees) = (0, 0);
    for t in batch["transactions"].as_array().unwrap() {
        let encoded = t["psbt"].as_str().unwrap();
        let bytes = base64::engine::general_purpose::STANDARD.decode(encoded).unwrap();
        let file =
            format!("{:03}-{}-{}.psbt", t["rank"].as_u64().unwrap(), t["key_group"].as_str().unwrap(), t["number"]);
        assert_eq!(std::fs::read(dir.join(file)).unwrap(), bytes);

        // Rules T1 and T4: the inputs of one key group, here one script, and
        // replaceable, with the lock time at the as-of block.
        let psbt = Psbt::deserialize(&bytes).unwrap();
        let tx = &psbt.unsigned_tx;
        assert_eq!(u64::from(tx.lock_time.to_consensus_u32()), as_of);
        assert!(tx.input.iter().all(|i| i.sequence == Sequence::ENABLE_RBF_NO_LOCKTIME));
        let scripts: BTreeSet<ScriptBuf> = psbt
            .inputs
            .iter()
            .zip(&tx.input)
            .map(|(i, txin)| {
                i.non_witness_utxo.as_ref().unwrap().output[txin.previous_output.vout as usize].script_pubkey.clone()
            })
            .collect();
        assert_eq!(scripts.len(), 1, "{t}");
        assert!(spent_from.insert(scripts.into_iter().next().unwrap()));

        // Rule T6: the key origins by which a signer finds its keys, as a
        // hardware signer does, are those of the holder's wallet.
        assert_origins(&node, &psbt);

        // Rule T3: one output, to a script of the second wallet that was
        // never paid.
        assert_eq!(tx.output.len(), 1);
        assert!(paid_to.insert(tx.output[0].script_pubkey.clone()));
        let destination = Address::from_script(&tx.output[0].script_pubkey, Network::Regtest).unwrap().to_string();
        assert_eq!(node.json(Some(&vault), &["getaddressinfo", &destination])["ismine"], true);
        assert_eq!(sat(&node.json(Some(&vault), &["getreceivedbyaddress", &destination, "0"])), 0);

        // The holder's wallet signs; the node checks it and the fee.
        let signed = node.json(Some(&node.holder), &["walletprocesspsbt", encoded]);
        assert_eq!(signed["complete"], true, "{t}");
        let done = node.json(None, &["finalizepsbt", signed["psbt"].as_str().unwrap()]);
        let hex = done["hex"].as_str().unwrap();
        let accepted = &node.json(None, &["testmempoolaccept", &json!([hex]).to_string()])[0];
        assert_eq!(accepted["allowed"], true, "{accepted}");
        let (fee, vsize) = (sat(&accepted["fees"]["base"]), accepted["vsize"].as_u64().unwrap());
        assert_eq!(fee, t["fee_sat"].as_u64().unwrap());
        assert!(vsize <= t["est_vbytes"].as_u64().unwrap(), "{vsize} vB, estimated {}", t["est_vbytes"]);
        assert!(fee >= FEERATE * vsize && fee <= MAX_FEE, "fee {fee} for {vsize} vB");
        node.call(None, &["sendrawtransaction", hex]);
        moved += t["value_sat"].as_u64().unwrap();
        fees += fee;
        println!("{}: {} input(s), {vsize} vB, fee {fee} sat", t["key_group"], tx.input.len());
    }
    assert_eq!(spent_from.len(), 4);
    assert_eq!(moved + fees, exposed);
    node.mine(1);
    wait_until(&probe, &node, || true);

    // Nothing of the holder is exposed any more.
    let after = scan(&holder.iter().map(String::as_str).collect::<Vec<_>>());
    assert_eq!(class(&after, "at_rest_by_history"), (0, 0));
    assert_eq!(class(&after, "at_rest_by_type"), (0, 0));
    // The second wallet holds the coins, behind keys only their hashes show.
    let held = scan(&whole_wallet(&node, &vault).iter().map(String::as_str).collect::<Vec<_>>());
    assert_eq!(class(&held, "spend_only"), (4, moved));
    assert_eq!(class(&held, "at_rest_by_history"), (0, 0));
    assert_eq!(class(&held, "at_rest_by_type"), (0, 0));
    assert_eq!(sat(&node.json(Some(&vault), &["getbalances"])["mine"]["trusted"]), moved);
    println!("moved {moved} sat of {exposed} in {} transactions, fees {fees} sat", spent_from.len());
    std::fs::remove_dir_all(&dir).unwrap();
}
