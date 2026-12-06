//! `spec/report.schema.json` names the same codes as the code. Validating
//! reports against it is done by `tools/check_reports.py`.

use pq_exposure::taxonomy::{Flag, PlanCode, Reason};
use serde_json::Value;
use std::path::PathBuf;

fn schema() -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("spec/report.schema.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn listed(name: &str) -> Vec<String> {
    let schema = schema();
    let list = schema["$defs"][name]["enum"].as_array().unwrap_or_else(|| panic!("no enum {name}"));
    list.iter().map(|v| v.as_str().unwrap().to_string()).collect()
}

fn names<T: std::fmt::Display>(all: &[T]) -> Vec<String> {
    all.iter().map(ToString::to_string).collect()
}

#[test]
fn the_schema_knows_every_code_in_spec_order() {
    assert_eq!(listed("reason"), names(Reason::ALL));
    assert_eq!(listed("flag"), names(Flag::ALL));
    assert_eq!(listed("plan_code"), names(PlanCode::ALL));
    let declared: Vec<String> =
        Reason::ALL.iter().filter(|r| r.class().as_str() == "at_rest_declared").map(ToString::to_string).collect();
    assert_eq!(listed("declared_code"), declared);
    let history: Vec<String> =
        Reason::ALL.iter().filter(|r| r.class().as_str() == "at_rest_by_history").map(ToString::to_string).collect();
    assert_eq!(listed("history_reason"), history);
}

#[test]
fn the_schema_is_for_this_spec_version() {
    assert_eq!(schema()["properties"]["spec_version"]["const"], pq_exposure::SPEC_VERSION);
    assert_eq!(schema()["properties"]["scenario_set"]["const"], pq_exposure::SCENARIO_SET);
}
