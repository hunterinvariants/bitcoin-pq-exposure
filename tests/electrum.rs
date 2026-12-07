//! The Electrum backend against a fake server: histories read at the as-of
//! block on random chains, what the backend refuses, Fulcrum's cut lists,
//! and the connection over TCP and TLS.

#![cfg(feature = "electrum")]

mod common;

use bitcoin::absolute::LockTime;
use bitcoin::hashes::{hash160, sha256, Hash};
use bitcoin::secp256k1::{PublicKey, Secp256k1, SecretKey};
use bitcoin::transaction::Version;
use bitcoin::{Amount, OutPoint, ScriptBuf, Sequence, Transaction, TxIn, TxOut, Txid, Witness};
use common::electrum::{reference, serve, spawn_tcp, ChangeList, FakeChain, FakeClient, Quirks, Seen};
use pq_exposure::electrum::{script_hash, CertificatePin, Connection, ElectrumSource, Rpc, ServerAddress};
use pq_exposure::source::{AsOf, ChainSource, MemorySource, OutputRef, ScriptHistory, TransactionSource};
use pq_exposure::{scan, ScanRequest};
use serde_json::{json, Value};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

/// The random chains are read at this block. Blocks above it, and the
/// mempool, arrive while the scan runs.
const AS_OF: u32 = 20;
const LAST_BLOCK: i64 = 26;

/// P2WPKH scripts of keys 1 to 8, and the keys.
fn scripts() -> Vec<([u8; 33], Vec<u8>)> {
    let secp = Secp256k1::new();
    (1u8..=8)
        .map(|i| {
            let key = PublicKey::from_secret_key(&secp, &SecretKey::from_slice(&[i; 32]).unwrap()).serialize();
            let mut script = vec![0x00, 0x14];
            script.extend_from_slice(&hash160::Hash::hash(&key).to_byte_array());
            (key, script)
        })
        .collect()
}

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        // xorshift64*
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 33) as usize % n
    }

    fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }
}

/// A chain of blocks 1 to `LAST_BLOCK` and a mempool, whose transactions
/// pay to the scripts of [`scripts`] and spend each other's outputs, also
/// within one block. The tip the server names is `AS_OF`.
fn random_chain(seed: u64) -> FakeChain {
    let scripts = scripts();
    let mut rng = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let mut chain = FakeChain::new(AS_OF);
    chain.reverse_history = seed % 2 == 1;
    let mut pool: Vec<(OutPoint, usize)> = Vec::new();
    let mut counter = 0u32;
    let heights: Vec<i64> =
        (1..=LAST_BLOCK).flat_map(|h| std::iter::repeat_n(h, 1 + rng.below(3))).chain([0, -1, 0]).collect();
    for height in heights {
        counter += 1;
        let mut input = Vec::new();
        if !pool.is_empty() && rng.chance(70) {
            for _ in 0..1 + rng.below(pool.len().min(3)) {
                let (outpoint, owner) = pool.swap_remove(rng.below(pool.len()));
                let witness = Witness::from_slice(&[vec![0x30; 71], scripts[owner].0.to_vec()]);
                input.push(TxIn {
                    previous_output: outpoint,
                    script_sig: ScriptBuf::new(),
                    sequence: Sequence::MAX,
                    witness,
                });
            }
        } else {
            let txid = Txid::from_byte_array(sha256::Hash::hash(&counter.to_le_bytes()).to_byte_array());
            input.push(TxIn {
                previous_output: OutPoint { txid, vout: 0 },
                script_sig: ScriptBuf::new(),
                sequence: Sequence::MAX,
                witness: Witness::new(),
            });
        }
        let output: Vec<(usize, TxOut)> = (0..1 + rng.below(3))
            .map(|_| {
                let owner = rng.below(scripts.len());
                let value = Amount::from_sat(1_000 + rng.below(100_000) as u64);
                (owner, TxOut { value, script_pubkey: ScriptBuf::from_bytes(scripts[owner].1.clone()) })
            })
            .collect();
        let tx = Transaction {
            version: Version::TWO,
            lock_time: LockTime::from_consensus(counter),
            input,
            output: output.iter().map(|(_, o)| o.clone()).collect(),
        };
        let txid = tx.compute_txid();
        for (vout, (owner, _)) in output.iter().enumerate() {
            pool.push((OutPoint { txid, vout: vout as u32 }, *owner));
        }
        chain.add(height, tx);
    }
    chain
}

fn connect(chain: FakeChain) -> ElectrumSource<FakeClient> {
    ElectrumSource::connect(FakeClient::new(chain)).unwrap()
}

/// On 300 random chains, every script's history is the one the chain holds
/// at the as-of block: blocks found during the scan and the mempool change
/// nothing, and the order in which the server lists the history does not
/// matter. The chains are checked to contain each case that needs care.
#[test]
fn histories_are_read_as_of_the_block() {
    let (mut spent_later, mut same_block, mut spent_in_mempool, mut with_spend) = (0, 0, 0, 0);
    for seed in 1..=300 {
        let chain = random_chain(seed);
        let source = connect(chain.clone());
        assert_eq!(source.as_of(), &AsOf { height: AS_OF, block_hash: chain.block_hash(AS_OF) });
        for (_, script) in scripts() {
            let found = source.history(&script).unwrap();
            let expected = reference(&chain.txs, &script, AS_OF);
            assert_eq!(found, expected, "seed {seed}, script {}", hex::encode(&script));

            with_spend += usize::from(!expected.spends.is_empty());
            for utxo in &expected.utxos {
                let spender = chain.txs.iter().find(|(_, tx)| {
                    tx.input
                        .iter()
                        .any(|i| i.previous_output.txid.to_string() == utxo.txid && i.previous_output.vout == utxo.vout)
                });
                match spender {
                    Some((h, _)) if *h > 0 => spent_later += 1,
                    Some(_) => spent_in_mempool += 1,
                    None => {}
                }
            }
            if let Some(spend) = expected.spends.first() {
                let tx = chain.txs.iter().find(|(_, tx)| tx.compute_txid().to_string() == spend.txid).unwrap();
                let prev = tx.1.input[spend.vin as usize].previous_output.txid.to_string();
                let funding = chain.txs.iter().find(|(_, t)| t.compute_txid().to_string() == prev).unwrap();
                same_block += usize::from(funding.0 == tx.0);
            }
        }
    }
    assert!(
        with_spend > 100 && spent_later > 20 && spent_in_mempool > 5 && same_block > 5,
        "spend {with_spend}, spent later {spent_later}, in the mempool {spent_in_mempool}, same block {same_block}"
    );
}

/// The scan through the Electrum backend gives the report a chain source
/// holding the reference histories gives, but for the backend's name.
#[test]
fn a_scan_through_electrum_matches_the_same_chain_in_memory() {
    for seed in 1..=20 {
        let chain = random_chain(seed);
        let all: Vec<Vec<u8>> = scripts().into_iter().map(|(_, s)| s).collect();
        let mut memory = MemorySource::new(AsOf { height: AS_OF, block_hash: chain.block_hash(AS_OF) });
        for script in &all {
            let history = reference(&chain.txs, script, AS_OF);
            for utxo in history.utxos {
                memory.add_utxo(script, utxo);
            }
            if let Some(first) = history.first_output {
                memory.add_output(script, first);
            }
            for spend in history.spends {
                let raw = chain.answer("blockchain.transaction.get", &[json!(spend.txid)]).unwrap();
                let raw = hex::decode(raw.as_str().unwrap()).unwrap();
                memory.add_spend(script, &raw, spend.vin, spend.height).unwrap();
            }
        }
        let request = ScanRequest { scripts: all, ..Default::default() };
        let mut through_electrum = serde_json::to_value(scan(&request, &connect(chain)).unwrap()).unwrap();
        let in_memory = serde_json::to_value(scan(&request, &memory).unwrap()).unwrap();
        assert_eq!(through_electrum["backend"]["kind"], "electrum");
        through_electrum["backend"]["kind"] = json!("memory");
        assert_eq!(through_electrum, in_memory, "seed {seed}");
    }
}

/// One output to `script`, at the given height, in a transaction whose id
/// depends on `n`.
fn deposit(chain: &mut FakeChain, n: u32, height: i64, script: &[u8], value: u64) -> String {
    let txid = Txid::from_byte_array(sha256::Hash::hash(&n.to_le_bytes()).to_byte_array());
    chain.add(
        height,
        Transaction {
            version: Version::TWO,
            lock_time: LockTime::from_consensus(n),
            input: vec![TxIn {
                previous_output: OutPoint { txid, vout: 0 },
                script_sig: ScriptBuf::new(),
                sequence: Sequence::MAX,
                witness: Witness::new(),
            }],
            output: vec![TxOut {
                value: Amount::from_sat(value),
                script_pubkey: ScriptBuf::from_bytes(script.to_vec()),
            }],
        },
    )
}

/// A transaction that spends output 0 of `funding` with the key of `owner`.
fn spend(chain: &mut FakeChain, height: i64, funding: &str, owner: &[u8; 33]) -> String {
    chain.add(
        height,
        Transaction {
            version: Version::TWO,
            lock_time: LockTime::ZERO,
            input: vec![TxIn {
                previous_output: OutPoint { txid: funding.parse().unwrap(), vout: 0 },
                script_sig: ScriptBuf::new(),
                sequence: Sequence::MAX,
                witness: Witness::from_slice(&[vec![0x30; 71], owner.to_vec()]),
            }],
            output: vec![TxOut { value: Amount::from_sat(500), script_pubkey: ScriptBuf::from_bytes(vec![0x51]) }],
        },
    )
}

/// An output that a block above the as-of block spends, and one that a
/// mempool transaction spends, are reported unspent with their value. An
/// output created above the as-of block is not reported.
#[test]
fn an_output_spent_after_the_as_of_block_is_still_unspent() {
    let (key, script) = scripts().remove(0);
    let mut chain = FakeChain::new(100);
    let a = deposit(&mut chain, 1, 90, &script, 40_000);
    let b = deposit(&mut chain, 2, 95, &script, 50_000);
    deposit(&mut chain, 3, 101, &script, 60_000);
    spend(&mut chain, 103, &a, &key);
    spend(&mut chain, 0, &b, &key);
    let source = connect(chain);
    let history = source.history(&script).unwrap();
    let mut found: Vec<(String, u64, u32)> =
        history.utxos.iter().map(|u| (u.txid.clone(), u.value_sat, u.height)).collect();
    found.sort();
    let mut expected = vec![(a.clone(), 40_000, 90), (b, 50_000, 95)];
    expected.sort();
    assert_eq!(found, expected);
    assert!(history.spends.is_empty(), "no spend at or before block 100");
    assert_eq!(history.first_output, Some(OutputRef { txid: a, vout: 0, height: 90 }));
}

/// Once the first spend is found, the unspent outputs come from
/// `listunspent`. Each is checked against the transaction that created it:
/// a changed value, an output that is not there or pays another script,
/// and an output spent at or before the as-of block are refused.
#[test]
fn the_unspent_outputs_a_server_lists_are_checked() {
    let (key, script) = scripts().remove(0);
    let other = scripts().remove(1).1;
    let mut chain = FakeChain::new(100);
    let a = deposit(&mut chain, 1, 90, &script, 40_000);
    let b = chain.add(
        95,
        Transaction {
            version: Version::TWO,
            lock_time: LockTime::from_consensus(2),
            input: vec![TxIn {
                previous_output: OutPoint { txid: Txid::all_zeros(), vout: 0 },
                script_sig: ScriptBuf::new(),
                sequence: Sequence::MAX,
                witness: Witness::new(),
            }],
            output: vec![
                TxOut { value: Amount::from_sat(25_000), script_pubkey: ScriptBuf::from_bytes(script.clone()) },
                TxOut { value: Amount::from_sat(777), script_pubkey: ScriptBuf::from_bytes(other) },
            ],
        },
    );
    spend(&mut chain, 96, &a, &key);
    let history = connect(chain.clone()).history(&script).unwrap();
    let found: Vec<(&str, u32, u64)> = history.utxos.iter().map(|u| (u.txid.as_str(), u.vout, u.value_sat)).collect();
    assert_eq!(found, [(b.as_str(), 0, 25_000)]);
    assert_eq!(history.spends.len(), 1);

    let spent_a = json!({"tx_hash": a, "tx_pos": 0, "value": 40_000, "height": 90});
    let lies: [(ChangeList, &str); 5] = [
        (Arc::new(|list| list[0]["value"] = json!(1)), "listed with 1 sat, and the transaction pays 25000 sat"),
        (Arc::new(|list| list[0]["value"] = json!(u64::MAX)), "and the transaction pays 25000 sat"),
        (Arc::new(|list| list[0]["tx_pos"] = json!(1)), "output 1 of"),
        (Arc::new(|list| list[0]["tx_pos"] = json!(7)), "output 7 of"),
        (Arc::new(move |list| list.push(spent_a.clone())), "is spent at or before the as-of block"),
    ];
    for (lie, expected) in lies {
        let mut lying = chain.clone();
        lying.change_unspent = Some(lie);
        let err = connect(lying).history(&script).unwrap_err().to_string();
        assert!(err.contains(expected), "{err}");
    }
}

/// Without a spend, every transaction of the history is read; past the
/// limit that is an error, and not a "never spent". With a spend in the
/// first block, the unspent outputs the server lists are read to check
/// them, and they count towards the limit too. Transactions are asked for
/// in rounds.
#[test]
fn a_history_too_long_to_read_is_an_error() {
    let (key, script) = scripts().remove(0);
    let mut chain = FakeChain::new(1_000);
    let first = deposit(&mut chain, 0, 10, &script, 1_000);
    for n in 1..120 {
        deposit(&mut chain, n, 10 + i64::from(n), &script, 1_000);
    }
    let client = FakeClient::new(chain.clone());
    let source = ElectrumSource::connect(client.clone()).unwrap().with_max_txs(100);
    let err = source.history(&script).unwrap_err().to_string();
    assert!(err.contains("the history has 120 transactions up to the as-of block"), "{err}");
    assert!(err.contains(&format!("script {}", hex::encode(&script))), "{err}");
    let source = ElectrumSource::connect(FakeClient::new(chain.clone())).unwrap().with_max_txs(30);
    let err = source.history(&script).unwrap_err().to_string();
    assert!(err.contains("read 30 of them, the limit is 30"), "{err}");

    let client = FakeClient::new(chain.clone());
    let source = ElectrumSource::connect(client.clone()).unwrap().with_max_txs(120);
    assert_eq!(source.history(&script).unwrap().utxos.len(), 120);
    let rounds: Vec<usize> =
        client.rounds.lock().unwrap().iter().filter(|r| r[0] == "blockchain.transaction.get").map(Vec::len).collect();
    assert_eq!(rounds.iter().sum::<usize>(), 120, "each transaction is read once");
    assert!(rounds.len() <= 4 && rounds.iter().all(|n| *n <= 50), "{rounds:?}");

    let mut spent = chain;
    spend(&mut spent, 10, &first, &key);
    let err = connect(spent.clone()).with_max_txs(100).history(&script).unwrap_err().to_string();
    assert!(err.contains("checking the 119 unspent outputs takes 71 more transactions after the 50 read"), "{err}");
    let history = connect(spent).with_max_txs(121).history(&script).unwrap();
    assert_eq!((history.spends.len(), history.utxos.len()), (1, 119));
}

#[test]
fn a_server_that_sends_another_transaction_is_refused() {
    let (key, script) = scripts().remove(0);
    let mut chain = FakeChain::new(100);
    let funding = deposit(&mut chain, 1, 50, &script, 10_000);
    let spender = spend(&mut chain, 60, &funding, &key);
    let other = chain.txs[0].1.clone();
    chain.swap = Some((spender.clone(), other.clone()));
    let source = connect(chain);
    let err = source.history(&script).unwrap_err().to_string();
    assert!(err.contains(&format!("transaction {spender} hashes to {}", other.compute_txid())), "{err}");
    let err = source.transaction(&spender).unwrap_err().to_string();
    assert!(err.contains("hashes to"), "{err}");
    assert!(source.transaction("not a txid").is_err());
}

#[test]
fn the_server_must_speak_the_protocol_and_keep_the_as_of_block() {
    let mut chain = FakeChain::new(100);
    chain.protocol = "1.2".into();
    let err = ElectrumSource::connect(FakeClient::new(chain.clone())).err().unwrap().to_string();
    assert!(err.contains("FakeElectrum 1.0 answers with protocol 1.2"), "{err}");

    chain.protocol = "1.4".into();
    let client = FakeClient::new(chain);
    let source = ElectrumSource::connect(client.clone()).unwrap();
    assert_eq!(source.server(), "FakeElectrum 1.0");
    source.check_as_of().unwrap();
    client.chain.lock().unwrap().reorged.insert(100);
    let err = source.check_as_of().unwrap_err().to_string();
    assert!(err.starts_with("backend error: block 100 changed from"), "{err}");
}

/// What the server writes is shown without its control characters: its
/// name and its protocol cannot move the cursor or clear a terminal. Its
/// errors are checked over TCP, in the tests of the command-line tool.
#[test]
fn text_from_the_server_is_shown_without_control_characters() {
    let mut chain = FakeChain::new(100);
    chain.name = "Evil\u{1b}[2J\u{7} 1.0".into();
    let source = ElectrumSource::connect(FakeClient::new(chain.clone())).unwrap();
    assert_eq!(source.server(), "Evil[2J 1.0");

    chain.protocol = "1.2\u{1b}[31m".into();
    let err = ElectrumSource::connect(FakeClient::new(chain)).err().unwrap().to_string();
    assert!(err.contains("Evil[2J 1.0 answers with protocol 1.2[31m"), "{err}");
    for text in [source.server().to_string(), err] {
        assert!(!text.chars().any(char::is_control), "{text:?}");
    }
}

/// A transaction the server sends that does not decode is named by its
/// txid and the method, and by the script whose history needed it.
#[test]
fn a_transaction_that_does_not_decode_is_named() {
    let (_, script) = scripts().remove(0);
    let mut chain = FakeChain::new(100);
    let id = deposit(&mut chain, 1, 90, &script, 40_000);
    chain.garbled = Some((id.clone(), "0200000000".into()));
    let err = connect(chain).history(&script).unwrap_err().to_string();
    let named = format!(
        "backend error: script {}: blockchain.transaction.get {id}: the transaction does not decode: ",
        hex::encode(&script)
    );
    assert!(err.starts_with(&named), "{err}");
}

#[test]
fn a_server_error_names_the_script_and_the_method() {
    let (_, script) = scripts().remove(0);
    let mut chain = FakeChain::new(100);
    chain.fail.insert("blockchain.scripthash.get_history".into(), "history too large".into());
    let err = connect(chain).history(&script).unwrap_err().to_string();
    assert_eq!(
        err,
        format!("backend error: script {}: blockchain.scripthash.get_history: history too large", hex::encode(&script))
    );
}

/// A script longer than any with an address, such as a P2PK script, is
/// named by its first 16 and last 4 bytes.
#[test]
fn a_server_error_names_a_long_script_by_its_ends() {
    let (key, _) = scripts().remove(0);
    let mut script = vec![0x21];
    script.extend_from_slice(&key);
    script.push(0xac);
    let mut chain = FakeChain::new(100);
    chain.fail.insert("blockchain.scripthash.get_history".into(), "history too large".into());
    let err = connect(chain).history(&script).unwrap_err().to_string();
    let full = hex::encode(&script);
    assert_eq!(
        err,
        format!(
            "backend error: script {}…{}: blockchain.scripthash.get_history: history too large",
            &full[..32],
            &full[full.len() - 8..]
        )
    );
}

/// One transaction at `height` that pays `count` outputs to `script`.
fn deposit_many(chain: &mut FakeChain, n: u32, height: i64, script: &[u8], count: usize) -> String {
    let txid = Txid::from_byte_array(sha256::Hash::hash(&n.to_le_bytes()).to_byte_array());
    let output = TxOut { value: Amount::from_sat(1_000), script_pubkey: ScriptBuf::from_bytes(script.to_vec()) };
    chain.add(
        height,
        Transaction {
            version: Version::TWO,
            lock_time: LockTime::from_consensus(n),
            input: vec![TxIn {
                previous_output: OutPoint { txid, vout: 0 },
                script_sig: ScriptBuf::new(),
                sequence: Sequence::MAX,
                witness: Witness::new(),
            }],
            output: vec![output; count],
        },
    )
}

fn ask(chain: &FakeChain, method: &str, script: &[u8]) -> Value {
    chain.answer(method, &[json!(script_hash(script))]).unwrap()
}

/// On 300 random chains served as Fulcrum with a small `max_history`, each
/// history is the one the chain holds at the as-of block, or an error that
/// names `max_history`: a cut list is never read as a whole one. Each chain
/// also has one transaction with many outputs to one script, and the chains
/// are checked to contain each of Fulcrum's cuts.
#[test]
fn a_list_cut_by_fulcrum_is_never_taken_for_a_whole_one() {
    let (mut whole, mut refused, mut unspent_cut, mut mempool_cut) = (0, 0, 0, 0);
    for seed in 1..=300 {
        let mut uncut = random_chain(seed);
        let index = seed as usize;
        let height = 1 + (seed % u64::from(AS_OF)) as i64;
        deposit_many(&mut uncut, 10_000 + seed as u32, height, &scripts()[index % 8].1, 8 + index % 24);
        let chain = uncut.clone().fulcrum(10 + index % 24);
        let client = FakeClient::new(chain.clone());
        let source = ElectrumSource::connect(client.clone()).unwrap();
        for (_, script) in scripts() {
            match source.history(&script) {
                Ok(found) => {
                    assert_eq!(found, reference(&chain.txs, &script, AS_OF), "seed {seed}, {}", hex::encode(&script));
                    whole += 1;
                    let method = "blockchain.scripthash.listunspent";
                    unspent_cut += usize::from(ask(&chain, method, &script) != ask(&uncut, method, &script));
                    let method = "blockchain.scripthash.get_history";
                    let cut = ask(&chain, method, &script);
                    mempool_cut +=
                        usize::from(cut != json!([]) && cut != ask(&uncut, method, &script) && !found.utxos.is_empty());
                }
                Err(err) => {
                    let err = err.to_string();
                    assert!(err.contains("the history is longer than the server's max_history"), "seed {seed}: {err}");
                    refused += 1;
                }
            }
        }
        let asked = client.rounds.lock().unwrap().concat();
        assert!(!asked.iter().any(|m| m == "blockchain.scripthash.listunspent"), "seed {seed}");
    }
    assert!(
        whole > 1000 && refused > 500 && unspent_cut > 80 && mempool_cut > 50,
        "whole {whole}, refused {refused}, unspent cut {unspent_cut}, mempool cut {mempool_cut}"
    );
}

/// Each of Fulcrum's cuts, on a chain served with `max_history` 4.
#[test]
fn what_fulcrum_cuts_is_found_or_refused() {
    let scripts = scripts();
    let mut chain = FakeChain::new(100);
    // Five transactions: Fulcrum answers an empty history.
    let first = deposit(&mut chain, 1, 10, &scripts[0].1, 1_000);
    for n in 2..=5 {
        deposit(&mut chain, n, 10 + i64::from(n), &scripts[0].1, 1_000);
    }
    // First used above the as-of block, in the mempool, and never.
    deposit(&mut chain, 6, 101, &scripts[1].1, 1_000);
    deposit(&mut chain, 7, 0, &scripts[2].1, 1_000);
    // Five unspent outputs: the confirmed part of the list of unspent
    // outputs is left out.
    let many = deposit_many(&mut chain, 8, 50, &scripts[4].1, 6);
    spend(&mut chain, 60, &many, &scripts[4].0);
    // Three confirmed transactions and two in the mempool, one of which
    // spends a confirmed output: the mempool part of the history is left out.
    let a = deposit(&mut chain, 9, 20, &scripts[5].1, 1_000);
    deposit(&mut chain, 10, 21, &scripts[5].1, 1_000);
    deposit(&mut chain, 11, 22, &scripts[5].1, 1_000);
    spend(&mut chain, 0, &a, &scripts[5].0);
    deposit(&mut chain, 12, 0, &scripts[5].1, 1_000);
    // Five transactions above the as-of block, and five in the mempool:
    // Fulcrum answers an empty history, and the script was unused at the
    // as-of block.
    for n in 13..=17 {
        deposit(&mut chain, n, 101 + i64::from(n), &scripts[6].1, 1_000);
        deposit(&mut chain, n + 100, 0, &scripts[7].1, 1_000);
    }

    let uncut = chain.clone();
    let chain = chain.fulcrum(4);
    assert_eq!(ask(&chain, "blockchain.scripthash.get_history", &scripts[0].1), json!([]));
    assert_eq!(ask(&chain, "blockchain.scripthash.listunspent", &scripts[4].1), json!([]));
    assert_eq!(ask(&chain, "blockchain.scripthash.get_history", &scripts[5].1).as_array().unwrap().len(), 3);
    for (_, script) in &scripts[6..=7] {
        assert_eq!(ask(&chain, "blockchain.scripthash.get_history", script), json!([]));
    }

    let source = connect(chain.clone());
    let err = source.history(&scripts[0].1).unwrap_err().to_string();
    let expected = format!("Fulcrum 2.1.4 sends an empty history, but {first} in block 10 pays to the script");
    assert!(err.contains(&expected), "{err}");
    for i in [1, 2, 3, 6, 7] {
        assert_eq!(source.history(&scripts[i].1).unwrap(), ScriptHistory::default());
    }
    for (i, utxos) in [(4, 5), (5, 3)] {
        let found = source.history(&scripts[i].1).unwrap();
        assert_eq!(found.utxos.len(), utxos);
        assert_eq!(found, reference(&chain.txs, &scripts[i].1, 100));
    }

    let source = connect(chain).with_max_txs(2);
    let err = source.history(&scripts[5].1).unwrap_err().to_string();
    assert!(
        err.contains(
            "the history has 3 transactions up to the as-of block, and the limit is 2; \
             from Fulcrum 2.1.4 every one of them is read"
        ),
        "{err}"
    );

    // Another server is read as before, and never asked for a first use.
    let client = FakeClient::new(uncut.clone());
    let source = ElectrumSource::connect(client.clone()).unwrap();
    for (_, script) in &scripts {
        assert_eq!(source.history(script).unwrap(), reference(&uncut.txs, script, 100));
    }
    assert!(!client.rounds.lock().unwrap().concat().iter().any(|m| m == "blockchain.scripthash.get_first_use"));
}

/// A chain for the socket tests: one script with a spend and an output.
fn small_chain() -> (FakeChain, Vec<u8>) {
    let (key, script) = scripts().remove(0);
    let mut chain = FakeChain::new(100);
    let funding = deposit(&mut chain, 1, 50, &script, 10_000);
    deposit(&mut chain, 2, 60, &script, 20_000);
    spend(&mut chain, 70, &funding, &key);
    (chain, script)
}

fn open(address: &str, pin: Option<CertificatePin>) -> Result<Connection, String> {
    Connection::open(&address.parse::<ServerAddress>().unwrap(), pin).map_err(|e| e.to_string())
}

/// Over TCP, with a notification before every answer and the answers to
/// requests sent together in reverse order, the history is the same as
/// in memory.
#[test]
fn answers_are_matched_by_id_over_tcp() {
    let (chain, script) = small_chain();
    let expected = connect(chain.clone()).history(&script).unwrap();
    let (address, seen) =
        spawn_tcp(Arc::new(Mutex::new(chain.clone())), Quirks { notify: true, reverse: true, close_at: None });
    let connection = open(&address, None).unwrap();
    let ids: Vec<String> = chain.txs.iter().map(|(_, tx)| tx.compute_txid().to_string()).collect();
    let requests: Vec<(&str, Vec<Value>)> =
        ids.iter().map(|id| ("blockchain.transaction.get", vec![json!(id)])).collect();
    let answers = connection.calls(&requests).unwrap();
    for (id, answer) in ids.iter().zip(&answers) {
        assert_eq!(answer, &chain.answer("blockchain.transaction.get", &[json!(id)]).unwrap());
    }
    assert!(seen.lock().unwrap().largest_group >= 2, "the requests were sent together");

    let source = ElectrumSource::connect(connection).unwrap();
    assert_eq!(source.history(&script).unwrap(), expected);
    let methods = seen.lock().unwrap().methods.clone();
    assert_eq!(methods[3..5], ["server.version", "blockchain.headers.subscribe"]);
}

/// An error the server answers with leaves the connection usable. A
/// connection the server closes is an error, and stays one.
#[test]
fn a_closed_connection_is_not_used_again() {
    let (chain, script) = small_chain();
    let shared = Arc::new(Mutex::new(chain));
    shared.lock().unwrap().fail.insert("blockchain.scripthash.listunspent".into(), "busy".into());
    let (address, _) = spawn_tcp(Arc::clone(&shared), Quirks::default());
    let source = ElectrumSource::connect(open(&address, None).unwrap()).unwrap();
    let err = source.history(&script).unwrap_err().to_string();
    assert!(err.ends_with("blockchain.scripthash.listunspent: busy"), "{err}");
    shared.lock().unwrap().fail.clear();
    assert_eq!(source.history(&script).unwrap().spends.len(), 1);

    let (address, _) = spawn_tcp(shared, Quirks { close_at: Some(3), ..Quirks::default() });
    let source = ElectrumSource::connect(open(&address, None).unwrap()).unwrap();
    let err = source.history(&script).unwrap_err().to_string();
    assert!(err.contains("the server closed the connection"), "{err}");
    let err = source.history(&script).unwrap_err().to_string();
    assert!(err.contains("the connection failed before"), "{err}");
}

#[test]
fn nothing_listens() {
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let err = open(&format!("tcp://127.0.0.1:{port}"), None).err().unwrap();
    assert!(err.starts_with(&format!("backend error: tcp://127.0.0.1:{port}: cannot connect:")), "{err}");
}

/// How the fake TLS server presents itself.
#[derive(Clone, Copy, Default)]
struct Tls {
    /// Its certificate is of X.509 version 1.
    version_1: bool,
    /// It speaks TLS 1.2 only.
    tls12: bool,
    /// It signs with another key than its certificate's.
    other_key: bool,
}

/// A fake server behind TLS with a self-signed certificate for localhost.
/// Returns its address and the pin of its certificate.
fn spawn_tls(chain: FakeChain) -> (String, CertificatePin) {
    spawn_tls_as(chain, Tls::default())
}

fn spawn_tls_as(chain: FakeChain, tls: Tls) -> (String, CertificatePin) {
    use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
    let certified = rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).unwrap();
    let mut der = certified.cert.der().to_vec();
    if tls.version_1 {
        der = version_1(&der);
    }
    let pin = CertificatePin(sha256::Hash::hash(&der).to_byte_array());
    let key_pair = if tls.other_key { rcgen::KeyPair::generate().unwrap() } else { certified.key_pair };
    let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key_pair.serialize_der()));
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let signer = provider.key_provider.load_private_key(key).unwrap();
    // Without the check of with_single_cert, which reads only version 3
    // and wants the certificate's key.
    let served = rustls::sign::CertifiedKey::new(vec![CertificateDer::from(der)], signer);
    let versions: &[&rustls::SupportedProtocolVersion] =
        if tls.tls12 { &[&rustls::version::TLS12] } else { rustls::DEFAULT_VERSIONS };
    let config = Arc::new(
        rustls::ServerConfig::builder_with_provider(provider)
            .with_protocol_versions(versions)
            .unwrap()
            .with_no_client_auth()
            .with_cert_resolver(Arc::new(rustls::sign::SingleCertAndKey::from(served))),
    );
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("ssl://localhost:{}", listener.local_addr().unwrap().port());
    let chain = Arc::new(Mutex::new(chain));
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { continue };
            let (config, chain) = (Arc::clone(&config), Arc::clone(&chain));
            std::thread::spawn(move || {
                let connection = rustls::ServerConnection::new(config).unwrap();
                let seen = Mutex::new(Seen::default());
                serve(rustls::StreamOwned::new(connection, stream), &chain, &Quirks::default(), &seen);
            });
        }
    });
    (address, pin)
}

/// The same certificate as X.509 version 1, as `openssl x509 -req` makes
/// it: without the version and the extensions. Its own signature no longer
/// fits, which a pin does not look at.
fn version_1(cert: &[u8]) -> Vec<u8> {
    fn split(der: &[u8]) -> (u8, &[u8], &[u8]) {
        let (length, start) = match der[1] {
            short if short < 0x80 => (usize::from(short), 2),
            long => {
                let count = usize::from(long & 0x7f);
                (der[2..2 + count].iter().fold(0, |n, b| n << 8 | usize::from(*b)), 2 + count)
            }
        };
        (der[0], &der[start..start + length], &der[start + length..])
    }
    fn encode(tag: u8, contents: &[u8]) -> Vec<u8> {
        let mut out = vec![tag];
        if contents.len() < 0x80 {
            out.push(contents.len() as u8);
        } else {
            let length: Vec<u8> = contents.len().to_be_bytes().into_iter().skip_while(|b| *b == 0).collect();
            out.push(0x80 | length.len() as u8);
            out.extend(length);
        }
        out.extend(contents);
        out
    }
    let (_, certificate, _) = split(cert);
    let (_, mut tbs, signature) = split(certificate);
    let mut kept = Vec::new();
    while !tbs.is_empty() {
        let (tag, contents, rest) = split(tbs);
        // [0] is the version, [3] the extensions.
        if tag != 0xa0 && tag != 0xa3 {
            kept.extend(encode(tag, contents));
        }
        tbs = rest;
    }
    encode(0x30, &[encode(0x30, &kept), signature.to_vec()].concat())
}

/// A self-signed certificate is accepted when it is the pinned one, and
/// refused without a pin or with another pin.
#[test]
fn tls_accepts_the_pinned_certificate_only() {
    let (chain, script) = small_chain();
    let expected = connect(chain.clone()).history(&script).unwrap();
    let (address, pin) = spawn_tls(chain);

    let source = ElectrumSource::connect(open(&address, Some(pin)).unwrap()).unwrap();
    assert_eq!(source.history(&script).unwrap(), expected);

    let err = open(&address, None).err().unwrap();
    assert!(err.contains(": TLS: ") && err.contains("UnknownIssuer"), "{err}");
    assert!(err.ends_with("for a self-signed certificate, give its SHA-256 fingerprint as a pin"), "{err}");
    let mut other = pin;
    other.0[0] ^= 1;
    let err = open(&address, Some(other)).err().unwrap();
    assert!(err.contains(&format!("the server's certificate has SHA-256 {pin}, not the pinned one")), "{err}");

    let plain = address.replace("ssl://", "tcp://");
    let err = open(&plain, Some(pin)).err().unwrap();
    assert!(err.ends_with("a certificate pin needs ssl://"), "{err}");
}

/// A pinned certificate of X.509 version 1 works like one of version 3,
/// over TLS 1.2 and 1.3. A server with the pinned certificate but another
/// key is refused.
#[test]
fn a_pinned_certificate_of_any_version_needs_its_key() {
    let (chain, script) = small_chain();
    let expected = connect(chain.clone()).history(&script).unwrap();
    for version_1 in [false, true] {
        for tls12 in [false, true] {
            let case = format!("version 1: {version_1}, TLS 1.2 only: {tls12}");
            let (address, pin) = spawn_tls_as(chain.clone(), Tls { version_1, tls12, other_key: false });
            let source = ElectrumSource::connect(open(&address, Some(pin)).unwrap()).unwrap();
            assert_eq!(source.history(&script).unwrap(), expected, "{case}");
            let unpinned = open(&address, None).err().unwrap();
            let refused = if version_1 { "UnsupportedCertVersion" } else { "UnknownIssuer" };
            assert!(unpinned.contains(refused), "{case}: {unpinned}");

            let (address, pin) = spawn_tls_as(chain.clone(), Tls { version_1, tls12, other_key: true });
            let err = open(&address, Some(pin)).err().unwrap();
            assert!(err.contains("BadSignature"), "{case}: {err}");
        }
    }
}
