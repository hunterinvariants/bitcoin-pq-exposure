//! The confirmed history of one script at the as-of block: its unspent
//! outputs, its earliest spend, and its earliest output.
//!
//! The server answers for its own tip and mempool. The history is read block
//! by block until the first spend. If every transaction up to the as-of block
//! was read, the unspent outputs follow from them. Otherwise they are taken
//! from `listunspent` where they were confirmed at or before the as-of block,
//! each checked against the transaction that created it, and an output that
//! a later block or the mempool spends is found through the transaction that
//! spends it. The history is read after the unspent
//! outputs, so an output spent between the two calls is in one of them.
//!
//! Fulcrum's lists are cut at its `max_history` (see the module above). With
//! Fulcrum, every transaction up to the as-of block is read, and an empty
//! history is checked against the script's first use.

use super::rpc::{confirmed, txid, FirstUse, HistoryEntry, UnspentEntry};
use super::{ElectrumSource, Rpc};
use crate::source::{spend_from_tx, OutputRef, ScriptHistory, SourceError, Spend, Utxo};
use bitcoin::Transaction;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// How many transactions are asked for in one round.
const ROUND: usize = 50;

impl<C: Rpc> ElectrumSource<C> {
    pub(super) fn history_of(&self, script: &[u8]) -> Result<ScriptHistory, SourceError> {
        let hash = super::script_hash(script);
        let unspent: Vec<UnspentEntry> =
            if self.cuts_lists { Vec::new() } else { self.read("blockchain.scripthash.listunspent", &hash)? };
        let entries: Vec<HistoryEntry> = self.read("blockchain.scripthash.get_history", &hash)?;
        if entries.is_empty() && self.cuts_lists {
            self.check_first_use(&hash)?;
        }

        let mut by_height: BTreeMap<u32, BTreeSet<String>> = BTreeMap::new();
        let mut heights: HashMap<String, u32> = HashMap::new();
        let mut later: BTreeSet<String> = BTreeSet::new();
        for entry in &entries {
            let method = "blockchain.scripthash.get_history";
            let id = txid(method, &entry.tx_hash)?;
            match confirmed(method, entry.height)? {
                Some(height) if height <= self.as_of.height => {
                    heights.insert(id.clone(), height);
                    by_height.entry(height).or_default().insert(id);
                }
                _ => {
                    later.insert(id);
                }
            }
        }
        if by_height.is_empty() {
            return Ok(ScriptHistory::default());
        }

        let walk = self.walk(script, &by_height)?;
        let utxos = match walk.unspent {
            Some(utxos) => utxos,
            None => {
                let mut utxos = self.unspent_at_as_of(script, &unspent, &heights, &walk.spent, walk.read)?;
                self.add_spent_later(script, &later, &heights, &mut utxos)?;
                utxos
            }
        };
        Ok(ScriptHistory {
            spends: walk.spend.into_iter().collect(),
            utxos: utxos.into_values().collect(),
            first_output: Some(walk.first_output),
        })
    }

    /// Fulcrum answers an empty history for a script with more than its
    /// `max_history` transactions. The script's first use, which it reads
    /// without that limit, tells such a script from one unused at the as-of
    /// block.
    fn check_first_use(&self, hash: &str) -> Result<(), SourceError> {
        let method = "blockchain.scripthash.get_first_use";
        let Some(first): Option<FirstUse> = self.read(method, hash)? else {
            return Ok(());
        };
        let id = txid(method, &first.tx_hash)?;
        match confirmed(method, first.height)? {
            Some(height) if height <= self.as_of.height => Err(SourceError::Backend(format!(
                "{} sends an empty history, but {id} in block {height} pays to the script: \
                 the history is longer than the server's max_history",
                self.server
            ))),
            _ => Ok(()),
        }
    }

    /// The outputs `listunspent` names that were confirmed at or before the
    /// as-of block. Each must be in the history at the same height, and not
    /// spent in the blocks the walk read. Each is checked against the
    /// transaction that created it: the output is there, pays to the script
    /// and has the value listed. Those transactions count towards the limit,
    /// after the `read` ones of the walk.
    fn unspent_at_as_of(
        &self,
        script: &[u8],
        unspent: &[UnspentEntry],
        heights: &HashMap<String, u32>,
        spent: &BTreeSet<(String, u32)>,
        read: usize,
    ) -> Result<BTreeMap<(String, u32), Utxo>, SourceError> {
        let method = "blockchain.scripthash.listunspent";
        let mut listed = Vec::new();
        for entry in unspent {
            let Some(height) = confirmed(method, entry.height)? else {
                continue;
            };
            if height > self.as_of.height {
                continue;
            }
            let id = txid(method, &entry.tx_hash)?;
            if heights.get(&id) != Some(&height) {
                return Err(SourceError::Backend(format!(
                    "{method}: {id} at height {height} is not in the history at that height"
                )));
            }
            if spent.contains(&(id.clone(), entry.tx_pos)) {
                return Err(SourceError::Backend(format!(
                    "{method}: output {} of {id} is spent at or before the as-of block",
                    entry.tx_pos
                )));
            }
            listed.push(Utxo { txid: id, vout: entry.tx_pos, value_sat: entry.value, height });
        }

        let ids: Vec<&str> = listed.iter().map(|u| u.txid.as_str()).collect::<BTreeSet<_>>().into_iter().collect();
        let unread = ids.iter().filter(|id| !self.has_read(id)).count();
        if read + unread > self.max_txs {
            return Err(SourceError::Backend(format!(
                "checking the {} unspent outputs takes {unread} more transactions after the {read} read \
                 for the first spend, and the limit is {}",
                listed.len(),
                self.max_txs
            )));
        }
        let funding: HashMap<&str, Transaction> =
            ids.iter().copied().zip(self.transactions(&ids)?.into_iter().map(|(_, tx)| tx)).collect();
        let mut utxos = BTreeMap::new();
        for utxo in &listed {
            let output = funding
                .get(utxo.txid.as_str())
                .and_then(|tx| tx.output.get(utxo.vout as usize))
                .filter(|output| output.script_pubkey.as_bytes() == script)
                .ok_or_else(|| {
                    SourceError::Backend(format!(
                        "{method}: output {} of {} does not pay to the script",
                        utxo.vout, utxo.txid
                    ))
                })?;
            if output.value.to_sat() != utxo.value_sat {
                return Err(SourceError::Backend(format!(
                    "{method}: output {} of {} is listed with {} sat, and the transaction pays {} sat",
                    utxo.vout,
                    utxo.txid,
                    utxo.value_sat,
                    output.value.to_sat()
                )));
            }
            utxos.insert((utxo.txid.clone(), utxo.vout), utxo.clone());
        }
        Ok(utxos)
    }

    /// Adds the outputs that were unspent at the as-of block and are spent by
    /// a transaction above it or in the mempool.
    fn add_spent_later(
        &self,
        script: &[u8],
        later: &BTreeSet<String>,
        heights: &HashMap<String, u32>,
        utxos: &mut BTreeMap<(String, u32), Utxo>,
    ) -> Result<(), SourceError> {
        let ids: Vec<&str> = later.iter().map(String::as_str).collect();
        for (_, spender) in self.transactions(&ids)? {
            for input in &spender.input {
                let funding_id = input.previous_output.txid.to_string();
                let Some(&height) = heights.get(&funding_id) else {
                    continue;
                };
                let vout = input.previous_output.vout;
                let (_, funding) = self.transactions(&[funding_id.as_str()])?.remove(0);
                let output = funding.output.get(vout as usize).ok_or_else(|| {
                    SourceError::Backend(format!(
                        "{} spends output {vout} of {funding_id}, which has none",
                        spender.compute_txid()
                    ))
                })?;
                if output.script_pubkey.as_bytes() == script {
                    let utxo = Utxo { txid: funding_id.clone(), vout, value_sat: output.value.to_sat(), height };
                    utxos.entry((funding_id, vout)).or_insert(utxo);
                }
            }
        }
        Ok(())
    }

    /// Reads the history block by block, from the first, until a block
    /// spends from the script, or to the as-of block with Fulcrum. Returns
    /// the first spend, the earliest by txid and input if its block has
    /// several, and the earliest output.
    ///
    /// Without a spend, every transaction up to the as-of block is read: only
    /// then is "never spent from" known. More than the limit is an error, so
    /// that a missing spend does not look like no spend.
    fn walk(&self, script: &[u8], by_height: &BTreeMap<u32, BTreeSet<String>>) -> Result<Walk, SourceError> {
        let total: usize = by_height.values().map(BTreeSet::len).sum();
        if self.cuts_lists && total > self.max_txs {
            return Err(SourceError::Backend(format!(
                "the history has {total} transactions up to the as-of block, and the limit is {}; \
                 from {} every one of them is read, because its lists are cut at max_history",
                self.max_txs, self.server
            )));
        }
        let blocks: Vec<(u32, Vec<&str>)> =
            by_height.iter().map(|(height, ids)| (*height, ids.iter().map(String::as_str).collect())).collect();
        let mut outputs: BTreeMap<(String, u32), (u64, u32)> = BTreeMap::new();
        let mut spent: BTreeSet<(String, u32)> = BTreeSet::new();
        let mut first: Option<OutputRef> = None;
        let mut spend: Option<Spend> = None;
        let mut read = 0usize;
        let mut start = 0usize;
        while start < blocks.len() {
            // Whole blocks, about one round of transactions, and no more than
            // the limit leaves.
            let room = ROUND.min(self.max_txs - read);
            let mut end = start;
            let mut count = 0usize;
            while end < blocks.len() && (end == start || count + blocks[end].1.len() <= room) {
                count += blocks[end].1.len();
                end += 1;
            }
            if read + count > self.max_txs {
                return Err(SourceError::Backend(format!(
                    "the history has {total} transactions up to the as-of block; \
                     read {read} of them, the limit is {}, and found no spend",
                    self.max_txs
                )));
            }
            read += count;
            let ids: Vec<&str> = blocks[start..end].iter().flat_map(|(_, ids)| ids.iter().copied()).collect();
            let mut fetched = self.transactions(&ids)?.into_iter();
            for (height, ids) in &blocks[start..end] {
                let block: Vec<(Vec<u8>, Transaction)> = fetched.by_ref().take(ids.len()).collect();
                let found = read_block(script, *height, ids, &block, &mut outputs, &mut spent, &mut first)?;
                if spend.is_none() {
                    spend = found;
                }
                if spend.is_some() && !self.cuts_lists {
                    let first_output = first.ok_or_else(no_output)?;
                    return Ok(Walk { spend, first_output, unspent: None, spent, read });
                }
            }
            start = end;
        }
        let unspent = outputs
            .into_iter()
            .filter(|(outpoint, _)| !spent.contains(outpoint))
            .map(|((txid, vout), (value_sat, height))| ((txid.clone(), vout), Utxo { txid, vout, value_sat, height }))
            .collect();
        Ok(Walk { spend, first_output: first.ok_or_else(no_output)?, unspent: Some(unspent), spent, read })
    }
}

/// What a walk through a history found.
struct Walk {
    spend: Option<Spend>,
    first_output: OutputRef,
    /// The outputs unspent at the as-of block, if every transaction up to it
    /// was read.
    unspent: Option<BTreeMap<(String, u32), Utxo>>,
    /// The outputs of the script spent in the blocks read.
    spent: BTreeSet<(String, u32)>,
    /// The transactions read.
    read: usize,
}

fn no_output() -> SourceError {
    SourceError::Backend("the history lists transactions, but none of them pays to the script".into())
}

/// Notes the outputs that the transactions of one block pay to the script,
/// then the inputs that spend one of the outputs noted so far, and returns
/// the earliest of them. The outputs come first: a block can spend an output
/// it also creates, in any order of the list.
fn read_block(
    script: &[u8],
    height: u32,
    ids: &[&str],
    block: &[(Vec<u8>, Transaction)],
    outputs: &mut BTreeMap<(String, u32), (u64, u32)>,
    spent: &mut BTreeSet<(String, u32)>,
    first: &mut Option<OutputRef>,
) -> Result<Option<Spend>, SourceError> {
    for (id, (_, tx)) in ids.iter().zip(block) {
        for (vout, output) in tx.output.iter().enumerate() {
            if output.script_pubkey.as_bytes() == script {
                let vout = vout as u32;
                outputs.insert((id.to_string(), vout), (output.value.to_sat(), height));
                let candidate = OutputRef { txid: id.to_string(), vout, height };
                if first.as_ref().is_none_or(|f| (height, *id, vout) < (f.height, f.txid.as_str(), f.vout)) {
                    *first = Some(candidate);
                }
            }
        }
    }
    let mut best: Option<(&str, u32, &[u8])> = None;
    for (id, (raw, tx)) in ids.iter().zip(block) {
        for (vin, input) in tx.input.iter().enumerate() {
            let prev = (input.previous_output.txid.to_string(), input.previous_output.vout);
            if !outputs.contains_key(&prev) {
                continue;
            }
            if best.is_none_or(|(b, v, _)| (*id, vin as u32) < (b, v)) {
                best = Some((id, vin as u32, raw.as_slice()));
            }
            spent.insert(prev);
        }
    }
    best.map(|(_, vin, raw)| spend_from_tx(raw, vin, height)).transpose()
}
