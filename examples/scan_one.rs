//! Scans one P2TR script against an in-memory source and prints the report.

use pq_exposure::source::{AsOf, MemorySource, Utxo};
use pq_exposure::{scan, ScanRequest};

fn main() {
    let mut source = MemorySource::new(AsOf { height: 978700, block_hash: String::new() });
    let script = hex::decode("5120a37c3903c8d0db6512e2b40b0dffa05e5a3ab73603ce8c9c4b7771e5412328f9").unwrap();
    source.add_utxo(&script, Utxo { txid: "00".repeat(32), vout: 0, value_sat: 50_000, height: 900_000 });

    let report = scan(&ScanRequest { scripts: vec![script], ..Default::default() }, &source).unwrap();
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
}
