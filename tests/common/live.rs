//! The vector scripts scanned on a real server, for the opt-in live tests.

use super::{id, spk, strings, Vectors};
use pq_exposure::source::ChainSource;
use pq_exposure::{scan, ScanRequest};

/// Scans each vector script on its own and prints one line per vector: id,
/// expected class, found class, found reasons. Some vectors are only
/// printed, because their result needs a chain-wide key index or changes
/// when someone spends. A vector that is only printed cannot fail the test.
///
/// A checked vector fails the test on a wrong result and on any error but
/// one that `refused` accepts as the server's limit, which the scan reports
/// instead of guessing. The last line counts how many vectors were checked
/// and how many were refused.
pub fn check_vectors(source: &dyn ChainSource, refused: &dyn Fn(&str) -> bool) {
    let vectors = Vectors::load();
    let (mut passed, mut refusals) = (0, 0);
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
        let stable = expected.starts_with("at_rest_") || expected == "not_applicable" || expected == "unknown";
        let checked = stable && v["min_level"].as_u64().unwrap() == 1 && !matches!(prefix, "tv09" | "tv10" | "tv13");
        let report = match scan(&ScanRequest { scripts: vec![spk(v)], ..Default::default() }, source) {
            Ok(report) => report,
            Err(err) if !checked => {
                println!("{name} {expected} - {err}");
                continue;
            }
            Err(err) if refused(&err.to_string()) => {
                println!("{name} {expected} - {err}");
                refusals += 1;
                continue;
            }
            Err(err) => panic!("{name}: {err}"),
        };
        let group = &report.key_groups[0];
        let class = group.exposure.class.as_str();
        let found: Vec<String> = group.exposure.reasons.iter().map(|r| r.to_string()).collect();
        println!("{name} {expected} {class} {}", found.join(","));
        if !checked {
            continue;
        }
        assert_eq!(class, expected, "{name}");
        for reason in strings(&v["expected"]["reasons"]) {
            assert!(found.iter().any(|got| got == &reason), "{name} missing {reason}");
        }
        passed += 1;
    }
    println!("checked {passed}, refused by the server {refusals}");
    assert!(passed > 0, "the server answered for no checked vector");
}
