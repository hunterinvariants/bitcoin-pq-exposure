//! An Esplora HTTP backend for [`crate::source::ChainSource`].
//!
//! The client sends script hashes and transaction ids. It does not send
//! descriptors or extended keys. The script hash is the hex of
//! `sha256(scriptPubKey)` in natural byte order, the form Blockstream and
//! this repository use.
//!
//! The parts, each in its own module: the HTTP client, the JSON the server
//! answers with, and the reading of one script's history.

mod history;
mod http;
mod json;

pub use http::{HttpGet, UreqClient};

use crate::source::{script_in_error, AsOf, ChainSource, ScriptHistory, SourceError, TransactionSource};
use json::{normalize_hash, parse_height};

const DEFAULT_MAX_PAGES: usize = 40;

/// Confirmed history from an Esplora server, read at one block.
pub struct EsploraSource<C> {
    client: C,
    as_of: AsOf,
    max_pages: usize,
}

impl<C: HttpGet> EsploraSource<C> {
    /// Reads the chain tip and the hash of that block. That pair is the
    /// as-of block for every later call on this source.
    pub fn connect(client: C) -> Result<Self, SourceError> {
        let height_text = client.get("/blocks/tip/height")?;
        let height = parse_height("/blocks/tip/height", height_text.trim())?;
        let path = format!("/block-height/{height}");
        let block_hash = normalize_hash(&path, &client.get(&path)?)?;
        Ok(Self { client, as_of: AsOf { height, block_hash }, max_pages: DEFAULT_MAX_PAGES })
    }

    /// The history pages read for one script before giving up, 40 by
    /// default. Reaching the limit is a backend error.
    pub fn with_max_pages(mut self, max_pages: usize) -> Self {
        self.max_pages = max_pages;
        self
    }

    /// Reads the as-of block hash again, past the cache. An error if it moved.
    pub fn check_as_of(&self) -> Result<(), SourceError> {
        let path = format!("/block-height/{}", self.as_of.height);
        let hash = normalize_hash(&path, &self.client.get_uncached(&path)?)?;
        if hash != self.as_of.block_hash {
            return Err(SourceError::Backend(format!(
                "block {} changed from {} to {hash}",
                self.as_of.height, self.as_of.block_hash
            )));
        }
        Ok(())
    }

    /// How many blocks the server has added since the as-of block.
    ///
    /// The server lists unspent outputs as of its own tip. An output that was
    /// unspent at the as-of block and spent in a later block is therefore
    /// missing from a history read after that block arrived.
    pub fn blocks_since_as_of(&self) -> Result<u32, SourceError> {
        let text = self.client.get_uncached("/blocks/tip/height")?;
        let tip = parse_height("/blocks/tip/height", text.trim())?;
        Ok(tip.saturating_sub(self.as_of.height))
    }
}

impl<C: HttpGet> ChainSource for EsploraSource<C> {
    fn kind(&self) -> &'static str {
        "esplora"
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

impl<C: HttpGet> TransactionSource for EsploraSource<C> {
    fn transaction(&self, txid: &str) -> Result<Vec<u8>, SourceError> {
        if txid.len() != 64 || !txid.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(SourceError::Backend(format!("{txid:?} is not a txid")));
        }
        let path = format!("/tx/{txid}/hex");
        let text = self.client.get(&path)?;
        hex::decode(text.trim()).map_err(|_| SourceError::Backend(format!("{path}: not hex")))
    }
}
