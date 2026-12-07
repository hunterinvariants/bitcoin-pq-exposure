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

**The tests.** 154 tests pass. Five more need a live server or a regtest node
and run only with `--ignored`. CI runs the three regtest tests on every change,
against Fulcrum in front of Bitcoin Core. Without `--all-features`, only the 82
that need no optional feature run.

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

## Current status

- [`spec/exposure-taxonomy.md`](spec/exposure-taxonomy.md): exposure classes,
  reason codes, scenarios, migration-target registry, cost model, planning
  rules, unsigned transactions and report fields.
- [`spec/registry/2026-12.json`](spec/registry/2026-12.json): the migration
  targets, as data. [`spec/report.schema.json`](spec/report.schema.json) and
  [`spec/batch.schema.json`](spec/batch.schema.json): JSON Schemas for the
  report and the batch.
- [`spec/test-vectors/v0.1.json`](spec/test-vectors/v0.1.json): 19 test
  vectors built from public mainnet outputs, pinned to block 978700. The raw
  transactions of the evidence and of the example UTXOs are in
  `spec/test-vectors/fixtures/`. They range from
  the coinbase of block 1 to an output of witness version 2, the P2MR example
  address of BIP-360.
- [`spec/test-vectors/plan-v0.2.json`](spec/test-vectors/plan-v0.2.json): the
  cost model checked against 10 real mainnet inputs, from a P2PK spend in
  block 170 to a Taproot key-path spend, and 9 sets of key groups with the
  plan they get.
- [`spec/test-vectors/batch-v0.3.json`](spec/test-vectors/batch-v0.3.json):
  10 batches of unsigned transactions, built from real mainnet outputs, with
  every build code and every input kind of the plan vectors.
- [`src/`](src/): a Rust library that implements detection level 1 of the
  spec: script parsing, reveal detection, key groups, classes, reasons, flags,
  scenario outcomes, and the migration plan with its sizes and fees. The
  `esplora` feature reads an Esplora server, the `electrum` feature reads an
  Electrum server, the `descriptors` feature reads output descriptors and
  extended public keys and builds unsigned transactions, and the `cli`
  feature is the `pq-exposure scan` command.
- [`docs/self-hosted.md`](docs/self-hosted.md): how to scan through your own
  Electrum server.
- [`samples/`](samples/): sample reports, as JSON and as Markdown: the test
  vectors, a public test wallet, and the rewards of blocks 1 to 100.
- [`tools/check_vectors.py`](tools/check_vectors.py): checks that every claim
  in the vector file is backed by chain data. Python 3, standard library only.
- [`tools/check_plan.py`](tools/check_plan.py): checks the registry and the
  plan vectors, with its own reading of the cost model. Standard library only.
- [`tools/check_batch.py`](tools/check_batch.py): checks the batch vectors,
  with its own reading of section 13 and its own PSBT parser. Standard
  library only. [`tools/check_reports.py`](tools/check_reports.py) validates
  reports and batches against the schemas.

## Still missing

- `MEMPOOL_REVEAL`. Only confirmed history is read.
- `BARE_OTHER_KEY`. A bare script that is neither P2PK nor multisig is
  reported as `unknown`, never as safe.
- The fee saved by moving several key groups in one transaction (rule P5).
- Detection level 2 (a chain-wide index of revealed keys).

## Run the tests

Needs Rust 1.82 or newer.

```bash
cargo test --all-features
```

The tests run offline. `tests/vectors.rs` scans every vector on its own and
compares the result with the vector file. `tests/groups.rs` covers what needs
more than one script: sibling scripts, keys seen in other outputs and inputs,
declarations, the as-of block and input order. `tests/plan.rs` checks the
cost model against real inputs and the plan against the plan vectors.
`tests/build.rs` builds the batch vectors and compares every byte of every
PSBT.

[`CONTRIBUTING.md`](CONTRIBUTING.md) describes how the code is laid out and
the checks a change passes.

## Scan addresses

```bash
cargo run --features cli -- scan --esplora https://blockstream.info/api bc1q...
```

An item is a mainnet address, `script:` and the scriptPubKey in hex, or a
wallet (next section).
`--input FILE` reads one item per line, and `--input -` reads standard input.
Blank lines and lines starting with `#` are skipped. `--delay-ms` is the pause
before each request (500 by default) and `--max-pages` is how many history
pages to read before stopping (40 by default).

For a script with one key the scan also reads the other scripts of its key
hash: P2PKH, P2WPKH and P2SH-P2WPKH, up to three more lookups. For a P2PK
script these are the scripts over the hash of its key. What they hold is
reported with the key group, apart from the scan set.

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
- Each unspent output the server lists is read from the transaction that
  created it, which is checked against its txid: the output must be there,
  pay to the script and have the value listed. That is one request more for
  each such transaction.

The Esplora client is behind the `esplora` feature. `cargo test` without
features does not build it. `cargo test --all-features` does, still without
contacting a server. To scan the vector scripts on a real server:

```bash
PQ_ESPLORA_URL=https://blockstream.info/api cargo test --all-features --test live_esplora -- --ignored --nocapture
```

## Scan through your own server

```bash
cargo run --features cli -- scan --electrum tcp://127.0.0.1:50001 bc1q...
```

`--electrum` reads an Electrum server, such as your own electrs or Fulcrum,
at `tcp://HOST:PORT`, or `ssl://HOST:PORT` for TLS. For a self-signed
certificate, `--electrum-cert-sha256` gives its fingerprint. Every other
option works as with `--esplora`, with two differences:

- `--max-txs` is how many transactions of one script's history are read to
  find its first spend and check its unspent outputs (1000 by default), or
  the whole history up to the as-of block with Fulcrum. If that is not
  enough, the scan stops and names the script. It does not guess.
- `--delay-ms` is the pause before each group of requests (0 by default).

Each history is read as of the as-of block, also when blocks arrive during
the scan, and the evidence for a spent script is its earliest spend. None
of the limits of the Esplora backend above applies. The server is trusted
for what is confirmed; every transaction it sends is checked against its
txid, and every unspent output it lists against the transaction that
created it.

[`docs/self-hosted.md`](docs/self-hosted.md) describes the server to run,
how to reach it from another machine, and its limits. In short: the node
must not be pruned, and Fulcrum cuts its lists at `max_history` without
saying so. The scanner reads around the cuts, or stops with an error that
names `max_history`. `tests/electrum.rs` checks the client against a fake
server, `tests/live_electrum.rs` scans the vector scripts on your own, and
`tests/regtest_electrum.rs` checks a server in front of a regtest node.

## Scan a wallet

An item can also be an output descriptor or an extended public key. This is
account 0 of the BIP-84 test wallet, whose seed is public:

```bash
cargo run --features cli -- scan --esplora https://blockstream.info/api \
  'wpkh([73c5da0a/84h/0h/0h]xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V/<0;1>/*)'
```

- A descriptor is read as written. `<0;1>` stands for the receive and the
  change path.
- A `zpub` stands for `wpkh(KEY/<0;1>/*)` and a `ypub` for
  `sh(wpkh(KEY/<0;1>/*))`. An `xpub` does not say which script type it is
  used with. On its own it stands for `pkh()`, `sh(wpkh())`, `wpkh()` and
  `tr()`, unless a key origin such as `[73c5da0a/84h/0h/0h]` in front of it
  names the purpose (44, 49, 84 or 86).
- Along each path the tool derives scripts in order and looks each one up,
  until `--gap` scripts in a row (20 by default) have never received
  anything. Unused scripts are left out of the report.
- Multisig descriptors such as `wsh(sortedmulti(2,...))` work the same way.
  The report then knows the scripts behind the addresses and states how many
  keys each one needs.
- Private keys are refused. So are hardened steps after the key, which a
  public key cannot derive.
- An error names the argument or the line, not the text in it: text that
  cannot be read may still be secret, such as seed words or a key with a
  typo.

Scripts are derived on this machine. The server is asked about single
scripts and never sees the descriptor or the key. It does see which scripts
are looked up together, so scanning through someone else's server tells that
server which addresses belong to one wallet. Use your own server for a
wallet that matters (see above).

The report names each wallet by an account id such as `acct_a829a399a7e73ff4`,
a hash of its first scripts, never the key. Standard error shows which input
each id belongs to.

## Declarations

Exposure the chain cannot show can be declared (spec section 5.3). In an
input file, a `declare` line applies to the item above it:

```text
# wallet.txt
wpkh([73c5da0a/84h/0h/0h]xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V/<0;1>/*)
declare XPUB_SHARED
bc1qnjg0jd8228aq7egyzacy8cys3knf9xvrerkf9g
declare DECLARED_OTHER posted in a forum thread
```

`--declare CODE` applies to everything scanned. The codes are `XPUB_SHARED`,
`SIGNED_MESSAGE`, `LN_CHANNEL_ANNOUNCED`, `FORK_CHAIN_SPEND`,
`BROADCAST_UNCONFIRMED` and `DECLARED_OTHER`, which needs a note after the
code.

## Read the report

The report is JSON, as the specification defines it. `--format markdown`
prints the same report for people to read instead, and `--markdown FILE`
writes it to a file next to the JSON, from the same scan:

```bash
cargo run --features cli -- scan --esplora https://blockstream.info/api \
  --input wallet.txt --markdown report.md > report.json
```

The readable report starts with the totals per class, then lists every key
group with the transaction that proves its class, explains each code that
occurs, and ends with what the scan cannot see. See [`samples/`](samples/).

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

`tests/regtest_migration.rs` goes all the way on a regtest node: it scans a
wallet with exposed coins of four input types, writes the batch, checks the
key origins of each input against the node's wallet, has that wallet sign
it, and scans again to find nothing exposed. CI runs it on every change;
[`docs/self-hosted.md`](docs/self-hosted.md) says how to run it yourself.

The build asks the server for the history of every script it tries as a
destination and for the transactions it spends. The server then knows your
new addresses. Use your own server.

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

## Check the vector files

```bash
python3 tools/check_vectors.py spec/test-vectors/v0.1.json
```

```bash
python3 tools/check_vectors.py --offline spec/test-vectors/v0.1.json
```

The first form reads from an Esplora-compatible backend (default
`https://blockstream.info/api`, change it with `--esplora`). The second runs
only the checks that need no chain data. Every Monday, CI runs the first
form and `check_plan.py --esplora` against mainnet.

```bash
python3 tools/check_plan.py
```

checks the registry and the plan vectors offline. With `--esplora URL` it
also fetches the transactions the vector inputs spend.

```bash
python3 tools/check_batch.py
```

checks the batch vectors offline: the indexes, the fees and every field of
every PSBT.

```bash
python3 tools/check_reports.py samples/*.json spec/test-vectors/batch-v0.3.json
```

validates the reports and the batches against the schemas. It needs
`pip install jsonschema`.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT), at your option.
