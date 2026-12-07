//! The closing sections: the meaning of each code in the report, and what
//! the scan cannot see.

use super::meaning::{flag_meaning, plan_code_meaning, reason_meaning};
use crate::scan::Report;
use crate::taxonomy::{Flag, PlanCode, Reason};
use std::collections::BTreeSet;
use std::fmt::Write;

pub(super) fn write_codes(out: &mut String, report: &Report) -> std::fmt::Result {
    let reasons: BTreeSet<Reason> = report.key_groups.iter().flat_map(|g| g.exposure.reasons.iter().copied()).collect();
    let flags: BTreeSet<Flag> = report.key_groups.iter().flat_map(|g| g.flags.iter().copied()).collect();
    let plan_codes: BTreeSet<PlanCode> =
        report.key_groups.iter().filter_map(|g| g.plan.as_ref()).flat_map(|p| p.codes.iter().copied()).collect();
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
    for c in plan_codes {
        writeln!(out, "- `{c}`: {}", plan_code_meaning(c))?;
    }
    writeln!(out)
}

pub(super) fn write_limits(out: &mut String) -> std::fmt::Result {
    writeln!(out, "## What this scan cannot see\n")?;
    writeln!(
        out,
        "- `spend_only` means that no reveal was found at this detection level. It is not proof that \
         nobody knows the key.\n\
         - At detection level 1 a key is found on chain only where it was shown by a script of the scan \
         set or its sibling scripts.\n\
         - Coins of a key outside the scan set are found only on the P2PKH, P2WPKH and P2SH-P2WPKH \
         scripts of its key hash, or of the key of a P2PK script.\n\
         - Unconfirmed transactions were not read. A key shown by one is not reported, and an output it \
         spends is missing.\n\
         - Keys given away off chain are known only if they were declared.\n\
         - `unknown` is never a sign that an output is safe."
    )
}
