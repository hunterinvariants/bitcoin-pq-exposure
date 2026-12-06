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
- `src/script.rs`, `src/reveal.rs`, `src/taxonomy.rs`, `src/source.rs`,
  `src/input.rs`, `src/wallet.rs`: script parsing, reveal detection, classes
  and codes, the chain source interface, input lines, and descriptors.
- `src/bin/pq-exposure.rs`: the command-line tool. It parses arguments and
  calls the library; it holds no rules of its own.

A new rule of the spec goes into the module of its section, with a test. A
module that grows past a few hundred lines is split the same way.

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
