//! Where chain data comes from.
//!
//! The classifier reads the chain only through [`ChainSource`]. This crate
//! ships one implementation, [`MemorySource`], which holds whatever it is
//! given and is what the test vectors run against. Network backends
//! (Electrum, Esplora, a node) implement the same trait. Building
//! transactions also needs the transactions that are spent, through
//! [`TransactionSource`].

use crate::reveal::input_items;
use bitcoin::{consensus, Transaction};
use serde::Serialize;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt;

/// The block at which the chain state is read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AsOf {
    /// The height of the block.
    pub height: u32,
    /// The hash of the block, in hex as block explorers show it.
    pub block_hash: String,
}

/// An input that spent an output of some script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spend {
    /// The spending transaction.
    pub txid: String,
    /// The index of the input in it.
    pub vin: u32,
    /// The height of the block it confirmed in.
    pub height: u32,
    /// scriptSig pushes and witness elements of the input.
    pub items: Vec<Vec<u8>>,
}

/// An output that is unspent at the as-of block.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Utxo {
    /// The transaction that created it.
    pub txid: String,
    /// Its index in that transaction.
    pub vout: u32,
    /// Its value in satoshis.
    pub value_sat: u64,
    /// The height of the block it confirmed in.
    pub height: u32,
}

/// An output of some script, spent or not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputRef {
    /// The transaction that created it.
    pub txid: String,
    /// Its index in that transaction.
    pub vout: u32,
    /// The height of the block it confirmed in.
    pub height: u32,
}

/// What the chain holds for one scriptPubKey, at or before the as-of block.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScriptHistory {
    /// Inputs that spent an output with exactly this scriptPubKey. A source
    /// may return only some of them, but at least one if any exists.
    pub spends: Vec<Spend>,
    /// All outputs with this scriptPubKey that are unspent at the as-of block.
    pub utxos: Vec<Utxo>,
    /// Some output with this scriptPubKey, spent or not. `None` if the script
    /// has never appeared on chain.
    pub first_output: Option<OutputRef>,
}

/// An error while reading chain data. `Decode` is for bytes given to this
/// crate as a transaction; a transaction from a server that does not decode
/// is a `Backend` error, which names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceError {
    /// The decoder's message.
    Decode(String),
    /// A spend names an input the transaction does not have.
    NoSuchInput {
        /// The transaction.
        txid: String,
        /// The input it does not have.
        vin: u32,
    },
    /// What went wrong with the server or its answer.
    Backend(String),
}

impl fmt::Display for SourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Decode(e) => write!(f, "cannot decode transaction: {e}"),
            Self::NoSuchInput { txid, vin } => write!(f, "transaction {txid} has no input {vin}"),
            Self::Backend(e) => write!(f, "backend error: {e}"),
        }
    }
}

impl std::error::Error for SourceError {}

/// Text a server sent, fit to show: its control characters, which could
/// move the cursor or rewrite what a terminal shows, are left out, and it
/// is cut to `max` characters.
pub fn server_text(text: &str, max: usize) -> String {
    text.chars().filter(|c| !c.is_control()).take(max).collect()
}

/// Hex longer than `max` characters, and than 40, as its first 32 and last
/// 8 characters; shorter hex as it is.
pub(crate) fn short_hex(hex: &str, max: usize) -> String {
    if hex.len() <= max.max(40) {
        return hex.to_string();
    }
    format!("{}…{}", &hex[..32], &hex[hex.len() - 8..])
}

/// A script as an error names it: whole up to 34 bytes, which covers every
/// script with an address, and longer ones, such as a P2PK or a bare
/// multisig script, cut short.
#[cfg(any(feature = "esplora", feature = "electrum"))]
pub(crate) fn script_in_error(script: &[u8]) -> String {
    short_hex(&hex::encode(script), 68)
}

/// The history of scripts as of one block: what the scan reads the chain
/// through.
pub trait ChainSource {
    /// Short name for the report, for example `memory` or `esplora`.
    fn kind(&self) -> &'static str;
    /// The block the answers hold at.
    fn as_of(&self) -> &AsOf;
    /// Must not return anything confirmed above the as-of height.
    fn history(&self, script_pubkey: &[u8]) -> Result<ScriptHistory, SourceError>;
}

/// Whole transactions by txid.
pub trait TransactionSource {
    /// The transaction, serialized as on the network. The caller checks that
    /// it hashes to `txid`.
    fn transaction(&self, txid: &str) -> Result<Vec<u8>, SourceError>;
}

/// Remembers the history of every script it has been asked for.
///
/// Finding the scripts of a wallet and scanning them both look scripts up.
/// Through this wrapper the source underneath is asked once per script.
/// Errors are not remembered.
pub struct CachedSource<'a> {
    inner: &'a dyn ChainSource,
    histories: RefCell<BTreeMap<Vec<u8>, ScriptHistory>>,
}

impl<'a> CachedSource<'a> {
    /// Remembers the answers of `inner`.
    pub fn new(inner: &'a dyn ChainSource) -> Self {
        Self { inner, histories: RefCell::new(BTreeMap::new()) }
    }
}

impl ChainSource for CachedSource<'_> {
    fn kind(&self) -> &'static str {
        self.inner.kind()
    }

    fn as_of(&self) -> &AsOf {
        self.inner.as_of()
    }

    fn history(&self, script_pubkey: &[u8]) -> Result<ScriptHistory, SourceError> {
        if let Some(known) = self.histories.borrow().get(script_pubkey) {
            return Ok(known.clone());
        }
        let history = self.inner.history(script_pubkey)?;
        self.histories.borrow_mut().insert(script_pubkey.to_vec(), history.clone());
        Ok(history)
    }
}

/// Builds a [`Spend`] from a raw transaction. The txid is computed from the
/// bytes, so a caller can check it against the txid it asked for.
pub fn spend_from_tx(raw_tx: &[u8], vin: u32, height: u32) -> Result<Spend, SourceError> {
    let tx: Transaction = consensus::deserialize(raw_tx).map_err(|e| SourceError::Decode(e.to_string()))?;
    let txid = tx.compute_txid().to_string();
    let input = tx.input.get(vin as usize).ok_or_else(|| SourceError::NoSuchInput { txid: txid.clone(), vin })?;
    let witness: Vec<Vec<u8>> = input.witness.iter().map(<[u8]>::to_vec).collect();
    Ok(Spend { txid, vin, height, items: input_items(input.script_sig.as_bytes(), &witness) })
}

/// An in-memory chain source. Entries above the as-of height are ignored.
#[derive(Debug, Clone)]
pub struct MemorySource {
    as_of: AsOf,
    scripts: BTreeMap<Vec<u8>, ScriptHistory>,
    transactions: BTreeMap<String, Vec<u8>>,
}

impl MemorySource {
    /// An empty chain as of this block.
    pub fn new(as_of: AsOf) -> Self {
        Self { as_of, scripts: BTreeMap::new(), transactions: BTreeMap::new() }
    }

    /// A whole transaction, for [`TransactionSource`]. Returns the txid
    /// computed from the bytes.
    pub fn add_transaction(&mut self, raw_tx: &[u8]) -> Result<String, SourceError> {
        let tx: Transaction = consensus::deserialize(raw_tx).map_err(|e| SourceError::Decode(e.to_string()))?;
        let txid = tx.compute_txid().to_string();
        self.transactions.insert(txid.clone(), raw_tx.to_vec());
        Ok(txid)
    }

    fn note_output(&mut self, script_pubkey: &[u8], output: OutputRef) {
        let first = &mut self.scripts.entry(script_pubkey.to_vec()).or_default().first_output;
        let earlier = |a: &OutputRef, b: &OutputRef| (a.height, &a.txid, a.vout) < (b.height, &b.txid, b.vout);
        if first.as_ref().is_none_or(|current| earlier(&output, current)) {
            *first = Some(output);
        }
    }

    /// An output that is unspent at the as-of block.
    pub fn add_utxo(&mut self, script_pubkey: &[u8], utxo: Utxo) {
        if utxo.height > self.as_of.height {
            return;
        }
        self.note_output(script_pubkey, OutputRef { txid: utxo.txid.clone(), vout: utxo.vout, height: utxo.height });
        let utxos = &mut self.scripts.entry(script_pubkey.to_vec()).or_default().utxos;
        if !utxos.contains(&utxo) {
            utxos.push(utxo);
        }
    }

    /// An output that appeared on chain at or before the as-of block and is
    /// not in the UTXO set: spent since, or never spendable.
    pub fn add_output(&mut self, script_pubkey: &[u8], output: OutputRef) {
        if output.height <= self.as_of.height {
            self.note_output(script_pubkey, output);
        }
    }

    /// Records that input `vin` of `raw_tx`, confirmed at `height`, spent an
    /// output with this scriptPubKey. Returns the txid computed from the bytes.
    pub fn add_spend(
        &mut self,
        script_pubkey: &[u8],
        raw_tx: &[u8],
        vin: u32,
        height: u32,
    ) -> Result<String, SourceError> {
        let spend = spend_from_tx(raw_tx, vin, height)?;
        let txid = spend.txid.clone();
        if height <= self.as_of.height {
            self.scripts.entry(script_pubkey.to_vec()).or_default().spends.push(spend);
        }
        Ok(txid)
    }
}

impl ChainSource for MemorySource {
    fn kind(&self) -> &'static str {
        "memory"
    }

    fn as_of(&self) -> &AsOf {
        &self.as_of
    }

    fn history(&self, script_pubkey: &[u8]) -> Result<ScriptHistory, SourceError> {
        Ok(self.scripts.get(script_pubkey).cloned().unwrap_or_default())
    }
}

impl TransactionSource for MemorySource {
    fn transaction(&self, txid: &str) -> Result<Vec<u8>, SourceError> {
        self.transactions.get(txid).cloned().ok_or_else(|| SourceError::Backend(format!("no transaction {txid}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(any(feature = "esplora", feature = "electrum"))]
    #[test]
    fn a_script_with_an_address_is_named_whole() {
        for len in [22, 23, 25, 34] {
            let script = vec![0xab; len];
            assert_eq!(script_in_error(&script), hex::encode(&script));
        }
    }

    #[cfg(any(feature = "esplora", feature = "electrum"))]
    #[test]
    fn a_longer_script_is_named_by_its_ends() {
        let mut script = vec![0x41];
        script.extend((0u8..65).map(|i| i.wrapping_mul(7)));
        script.push(0xac);
        let full = hex::encode(&script);
        assert_eq!(script_in_error(&script), format!("{}…{}", &full[..32], &full[full.len() - 8..]));
        assert_eq!(script_in_error(&[0x51; 35]).chars().count(), 41);
    }

    #[test]
    fn short_hex_keeps_at_least_40_characters() {
        let hex = "ab".repeat(20);
        assert_eq!(short_hex(&hex, 10), hex);
        assert_eq!(short_hex(&"ab".repeat(21), 10).chars().count(), 41);
    }
}
