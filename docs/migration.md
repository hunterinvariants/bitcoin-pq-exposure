# Plan a migration

`pq-exposure scan` can plan how to move the coins whose keys are exposed,
and write the moves as unsigned transactions for the wallet that holds the
keys to check and sign. The tool needs no private key. This page
describes the plan, its targets and the build;
[`scan.md`](scan.md) describes the scan itself.

## The plan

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
published as [`spec/registry/2026-12.json`](../spec/registry/2026-12.json).
Proposed output types such as BIP-360 are listed for information and never
chosen. `--registry FILE` plans with a newer registry file instead. A
registry version starts with its year and month, and a file of an earlier
month than the built-in registry is refused.

## Unsigned transactions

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
new addresses. Use your own server, as [`self-hosted.md`](self-hosted.md)
describes.

CI runs a whole migration on a regtest node on every change: a scan of a
wallet with exposed coins of four input types, the batch, a check of the
key origins of each input, the node's wallet signing it, and a scan that
finds nothing exposed. [`CONTRIBUTING.md`](../CONTRIBUTING.md#tests) names
the test.
