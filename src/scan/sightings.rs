//! Where keys were seen, and what that reveals: rule G3 and the history
//! reasons of section 5.2.

use super::report::Evidence;
use super::request::Account;
use super::set::ScanSet;
use crate::reveal::{keys_shown, opening};
use crate::script::{has_key_form, hash160, key_scripts, parse_script};
use crate::source::{OutputRef, ScriptHistory, Spend};
use crate::taxonomy::Reason;
use bitcoin::secp256k1::PublicKey;
use std::collections::{BTreeMap, BTreeSet};

/// The length of every key the scan has seen, by key hash.
pub(super) type KeyLengths = BTreeMap<[u8; 20], usize>;

/// Where a set of keys was seen.
enum Seen<'a> {
    /// In an input that spent `origin`.
    Input(&'a Spend),
    /// In the clear in an output with scriptPubKey `origin`.
    Output(&'a OutputRef),
    /// Only in the scan set itself: `origin` has never appeared on chain, or
    /// the keys come from the user's descriptor. This links scripts into a
    /// group and reveals nothing.
    ScanSetOnly,
}

/// Keys seen in one place, under the script `origin`.
pub(super) struct Sighting<'a> {
    origin: &'a [u8],
    seen: Seen<'a>,
    keys: Vec<PublicKey>,
}

/// Every place a key was seen: the inputs that spent each script, keys in
/// the clear in the scripts themselves, and the keys behind the scripts of
/// an account.
pub(super) fn collect<'a>(histories: &'a [(Vec<u8>, ScriptHistory)], accounts: &'a [Account]) -> Vec<Sighting<'a>> {
    let mut sightings = Vec::new();
    for (origin, history) in histories {
        let origin = origin.as_slice();
        for spend in &history.spends {
            sightings.push(Sighting { origin, seen: Seen::Input(spend), keys: keys_shown(&spend.items) });
        }
        let own_keys = parse_script(origin).own_keys();
        if !own_keys.is_empty() {
            let seen = history.first_output.as_ref().map_or(Seen::ScanSetOnly, Seen::Output);
            sightings.push(Sighting { origin, seen, keys: own_keys });
        }
    }
    for script in accounts.iter().flat_map(|a| &a.scripts) {
        let keys = keys_shown(&script.preimages);
        if !keys.is_empty() {
            sightings.push(Sighting { origin: &script.script_pubkey, seen: Seen::ScanSetOnly, keys });
        }
    }
    sightings
}

/// Rule G3: every key seen joins the scripts of the scan set it can lock
/// into one key group, and reveals itself for each hashed one of them other
/// than the script it was seen under.
pub(super) fn link_keys(set: &mut ScanSet, sightings: &[Sighting]) {
    for sighting in sightings {
        let origin_parsed = parse_script(sighting.origin);
        for key in &sighting.keys {
            let candidates = key_scripts(key);
            let members: Vec<usize> = candidates.all().filter_map(|s| set.index.get(s).copied()).collect();
            for pair in members.windows(2) {
                set.link(pair[0], pair[1]);
            }
            for &m in &members {
                let entry = &set.entries[m];
                if entry.spk == sighting.origin || !entry.parsed.is_hashed() {
                    continue;
                }
                let evidence = match &sighting.seen {
                    Seen::ScanSetOnly => continue,
                    Seen::Output(output) => Evidence::output(Reason::KeySeenElsewhere, output),
                    Seen::Input(spend) => {
                        // A sibling spend must really open the sibling script; otherwise the
                        // key was merely seen in some input.
                        let is_sibling = candidates.are_siblings(sighting.origin, &entry.spk)
                            && opening(&origin_parsed, &spend.items).is_some();
                        if is_sibling {
                            Evidence::input(Reason::SpentSiblingScript, spend, Some(sighting.origin))
                        } else {
                            Evidence::input(Reason::KeySeenElsewhere, spend, None)
                        }
                    }
                };
                set.entries[m].add_evidence(evidence);
            }
        }
    }
}

/// Every key seen, compressed.
pub(super) fn keys_seen(sightings: &[Sighting]) -> BTreeSet<[u8; 33]> {
    sightings.iter().flat_map(|s| &s.keys).map(PublicKey::serialize).collect()
}

/// The length of every key seen, for the cost model: both encodings of each
/// key of a sighting, and each item of a spend or a preimage that has the
/// form of a key, at its own length.
pub(super) fn key_lengths(
    sightings: &[Sighting],
    histories: &[(Vec<u8>, ScriptHistory)],
    accounts: &[Account],
) -> KeyLengths {
    let mut key_bytes = KeyLengths::new();
    for key in sightings.iter().flat_map(|s| &s.keys) {
        key_bytes.insert(hash160(&key.serialize()), 33);
        key_bytes.insert(hash160(&key.serialize_uncompressed()), 65);
    }
    let spend_items = histories.iter().flat_map(|(_, h)| &h.spends).flat_map(|s| &s.items);
    let preimages = accounts.iter().flat_map(|a| &a.scripts).flat_map(|s| &s.preimages);
    for item in spend_items.chain(preimages).filter(|it| has_key_form(it)) {
        key_bytes.insert(hash160(item), item.len());
    }
    key_bytes
}
