//! Key origins on the inputs of a PSBT (spec section 13, rule T6). An input
//! whose script comes from an account carries what the account's descriptor
//! says about its keys, so that a signer can find them. An input whose
//! script was given on its own carries none.
//!
//! The accounts derive from throwaway seeds that hold nothing.

#![cfg(feature = "descriptors")]

mod common;

use bitcoin::bip32::{ChildNumber, DerivationPath, Fingerprint, KeySource, Xpriv, Xpub};
use bitcoin::opcodes::all::OP_CHECKSIG;
use bitcoin::psbt::{Input, Psbt};
use bitcoin::secp256k1::{PublicKey, Secp256k1, XOnlyPublicKey};
use bitcoin::taproot::{LeafVersion, TapLeafHash, TapNodeHash};
use bitcoin::{consensus, NetworkKind, ScriptBuf};
use common::funding;
use pq_exposure::build::{self, Batch, BuildError, BuildRequest, Destination};
use pq_exposure::plan::{Feerate, Planning, Registry};
use pq_exposure::source::{AsOf, MemorySource, Utxo};
use pq_exposure::taxonomy::Reason;
use pq_exposure::wallet::AccountSpec;
use pq_exposure::{scan_with_data, Declaration, Report, ScanData, ScanRequest, Target};
use std::collections::BTreeMap;
use std::str::FromStr;

/// The destinations of the batch vectors: the BIP-84 test account and a
/// 2-of-2 over the master keys of BIP-32 test vectors 1 and 2.
const TO_WPKH: &str = "wpkh([73c5da0a/84h/0h/0h]xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V/0/*)";
const TO_WSH: &str = "wsh(sortedmulti(2,[3442193e]xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8/0/*,[bd16bee5]xpub661MyMwAqRbcFW31YEwpkMuc5THy2PSt5bDMsktWQcFF8syAmRUapSCGu8ED9W6oDMSgv6Zz8idoc4a6mr8BDzTJY47LJhkJ8UB7WEGuduB/0/*))";

/// An account key of a throwaway seed, with its origin.
struct AccountKey {
    fingerprint: Fingerprint,
    path: DerivationPath,
    xpub: Xpub,
}

impl AccountKey {
    fn new(seed: u8, path: &str) -> Self {
        let secp = Secp256k1::new();
        let master = Xpriv::new_master(NetworkKind::Main, &[seed; 32]).unwrap();
        let path = DerivationPath::from_str(path).unwrap();
        let xpub = Xpub::from_priv(&secp, &master.derive_priv(&secp, &path).unwrap());
        Self { fingerprint: master.fingerprint(&secp), path, xpub }
    }

    /// The key as a descriptor writes it: `[fingerprint/path]xpub`.
    fn text(&self) -> String {
        format!("[{}/{}]{}", self.fingerprint, self.path.to_string().trim_start_matches("m/"), self.xpub)
    }

    /// The key at `chain/index` below the account key, and its origin from
    /// the master key.
    fn child(&self, chain: u32, index: u32) -> (PublicKey, KeySource) {
        let steps = [ChildNumber::from_normal_idx(chain).unwrap(), ChildNumber::from_normal_idx(index).unwrap()];
        let key = self.xpub.derive_pub(&Secp256k1::verification_only(), &steps).unwrap().public_key;
        (key, (self.fingerprint, self.path.extend(steps)))
    }
}

struct Scanned {
    chain: MemorySource,
    planning: Planning,
    report: Report,
    data: ScanData,
}

/// Funds index 0 of each derivation path of the account and each of the
/// `plain` scripts, and scans them with the account's keys declared shared,
/// so that the plan sweeps every group.
fn scanned(descriptor: &str, plain: &[Vec<u8>]) -> Scanned {
    let mut chain = MemorySource::new(AsOf { height: 978_799, block_hash: String::new() });
    let spec = AccountSpec::parse(descriptor).unwrap();
    let mut funded: Vec<Vec<u8>> = (0..spec.chains()).map(|c| spec.script_at(c, 0).unwrap()).collect();
    funded.extend_from_slice(plain);
    for (n, script) in funded.iter().enumerate() {
        let txid = chain.add_transaction(&consensus::serialize(&funding(n as u32, script, 200_000))).unwrap();
        chain.add_utxo(script, Utxo { txid, vout: 0, value_sat: 200_000, height: 978_000 });
    }
    let planning = Planning { registry: Registry::builtin(), feerate: Feerate::from_sat_per_kvb(2000).unwrap() };
    let request = ScanRequest {
        scripts: plain.to_vec(),
        accounts: vec![spec.discover(&chain, 20).unwrap()],
        declarations: vec![Declaration { code: Reason::XpubShared, target: Target::ScanSet, note: None }],
        plan: Some(planning.clone()),
    };
    let (report, data) = scan_with_data(&request, &chain).unwrap();
    Scanned { chain, planning, report, data }
}

fn build(scanned: &Scanned) -> Result<Batch, BuildError> {
    let request = BuildRequest {
        planning: scanned.planning.clone(),
        destinations: vec![Destination::parse(TO_WPKH).unwrap(), Destination::parse(TO_WSH).unwrap()],
        first_index: 0,
        max_fee_sat: 100_000,
    };
    let sweeps = build::sweeps(&scanned.report, &scanned.data);
    build::build(&sweeps, &scanned.data, &request, &scanned.chain, &scanned.chain)
}

/// One PSBT for each funded script.
fn psbts(descriptor: &str, plain: &[Vec<u8>]) -> Vec<Psbt> {
    let batch = build(&scanned(descriptor, plain)).unwrap();
    assert!(batch.not_built.is_empty());
    batch.transactions.iter().map(|t| Psbt::deserialize(&t.psbt).unwrap()).collect()
}

/// The input that spends from `script`.
fn spending<'a>(psbts: &'a [Psbt], script: &[u8]) -> &'a Input {
    psbts
        .iter()
        .flat_map(|p| p.unsigned_tx.input.iter().zip(&p.inputs))
        .find(|(txin, input)| {
            let previous = input.non_witness_utxo.as_ref().unwrap();
            previous.output[txin.previous_output.vout as usize].script_pubkey.as_bytes() == script
        })
        .map(|(_, input)| input)
        .expect("an input spends from the script")
}

fn script_of(descriptor: &str, chain: usize) -> Vec<u8> {
    AccountSpec::parse(descriptor).unwrap().script_at(chain, 0).unwrap()
}

#[test]
fn single_key_inputs_carry_the_derivation_of_their_key() {
    let key = AccountKey::new(1, "m/84'/0'/0'");
    let account = format!("wpkh({}/<0;1>/*)", key.text());
    let built = psbts(&account, &[]);
    assert_eq!(built.len(), 2, "receive and change");
    for chain in 0..2 {
        let input = spending(&built, &script_of(&account, chain));
        assert_eq!(input.bip32_derivation, BTreeMap::from([key.child(chain as u32, 0)]));
        assert!(input.tap_key_origins.is_empty() && input.tap_internal_key.is_none());
    }

    let key = AccountKey::new(2, "m/49'/0'/0'");
    let account = format!("sh(wpkh({}/0/*))", key.text());
    let input = &psbts(&account, &[])[0].inputs[0];
    assert_eq!(input.bip32_derivation, BTreeMap::from([key.child(0, 0)]));
    let (child, _) = key.child(0, 0);
    let redeem = ScriptBuf::new_p2wpkh(&bitcoin::CompressedPublicKey(child).wpubkey_hash());
    assert_eq!(input.redeem_script, Some(redeem));
}

/// BIP-371: the internal key and its origin, and with a script tree the
/// merkle root, the leaf script and the origin of the leaf's key with the
/// hash of its leaf. A signer needs the merkle root to tweak the internal
/// key for a key-path spend.
#[test]
fn a_taproot_input_carries_its_internal_key_and_tree() {
    let internal = AccountKey::new(3, "m/86'/0'/0'");
    let (key, origin) = internal.child(0, 0);
    let x = XOnlyPublicKey::from(key);

    let input = &psbts(&format!("tr({}/0/*)", internal.text()), &[])[0].inputs[0];
    assert_eq!(input.tap_internal_key, Some(x));
    assert_eq!(input.tap_merkle_root, None);
    assert_eq!(input.tap_key_origins, BTreeMap::from([(x, (vec![], origin.clone()))]));
    assert!(input.bip32_derivation.is_empty() && input.tap_scripts.is_empty());

    let leaf = AccountKey::new(4, "m/86'/0'/1'");
    let (leaf_key, leaf_origin) = leaf.child(0, 0);
    let leaf_x = XOnlyPublicKey::from(leaf_key);
    let input = &psbts(&format!("tr({}/0/*,pk({}/0/*))", internal.text(), leaf.text()), &[])[0].inputs[0];
    let script = ScriptBuf::builder().push_x_only_key(&leaf_x).push_opcode(OP_CHECKSIG).into_script();
    let leaf_hash = TapLeafHash::from_script(&script, LeafVersion::TapScript);
    assert_eq!(input.tap_internal_key, Some(x));
    assert_eq!(input.tap_merkle_root, Some(TapNodeHash::from(leaf_hash)));
    assert_eq!(
        input.tap_key_origins,
        BTreeMap::from([(x, (vec![], origin)), (leaf_x, (vec![leaf_hash], leaf_origin))])
    );
    assert_eq!(input.tap_scripts.values().collect::<Vec<_>>(), [&(script, LeafVersion::TapScript)]);
}

/// Each cosigner's signer finds its own key by its own fingerprint.
#[test]
fn a_multisig_input_names_every_cosigner() {
    let a = AccountKey::new(5, "m/48'/0'/0'/2'");
    let b = AccountKey::new(6, "m/48'/0'/0'/2'");
    assert_ne!(a.fingerprint, b.fingerprint);
    let input = &psbts(&format!("wsh(sortedmulti(2,{}/0/*,{}/0/*))", a.text(), b.text()), &[])[0].inputs[0];
    assert_eq!(input.bip32_derivation, BTreeMap::from([a.child(0, 0), b.child(0, 0)]));
    assert!(input.witness_script.is_some());
}

/// The scan knows nothing about where the key of a script given on its own
/// comes from, so its input carries no origin, next to one that does.
#[test]
fn a_script_given_on_its_own_carries_no_origins() {
    let key = AccountKey::new(7, "m/84'/0'/0'");
    let account = format!("wpkh({}/0/*)", key.text());
    let plain = script_of(&format!("wpkh({}/0/*)", AccountKey::new(8, "m/84'/0'/0'").text()), 0);
    let built = psbts(&account, std::slice::from_ref(&plain));
    assert_eq!(built.len(), 2);
    let input = spending(&built, &plain);
    assert!(input.bip32_derivation.is_empty() && input.tap_key_origins.is_empty());
    assert_eq!(spending(&built, &script_of(&account, 0)).bip32_derivation, BTreeMap::from([key.child(0, 0)]));
}

/// A PSBT names keys in their compressed form, so an uncompressed key gets
/// no origin, which would name a key that its script does not show.
#[test]
fn an_uncompressed_key_gets_no_origin() {
    let (key, _) = AccountKey::new(10, "m/44'/0'/0'").child(0, 0);
    let account = format!("pkh({})", hex::encode(key.serialize_uncompressed()));
    let built = psbts(&account, &[]);
    let input = spending(&built, &script_of(&account, 0));
    assert!(input.bip32_derivation.is_empty());
}

/// A descriptor that does not give the script its input spends stops the
/// build, and the error does not repeat the descriptor.
#[test]
fn a_descriptor_that_does_not_give_the_script_stops_the_build() {
    let key = AccountKey::new(9, "m/84'/0'/0'");
    let mut scanned = scanned(&format!("wpkh({}/<0;1>/*)", key.text()), &[]);
    let descriptors: Vec<String> =
        scanned.data.coins.values().map(|coins| coins[0].descriptor.clone().unwrap()).collect();
    assert_eq!(descriptors.len(), 2);
    for (coins, other) in scanned.data.coins.values_mut().zip(descriptors.iter().rev()) {
        coins[0].descriptor = Some(other.clone());
    }
    let err = build(&scanned).unwrap_err().to_string();
    assert!(err.ends_with("the descriptor of its account does not give its script"), "{err}");
    assert!(!err.contains("xpub") && !err.contains(&key.fingerprint.to_string()), "{err}");

    for coins in scanned.data.coins.values_mut() {
        coins[0].descriptor = Some("wpkh(".into());
    }
    let err = build(&scanned).unwrap_err().to_string();
    assert!(err.ends_with("the descriptor of its account cannot be read"), "{err}");
}
