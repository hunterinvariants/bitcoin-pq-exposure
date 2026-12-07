//! The plan: totals per action, the sweeps in their order, and what the
//! plan leaves to the reader.

use super::format::{btc, count, grouped};
use crate::plan::Action;
use crate::scan::{KeyGroup, Report};
use std::fmt::Write;

pub(super) fn write_plan(out: &mut String, report: &Report) -> std::fmt::Result {
    let (Some(registry), Some(parameters)) = (&report.registry_version, &report.parameters) else {
        return Ok(());
    };
    writeln!(out, "## Plan\n")?;
    writeln!(
        out,
        "Registry `{registry}`, feerate {} sat/vB. Sizes and fees are upper bounds: every signature is \
         counted at the largest size a standard signature can have.\n",
        parameters.feerate_sat_vb
    )?;
    if report.summary.by_action.is_empty() {
        return writeln!(out, "There is nothing to plan.\n");
    }
    write_action_totals(out, report)?;
    write_sweeps(out, report)?;
    write_empty_exposed(out, report)?;
    write_left_out(out, report)?;
    writeln!(out)
}

fn write_action_totals(out: &mut String, report: &Report) -> std::fmt::Result {
    writeln!(out, "| Action | Key groups | Unspent outputs | Value | Transactions | Size | Fees |")?;
    writeln!(out, "|---|--:|--:|--:|--:|--:|--:|")?;
    for (action, t) in &report.summary.by_action {
        let dash = || "-".to_string();
        writeln!(
            out,
            "| `{}` | {} | {} | {} | {} | {} | {} |",
            action.as_str(),
            t.key_groups,
            t.utxos,
            btc(t.value_sat),
            t.transactions.map_or_else(dash, |n| grouped(n as u64)),
            t.est_vbytes.map_or_else(dash, |n| format!("{} vB", grouped(n))),
            t.fee_sat.map_or_else(dash, |n| format!("{} sat", grouped(n))),
        )?;
    }
    writeln!(out)
}

/// The sweeps by rank, with the cost at their target, and what a sweep does
/// not do.
fn write_sweeps(out: &mut String, report: &Report) -> std::fmt::Result {
    let mut sweeps: Vec<&KeyGroup> =
        report.key_groups.iter().filter(|g| g.plan.as_ref().is_some_and(|p| p.action == Action::Sweep)).collect();
    if sweeps.is_empty() {
        return Ok(());
    }
    sweeps.sort_by_key(|g| g.plan.as_ref().and_then(|p| p.rank));
    writeln!(out, "### Sweep, in this order\n")?;
    writeln!(out, "| Rank | Key group | Class | Value | To | Transactions | Size | Fee |")?;
    writeln!(out, "|--:|---|---|--:|---|--:|--:|--:|")?;
    for g in &sweeps {
        let entry = g.plan.as_ref().expect("filtered on the plan");
        let target = entry.target.as_deref().unwrap_or("-");
        let chosen = g.options.iter().find(|o| o.target == target);
        let cost = chosen.and_then(|o| Some((o.transactions?, o.est_vbytes?, o.fee_sat?)));
        let (transactions, size, fee) = match cost {
            Some((t, v, f)) => (grouped(t as u64), format!("{} vB", grouped(v)), format!("{} sat", grouped(f))),
            None => ("-".to_string(), "unknown".to_string(), "unknown".to_string()),
        };
        writeln!(
            out,
            "| {} | `{}` | `{}` | {} | `{target}` | {transactions} | {size} | {fee} |",
            entry.rank.unwrap_or_default(),
            g.id,
            g.exposure.class.as_str(),
            btc(g.value_sat),
        )?;
    }
    writeln!(out)?;
    writeln!(
        out,
        "- Each key group moves in its own transactions, to keys that were never used. Moving several \
         groups in one transaction would save fees and link them on chain; this plan does not do it.\n\
         - The standard targets protect coins at rest against `long_exposure` only. A sweep shows the old \
         key while it waits for confirmation, and coins moved now have to move again once a target that \
         protects against `short_exposure` is active."
    )
}

/// Coins of the groups' keys outside the scan set (`OUTSIDE_SCAN_SET`).
fn write_left_out(out: &mut String, report: &Report) -> std::fmt::Result {
    let outside: Vec<u64> =
        report.key_groups.iter().filter_map(|g| g.outside_scan_set.as_ref()).map(|o| o.value_sat).collect();
    if outside.is_empty() {
        return Ok(());
    }
    writeln!(
        out,
        "- The keys of {} also hold {} on scripts outside the scan set (`OUTSIDE_SCAN_SET`). This plan \
         leaves those coins out. Scan their scripts too to move them with the rest of their groups.",
        count(outside.len(), "key group"),
        btc(outside.iter().sum()),
    )
}

/// Keys exposed at rest whose groups hold nothing now.
fn write_empty_exposed(out: &mut String, report: &Report) -> std::fmt::Result {
    let empty_exposed = report
        .key_groups
        .iter()
        .filter(|g| g.exposure.class.is_at_rest() && g.plan.as_ref().is_some_and(|p| p.action == Action::None))
        .count();
    if empty_exposed == 0 {
        return Ok(());
    }
    writeln!(
        out,
        "- {} exposed at rest {} nothing now. Coins sent to {} scripts later are exposed as soon as they arrive.",
        count(empty_exposed, "key group"),
        if empty_exposed == 1 { "holds" } else { "hold" },
        if empty_exposed == 1 { "its" } else { "their" },
    )
}
