//! Address and script-line parsing.

mod common;

use common::{spk, Vectors};
use pq_exposure::input::{parse_declaration, parse_item, parse_lines, Declared, Entry, Item};
use pq_exposure::taxonomy::Reason;

#[test]
fn every_vector_address_parses_to_its_script() {
    let vectors = Vectors::load();
    let mut parsed = 0;
    for v in vectors.all() {
        let Some(address) = v["address"].as_str() else {
            continue;
        };
        assert_eq!(parse_item(address).unwrap(), Item::Script(spk(v)), "{}", common::id(v));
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
    let entry = |line, script| Entry { line, item: Item::Script(script), declarations: vec![] };
    assert_eq!(got, vec![entry(3, spk(vectors.get("tv05"))), entry(5, spk(vectors.get("tv03")))]);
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

const ZPUB: &str = "zpub6rFR7y4Q2AijBEqTUquhVz398htDFrtymD9xYYfG1m4wAcvPhXNfE3EfH1r1ADqtfSdVCToUG868RvUUkgDKf31mGDtKsAYz2oz2AGutZYs";

#[test]
fn descriptors_and_extended_keys_are_passed_on_as_accounts() {
    for text in [
        ZPUB.to_string(),
        format!("{ZPUB}/0/*"),
        format!("[73c5da0a/84h/0h/0h]{ZPUB}"),
        format!("wpkh({ZPUB}/<0;1>/*)"),
        "wsh(multi(1,02aa,03bb))".to_string(),
    ] {
        assert_eq!(parse_item(&format!("  {text} ")).unwrap(), Item::Account(text.clone()), "{text}");
    }
}

#[test]
fn a_private_key_is_refused_and_not_repeated() {
    // the uncompressed WIF of secret key 1
    let wif = "5HpHagT65TZzG1PH3CSu63k8DbpvD8s5ip4nEB3kEsreAnchuDf";
    for text in [wif.to_string(), format!("pkh({wif})")] {
        let message = parse_item(&text).unwrap_err().to_string();
        assert!(message.contains("private key"), "{message}");
        assert!(!message.contains(wif), "{message}");
    }
}

#[test]
fn declare_lines_apply_to_the_item_above() {
    let text = format!(
        "{ZPUB}\ndeclare XPUB_SHARED\n# comment\n\ndeclare DECLARED_OTHER  posted in a forum, 2024 \nscript:51\ndeclare SIGNED_MESSAGE\n"
    );
    let got = parse_lines(&text).unwrap();
    assert_eq!(got.len(), 2);
    assert_eq!(got[0].item, Item::Account(ZPUB.to_string()));
    assert_eq!(
        got[0].declarations,
        [
            Declared { code: Reason::XpubShared, note: None },
            Declared { code: Reason::DeclaredOther, note: Some("posted in a forum, 2024".into()) },
        ]
    );
    assert_eq!(got[1].line, 6);
    assert_eq!(got[1].declarations, [Declared { code: Reason::SignedMessage, note: None }]);
}

#[test]
fn bad_declarations_name_their_line() {
    let error = |text: &str| parse_lines(text).unwrap_err().to_string();
    assert_eq!(error("# nothing yet\ndeclare XPUB_SHARED\n"), "line 2: a declaration applies to the item above it, and there is none");
    assert!(error("script:51\ndeclare SPENT_SAME_SCRIPT\n").starts_with("line 2: SPENT_SAME_SCRIPT cannot be declared. The codes are XPUB_SHARED, "));
    assert!(error("script:51\ndeclare ADDRESS_REUSED\n").starts_with("line 2: ADDRESS_REUSED cannot be declared"));
    assert_eq!(error("script:51\ndeclare DECLARED_OTHER\n"), "line 2: DECLARED_OTHER needs a note after the code");
    assert_eq!(error("script:51\ndeclare\n"), "line 2: a declaration needs a code");
    // "declared" is not the keyword, so it is read as an item
    assert!(error("declared XPUB_SHARED\n").starts_with("line 1: declared XPUB_SHARED: not a valid address"));
}

#[test]
fn a_declaration_can_carry_a_note() {
    assert_eq!(
        parse_declaration("SIGNED_MESSAGE proof of funds for an exchange").unwrap(),
        Declared { code: Reason::SignedMessage, note: Some("proof of funds for an exchange".into()) }
    );
}
