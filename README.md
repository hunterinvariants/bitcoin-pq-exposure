# Post-quantum exposure scanner

[![CI](https://github.com/hunterinvariants/bitcoin-pq-exposure/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/hunterinvariants/bitcoin-pq-exposure/actions/workflows/ci.yml?query=branch%3Amain)
[![Regtest](https://github.com/hunterinvariants/bitcoin-pq-exposure/actions/workflows/regtest.yml/badge.svg?branch=main)](https://github.com/hunterinvariants/bitcoin-pq-exposure/actions/workflows/regtest.yml?query=branch%3Amain)
[![Mainnet vectors](https://github.com/hunterinvariants/bitcoin-pq-exposure/actions/workflows/mainnet.yml/badge.svg)](https://github.com/hunterinvariants/bitcoin-pq-exposure/actions/workflows/mainnet.yml)
[![Dependencies](https://github.com/hunterinvariants/bitcoin-pq-exposure/actions/workflows/dependencies.yml/badge.svg)](https://github.com/hunterinvariants/bitcoin-pq-exposure/actions/workflows/dependencies.yml)
[![SBOM: CycloneDX](https://img.shields.io/badge/SBOM-CycloneDX-blue)](https://github.com/hunterinvariants/bitcoin-pq-exposure/releases/latest)
[![Unsafe code: forbidden](https://img.shields.io/badge/unsafe-forbidden-brightgreen)](src/lib.rs)
[![Private keys: never needed](https://img.shields.io/badge/private%20keys-never%20needed-brightgreen)](SECURITY.md)
[![Spec: exposure taxonomy 0.4.0 (draft)](https://img.shields.io/badge/spec-exposure%20taxonomy%200.4.0%20%28draft%29-blue)](spec/exposure-taxonomy.md)

This scanner finds Bitcoin outputs whose public keys are already exposed to
an attacker with a quantum computer. It only reads public chain data, and for
each key it tells you whether it is exposed and why.

It counts keys, not addresses. One of the test vectors is a P2WPKH address
that was never spent from, and its key is public anyway: a spend from the
nested SegWit address (P2SH-P2WPKH) of the same key showed it.

## Check it yourself

Needs Rust 1.82 or newer and Python 3. The first three steps need no
network.

**The tests.** Without `--all-features`, only the tests that need no optional
feature run. Those that need a live server or a regtest node run only with
`--ignored`. CI runs the regtest tests on every change, against Fulcrum in
front of Bitcoin Core. One of them scans a wallet with exposed coins on a
regtest node, writes the batch, checks the key origins of each input
against the node's wallet, has that wallet sign it, and scans again to find
nothing exposed.

```bash
cargo test --all-features
```

**Three checkers**, each written apart from the library, in Python with the
standard library only. They report `19 vectors, 0 failed`, `27 of 27
passed` and `22 of 22 passed`. The first checks what the exposure vectors
claim, the second computes every size, fee and plan of the plan vectors again,
and the third reads every PSBT of the batch vectors with its own parser and
applies the rules of spec section 13.

```bash
python3 tools/check_vectors.py --offline spec/test-vectors/v0.1.json
python3 tools/check_plan.py
python3 tools/check_batch.py
```

**A report in, a plan out.** [`samples/`](samples/) holds three scans, each
with its input, the report as JSON and as Markdown, and the plan. In
[`samples/test-vectors.md`](samples/test-vectors.md) every key group shows its
class, its reasons and the transaction that proves them, the plan action with
its code, and every migration option with its size and fee. `tests/render.rs`
writes that report again from the vector file and fails if one byte differs.

**Against mainnet.** The first command checks the 19 vectors against the chain
as of block 978700 and ends with `19 vectors, 0 failed`. The second scans
account 0 of the BIP-84 test wallet, whose seed is public: its 40 used keys
are all exposed, each with the transaction that showed it.
[`samples/bip84-test-wallet.md`](samples/bip84-test-wallet.md) is the same
scan at block 978844.

```bash
python3 tools/check_vectors.py spec/test-vectors/v0.1.json
cargo run --features cli -- scan --esplora https://blockstream.info/api --feerate 5 --format markdown \
  'wpkh([73c5da0a/84h/0h/0h]xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V/<0;1>/*)'
```

## Scan

```bash
cargo run --features cli -- scan --esplora https://blockstream.info/api bc1q...
cargo run --features cli -- scan --electrum tcp://127.0.0.1:50001 \
  --input wallet.txt --markdown report.md > report.json
```

An item is a mainnet address, `script:` and the scriptPubKey in hex, an
output descriptor or an extended public key, such as account 0 of the
BIP-84 test wallet in [Check it yourself](#check-it-yourself).
`--input FILE` reads one item per line. For a wallet, the tool derives the
scripts on this machine and looks each one up until `--gap` scripts in a
row have never received anything. The report names a wallet by an account
id, never by its key. Private keys are refused. Exposure the chain cannot
show, such as an extended public key given to a service, can be declared.

`--esplora` reads an Esplora server, `--electrum` an Electrum server such
as your own electrs or Fulcrum. There is no default server. The server sees
which scripts are looked up together, and so which addresses belong to one
wallet: use your own server for a wallet that matters.
[`docs/self-hosted.md`](docs/self-hosted.md) says how to run one.

The report is JSON, as the specification defines it. `--format markdown`
prints it for people to read instead, and `--markdown FILE` writes that
next to the JSON. The readable report starts with the totals per class,
lists every key group with the transaction that proves its class, and ends
with what the scan cannot see. See [`samples/`](samples/).

[`docs/scan.md`](docs/scan.md) describes every item and option, the
declarations, and the limits of each server.

## Plan a migration

`--feerate` adds a migration plan to the report, at that feerate in sat/vB:

```bash
cargo run --features cli -- scan --esplora https://blockstream.info/api \
  --input wallet.txt --feerate 10 --markdown report.md > report.json
```

- Every key group with coins lists its options: each target in the registry
  that can take it, with the number of transactions, their size and the fee.
  Sizes are upper bounds. Every signature is counted at the largest size a
  standard signature can have.
- A group whose key is exposed at rest gets `sweep` and a rank: keys exposed
  on chain first, then declared ones, each by value. It goes to a P2WPKH or
  P2WSH output on keys that were never used, whichever is the cheapest that
  fits the group.
- A group whose key is still hidden behind a hash gets `hold`, because moving
  it would show the key. So does a group whose fee would leave less than the
  dust limit.
- Each group moves on its own. The plan never puts two groups into one
  transaction, because that links them on chain.

These targets protect coins at rest against an attacker who needs longer than
a block to find a key. A sweep still shows the old key while it waits for
confirmation, and coins moved now will have to move again once an output
type that protects against a faster attacker is active.

The targets come from registry `2026-12`, which is built into the tool and
published as [`spec/registry/2026-12.json`](spec/registry/2026-12.json).
Proposed output types such as BIP-360 are listed for information and never
chosen. `--registry FILE` plans with a newer registry file instead.

## Build unsigned transactions

`--to` writes the sweeps of the plan as unsigned transactions in the PSBT
format (BIP-174), for the wallet that holds the keys to check and sign:

```bash
cargo run --features cli -- scan --esplora https://blockstream.info/api \
  --input wallet.txt --feerate 10 --markdown report.md \
  --to 'wpkh([fingerprint/84h/0h/1h]xpub.../0/*)' \
  --max-fee 20000 --psbt-dir batch > report.json
```

- `--to` is a watch-only descriptor of a wallet the coins should go to:
  `wpkh(KEY/0/*)` takes groups of single keys, `wsh(...)` with ranged keys
  takes any group. Give at most one of each. A key origin such as
  `[fingerprint/84h/0h/1h]` in front of the key lets the signer show that
  the output is its own. An address is refused.
- A group goes to its default target if there is a descriptor for it, else
  to the first other standard target that takes it. Each group gets
  transactions of its own, all or none, and each transaction gets an index
  of its own, from `--to-start` on (0 by default).
- An index is skipped if its script, or a script of one of its keys, has
  been on chain or is in the scan, or if the scan saw one of its keys.
  `batch.json` lists the indexes used and skipped, so the next build can
  start after them. A descriptor that derives from an extended key declared
  `XPUB_SHARED` is refused.
- Each transaction has one output and no change. It signals replacement, and
  its lock time is the as-of block. The fee is the plan's size times the
  feerate, rounded up, so the signed transaction pays at least the feerate.
- `--max-fee` is the most one transaction may pay. A group that would pay
  more is not built, and nor is one whose output would be dust, one whose
  target has no descriptor, or one the cost model cannot size. Standard
  error lists each with its code.

`--psbt-dir` must be empty or new. It gets one file per transaction, named
by rank, key group and number, such as `001-kg_57e04062e0c58da8-1.psbt`, and
`batch.json` with the as-of block, the indexes, and for each transaction
its inputs, fee, unsigned txid and the PSBT in Base64. Keep the batch to
yourself: unlike the report, it names your new addresses, and its PSBTs
name the fingerprints and derivation paths of your keys. It holds no
descriptor and no extended key.

Each PSBT carries the whole previous transaction of every input, checked
against its txid and the output the scan reported, and the scripts a signer
needs. The output carries its key origins, and so does every input whose
script comes from a descriptor or extended key of the scan: the fingerprint
and path of each key, and for P2TR also the internal key and the script
tree, so that a hardware signer finds its keys. An input from an address or
script given on its own carries none; the wallet that signs adds them from
its own descriptors.

The build asks the server for the history of every script it tries as a
destination and for the transactions it spends. The server then knows your
new addresses. Use your own server.

## Still missing

- `MEMPOOL_REVEAL`. Only confirmed history is read.
- `BARE_OTHER_KEY`. A bare script that is neither P2PK nor multisig is
  reported as `unknown`, never as safe.
- The fee saved by moving several key groups in one transaction (rule P5).
- Detection level 2 (a chain-wide index of revealed keys).

## Repository

- [`spec/exposure-taxonomy.md`](spec/exposure-taxonomy.md): the
  specification: exposure classes, reason codes, scenarios, migration
  targets, cost model, planning rules, unsigned transactions and report
  fields. [`spec/registry/`](spec/registry/) holds the migration targets as
  data, and [`spec/report.schema.json`](spec/report.schema.json) and
  [`spec/batch.schema.json`](spec/batch.schema.json) are the JSON Schemas
  of the report and the batch.
- [`spec/test-vectors/`](spec/test-vectors/): 19 exposure vectors from
  public mainnet outputs, pinned to block 978700, from the coinbase of
  block 1 to an output of witness version 2, the P2MR example address of
  BIP-360. The plan vectors check the cost model against 10 real inputs,
  from a P2PK spend in block 170 to a taproot key-path spend, and give 9
  sets of key groups their plan. The batch vectors are 10 batches of
  unsigned transactions with every build code and input kind. The raw
  transactions are in `fixtures/`.
- [`src/`](src/): the Rust library, which implements detection level 1 of
  the spec, and the `pq-exposure` command. The `esplora` and `electrum`
  features read a server, `descriptors` reads output descriptors and
  extended public keys and builds unsigned transactions, and `cli` is the
  command.
- [`tools/`](tools/): the three checkers, in Python with the standard
  library only, and `check_reports.py`, which validates reports and batches
  against the schemas.
- [`samples/`](samples/): sample reports, as JSON and as Markdown: the test
  vectors, a public test wallet, and the rewards of blocks 1 to 100.
- [`docs/scan.md`](docs/scan.md): the items, options, declarations and
  servers of a scan. [`docs/self-hosted.md`](docs/self-hosted.md): how to
  scan through your own Electrum server, and how to check it on a regtest
  node.
- [`CONTRIBUTING.md`](CONTRIBUTING.md): how the code is laid out, what the
  tests cover, and the checks a change passes.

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

The same program is in `examples/scan_one.rs`:

```bash
cargo run --example scan_one
```

`MemorySource::add_spend` takes the raw spending transaction. The scan accepts
a reveal only if the input carries bytes that hash to the commitment in the
scriptPubKey, so a source cannot make it report a reveal that is not in the
data.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT), at your option.
