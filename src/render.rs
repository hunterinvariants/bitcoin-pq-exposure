//! The report in a form for people to read.
//!
//! The JSON report is the result. [`markdown`] writes the same content as
//! Markdown: the totals first, then every key group by class with the
//! transactions that prove each finding, the meaning of each code, and what
//! the scan cannot see. It leaves out only outpoints beyond the first
//! [`OUTPOINTS_SHOWN`] of a key group.

use crate::scan::{DeclarationEcho, Evidence, EvidenceKind, KeyGroup, OutputEntry, Report};
use crate::script::parse_script;
use crate::taxonomy::{ExposureClass, Flag, Outcome, Reason};
use bitcoin::{Address, Network, Script};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

/// Unspent outputs listed for one key group. The JSON report lists all.
pub const OUTPOINTS_SHOWN: usize = 10;

const CLASSES: [ExposureClass; 6] = [
    ExposureClass::AtRestByType,
    ExposureClass::AtRestByHistory,
    ExposureClass::AtRestDeclared,
    ExposureClass::SpendOnly,
    ExposureClass::NotApplicable,
    ExposureClass::Unknown,
];

/// The report as Markdown.
pub fn markdown(report: &Report) -> String {
    let mut out = String::new();
    // Writing to a String cannot fail.
    let _ = write_report(&mut out, report);
    out
}

fn write_report(out: &mut String, report: &Report) -> std::fmt::Result {
    writeln!(out, "# Exposure report\n")?;
    writeln!(
        out,
        "Chain state at block {} (`{}`), read through the `{}` backend at detection level {}. \
         Specification {}, scenario set {}.\n",
        report.as_of.height,
        report.as_of.block_hash,
        report.backend.kind,
        report.backend.detection_level,
        report.spec_version,
        report.scenario_set
    )?;

    write_summary(out, report)?;
    write_accounts(out, report)?;
    write_declarations(out, report)?;
    write_groups(out, report)?;
    write_codes(out, report)?;
    write_limits(out)
}

fn write_summary(out: &mut String, report: &Report) -> std::fmt::Result {
    writeln!(out, "## Summary\n")?;
    if report.key_groups.is_empty() {
        return writeln!(out, "Nothing in the scan set has appeared on chain at this block.\n");
    }
    writeln!(out, "| Class | Meaning | Key groups | Unspent outputs | Value |")?;
    writeln!(out, "|---|---|--:|--:|--:|")?;
    let (mut groups, mut utxos, mut value) = (0, 0, 0u64);
    let (mut at_rest_utxos, mut at_rest_value) = (0, 0u64);
    for class in CLASSES {
        let Some(totals) = report.summary.by_class.get(&class) else { continue };
        writeln!(
            out,
            "| `{}` | {} | {} | {} | {} |",
            class.as_str(),
            capitalized(class_meaning(class)),
            totals.key_groups,
            totals.utxos,
            btc(totals.value_sat)
        )?;
        groups += totals.key_groups;
        utxos += totals.utxos;
        value += totals.value_sat;
        if class.is_at_rest() {
            at_rest_utxos += totals.utxos;
            at_rest_value += totals.value_sat;
        }
    }
    writeln!(out, "| **Total** | | **{groups}** | **{utxos}** | **{}** |\n", btc(value))?;
    write!(out, "**Exposed at rest:** {} in {}", btc(at_rest_value), count(at_rest_utxos, "unspent output"))?;
    if value > 0 {
        write!(out, ", {} of the value scanned", percent(at_rest_value, value))?;
    }
    writeln!(
        out,
        ". The keys of these outputs are already known, so an attacker who can derive a private \
         key from its public key does not have to wait for a spend.\n"
    )
}

fn write_accounts(out: &mut String, report: &Report) -> std::fmt::Result {
    if report.accounts.is_empty() {
        return Ok(());
    }
    writeln!(out, "## Accounts\n")?;
    writeln!(out, "| Account | Scripts used | Scripts looked up | Gap limit |")?;
    writeln!(out, "|---|--:|--:|--:|")?;
    for a in &report.accounts {
        let checked = a.scripts_checked.map_or("-".to_string(), |n| n.to_string());
        let gap = a.gap_limit.map_or("-".to_string(), |n| n.to_string());
        writeln!(out, "| `{}` | {} | {checked} | {gap} |", a.id, a.scripts)?;
    }
    writeln!(out)
}

fn write_declarations(out: &mut String, report: &Report) -> std::fmt::Result {
    if report.declarations.is_empty() {
        return Ok(());
    }
    writeln!(out, "## Declarations\n")?;
    for d in &report.declarations {
        writeln!(out, "- `{}` {}{}", d.code, declaration_target(d), note(d.note.as_deref()))?;
    }
    writeln!(out)
}

fn declaration_target(d: &DeclarationEcho) -> String {
    match (&d.script, &d.account) {
        (Some(script), _) => format!("for {}", script_label(script)),
        (None, Some(account)) => format!("for account `{account}`"),
        (None, None) => "for everything scanned".to_string(),
    }
}

fn note(text: Option<&str>) -> String {
    match text {
        // A note is free text. It stays on one line and cannot open code spans.
        Some(text) => {
            let clean: String = text.chars().map(|c| if c.is_control() || c == '`' { ' ' } else { c }).collect();
            format!(": \"{}\"", clean.trim())
        }
        None => String::new(),
    }
}

fn write_groups(out: &mut String, report: &Report) -> std::fmt::Result {
    if report.key_groups.is_empty() {
        return Ok(());
    }
    let mut outputs: BTreeMap<&str, Vec<&OutputEntry>> = BTreeMap::new();
    for o in &report.outputs {
        outputs.entry(o.key_group.as_str()).or_default().push(o);
    }
    writeln!(out, "## Key groups\n")?;
    writeln!(
        out,
        "All scripts of one key are one key group: a reveal of the key exposes every output in it. \
         Within each class the groups are ordered by value.\n"
    )?;
    for class in CLASSES {
        let mut groups: Vec<&KeyGroup> = report.key_groups.iter().filter(|g| g.exposure.class == class).collect();
        if groups.is_empty() {
            continue;
        }
        groups.sort_by(|a, b| b.value_sat.cmp(&a.value_sat).then_with(|| a.id.cmp(&b.id)));
        let value: u64 = groups.iter().map(|g| g.value_sat).sum();
        writeln!(out, "### `{}`: {}\n", class.as_str(), class_meaning(class))?;
        let scenarios = groups[0].scenarios;
        writeln!(
            out,
            "{}, {}. Long-exposure attack: {}. Short-exposure attack: {}.\n",
            count(groups.len(), "key group"),
            btc(value),
            outcome(scenarios.long_exposure),
            outcome(scenarios.short_exposure)
        )?;
        for (n, g) in groups.iter().enumerate() {
            write_group(out, n + 1, g, outputs.get(g.id.as_str()).map_or(&[][..], |v| v.as_slice()))?;
        }
        writeln!(out)?;
    }
    Ok(())
}

fn write_group(out: &mut String, n: usize, g: &KeyGroup, outputs: &[&OutputEntry]) -> std::fmt::Result {
    let scripts: Vec<String> = g.scripts.iter().map(|s| script_label(s)).collect();
    writeln!(out, "{n}. {}: **{}** in {}", scripts.join(", "), btc(g.value_sat), count(g.utxos, "unspent output"))?;
    let mut about = format!("key group `{}`", g.id);
    for account in &g.accounts {
        let _ = write!(about, ", account `{account}`");
    }
    writeln!(out, "   - {}", capitalized(&about))?;
    let reasons: Vec<String> = g.exposure.reasons.iter().map(|r| format!("`{r}`")).collect();
    writeln!(out, "   - Reasons: {}", reasons.join(", "))?;
    for e in &g.exposure.evidence {
        writeln!(out, "   - Evidence for `{}`: {}", e.reason, evidence(e))?;
    }
    if let Some(height) = g.exposure.exposed_since_height {
        writeln!(out, "   - Exposed since block {height}")?;
    }
    if !g.flags.is_empty() {
        let flags: Vec<String> = g.flags.iter().map(|f| format!("`{f}`")).collect();
        writeln!(out, "   - Flags: {}", flags.join(", "))?;
    }
    // An unspendable script's pushes are not keys, whatever its shape.
    let has_keys = g.exposure.class != ExposureClass::NotApplicable;
    if let Some(a) = g.attributes.filter(|a| a.keys_total > 1 && has_keys) {
        writeln!(out, "   - Keys: {} of {} needed to spend", a.keys_required, a.keys_total)?;
    }
    if !outputs.is_empty() {
        let shown: Vec<String> =
            outputs.iter().take(OUTPOINTS_SHOWN).map(|o| format!("`{}` ({})", o.outpoint, btc(o.value_sat))).collect();
        write!(out, "   - Unspent outputs: {}", shown.join(", "))?;
        if outputs.len() > OUTPOINTS_SHOWN {
            write!(out, ", and {} more in the JSON report", outputs.len() - OUTPOINTS_SHOWN)?;
        }
        writeln!(out)?;
    }
    Ok(())
}

fn evidence(e: &Evidence) -> String {
    let place = match e.kind {
        EvidenceKind::Input => format!("input {} of transaction `{}`", e.vin.unwrap_or_default(), e.txid),
        EvidenceKind::Output => format!("output {} of transaction `{}`", e.vout.unwrap_or_default(), e.txid),
    };
    match &e.sibling_script {
        Some(sibling) => format!("{place} in block {}, which spent {}", e.height, script_label(sibling)),
        None => format!("{place} in block {}", e.height),
    }
}

fn write_codes(out: &mut String, report: &Report) -> std::fmt::Result {
    let reasons: BTreeSet<Reason> = report.key_groups.iter().flat_map(|g| g.exposure.reasons.iter().copied()).collect();
    let flags: BTreeSet<Flag> = report.key_groups.iter().flat_map(|g| g.flags.iter().copied()).collect();
    if reasons.is_empty() && flags.is_empty() {
        return Ok(());
    }
    writeln!(out, "## Codes in this report\n")?;
    for r in reasons {
        writeln!(out, "- `{r}`: {}", reason_meaning(r))?;
    }
    for f in flags {
        writeln!(out, "- `{f}`: {}", flag_meaning(f))?;
    }
    writeln!(out)
}

fn write_limits(out: &mut String) -> std::fmt::Result {
    writeln!(out, "## What this scan cannot see\n")?;
    writeln!(
        out,
        "- `spend_only` means that no reveal was found at this detection level. It is not proof that \
         nobody knows the key.\n\
         - At detection level 1 a key is found on chain only where it was shown by a script of the scan \
         set or its sibling scripts.\n\
         - Unconfirmed transactions were not read. A key shown by one is not reported, and an output it \
         spends is missing.\n\
         - Keys given away off chain are known only if they were declared.\n\
         - `unknown` is never a sign that an output is safe."
    )
}

/// An address where the script has one, otherwise the script type and its bytes.
fn script_label(script_hex: &str) -> String {
    let Ok(bytes) = hex::decode(script_hex) else {
        return format!("`{script_hex}`");
    };
    if let Ok(address) = Address::from_script(Script::from_bytes(&bytes), Network::Bitcoin) {
        return format!("`{address}`");
    }
    let shown = if script_hex.len() > 48 {
        format!("{}…{}", &script_hex[..32], &script_hex[script_hex.len() - 8..])
    } else {
        script_hex.to_string()
    };
    format!("{} script `{shown}`", parse_script(&bytes).type_name())
}

/// A value in BTC with eight decimals and grouped thousands.
pub fn btc(sat: u64) -> String {
    let whole = (sat / 100_000_000).to_string();
    let mut grouped = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(c);
    }
    format!("{grouped}.{:08} BTC", sat % 100_000_000)
}

/// `1 key group`, `2 key groups`.
fn count(n: usize, noun: &str) -> String {
    if n == 1 {
        format!("1 {noun}")
    } else {
        format!("{n} {noun}s")
    }
}

fn percent(part: u64, whole: u64) -> String {
    let tenths = (u128::from(part) * 1000 + u128::from(whole) / 2) / u128::from(whole);
    format!("{}.{} %", tenths / 10, tenths % 10)
}

fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
}

fn class_meaning(class: ExposureClass) -> &'static str {
    match class {
        ExposureClass::AtRestByType => "the key is in the script itself",
        ExposureClass::AtRestByHistory => "the key has appeared on chain",
        ExposureClass::AtRestDeclared => "the key is known off chain, as declared",
        ExposureClass::SpendOnly => "a hash hides the key until it is spent",
        ExposureClass::NotApplicable => "no elliptic-curve key controls the output",
        ExposureClass::Unknown => "the scanner cannot analyse the script",
    }
}

fn outcome(o: Outcome) -> &'static str {
    match o {
        Outcome::Affected => "affected",
        Outcome::AffectedOnSpend => "affected once spent",
        Outcome::NotAffected => "not affected",
        Outcome::Unknown => "unknown",
    }
}

fn reason_meaning(r: Reason) -> &'static str {
    match r {
        Reason::P2pk => "the script is a public key followed by OP_CHECKSIG.",
        Reason::BareMultisig => "the script is a bare multisig with valid keys in it.",
        Reason::P2trOutputKey => "a Taproot output: its output key is in the script.",
        Reason::BareOtherKey => "another bare script with a key under a signature check.",
        Reason::SpentSameScript => {
            "a confirmed input spent an output with this script and showed the key, or the script behind its hash."
        }
        Reason::SpentSiblingScript => "a confirmed input spent another script of the same key hash and showed the key.",
        Reason::KeySeenElsewhere => "the key appears elsewhere on chain, in an output or an input.",
        Reason::MempoolReveal => "an unconfirmed transaction shows the key.",
        Reason::XpubShared => "declared: the xpub or descriptor was given to a third party.",
        Reason::SignedMessage => "declared: the key signed a message that left the holder's hands.",
        Reason::LnChannelAnnounced => "declared: the output funds an announced Lightning channel.",
        Reason::ForkChainSpend => "declared: the key spent coins on a chain that forked from Bitcoin.",
        Reason::BroadcastUnconfirmed => "declared: a transaction showing the key was broadcast and never confirmed.",
        Reason::DeclaredOther => "declared: another disclosure off chain, described in its note.",
        Reason::HashedNeverShown => "a hash hides the key, and no reveal was found.",
        Reason::Unspendable => "the output can never be spent.",
        Reason::NoEcKey => "the output can be spent without an elliptic-curve signature.",
        Reason::UnknownWitnessVersion => "a witness version that has no meaning in consensus yet.",
        Reason::UnparsedScript => "a script the scanner does not understand.",
    }
}

fn flag_meaning(f: Flag) -> &'static str {
    match f {
        Flag::MultiUtxo => "two or more unspent outputs on one key. The first spend shows the key for all of them.",
        Flag::ScriptUnknown => "P2SH or P2WSH whose contents are unknown, so the keys inside are unknown too.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_are_written_in_btc() {
        assert_eq!(btc(0), "0.00000000 BTC");
        assert_eq!(btc(560), "0.00000560 BTC");
        assert_eq!(btc(5_000_000_000), "50.00000000 BTC");
        assert_eq!(btc(123_456_789_012_345), "1,234,567.89012345 BTC");
        assert_eq!(btc(2_100_000_000_000_000), "21,000,000.00000000 BTC");
    }

    #[test]
    fn shares_are_rounded_to_tenths() {
        assert_eq!(percent(1, 3), "33.3 %");
        assert_eq!(percent(2, 3), "66.7 %");
        assert_eq!(percent(5, 5), "100.0 %");
        assert_eq!(percent(u64::MAX, u64::MAX), "100.0 %");
    }

    #[test]
    fn scripts_without_an_address_show_their_type() {
        let p2pk = format!("41{}ac", "04".repeat(65));
        let label = script_label(&p2pk);
        assert!(label.starts_with("p2pk script `41040404"), "{label}");
        assert!(label.contains('…'));
        assert_eq!(script_label("0014751e76e8199196d454941c45d1b3a323f1433bd6"), "`bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4`");
        assert_eq!(script_label("6a"), "op_return script `6a`");
    }

    #[test]
    fn a_note_stays_one_plain_line() {
        assert_eq!(note(Some(" told `bob`\nby mail ")), ": \"told  bob  by mail\"");
        assert_eq!(note(None), "");
    }
}
