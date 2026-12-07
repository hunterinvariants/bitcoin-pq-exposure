# Contributing

## Layout

The library is split by concern. The root of each module says what its parts
do; the parts are private and used through the root.

- `src/scan.rs`, `src/scan/`: the level 1 scan, in phases. `request` checks
  what was asked, `set` and `chain` read the history of the scan set, `entry`
  notes what descriptors and a script's own spends reveal, `sightings` links
  scripts through the keys seen (rules G2 and G3), `classify` gives each key
  group its class, `planning` connects the scan to the planner, and `summary`
  adds the totals. `report` holds the report types of spec section 12.
- `src/plan.rs`, `src/plan/`: the target registry, the feerate, input
  templates, sweep transactions with their fees, and the planning rules of
  spec section 11.
- `src/build.rs`, `src/build/`: unsigned transactions (spec section 13).
  `destination` reads the holder's descriptors and finds fresh indexes,
  `group` sizes a group's transactions and decides whether it is built,
  `psbt` writes and re-reads the PSBT, and `batch` holds the batch types.
- `src/render.rs`, `src/render/`: the Markdown report, one module per section.
- `src/esplora.rs`, `src/esplora/`: the Esplora backend: the HTTP client, the
  JSON it reads, and the history of one script.
- `src/electrum.rs`, `src/electrum/`: the Electrum backend. `rpc` holds the
  messages of the protocol, `net` the connection over TCP or TLS, `tls` the
  certificate checks, and `history` reads one script's history as of the
  block. `tests/common/electrum.rs` is the fake server the tests use, and
  `tests/common/regtest.rs` drives a regtest node for the opt-in tests.
- `src/script.rs`, `src/reveal.rs`, `src/taxonomy.rs`, `src/source.rs`,
  `src/input.rs`, `src/wallet.rs`: script parsing, reveal detection, classes
  and codes, the chain source interface, input lines, and descriptors.
- `src/bin/pq-exposure.rs`: the command-line tool. It parses arguments and
  calls the library; it holds no rules of its own.

A new rule of the spec goes into the module of its section, with a test. A
module that grows past a few hundred lines is split the same way.

## Tests

The tests run offline, without contacting a server.

- `tests/vectors.rs` scans every vector on its own and compares the result
  with the vector file. `tests/groups.rs` covers what needs more than one
  script: sibling scripts, keys seen in other outputs and inputs,
  declarations, the as-of block, input order and the guarantees the scan
  makes about its source.
- `tests/plan.rs` checks the cost model against real inputs and the plan
  against the plan vectors. `tests/build.rs` builds the batch vectors and
  compares every byte of every PSBT, and `tests/origins.rs` checks the key
  origins of inputs whose script comes from a descriptor.
- `tests/render.rs` writes the report of the vectors again and fails if one
  byte differs. `tests/schema.rs` checks that the JSON Schemas name the
  codes the library uses.
- `tests/wallet.rs` and `tests/accounts.rs` cover descriptors and extended
  public keys, `tests/input.rs` the input lines, and `tests/cli.rs` the
  command against a small Esplora server and a small Electrum server on
  this machine.
- `tests/esplora.rs` checks the Esplora client against canned answers, and
  `tests/electrum.rs` the Electrum client against a fake server, over TCP
  and TLS.

The Esplora and Electrum clients are behind their features, so `cargo test`
without features does not build them. `cargo test --all-features` does,
still without contacting a server.

The tests that need a server or a node run only with `--ignored`.
`tests/live_esplora.rs` scans the vector scripts on a real Esplora server:

```bash
PQ_ESPLORA_URL=https://blockstream.info/api cargo test --all-features --test live_esplora -- --ignored --nocapture
```

`tests/live_electrum.rs` does the same on an Electrum server, such as your
own. `tests/regtest_electrum.rs` checks a server in front of a regtest
node, and `tests/regtest_migration.rs` runs a whole migration on it: it
scans a wallet with exposed coins of four input types, writes the batch,
checks the key origins of each input against the node's wallet, has that
wallet sign it, and scans again to find nothing exposed. CI runs the
regtest tests on every push to `main` and every pull request.
[`docs/self-hosted.md`](docs/self-hosted.md) says how to run all of them.

## Checks

A change passes all of these:

```bash
cargo fmt --all -- --check
cargo clippy --all-features --all-targets -- -D warnings
cargo clippy --no-default-features --all-targets -- -D warnings
cargo test --all-features
cargo +1.82.0 test --all-features
```

`samples/test-vectors.json` and `.md` are the report of every vector, and
`tests/render.rs` fails when they change. A change that should not change the
report leaves them as they are. A change to the spec, the vectors or the
report format also passes:

```bash
python3 tools/check_vectors.py --offline spec/test-vectors/v0.1.json
python3 tools/check_plan.py
python3 tools/check_batch.py
python3 tools/check_reports.py samples/*.json spec/test-vectors/batch-v0.3.json
```

CI runs these four on every change. `check_vectors.py --offline` runs only
the checks that need no chain data. Without `--offline` it checks every claim
against an Esplora server, `https://blockstream.info/api` unless `--esplora`
names another. `check_plan.py` checks the registry and the plan vectors, and
with `--esplora URL` also fetches the transactions the vector inputs spend.
CI runs both against mainnet every Monday. `check_batch.py` checks the
indexes, the fees and every field of every PSBT of the batch vectors.
`check_reports.py` needs `pip install jsonschema`.

A change to `Cargo.toml` or `Cargo.lock` also passes `cargo deny check`
(cargo-deny 0.22.3). `deny.toml` says which licenses and sources are
accepted, and an advisory is ignored only with its reason written there.
`python3 tools/check_msrv.py` names every crate in `Cargo.lock` that needs
a newer Rust than the `rust-version` in `Cargo.toml`.
