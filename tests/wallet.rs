//! Accounts from descriptors and extended public keys.
#![cfg(feature = "descriptors")]

mod common;

use bitcoin::secp256k1::SecretKey;
use bitcoin::{base58, Address, NetworkKind, PrivateKey};
use common::spend_with_witness;
use pq_exposure::source::{AsOf, CachedSource, ChainSource, MemorySource, OutputRef, ScriptHistory, SourceError, Utxo};
use pq_exposure::taxonomy::{ExposureClass, Reason};
use pq_exposure::wallet::{AccountSpec, WalletError, DEFAULT_GAP_LIMIT};
use pq_exposure::{scan, Declaration, ScanRequest, Target};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::str::FromStr;

// Account 0 of the BIP-39 test mnemonic "abandon abandon ... about" under
// purposes 44, 49, 84 and 86. BIP-84 and BIP-86 publish these keys with
// their first addresses.
const XPUB44: &str =
    "xpub6BosfCnifzxcFwrSzQiqu2DBVTshkCXacvNsWGYJVVhhawA7d4R5WSWGFNbi8Aw6ZRc1brxMyWMzG3DSSSSoekkudhUd9yLb6qx39T9nMdj";
const YPUB49: &str =
    "ypub6Ww3ibxVfGzLrAH1PNcjyAWenMTbbAosGNB6VvmSEgytSER9azLDWCxoJwW7Ke7icmizBMXrzBx9979FfaHxHcrArf3zbeJJJUZPf663zsP";
const ZPUB84: &str =
    "zpub6rFR7y4Q2AijBEqTUquhVz398htDFrtymD9xYYfG1m4wAcvPhXNfE3EfH1r1ADqtfSdVCToUG868RvUUkgDKf31mGDtKsAYz2oz2AGutZYs";
const XPUB84: &str =
    "xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V";
const XPUB86: &str =
    "xpub6BgBgsespWvERF3LHQu6CnqdvfEvtMcQjYrcRzx53QJjSxarj2afYWcLteoGVky7D3UKDP9QyrLprQ3VCECoY49yfdDEHGCtMMj92pReUsQ";

const AS_OF: u32 = 900_000;

fn script(address: &str) -> Vec<u8> {
    Address::from_str(address).unwrap().assume_checked().script_pubkey().to_bytes()
}

fn spec(text: &str) -> AccountSpec {
    AccountSpec::parse(text).unwrap_or_else(|e| panic!("{text}: {e}"))
}

fn refusal(text: &str) -> String {
    match AccountSpec::parse(text) {
        Err(WalletError::Descriptor(message)) => message,
        other => panic!("{text} was not refused: {other:?}"),
    }
}

/// The same key data under other version bytes.
fn with_version(key: &str, version: [u8; 4]) -> String {
    let mut data = base58::decode_check(key).unwrap();
    data[..4].copy_from_slice(&version);
    base58::encode_check(&data)
}

fn chain() -> MemorySource {
    MemorySource::new(AsOf { height: AS_OF, block_hash: String::new() })
}

fn fund(source: &mut MemorySource, script: &[u8], n: u8) {
    source.add_utxo(
        script,
        Utxo { txid: hex::encode([n; 32]), vout: 0, value_sat: 10_000 + u64::from(n), height: 800_000 },
    );
}

#[test]
fn bip84_and_bip86_keys_derive_the_published_addresses() {
    let wpkh = spec(ZPUB84);
    assert_eq!(wpkh.chains(), 2, "receive and change");
    assert_eq!(wpkh.script_at(0, 0).unwrap(), script("bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu"));
    assert_eq!(wpkh.script_at(0, 1).unwrap(), script("bc1qnjg0jd8228aq7egyzacy8cys3knf9xvrerkf9g"));
    assert_eq!(wpkh.script_at(1, 0).unwrap(), script("bc1q8c6fshw2dlwun7ekn9qwf37cu2rn755upcp6el"));

    let tr = spec(&format!("tr({XPUB86}/<0;1>/*)"));
    assert_eq!(tr.script_at(0, 0).unwrap(), script("bc1p5cyxnuxmeuwuvkwfem96lqzszd02n6xdcjrs20cac6yqjjwudpxqkedrcr"));
    assert_eq!(tr.script_at(0, 1).unwrap(), script("bc1p4qhjn9zdvkux4e44uhx8tc55attvtyu358kutcqkudyccelu0was9fqzwh"));
    assert_eq!(tr.script_at(1, 0).unwrap(), script("bc1p3qkhfews2uk44qtvauqyr2ttdsw7svhkl9nkm9s9c3x4ax5h60wqwruhk7"));
}

#[test]
fn ypub_and_xpub_with_origin_derive_their_script_types() {
    let nested = spec(YPUB49);
    assert_eq!(nested.chains(), 2);
    assert_eq!(nested.script_at(0, 0).unwrap(), script("37VucYSaXLCAsxYyAPfbSi9eh4iEcbShgf"));

    let legacy = spec(&format!("[73c5da0a/44h/0h/0h]{XPUB44}"));
    assert_eq!(legacy.chains(), 2, "the origin names purpose 44, so only pkh()");
    assert_eq!(legacy.script_at(0, 0).unwrap(), script("1LqBGSKuX5yYUonjxT5qGfpUsXKYYWeabA"));
}

#[test]
fn an_xpub_on_its_own_stands_for_four_script_types() {
    let all = spec(XPUB84);
    assert_eq!(all.chains(), 8, "pkh, sh(wpkh), wpkh and tr, each with receive and change");
    let first: Vec<Vec<u8>> = (0..8).map(|c| all.script_at(c, 0).unwrap()).collect();
    assert!(first.contains(&script("bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu")));
    assert_ne!(all.id().unwrap(), spec(ZPUB84).id().unwrap(), "more scripts, another account");
}

#[test]
fn the_account_id_does_not_depend_on_how_the_account_is_written() {
    let id = spec(ZPUB84).id().unwrap();
    for text in [
        format!("wpkh({XPUB84}/<0;1>/*)"),
        format!("wpkh({XPUB84}/<1;0>/*)"),
        format!("wpkh([73c5da0a/84h/0h/0h]{XPUB84}/<0;1>/*)"),
        format!("wpkh([73c5da0a/84'/0'/0']{XPUB84}/<0;1>/*)"),
        format!("[73c5da0a/84h/0h/0h]{XPUB84}"),
    ] {
        assert_eq!(spec(&text).id().unwrap(), id, "{text}");
    }
    assert!(id.starts_with("acct_") && id.len() == 21);
    assert!(!id.contains(&XPUB84[4..20]));
}

#[test]
fn multisig_descriptors_name_their_scripts() {
    let keys = format!("{XPUB44}/<0;1>/*,{XPUB84}/<0;1>/*,{XPUB86}/<0;1>/*");
    for text in [
        format!("wsh(sortedmulti(2,{keys}))"),
        format!("sh(wsh(sortedmulti(2,{keys})))"),
        format!("sh(sortedmulti(2,{keys}))"),
    ] {
        let account = spec(&text);
        assert_eq!(account.chains(), 2);
        let mut source = chain();
        fund(&mut source, &account.script_at(0, 3).unwrap(), 1);
        let found = account.discover(&source, DEFAULT_GAP_LIMIT).unwrap();
        assert_eq!(found.scripts.len(), 1);
        let report = scan(&ScanRequest { accounts: vec![found], ..Default::default() }, &source).unwrap();
        let group = &report.key_groups[0];
        assert!(group.flags.is_empty(), "{text}: the descriptor names the script, so no SCRIPT_UNKNOWN");
        let attributes = group.attributes.unwrap();
        assert_eq!((attributes.keys_required, attributes.keys_total), (2, 3), "{text}");
        assert_eq!(group.exposure.class, ExposureClass::SpendOnly, "{text}");
    }
}

#[test]
fn a_descriptor_without_a_wildcard_is_one_script_used_or_not() {
    let fixed = spec(&format!("wpkh({XPUB84}/0/7)"));
    assert_eq!(fixed.chains(), 1);
    let account = fixed.discover(&chain(), DEFAULT_GAP_LIMIT).unwrap();
    assert_eq!(account.scripts.len(), 1);
    assert_eq!(account.scripts[0].script_pubkey, spec(ZPUB84).script_at(0, 7).unwrap());
    assert_eq!((account.gap_limit, account.scripts_checked), (None, None));
}

#[test]
fn discovery_stops_after_the_gap_limit() {
    let wallet = spec(ZPUB84);
    let mut source = chain();
    fund(&mut source, &wallet.script_at(0, 0).unwrap(), 1);
    fund(&mut source, &wallet.script_at(0, 19).unwrap(), 2);
    fund(&mut source, &wallet.script_at(0, 45).unwrap(), 3);
    // spent and gone: still used
    let txid = hex::encode([4; 32]);
    source.add_output(&wallet.script_at(1, 5).unwrap(), OutputRef { txid, vout: 1, height: 800_000 });

    let narrow = wallet.discover(&source, 20).unwrap();
    let found: Vec<Vec<u8>> = narrow.scripts.iter().map(|s| s.script_pubkey.clone()).collect();
    let expected: Vec<Vec<u8>> =
        [(0, 0), (0, 19), (1, 5)].iter().map(|&(c, i)| wallet.script_at(c, i).unwrap()).collect();
    assert_eq!(found, expected);
    assert_eq!((narrow.gap_limit, narrow.scripts_checked), (Some(20), Some(40 + 26)));

    let wide = wallet.discover(&source, 30).unwrap();
    assert_eq!(wide.scripts.len(), 4, "index 45 is within 30 of index 19");
    assert_eq!(wide.scripts_checked, Some(76 + 36));

    assert!(matches!(wallet.discover(&source, 0), Err(WalletError::Descriptor(_))));
}

/// Reports one script as funded above the as-of block.
struct Early {
    as_of: AsOf,
    script: Vec<u8>,
}

impl ChainSource for Early {
    fn kind(&self) -> &'static str {
        "memory"
    }

    fn as_of(&self) -> &AsOf {
        &self.as_of
    }

    fn history(&self, script_pubkey: &[u8]) -> Result<ScriptHistory, SourceError> {
        if script_pubkey != self.script {
            return Ok(ScriptHistory::default());
        }
        let height = self.as_of.height + 1;
        Ok(ScriptHistory {
            spends: vec![],
            utxos: vec![Utxo { txid: hex::encode([1; 32]), vout: 0, value_sat: 1, height }],
            first_output: Some(OutputRef { txid: hex::encode([1; 32]), vout: 0, height }),
        })
    }
}

#[test]
fn discovery_reads_the_chain_at_the_as_of_block() {
    let wallet = spec(ZPUB84);
    let source =
        Early { as_of: AsOf { height: AS_OF, block_hash: String::new() }, script: wallet.script_at(0, 0).unwrap() };
    assert!(wallet.discover(&source, DEFAULT_GAP_LIMIT).unwrap().scripts.is_empty());
}

/// Counts the lookups that reach the source underneath.
struct Counting<'a> {
    inner: &'a MemorySource,
    calls: RefCell<BTreeMap<Vec<u8>, usize>>,
}

impl ChainSource for Counting<'_> {
    fn kind(&self) -> &'static str {
        self.inner.kind()
    }

    fn as_of(&self) -> &AsOf {
        self.inner.as_of()
    }

    fn history(&self, script_pubkey: &[u8]) -> Result<ScriptHistory, SourceError> {
        *self.calls.borrow_mut().entry(script_pubkey.to_vec()).or_default() += 1;
        self.inner.history(script_pubkey)
    }
}

#[test]
fn a_wallet_scan_asks_the_source_once_per_script() {
    let wallet = spec(ZPUB84);
    let mut source = chain();
    fund(&mut source, &wallet.script_at(0, 0).unwrap(), 1);
    fund(&mut source, &wallet.script_at(1, 2).unwrap(), 2);
    let counting = Counting { inner: &source, calls: RefCell::new(BTreeMap::new()) };
    let cached = CachedSource::new(&counting);

    let account = wallet.discover(&cached, DEFAULT_GAP_LIMIT).unwrap();
    let checked = account.scripts_checked.unwrap();
    scan(&ScanRequest { accounts: vec![account], ..Default::default() }, &cached).unwrap();
    let calls = counting.calls.borrow();
    assert!(calls.values().all(|&n| n == 1), "every script is fetched once");
    // the scan also read the two sibling scripts of each used key hash
    assert_eq!(calls.len(), checked + 2 * 2);
}

#[test]
fn a_wallet_report_shows_reuse_and_declarations_and_never_the_key() {
    let wallet = spec(ZPUB84);
    let mut source = chain();
    for (n, (c, i)) in [(0, 0), (0, 1), (1, 0)].into_iter().enumerate() {
        fund(&mut source, &wallet.script_at(c, i).unwrap(), n as u8);
    }
    let account = wallet.discover(&source, DEFAULT_GAP_LIMIT).unwrap();
    // receive address 0 was spent from once, so its key is on chain
    let reused = &account.scripts[0];
    let key = reused.preimages[0].clone();
    source.add_spend(&reused.script_pubkey, &spend_with_witness(&[vec![0x30; 71], key]), 0, 850_000).unwrap();

    let request = |declarations| ScanRequest { accounts: vec![account.clone()], declarations, ..Default::default() };
    let report = scan(&request(vec![]), &source).unwrap();
    assert_eq!(report.key_groups.len(), 3);
    let class = |report: &pq_exposure::Report, script: &[u8]| {
        report.key_groups.iter().find(|g| g.scripts == [hex::encode(script)]).unwrap().exposure.class
    };
    assert_eq!(class(&report, &reused.script_pubkey), ExposureClass::AtRestByHistory);
    assert_eq!(class(&report, &account.scripts[1].script_pubkey), ExposureClass::SpendOnly);
    assert!(report.key_groups.iter().all(|g| g.accounts == [account.id.clone()]));

    let shared = Declaration { code: Reason::XpubShared, target: Target::Account(account.id.clone()), note: None };
    let report = scan(&request(vec![shared]), &source).unwrap();
    assert_eq!(
        class(&report, &reused.script_pubkey),
        ExposureClass::AtRestByHistory,
        "history wins over a declaration"
    );
    assert_eq!(class(&report, &account.scripts[1].script_pubkey), ExposureClass::AtRestDeclared);
    assert_eq!(class(&report, &account.scripts[2].script_pubkey), ExposureClass::AtRestDeclared);

    let json = serde_json::to_string(&report).unwrap();
    assert!(!json.contains("pub6"), "no extended key in the report");
    assert!(!json.contains(&hex::encode(&reused.preimages[0])), "no public key in the report");
}

#[test]
fn private_keys_are_refused_and_not_repeated() {
    let secret = SecretKey::from_slice(&[7; 32]).unwrap();
    let wif = PrivateKey::new(secret, NetworkKind::Main).to_wif();
    let test_wif = PrivateKey::new(secret, NetworkKind::Test).to_wif();
    // an extended private key: version xprv, a zero byte, then the secret
    let mut data = base58::decode_check(XPUB84).unwrap();
    data[..4].copy_from_slice(&[0x04, 0x88, 0xad, 0xe4]);
    data[45] = 0;
    data[46..].copy_from_slice(&[7; 32]);
    let xprv = base58::encode_check(&data);

    for text in
        [xprv.clone(), format!("wpkh({xprv}/<0;1>/*)"), format!("wpkh({wif})"), format!("tr({test_wif})"), wif.clone()]
    {
        let message = refusal(&text);
        assert!(message.contains("private key"), "{message}");
        for secret_text in [&xprv, &wif, &test_wif] {
            assert!(!message.contains(secret_text.as_str()), "the refusal repeats the key: {message}");
        }
    }
}

#[test]
fn a_refusal_leaves_out_the_words_of_the_descriptor() {
    let hex_key = "0000000000000000000000000000000000000000000000000000000000000001";
    let seed = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
    // each case: the descriptor, what the parser's reason still says
    let cases = [
        (format!("wpkh({hex_key})"), "not allowed in Segwitv0"),
        (format!("wsh(multi(1,{hex_key}))"), "not allowed in Segwitv0"),
        (format!("sh(wpkh({hex_key}))"), "not allowed in Segwitv0"),
        (format!("wpkh({seed})"), "64, 66 or 130 characters"),
        (format!("{seed}(02{hex_key})"), "unrecognized name"),
        (format!("wpkh(02{hex_key})#{hex_key}"), "checksum"),
        (format!("wpkh(02{hex_key})#abcdefgh"), "expected"),
    ];
    for (text, reason) in cases {
        let message = refusal(&text);
        assert!(message.starts_with("not a usable descriptor: "), "{message}");
        assert!(message.contains(reason), "{message}");
        for secret in [hex_key, "abandon", "abcdefgh"] {
            assert!(!message.contains(secret), "the refusal repeats the input: {message}");
        }
    }
}

#[test]
fn a_descriptor_with_a_long_word_is_refused_at_once() {
    let word = "z".repeat(200_000);
    let start = std::time::Instant::now();
    for text in [format!("wpkh({word})"), format!("[deadbeef]{word}"), format!("tr({word})")] {
        assert!(refusal(&text).contains("more than 130 characters"), "{}", refusal(&text));
    }
    assert!(start.elapsed() < std::time::Duration::from_secs(10), "{:?}", start.elapsed());
    // an uncompressed key, the longest word a descriptor holds, is read
    let uncompressed = "0479be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798\
                        483ada7726a3c4655da4fbfc0e1108a8fd17b448a68554199c47d08ffb10d4b8";
    assert_eq!(AccountSpec::parse(&format!("pkh({uncompressed})")).unwrap().chains(), 1);
}

#[test]
fn what_cannot_be_derived_is_refused() {
    let tpub = with_version(XPUB84, [0x04, 0x35, 0x87, 0xcf]);
    let multisig_zpub = with_version(XPUB84, [0x02, 0xaa, 0x7e, 0xd3]);
    let cases = [
        (format!("wpkh({XPUB84}/0h/*)"), "hardened"),
        (format!("wpkh({XPUB84}/0/*h)"), "hardened"),
        (tpub.clone(), "mainnet"),
        (format!("wpkh({tpub}/<0;1>/*)"), "mainnet"),
        (multisig_zpub, "multisig"),
        (format!("{XPUB84}/0/*"), "descriptor around it"),
        ("addr(bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu)".to_string(), "address itself"),
        ("raw(0014c0cebcd6c3d3ca8c75dc5ec62ebe55330ef910e2)".to_string(), "script:"),
        (format!("combo({XPUB84}/0/*)"), "combo"),
        ("wpkh(".to_string(), "not a usable descriptor"),
        ("hello".to_string(), "not an extended public key"),
    ];
    for (text, expected) in cases {
        let message = refusal(&text);
        assert!(message.contains(expected), "{text}: {message}");
    }
}
