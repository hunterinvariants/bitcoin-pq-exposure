//! Destinations: the holder's watch-only descriptors, and the fresh index
//! each transaction pays to (rule T3).

use super::batch::DestinationUse;
use super::BuildError;
use crate::scan::{account_id, history_as_of, on_chain, ScanData};
use crate::script::key_scripts;
use crate::source::ChainSource;
use crate::wallet::AccountSpec;
use bitcoin::secp256k1::{PublicKey, Secp256k1};
use miniscript::descriptor::{DefiniteDescriptorKey, DescriptorPublicKey};
use miniscript::{Descriptor, ForEachKey};
use std::collections::BTreeSet;

/// Indexes in a row that may be skipped before a destination gives up. The
/// holder can then start further on.
pub const MAX_SKIPPED: u32 = 200;

/// A watch-only descriptor that fresh scripts for one target are taken from.
#[derive(Debug, Clone)]
pub struct Destination {
    descriptor: Descriptor<DescriptorPublicKey>,
    target: &'static str,
    account: String,
    extended_keys: BTreeSet<String>,
    script_bytes: usize,
}

/// The destination at one index.
pub(super) struct Derived {
    pub index: u32,
    pub script_pubkey: Vec<u8>,
    pub descriptor: Descriptor<DefiniteDescriptorKey>,
    keys: Vec<PublicKey>,
}

fn refuse(message: impl Into<String>) -> BuildError {
    BuildError::Request(message.into())
}

impl Destination {
    /// Reads `wpkh(KEY/*)`, for target `p2wpkh_fresh`, or a `wsh()`
    /// descriptor, for `p2wsh_fresh`. Every key in it is an extended public
    /// key that ends in the wildcard `*`, so each index gives new keys. The
    /// rules of the scan's descriptors apply too: public keys only, mainnet,
    /// no hardened step after a key. One derivation path: no `<0;1>`.
    pub fn parse(text: &str) -> Result<Self, BuildError> {
        if !text.contains('(') {
            return Err(refuse("a destination is a descriptor: wpkh(KEY/*) or wsh(...) with ranged keys"));
        }
        let spec = AccountSpec::parse(text).map_err(|e| refuse(e.to_string()))?;
        let extended_keys = spec.extended_keys();
        let descriptor = spec
            .into_single()
            .ok_or_else(|| refuse("a destination has one derivation path: write KEY/0/*, not KEY/<0;1>/*"))?;
        let target = match &descriptor {
            Descriptor::Wpkh(_) => "p2wpkh_fresh",
            Descriptor::Wsh(_) => "p2wsh_fresh",
            _ => return Err(refuse("a destination is a wpkh() or a wsh() descriptor")),
        };
        if descriptor.for_any_key(|k| !k.has_wildcard()) {
            return Err(refuse("every key of a destination ends in /*, so that no script is paid to twice"));
        }
        let mut destination = Self { descriptor, target, account: String::new(), extended_keys, script_bytes: 0 };
        let first = destination.at(0)?;
        destination.account = account_id(std::slice::from_ref(&first.script_pubkey));
        destination.script_bytes = first.script_pubkey.len();
        Ok(destination)
    }

    /// The registry id of the target it pays to.
    pub fn target(&self) -> &str {
        self.target
    }

    /// The account id (section 3) that stands for it in a batch.
    pub fn account(&self) -> &str {
        &self.account
    }

    /// The extended public keys it derives from, written as `xpub`.
    pub fn extended_keys(&self) -> &BTreeSet<String> {
        &self.extended_keys
    }

    /// Does it derive from an extended key of this account? A destination
    /// must not, if the account's extended key was shared (`XPUB_SHARED`).
    pub fn shares_key_with(&self, account: &AccountSpec) -> bool {
        !self.extended_keys.is_disjoint(&account.extended_keys())
    }

    pub(super) fn script_bytes(&self) -> usize {
        self.script_bytes
    }

    pub(super) fn at(&self, index: u32) -> Result<Derived, BuildError> {
        let descriptor = self
            .descriptor
            .at_derivation_index(index)
            .map_err(|e| refuse(format!("cannot derive index {index}: {e}")))?;
        let derived = descriptor.derived_descriptor(&Secp256k1::verification_only());
        let mut keys = Vec::new();
        derived.for_each_key(|key| {
            keys.push(key.inner);
            true
        });
        Ok(Derived { index, script_pubkey: derived.script_pubkey().to_bytes(), descriptor, keys })
    }
}

/// Hands out the fresh indexes of one destination, in order.
pub(super) struct Fresh<'a> {
    destination: &'a Destination,
    first_index: u32,
    next: u32,
    used: Vec<u32>,
    skipped: Vec<u32>,
}

impl<'a> Fresh<'a> {
    pub(super) fn new(destination: &'a Destination, first_index: u32) -> Self {
        Self { destination, first_index, next: first_index, used: Vec::new(), skipped: Vec::new() }
    }

    /// The next fresh index: neither its script nor any single-key script of
    /// its keys has appeared on chain or is in the scan set, and the scan
    /// has not seen any of its keys.
    pub(super) fn take(&mut self, chain: &dyn ChainSource, data: &ScanData) -> Result<Derived, BuildError> {
        for _ in 0..=MAX_SKIPPED {
            let derived = self.destination.at(self.next)?;
            self.next = self.next.checked_add(1).ok_or_else(|| refuse("no index left"))?;
            if is_fresh(&derived, chain, data)? {
                self.used.push(derived.index);
                return Ok(derived);
            }
            self.skipped.push(derived.index);
        }
        Err(refuse(format!(
            "{}: {} indexes in a row up to {} are not fresh. Start further on",
            self.destination.account,
            MAX_SKIPPED + 1,
            self.next - 1
        )))
    }

    pub(super) fn into_use(self) -> DestinationUse {
        DestinationUse {
            account: self.destination.account.clone(),
            target: self.destination.target.to_string(),
            first_index: self.first_index,
            used: self.used,
            skipped: self.skipped,
        }
    }
}

fn is_fresh(derived: &Derived, chain: &dyn ChainSource, data: &ScanData) -> Result<bool, BuildError> {
    if derived.keys.iter().any(|k| data.keys.contains(&k.serialize())) {
        return Ok(false);
    }
    let mut scripts = BTreeSet::from([derived.script_pubkey.clone()]);
    for key in &derived.keys {
        scripts.extend(key_scripts(key).all().cloned());
    }
    if scripts.iter().any(|s| data.scripts.contains(s)) {
        return Ok(false);
    }
    for script in &scripts {
        if on_chain(&history_as_of(chain, script)?) {
            return Ok(false);
        }
    }
    Ok(true)
}
