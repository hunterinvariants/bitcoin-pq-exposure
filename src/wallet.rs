//! Accounts from output descriptors and extended public keys.
//!
//! Scripts are derived on this machine. A chain source is only ever asked
//! about single scripts and never sees a descriptor or an extended key.
//!
//! ```
//! use pq_exposure::source::{AsOf, CachedSource, MemorySource};
//! use pq_exposure::wallet::{AccountSpec, DEFAULT_GAP_LIMIT};
//! use pq_exposure::{scan, ScanRequest};
//!
//! let chain = MemorySource::new(AsOf { height: 978700, block_hash: String::new() });
//! // looking up the wallet's scripts and scanning them reads each script once
//! let source = CachedSource::new(&chain);
//! let spec = AccountSpec::parse("wpkh(xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V/<0;1>/*)").unwrap();
//! let account = spec.discover(&source, DEFAULT_GAP_LIMIT).unwrap();
//! assert_eq!(account.scripts_checked, Some(40));
//! let report = scan(&ScanRequest { accounts: vec![account], ..Default::default() }, &source).unwrap();
//! assert!(report.key_groups.is_empty(), "nothing of this wallet is on the empty chain");
//! ```

use crate::input::{contains_private_key, extended_key_bytes};
use crate::scan::{account_id, history_as_of, on_chain};
use crate::source::{ChainSource, SourceError};
use crate::{Account, AccountScript};
use bitcoin::base58;
use bitcoin::secp256k1::{Secp256k1, VerifyOnly};
use bitcoin::NetworkKind;
use miniscript::descriptor::{DescriptorPublicKey, ShInner, Wildcard, XKeyNetwork};
use miniscript::{Descriptor, ForEachKey};
use std::collections::BTreeSet;
use std::fmt;
use std::str::FromStr;

/// How many unused scripts in a row end the search along one derivation path.
pub const DEFAULT_GAP_LIMIT: u32 = 20;

/// Version bytes of mainnet extended public keys (BIP-32 and SLIP-132).
const XPUB: [u8; 4] = [0x04, 0x88, 0xb2, 0x1e];
const YPUB: [u8; 4] = [0x04, 0x9d, 0x7c, 0xb2];
const ZPUB: [u8; 4] = [0x04, 0xb2, 0x47, 0x46];
const YPUB_MULTISIG: [u8; 4] = [0x02, 0x95, 0xb4, 0x3f];
const ZPUB_MULTISIG: [u8; 4] = [0x02, 0xaa, 0x7e, 0xd3];

const PKH: (&str, &str) = ("pkh(", ")");
const SH_WPKH: (&str, &str) = ("sh(wpkh(", "))");
const WPKH: (&str, &str) = ("wpkh(", ")");
const TR: (&str, &str) = ("tr(", ")");

/// Why the scripts of a descriptor or key were not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WalletError {
    /// The descriptor or key cannot be used.
    Descriptor(String),
    /// The chain source failed.
    Source(SourceError),
}

impl fmt::Display for WalletError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Descriptor(e) => f.write_str(e),
            Self::Source(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for WalletError {}

impl From<SourceError> for WalletError {
    fn from(e: SourceError) -> Self {
        Self::Source(e)
    }
}

/// The longest word in a descriptor: a public key in hex, uncompressed.
/// Extended keys are 111 or 112 characters, hashes 64 at most.
const MAX_WORD: usize = 130;

fn err(message: impl Into<String>) -> WalletError {
    WalletError::Descriptor(message.into())
}

/// A parser's message about `input`, with the words of the input left out.
/// A descriptor that cannot be read may still hold a secret: a key in hex,
/// a key with a typo, seed words. A word of the message is left out if it
/// is a word of the input, or a part of one at least 12 characters long.
/// Short numbers stay, so that a position or a count still reads.
fn without_input(message: &str, input: &str) -> String {
    let is_word = |c: char| c.is_ascii_alphanumeric();
    let words: BTreeSet<&str> = input.split(|c: char| !is_word(c)).filter(|w| !w.is_empty()).collect();
    let mut out = String::with_capacity(message.len());
    let mut rest = message;
    while let Some(start) = rest.find(is_word) {
        out.push_str(&rest[..start]);
        let tail = &rest[start..];
        let end = tail.find(|c: char| !is_word(c)).unwrap_or(tail.len());
        let word = &tail[..end];
        let short_number = word.len() < 12 && word.bytes().all(|b| b.is_ascii_digit());
        let from_input = (word.len() >= 3 && words.contains(word)) || (word.len() >= 12 && input.contains(word));
        out.push_str(if from_input && !short_number { "…" } else { word });
        rest = &tail[end..];
    }
    out.push_str(rest);
    out
}

/// A descriptor or an extended public key, checked and split into its
/// derivation paths.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountSpec {
    /// One descriptor per derivation path: `<0;1>` gives two.
    chains: Vec<Descriptor<DescriptorPublicKey>>,
}

impl AccountSpec {
    /// Reads an output descriptor, or an extended public key on its own.
    ///
    /// A key on its own stands for the standard single-key descriptors over
    /// `<0;1>/*`: `sh(wpkh())` for a `ypub`, `wpkh()` for a `zpub`. An `xpub`
    /// does not say which script type it is used with, so it stands for
    /// `pkh()`, `sh(wpkh())`, `wpkh()` and `tr()`, unless a key origin in
    /// front of it names the purpose (44, 49, 84 or 86).
    ///
    /// Private keys are refused. An error does not repeat the words of the
    /// text, which may be secret even when they cannot be read.
    pub fn parse(text: &str) -> Result<Self, WalletError> {
        let text = text.trim();
        if contains_private_key(text) {
            return Err(err(
                "this contains a private key. The scan needs public keys only: give the xpub or the public descriptor",
            ));
        }
        if text.split(|c: char| !c.is_ascii_alphanumeric()).any(|word| word.len() > MAX_WORD) {
            return Err(err(format!("a word in it has more than {MAX_WORD} characters, more than any key")));
        }
        for (form, instead) in [
            ("addr(", "give the address itself"),
            ("raw(", "give script:<hex>"),
            ("combo(", "give the pkh(), wpkh() and sh(wpkh()) descriptors of the key"),
        ] {
            if text.starts_with(form) {
                return Err(err(format!("{form}) descriptors are not read: {instead}")));
            }
        }
        let descriptors = if text.contains('(') { vec![text.to_string()] } else { key_descriptors(text)? };
        let mut chains = Vec::new();
        for descriptor in &descriptors {
            let parsed = Descriptor::<DescriptorPublicKey>::from_str(descriptor)
                .map_err(|e| err(format!("not a usable descriptor: {}", without_input(&e.to_string(), text))))?;
            if parsed.for_any_key(|k| k.has_hardened_step() || k.wildcard() == Some(Wildcard::Hardened)) {
                return Err(err("a public key cannot derive hardened children. Give the xpub at the last hardened step, usually the account"));
            }
            if !matches!(parsed.xkey_network(), XKeyNetwork::NoXKeys | XKeyNetwork::Single(NetworkKind::Main)) {
                return Err(err("not a mainnet key"));
            }
            chains.extend(
                parsed
                    .into_single_descriptors()
                    .map_err(|e| err(format!("not a usable descriptor: {}", without_input(&e.to_string(), text))))?,
            );
        }
        Ok(Self { chains })
    }

    /// The number of derivation paths the account is searched along.
    pub fn chains(&self) -> usize {
        self.chains.len()
    }

    /// The extended public keys the descriptor derives from, written as
    /// `xpub`, whatever form they were given in.
    pub fn extended_keys(&self) -> BTreeSet<String> {
        let mut keys = BTreeSet::new();
        for chain in &self.chains {
            chain.for_each_key(|key| {
                match key {
                    DescriptorPublicKey::XPub(x) => keys.insert(x.xkey.to_string()),
                    DescriptorPublicKey::MultiXPub(x) => keys.insert(x.xkey.to_string()),
                    DescriptorPublicKey::Single(_) => false,
                };
                true
            });
        }
        keys
    }

    /// The descriptor, if it has one derivation path.
    pub(crate) fn into_single(self) -> Option<Descriptor<DescriptorPublicKey>> {
        let mut chains = self.chains;
        (chains.len() == 1).then(|| chains.remove(0))
    }

    /// The scriptPubKey at `index` of one derivation path. A path without a
    /// wildcard has the same script at every index.
    pub fn script_at(&self, chain: usize, index: u32) -> Result<Vec<u8>, WalletError> {
        let chain = self.chains.get(chain).ok_or_else(|| err("there is no such derivation path"))?;
        Ok(derive(chain, index, &Secp256k1::verification_only())?.script_pubkey)
    }

    /// The account id (spec section 3). It does not depend on how the
    /// descriptor is written, only on the scripts it derives.
    pub fn id(&self) -> Result<String, WalletError> {
        let secp = Secp256k1::verification_only();
        let index_zero = self
            .chains
            .iter()
            .map(|chain| Ok(derive(chain, 0, &secp)?.script_pubkey))
            .collect::<Result<Vec<_>, WalletError>>()?;
        Ok(account_id(&index_zero))
    }

    /// Finds the account's scripts that have appeared on chain.
    ///
    /// Each path with a wildcard is derived in index order and every script
    /// looked up, until `gap_limit` scripts in a row have never appeared at
    /// or before the as-of block. Those unused scripts are not part of the
    /// account. A descriptor without a wildcard contributes its one script,
    /// used or not.
    pub fn discover(&self, source: &dyn ChainSource, gap_limit: u32) -> Result<Account, WalletError> {
        if gap_limit == 0 {
            return Err(err("the gap limit must be at least 1"));
        }
        let secp = Secp256k1::verification_only();
        let mut scripts = Vec::new();
        let mut checked = 0;
        let mut ranged = false;
        for chain in &self.chains {
            if !chain.has_wildcard() {
                scripts.push(derive(chain, 0, &secp)?);
                continue;
            }
            ranged = true;
            let (mut index, mut unused) = (0, 0);
            while unused < gap_limit {
                let script = derive(chain, index, &secp)?;
                checked += 1;
                if on_chain(&history_as_of(source, &script.script_pubkey)?) {
                    scripts.push(script);
                    unused = 0;
                } else {
                    unused += 1;
                }
                index += 1;
            }
        }
        Ok(Account {
            id: self.id()?,
            scripts,
            gap_limit: ranged.then_some(gap_limit),
            scripts_checked: ranged.then_some(checked),
        })
    }
}

/// The script at one index, with the scripts and keys the descriptor puts behind it.
fn derive(
    chain: &Descriptor<DescriptorPublicKey>,
    index: u32,
    secp: &Secp256k1<VerifyOnly>,
) -> Result<AccountScript, WalletError> {
    let definite = chain.at_derivation_index(index).map_err(|e| err(format!("cannot derive index {index}: {e}")))?;
    let derived = definite.derived_descriptor(secp);
    let mut preimages = match &derived {
        Descriptor::Wsh(wsh) => vec![wsh.inner_script().to_bytes()],
        Descriptor::Sh(sh) => match sh.as_inner() {
            ShInner::Wpkh(wpkh) => vec![wpkh.script_pubkey().to_bytes()],
            ShInner::Wsh(wsh) => vec![wsh.script_pubkey().to_bytes(), wsh.inner_script().to_bytes()],
            ShInner::SortedMulti(_) | ShInner::Ms(_) => vec![sh.inner_script().to_bytes()],
        },
        Descriptor::Bare(_) | Descriptor::Pkh(_) | Descriptor::Wpkh(_) | Descriptor::Tr(_) => Vec::new(),
    };
    derived.for_each_key(|key| {
        preimages.push(key.to_bytes());
        true
    });
    Ok(AccountScript {
        script_pubkey: derived.script_pubkey().to_bytes(),
        preimages,
        descriptor: Some(definite.to_string()),
    })
}

/// The descriptors an extended public key on its own stands for.
fn key_descriptors(text: &str) -> Result<Vec<String>, WalletError> {
    let (origin, key) = match text.strip_prefix('[') {
        Some(rest) => {
            let end = rest.find(']').ok_or_else(|| err("the key origin is not closed"))?;
            (&text[..end + 2], &rest[end + 1..])
        }
        None => ("", text),
    };
    if key.contains('/') {
        return Err(err(
            "an extended key with a derivation path needs a descriptor around it, for example wpkh(KEY/<0;1>/*)",
        ));
    }
    let mut data = extended_key_bytes(key).ok_or_else(|| err("not an extended public key"))?;
    let templates: &[(&str, &str)] = match [data[0], data[1], data[2], data[3]] {
        XPUB => match purpose(origin) {
            Some(44) => &[PKH],
            Some(49) => &[SH_WPKH],
            Some(84) => &[WPKH],
            Some(86) => &[TR],
            _ => &[PKH, SH_WPKH, WPKH, TR],
        },
        YPUB => &[SH_WPKH],
        ZPUB => &[WPKH],
        YPUB_MULTISIG | ZPUB_MULTISIG => {
            return Err(err("this is one cosigner's key of a multisig wallet (Ypub or Zpub). Give the descriptor with all cosigner keys"));
        }
        _ => return Err(err("not a mainnet extended public key")),
    };
    data[..4].copy_from_slice(&XPUB);
    let xpub = base58::encode_check(&data);
    Ok(templates.iter().map(|(open, close)| format!("{open}{origin}{xpub}/<0;1>/*{close}")).collect())
}

/// The purpose a key origin such as `[d34db33f/84h/0h/0h]` names.
fn purpose(origin: &str) -> Option<u32> {
    let step = origin.trim_end_matches(']').split('/').nth(1)?;
    step.strip_suffix(['h', 'H', '\''])?.parse().ok()
}
