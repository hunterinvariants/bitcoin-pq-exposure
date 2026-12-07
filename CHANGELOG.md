# Changelog

The changes in each version of pq-exposure. The specification has versions
of its own; a report names the one it follows in `spec_version`.

## Unreleased

Reports still follow spec 0.5.0.

- `--registry FILE` refuses a registry older than the built-in registry
  `2026-12`, as `docs/migration.md` says it takes a newer one. A registry
  version starts with its year and month; a file whose version does not is
  refused too. It took a file of any version.
- `Registry::check_replaces` makes the same check for the library.

## 0.5.2

Reports still follow spec 0.5.0.

- A transaction from a server that does not decode is a backend error that
  names its txid, the request and the script whose history needed it. It
  was `cannot decode transaction` without them.
- A backend error names a script longer than 34 bytes, such as a P2PK or a
  bare multisig script, by its first 16 and last 4 bytes. It repeated the
  whole script, 134 characters for an uncompressed P2PK script.
- Every public type, field, variant and function of the library has
  documentation, and a missing one fails the CI.
- The README starts with what the tool does, a quick start and why it is
  needed. The steps that check the results are in `docs/verify.md`.
- `tools/check_reports.py` checks a case of the batch vectors, made for
  spec 0.3.0, as a batch of the current version, as the tests do. It
  rejected all ten cases since spec 0.4.0. CI now runs it, `check_plan.py`
  and `check_batch.py` on every change.

## 0.5.1

Only Cargo.lock changes; reports still follow spec 0.5.0.

- serde_json is at 1.0.157, which fixes RUSTSEC-2026-0649 and
  RUSTSEC-2026-0650. Builds with `--locked` use it.

## 0.5.0

Spec 0.5.0 defines `BARE_OTHER_KEY`.

- A bare script without a shape of its own that has a valid key right
  before `OP_CHECKSIG` or `OP_CHECKSIGVERIFY`, or in an `m <key>… n`
  sequence before `OP_CHECKMULTISIG` or `OP_CHECKMULTISIGVERIFY`, is
  `at_rest_by_type` with `BARE_OTHER_KEY`; it was `unknown` with
  `UNPARSED_SCRIPT`. Its keys expose the hashed scripts of the same keys in
  the scan set, it takes declarations, and its sweep has no size.
  `tools/check_vectors.py` applies the same rule.

## 0.4.0

Spec 0.4.0 reports what the scripts outside the scan set hold, and gives
the inputs of a PSBT the key origins of their account. Input, errors and
server answers are checked more strictly.

- An error about an item no longer repeats it. Text that cannot be read
  may still be secret, such as seed words or a key with a typo; the error
  names the argument or the line. Descriptor errors leave out the words
  of the descriptor.
- A long word in the input is refused at once. Only words as long as a
  key are decoded as base58, whose time grows with the square of the
  length, and a descriptor with a word longer than 130 characters, more
  than any key, is refused before it is parsed.
- A source that lists more than 21 million bitcoin as unspent, or one
  output twice, is refused. The amounts of the report are sums over these
  outputs; a value near the largest number stopped the tool in a debug
  build and could wrap in a release build.
- Electrum: each unspent output that `listunspent` names is checked
  against the transaction that created it. The output must be there, pay
  to the script, have the value listed, and not be spent in a block the
  scan read. These transactions count towards `--max-txs`.
- Esplora: the same check, with one request for each transaction that
  created a listed output. An output the history pages show spent is
  refused. Every txid the server sends must be 64 hex digits before it is
  used in a request or the report.
- Text a server sends, such as its name, its error messages or a value
  that does not parse, is shown without control characters and cut to 200
  characters, so that it cannot rewrite the terminal. The tool prints its
  errors the same way. `source::server_text` is the filter.
- Electrum: the answers to one group of requests must arrive within 300
  seconds, all of them. Until now each read could take 300 seconds, so a
  server sending a byte at a time could hold the scan for good.
- Coins on a sibling script of a key hash that is not in the scan set
  are reported. The scan read those scripts already, for the keys their
  spends show, and dropped what they hold. It now appears with the key
  group under `outside_scan_set`, in `outputs` marked `outside_scan_set`,
  and in `summary.outside_scan_set`, apart from the totals of the scan set
  and from the plan. Reports follow spec 0.4.0.
- The sibling scripts of a P2PK script's key, P2PKH, P2WPKH and
  P2SH-P2WPKH over the hash of the key as the script encodes it, are read
  too, and so are those of a P2SH-P2WPKH script whose own spend shows its
  redeem script. The keys of many early P2PK block rewards hold coins on
  their P2PKH addresses.
- A key group that holds coins outside the scan set gets the plan code
  `OUTSIDE_SCAN_SET`, whatever its action. The plan leaves those coins
  out, since the signer may not know their scripts; scanning them with the
  rest brings them into the plan.
- The Markdown report shows coins outside the scan set in the summary, in
  the plan and with each key group, apart from the scan set's totals.
- Four test vectors name outputs on other scripts of their key, which a
  scan of the vector alone reports outside the scan set. The vector checker
  proves from the transactions that each pays such a script, and the vector
  sample shows those that are not vectors themselves.
- Each input of a PSBT whose script comes from a descriptor or extended
  key of the scan carries the origins of its keys: the fingerprint and
  derivation path of each key, and for P2TR also the internal key, the
  merkle root and the leaf scripts. A hardware signer finds its keys by
  them without a wallet in front of it. An input from an address or script
  given on its own carries none, nor does one with an uncompressed key,
  which a PSBT cannot name. Library: `AccountScript` and `Coin` have a new
  field, `descriptor`.
- `tests/regtest_migration.rs` checks the key origins of every input
  against the wallet of the node that signs: the key, the fingerprint and
  the path must be those the wallet derives the script from, and a P2TR
  input names its internal key with no script tree.
- CI runs the regtest tests on every push to `main` and every pull
  request: Fulcrum 2.1.4 with `max_history = 1000` in front of Bitcoin
  Core 32.1, on a new chain, both downloaded at a pinned SHA-256.
- The README is shorter. `docs/scan.md` describes the items, options,
  declarations and servers of a scan, `docs/migration.md` the plan and the
  unsigned transactions, and CONTRIBUTING.md what the tests cover.

## 0.3.0

Spec 0.2.0 adds migration targets, costs and the plan, and spec 0.3.0
unsigned transactions.

- `render::markdown` writes the report for people to read: totals per
  class, every key group with the transactions that prove its class, the
  codes that occur, and what the scan cannot see. `--format markdown`
  prints it, `--markdown FILE` writes it next to the JSON.
- Sample reports from mainnet in `samples/`: the public BIP-84 test wallet
  and the rewards of blocks 1 to 100, each with its input.
  `samples/test-vectors.*` is the report of all vectors in one scan.
- The migration targets are published as data in
  `spec/registry/2026-12.json`.
- The `plan` module sizes every input kind, fills transactions up to the
  standard weight, computes fees and plans a set of key groups.
- Given `--feerate`, the scan lists the migration options of every key
  group with coins, gives each group an action and ranks the sweeps.
  `--registry FILE` reads a newer registry. The Markdown report starts with
  the plan.
- `spec/test-vectors/plan-v0.2.json` with `tools/check_plan.py`, and
  `spec/report.schema.json` with `tools/check_reports.py`.
- The `build` module, behind the `descriptors` feature, turns the sweeps of
  a plan into PSBTs. Destinations come only from the holder's watch-only
  descriptors, each key group is built whole or not at all, and every
  transaction stays under a fee cap. Nothing is signed.
- `scan_with_data` returns what a build needs next to the report, and a
  `TransactionSource` gives the raw transaction behind an outpoint.
- `pq-exposure scan --to DESCRIPTOR --psbt-dir DIR` writes one `.psbt` file
  per transaction and `batch.json`. `--max-fee` caps the fee of each
  transaction, `--to-start` sets the first index.
- `spec/test-vectors/batch-v0.3.json` with `tools/check_batch.py`, and
  `spec/batch.schema.json`.
- The `electrum` feature reads script histories and transactions from an
  Electrum server such as electrs or Fulcrum. Each history is read as of
  the block the scan connected at. A history longer than the limit is an
  error, never "never spent". Every transaction is checked against its
  txid.
- Connections over TCP, or TLS checked against the public roots or a pinned
  certificate of any X.509 version. Requests go in groups of up to 50.
- `pq-exposure scan --electrum tcp://HOST:PORT` or `ssl://HOST:PORT`, with
  `--electrum-cert-sha256` and `--max-txs`. Exactly one of `--esplora` and
  `--electrum` is required.
- `docs/self-hosted.md` describes how to run your own server and reach it,
  and its limits.
- Fulcrum cuts its lists at its `max_history` setting without saying so.
  From Fulcrum, the scan reads every transaction of a history up to the
  as-of block, works out the unspent outputs itself, and checks an empty
  history against `blockchain.scripthash.get_first_use` (Fulcrum 1.9.6 or
  later). A history Fulcrum has emptied is an error that names
  `max_history`.
- `tests/live_electrum.rs` scans the vector scripts on a server you name,
  `tests/regtest_electrum.rs` checks a server in front of a regtest node,
  also with lists longer than the server's limit.
- `tests/regtest_migration.rs` runs a whole migration on a regtest node:
  the scan of a wallet with exposed coins of four input types, the batch,
  signing in the node's wallet, and a second scan that finds nothing
  exposed.
- The scan, the report writer and the Esplora backend are split into
  modules. `cargo fmt` passes, and `CONTRIBUTING.md` describes the layout.

## 0.2.0

- A scan request can name accounts: the scripts derived from one descriptor
  or extended public key. Key groups list their accounts, a declaration can
  target an account, and a script a descriptor names is no longer
  `SCRIPT_UNKNOWN`.
- The `descriptors` feature reads output descriptors and extended public
  keys (xpub, ypub, zpub) and derives their scripts on this machine, up to a
  gap limit of unused scripts. A chain source never sees a descriptor or a
  key. Private keys and hardened steps are refused.
- `pq-exposure scan` takes descriptors and extended keys as items, `--gap`
  for the gap limit, `declare` lines in an input file and `--declare` for
  everything scanned. Text with a private key in it is refused without being
  repeated.
- `tools/check_vectors.py` checks a never-spent vector as of its block: a
  spend in a later block no longer fails it.
- The Esplora client asks again for a block height that is not found yet.
  Shortly after a new block, a server behind a shared address can report a
  tip that the next server does not know.

## 0.1.0

The exposure taxonomy (spec 0.1.0) with test vectors from mainnet outputs
and their checker. The level 1 scan of addresses and scripts, an Esplora
backend, and `pq-exposure scan`.
