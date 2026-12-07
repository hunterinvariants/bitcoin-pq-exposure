//! A fake Electrum server: a chain of transactions, answered the way the
//! protocol describes and electrs answers, or Fulcrum with its `max_history`.
//! In memory through [`FakeClient`], or over a socket through [`serve`].

use bitcoin::block::{Header, Version as BlockVersion};
use bitcoin::hashes::{sha256, Hash};
use bitcoin::{consensus, BlockHash, CompactTarget, Transaction, TxMerkleNode};
use pq_exposure::electrum::Rpc;
use pq_exposure::source::{spend_from_tx, OutputRef, ScriptHistory, SourceError, Utxo};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

/// The script hash of the protocol, computed here on its own: the SHA-256
/// of the script, reversed, in hex.
fn script_hash(script: &[u8]) -> String {
    let mut hash = sha256::Hash::hash(script).to_byte_array();
    hash.reverse();
    hex::encode(hash)
}

/// A change to a list the fake server answers with.
pub type ChangeList = Arc<dyn Fn(&mut Vec<Value>) + Send + Sync>;

#[derive(Clone)]
pub struct FakeChain {
    /// Transactions and their height: above 0 in a block, 0 or -1 in the
    /// mempool.
    pub txs: Vec<(i64, Transaction)>,
    /// The height `blockchain.headers.subscribe` answers with.
    pub tip: u32,
    /// Heights whose header changed, as after a reorganisation.
    pub reorged: BTreeSet<u32>,
    /// A transaction id answered with another transaction.
    pub swap: Option<(String, Transaction)>,
    /// A transaction id answered with this hex, which need not decode.
    pub garbled: Option<(String, String)>,
    /// `get_history` in reverse order.
    pub reverse_history: bool,
    /// Methods answered with an error: method, message.
    pub fail: BTreeMap<String, String>,
    pub protocol: String,
    /// The server software and version `server.version` answers with.
    pub name: String,
    /// Fulcrum's `max_history`: lists longer than this are cut the way
    /// Fulcrum 2.1.4 cuts them.
    pub max_history: Option<usize>,
    /// Changes the answer to `listunspent`, as a server that lies would.
    pub change_unspent: Option<ChangeList>,
}

impl FakeChain {
    pub fn new(tip: u32) -> Self {
        Self {
            txs: Vec::new(),
            tip,
            reorged: BTreeSet::new(),
            swap: None,
            garbled: None,
            reverse_history: false,
            fail: BTreeMap::new(),
            protocol: "1.4".into(),
            name: "FakeElectrum 1.0".into(),
            max_history: None,
            change_unspent: None,
        }
    }

    /// The chain served as Fulcrum with this `max_history`.
    pub fn fulcrum(mut self, max_history: usize) -> Self {
        self.name = "Fulcrum 2.1.4".into();
        self.max_history = Some(max_history);
        self
    }

    /// Adds a transaction at `height` and returns its id.
    pub fn add(&mut self, height: i64, tx: Transaction) -> String {
        let id = tx.compute_txid().to_string();
        self.txs.push((height, tx));
        id
    }

    pub fn header(&self, height: u32) -> Header {
        let mut root = [0u8; 32];
        root[..4].copy_from_slice(&height.to_le_bytes());
        Header {
            version: BlockVersion::from_consensus(4),
            prev_blockhash: BlockHash::all_zeros(),
            merkle_root: TxMerkleNode::from_byte_array(root),
            time: 1_700_000_000 + height,
            bits: CompactTarget::from_consensus(0x207f_ffff),
            nonce: if self.reorged.contains(&height) { 1 } else { 0 },
        }
    }

    pub fn block_hash(&self, height: u32) -> String {
        self.header(height).block_hash().to_string()
    }

    fn by_id(&self) -> HashMap<String, (i64, &Transaction)> {
        self.txs.iter().map(|(h, tx)| (tx.compute_txid().to_string(), (*h, tx))).collect()
    }

    /// Outputs that pay to the script with this hash: (txid, vout, value,
    /// height of the transaction).
    fn outputs(&self, hash: &str) -> Vec<(String, u32, u64, i64)> {
        let mut found = Vec::new();
        for (height, tx) in &self.txs {
            for (vout, output) in tx.output.iter().enumerate() {
                if script_hash(output.script_pubkey.as_bytes()) == hash {
                    found.push((tx.compute_txid().to_string(), vout as u32, output.value.to_sat(), *height));
                }
            }
        }
        found
    }

    /// The transactions that pay to or spend from the script with this
    /// hash, confirmed in chain order first, then the mempool: (height, id).
    fn history(&self, hash: &str) -> Vec<(i64, String)> {
        let paying: BTreeSet<(String, u32)> =
            self.outputs(hash).into_iter().map(|(id, vout, _, _)| (id, vout)).collect();
        let mut entries: Vec<(i64, usize, String)> = Vec::new();
        for (index, (height, tx)) in self.txs.iter().enumerate() {
            let id = tx.compute_txid().to_string();
            let pays = paying.iter().any(|(t, _)| *t == id);
            let spends =
                tx.input.iter().any(|i| paying.contains(&(i.previous_output.txid.to_string(), i.previous_output.vout)));
            if pays || spends {
                let key = if *height > 0 { *height } else { i64::MAX };
                entries.push((key, index, id));
            }
        }
        entries.sort();
        entries.into_iter().map(|(_, index, id)| (self.txs[index].0, id)).collect()
    }

    fn spent(&self) -> BTreeSet<(String, u32)> {
        let mut spent = BTreeSet::new();
        for (_, tx) in &self.txs {
            for input in &tx.input {
                spent.insert((input.previous_output.txid.to_string(), input.previous_output.vout));
            }
        }
        spent
    }

    /// Answers one request.
    pub fn answer(&self, method: &str, params: &[Value]) -> Result<Value, String> {
        if let Some(message) = self.fail.get(method) {
            return Err(message.clone());
        }
        match method {
            "server.version" => Ok(json!([self.name, self.protocol])),
            "blockchain.headers.subscribe" => {
                Ok(json!({"height": self.tip, "hex": hex::encode(consensus::serialize(&self.header(self.tip)))}))
            }
            "blockchain.block.header" => {
                let height = params.first().and_then(Value::as_u64).ok_or("bad height")? as u32;
                if height > self.tip {
                    return Err(format!("height {height} out of range"));
                }
                Ok(json!(hex::encode(consensus::serialize(&self.header(height)))))
            }
            "blockchain.scripthash.get_history" => {
                let hash = params.first().and_then(Value::as_str).ok_or("bad script hash")?;
                let mut entries = self.history(hash);
                if let Some(max) = self.max_history {
                    // Fulcrum counts the confirmed part first: over the limit,
                    // the answer is empty. Then the mempool part: over the
                    // limit, it is left out.
                    let confirmed = entries.iter().filter(|(h, _)| *h > 0).count();
                    if confirmed > max {
                        entries.clear();
                    } else if entries.len() > max {
                        entries.truncate(confirmed);
                    }
                }
                let mut list: Vec<Value> =
                    entries.into_iter().map(|(height, id)| json!({"height": height, "tx_hash": id})).collect();
                if self.reverse_history {
                    list.reverse();
                }
                Ok(Value::Array(list))
            }
            "blockchain.scripthash.listunspent" => {
                let hash = params.first().and_then(Value::as_str).ok_or("bad script hash")?;
                let spent = self.spent();
                let mut unspent: Vec<(String, u32, u64, i64)> = self
                    .outputs(hash)
                    .into_iter()
                    .filter(|(id, vout, _, _)| !spent.contains(&(id.clone(), *vout)))
                    .collect();
                if self.max_history.is_some_and(|max| unspent.len() > max) {
                    // Fulcrum reads the mempool first and stops in the
                    // confirmed part: only the mempool outputs are left.
                    unspent.retain(|(_, _, _, height)| *height <= 0);
                }
                let mut list: Vec<Value> = unspent
                    .into_iter()
                    .map(|(id, vout, value, height)| {
                        json!({"tx_hash": id, "tx_pos": vout, "value": value, "height": height.max(0)})
                    })
                    .collect();
                if let Some(change) = &self.change_unspent {
                    change(&mut list);
                }
                Ok(Value::Array(list))
            }
            "blockchain.scripthash.get_first_use" => {
                // Fulcrum's: the first transaction that pays to the script,
                // in a block or else in the mempool, without max_history.
                let hash = params.first().and_then(Value::as_str).ok_or("bad script hash")?;
                let paying: BTreeSet<String> = self.outputs(hash).into_iter().map(|(id, _, _, _)| id).collect();
                let first = self.history(hash).into_iter().find(|(_, id)| paying.contains(id));
                Ok(match first {
                    None => Value::Null,
                    Some((height, id)) => {
                        let (height, block) =
                            if height > 0 { (height, self.block_hash(height as u32)) } else { (0, "00".repeat(32)) };
                        json!({"block_hash": block, "height": height, "block_height": height, "tx_hash": id})
                    }
                })
            }
            "blockchain.transaction.get" => {
                let id = params.first().and_then(Value::as_str).ok_or("bad txid")?;
                if let Some((swapped, tx)) = &self.swap {
                    if swapped == id {
                        return Ok(json!(hex::encode(consensus::serialize(tx))));
                    }
                }
                if let Some((garbled, text)) = &self.garbled {
                    if garbled == id {
                        return Ok(json!(text));
                    }
                }
                let known = self.by_id();
                let (_, tx) = known.get(id).ok_or_else(|| format!("transaction {id} not found"))?;
                Ok(json!(hex::encode(consensus::serialize(*tx))))
            }
            _ => Err(format!("unknown method {method}")),
        }
    }
}

/// What a chain holds for `script` at `as_of`, read straight from its
/// transactions and their heights (0 or -1 for the mempool): the outputs not
/// spent at or before it, the earliest spend, and the earliest output.
pub fn reference(txs: &[(i64, Transaction)], script: &[u8], as_of: u32) -> ScriptHistory {
    let confirmed: Vec<(u32, &Transaction)> =
        txs.iter().filter(|(h, _)| *h >= 1 && *h <= i64::from(as_of)).map(|(h, tx)| (*h as u32, tx)).collect();
    let mut outputs: BTreeMap<(String, u32), (u64, u32)> = BTreeMap::new();
    for (height, tx) in &confirmed {
        for (vout, output) in tx.output.iter().enumerate() {
            if output.script_pubkey.as_bytes() == script {
                outputs.insert((tx.compute_txid().to_string(), vout as u32), (output.value.to_sat(), *height));
            }
        }
    }
    if outputs.is_empty() {
        return ScriptHistory::default();
    }
    let mut spends: Vec<(u32, String, u32, Vec<u8>)> = Vec::new();
    let mut spent = BTreeSet::new();
    for (height, tx) in &confirmed {
        for (vin, input) in tx.input.iter().enumerate() {
            let prev = (input.previous_output.txid.to_string(), input.previous_output.vout);
            if outputs.contains_key(&prev) {
                spends.push((*height, tx.compute_txid().to_string(), vin as u32, bitcoin::consensus::serialize(*tx)));
                spent.insert(prev);
            }
        }
    }
    let utxos = outputs
        .iter()
        .filter(|(outpoint, _)| !spent.contains(*outpoint))
        .map(|((txid, vout), (value, height))| Utxo {
            txid: txid.clone(),
            vout: *vout,
            value_sat: *value,
            height: *height,
        })
        .collect();
    let spends = spends
        .iter()
        .min_by(|a, b| (a.0, &a.1, a.2).cmp(&(b.0, &b.1, b.2)))
        .map(|(height, _, vin, raw)| vec![spend_from_tx(raw, *vin, *height).unwrap()])
        .unwrap_or_default();
    let ((txid, vout), (_, height)) =
        outputs.iter().min_by_key(|((txid, vout), (_, h))| (*h, txid.clone(), *vout)).unwrap();
    ScriptHistory { spends, utxos, first_output: Some(OutputRef { txid: txid.clone(), vout: *vout, height: *height }) }
}

/// The fake chain as an in-memory client. Every call or group of calls is
/// one round in `rounds`, with the methods it asked for.
#[derive(Clone)]
pub struct FakeClient {
    pub chain: Arc<Mutex<FakeChain>>,
    pub rounds: Arc<Mutex<Vec<Vec<String>>>>,
}

impl FakeClient {
    pub fn new(chain: FakeChain) -> Self {
        Self { chain: Arc::new(Mutex::new(chain)), rounds: Arc::new(Mutex::new(Vec::new())) }
    }
}

impl Rpc for FakeClient {
    fn call(&self, method: &str, params: Vec<Value>) -> Result<Value, SourceError> {
        Ok(self.calls(&[(method, params)])?.remove(0))
    }

    fn calls(&self, requests: &[(&str, Vec<Value>)]) -> Result<Vec<Value>, SourceError> {
        self.rounds.lock().unwrap().push(requests.iter().map(|(m, _)| m.to_string()).collect());
        let chain = self.chain.lock().unwrap();
        requests
            .iter()
            .map(|(method, params)| {
                chain.answer(method, params).map_err(|m| SourceError::Backend(format!("{method}: {m}")))
            })
            .collect()
    }
}

/// How the fake server behaves on a socket.
#[derive(Clone, Default)]
pub struct Quirks {
    /// Sends a header notification before every answer.
    pub notify: bool,
    /// Answers the requests that arrived together in reverse order.
    pub reverse: bool,
    /// Closes the connection when this request arrives, without answering.
    pub close_at: Option<usize>,
}

/// What the fake server saw on one socket.
#[derive(Default)]
pub struct Seen {
    pub methods: Vec<String>,
    /// The most requests that arrived together.
    pub largest_group: usize,
}

/// Answers requests on one stream until the client closes it.
pub fn serve<S: Read + Write>(stream: S, chain: &Mutex<FakeChain>, quirks: &Quirks, seen: &Mutex<Seen>) {
    let mut reader = BufReader::new(stream);
    loop {
        let mut group: Vec<Value> = Vec::new();
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line).unwrap_or(0) == 0 {
                return;
            }
            let request: Value = serde_json::from_str(&line).expect("a request is one line of JSON");
            let mut s = seen.lock().unwrap();
            s.methods.push(request["method"].as_str().unwrap_or_default().to_string());
            if quirks.close_at == Some(s.methods.len()) {
                return;
            }
            drop(s);
            group.push(request);
            if !reader.buffer().contains(&b'\n') {
                break;
            }
        }
        {
            let mut s = seen.lock().unwrap();
            s.largest_group = s.largest_group.max(group.len());
        }
        if quirks.reverse {
            group.reverse();
        }
        let mut out = String::new();
        for request in group {
            let chain = chain.lock().unwrap();
            if quirks.notify {
                let header = hex::encode(consensus::serialize(&chain.header(chain.tip)));
                out += &json!({"jsonrpc": "2.0", "method": "blockchain.headers.subscribe",
                               "params": [{"height": chain.tip, "hex": header}]})
                .to_string();
                out.push('\n');
            }
            let params = request["params"].as_array().cloned().unwrap_or_default();
            let answer = match chain.answer(request["method"].as_str().unwrap_or_default(), &params) {
                Ok(result) => json!({"jsonrpc": "2.0", "id": request["id"], "result": result}),
                Err(message) => {
                    json!({"jsonrpc": "2.0", "id": request["id"], "error": {"code": 1, "message": message}})
                }
            };
            out += &answer.to_string();
            out.push('\n');
        }
        let stream = reader.get_mut();
        if stream.write_all(out.as_bytes()).and_then(|()| stream.flush()).is_err() {
            return;
        }
    }
}

/// A fake server on a local TCP port, one thread per connection. Returns
/// its address and what it saw.
pub fn spawn_tcp(chain: Arc<Mutex<FakeChain>>, quirks: Quirks) -> (String, Arc<Mutex<Seen>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("tcp://{}", listener.local_addr().unwrap());
    let seen = Arc::new(Mutex::new(Seen::default()));
    let log = Arc::clone(&seen);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { continue };
            let (chain, quirks, log) = (Arc::clone(&chain), quirks.clone(), Arc::clone(&log));
            std::thread::spawn(move || serve(stream, &chain, &quirks, &log));
        }
    });
    (address, seen)
}
