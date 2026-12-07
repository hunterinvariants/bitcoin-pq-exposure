//! One script of the scan set while it is being classified, and what its
//! own spends and the user's descriptors reveal about it.

use super::report::Evidence;
use super::request::{ScanError, Target};
use crate::reveal::{opening, Opening};
use crate::script::{has_key_form, hash160, p2wpkh_script, parse_key, parse_script, sha256, ParsedScript};
use crate::source::ScriptHistory;
use crate::taxonomy::{ExposureClass, Reason};
use std::collections::{BTreeMap, BTreeSet};

/// One script of the scan set while it is being classified.
pub(super) struct Entry {
    pub(super) spk: Vec<u8>,
    pub(super) parsed: ParsedScript,
    pub(super) history: ScriptHistory,
    pub(super) accounts: BTreeSet<String>,
    pub(super) declared: BTreeSet<Reason>,
    /// History reasons, with one piece of evidence each: the earliest found.
    pub(super) evidence: BTreeMap<Reason, Evidence>,
    /// For P2SH and P2WSH: the contents are known.
    pub(super) script_known: bool,
    /// The redeem script of a P2SH script, once known.
    pub(super) redeem_script: Option<Vec<u8>>,
    /// The witness script of a P2WSH or P2SH-P2WSH script, once known.
    pub(super) witness_script: Option<Vec<u8>>,
    pub(super) key_counts: Option<(u8, u8)>,
    /// The key hash of a single-key script: read from P2PKH and P2WPKH, and
    /// for P2SH-P2WPKH known once a descriptor names the redeem script or a
    /// spend shows it.
    pub(super) key_hash: Option<[u8; 20]>,
    /// The descriptor of the first account that derives the script, at its
    /// index, for a build.
    pub(super) descriptor: Option<String>,
}

impl Entry {
    pub(super) fn new(spk: Vec<u8>, history: ScriptHistory) -> Self {
        let parsed = parse_script(&spk);
        Self {
            history,
            accounts: BTreeSet::new(),
            declared: BTreeSet::new(),
            evidence: BTreeMap::new(),
            script_known: false,
            redeem_script: None,
            witness_script: None,
            key_counts: parsed.key_counts(),
            key_hash: parsed.key_hash(),
            descriptor: None,
            spk,
            parsed,
        }
    }

    /// Keeps the earliest evidence for each reason.
    pub(super) fn add_evidence(&mut self, evidence: Evidence) {
        match self.evidence.get(&evidence.reason) {
            Some(current) if current.order() <= evidence.order() => {}
            _ => {
                self.evidence.insert(evidence.reason, evidence);
            }
        }
    }

    /// Declarations are about keys. They do not apply to outputs without one.
    pub(super) fn takes_declarations(&self) -> bool {
        self.parsed.is_hashed() || self.parsed.type_reason().is_some_and(|r| r.class() == ExposureClass::AtRestByType)
    }

    pub(super) fn is_target_of(&self, target: &Target) -> bool {
        match target {
            Target::ScanSet => true,
            Target::Script(script) => *script == self.spk,
            Target::Account(id) => self.accounts.contains(id),
        }
    }

    /// P2SH or P2WSH whose contents are not known (`SCRIPT_UNKNOWN`).
    pub(super) fn is_unopened(&self) -> bool {
        matches!(self.parsed, ParsedScript::P2sh { .. } | ParsedScript::P2wsh { .. }) && !self.script_known
    }

    /// Spends of the script itself (`SPENT_SAME_SCRIPT`).
    pub(super) fn note_own_spends(&mut self) {
        for spend in self.history.spends.clone() {
            let Some(opened) = opening(&self.parsed, &spend.items) else { continue };
            self.add_evidence(Evidence::input(Reason::SpentSameScript, &spend, None));
            if let Opening::Script(script) = opened {
                self.note_opened(&script, &spend.items);
            }
        }
    }

    /// Checks the preimages a descriptor gives for the script and notes what
    /// they say about its contents.
    pub(super) fn apply_preimages(&mut self, preimages: &[Vec<u8>]) -> Result<(), ScanError> {
        if preimages.is_empty() || !self.parsed.is_hashed() {
            return Ok(());
        }
        let mismatch = || {
            let script = hex::encode(&self.spk);
            ScanError::Account(format!("the preimages given for script {script} do not hash to it"))
        };
        match opening(&self.parsed, preimages).ok_or_else(mismatch)? {
            Opening::Key(_) => {}
            Opening::Script(script) => {
                let inner = parse_script(&script);
                if let ParsedScript::P2wsh { program } = &inner {
                    // P2SH-P2WSH: the witness script has to be given too
                    if !preimages.iter().any(|p| sha256(p) == *program) {
                        return Err(mismatch());
                    }
                }
                if let ParsedScript::P2wpkh { key_hash } = &inner {
                    // P2SH-P2WPKH: the key has to be given too
                    if !preimages.iter().any(|p| has_key_form(p) && hash160(p) == *key_hash) {
                        return Err(mismatch());
                    }
                }
                self.note_opened(&script, preimages);
            }
        }
        Ok(())
    }

    /// A P2SH script in the scan set next to a script of this key hash was
    /// derived as its P2SH-P2WPKH, so its contents are known.
    pub(super) fn note_derived_from(&mut self, key_hash: &[u8; 20]) {
        if matches!(self.parsed, ParsedScript::P2sh { .. }) {
            self.script_known = true;
            self.key_counts = Some((1, 1));
            self.redeem_script = Some(p2wpkh_script(key_hash));
        }
    }

    /// Notes the redeem or witness script that `items` open the script with.
    fn note_opened(&mut self, script: &[u8], items: &[Vec<u8>]) {
        self.script_known = true;
        self.key_counts = revealed_key_counts(script, items);
        match &self.parsed {
            ParsedScript::P2wsh { .. } => self.witness_script = Some(script.to_vec()),
            ParsedScript::P2sh { .. } => {
                self.redeem_script = Some(script.to_vec());
                match parse_script(script) {
                    ParsedScript::P2wsh { program } => {
                        self.witness_script = items.iter().find(|it| sha256(it) == program).cloned();
                    }
                    ParsedScript::P2wpkh { key_hash } => self.key_hash = Some(key_hash),
                    _ => {}
                }
            }
            _ => {}
        }
    }

    /// The hash of the key of a P2PK script, in the encoding the script has:
    /// the hash its P2PKH, P2WPKH and P2SH-P2WPKH scripts commit to (rule G3).
    pub(super) fn p2pk_key_hash(&self) -> Option<[u8; 20]> {
        match &self.parsed {
            ParsedScript::P2pk { key } if parse_key(key).is_some() => Some(hash160(key)),
            _ => None,
        }
    }
}

/// `(keys_required, keys_total)` of a redeem or witness script that a spend revealed.
fn revealed_key_counts(script: &[u8], items: &[Vec<u8>]) -> Option<(u8, u8)> {
    match parse_script(script) {
        ParsedScript::P2wsh { program } => {
            // P2SH-P2WSH: the witness script is one level further down
            let inner = items.iter().find(|it| sha256(it) == program)?;
            parse_script(inner).key_counts()
        }
        parsed => parsed.key_counts(),
    }
}
