//! Accounts: scripts that come from the user's descriptors, with what the
//! descriptors say is behind them.

mod common;

use common::spend_with_witness;
use pq_exposure::script::{hash160, nested_p2wpkh_script, p2pkh_script, p2wpkh_script, sha256};
use pq_exposure::source::{AsOf, MemorySource, Utxo};
use pq_exposure::taxonomy::{ExposureClass, Flag, Reason};
use pq_exposure::{
    account_id, scan, Account, AccountScript, Declaration, KeyGroup, Report, ScanError, ScanRequest, Target,
};

/// The curve points G, 2G and 3G, compressed.
const KEYS: [&str; 3] = [
    "0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798",
    "02c6047f9441ed7d6d3045406e95c07cd85c778e4b8cef3ca7abac09b95c709ee5",
    "02f9308a019258c31049344f85f89d5229b531c845836f99b08601f113bce036f9",
];
/// G, uncompressed.
const G_UNCOMPRESSED: &str = "0479be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798483ada7726a3c4655da4fbfc0e1108a8fd17b448a68554199c47d08ffb10d4b8";

fn key(i: usize) -> Vec<u8> {
    hex::decode(KEYS[i]).unwrap()
}

fn source() -> MemorySource {
    MemorySource::new(AsOf { height: 900_000, block_hash: String::new() })
}

fn fund(source: &mut MemorySource, script: &[u8], n: u8) {
    source.add_utxo(script, Utxo { txid: hex::encode([n; 32]), vout: 0, value_sat: 10_000, height: 800_000 });
}

fn account(scripts: Vec<AccountScript>) -> Account {
    Account {
        id: account_id(&[scripts[0].script_pubkey.clone()]),
        scripts,
        gap_limit: Some(20),
        scripts_checked: Some(42),
    }
}

fn wpkh(i: usize) -> AccountScript {
    AccountScript { script_pubkey: p2wpkh_script(&hash160(&key(i))), preimages: vec![key(i)], descriptor: None }
}

/// 2-of-3 over the three keys, as a witness script.
fn multisig() -> Vec<u8> {
    let mut script = vec![0x52];
    for i in 0..3 {
        script.push(33);
        script.extend(key(i));
    }
    script.extend([0x53, 0xae]);
    script
}

fn p2wsh(witness_script: &[u8]) -> Vec<u8> {
    [&[0x00, 0x20][..], &sha256(witness_script)].concat()
}

fn group<'a>(report: &'a Report, script: &[u8]) -> &'a KeyGroup {
    let wanted = hex::encode(script);
    report.key_groups.iter().find(|g| g.scripts.contains(&wanted)).expect("script is in a group")
}

#[test]
fn account_scripts_join_the_scan_set_and_groups_name_their_account() {
    let mut source = source();
    let account = account(vec![wpkh(0), wpkh(1)]);
    let other = p2wpkh_script(&hash160(&key(2)));
    fund(&mut source, &account.scripts[0].script_pubkey, 1);
    fund(&mut source, &other, 2);

    let request = ScanRequest { scripts: vec![other.clone()], accounts: vec![account.clone()], ..Default::default() };
    let report = scan(&request, &source).unwrap();
    assert_eq!(report.key_groups.len(), 3, "the account's scripts need not be listed again");
    assert_eq!(group(&report, &account.scripts[0].script_pubkey).accounts, std::slice::from_ref(&account.id));
    assert_eq!(group(&report, &account.scripts[1].script_pubkey).accounts, std::slice::from_ref(&account.id));
    assert!(group(&report, &other).accounts.is_empty());

    let json = serde_json::to_value(&report).unwrap();
    assert_eq!(
        json["accounts"],
        serde_json::json!([{"id": account.id, "gap_limit": 20, "scripts_checked": 42, "scripts": 2}])
    );
    let plain = json["key_groups"].as_array().unwrap().iter().find(|g| g["scripts"][0] == hex::encode(&other)).unwrap();
    assert!(plain.get("accounts").is_none(), "a group outside every account has no accounts field");
}

#[test]
fn a_report_without_accounts_has_no_accounts_field() {
    let report =
        scan(&ScanRequest { scripts: vec![p2wpkh_script(&[7; 20])], ..Default::default() }, &source()).unwrap();
    assert!(serde_json::to_value(&report).unwrap().get("accounts").is_none());
}

#[test]
fn the_account_id_is_a_hash_of_the_scripts_at_index_zero() {
    let receive = hex::decode("0014751e76e8199196d454941c45d1b3a323f1433bd6").unwrap();
    let change = hex::decode("00140000000000000000000000000000000000000000").unwrap();
    let serialized = [&[22u8][..], &change, &[22], &receive].concat();
    let id = account_id(&[receive.clone(), change.clone()]);
    assert_eq!(id, format!("acct_{}", &hex::encode(sha256(&serialized))[..16]));
    assert_eq!(account_id(&[change.clone(), receive.clone(), change.clone()]), id, "order and repeats do not matter");
    assert_ne!(account_id(std::slice::from_ref(&receive)), id, "fewer paths, another account");
}

#[test]
fn a_declaration_for_an_account_reaches_its_groups_and_no_other() {
    let mut source = source();
    let account = account(vec![wpkh(0), wpkh(1)]);
    let other = p2wpkh_script(&hash160(&key(2)));
    for (n, script) in
        [&account.scripts[0].script_pubkey, &account.scripts[1].script_pubkey, &other].into_iter().enumerate()
    {
        fund(&mut source, script, n as u8);
    }
    let request = ScanRequest {
        scripts: vec![other.clone()],
        declarations: vec![Declaration {
            code: Reason::XpubShared,
            target: Target::Account(account.id.clone()),
            note: None,
        }],
        accounts: vec![account.clone()],
        ..Default::default()
    };
    let report = scan(&request, &source).unwrap();
    for script in &account.scripts {
        let g = group(&report, &script.script_pubkey);
        assert_eq!(g.exposure.class, ExposureClass::AtRestDeclared);
        assert_eq!(g.exposure.reasons, [Reason::XpubShared]);
    }
    assert_eq!(group(&report, &other).exposure.class, ExposureClass::SpendOnly);
    assert_eq!(
        serde_json::to_value(&report.declarations).unwrap(),
        serde_json::json!([{"code": "XPUB_SHARED", "account": account.id}])
    );
}

#[test]
fn a_nested_script_named_by_a_descriptor_is_known() {
    let key_hash = hash160(&key(0));
    let redeem = p2wpkh_script(&key_hash);
    let nested = AccountScript {
        script_pubkey: nested_p2wpkh_script(&key_hash),
        preimages: vec![redeem.clone(), key(0)],
        descriptor: None,
    };
    let mut source = source();
    fund(&mut source, &nested.script_pubkey, 1);

    let request = ScanRequest { accounts: vec![account(vec![nested.clone()])], ..Default::default() };
    let report = scan(&request, &source).unwrap();
    let g = &report.key_groups[0];
    assert_eq!(g.exposure.class, ExposureClass::SpendOnly, "a descriptor reveals nothing");
    assert!(g.flags.is_empty(), "no SCRIPT_UNKNOWN: the descriptor names the contents");
    let attributes = g.attributes.unwrap();
    assert_eq!((attributes.keys_required, attributes.keys_total), (1, 1));

    // Without the descriptor the same script is opaque.
    let opaque =
        scan(&ScanRequest { scripts: vec![nested.script_pubkey.clone()], ..Default::default() }, &source).unwrap();
    assert_eq!(opaque.key_groups[0].flags, [Flag::ScriptUnknown]);

    // The key hash is known now, so a spend of the native sibling is found
    // although that sibling is not in the scan set.
    let txid = source.add_spend(&redeem, &spend_with_witness(&[vec![0x30; 71], key(0)]), 0, 850_000).unwrap();
    let report = scan(&request, &source).unwrap();
    let g = &report.key_groups[0];
    assert_eq!(g.exposure.class, ExposureClass::AtRestByHistory);
    assert_eq!(g.exposure.reasons, [Reason::SpentSiblingScript]);
    assert_eq!(g.exposure.evidence[0].txid, txid);
    assert_eq!(g.exposure.evidence[0].sibling_script.as_deref(), Some(hex::encode(&redeem).as_str()));
    assert_eq!(g.exposure.exposed_since_height, Some(850_000));
    assert!(scan(&ScanRequest { scripts: vec![nested.script_pubkey], ..Default::default() }, &source)
        .unwrap()
        .key_groups[0]
        .exposure
        .reasons
        .contains(&Reason::HashedNeverShown));
}

#[test]
fn a_multisig_named_by_a_descriptor_is_known_and_stays_its_own_group() {
    let witness_script = multisig();
    let shared = AccountScript {
        script_pubkey: p2wsh(&witness_script),
        preimages: vec![witness_script.clone()],
        descriptor: None,
    };
    let single = p2wpkh_script(&hash160(&key(0)));
    let mut source = source();
    fund(&mut source, &shared.script_pubkey, 1);
    fund(&mut source, &single, 2);

    let request = ScanRequest {
        scripts: vec![single.clone()],
        accounts: vec![account(vec![shared.clone()])],
        ..Default::default()
    };
    let report = scan(&request, &source).unwrap();
    assert_eq!(report.key_groups.len(), 2, "rule G4: a multi-key script is its own group");
    let g = group(&report, &shared.script_pubkey);
    assert_eq!(g.exposure.class, ExposureClass::SpendOnly);
    assert!(g.flags.is_empty());
    let attributes = g.attributes.unwrap();
    assert_eq!((attributes.keys_required, attributes.keys_total), (2, 3));
    assert_eq!(group(&report, &single).exposure.class, ExposureClass::SpendOnly, "a key in a descriptor is not public");

    // Once the multisig is spent its keys are public, and so is the single-key script of one of them.
    source
        .add_spend(
            &shared.script_pubkey,
            &spend_with_witness(&[vec![], vec![0x30; 71], vec![0x30; 71], witness_script]),
            0,
            850_000,
        )
        .unwrap();
    let report = scan(&request, &source).unwrap();
    assert_eq!(group(&report, &shared.script_pubkey).exposure.reasons, [Reason::SpentSameScript]);
    assert_eq!(group(&report, &single).exposure.reasons, [Reason::KeySeenElsewhere]);
}

#[test]
fn a_nested_multisig_named_by_a_descriptor_is_known() {
    let witness_script = multisig();
    let redeem = p2wsh(&witness_script);
    let script_pubkey = [&[0xa9, 0x14][..], &hash160(&redeem), &[0x87]].concat();
    let nested = AccountScript { script_pubkey, preimages: vec![redeem.clone(), witness_script], descriptor: None };
    let report =
        scan(&ScanRequest { accounts: vec![account(vec![nested.clone()])], ..Default::default() }, &source()).unwrap();
    assert!(report.key_groups[0].flags.is_empty());
    let attributes = report.key_groups[0].attributes.unwrap();
    assert_eq!((attributes.keys_required, attributes.keys_total), (2, 3));

    let half = AccountScript { preimages: vec![redeem], ..nested };
    let result = scan(&ScanRequest { accounts: vec![account(vec![half])], ..Default::default() }, &source());
    assert!(matches!(result, Err(ScanError::Account(_))), "the witness script is missing");
}

#[test]
fn a_descriptor_key_links_the_scripts_of_both_encodings() {
    // P2PKH over the compressed key comes from the account. The P2PKH over
    // the uncompressed key commits to another hash; only the key links them.
    let uncompressed = p2pkh_script(&hash160(&hex::decode(G_UNCOMPRESSED).unwrap()));
    let compressed =
        AccountScript { script_pubkey: p2pkh_script(&hash160(&key(0))), preimages: vec![key(0)], descriptor: None };
    let request = |accounts| ScanRequest {
        scripts: vec![uncompressed.clone(), compressed.script_pubkey.clone()],
        accounts,
        ..Default::default()
    };

    assert_eq!(scan(&request(vec![]), &source()).unwrap().key_groups.len(), 2);
    let report = scan(&request(vec![account(vec![compressed.clone()])]), &source()).unwrap();
    assert_eq!(report.key_groups.len(), 1, "rule G3 for a key learned from a descriptor");
    assert_eq!(report.key_groups[0].exposure.class, ExposureClass::SpendOnly);
}

#[test]
fn preimages_that_do_not_match_are_refused() {
    let refused = |script: AccountScript| {
        let result = scan(&ScanRequest { accounts: vec![account(vec![script])], ..Default::default() }, &source());
        matches!(result, Err(ScanError::Account(_)))
    };
    assert!(refused(AccountScript { preimages: vec![key(1)], ..wpkh(0) }), "another key");
    let key_hash = hash160(&key(0));
    let nested = nested_p2wpkh_script(&key_hash);
    assert!(
        refused(AccountScript {
            script_pubkey: nested.clone(),
            preimages: vec![p2wpkh_script(&key_hash)],
            descriptor: None
        }),
        "redeem script without its key"
    );
    assert!(
        refused(AccountScript { script_pubkey: nested, preimages: vec![key(0)], descriptor: None }),
        "key without the redeem script"
    );
    assert!(
        refused(AccountScript { script_pubkey: p2wsh(&multisig()), preimages: vec![vec![0x51]], descriptor: None }),
        "another witness script"
    );
    assert!(!refused(AccountScript { preimages: vec![], ..wpkh(0) }), "no preimages is allowed: nothing is claimed");
}

#[test]
fn accounts_and_their_declarations_are_validated() {
    let one = account(vec![wpkh(0)]);
    let twice = ScanRequest { accounts: vec![one.clone(), one.clone()], ..Default::default() };
    assert!(matches!(scan(&twice, &source()), Err(ScanError::Account(_))));

    let unnamed = ScanRequest { accounts: vec![Account { id: String::new(), ..one.clone() }], ..Default::default() };
    assert!(matches!(scan(&unnamed, &source()), Err(ScanError::Account(_))));

    let stranger = ScanRequest {
        declarations: vec![Declaration {
            code: Reason::XpubShared,
            target: Target::Account("acct_0000000000000000".into()),
            note: None,
        }],
        accounts: vec![one],
        ..Default::default()
    };
    assert!(matches!(scan(&stranger, &source()), Err(ScanError::Declaration(_))));
}
