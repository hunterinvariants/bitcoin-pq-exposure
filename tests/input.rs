//! Address and script-line parsing.

mod common;

use common::{spk, Vectors};
use pq_exposure::input::{parse_item, parse_lines};

#[test]
fn every_vector_address_parses_to_its_script() {
    let vectors = Vectors::load();
    let mut parsed = 0;
    for v in vectors.all() {
        let Some(address) = v["address"].as_str() else {
            continue;
        };
        assert_eq!(parse_item(address).unwrap(), spk(v), "{}", common::id(v));
        parsed += 1;
    }
    assert!(parsed > 0);
}

#[test]
fn lines_skip_blanks_and_comments() {
    let vectors = Vectors::load();
    let address = vectors.get("tv05")["address"].as_str().unwrap();
    let script = hex::encode(spk(vectors.get("tv03")));
    let text = format!("\n# a note\n{address}\n\nscript:{script}\n");
    let got = parse_lines(&text).unwrap();
    assert_eq!(
        got,
        vec![spk(vectors.get("tv05")), spk(vectors.get("tv03"))]
    );
}

#[test]
fn a_bad_line_names_its_number() {
    let err = parse_lines("# ok\n\nscript:abc\n").unwrap_err();
    assert_eq!(err.to_string(), "line 3: script hex has an odd length");
}

#[test]
fn rejects_a_testnet_address() {
    let err = parse_item("tb1qw508d6qejxtdg4y5r3zarvary0c5xw7kxpjzsx").unwrap_err();
    assert_eq!(
        err.to_string(),
        "tb1qw508d6qejxtdg4y5r3zarvary0c5xw7kxpjzsx: not a mainnet address"
    );
}

#[test]
fn rejects_a_bad_checksum() {
    // The last character of a real address, changed.
    let err = parse_item("1dice8EMZmqKvrGE4Qc9bUFf9PX3xaYDq").unwrap_err();
    assert!(
        err.to_string()
            .starts_with("1dice8EMZmqKvrGE4Qc9bUFf9PX3xaYDq: not a valid address"),
        "{err}"
    );
}

#[test]
fn rejects_an_empty_script() {
    let err = parse_item("script:").unwrap_err();
    assert_eq!(err.to_string(), "script hex is empty");
}

#[test]
fn rejects_odd_length_script_hex() {
    let err = parse_item("script:abc").unwrap_err();
    assert_eq!(err.to_string(), "script hex has an odd length");
}
