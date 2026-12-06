//! The chain data of one script, cut at the as-of block.

use crate::source::{ChainSource, OutputRef, ScriptHistory, SourceError};

/// Reads the history of one script and cuts it at the as-of block. A source
/// is never trusted to respect that block.
pub(crate) fn history_as_of(source: &dyn ChainSource, spk: &[u8]) -> Result<ScriptHistory, SourceError> {
    let as_of = source.as_of().height;
    let mut h = source.history(spk)?;
    h.spends.retain(|s| s.height <= as_of);
    h.utxos.retain(|u| u.height <= as_of);
    h.utxos.sort();
    h.utxos.dedup();
    if h.first_output.as_ref().is_some_and(|o| o.height > as_of) {
        h.first_output = None;
    }
    if h.first_output.is_none() {
        // an unspent output is an output, whatever the source left out
        let earliest = h.utxos.iter().min_by_key(|u| (u.height, &u.txid, u.vout));
        h.first_output = earliest.map(|u| OutputRef { txid: u.txid.clone(), vout: u.vout, height: u.height });
    }
    Ok(h)
}

/// Has the script appeared in an output at or before the as-of block?
pub(crate) fn on_chain(history: &ScriptHistory) -> bool {
    history.first_output.is_some() || !history.spends.is_empty()
}
