# Post-quantum exposure scanner

Classifies Bitcoin outputs by how far their public keys are exposed to an
attacker with a quantum computer. It reads public chain data only: it creates
no keys and signs nothing.

## What is here

- [`spec/exposure-taxonomy.md`](spec/exposure-taxonomy.md): exposure classes,
  reason codes, scenarios, migration-target registry, planning rules and
  report fields.
- [`spec/test-vectors/v0.1.json`](spec/test-vectors/v0.1.json): 19 test
  vectors built from public mainnet outputs, pinned to block 978700. The raw
  evidence transactions are in `spec/test-vectors/fixtures/`.
- [`src/`](src/): a Rust library that implements detection level 1 of the
  spec: script parsing, reveal detection, key groups, classes, reasons, flags
  and scenario outcomes.
- [`tools/check_vectors.py`](tools/check_vectors.py): checks that every claim
  in the vector file is backed by chain data. Python 3, standard library only.

## What is not here yet

- A network backend. The library reads the chain through the `ChainSource`
  trait; the only implementation is the in-memory one the tests use. There is
  no Esplora, Electrum or node client.
- A command-line tool, and address or descriptor input. The library takes
  scriptPubKeys.
- Migration options, the cost model and the plan (spec sections 9 and 10).
- `MEMPOOL_REVEAL` and `BARE_OTHER_KEY`. A bare script that is neither P2PK
  nor multisig is reported as `unknown`, never as safe.
- Detection level 2 (a chain-wide index of revealed keys).

## Run the tests

Needs Rust 1.82 or newer.

```bash
cargo test
```

The tests run offline. `tests/vectors.rs` scans every vector on its own and
compares the result with the vector file. `tests/groups.rs` covers what needs
more than one script: sibling scripts, keys seen in other outputs and inputs,
declarations, the as-of block and input order.

## Use the library

```rust
use pq_exposure::source::{AsOf, MemorySource, Utxo};
use pq_exposure::{scan, ScanRequest};

let mut source = MemorySource::new(AsOf { height: 978700, block_hash: String::new() });
let script = hex::decode("5120a37c3903c8d0db6512e2b40b0dffa05e5a3ab73603ce8c9c4b7771e5412328f9").unwrap();
source.add_utxo(&script, Utxo { txid: "00".repeat(32), vout: 0, value_sat: 50_000, height: 900_000 });

let report = scan(&ScanRequest { scripts: vec![script], declarations: vec![] }, &source).unwrap();
println!("{}", serde_json::to_string_pretty(&report).unwrap());
```

The same program is in `examples/scan_one.rs`:

```bash
cargo run --example scan_one
```

`MemorySource::add_spend` takes the raw spending transaction. The scan accepts
a reveal only if the input carries bytes that hash to the commitment in the
scriptPubKey, so a source cannot make it report a reveal that is not in the
data.

## Check the vector file

```bash
python3 tools/check_vectors.py spec/test-vectors/v0.1.json
```

```bash
python3 tools/check_vectors.py --offline spec/test-vectors/v0.1.json
```

The first form reads from an Esplora-compatible backend (default
`https://blockstream.info/api`, change it with `--esplora`). The second runs
only the checks that need no chain data.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT), at your option.
