//! Key groups, declarations and the guarantees the scan makes about its source.

mod common;

use common::{fixture, load_chain, request, spk, Vectors};
use pq_exposure::script::{hash160, nested_p2wpkh_script, p2pkh_script, p2wpkh_script, parse_script};
use pq_exposure::source::{
    spend_from_tx, AsOf, ChainSource, MemorySource, OutputRef, ScriptHistory, SourceError, Utxo,
};
use pq_exposure::taxonomy::{ExposureClass, Flag, Reason};
use pq_exposure::{scan, Declaration, EvidenceKind, ScanError, ScanRequest, Target};
use serde_json::{json, to_value, Value};

fn loaded(vectors: &Vectors, ids: &[&str]) -> (MemorySource, Vec<Vec<u8>>) {
    let mut source = vectors.source();
    let mut scripts = Vec::new();
    for prefix in ids {
        load_chain(&mut source, vectors.get(prefix));
        scripts.push(spk(vectors.get(prefix)));
    }
    (source, scripts)
}

#[test]
fn sibling_scripts_form_one_group() {
    let vectors = Vectors::load();
    let (source, scripts) = loaded(&vectors, &["tv06", "tv07"]);
    let report = scan(&request(&scripts), &source).unwrap();
    assert_eq!(report.key_groups.len(), 1);
    let group = &report.key_groups[0];
    assert_eq!(group.scripts.len(), 2);
    assert_eq!(group.exposure.class, ExposureClass::AtRestByHistory);
    assert_eq!(group.exposure.reasons, [Reason::SpentSameScript, Reason::SpentSiblingScript]);
    assert_eq!(group.utxos, 3);
    assert_eq!(group.flags, [Flag::MultiUtxo]);
    let sibling = group.exposure.evidence.iter().find(|e| e.reason == Reason::SpentSiblingScript).unwrap();
    assert_eq!(sibling.sibling_script.as_deref(), Some(hex::encode(&scripts[0]).as_str()));
    assert!(report.outputs.iter().all(|o| o.key_group == group.id));
}

/// Level 1 duty 3 reads the siblings of a key hash outside the scan set.
/// What they hold is reported with the group and kept apart from what the
/// scan set holds.
#[test]
fn coins_on_a_sibling_outside_the_scan_set_are_reported() {
    let vectors = Vectors::load();
    let (source, scripts) = loaded(&vectors, &["tv06", "tv07"]);
    let (tv06, tv07) = (&scripts[0], &scripts[1]);
    let report = scan(&request(&scripts[1..]), &source).unwrap();
    assert_eq!(report.key_groups.len(), 1);
    let group = &report.key_groups[0];
    assert_eq!(group.scripts, [hex::encode(tv07)]);
    assert_eq!((group.utxos, group.value_sat), (1, 560), "the scan set's own outputs");
    let outside = group.outside_scan_set.as_ref().expect("tv06 holds two outputs");
    assert_eq!(outside.scripts, [hex::encode(tv06)]);
    assert_eq!((outside.utxos, outside.value_sat), (2, 1092));
    assert_eq!(group.flags, [], "flags are about the scan set");

    assert_eq!(report.outputs.len(), 3);
    for o in &report.outputs {
        assert_eq!(o.key_group, group.id);
        assert_eq!(o.outside_scan_set, o.script_pubkey == hex::encode(tv06), "{}", o.outpoint);
    }
    let json = to_value(&report).unwrap();
    assert_eq!(
        json["summary"]["by_class"]["at_rest_by_history"],
        json!({"key_groups": 1, "utxos": 1, "value_sat": 560})
    );
    assert_eq!(
        json["summary"]["outside_scan_set"]["at_rest_by_history"],
        json!({"key_groups": 1, "utxos": 2, "value_sat": 1092})
    );
    let flagged: Vec<&Value> =
        json["outputs"].as_array().unwrap().iter().filter(|o| o.get("outside_scan_set").is_some()).collect();
    assert_eq!(flagged.len(), 2, "the field is left out where it is false");
    assert!(flagged.iter().all(|o| o["outside_scan_set"] == true && o["script_type"] == "p2sh"));
}

#[test]
fn a_sibling_in_the_scan_set_or_without_coins_is_not_outside() {
    let vectors = Vectors::load();
    let (source, scripts) = loaded(&vectors, &["tv06", "tv07"]);
    let both = scan(&request(&scripts), &source).unwrap();
    assert_eq!(both.key_groups[0].outside_scan_set, None);
    assert!(both.outputs.iter().all(|o| !o.outside_scan_set));
    let json = to_value(&both).unwrap();
    assert!(json["key_groups"][0].get("outside_scan_set").is_none());
    assert!(json["summary"].get("outside_scan_set").is_none());

    // tv07 with only its own chain: tv06 shows the key and holds nothing
    let (only_tv07, _) = loaded(&vectors, &["tv07"]);
    let report = scan(&request(&scripts[1..]), &only_tv07).unwrap();
    assert_eq!(report.key_groups[0].exposure.reasons, [Reason::SpentSiblingScript]);
    assert_eq!(report.key_groups[0].outside_scan_set, None, "a sibling that holds nothing is not listed");
}

/// The hash of a P2PK script's key, and the key hash a spend from a
/// P2SH-P2WPKH script shows, have sibling scripts too: they are read like
/// those of any key hash in the scan set.
#[test]
fn the_siblings_of_a_p2pk_key_and_of_an_opened_p2sh_are_read() {
    let vectors = Vectors::load();
    let cases = [
        // the block 1 key: its P2PKH script is tv09, over the uncompressed key
        ("tv01", "tv09", Reason::P2pk, 2, 2_001_337),
        // a spend from tv06 shows the redeem script 0014 h: tv07 is P2WPKH(h)
        ("tv06", "tv07", Reason::SpentSameScript, 1, 560),
    ];
    for (scanned, outside, reason, utxos, value_sat) in cases {
        let (source, scripts) = loaded(&vectors, &[scanned, outside]);
        let report = scan(&request(&scripts[..1]), &source).unwrap();
        assert_eq!(report.key_groups.len(), 1, "{scanned}");
        let group = &report.key_groups[0];
        assert_eq!(group.exposure.reasons, [reason], "{scanned}");
        let found = group.outside_scan_set.as_ref().unwrap_or_else(|| panic!("{scanned}: nothing outside"));
        assert_eq!(found.scripts, [hex::encode(&scripts[1])], "{scanned}");
        assert_eq!((found.utxos, found.value_sat), (utxos, value_sat), "{scanned}");
    }
}

#[test]
fn key_in_a_p2pk_output_exposes_its_p2pkh_script() {
    let vectors = Vectors::load();
    let (source, scripts) = loaded(&vectors, &["tv01", "tv09"]);
    let report = scan(&request(&scripts), &source).unwrap();
    assert_eq!(report.key_groups.len(), 1, "same key, one group");
    let group = &report.key_groups[0];
    assert_eq!(group.exposure.class, ExposureClass::AtRestByType);
    assert_eq!(group.exposure.reasons, [Reason::P2pk, Reason::KeySeenElsewhere]);
    // with both scripts in the scan set, level 1 finds what tv09 lists as level 2 evidence
    assert_eq!(to_value(&group.exposure.evidence).unwrap(), vectors.get("tv09")["evidence"]);
}

#[test]
fn genesis_coinbase_key_exposes_its_p2pkh_script() {
    let vectors = Vectors::load();
    let tv10 = vectors.get("tv10");
    let evidence = &tv10["evidence"][0];
    let genesis_txid = evidence["txid"].as_str().unwrap();
    let tx: bitcoin::Transaction = bitcoin::consensus::deserialize(&fixture(genesis_txid)).unwrap();
    assert_eq!(tx.compute_txid().to_string(), genesis_txid);
    let p2pk = tx.output[0].script_pubkey.to_bytes();

    let mut source = vectors.source();
    load_chain(&mut source, tv10);
    // not in the UTXO set, but on chain: that is enough to publish the key
    source.add_output(&p2pk, OutputRef { txid: genesis_txid.to_string(), vout: 0, height: 0 });
    let report = scan(&request(&[p2pk, spk(tv10)]), &source).unwrap();
    assert_eq!(report.key_groups.len(), 1);
    assert_eq!(report.key_groups[0].exposure.reasons, [Reason::P2pk, Reason::KeySeenElsewhere]);
    assert_eq!(to_value(&report.key_groups[0].exposure.evidence).unwrap(), tv10["evidence"]);
    assert_eq!(report.key_groups[0].exposure.exposed_since_height, Some(0));
}

/// `<key> OP_CHECKSIGVERIFY OP_1` with the uncompressed key of tv01's P2PK
/// output, whose P2PKH script is tv09: a bare script of no standard shape.
fn key_under_a_check(vectors: &Vectors) -> Vec<u8> {
    let p2pk = spk(vectors.get("tv01"));
    [&[0x41][..], &p2pk[1..66], &[0xad, 0x51]].concat()
}

/// Section 5.1 and rule G4: another bare script with a valid key under a
/// signature check is at rest by type and its own group, and once it has
/// appeared on chain its key exposes the hashed scripts of that key.
#[test]
fn a_key_under_a_check_in_another_bare_script_is_at_rest() {
    let vectors = Vectors::load();
    let other = key_under_a_check(&vectors);
    let (mut source, scripts) = loaded(&vectors, &["tv09"]);
    let txid = "11".repeat(32);
    source.add_utxo(&other, Utxo { txid: txid.clone(), vout: 0, value_sat: 10_000, height: 200_000 });
    let scan_set = [other.clone(), scripts[0].clone()];
    let report = scan(&request(&scan_set), &source).unwrap();
    assert_eq!(report.key_groups.len(), 2, "a script with a key under a check is its own group");
    let group_of = |script: &[u8]| report.key_groups.iter().find(|g| g.scripts == [hex::encode(script)]).unwrap();
    let own = group_of(&other);
    assert_eq!(own.exposure.class, ExposureClass::AtRestByType);
    assert_eq!(own.exposure.reasons, [Reason::BareOtherKey]);
    assert!(own.attributes.is_none(), "no keys_required and keys_total");
    let tv09 = group_of(&scripts[0]);
    assert_eq!(tv09.exposure.reasons, [Reason::KeySeenElsewhere]);
    assert_eq!(
        to_value(&tv09.exposure.evidence).unwrap(),
        json!([{"reason": "KEY_SEEN_ELSEWHERE", "kind": "output", "txid": txid, "vout": 0, "height": 200_000}])
    );
    let json = to_value(&report).unwrap();
    let output = json["outputs"].as_array().unwrap().iter().find(|o| o["key_group"] == own.id).unwrap();
    assert_eq!(output["script_type"], "nonstandard", "the type names the shape only");

    // rule C6: never on chain, it publishes nothing, and is classified as it stands
    let (source, _) = loaded(&vectors, &["tv09"]);
    let report = scan(&request(&scan_set), &source).unwrap();
    let reasons: Vec<Vec<Reason>> = report.key_groups.iter().map(|g| g.exposure.reasons.clone()).collect();
    assert!(reasons.contains(&vec![Reason::BareOtherKey]) && reasons.contains(&vec![Reason::HashedNeverShown]));

    // declarations are about keys, and this script has one
    let declared = ScanRequest {
        declarations: vec![Declaration { code: Reason::XpubShared, target: Target::Script(other.clone()), note: None }],
        ..request(&[other])
    };
    let report = scan(&declared, &source).unwrap();
    assert_eq!(report.key_groups[0].exposure.reasons, [Reason::BareOtherKey, Reason::XpubShared]);
}

/// Rule C6: a script that never appeared on chain publishes nothing.
#[test]
fn unfunded_p2pk_form_does_not_expose_the_funded_p2pkh() {
    let vectors = Vectors::load();
    let p2pk = spk(vectors.get("tv01"));
    let (source, _) = loaded(&vectors, &["tv09"]);
    let report = scan(&request(&[p2pk.clone(), spk(vectors.get("tv09"))]), &source).unwrap();
    assert_eq!(report.key_groups.len(), 1, "still one key, one group");
    assert_eq!(report.key_groups[0].exposure.class, ExposureClass::SpendOnly);
    assert_eq!(report.key_groups[0].exposure.reasons, [Reason::HashedNeverShown]);
    assert!(report.key_groups[0].exposure.evidence.is_empty());

    // nothing funded at all: the group is classified from its scripts alone
    let empty = vectors.source();
    let report = scan(&request(&[p2pk, spk(vectors.get("tv09"))]), &empty).unwrap();
    assert_eq!(report.key_groups[0].exposure.reasons, [Reason::P2pk]);
}

#[test]
fn same_key_hash_is_one_group_even_without_any_spend() {
    let vectors = Vectors::load();
    let (source, scripts) = loaded(&vectors, &["tv12"]);
    let key_hash = parse_script(&scripts[0]).key_hash().unwrap();
    let all = [scripts[0].clone(), p2pkh_script(&key_hash), nested_p2wpkh_script(&key_hash)];
    let report = scan(&request(&all), &source).unwrap();
    assert_eq!(report.key_groups.len(), 1);
    let group = &report.key_groups[0];
    assert_eq!(group.scripts.len(), 3);
    assert_eq!(group.exposure.class, ExposureClass::SpendOnly);
    assert_eq!(group.flags, [Flag::MultiUtxo], "the P2SH member is a known P2SH-P2WPKH, not SCRIPT_UNKNOWN");
    assert_eq!(group.attributes.map(|a| (a.keys_required, a.keys_total)), Some((1, 1)));
}

/// One key has two hashes, one per encoding. A spend that shows the key
/// exposes the scripts of both, including SegWit scripts of the uncompressed
/// key's hash, which are non-standard to spend but valid by consensus.
#[test]
fn shown_key_exposes_the_scripts_of_both_encodings() {
    let vectors = Vectors::load();
    let tv04 = vectors.get("tv04");
    let ev = &tv04["evidence"][0];
    let spend = spend_from_tx(&fixture(ev["txid"].as_str().unwrap()), 0, 471276).unwrap();
    let shown = spend.items.iter().find(|i| parse_script(&spk(tv04)).key_hash() == Some(hash160(i))).unwrap();
    assert_eq!(shown.len(), 65, "this vector's key is uncompressed");
    let key = bitcoin::secp256k1::PublicKey::from_slice(shown).unwrap();
    let same_hash = p2wpkh_script(&hash160(shown));
    let other_hash = p2wpkh_script(&hash160(&key.serialize()));

    // tv04's own script is not in the scan set; level 1 reads it as a sibling
    let (source, _) = loaded(&vectors, &["tv04"]);
    let report = scan(&request(std::slice::from_ref(&same_hash)), &source).unwrap();
    let exposure = &report.key_groups[0].exposure;
    assert_eq!(exposure.reasons, [Reason::SpentSiblingScript]);
    assert_eq!(exposure.evidence[0].sibling_script.as_deref(), tv04["script_pubkey"].as_str());

    // the compressed key's script is found only with the spent script in the scan set
    let alone = scan(&request(std::slice::from_ref(&other_hash)), &source).unwrap();
    assert_eq!(alone.key_groups[0].exposure.class, ExposureClass::SpendOnly);
    let report = scan(&request(&[spk(tv04), same_hash, other_hash.clone()]), &source).unwrap();
    assert_eq!(report.key_groups.len(), 1);
    let exposure = &report.key_groups[0].exposure;
    assert_eq!(exposure.reasons, [Reason::SpentSameScript, Reason::SpentSiblingScript, Reason::KeySeenElsewhere]);
    assert!(exposure.evidence.iter().all(|e| e.txid == ev["txid"].as_str().unwrap()));
}

/// A script with a spend has been on chain, even if the source names no output for it.
#[test]
fn spend_without_a_listed_output_still_counts() {
    let vectors = Vectors::load();
    let tv04 = vectors.get("tv04");
    let ev = &tv04["evidence"][0];
    let sibling = p2wpkh_script(&parse_script(&spk(tv04)).key_hash().unwrap());
    let mut source = vectors.source();
    source.add_spend(&spk(tv04), &fixture(ev["txid"].as_str().unwrap()), 0, 471276).unwrap();
    source.add_utxo(&sibling, Utxo { txid: "11".repeat(32), vout: 0, value_sat: 1000, height: 900000 });
    let report = scan(&request(&[spk(tv04), sibling]), &source).unwrap();
    assert_eq!(report.key_groups[0].exposure.reasons, [Reason::SpentSameScript, Reason::SpentSiblingScript]);
    assert_eq!(report.key_groups[0].exposure.exposed_since_height, Some(471276));
}

/// Rule G4: the keys of a multi-key script are learned, the script stays its own group.
#[test]
fn key_shown_in_a_multisig_spend_exposes_its_single_key_script() {
    let vectors = Vectors::load();
    let (source, scripts) = loaded(&vectors, &["tv08"]);
    let ev = &vectors.get("tv08")["evidence"][0];
    let spend = spend_from_tx(&fixture(ev["txid"].as_str().unwrap()), 0, 899592).unwrap();
    let witness_script = spend.items.iter().find(|i| i.len() > 100).unwrap();
    let key = parse_script(witness_script).own_keys()[0];
    let single = p2wpkh_script(&hash160(&key.serialize()));

    let report = scan(&request(&[scripts[0].clone(), single.clone()]), &source).unwrap();
    assert_eq!(report.key_groups.len(), 2);
    let group = report.key_groups.iter().find(|g| g.scripts == [hex::encode(&single)]).unwrap();
    assert_eq!(group.exposure.reasons, [Reason::KeySeenElsewhere]);
    assert_eq!(group.exposure.evidence[0].kind, EvidenceKind::Input);
    assert_eq!(group.exposure.evidence[0].sibling_script, None);
}

#[test]
fn nothing_above_the_as_of_block_counts() {
    let vectors = Vectors::load();
    let tv04 = vectors.get("tv04");
    let ev = &tv04["evidence"][0];
    let (txid, height) = (ev["txid"].as_str().unwrap(), ev["height"].as_u64().unwrap() as u32);
    let before = AsOf { height: height - 1, block_hash: String::new() };

    // the memory source drops it
    let mut source = MemorySource::new(before.clone());
    source.add_spend(&spk(tv04), &fixture(txid), 0, height).unwrap();
    let report = scan(&request(&[spk(tv04)]), &source).unwrap();
    assert_eq!(report.key_groups[0].exposure.class, ExposureClass::SpendOnly);

    // and the scan does not rely on a source doing so
    struct Careless(AsOf, ScriptHistory);
    impl ChainSource for Careless {
        fn kind(&self) -> &'static str {
            "careless"
        }
        fn as_of(&self) -> &AsOf {
            &self.0
        }
        fn history(&self, _: &[u8]) -> Result<ScriptHistory, SourceError> {
            Ok(self.1.clone())
        }
    }
    let history =
        ScriptHistory { spends: vec![spend_from_tx(&fixture(txid), 0, height).unwrap()], ..Default::default() };
    let report = scan(&request(&[spk(tv04)]), &Careless(before, history.clone())).unwrap();
    assert_eq!(report.key_groups[0].exposure.class, ExposureClass::SpendOnly);
    let at = AsOf { height, block_hash: String::new() };
    let report = scan(&request(&[spk(tv04)]), &Careless(at, history)).unwrap();
    assert_eq!(report.key_groups[0].exposure.class, ExposureClass::AtRestByHistory);
}

/// A reveal is a hash preimage. A spend filed under the wrong script opens nothing.
#[test]
fn a_source_cannot_fake_a_reveal() {
    let vectors = Vectors::load();
    let ev = &vectors.get("tv04")["evidence"][0];
    let victim = spk(vectors.get("tv12"));
    let mut source = vectors.source();
    source.add_spend(&victim, &fixture(ev["txid"].as_str().unwrap()), 0, 471276).unwrap();
    let report = scan(&request(&[victim]), &source).unwrap();
    assert_eq!(report.key_groups[0].exposure.class, ExposureClass::SpendOnly);
    assert!(report.key_groups[0].exposure.evidence.is_empty());
}

/// An output pays one script, and no more than 21 million bitcoin can be
/// unspent. A source that lists more is refused: no sum overflows.
#[test]
fn a_source_cannot_list_more_than_there_is() {
    const MAX_MONEY: u64 = 21_000_000 * 100_000_000;
    let scripts =
        [p2wpkh_script(&hash160(&[2; 33])), p2wpkh_script(&hash160(&[3; 33])), p2pkh_script(&hash160(&[2; 33]))];
    let utxo = |n: u8, vout: u32, value_sat: u64| Utxo { txid: hex::encode([n; 32]), vout, value_sat, height: 100 };
    let cases = [
        ("all there is, in one output", vec![(0, utxo(1, 0, MAX_MONEY))], None),
        ("more than there is", vec![(0, utxo(1, 0, MAX_MONEY + 1))], Some("21 million")),
        ("the largest number", vec![(0, utxo(1, 0, u64::MAX))], Some("21 million")),
        ("a sum past the largest number", vec![(0, utxo(1, 0, 1 << 63)), (0, utxo(1, 1, 1 << 63))], Some("21 million")),
        (
            "more than there is, over two scripts",
            vec![(0, utxo(1, 0, MAX_MONEY)), (1, utxo(2, 0, 1))],
            Some("21 million"),
        ),
        (
            "one output under two scripts",
            vec![(0, utxo(1, 0, 1000)), (1, utxo(1, 0, 1000))],
            Some("listed as unspent twice"),
        ),
        // script 2 is outside the scan set: a sibling of script 0
        (
            "one output in the scan set and outside it",
            vec![(0, utxo(1, 0, 1000)), (2, utxo(1, 0, 1000))],
            Some("listed as unspent twice"),
        ),
        (
            "more than there is, outside the scan set",
            vec![(0, utxo(1, 0, MAX_MONEY)), (2, utxo(2, 0, 1))],
            Some("21 million"),
        ),
    ];
    for (case, listed, refusal) in cases {
        let mut source = MemorySource::new(AsOf { height: 900_000, block_hash: String::new() });
        for (script, utxo) in listed {
            source.add_utxo(&scripts[script], utxo);
        }
        match (scan(&request(&scripts[..2]), &source), refusal) {
            (Ok(report), None) => {
                assert_eq!(report.summary.by_class.values().map(|t| t.value_sat).sum::<u64>(), MAX_MONEY)
            }
            (Err(ScanError::Source(SourceError::Backend(message))), Some(expected)) => {
                assert!(message.contains(expected), "{case}: {message}")
            }
            (other, _) => panic!("{case}: {other:?}"),
        }
    }
}

#[test]
fn result_does_not_depend_on_input_order() {
    let vectors = Vectors::load();
    let ids: Vec<&str> = vectors.all().iter().map(common::id).collect();
    let (source, mut scripts) = loaded(&vectors, &ids);
    let forward = scan(&request(&scripts), &source).unwrap();
    scripts.reverse();
    scripts.push(scripts[3].clone()); // a duplicate changes nothing
    let backward = scan(&request(&scripts), &source).unwrap();
    assert_eq!(serde_json::to_string(&forward).unwrap(), serde_json::to_string(&backward).unwrap());
    // 19 vectors, 18 distinct scripts (tv12 = tv13), two pairs share a key (tv01+tv09, tv06+tv07)
    assert_eq!(forward.key_groups.len(), 16);
    let ids: Vec<&String> = forward.key_groups.iter().map(|g| &g.id).collect();
    assert!(ids.windows(2).all(|w| w[0] < w[1]), "groups are sorted by id");
}

#[test]
fn declarations_are_validated_and_only_apply_to_keys() {
    let vectors = Vectors::load();
    let (source, scripts) = loaded(&vectors, &["tv12", "tv16"]);
    let declare = |code, script: Option<Vec<u8>>, note: Option<&str>| ScanRequest {
        scripts: scripts.clone(),
        declarations: vec![Declaration {
            code,
            target: script.map_or(Target::ScanSet, Target::Script),
            note: note.map(String::from),
        }],
        ..Default::default()
    };

    let report = scan(&declare(Reason::XpubShared, None, None), &source).unwrap();
    let class_of = |script: &Vec<u8>| {
        report.key_groups.iter().find(|g| g.scripts == [hex::encode(script)]).unwrap().exposure.class
    };
    assert_eq!(class_of(&scripts[0]), ExposureClass::AtRestDeclared);
    assert_eq!(class_of(&scripts[1]), ExposureClass::NotApplicable, "an OP_RETURN has no key to share");
    assert_eq!(report.declarations.len(), 1, "declarations are echoed");

    let rejected = |r: ScanRequest| matches!(scan(&r, &source), Err(ScanError::Declaration(_)));
    assert!(rejected(declare(Reason::SpentSameScript, None, None)), "not a declared code");
    assert!(rejected(declare(Reason::DeclaredOther, None, None)), "DECLARED_OTHER needs a note");
    assert!(rejected(declare(Reason::DeclaredOther, None, Some("  "))));
    assert!(rejected(declare(Reason::XpubShared, Some(vec![0x6a, 0x01, 0x00]), None)), "target not in the scan set");
    assert!(scan(&declare(Reason::DeclaredOther, Some(scripts[0].clone()), Some("PSBT mailed to auditor")), &source)
        .is_ok());
}
