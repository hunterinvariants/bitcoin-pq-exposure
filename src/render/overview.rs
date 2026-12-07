//! The opening sections: the totals per class, the accounts and the
//! declarations.

use super::format::{btc, capitalized, count, note, percent, script_label};
use super::meaning::class_meaning;
use super::CLASSES;
use crate::scan::{DeclarationEcho, Report};
use std::fmt::Write;

pub(super) fn write_summary(out: &mut String, report: &Report) -> std::fmt::Result {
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
    )?;
    write_outside(out, report)
}

/// What the keys hold on scripts outside the scan set.
fn write_outside(out: &mut String, report: &Report) -> std::fmt::Result {
    let outside = &report.summary.outside_scan_set;
    if outside.is_empty() {
        return Ok(());
    }
    let groups: usize = outside.values().map(|t| t.key_groups).sum();
    let utxos: usize = outside.values().map(|t| t.utxos).sum();
    let value: u64 = outside.values().map(|t| t.value_sat).sum();
    let at_rest: u64 = outside.iter().filter(|(class, _)| class.is_at_rest()).map(|(_, t)| t.value_sat).sum();
    writeln!(
        out,
        "**Outside the scan set:** the keys of {} also hold {} in {} on other scripts, {} of it \
         exposed at rest. These scripts are not in the scan set, so their coins are in none of the totals \
         above and in no plan. The key groups below list them.\n",
        count(groups, "key group"),
        btc(value),
        count(utxos, "unspent output"),
        btc(at_rest)
    )
}

pub(super) fn write_accounts(out: &mut String, report: &Report) -> std::fmt::Result {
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

pub(super) fn write_declarations(out: &mut String, report: &Report) -> std::fmt::Result {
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
