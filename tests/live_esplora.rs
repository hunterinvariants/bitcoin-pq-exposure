//! Opt-in scan of the vector scripts against a real Esplora server.
//!
//! One line per vector: id, expected class, found class, found reasons. Some
//! vectors are only printed, because their result needs a chain-wide key
//! index or changes when someone spends. Public servers refuse a few of those
//! scripts, for example one with thousands of unspent outputs. A vector that
//! is only printed cannot fail the test.
//!
//! A checked vector fails the test on a wrong result and on any error but
//! one: the server answering 400 to the request for the unspent outputs. That
//! is the server's limit, and the scan reports it instead of guessing. The
//! last line counts how many vectors were checked and how many were refused.
//!
//! ```text
//! PQ_ESPLORA_URL=https://blockstream.info/api cargo test --all-features --test live_esplora -- --ignored --nocapture
//! ```

#![cfg(feature = "esplora")]

mod common;

use common::{id, spk, strings, Vectors};
use pq_exposure::esplora::{EsploraSource, UreqClient};
use pq_exposure::{scan, ScanRequest};

#[test]
#[ignore]
fn against_the_named_server() {
    let url =
        std::env::var("PQ_ESPLORA_URL").unwrap_or_else(|_| panic!("PQ_ESPLORA_URL is not set"));
    let client = UreqClient::new(url).unwrap_or_else(|e| panic!("{e}"));
    let source = EsploraSource::connect(client).unwrap_or_else(|e| panic!("{e}"));
    let vectors = Vectors::load();
    let (mut passed, mut refused) = (0, 0);
    for v in vectors.all() {
        let name = id(v);
        let expected = v["expected"]["class"].as_str().unwrap();
        let prefix = &name[..4];
        if prefix == "tv17" {
            // Pay-to-anchor: one script shared by millions of transactions.
            // Public servers time out or refuse, after minutes of retries.
            println!("{name} {expected} - not scanned");
            continue;
        }
        let stable = expected.starts_with("at_rest_")
            || expected == "not_applicable"
            || expected == "unknown";
        let checked = stable
            && v["min_level"].as_u64().unwrap() == 1
            && !matches!(prefix, "tv09" | "tv10" | "tv13");
        let report = match scan(
            &ScanRequest {
                scripts: vec![spk(v)],
                declarations: vec![],
            },
            &source,
        ) {
            Ok(report) => report,
            Err(err) if !checked => {
                println!("{name} {expected} - {err}");
                continue;
            }
            Err(err) if err.to_string().contains("/utxo: HTTP 400") => {
                println!("{name} {expected} - {err}");
                refused += 1;
                continue;
            }
            Err(err) => panic!("{name}: {err}"),
        };
        let group = &report.key_groups[0];
        let class = group.exposure.class.as_str();
        let found: Vec<String> = group
            .exposure
            .reasons
            .iter()
            .map(|r| r.to_string())
            .collect();
        println!("{name} {expected} {class} {}", found.join(","));
        if !checked {
            continue;
        }
        assert_eq!(class, expected, "{name}");
        for reason in strings(&v["expected"]["reasons"]) {
            assert!(
                found.iter().any(|got| got == &reason),
                "{name} missing {reason}"
            );
        }
        passed += 1;
    }
    println!("checked {passed}, refused by the server {refused}");
    assert!(passed > 0, "the server answered for no checked vector");
}
