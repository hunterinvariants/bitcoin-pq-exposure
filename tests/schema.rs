//! `spec/report.schema.json` and `spec/batch.schema.json` name the same
//! codes as the code. Validating documents against them is done by
//! `tools/check_reports.py`.

use pq_exposure::taxonomy::{Flag, PlanCode, Reason};
use serde_json::Value;
use std::path::PathBuf;

fn read(file: &str) -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("spec").join(file);
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn schema() -> Value {
    read("report.schema.json")
}

fn listed(name: &str) -> Vec<String> {
    listed_in(&schema(), name)
}

fn listed_in(schema: &Value, name: &str) -> Vec<String> {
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

#[cfg(feature = "descriptors")]
#[test]
fn the_batch_schema_knows_every_build_code() {
    use pq_exposure::build::BuildCode;
    let schema = read("batch.schema.json");
    let codes: Vec<String> = BuildCode::ALL.iter().map(|c| c.as_str().to_string()).collect();
    assert_eq!(listed_in(&schema, "build_code"), codes);
    assert_eq!(schema["properties"]["spec_version"]["const"], pq_exposure::SPEC_VERSION);
}
