//! The confirmed history of one script at the as-of block: its unspent
//! outputs, its earliest spend, and the first output that paid to it.

use super::json::{as_u32, confirmed_height, parse_json, Stats, StatusJson, TxJson, UtxoJson};
use super::{EsploraSource, HttpGet};
use crate::script::sha256;
use crate::source::{spend_from_tx, OutputRef, ScriptHistory, SourceError, Spend, Utxo};

impl<C: HttpGet> EsploraSource<C> {
    pub(super) fn history_of(&self, script: &[u8]) -> Result<ScriptHistory, SourceError> {
        let hash = hex::encode(sha256(script));
        let stats_path = format!("/scripthash/{hash}");
        let stats: Stats = parse_json(&stats_path, &self.client.get(&stats_path)?)?;
        if stats.chain_stats.funded_txo_count == 0 {
            return Ok(ScriptHistory::default());
        }

        let (utxos, mut first_output) = self.confirmed_utxos(&hash)?;

        let spent_count = stats.chain_stats.spent_txo_count;
        let mut candidates: Vec<SpendAt> = Vec::new();
        if spent_count > 0 || first_output.is_none() {
            self.read_pages(&hash, script, spent_count, &mut first_output, &mut candidates)?;
        }

        let mut spends = Vec::new();
        if let Some(best) = candidates.iter().min_by(|a, b| a.order.cmp(&b.order)) {
            spends.push(self.load_spend(best)?);
            if first_output.is_none() {
                first_output = Some(self.output_from_spend(&best.prev)?);
            }
        }

        Ok(ScriptHistory { spends, utxos, first_output })
    }

    /// The unspent outputs confirmed at or below the as-of block, and the
    /// earliest of them.
    fn confirmed_utxos(&self, hash: &str) -> Result<(Vec<Utxo>, Option<OutputRef>), SourceError> {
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
            consider_output(&mut first_output, OutputRef { txid: utxo.txid.clone(), vout: utxo.vout, height });
            utxos.push(utxo);
        }
        Ok((utxos, first_output))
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
                self.note_transaction(&path, tx, script, first_output, candidates)?;
            }
            let found_spend = !candidates.is_empty();
            let stop = (spent_count > 0 && found_spend) || (spent_count == 0 && first_output.is_some());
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

    /// Notes the inputs of one confirmed transaction that spend `script` as
    /// spend candidates, and its outputs to `script` as candidates for the
    /// first output.
    fn note_transaction(
        &self,
        path: &str,
        tx: &TxJson,
        script: &[u8],
        first_output: &mut Option<OutputRef>,
        candidates: &mut Vec<SpendAt>,
    ) -> Result<(), SourceError> {
        let Some(height) = confirmed_height(path, &tx.status)? else {
            return Ok(());
        };
        if height > self.as_of.height {
            return Ok(());
        }
        for (index, input) in tx.vin.iter().enumerate() {
            let Some(prevout) = &input.prevout else {
                continue;
            };
            if !script_is(&prevout.scriptpubkey, script)? {
                continue;
            }
            let prev_txid = input
                .txid
                .clone()
                .ok_or_else(|| SourceError::Backend(format!("{path}: input has no previous txid")))?;
            let prev_vout =
                input.vout.ok_or_else(|| SourceError::Backend(format!("{path}: input has no previous vout")))?;
            candidates.push(SpendAt {
                order: (height, tx.txid.clone(), as_u32(path, index as u64)?),
                prev: Prev { txid: prev_txid, vout: as_u32(path, prev_vout)? },
            });
        }
        for (index, output) in tx.vout.iter().enumerate() {
            if script_is(&output.scriptpubkey, script)? {
                consider_output(
                    first_output,
                    OutputRef { txid: tx.txid.clone(), vout: as_u32(path, index as u64)?, height },
                );
            }
        }
        Ok(())
    }

    fn load_spend(&self, best: &SpendAt) -> Result<Spend, SourceError> {
        let path = format!("/tx/{}/hex", best.order.1);
        let hex_text = self.client.get(&path)?;
        let raw = hex::decode(hex_text.trim()).map_err(|_| SourceError::Backend(format!("{path}: not hex")))?;
        let spend = spend_from_tx(&raw, best.order.2, best.order.0)?;
        if spend.txid != best.order.1 {
            return Err(SourceError::Backend(format!("transaction {} hashes to {}", best.order.1, spend.txid)));
        }
        Ok(spend)
    }

    fn output_from_spend(&self, prev: &Prev) -> Result<OutputRef, SourceError> {
        let path = format!("/tx/{}/status", prev.txid);
        let status: StatusJson = parse_json(&path, &self.client.get(&path)?)?;
        let height = confirmed_height(&path, &status)?
            .ok_or_else(|| SourceError::Backend(format!("{path}: the spent output is not confirmed")))?;
        if height > self.as_of.height {
            return Err(SourceError::Backend(format!("{path}: the spent output is above the as-of block")));
        }
        Ok(OutputRef { txid: prev.txid.clone(), vout: prev.vout, height })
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
        Err(_) => Err(SourceError::Backend(format!("scriptpubkey is not hex: {hex_text}"))),
    }
}
