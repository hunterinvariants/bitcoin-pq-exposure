# Post-quantum exposure scanner

[![CI](https://github.com/hunterinvariants/bitcoin-pq-exposure/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/hunterinvariants/bitcoin-pq-exposure/actions/workflows/ci.yml?query=branch%3Amain)
[![Test vectors: 19 mainnet outputs](https://img.shields.io/badge/test%20vectors-19%20mainnet%20outputs-brightgreen)](#check-the-vector-file)
[![Unsafe code: forbidden](https://img.shields.io/badge/unsafe-forbidden-brightgreen)](src/lib.rs)
[![Rust 1.82 or newer](https://img.shields.io/badge/rust-1.82%2B-blue)](#run-the-tests)

[![Private keys: never needed](https://img.shields.io/badge/private%20keys-never%20needed-brightgreen)](SECURITY.md)
[![Network: only the server you name](https://img.shields.io/badge/network-only%20the%20server%20you%20name-brightgreen)](#scan-addresses)
[![Spec: exposure taxonomy 0.1.0 (draft)](https://img.shields.io/badge/spec-exposure%20taxonomy%200.1.0%20%28draft%29-blue)](spec/exposure-taxonomy.md)
[![License: MIT or Apache-2.0](https://img.shields.io/badge/license-MIT%20or%20Apache--2.0-blue)](#license)

This scanner finds Bitcoin outputs whose public keys are already exposed to
an attacker with a quantum computer. It only reads public chain data, and for
each key it tells you whether it is exposed and why.

It counts keys, not addresses. One of the test vectors is a P2WPKH address
that was never spent from, and its key is public anyway: a spend from the
nested SegWit address (P2SH-P2WPKH) of the same key showed it.

## Current status

- [`spec/exposure-taxonomy.md`](spec/exposure-taxonomy.md): exposure classes,
  reason codes, scenarios, migration-target registry, planning rules and
  report fields.
- [`spec/test-vectors/v0.1.json`](spec/test-vectors/v0.1.json): 19 test
  vectors built from public mainnet outputs, pinned to block 978700. The raw
  evidence transactions are in `spec/test-vectors/fixtures/`. They range from
  the coinbase of block 1 to an output of witness version 2, the P2MR example
  address of BIP-360.
- [`src/`](src/): a Rust library that implements detection level 1 of the
  spec: script parsing, reveal detection, key groups, classes, reasons, flags
  and scenario outcomes. The `esplora` feature reads an Esplora server, and
  the `cli` feature is the `pq-exposure scan` command.
- [`tools/check_vectors.py`](tools/check_vectors.py): checks that every claim
  in the vector file is backed by chain data. Python 3, standard library only.

## Still missing

- Declarations in the command-line tool. The library accepts them; the CLI
  does not.
- Descriptors and extended public keys. The tool takes addresses and raw
  scripts.
- `MEMPOOL_REVEAL`. Only confirmed history is read.
- `BARE_OTHER_KEY`. A bare script that is neither P2PK nor multisig is
  reported as `unknown`, never as safe.
- Migration options, the cost model and the plan (spec sections 9 and 10).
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

## Scan addresses

```bash
cargo run --features cli -- scan --esplora https://blockstream.info/api bc1q...
```

An item is a mainnet address, or `script:` and the scriptPubKey in hex.
`--input FILE` reads one item per line, and `--input -` reads standard input.
Blank lines and lines starting with `#` are skipped. `--delay-ms` is the pause
before each request (500 by default) and `--max-pages` is how many history
pages to read before stopping (40 by default).

There is no default server. A request to someone else's backend tells that
server which addresses belong together.

Limits of this backend:

- Public servers refuse to list the unspent outputs of a script that has more
  than a few hundred of them. The scan then stops and prints the script and
  the server's message. It does not guess.
- The server lists unspent outputs at its own tip and leaves out outputs that
  an unconfirmed transaction is spending. Such an output is missing from the
  report although it was unspent at the as-of block. If a block arrived during
  the scan, the tool says so on standard error.
- The evidence for a spent script is the earliest spend on the newest history
  page that has one. `exposed_since_height` can therefore be later than the
  first reveal. The class does not depend on it.

The Esplora client is behind the `esplora` feature. `cargo test` without
features does not build it. `cargo test --all-features` does, still without
contacting a server. To scan the vector scripts on a real server:

```bash
PQ_ESPLORA_URL=https://blockstream.info/api cargo test --all-features --test live_esplora -- --ignored --nocapture
```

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
