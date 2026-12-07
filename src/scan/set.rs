//! The scan set: one entry per script, the links between scripts that share
//! a key, and the phases that read the chain for them.

use super::chain::{check_unspent, history_as_of};
use super::entry::Entry;
use super::request::{Account, Declaration, ScanError, ScanRequest};
use crate::script::sibling_scripts;
use crate::source::{ChainSource, ScriptHistory};
use std::collections::{btree_map, BTreeMap};

/// Scripts that share a key, as a union-find over entry indexes. A group is
/// named by its lowest index.
struct Links(Vec<usize>);

impl Links {
    fn new(len: usize) -> Self {
        Self((0..len).collect())
    }

    fn find(&mut self, mut i: usize) -> usize {
        while self.0[i] != i {
            self.0[i] = self.0[self.0[i]];
            i = self.0[i];
        }
        i
    }

    fn union(&mut self, a: usize, b: usize) {
        let (a, b) = (self.find(a), self.find(b));
        self.0[a.max(b)] = a.min(b);
    }
}

pub(super) struct ScanSet {
    /// In script order.
    pub(super) entries: Vec<Entry>,
    /// The position of each script in `entries`.
    pub(super) index: BTreeMap<Vec<u8>, usize>,
    links: Links,
}

impl ScanSet {
    /// Checks the request and reads the history of every script in it, its
    /// own and its accounts', up to the as-of block. What is unspent in all
    /// of them is checked together.
    pub(super) fn read(request: &ScanRequest, source: &dyn ChainSource) -> Result<Self, ScanError> {
        let scripts = request.scan_set();
        request.check(&scripts)?;
        let index = scripts.iter().cloned().enumerate().map(|(i, s)| (s, i)).collect();
        let mut entries = Vec::with_capacity(scripts.len());
        for spk in scripts {
            let history = history_as_of(source, &spk)?;
            entries.push(Entry::new(spk, history));
        }
        check_unspent(entries.iter().map(|e| &e.history))?;
        Ok(Self { links: Links::new(entries.len()), entries, index })
    }

    /// What the user's descriptors say about their scripts.
    pub(super) fn apply_accounts(&mut self, accounts: &[Account]) -> Result<(), ScanError> {
        for account in accounts {
            for script in &account.scripts {
                let entry = &mut self.entries[self.index[&script.script_pubkey]];
                entry.accounts.insert(account.id.clone());
                entry.apply_preimages(&script.preimages)?;
            }
        }
        Ok(())
    }

    /// Spends of each script itself (`SPENT_SAME_SCRIPT`).
    pub(super) fn note_own_spends(&mut self) {
        for entry in &mut self.entries {
            entry.note_own_spends();
        }
    }

    /// Rule G2 and level 1 duty 3: the sibling scripts of every key hash,
    /// whether or not they are in the scan set. A sibling in the set joins
    /// the group. The history of one outside it is read and returned, for
    /// the keys its spends show.
    pub(super) fn link_siblings(
        &mut self,
        source: &dyn ChainSource,
    ) -> Result<BTreeMap<Vec<u8>, ScriptHistory>, ScanError> {
        let mut outside = BTreeMap::new();
        for i in 0..self.entries.len() {
            let Some(key_hash) = self.entries[i].key_hash else { continue };
            for sibling in sibling_scripts(&key_hash) {
                if sibling == self.entries[i].spk {
                    continue;
                }
                match self.index.get(&sibling) {
                    Some(&j) => {
                        self.links.union(i, j);
                        self.entries[j].note_derived_from(&key_hash);
                    }
                    None => {
                        if let btree_map::Entry::Vacant(slot) = outside.entry(sibling) {
                            let history = history_as_of(source, slot.key())?;
                            slot.insert(history);
                        }
                    }
                }
            }
        }
        Ok(outside)
    }

    /// Every history the scan has read: the scan set's, then those of the
    /// sibling scripts outside it.
    pub(super) fn histories(&self, outside: BTreeMap<Vec<u8>, ScriptHistory>) -> Vec<(Vec<u8>, ScriptHistory)> {
        self.entries.iter().map(|e| (e.spk.clone(), e.history.clone())).chain(outside).collect()
    }

    /// Puts two scripts into one key group.
    pub(super) fn link(&mut self, a: usize, b: usize) {
        self.links.union(a, b);
    }

    pub(super) fn apply_declarations(&mut self, declarations: &[Declaration]) {
        for d in declarations {
            for entry in &mut self.entries {
                if entry.is_target_of(&d.target) && entry.takes_declarations() {
                    entry.declared.insert(d.code);
                }
            }
        }
    }

    /// The key groups, each with its entries in script order, ordered by
    /// their first entry.
    pub(super) fn key_groups(&mut self) -> Vec<Vec<&Entry>> {
        let mut members: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for i in 0..self.entries.len() {
            members.entry(self.links.find(i)).or_default().push(i);
        }
        members.into_values().map(|m| m.into_iter().map(|i| &self.entries[i]).collect()).collect()
    }
}
