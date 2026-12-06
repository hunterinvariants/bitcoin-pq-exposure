//! Opt-in checks of the Electrum client against a real server in front of a
//! regtest node, both run by you.
//!
//! The tests make their own transactions, in new wallets of the node. The
//! first connects, then adds blocks and mempool transactions, and compares
//! the history of every script its transactions touch, read as of the block
//! it connected at, with what the blocks hold. At the end it reorganises the
//! chain and expects the as-of check to fail. The second builds scripts whose
//! lists are longer than the server's limit, `PQ_ELECTRUM_MAX_HISTORY`, such
//! as Fulcrum's `max_history`. Use a node you can throw away.
//!
//! ```text
//! mkdir -p /tmp/pq-regtest
//! bitcoind -regtest -daemon -datadir=/tmp/pq-regtest -server -rest -txindex -fallbackfee=0.0002
//! electrs --network regtest --daemon-dir /tmp/pq-regtest --db-dir /tmp/pq-regtest/electrs
//! PQ_REGTEST_DATADIR=/tmp/pq-regtest PQ_ELECTRUM_URL=tcp://127.0.0.1:60401 PQ_ELECTRUM_MAX_HISTORY=1000 \
//!   cargo test --all-features --test regtest_electrum -- --ignored --nocapture --test-threads 1
//! ```
//!
//! `bitcoin-cli` must be on the path, or named in `PQ_BITCOIN_CLI`. For an
//! `ssl://` server with a self-signed certificate, also set
//! `PQ_ELECTRUM_CERT_SHA256`. `docs/self-hosted.md` shows the same for
//! Fulcrum.

#![cfg(feature = "electrum")]

mod common;

use bitcoin::opcodes::all::OP_CHECKMULTISIG;
use bitcoin::script::Builder;
use bitcoin::{Amount, ScriptBuf, Transaction, TxOut};
use common::electrum::reference;
use common::regtest::{server_from_env, wait_until, Node};
use pq_exposure::electrum::{script_hash, Connection, ElectrumSource, Rpc};
use pq_exposure::source::{ChainSource, ScriptHistory, TransactionSource};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

/// The cases a history must be read right in, before the as-of block.
fn build(node: &Node) -> BTreeMap<&'static str, Vec<u8>> {
    let mut named = BTreeMap::new();
    node.mine(110);
    for (name, kind) in [
        ("reused-legacy", "legacy"),
        ("reused-p2sh-segwit", "p2sh-segwit"),
        ("reused-bech32", "bech32"),
        ("reused-bech32m", "bech32m"),
    ] {
        // Three payments in three blocks; the second is spent.
        let address = node.address(kind);
        let mut paid = Vec::new();
        for btc in ["0.011", "0.012", "0.013"] {
            paid.push(node.pay(&address, btc));
            node.mine(1);
        }
        node.spend(&paid[1]);
        node.mine(1);
        named.insert(name, node.script(&address));
    }
    for (name, kind) in [("unspent-legacy", "legacy"), ("unspent-bech32", "bech32")] {
        let address = node.address(kind);
        node.pay(&address, "0.007");
        node.mine(1);
        named.insert(name, node.script(&address));
    }
    // Paid and spent in the same block.
    let address = node.address("bech32");
    let paid = node.pay(&address, "0.005");
    node.spend(&paid);
    node.mine(1);
    named.insert("same-block", node.script(&address));
    // Twelve payments before the first spend.
    let address = node.address("bech32");
    let first = node.pay(&address, "0.001");
    node.mine(1);
    for _ in 1..12 {
        node.pay(&address, "0.001");
        node.mine(1);
    }
    node.spend(&first);
    node.mine(1);
    named.insert("long", node.script(&address));
    // P2PK and a bare 1-of-2 multisig.
    let (one, two) = (node.pubkey(), node.pubkey());
    let p2pk = ScriptBuf::new_p2pk(&one);
    let multisig = Builder::new()
        .push_int(1)
        .push_key(&one)
        .push_key(&two)
        .push_int(2)
        .push_opcode(OP_CHECKMULTISIG)
        .into_script();
    node.send_outputs(vec![
        TxOut { value: Amount::from_sat(300_000), script_pubkey: p2pk.clone() },
        TxOut { value: Amount::from_sat(200_000), script_pubkey: multisig.clone() },
    ]);
    node.mine(1);
    named.insert("p2pk", p2pk.to_bytes());
    named.insert("bare-multisig", multisig.to_bytes());
    named.insert("later-legacy", node.script(&node.address("legacy")));
    named.insert("later-bech32", node.script(&node.address("bech32")));
    named
}

/// After the as-of block: spends and payments in new blocks and in the
/// mempool. None of it may change a history read as of that block.
fn after_as_of(node: &Node, named: &BTreeMap<&str, Vec<u8>>) {
    let unspent = |name: &str| -> (String, u32) {
        let script = hex::encode(&named[name]);
        let list = node.json(Some(&node.holder), &["listunspent", "0"]);
        let utxo = list.as_array().unwrap().iter().find(|u| u["scriptPubKey"] == script.as_str()).unwrap();
        (utxo["txid"].as_str().unwrap().to_string(), utxo["vout"].as_u64().unwrap() as u32)
    };
    let address = |name: &str| -> String {
        let script = ScriptBuf::from_bytes(named[name].clone());
        bitcoin::Address::from_script(&script, bitcoin::Network::Regtest).unwrap().to_string()
    };
    node.spend(&unspent("unspent-legacy"));
    node.mine(1);
    node.pay(&address("reused-bech32m"), "0.004");
    node.spend(&unspent("reused-p2sh-segwit"));
    node.mine(1);
    node.pay(&address("later-legacy"), "0.003");
    node.mine(1);
    node.spend(&unspent("unspent-bech32"));
    node.spend(&unspent("reused-legacy"));
    node.pay(&address("later-bech32"), "0.003");
}

/// Waits until the server has the node's tip and sees every mempool
/// transaction in the history of the scripts it pays.
fn wait_for_server(probe: &Connection, node: &Node, mempool: &[&Transaction]) {
    wait_until(probe, node, || {
        mempool.iter().all(|tx| {
            let id = json!(tx.compute_txid().to_string());
            tx.output.iter().filter(|o| !o.script_pubkey.is_op_return()).all(|o| {
                let hash = json!(script_hash(o.script_pubkey.as_bytes()));
                let history = probe.call("blockchain.scripthash.get_history", vec![hash]).unwrap();
                history.as_array().unwrap().iter().any(|entry| entry["tx_hash"] == id)
            })
        })
    });
}

#[test]
#[ignore]
fn histories_on_a_regtest_node() {
    let node = Node::from_env();
    let (address, pin) = server_from_env();
    let open = || Connection::open(&address, pin).unwrap_or_else(|e| panic!("{e}"));

    // What an earlier run left in the mempool is mined here, but it is not
    // this run's: the second test leaves a script there that goes over the
    // server's limit once mined.
    let start = node.tip();
    let earlier: BTreeSet<String> =
        node.json(None, &["getrawmempool"]).as_array().unwrap().iter().map(|id| id.as_str().unwrap().into()).collect();
    let named = build(&node);
    wait_for_server(&open(), &node, &[]);
    let source = ElectrumSource::connect(open()).unwrap();
    let as_of = source.as_of().clone();
    assert_eq!(as_of.block_hash, node.call(None, &["getblockhash", &as_of.height.to_string()]));
    println!("{address}: {}, as of block {}", source.server(), as_of.height);

    after_as_of(&node, &named);
    let chain = node.chain();
    let mempool: Vec<&Transaction> = chain.iter().filter(|(h, _)| *h <= 0).map(|(_, tx)| tx).collect();
    assert_eq!(mempool.len(), 3);
    wait_for_server(&open(), &node, &mempool);

    // Every script this run's transactions pay to.
    let mut scripts: BTreeSet<Vec<u8>> = named.values().cloned().collect();
    let ours = |(h, tx): &&(i64, Transaction)| {
        (*h <= 0 || *h > i64::from(start)) && !earlier.contains(&tx.compute_txid().to_string())
    };
    for (_, tx) in chain.iter().filter(ours) {
        scripts
            .extend(tx.output.iter().filter(|o| !o.script_pubkey.is_op_return()).map(|o| o.script_pubkey.to_bytes()));
    }
    for script in &scripts {
        let found = source.history(script).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(found, reference(&chain, script, as_of.height), "script {}", hex::encode(script));
    }
    println!("{} scripts: each history equals the blocks up to {}", scripts.len(), as_of.height);

    // The cases happened as built.
    let history = |name: &str| source.history(&named[name]).unwrap();
    for name in ["reused-legacy", "reused-p2sh-segwit", "reused-bech32", "reused-bech32m"] {
        let h = history(name);
        assert_eq!((h.spends.len(), h.utxos.len()), (1, 2), "{name}");
    }
    for name in ["unspent-legacy", "unspent-bech32"] {
        let h = history(name);
        assert_eq!((h.spends.len(), h.utxos.len()), (0, 1), "{name}: spent after the as-of block");
    }
    let same = history("same-block");
    assert_eq!(same.spends[0].height, same.first_output.unwrap().height);
    assert_eq!(history("later-legacy"), ScriptHistory::default());
    assert_eq!(history("later-bech32"), ScriptHistory::default());

    for (_, tx) in chain.iter().filter(|(h, _)| *h >= 1).step_by(5) {
        let id = tx.compute_txid().to_string();
        assert_eq!(hex::encode(source.transaction(&id).unwrap()), node.call(None, &["getrawtransaction", &id]));
    }
    let short = ElectrumSource::connect(open()).unwrap().with_max_txs(5);
    let err = short.history(&named["long"]).unwrap_err().to_string();
    assert!(err.contains("the limit is 5"), "{err}");
    source.check_as_of().unwrap();

    let replaced = as_of.block_hash.clone();
    node.call(None, &["invalidateblock", &replaced]);
    node.mine(6);
    wait_for_server(&open(), &node, &[]);
    let err = source.check_as_of().unwrap_err().to_string();
    assert!(err.contains(&format!("block {} changed from {replaced}", as_of.height)), "{err}");
    println!("after a reorganisation: {err}");
}

/// Over the server's limit, `PQ_ELECTRUM_MAX_HISTORY` (Fulcrum's
/// `max_history`, at least 1000): a script with more transactions, a script
/// with more unspent outputs, and a script whose mempool takes its history
/// over the limit. Each history is the one the blocks hold, or refused with
/// an error that names `max_history`. With Fulcrum, its lists are checked to
/// be cut.
#[test]
#[ignore]
fn lists_over_the_server_limit() {
    let node = Node::from_env();
    let (address, pin) = server_from_env();
    let open = || Connection::open(&address, pin).unwrap_or_else(|e| panic!("{e}"));
    let max: usize = std::env::var("PQ_ELECTRUM_MAX_HISTORY")
        .unwrap_or_else(|_| panic!("PQ_ELECTRUM_MAX_HISTORY is not set"))
        .parse()
        .unwrap();
    node.mine(110);

    // More transactions than the limit.
    let over = node.address("bech32");
    node.pay_often(&over, max + 1);
    // More unspent outputs than the limit, in one transaction; one is spent.
    let outputs = node.address("bech32");
    let script = ScriptBuf::from_bytes(node.script(&outputs));
    node.send_outputs(vec![TxOut { value: Amount::from_sat(10_000), script_pubkey: script }; max + 2]);
    node.mine(1);
    let funding = node.json(Some(&node.holder), &["listunspent", "1", "9999999", &json!([outputs]).to_string()]);
    let first = &funding.as_array().unwrap()[0];
    node.spend(&(first["txid"].as_str().unwrap().to_string(), first["vout"].as_u64().unwrap() as u32));
    node.mine(1);
    // One transaction less than the limit, then two in the mempool, one of
    // which spends a confirmed output.
    let mempool = node.address("bech32");
    let paid = node.pay_often(&mempool, max - 1);
    let (over, outputs, mempool) = (node.script(&over), node.script(&outputs), node.script(&mempool));

    wait_for_server(&open(), &node, &[]);
    let source = ElectrumSource::connect(open()).unwrap().with_max_txs(max + 10);
    let as_of = source.as_of().height;
    node.spend(&paid);
    let to = bitcoin::Address::from_script(&ScriptBuf::from_bytes(mempool.clone()), bitcoin::Network::Regtest);
    node.pay(&to.unwrap().to_string(), "0.0001");
    let probe = open();
    let ask = |method: &str, script: &[u8]| probe.call(method, vec![json!(script_hash(script))]);
    let length = |v: Value| v.as_array().unwrap().len();
    let confirmed = |v: Value| v.as_array().unwrap().iter().filter(|u| u["height"].as_i64() > Some(0)).count();
    // Fulcrum lists the two in get_mempool, electrs 0.12.1 in the history.
    let in_mempool = || match ask("blockchain.scripthash.get_mempool", &mempool) {
        Ok(list) => length(list),
        Err(_) => {
            let history = ask("blockchain.scripthash.get_history", &mempool).unwrap();
            length(history.clone()) - confirmed(history)
        }
    };
    wait_until(&probe, &node, || in_mempool() == 2);
    let ask = |method: &str, script: &[u8]| ask(method, script).unwrap();

    let (history, unspent, with_mempool) = (
        length(ask("blockchain.scripthash.get_history", &over)),
        confirmed(ask("blockchain.scripthash.listunspent", &outputs)),
        length(ask("blockchain.scripthash.get_history", &mempool)),
    );
    println!("{address}: {}, as of block {as_of}, limit {max}", source.server());
    println!("  {} transactions: the history lists {history}", max + 1);
    println!("  {} unspent outputs: the list of unspent outputs has {unspent} confirmed", max + 1);
    println!("  {} confirmed and 2 mempool transactions: the history lists {with_mempool}", max - 1);
    let fulcrum = source.server().starts_with("Fulcrum ");
    if fulcrum {
        assert_eq!((history, unspent, with_mempool), (0, 0, max - 1), "Fulcrum cuts each list");
    }

    let chain = node.chain();
    match source.history(&over) {
        Ok(found) => assert_eq!(found, reference(&chain, &over, as_of)),
        Err(err) => {
            let err = err.to_string();
            assert!(fulcrum && err.contains("the history is longer than the server's max_history"), "{err}");
            println!("  {err}");
        }
    }
    for (script, utxos) in [(&outputs, max + 1), (&mempool, max - 1)] {
        let found = source.history(script).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(found.utxos.len(), utxos);
        assert_eq!(found, reference(&chain, script, as_of), "script {}", hex::encode(script));
    }
    println!("  the other two histories equal the blocks up to {as_of}");
    source.check_as_of().unwrap();
}
