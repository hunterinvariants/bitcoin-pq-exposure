//! The JSON an Esplora server answers with, and the checks on what is read
//! from it.

use crate::source::{server_text, SourceError};
use serde::Deserialize;

pub(super) fn parse_json<T: for<'a> Deserialize<'a>>(path: &str, body: &str) -> Result<T, SourceError> {
    serde_json::from_str(body)
        .map_err(|e| SourceError::Backend(format!("{path}: {}", server_text(&e.to_string(), 200))))
}

pub(super) fn parse_height(path: &str, text: &str) -> Result<u32, SourceError> {
    text.parse::<u32>()
        .map_err(|_| SourceError::Backend(format!("{path}: expected a block height, got {}", server_text(text, 40))))
}

pub(super) fn as_u32(path: &str, value: u64) -> Result<u32, SourceError> {
    u32::try_from(value).map_err(|_| SourceError::Backend(format!("{path}: {value} does not fit")))
}

pub(super) fn normalize_hash(path: &str, body: &str) -> Result<String, SourceError> {
    hex64(body.trim()).ok_or_else(|| SourceError::Backend(format!("{path}: expected a block hash")))
}

/// A txid the server sent. It goes into later request paths and into the
/// report, so anything but 64 hex digits is refused, and not repeated.
pub(super) fn txid(path: &str, text: &str) -> Result<String, SourceError> {
    hex64(text).ok_or_else(|| SourceError::Backend(format!("{path}: expected a txid")))
}

/// 64 hex digits, in lower case.
fn hex64(text: &str) -> Option<String> {
    let hash = text.to_ascii_lowercase();
    (hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit())).then_some(hash)
}

/// `None` when the entry is unconfirmed and this assignment ignores it.
pub(super) fn confirmed_height(path: &str, status: &StatusJson) -> Result<Option<u32>, SourceError> {
    if !status.confirmed {
        return Ok(None);
    }
    let height = status
        .block_height
        .ok_or_else(|| SourceError::Backend(format!("{path}: confirmed entry has no block height")))?;
    Ok(Some(as_u32(path, height)?))
}

#[derive(Deserialize)]
pub(super) struct Stats {
    pub(super) chain_stats: ChainStats,
}

#[derive(Deserialize)]
pub(super) struct ChainStats {
    pub(super) funded_txo_count: u64,
    pub(super) spent_txo_count: u64,
}

#[derive(Deserialize)]
pub(super) struct UtxoJson {
    pub(super) txid: String,
    pub(super) vout: u64,
    pub(super) value: u64,
    pub(super) status: StatusJson,
}

#[derive(Deserialize)]
pub(super) struct TxJson {
    pub(super) txid: String,
    pub(super) status: StatusJson,
    pub(super) vin: Vec<VinJson>,
    pub(super) vout: Vec<VoutJson>,
}

#[derive(Deserialize)]
pub(super) struct StatusJson {
    pub(super) confirmed: bool,
    pub(super) block_height: Option<u64>,
}

#[derive(Deserialize)]
pub(super) struct VinJson {
    pub(super) txid: Option<String>,
    pub(super) vout: Option<u64>,
    pub(super) prevout: Option<PrevoutJson>,
}

#[derive(Deserialize)]
pub(super) struct PrevoutJson {
    pub(super) scriptpubkey: String,
}

#[derive(Deserialize)]
pub(super) struct VoutJson {
    pub(super) scriptpubkey: String,
}
