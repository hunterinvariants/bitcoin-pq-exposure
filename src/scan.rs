//! The level 1 scan: scripts in, key groups with exposure out.

use crate::reveal::{keys_shown, opening, Opening};
use crate::script::{key_scripts, parse_script, sha256, sibling_scripts, ParsedScript};
use crate::source::{AsOf, ChainSource, OutputRef, ScriptHistory, SourceError, Spend};
use crate::taxonomy::{class_of, scenarios, ExposureClass, Flag, Reason, Scenarios};
use bitcoin::secp256k1::PublicKey;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

pub const SPEC_VERSION: &str = "0.1.0";
pub const SCENARIO_SET: &str = "2026-12";
/// This crate implements detection level 1 (spec section 7).
pub const DETECTION_LEVEL: u8 = 1;

/// A user statement about exposure that cannot be seen on chain (section 5.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declaration {
    /// One of the `at_rest_declared` codes.
    pub code: Reason,
    /// The scriptPubKey it applies to. `None` applies it to the whole scan
    /// set, as for an xpub that all scanned scripts derive from.
    pub script: Option<Vec<u8>>,
    /// Required for `DECLARED_OTHER`.
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ScanRequest {
    pub scripts: Vec<Vec<u8>>,
    pub declarations: Vec<Declaration>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScanError {
    Source(SourceError),
    Declaration(String),
}

impl fmt::Display for ScanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Source(e) => write!(f, "{e}"),
            Self::Declaration(e) => write!(f, "invalid declaration: {e}"),
        }
    }
}

impl std::error::Error for ScanError {}

impl From<SourceError> for ScanError {
    fn from(e: SourceError) -> Self {
        Self::Source(e)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceKind {
    Input,
    Output,
}

/// Where a key or script was revealed (section 5.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Evidence {
    pub reason: Reason,
    pub kind: EvidenceKind,
    pub txid: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vin: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vout: Option<u32>,
    pub height: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sibling_script: Option<String>,
}

impl Evidence {
    fn order(&self) -> (u32, &str, Option<u32>, Option<u32>) {
        (self.height, &self.txid, self.vin, self.vout)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Exposure {
    pub class: ExposureClass,
    pub reasons: Vec<Reason>,
    pub evidence: Vec<Evidence>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exposed_since_height: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Attributes {
    pub keys_required: u8,
    pub keys_total: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KeyGroup {
    pub id: String,
    pub scripts: Vec<String>,
    pub utxos: usize,
    pub value_sat: u64,
    pub exposure: Exposure,
    pub flags: Vec<Flag>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attributes: Option<Attributes>,
    pub scenarios: Scenarios,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OutputEntry {
    pub outpoint: String,
    pub value_sat: u64,
    pub script_pubkey: String,
    pub script_type: &'static str,
    pub key_group: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Backend {
    pub kind: &'static str,
    pub detection_level: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DeclarationEcho {
    pub code: Reason,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub script: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ClassTotals {
    pub key_groups: usize,
    pub utxos: usize,
    pub value_sat: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Summary {
    pub by_class: BTreeMap<ExposureClass, ClassTotals>,
}

/// The exposure part of the report (section 11). Migration options and the
/// plan are not produced by this crate yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Report {
    pub spec_version: &'static str,
    pub scenario_set: &'static str,
    pub as_of: AsOf,
    pub backend: Backend,
    pub declarations: Vec<DeclarationEcho>,
    pub outputs: Vec<OutputEntry>,
    pub key_groups: Vec<KeyGroup>,
    pub summary: Summary,
}

/// One script of the scan set while it is being classified.
struct Entry {
    spk: Vec<u8>,
    parsed: ParsedScript,
    history: ScriptHistory,
    declared: BTreeSet<Reason>,
    /// History reasons, with one piece of evidence each: the earliest found.
    evidence: BTreeMap<Reason, Evidence>,
    /// For P2SH and P2WSH: the contents are known.
    script_known: bool,
    key_counts: Option<(u8, u8)>,
}

impl Entry {
    fn add_evidence(&mut self, evidence: Evidence) {
        match self.evidence.get(&evidence.reason) {
            Some(current) if current.order() <= evidence.order() => {}
            _ => {
                self.evidence.insert(evidence.reason, evidence);
            }
        }
    }

    /// Declarations are about keys. They do not apply to outputs without one.
    fn takes_declarations(&self) -> bool {
        self.parsed.is_hashed() || self.parsed.type_reason().is_some_and(|r| r.class() == ExposureClass::AtRestByType)
    }
}

struct UnionFind(Vec<usize>);

impl UnionFind {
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

/// Where a set of keys was seen.
enum Seen<'a> {
    /// In an input that spent `origin`.
    Input(&'a Spend),
    /// In the clear in an output with scriptPubKey `origin`.
    Output(&'a OutputRef),
    /// Only in the scan set itself: `origin` has never appeared on chain.
    /// This links scripts into a group and reveals nothing.
    ScanSetOnly,
}

fn input_evidence(reason: Reason, spend: &Spend, sibling: Option<&[u8]>) -> Evidence {
    Evidence {
        reason,
        kind: EvidenceKind::Input,
        txid: spend.txid.clone(),
        vin: Some(spend.vin),
        vout: None,
        height: spend.height,
        sibling_script: sibling.map(hex::encode),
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

fn validate(declarations: &[Declaration], index: &BTreeMap<Vec<u8>, usize>) -> Result<(), ScanError> {
    for d in declarations {
        if d.code.class() != ExposureClass::AtRestDeclared {
            return Err(ScanError::Declaration(format!("{} is not a declared code", d.code)));
        }
        if d.code == Reason::DeclaredOther && d.note.as_deref().is_none_or(|n| n.trim().is_empty()) {
            return Err(ScanError::Declaration("DECLARED_OTHER requires a note".into()));
        }
        if let Some(script) = &d.script {
            if !index.contains_key(script) {
                return Err(ScanError::Declaration(format!("script {} is not in the scan set", hex::encode(script))));
            }
        }
    }
    Ok(())
}

/// Classifies the scan set against the chain state of `source`.
///
/// The result is deterministic: it does not depend on the order of the
/// request's scripts or declarations.
pub fn scan(request: &ScanRequest, source: &dyn ChainSource) -> Result<Report, ScanError> {
    let as_of = source.as_of().clone();
    let scripts: BTreeSet<Vec<u8>> = request.scripts.iter().cloned().collect();
    let index: BTreeMap<Vec<u8>, usize> = scripts.iter().cloned().enumerate().map(|(i, s)| (s, i)).collect();
    validate(&request.declarations, &index)?;

    // Never trust a source to respect the as-of block.
    let fetch = |spk: &[u8]| -> Result<ScriptHistory, ScanError> {
        let mut h = source.history(spk)?;
        h.spends.retain(|s| s.height <= as_of.height);
        h.utxos.retain(|u| u.height <= as_of.height);
        h.utxos.sort();
        h.utxos.dedup();
        if h.first_output.as_ref().is_some_and(|o| o.height > as_of.height) {
            h.first_output = None;
        }
        if h.first_output.is_none() {
            // an unspent output is an output, whatever the source left out
            let earliest = h.utxos.iter().min_by_key(|u| (u.height, &u.txid, u.vout));
            h.first_output = earliest.map(|u| OutputRef { txid: u.txid.clone(), vout: u.vout, height: u.height });
        }
        Ok(h)
    };
    // Has the script appeared in an output at or before the as-of block?
    let on_chain = |h: &ScriptHistory| h.first_output.is_some() || !h.spends.is_empty();

    let mut entries = Vec::with_capacity(scripts.len());
    for spk in &scripts {
        let parsed = parse_script(spk);
        entries.push(Entry {
            history: fetch(spk)?,
            declared: BTreeSet::new(),
            evidence: BTreeMap::new(),
            script_known: false,
            key_counts: parsed.key_counts(),
            spk: spk.clone(),
            parsed,
        });
    }
    let mut groups = UnionFind((0..entries.len()).collect());

    // Spends of the script itself (SPENT_SAME_SCRIPT).
    for entry in entries.iter_mut() {
        for spend in entry.history.spends.clone() {
            let Some(opened) = opening(&entry.parsed, &spend.items) else { continue };
            entry.add_evidence(input_evidence(Reason::SpentSameScript, &spend, None));
            if let Opening::Script(script) = opened {
                entry.script_known = true;
                entry.key_counts = revealed_key_counts(&script, &spend.items);
            }
        }
    }

    // Rule G2 and level 1 duty 3: sibling scripts of every key hash, whether
    // or not they are in the scan set.
    let mut sibling_histories: BTreeMap<Vec<u8>, ScriptHistory> = BTreeMap::new();
    for i in 0..entries.len() {
        let Some(key_hash) = entries[i].parsed.key_hash() else { continue };
        for sibling in sibling_scripts(&key_hash) {
            if sibling == entries[i].spk {
                continue;
            }
            match index.get(&sibling) {
                Some(&j) => {
                    groups.union(i, j);
                    if matches!(entries[j].parsed, ParsedScript::P2sh { .. }) {
                        // derived as P2SH-P2WPKH of this key hash, so its contents are known
                        entries[j].script_known = true;
                        entries[j].key_counts = Some((1, 1));
                    }
                }
                None => {
                    if !sibling_histories.contains_key(&sibling) {
                        sibling_histories.insert(sibling.clone(), fetch(&sibling)?);
                    }
                }
            }
        }
    }

    // Every place a key was seen, with the script it was seen under.
    let histories: Vec<(Vec<u8>, ScriptHistory)> = entries
        .iter()
        .map(|e| (e.spk.clone(), e.history.clone()))
        .chain(sibling_histories)
        .collect();
    let mut sightings: Vec<(&[u8], Seen, Vec<PublicKey>)> = Vec::new();
    for (origin, history) in &histories {
        let origin = origin.as_slice();
        for spend in &history.spends {
            sightings.push((origin, Seen::Input(spend), keys_shown(&spend.items)));
        }
        let own_keys = parse_script(origin).own_keys();
        if !own_keys.is_empty() {
            let seen = history.first_output.as_ref().map_or(Seen::ScanSetOnly, Seen::Output);
            sightings.push((origin, seen, own_keys));
        }
    }

    // Rule G3: expand every learned key into the scripts it can lock.
    for (origin, seen, keys) in &sightings {
        let origin_parsed = parse_script(origin);
        for key in keys {
            let candidates = key_scripts(key);
            let members: Vec<usize> = candidates.all().filter_map(|s| index.get(s).copied()).collect();
            for pair in members.windows(2) {
                groups.union(pair[0], pair[1]);
            }
            for &m in &members {
                if entries[m].spk == **origin || !entries[m].parsed.is_hashed() {
                    continue;
                }
                let evidence = match seen {
                    Seen::ScanSetOnly => continue,
                    Seen::Output(output) => Evidence {
                        reason: Reason::KeySeenElsewhere,
                        kind: EvidenceKind::Output,
                        txid: output.txid.clone(),
                        vin: None,
                        vout: Some(output.vout),
                        height: output.height,
                        sibling_script: None,
                    },
                    Seen::Input(spend) => {
                        // A sibling spend must really open the sibling script; otherwise the
                        // key was merely seen in some input.
                        let is_sibling = candidates.are_siblings(origin, &entries[m].spk)
                            && opening(&origin_parsed, &spend.items).is_some();
                        if is_sibling {
                            input_evidence(Reason::SpentSiblingScript, spend, Some(origin))
                        } else {
                            input_evidence(Reason::KeySeenElsewhere, spend, None)
                        }
                    }
                };
                entries[m].add_evidence(evidence);
            }
        }
    }

    for d in &request.declarations {
        for entry in entries.iter_mut() {
            if d.script.as_ref().is_none_or(|s| *s == entry.spk) && entry.takes_declarations() {
                entry.declared.insert(d.code);
            }
        }
    }

    // Assemble the groups.
    let mut members: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in 0..entries.len() {
        members.entry(groups.find(i)).or_default().push(i);
    }
    let mut key_groups = Vec::new();
    let mut outputs = Vec::new();
    for all in members.values() {
        // Rule C6: a key in the clear in a script is public only once that
        // script has appeared on chain. If nothing of the group ever has, the
        // scripts are classified as they stand.
        let funded: Vec<usize> = all.iter().copied().filter(|&i| on_chain(&entries[i].history)).collect();
        let typed = if funded.is_empty() { all } else { &funded };

        let mut reasons: BTreeSet<Reason> = typed.iter().filter_map(|&i| entries[i].parsed.type_reason()).collect();
        for &i in all {
            reasons.extend(entries[i].evidence.keys().copied());
            reasons.extend(entries[i].declared.iter().copied());
        }
        let at_rest = reasons.iter().any(|r| r.class().is_at_rest());
        if !at_rest && all.iter().any(|&i| entries[i].parsed.is_hashed()) {
            reasons.insert(Reason::HashedNeverShown); // rule C2
        }
        let class = class_of(&reasons).expect("a script has a type reason or is hashed");

        let mut evidence: Vec<Evidence> = all.iter().flat_map(|&i| entries[i].evidence.values().cloned()).collect();
        evidence.sort_by(|a, b| (a.reason, a.order()).cmp(&(b.reason, b.order())));
        evidence.dedup();

        let utxos: usize = all.iter().map(|&i| entries[i].history.utxos.len()).sum();
        let mut flags = Vec::new();
        if utxos >= 2 {
            flags.push(Flag::MultiUtxo);
        }
        let unopened = |i: &usize| {
            matches!(entries[*i].parsed, ParsedScript::P2sh { .. } | ParsedScript::P2wsh { .. }) && !entries[*i].script_known
        };
        if all.iter().any(unopened) {
            flags.push(Flag::ScriptUnknown);
        }

        // only stated when every script of the group agrees
        let counts: BTreeSet<Option<(u8, u8)>> = all.iter().map(|&i| entries[i].key_counts).collect();
        let attributes = match (counts.len(), counts.into_iter().next().flatten()) {
            (1, Some((keys_required, keys_total))) => Some(Attributes { keys_required, keys_total }),
            _ => None,
        };

        let id = format!("kg_{}", &hex::encode(sha256(&entries[all[0]].spk))[..16]);
        for &i in all {
            for u in &entries[i].history.utxos {
                outputs.push(OutputEntry {
                    outpoint: format!("{}:{}", u.txid, u.vout),
                    value_sat: u.value_sat,
                    script_pubkey: hex::encode(&entries[i].spk),
                    script_type: entries[i].parsed.type_name(),
                    key_group: id.clone(),
                });
            }
        }
        key_groups.push(KeyGroup {
            id,
            scripts: all.iter().map(|&i| hex::encode(&entries[i].spk)).collect(),
            utxos,
            value_sat: all.iter().flat_map(|&i| &entries[i].history.utxos).map(|u| u.value_sat).sum(),
            exposure: Exposure {
                class,
                reasons: reasons.into_iter().collect(),
                exposed_since_height: evidence.iter().map(|e| e.height).min(),
                evidence,
            },
            flags,
            attributes,
            scenarios: scenarios(class),
        });
    }
    key_groups.sort_by(|a, b| a.id.cmp(&b.id));
    outputs.sort_by(|a, b| a.outpoint.cmp(&b.outpoint));

    let mut by_class: BTreeMap<ExposureClass, ClassTotals> = BTreeMap::new();
    for g in &key_groups {
        let totals = by_class.entry(g.exposure.class).or_default();
        totals.key_groups += 1;
        totals.utxos += g.utxos;
        totals.value_sat += g.value_sat;
    }

    let mut declarations: Vec<DeclarationEcho> = request
        .declarations
        .iter()
        .map(|d| DeclarationEcho { code: d.code, script: d.script.as_deref().map(hex::encode), note: d.note.clone() })
        .collect();
    declarations.sort_by(|a, b| (a.code, &a.script, &a.note).cmp(&(b.code, &b.script, &b.note)));
    declarations.dedup();

    Ok(Report {
        spec_version: SPEC_VERSION,
        scenario_set: SCENARIO_SET,
        as_of,
        backend: Backend { kind: source.kind(), detection_level: DETECTION_LEVEL },
        declarations,
        outputs,
        key_groups,
        summary: Summary { by_class },
    })
}
