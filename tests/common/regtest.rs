//! A regtest node through `bitcoin-cli`, and the Electrum server in front
//! of it, for the opt-in tests that run against both.

use bitcoin::block::Header;
use bitcoin::{consensus, Block, PublicKey, Transaction, TxOut};
use pq_exposure::electrum::{CertificatePin, Connection, Rpc, ServerAddress};
use serde_json::{json, Value};
use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// The node, through `bitcoin-cli`, with the two wallets of this run: one
/// that mines and pays, and the holder whose scripts are looked at.
pub struct Node {
    cli: String,
    datadir: String,
    /// The seconds since 1970 at the start of this run, in its names.
    pub run: u64,
    pub sender: String,
    pub holder: String,
}

impl Node {
    pub fn from_env() -> Self {
        let datadir = std::env::var("PQ_REGTEST_DATADIR").unwrap_or_else(|_| panic!("PQ_REGTEST_DATADIR is not set"));
        let cli = std::env::var("PQ_BITCOIN_CLI").unwrap_or_else(|_| "bitcoin-cli".into());
        let run = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
        let mut node = Self { cli, datadir, run, sender: String::new(), holder: String::new() };
        assert_eq!(node.call(None, &["getblockchaininfo"]).parse::<Value>().unwrap()["chain"], "regtest");
        node.sender = node.create_wallet("sender");
        node.holder = node.create_wallet("holder");
        node
    }

    /// A new wallet of this run, `pq-ROLE-RUN`, and its name.
    pub fn create_wallet(&self, role: &str) -> String {
        let name = format!("pq-{role}-{}", self.run);
        self.call(None, &["createwallet", &name]);
        name
    }

    pub fn call(&self, wallet: Option<&str>, args: &[&str]) -> String {
        let mut command = Command::new(&self.cli);
        command.arg("-regtest").arg(format!("-datadir={}", self.datadir));
        if let Some(wallet) = wallet {
            command.arg(format!("-rpcwallet={wallet}"));
        }
        let out = command.args(args).output().unwrap_or_else(|e| panic!("{}: {e}", self.cli));
        let err = String::from_utf8_lossy(&out.stderr);
        let hint = if err.contains("Insufficient funds") {
            "regtest halves the block reward every 150 blocks, so a node that several runs have used runs out; \
             start with a new datadir"
        } else {
            ""
        };
        assert!(out.status.success(), "bitcoin-cli {args:?}: {err}{hint}");
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    }

    pub fn json(&self, wallet: Option<&str>, args: &[&str]) -> Value {
        serde_json::from_str(&self.call(wallet, args)).unwrap()
    }

    pub fn tip(&self) -> u32 {
        self.call(None, &["getblockcount"]).parse().unwrap()
    }

    pub fn mine(&self, blocks: u32) {
        let to = self.call(Some(&self.sender), &["getnewaddress"]);
        self.call(None, &["generatetoaddress", &blocks.to_string(), &to]);
    }

    pub fn address(&self, kind: &str) -> String {
        self.call(Some(&self.holder), &["getnewaddress", "", kind])
    }

    pub fn script(&self, address: &str) -> Vec<u8> {
        let info = self.json(Some(&self.holder), &["getaddressinfo", address]);
        hex::decode(info["scriptPubKey"].as_str().unwrap()).unwrap()
    }

    pub fn pubkey(&self) -> PublicKey {
        let info = self.json(Some(&self.holder), &["getaddressinfo", &self.address("legacy")]);
        info["pubkey"].as_str().unwrap().parse().unwrap()
    }

    /// The sender pays `btc` to `address` and returns the vout of that output.
    pub fn pay(&self, address: &str, btc: &str) -> (String, u32) {
        let txid = self.call(Some(&self.sender), &["sendtoaddress", address, btc]);
        let tx = self.json(None, &["getrawtransaction", &txid, "1"]);
        let vout = tx["vout"].as_array().unwrap().iter().find(|o| o["scriptPubKey"]["address"] == address).unwrap();
        (txid, vout["n"].as_u64().unwrap() as u32)
    }

    /// The sender pays 0.0001 to `address` `times` times, a block every 20
    /// payments and after the last, and returns the first output.
    pub fn pay_often(&self, address: &str, times: usize) -> (String, u32) {
        let first = self.pay(address, "0.0001");
        for n in 1..times {
            if n % 20 == 0 {
                self.mine(1);
            }
            self.call(Some(&self.sender), &["sendtoaddress", address, "0.0001"]);
        }
        self.mine(1);
        first
    }

    /// The holder spends exactly this output, back to the sender.
    pub fn spend(&self, (txid, vout): &(String, u32)) {
        let to = self.call(Some(&self.sender), &["getnewaddress"]);
        let inputs = json!([{"txid": txid, "vout": vout}]).to_string();
        let outputs = json!([{ to: 0.00005 }]).to_string();
        let options = json!({"add_inputs": false, "changePosition": 1}).to_string();
        let funded = self.json(Some(&self.holder), &["walletcreatefundedpsbt", &inputs, &outputs, "0", &options]);
        let signed = self.json(Some(&self.holder), &["walletprocesspsbt", funded["psbt"].as_str().unwrap()]);
        let done = self.json(None, &["finalizepsbt", signed["psbt"].as_str().unwrap()]);
        self.call(None, &["sendrawtransaction", done["hex"].as_str().unwrap()]);
    }

    /// The sender funds, signs and sends a transaction with these outputs.
    pub fn send_outputs(&self, output: Vec<TxOut>) {
        // Without inputs, written without a witness so that bitcoind reads it:
        // version, no inputs, the outputs, lock time 0.
        let mut raw = 2u32.to_le_bytes().to_vec();
        raw.push(0);
        raw.extend(consensus::serialize(&output));
        raw.extend(0u32.to_le_bytes());
        let raw = hex::encode(raw);
        let options = json!({"changePosition": output.len()}).to_string();
        let funded = self.json(Some(&self.sender), &["fundrawtransaction", &raw, &options, "false"]);
        let signed = self.json(Some(&self.sender), &["signrawtransactionwithwallet", funded["hex"].as_str().unwrap()]);
        self.call(None, &["sendrawtransaction", signed["hex"].as_str().unwrap()]);
    }

    /// Every transaction with its height, 0 for the mempool.
    pub fn chain(&self) -> Vec<(i64, Transaction)> {
        let mut txs = Vec::new();
        for height in 1..=self.tip() {
            let hash = self.call(None, &["getblockhash", &height.to_string()]);
            let block: Block =
                consensus::deserialize(&hex::decode(self.call(None, &["getblock", &hash, "0"])).unwrap()).unwrap();
            txs.extend(block.txdata.into_iter().map(|tx| (i64::from(height), tx)));
        }
        for id in self.json(None, &["getrawmempool"]).as_array().unwrap() {
            let raw = self.call(None, &["getrawtransaction", id.as_str().unwrap()]);
            txs.push((0, consensus::deserialize(&hex::decode(raw).unwrap()).unwrap()));
        }
        txs
    }
}

/// Waits until the server has the node's tip and `seen` holds.
pub fn wait_until(probe: &Connection, node: &Node, seen: impl Fn() -> bool) {
    let start = Instant::now();
    loop {
        let tip = probe.call("blockchain.headers.subscribe", vec![]).unwrap();
        let header: Header = consensus::deserialize(&hex::decode(tip["hex"].as_str().unwrap()).unwrap()).unwrap();
        let at_tip = header.block_hash().to_string() == node.call(None, &["getbestblockhash"]);
        if at_tip && seen() {
            return;
        }
        assert!(start.elapsed() < Duration::from_secs(180), "the server did not catch up with the node");
        std::thread::sleep(Duration::from_millis(500));
    }
}

/// The server named in `PQ_ELECTRUM_URL`, and the pin in
/// `PQ_ELECTRUM_CERT_SHA256` if set.
pub fn server_from_env() -> (ServerAddress, Option<CertificatePin>) {
    let url = std::env::var("PQ_ELECTRUM_URL").unwrap_or_else(|_| panic!("PQ_ELECTRUM_URL is not set"));
    let address: ServerAddress = url.parse().unwrap_or_else(|e| panic!("{e}"));
    let pin = std::env::var("PQ_ELECTRUM_CERT_SHA256").ok().map(|p| p.parse().unwrap_or_else(|e| panic!("{e}")));
    (address, pin)
}
