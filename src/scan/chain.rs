//! The chain data of one script, cut at the as-of block.

use crate::source::{ChainSource, OutputRef, ScriptHistory, SourceError};
use bitcoin::Amount;
use std::collections::BTreeSet;

/// Reads the history of one script and cuts it at the as-of block. A source
/// is never trusted to respect that block.
pub(crate) fn history_as_of(source: &dyn ChainSource, spk: &[u8]) -> Result<ScriptHistory, SourceError> {
    let as_of = source.as_of().height;
    let mut h = source.history(spk)?;
    h.spends.retain(|s| s.height <= as_of);
    h.utxos.retain(|u| u.height <= as_of);
    h.utxos.sort();
    h.utxos.dedup();
    check_unspent([&h])?;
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

/// Checks what a source lists as unspent: an output pays one script, so it
/// is listed once, and no more than 21 million bitcoin can be unspent, so
/// that is the most all outputs listed can add up to. Every sum the scan
/// and the report make is over these outputs, so none of them overflows.
pub(crate) fn check_unspent<'a>(histories: impl IntoIterator<Item = &'a ScriptHistory>) -> Result<(), SourceError> {
    let mut listed = BTreeSet::new();
    let mut total = Amount::ZERO;
    for utxo in histories.into_iter().flat_map(|h| &h.utxos) {
        if !listed.insert((&utxo.txid, utxo.vout)) {
            return Err(SourceError::Backend(format!("output {}:{} is listed as unspent twice", utxo.txid, utxo.vout)));
        }
        total =
            total.checked_add(Amount::from_sat(utxo.value_sat)).filter(|sum| *sum <= Amount::MAX_MONEY).ok_or_else(
                || SourceError::Backend("the outputs listed as unspent add up to more than 21 million bitcoin".into()),
            )?;
    }
    Ok(())
}

/// Has the script appeared in an output at or before the as-of block?
pub(crate) fn on_chain(history: &ScriptHistory) -> bool {
    history.first_output.is_some() || !history.spends.is_empty()
}
