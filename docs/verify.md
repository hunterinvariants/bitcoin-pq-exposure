# Check it yourself

Every result of the scanner can be checked without trusting it: by the
tests, by three checkers written apart from the library, by sample reports
the tests write again byte for byte, and against mainnet. This page has the
commands and what each one prints.

Needs Rust 1.82 or newer and Python 3. The first three checks need no
network.

## The tests

```bash
cargo test --all-features
```

Without `--all-features`, only the tests that need no optional feature run.
Those that need a live server or a regtest node run only with `--ignored`.
CI runs the regtest tests on every change, against Fulcrum in front of
Bitcoin Core. One of them scans a wallet with exposed coins on a regtest
node, writes the batch, checks the key origins of each input against the
node's wallet, has that wallet sign it, and scans again to find nothing
exposed. [`self-hosted.md`](self-hosted.md#check-your-server) says how to
run them against your own node.

## Three checkers

```bash
python3 tools/check_vectors.py --offline spec/test-vectors/v0.1.json
python3 tools/check_plan.py
python3 tools/check_batch.py
```

Each is written apart from the library, in Python with the standard library
only. They end with `19 vectors, 0 failed`, `27 of 27 passed` and `22 of 22
passed`.

- `check_vectors.py` checks what the exposure vectors claim, from the raw
  transactions in `spec/test-vectors/fixtures/`.
- `check_plan.py` computes every size, fee and plan of the plan vectors
  again.
- `check_batch.py` reads every PSBT of the batch vectors with its own parser
  and applies the rules of spec section 13.

## A report in, a plan out

[`samples/`](../samples/) holds three scans, each with its input, the report
as JSON and as Markdown, and the plan. In
[`samples/test-vectors.md`](../samples/test-vectors.md) every key group shows
its class, its reasons and the transaction that proves them, the plan action
with its code, and every migration option with its size and fee.
`tests/render.rs` writes that report again from the vector file and fails if
one byte differs.

## Against mainnet

```bash
python3 tools/check_vectors.py spec/test-vectors/v0.1.json
```

This checks the 19 vectors against the chain as of block 978700, through
`https://blockstream.info/api`, and ends with `19 vectors, 0 failed`.

```bash
cargo run --features cli -- scan --esplora https://blockstream.info/api --feerate 5 --format markdown \
  'wpkh([73c5da0a/84h/0h/0h]xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V/<0;1>/*)'
```

This scans account 0 of the BIP-84 test wallet, whose seed is public: its
used keys are all exposed, each with the transaction that showed it.
[`samples/bip84-test-wallet.md`](../samples/bip84-test-wallet.md) is the same
scan at block 978844.
