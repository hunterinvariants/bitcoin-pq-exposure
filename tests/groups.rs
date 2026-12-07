//! Key groups, declarations and the guarantees the scan makes about its source.

mod common;

use common::{fixture, load_chain, request, spk, Vectors};
use pq_exposure::script::{hash160, nested_p2wpkh_script, p2pkh_script, p2wpkh_script, parse_script};
use pq_exposure::source::{
    spend_from_tx, AsOf, ChainSource, MemorySource, OutputRef, ScriptHistory, SourceError, Utxo,
};
use pq_exposure::taxonomy::{ExposureClass, Flag, Reason};
use pq_exposure::{scan, Declaration, EvidenceKind, ScanError, ScanRequest, Target};
use serde_json::to_value;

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
    let scripts = [p2wpkh_script(&hash160(&[2; 33])), p2wpkh_script(&hash160(&[3; 33]))];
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
    ];
    for (case, listed, refusal) in cases {
        let mut source = MemorySource::new(AsOf { height: 900_000, block_hash: String::new() });
        for (script, utxo) in listed {
            source.add_utxo(&scripts[script], utxo);
        }
        match (scan(&request(&scripts), &source), refusal) {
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
