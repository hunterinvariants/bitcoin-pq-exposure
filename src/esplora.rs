//! An Esplora HTTP backend for [`crate::source::ChainSource`].
//!
//! The client sends script hashes and transaction ids. It does not send
//! descriptors or extended keys. The script hash is the hex of
//! `sha256(scriptPubKey)` in natural byte order, the form Blockstream and
//! this repository use.

use crate::script::sha256;
use crate::source::{
    spend_from_tx, AsOf, ChainSource, OutputRef, ScriptHistory, SourceError, Spend, Utxo,
};
use serde::Deserialize;
use std::collections::HashMap;
use std::io::Read;
use std::sync::Mutex;
use std::time::Duration;

const DEFAULT_MAX_PAGES: usize = 40;
const RETRIES: u32 = 5;
/// Largest response body that is read. A page of 25 large transactions can
/// pass the 10 MB that `ureq` reads by default.
const MAX_BODY: u64 = 64 * 1024 * 1024;
/// How much of an error response is read for the message.
const MAX_ERROR_BODY: u64 = 2048;

/// One GET of a path under the server root, for example `/blocks/tip/height`.
pub trait HttpGet {
    fn get(&self, path: &str) -> Result<String, SourceError>;

    /// The same request, ignoring a cached response.
    ///
    /// [`EsploraSource::check_as_of`] uses this so a block hash cached at
    /// connect time cannot hide a reorg. A client without a cache inherits
    /// this and reads again.
    fn get_uncached(&self, path: &str) -> Result<String, SourceError> {
        self.get(path)
    }
}

/// `GET` against an Esplora root, with a pause, a retry and a cache.
///
/// Block and transaction responses are kept for the run. Responses under
/// `/scripthash/` are not: a scan asks for each script once, and history pages
/// are large.
pub struct UreqClient {
    base: String,
    delay: Duration,
    agent: ureq::Agent,
    cache: Mutex<HashMap<String, String>>,
}

impl UreqClient {
    /// `base` is the API root, without a trailing slash. The pause before
    /// each request is 500 ms.
    pub fn new(base: impl Into<String>) -> Result<Self, SourceError> {
        Self::with_delay(base, Duration::from_millis(500))
    }

    pub fn with_delay(base: impl Into<String>, delay: Duration) -> Result<Self, SourceError> {
        let base = trim_slash(base.into());
        if base.is_empty() {
            return Err(SourceError::Backend("the Esplora URL is empty".into()));
        }
        let agent = ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(60))
            .user_agent(&format!("pq-exposure/{}", env!("CARGO_PKG_VERSION")))
            .build();
        Ok(Self {
            base,
            delay,
            agent,
            cache: Mutex::new(HashMap::new()),
        })
    }

    fn cached(&self, path: &str) -> Option<String> {
        self.cache
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(path)
            .cloned()
    }

    fn store(&self, path: &str, body: &str) {
        if path.starts_with("/scripthash/") {
            return;
        }
        self.cache
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(path.to_string(), body.to_string());
    }

    fn fetch(&self, path: &str) -> Result<String, SourceError> {
        let url = format!("{}{path}", self.base);
        let mut attempt = 0u32;
        loop {
            if attempt == 0 {
                if !self.delay.is_zero() {
                    std::thread::sleep(self.delay);
                }
            } else {
                std::thread::sleep(Duration::from_secs(2u64 << (attempt - 1)));
            }
            match self.agent.get(&url).call() {
                Ok(response) => return read_body(path, response, MAX_BODY),
                Err(ureq::Error::Status(code, response)) => {
                    // The body says why, for example "Too many unspent outputs".
                    let detail = read_body(path, response, MAX_ERROR_BODY).unwrap_or_default();
                    if retry_status(path, code) && attempt < RETRIES {
                        attempt += 1;
                        continue;
                    }
                    return Err(SourceError::Backend(status_message(path, code, &detail)));
                }
                Err(ureq::Error::Transport(err)) => {
                    // A malformed URL fails the same way every time.
                    let transient = matches!(
                        err.kind(),
                        ureq::ErrorKind::Dns | ureq::ErrorKind::ConnectionFailed | ureq::ErrorKind::Io
                    );
                    if transient && attempt < RETRIES {
                        attempt += 1;
                        continue;
                    }
                    return Err(SourceError::Backend(format!("{path}: {err}")));
                }
            }
        }
    }
}

/// Whether an error status is worth asking again.
///
/// A public server is often several servers behind one address. For some
/// seconds after a new block, one of them reports the block as the tip while
/// another does not know it yet, so a block height that is not found is asked
/// again too. The scan asks only for heights a server has reported.
fn retry_status(path: &str, code: u16) -> bool {
    matches!(code, 429 | 502 | 503) || (code == 404 && path.starts_with("/block-height/"))
}

impl HttpGet for UreqClient {
    fn get(&self, path: &str) -> Result<String, SourceError> {
        if let Some(body) = self.cached(path) {
            return Ok(body);
        }
        let body = self.fetch(path)?;
        self.store(path, &body);
        Ok(body)
    }

    fn get_uncached(&self, path: &str) -> Result<String, SourceError> {
        let body = self.fetch(path)?;
        self.store(path, &body);
        Ok(body)
    }
}

fn read_body(path: &str, response: ureq::Response, limit: u64) -> Result<String, SourceError> {
    let mut body = String::new();
    response
        .into_reader()
        .take(limit + 1)
        .read_to_string(&mut body)
        .map_err(|e| SourceError::Backend(format!("{path}: {e}")))?;
    if body.len() as u64 > limit {
        return Err(SourceError::Backend(format!(
            "{path}: the response is larger than {limit} bytes"
        )));
    }
    Ok(body)
}

/// `detail` is the server's own text. Only its first line is shown, cut to
/// 200 printable characters.
fn status_message(path: &str, code: u16, detail: &str) -> String {
    let line: String = detail
        .lines()
        .next()
        .unwrap_or("")
        .chars()
        .filter(|c| !c.is_control())
        .take(200)
        .collect();
    let line = line.trim();
    if line.is_empty() {
        format!("{path}: HTTP {code}")
    } else {
        format!("{path}: HTTP {code}: {line}")
    }
}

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
        Ok(Self {
            client,
            as_of: AsOf { height, block_hash },
            max_pages: DEFAULT_MAX_PAGES,
        })
    }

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

    fn history_of(&self, script: &[u8]) -> Result<ScriptHistory, SourceError> {
        let hash = hex::encode(sha256(script));
        let stats_path = format!("/scripthash/{hash}");
        let stats: Stats = parse_json(&stats_path, &self.client.get(&stats_path)?)?;
        if stats.chain_stats.funded_txo_count == 0 {
            return Ok(ScriptHistory::default());
        }

        let utxo_path = format!("/scripthash/{hash}/utxo");
        let listed: Vec<UtxoJson> = parse_json(&utxo_path, &self.client.get(&utxo_path)?)?;
        let mut utxos = Vec::new();
        let mut first_output: Option<OutputRef> = None;
        for entry in &listed {
            let Some(height) = confirmed_height(&utxo_path, &entry.status)? else {
                continue;
            };
            if height > self.as_of.height {
                continue;
            }
            let utxo = Utxo {
                txid: entry.txid.clone(),
                vout: as_u32(&utxo_path, entry.vout)?,
                value_sat: entry.value,
                height,
            };
            consider_output(
                &mut first_output,
                OutputRef {
                    txid: utxo.txid.clone(),
                    vout: utxo.vout,
                    height,
                },
            );
            utxos.push(utxo);
        }

        let spent_count = stats.chain_stats.spent_txo_count;
        let mut candidates: Vec<SpendAt> = Vec::new();
        if spent_count > 0 || first_output.is_none() {
            self.read_pages(
                &hash,
                script,
                spent_count,
                &mut first_output,
                &mut candidates,
            )?;
        }

        let mut spends = Vec::new();
        if let Some(best) = candidates.iter().min_by(|a, b| a.order.cmp(&b.order)) {
            spends.push(self.load_spend(best)?);
            if first_output.is_none() {
                first_output = Some(self.output_from_spend(&best.prev)?);
            }
        }

        Ok(ScriptHistory {
            spends,
            utxos,
            first_output,
        })
    }

    /// Pages confirmed history, newest first.
    ///
    /// Stops after an empty page, after a page that contains a spend when the
    /// chain reports one, or after a page that found the first output when
    /// the chain reports no spend. Reading `max_pages` pages without one of
    /// those is an error: a missing spend must not look like "never spent".
    ///
    /// Only an empty page ends the history. The page length is a server
    /// setting, so a short page proves nothing.
    fn read_pages(
        &self,
        hash: &str,
        script: &[u8],
        spent_count: u64,
        first_output: &mut Option<OutputRef>,
        candidates: &mut Vec<SpendAt>,
    ) -> Result<(), SourceError> {
        let mut path = format!("/scripthash/{hash}/txs/chain");
        let mut pages = 0usize;
        loop {
            if pages >= self.max_pages {
                return Err(SourceError::Backend(format!(
                    "read {pages} history pages without reaching a spend or the end"
                )));
            }
            let body = self.client.get(&path)?;
            let page: Vec<TxJson> = parse_json(&path, &body)?;
            pages += 1;
            for tx in &page {
                let Some(height) = confirmed_height(&path, &tx.status)? else {
                    continue;
                };
                if height > self.as_of.height {
                    continue;
                }
                for (index, input) in tx.vin.iter().enumerate() {
                    let Some(prevout) = &input.prevout else {
                        continue;
                    };
                    if !script_is(&prevout.scriptpubkey, script)? {
                        continue;
                    }
                    let prev_txid = input.txid.clone().ok_or_else(|| {
                        SourceError::Backend(format!("{path}: input has no previous txid"))
                    })?;
                    let prev_vout = input.vout.ok_or_else(|| {
                        SourceError::Backend(format!("{path}: input has no previous vout"))
                    })?;
                    candidates.push(SpendAt {
                        order: (height, tx.txid.clone(), as_u32(&path, index as u64)?),
                        prev: Prev {
                            txid: prev_txid,
                            vout: as_u32(&path, prev_vout)?,
                        },
                    });
                }
                for (index, output) in tx.vout.iter().enumerate() {
                    if script_is(&output.scriptpubkey, script)? {
                        consider_output(
                            first_output,
                            OutputRef {
                                txid: tx.txid.clone(),
                                vout: as_u32(&path, index as u64)?,
                                height,
                            },
                        );
                    }
                }
            }
            let found_spend = !candidates.is_empty();
            let stop = (spent_count > 0 && found_spend)
                || (spent_count == 0 && first_output.is_some());
            if stop {
                break;
            }
            let Some(last) = page.last() else {
                break;
            };
            path = format!("/scripthash/{hash}/txs/chain/{}", last.txid);
        }
        Ok(())
    }

    fn load_spend(&self, best: &SpendAt) -> Result<Spend, SourceError> {
        let path = format!("/tx/{}/hex", best.order.1);
        let hex_text = self.client.get(&path)?;
        let raw = hex::decode(hex_text.trim())
            .map_err(|_| SourceError::Backend(format!("{path}: not hex")))?;
        let spend = spend_from_tx(&raw, best.order.2, best.order.0)?;
        if spend.txid != best.order.1 {
            return Err(SourceError::Backend(format!(
                "transaction {} hashes to {}",
                best.order.1, spend.txid
            )));
        }
        Ok(spend)
    }

    fn output_from_spend(&self, prev: &Prev) -> Result<OutputRef, SourceError> {
        let path = format!("/tx/{}/status", prev.txid);
        let status: StatusJson = parse_json(&path, &self.client.get(&path)?)?;
        let height = confirmed_height(&path, &status)?.ok_or_else(|| {
            SourceError::Backend(format!("{path}: the spent output is not confirmed"))
        })?;
        if height > self.as_of.height {
            return Err(SourceError::Backend(format!(
                "{path}: the spent output is above the as-of block"
            )));
        }
        Ok(OutputRef {
            txid: prev.txid.clone(),
            vout: prev.vout,
            height,
        })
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
                SourceError::Backend(format!("script {}: {message}", hex::encode(script_pubkey)))
            }
            other => other,
        })
    }
}

/// A spend candidate and the output it spent.
struct SpendAt {
    /// `(height, txid, vin)`.
    order: (u32, String, u32),
    prev: Prev,
}

struct Prev {
    txid: String,
    vout: u32,
}

fn consider_output(slot: &mut Option<OutputRef>, output: OutputRef) {
    let replace = slot.as_ref().is_none_or(|current| {
        (output.height, &output.txid, output.vout) < (current.height, &current.txid, current.vout)
    });
    if replace {
        *slot = Some(output);
    }
}

fn script_is(hex_text: &str, script: &[u8]) -> Result<bool, SourceError> {
    match hex::decode(hex_text) {
        Ok(bytes) => Ok(bytes == script),
        Err(_) => Err(SourceError::Backend(format!(
            "scriptpubkey is not hex: {hex_text}"
        ))),
    }
}

fn parse_json<T: for<'a> Deserialize<'a>>(path: &str, body: &str) -> Result<T, SourceError> {
    serde_json::from_str(body).map_err(|e| SourceError::Backend(format!("{path}: {e}")))
}

fn parse_height(path: &str, text: &str) -> Result<u32, SourceError> {
    text.parse::<u32>()
        .map_err(|_| SourceError::Backend(format!("{path}: expected a block height, got {text}")))
}

fn as_u32(path: &str, value: u64) -> Result<u32, SourceError> {
    u32::try_from(value).map_err(|_| SourceError::Backend(format!("{path}: {value} does not fit")))
}

fn normalize_hash(path: &str, body: &str) -> Result<String, SourceError> {
    let hash = body.trim().to_ascii_lowercase();
    if hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(hash)
    } else {
        Err(SourceError::Backend(format!(
            "{path}: expected a block hash"
        )))
    }
}

/// `None` when the entry is unconfirmed and this assignment ignores it.
fn confirmed_height(path: &str, status: &StatusJson) -> Result<Option<u32>, SourceError> {
    if !status.confirmed {
        return Ok(None);
    }
    let height = status.block_height.ok_or_else(|| {
        SourceError::Backend(format!("{path}: confirmed entry has no block height"))
    })?;
    Ok(Some(as_u32(path, height)?))
}

fn trim_slash(mut base: String) -> String {
    while base.ends_with('/') {
        base.pop();
    }
    base
}

#[cfg(test)]
mod tests {
    use super::{retry_status, status_message};

    #[test]
    fn status_message_shows_one_clean_line_of_the_server_text() {
        assert_eq!(
            status_message("/p", 400, "Too many unspent outputs\nsecond line"),
            "/p: HTTP 400: Too many unspent outputs"
        );
        assert_eq!(status_message("/p", 502, ""), "/p: HTTP 502");
        assert_eq!(status_message("/p", 502, "  \n"), "/p: HTTP 502");
        assert_eq!(status_message("/p", 400, "a\u{1b}[31mb"), "/p: HTTP 400: a[31mb");
        let long = status_message("/p", 400, &"x".repeat(500));
        assert_eq!(long.len(), "/p: HTTP 400: ".len() + 200);
    }

    #[test]
    fn a_block_height_not_found_yet_is_asked_again() {
        assert!(retry_status("/block-height/978963", 404));
        assert!(retry_status("/blocks/tip/height", 503));
        assert!(!retry_status("/tx/ab/hex", 404));
        assert!(!retry_status("/scripthash/ab/utxo", 400));
    }
}

#[derive(Deserialize)]
struct Stats {
    chain_stats: ChainStats,
}

#[derive(Deserialize)]
struct ChainStats {
    funded_txo_count: u64,
    spent_txo_count: u64,
}

#[derive(Deserialize)]
struct UtxoJson {
    txid: String,
    vout: u64,
    value: u64,
    status: StatusJson,
}

#[derive(Deserialize)]
struct TxJson {
    txid: String,
    status: StatusJson,
    vin: Vec<VinJson>,
    vout: Vec<VoutJson>,
}

#[derive(Deserialize)]
struct StatusJson {
    confirmed: bool,
    block_height: Option<u64>,
}

#[derive(Deserialize)]
struct VinJson {
    txid: Option<String>,
    vout: Option<u64>,
    prevout: Option<PrevoutJson>,
}

#[derive(Deserialize)]
struct PrevoutJson {
    scriptpubkey: String,
}

#[derive(Deserialize)]
struct VoutJson {
    scriptpubkey: String,
}
