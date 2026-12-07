# Scan

`pq-exposure scan` reads the chain through a server and reports, for each
key of the scan, whether it is exposed and why. This page describes the
items it takes, the declarations, the servers it reads and their limits,
and the report. [`migration.md`](migration.md) describes the plan and the
unsigned transactions.

## Items

```bash
cargo run --features cli -- scan --esplora https://blockstream.info/api bc1q...
```

An item is a mainnet address, `script:` and the scriptPubKey in hex, or a
wallet (next section). `--input FILE` reads one item per line, and
`--input -` reads standard input. Blank lines and lines starting with `#`
are skipped.

For a script with one key the scan also reads the other scripts of its key
hash: P2PKH, P2WPKH and P2SH-P2WPKH, up to three more lookups. For a P2PK
script these are the scripts over the hash of its key. What they hold is
reported with the key group, apart from the scan set.

## Wallets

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
wallet that matters (see [Servers](#servers)).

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

## Servers

There is no default server. A request to someone else's backend tells that
server which addresses belong together.

### Esplora

`--esplora URL` reads an Esplora server, such as
`https://blockstream.info/api`. `--delay-ms` is the pause before each
request (500 by default) and `--max-pages` is how many history pages to
read before stopping (40 by default).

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

### Electrum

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
of the limits of the Esplora backend applies. The server is trusted for
what is confirmed; every transaction it sends is checked against its txid,
and every unspent output it lists against the transaction that created it.

[`self-hosted.md`](self-hosted.md) describes the server to run, how to
reach it from another machine, and its limits. In short: the node must not
be pruned, and Fulcrum cuts its lists at `max_history` without
saying so. The scanner reads around the cuts, or stops with an error that
names `max_history`.

## The report

The report is JSON, as the specification defines it. `--format markdown`
prints the same report for people to read instead, and `--markdown FILE`
writes it to a file next to the JSON, from the same scan:

```bash
cargo run --features cli -- scan --esplora https://blockstream.info/api \
  --input wallet.txt --markdown report.md > report.json
```

The readable report starts with the totals per class, then lists every key
group with the transaction that proves its class, explains each code that
occurs, and ends with what the scan cannot see. See
[`samples/`](../samples/).
