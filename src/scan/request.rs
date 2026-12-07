//! What a scan is asked: scripts, accounts derived from descriptors,
//! declarations, and optionally what a plan needs.

use crate::plan::Planning;
use crate::script::sha256;
use crate::source::SourceError;
use crate::taxonomy::{ExposureClass, Reason};
use std::collections::BTreeSet;
use std::fmt;

/// What a declaration applies to.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Target {
    /// Every script of the scan set.
    ScanSet,
    /// One scriptPubKey of the scan set.
    Script(Vec<u8>),
    /// Every script of one account, named by its id.
    Account(String),
}

/// A user statement about exposure that cannot be seen on chain (section 5.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declaration {
    /// One of the `at_rest_declared` codes.
    pub code: Reason,
    /// What it is about.
    pub target: Target,
    /// Required for `DECLARED_OTHER`.
    pub note: Option<String>,
}

/// One script of an account, with what the descriptor says is behind it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountScript {
    /// The script.
    pub script_pubkey: Vec<u8>,
    /// The data behind the hashes of the script: the public key of a
    /// single-key script, the redeem script, the witness script. A spend
    /// would show the same bytes. Here they come from the user, so they join
    /// scripts into key groups and count as no reveal.
    pub preimages: Vec<Vec<u8>>,
    /// The account's descriptor at this script, without a wildcard: where
    /// its keys come from. A build gives the inputs that spend from the
    /// script the origins of these keys (section 13, rule T6). It holds the
    /// extended keys and is never part of the report.
    pub descriptor: Option<String>,
}

/// The scripts derived from one descriptor or extended public key
/// (section 3). They are part of the scan set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    /// See [`account_id`].
    pub id: String,
    /// The scripts found, in derivation order.
    pub scripts: Vec<AccountScript>,
    /// The gap limit the scripts were found with, for the report.
    pub gap_limit: Option<u32>,
    /// How many derived scripts were looked up, for the report.
    pub scripts_checked: Option<usize>,
}

/// The id of an account (spec section 3), from its scripts at index 0, one
/// per derivation path: `acct_` and the first 16 hex characters of the
/// SHA-256 of those scripts, distinct and sorted, each serialized as in a
/// transaction output. The order they are given in does not matter.
pub fn account_id(index_zero: &[Vec<u8>]) -> String {
    let scripts: BTreeSet<&Vec<u8>> = index_zero.iter().collect();
    let mut data = Vec::new();
    for script in scripts {
        data.extend(bitcoin::consensus::serialize(&bitcoin::ScriptBuf::from_bytes(script.clone())));
    }
    format!("acct_{}", &hex::encode(sha256(&data))[..16])
}

/// What to scan: the scan set and what the user declares about it.
#[derive(Debug, Clone, Default)]
pub struct ScanRequest {
    /// Single scripts of the scan set.
    pub scripts: Vec<Vec<u8>>,
    /// Exposure the chain cannot show.
    pub declarations: Vec<Declaration>,
    /// Scripts derived from descriptors or extended public keys.
    pub accounts: Vec<Account>,
    /// With a registry and a feerate the report also carries migration
    /// options and the plan (sections 9 to 11). Without, it covers exposure
    /// only.
    pub plan: Option<Planning>,
}

/// Why a scan stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScanError {
    /// The chain source failed.
    Source(SourceError),
    /// A declaration breaks a rule of section 5.3.
    Declaration(String),
    /// An account is not what the request needs.
    Account(String),
}

impl fmt::Display for ScanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Source(e) => write!(f, "{e}"),
            Self::Declaration(e) => write!(f, "invalid declaration: {e}"),
            Self::Account(e) => write!(f, "invalid account: {e}"),
        }
    }
}

impl std::error::Error for ScanError {}

impl From<SourceError> for ScanError {
    fn from(e: SourceError) -> Self {
        Self::Source(e)
    }
}

impl ScanRequest {
    /// The scripts to scan: the request's own and those of its accounts,
    /// each once.
    pub(super) fn scan_set(&self) -> BTreeSet<Vec<u8>> {
        let account_scripts = self.accounts.iter().flat_map(|a| a.scripts.iter().map(|s| &s.script_pubkey));
        self.scripts.iter().chain(account_scripts).cloned().collect()
    }

    /// Checks the accounts, and the declarations against the scan set.
    pub(super) fn check(&self, scan_set: &BTreeSet<Vec<u8>>) -> Result<(), ScanError> {
        let mut ids = BTreeSet::new();
        for account in &self.accounts {
            if account.id.is_empty() {
                return Err(ScanError::Account("an account has no id".into()));
            }
            if !ids.insert(account.id.as_str()) {
                return Err(ScanError::Account(format!("{} is given twice", account.id)));
            }
        }
        for d in &self.declarations {
            if d.code.class() != ExposureClass::AtRestDeclared {
                return Err(ScanError::Declaration(format!("{} is not a declared code", d.code)));
            }
            if d.code == Reason::DeclaredOther && d.note.as_deref().is_none_or(|n| n.trim().is_empty()) {
                return Err(ScanError::Declaration("DECLARED_OTHER requires a note".into()));
            }
            match &d.target {
                Target::ScanSet => {}
                Target::Script(script) => {
                    if !scan_set.contains(script) {
                        let script = hex::encode(script);
                        return Err(ScanError::Declaration(format!("script {script} is not in the scan set")));
                    }
                }
                Target::Account(id) => {
                    if !ids.contains(id.as_str()) {
                        return Err(ScanError::Declaration(format!("there is no account {id}")));
                    }
                }
            }
        }
        Ok(())
    }
}
