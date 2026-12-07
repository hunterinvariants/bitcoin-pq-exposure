//! The report in a form for people to read.
//!
//! The JSON report is the result. [`markdown`] writes the same content as
//! Markdown: the totals first, the plan where there is one, then every key
//! group by class with the transactions that prove each finding, the meaning
//! of each code, and what the scan cannot see. Coins of a group's keys
//! outside the scan set are shown apart from the group's own. It leaves out
//! only outpoints beyond the first [`OUTPOINTS_SHOWN`] of a key group, in
//! the scan set and outside it.
//!
//! Each section is written by its own module; `format` and `meaning` hold
//! the wording they share.

mod codes;
mod format;
mod groups;
mod meaning;
mod overview;
mod plan;

pub use format::btc;

use crate::scan::Report;
use crate::taxonomy::ExposureClass;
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

    overview::write_summary(out, report)?;
    overview::write_accounts(out, report)?;
    overview::write_declarations(out, report)?;
    plan::write_plan(out, report)?;
    groups::write_groups(out, report)?;
    codes::write_codes(out, report)?;
    codes::write_limits(out)
}
