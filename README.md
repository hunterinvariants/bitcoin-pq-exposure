# Post-quantum exposure scanner

[![CI](https://github.com/hunterinvariants/bitcoin-pq-exposure/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/hunterinvariants/bitcoin-pq-exposure/actions/workflows/ci.yml?query=branch%3Amain)
[![Regtest](https://github.com/hunterinvariants/bitcoin-pq-exposure/actions/workflows/regtest.yml/badge.svg?branch=main)](https://github.com/hunterinvariants/bitcoin-pq-exposure/actions/workflows/regtest.yml?query=branch%3Amain)
[![Mainnet vectors](https://github.com/hunterinvariants/bitcoin-pq-exposure/actions/workflows/mainnet.yml/badge.svg)](https://github.com/hunterinvariants/bitcoin-pq-exposure/actions/workflows/mainnet.yml)
[![Dependencies](https://github.com/hunterinvariants/bitcoin-pq-exposure/actions/workflows/dependencies.yml/badge.svg)](https://github.com/hunterinvariants/bitcoin-pq-exposure/actions/workflows/dependencies.yml)
[![SBOM: CycloneDX](https://img.shields.io/badge/SBOM-CycloneDX-blue)](https://github.com/hunterinvariants/bitcoin-pq-exposure/releases/latest)
[![Unsafe code: forbidden](https://img.shields.io/badge/unsafe-forbidden-brightgreen)](src/lib.rs)
[![Private keys: never needed](https://img.shields.io/badge/private%20keys-never%20needed-brightgreen)](SECURITY.md)
[![Spec: exposure taxonomy 0.5.0 (draft)](https://img.shields.io/badge/spec-exposure%20taxonomy%200.5.0%20%28draft%29-blue)](spec/exposure-taxonomy.md)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)

`pq-exposure` classifies Bitcoin outputs by how exposed their public keys
are to an attacker with a quantum computer. It reads public chain data
only, creates no keys and signs nothing. For each key it says whether the
key is already public and which transaction made it so, and it can write
the move of the exposed coins as unsigned transactions (PSBT) for the
wallet that holds them to check and sign.

[Quick start](#quick-start) · [Why](#why) · [Scan](#scan) ·
[Plan a migration](#plan-a-migration) · [Check it yourself](#check-it-yourself) ·
[Use the library](#use-the-library) · [Repository](#repository) ·
[Known limits](#known-limits) · [License](#license)

## Quick start

Needs Rust 1.82 or newer.

```bash
git clone https://github.com/hunterinvariants/bitcoin-pq-exposure && cd bitcoin-pq-exposure
cargo test --all-features
cargo run --features cli -- scan --esplora https://blockstream.info/api --format markdown bc1qr3zln6475yp6lpcjtjs7y4r2td9mgs8jpc3u0m
```

The tests need no network. The scan reads a public Esplora server and
reports the address of test vector `tv07`: nothing was ever spent from it,
yet its key is public, because a spend from the nested SegWit address
(P2SH-P2WPKH) of the same key showed it. The report names that
transaction.

## Why

Most outputs lock coins to a hash of a public key, and the key appears on
chain only when the output is spent. An attacker who can compute a private
key from its public key, as a large enough quantum computer could, can take
every coin whose key is already public. Many are: the key is in the output
itself for P2PK, bare multisig and taproot outputs, and once a key has
signed, it is public for every coin still on it. By Glassnode's count,
6.04M BTC, 30.2% of the issued supply, sat on public keys in May 2026:
1.92M BTC in output types that show the key, and 4.12M BTC on keys that
address reuse, partial spends or custody practice made public
([Measuring Bitcoin's Quantum-Exposed Supply](https://research.glassnode.com/measuring-bitcoins-quantum-exposed-supply/),
20 May 2026).

A holder needs to know which of their own coins those are, and the
addresses alone do not tell. One key hash stands behind three scripts,
P2PKH, P2WPKH and P2SH-P2WPKH, and a spend from any of them shows the key
for all three. The scanner therefore counts keys, not addresses: it reads
the history of the sibling scripts of every key, reads a whole wallet from
its descriptor, names the transaction behind every verdict, and ranks what
to move first. What it decides follows a written
[specification](spec/exposure-taxonomy.md) with test vectors from mainnet.

## Scan

```bash
cargo run --features cli -- scan --esplora https://blockstream.info/api bc1q...
cargo run --features cli -- scan --electrum tcp://127.0.0.1:50001 \
  --input wallet.txt --markdown report.md > report.json
```

An item is a mainnet address, `script:` and the scriptPubKey in hex, an
output descriptor or an extended public key; `--input FILE` reads one per
line. A wallet's scripts are derived on this machine, and the report names
the wallet by an account id, never by its key. Private keys are refused.
The report is JSON as the specification defines it, and `--format markdown`
prints it for people to read (see [`samples/`](samples/)).

There is no default server. The server sees which scripts are looked up
together, so use your own Electrum server for a wallet that matters;
[`docs/self-hosted.md`](docs/self-hosted.md) says how.
[`docs/scan.md`](docs/scan.md) describes every item and option, the
declarations, and the limits of each server.

## Plan a migration

```bash
cargo run --features cli -- scan --esplora https://blockstream.info/api \
  --input wallet.txt --feerate 10 --markdown report.md \
  --to 'wpkh([fingerprint/84h/0h/1h]xpub.../0/*)' \
  --max-fee 20000 --psbt-dir batch > report.json
```

`--feerate` adds a migration plan to the report. A key group whose key is
exposed at rest gets `sweep` and a rank; one whose key is still behind a
hash gets `hold`, because moving it would show the key. `--to` writes each
sweep as an unsigned transaction (PSBT, BIP-174) to a watch-only
descriptor of the new wallet, and the wallet that holds the old keys checks
and signs it. The batch names your new addresses and key origins: keep it
to yourself.

The targets protect coins at rest against an attacker who needs longer
than a block to find a key. Coins moved now will have to move again once
an output type that protects against a faster attacker is active.
[`docs/migration.md`](docs/migration.md) describes the plan, the targets
and how each transaction is built.

## Check it yourself

The results can be checked without trusting the scanner.
[`docs/verify.md`](docs/verify.md) has the commands and what each prints:

- the tests, among them a regtest run in CI that scans a wallet with
  exposed coins, has Bitcoin Core sign the batch, and scans again to find
  nothing exposed;
- three checkers written apart from the library, in Python with the
  standard library only, for the exposure, plan and batch vectors;
- sample reports in [`samples/`](samples/) that the tests write again byte
  for byte;
- a check of the 19 exposure vectors against mainnet as of block 978700.

## Use the library

```rust
use pq_exposure::source::{AsOf, MemorySource, Utxo};
use pq_exposure::{scan, ScanRequest};

let mut source = MemorySource::new(AsOf { height: 978700, block_hash: String::new() });
let script = hex::decode("5120a37c3903c8d0db6512e2b40b0dffa05e5a3ab73603ce8c9c4b7771e5412328f9").unwrap();
source.add_utxo(&script, Utxo { txid: "00".repeat(32), vout: 0, value_sat: 50_000, height: 900_000 });

let report = scan(&ScanRequest { scripts: vec![script], ..Default::default() }, &source).unwrap();
println!("{}", serde_json::to_string_pretty(&report).unwrap());
```

The same program is `examples/scan_one.rs`: `cargo run --example scan_one`.

A source cannot make the scan report a reveal that is not in its data:
`MemorySource::add_spend` takes the raw spending transaction, and a reveal
counts only if the input carries bytes that hash to the commitment in the
scriptPubKey.

## Repository

- [`spec/`](spec/): the [specification](spec/exposure-taxonomy.md), the
  migration targets as data in [`spec/registry/`](spec/registry/), the JSON
  Schemas of the report and the batch, and the
  [test vectors](spec/test-vectors/): 19 exposure vectors from mainnet
  outputs pinned to block 978700, from the coinbase of block 1 to the P2MR
  example address of BIP-360, plan vectors on 10 real inputs, and 10
  batches of unsigned transactions.
- [`src/`](src/): the library, which implements detection level 1 of the
  spec, and the `pq-exposure` command. Features: `esplora` and `electrum`
  read a server, `descriptors` reads wallets and builds unsigned
  transactions, `cli` is the command.
- [`tools/`](tools/): the three checkers, `check_reports.py` for the
  schemas, and `check_msrv.py` for the Rust version of every locked crate.
- [`samples/`](samples/): reports of the test vectors, a public test wallet
  and the rewards of blocks 1 to 100.
- [`docs/`](docs/): [the scan](docs/scan.md),
  [the migration plan](docs/migration.md),
  [your own server](docs/self-hosted.md) and
  [checking the results](docs/verify.md).
- [`CONTRIBUTING.md`](CONTRIBUTING.md), [`SECURITY.md`](SECURITY.md) and
  [`CHANGELOG.md`](CHANGELOG.md).

## Known limits

- Only confirmed history is read. A key shown only by a transaction that
  has not confirmed (`MEMPOOL_REVEAL`) is not seen.
- Detection level 1: keys are followed through the scripts of the scan and
  their sibling scripts. A key shown by an unrelated transaction elsewhere
  on chain (`KEY_SEEN_ELSEWHERE`) needs a chain-wide index of revealed keys,
  level 2, which the scanner does not build.
- Exposure off chain, such as an extended public key given to a service, is
  invisible unless declared.
- Each key group moves on its own. The fee saved by moving several in one
  transaction (rule P5) is not computed.
- A result is only as complete as the server's history.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT), at your option.
