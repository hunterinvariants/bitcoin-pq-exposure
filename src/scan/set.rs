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

/// A script outside the scan set that the scan read for a key of it.
struct Outside {
    history: ScriptHistory,
    /// An entry of the key group it belongs to.
    entry: usize,
}

/// One key group: its entries in script order, and the scripts outside the
/// scan set that hold unspent outputs of its keys, in script order.
#[derive(Default)]
pub(super) struct Members<'a> {
    pub(super) entries: Vec<&'a Entry>,
    pub(super) outside: Vec<(&'a [u8], &'a ScriptHistory)>,
}

pub(super) struct ScanSet {
    /// In script order.
    pub(super) entries: Vec<Entry>,
    /// The position of each script in `entries`.
    pub(super) index: BTreeMap<Vec<u8>, usize>,
    links: Links,
    /// By script.
    outside: BTreeMap<Vec<u8>, Outside>,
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
        Ok(Self { links: Links::new(entries.len()), entries, index, outside: BTreeMap::new() })
    }

    /// What the user's descriptors say about their scripts.
    pub(super) fn apply_accounts(&mut self, accounts: &[Account]) -> Result<(), ScanError> {
        for account in accounts {
            for script in &account.scripts {
                let entry = &mut self.entries[self.index[&script.script_pubkey]];
                entry.accounts.insert(account.id.clone());
                entry.apply_preimages(&script.preimages)?;
                if entry.descriptor.is_none() {
                    entry.descriptor.clone_from(&script.descriptor);
                }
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
    /// the group. The history of one outside it is read and kept with the
    /// group, for the keys its spends show and the outputs it holds. The
    /// same is read for the hash of the key of a P2PK script; those of its
    /// siblings that are in the set join its group under rule G3. What is
    /// unspent in the scan set and outside it is checked together.
    pub(super) fn link_siblings(&mut self, source: &dyn ChainSource) -> Result<(), ScanError> {
        for i in 0..self.entries.len() {
            if let Some(key_hash) = self.entries[i].key_hash {
                for sibling in sibling_scripts(&key_hash) {
                    if sibling == self.entries[i].spk {
                        continue;
                    }
                    match self.index.get(&sibling) {
                        Some(&j) => {
                            self.links.union(i, j);
                            self.entries[j].note_derived_from(&key_hash);
                        }
                        None => self.read_outside(source, sibling, i)?,
                    }
                }
            }
            if let Some(key_hash) = self.entries[i].p2pk_key_hash() {
                for sibling in sibling_scripts(&key_hash) {
                    if !self.index.contains_key(&sibling) {
                        self.read_outside(source, sibling, i)?;
                    }
                }
            }
        }
        let outside = self.outside.values().map(|o| &o.history);
        check_unspent(self.entries.iter().map(|e| &e.history).chain(outside))?;
        Ok(())
    }

    /// Reads a script outside the scan set for the group of `entry`, once.
    fn read_outside(&mut self, source: &dyn ChainSource, spk: Vec<u8>, entry: usize) -> Result<(), ScanError> {
        if let btree_map::Entry::Vacant(slot) = self.outside.entry(spk) {
            let history = history_as_of(source, slot.key())?;
            slot.insert(Outside { history, entry });
        }
        Ok(())
    }

    /// Every history the scan has read: the scan set's, then those of the
    /// scripts outside it.
    pub(super) fn histories(&self) -> Vec<(Vec<u8>, ScriptHistory)> {
        let outside = self.outside.iter().map(|(spk, o)| (spk.clone(), o.history.clone()));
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

    /// The key groups, ordered by their first entry. A script outside the
    /// scan set belongs to the group of the entry it was read for, and is
    /// listed only if it holds unspent outputs.
    pub(super) fn key_groups(&mut self) -> Vec<Members<'_>> {
        let roots: Vec<usize> = (0..self.entries.len()).map(|i| self.links.find(i)).collect();
        let mut groups: BTreeMap<usize, Members<'_>> = BTreeMap::new();
        for (entry, root) in self.entries.iter().zip(&roots) {
            groups.entry(*root).or_default().entries.push(entry);
        }
        for (spk, o) in self.outside.iter().filter(|(_, o)| !o.history.utxos.is_empty()) {
            let group = groups.get_mut(&roots[o.entry]).expect("every entry is in a group");
            group.outside.push((spk.as_slice(), &o.history));
        }
        groups.into_values().collect()
    }
}
