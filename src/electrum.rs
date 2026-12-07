//! An Electrum protocol backend for [`crate::source::ChainSource`], made for
//! the holder's own server, such as electrs or Fulcrum in front of their own
//! node.
//!
//! The client sends script hashes and transaction ids. It does not send
//! descriptors or extended keys. The script hash is the hex of
//! `sha256(scriptPubKey)` in reversed byte order, as the protocol defines it.
//!
//! A script's history is read as of the block, also when blocks arrive
//! during the scan: an output that was unspent at the as-of block and is
//! spent later, in a block or in the mempool, is still reported unspent.
//! The server is trusted for what it says is confirmed. Every transaction it
//! sends is checked against its txid.
//!
//! Fulcrum cuts its lists at its `max_history` setting without saying so.
//! The history of a script with more transactions is empty; a history that
//! the mempool takes over the limit loses its mempool part; the list of
//! unspent outputs of a script with more of them loses its confirmed part.
//! Only the confirmed part of a history is always whole or empty. With
//! Fulcrum, the backend therefore reads every transaction of a history up to
//! the as-of block instead of the list of unspent outputs, and checks an
//! empty history against the script's first use, which Fulcrum reads without
//! the limit.
//!
//! The parts, each in its own module: the messages of the protocol, the
//! connection over TCP or TLS, and the reading of one script's history.

mod history;
mod net;
mod rpc;
mod tls;

pub use net::{CertificatePin, Connection, ServerAddress};
pub use rpc::Rpc;

use crate::script::sha256;
use crate::source::{script_in_error, server_text, AsOf, ChainSource, ScriptHistory, SourceError, TransactionSource};
use bitcoin::block::Header;
use bitcoin::{consensus, Transaction};
use rpc::{read, txid, Tip};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Mutex;

/// The protocol version this client asks for. A server that answers with
/// another version is refused.
pub const PROTOCOL_VERSION: &str = "1.4";
/// Transactions of one script's history that are read, at most, to find its
/// first spend and check the unspent outputs the server lists. With Fulcrum,
/// every transaction of the history up to the as-of block is read, so it may
/// have no more.
pub const DEFAULT_MAX_TXS: usize = 1000;

/// Confirmed history from an Electrum server, read at one block.
pub struct ElectrumSource<C> {
    client: C,
    as_of: AsOf,
    server: String,
    /// The server is Fulcrum, which cuts its lists at `max_history`.
    cuts_lists: bool,
    max_txs: usize,
    /// Transactions read so far, by txid, each checked against it.
    transactions: Mutex<HashMap<String, Vec<u8>>>,
}

impl<C: Rpc> ElectrumSource<C> {
    /// Agrees on the protocol version, then reads the server's tip. That
    /// block is the as-of block for every later call on this source.
    pub fn connect(client: C) -> Result<Self, SourceError> {
        let client_name = format!("pq-exposure/{}", env!("CARGO_PKG_VERSION"));
        let answer = client.call("server.version", vec![client_name.into(), PROTOCOL_VERSION.into()])?;
        let (server, protocol): (String, String) = read("server.version", answer)?;
        // The name is shown and goes into errors: only its printable part is kept.
        let server = server_text(&server, 100);
        if protocol != PROTOCOL_VERSION && !protocol.starts_with(&format!("{PROTOCOL_VERSION}.")) {
            return Err(SourceError::Backend(format!(
                "{server} answers with protocol {}; this client speaks {PROTOCOL_VERSION}",
                server_text(&protocol, 20)
            )));
        }
        let tip: Tip = read("blockchain.headers.subscribe", client.call("blockchain.headers.subscribe", vec![])?)?;
        let block_hash = header_hash("blockchain.headers.subscribe", &tip.hex)?;
        Ok(Self {
            client,
            as_of: AsOf { height: tip.height, block_hash },
            cuts_lists: server.starts_with("Fulcrum "),
            server,
            max_txs: DEFAULT_MAX_TXS,
            transactions: Mutex::new(HashMap::new()),
        })
    }

    /// How many transactions of one script's history may be read to find
    /// its first spend and check its unspent outputs, or all of them with
    /// Fulcrum.
    pub fn with_max_txs(mut self, max_txs: usize) -> Self {
        self.max_txs = max_txs;
        self
    }

    /// The server software and its version, as the server names them.
    pub fn server(&self) -> &str {
        &self.server
    }

    /// Reads the header at the as-of height again. An error if its hash
    /// changed: the chain was reorganised during the scan.
    pub fn check_as_of(&self) -> Result<(), SourceError> {
        let method = "blockchain.block.header";
        let header: String = read(method, self.client.call(method, vec![self.as_of.height.into()])?)?;
        let hash = header_hash(method, &header)?;
        if hash != self.as_of.block_hash {
            return Err(SourceError::Backend(format!(
                "block {} changed from {} to {hash}",
                self.as_of.height, self.as_of.block_hash
            )));
        }
        Ok(())
    }

    /// One call that takes a script hash.
    fn read<T: DeserializeOwned>(&self, method: &str, script_hash: &str) -> Result<T, SourceError> {
        read(method, self.client.call(method, vec![script_hash.into()])?)
    }

    /// Has the transaction with this id been read before?
    fn has_read(&self, id: &str) -> bool {
        self.transactions.lock().unwrap_or_else(|e| e.into_inner()).contains_key(id)
    }

    /// The transactions with these ids, in this order, each checked against
    /// its id. Those not read before are asked for together.
    fn transactions(&self, ids: &[&str]) -> Result<Vec<(Vec<u8>, Transaction)>, SourceError> {
        let method = "blockchain.transaction.get";
        let missing: Vec<&str> = {
            let known = self.transactions.lock().unwrap_or_else(|e| e.into_inner());
            let mut missing: Vec<&str> = ids.iter().copied().filter(|id| !known.contains_key(*id)).collect();
            missing.sort_unstable();
            missing.dedup();
            missing
        };
        if !missing.is_empty() {
            let requests: Vec<(&str, Vec<Value>)> = missing.iter().map(|id| (method, vec![Value::from(*id)])).collect();
            let answers = self.client.calls(&requests)?;
            let mut known = self.transactions.lock().unwrap_or_else(|e| e.into_inner());
            for (id, answer) in missing.iter().zip(answers) {
                let text: String = read(method, answer)?;
                let raw =
                    hex::decode(text.trim()).map_err(|_| SourceError::Backend(format!("{method} {id}: not hex")))?;
                let tx = decode(method, id, &raw)?;
                let computed = tx.compute_txid().to_string();
                if computed != *id {
                    return Err(SourceError::Backend(format!("transaction {id} hashes to {computed}")));
                }
                known.insert(id.to_string(), raw);
            }
        }
        let known = self.transactions.lock().unwrap_or_else(|e| e.into_inner());
        ids.iter()
            .map(|id| {
                let raw = known[*id].clone();
                let tx = decode(method, id, &raw)?;
                Ok((raw, tx))
            })
            .collect()
    }
}

impl<C: Rpc> ChainSource for ElectrumSource<C> {
    fn kind(&self) -> &'static str {
        "electrum"
    }

    fn as_of(&self) -> &AsOf {
        &self.as_of
    }

    fn history(&self, script_pubkey: &[u8]) -> Result<ScriptHistory, SourceError> {
        self.history_of(script_pubkey).map_err(|err| match err {
            SourceError::Backend(message) => {
                SourceError::Backend(format!("script {}: {message}", script_in_error(script_pubkey)))
            }
            other => other,
        })
    }
}

impl<C: Rpc> TransactionSource for ElectrumSource<C> {
    fn transaction(&self, id: &str) -> Result<Vec<u8>, SourceError> {
        let id = txid("transaction", id)?;
        Ok(self.transactions(&[id.as_str()])?.remove(0).0)
    }
}

/// The script hash of the Electrum protocol: `sha256(script)`, reversed, in
/// hex.
pub fn script_hash(script: &[u8]) -> String {
    let mut hash = sha256(script);
    hash.reverse();
    hex::encode(hash)
}

/// The hash of an 80-byte block header given in hex, as a block id.
fn header_hash(method: &str, text: &str) -> Result<String, SourceError> {
    let bytes = hex::decode(text).map_err(|_| SourceError::Backend(format!("{method}: the header is not hex")))?;
    if bytes.len() != 80 {
        return Err(SourceError::Backend(format!("{method}: a header of {} bytes", bytes.len())));
    }
    let header: Header = consensus::deserialize(&bytes).map_err(|e| SourceError::Backend(format!("{method}: {e}")))?;
    Ok(header.block_hash().to_string())
}

/// The transaction `method` sent for the txid `id`.
fn decode(method: &str, id: &str, raw: &[u8]) -> Result<Transaction, SourceError> {
    consensus::deserialize(raw)
        .map_err(|e| SourceError::Backend(format!("{method} {id}: the transaction does not decode: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The example of the protocol documentation: the P2PKH script of
    /// 1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa.
    #[test]
    fn the_script_hash_is_the_reversed_sha256() {
        let script = hex::decode("76a91462e907b15cbf27d5425399ebf6f0fb50ebb88f1888ac").unwrap();
        assert_eq!(script_hash(&script), "8b01df4e368ea28f8dc0423bcf7a4923e3a12d307c875e47a0cfbf90b5c39161");
    }

    #[test]
    fn a_header_is_80_bytes_and_hashes_to_its_block() {
        // The genesis block header.
        let genesis = "0100000000000000000000000000000000000000000000000000000000000000000000003ba3edfd7a7b12b27ac72c3e67768f617fc81bc3888a51323a9fb8aa4b1e5e4a29ab5f49ffff001d1dac2b7c";
        assert_eq!(
            header_hash("m", genesis).unwrap(),
            "000000000019d6689c085ae165831e934ff763ae46a2a6c172b3f1b60a8ce26f"
        );
        assert!(header_hash("m", &genesis[2..]).is_err());
        assert!(header_hash("m", "zz").is_err());
    }
}
