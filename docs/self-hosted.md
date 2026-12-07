# Scan through your own server

`pq-exposure scan --electrum` reads chain data from an Electrum server. This
guide is for running that server yourself, next to your own Bitcoin node,
and pointing the scanner at it.

## Why your own server

Whoever answers the scan's requests learns which scripts are asked about
together, and so which addresses belong to one holder. A build of unsigned
transactions also asks about the new addresses the coins will move to. On
your own server that knowledge stays with you.

The scanner derives every script on your machine. It sends the server:

- script hashes: the SHA-256 of each scriptPubKey, in reversed byte order,
  as the Electrum protocol defines them;
- transaction ids, for the transactions it needs to read;
- one block height, to check the as-of block at the end.

It never sends a descriptor, an extended public key or a private key.

## What you need

- Bitcoin Core, fully synced and not pruned.
- An Electrum server that indexes every script on the chain: electrs or
  Fulcrum. ElectrumX serves the same protocol, but this guide does not
  describe its setup.

A server that indexes only the wallets configured in it, such as Electrum
Personal Server, does not work: it knows nothing about the other scripts a
scan asks for, so the scan would be incomplete.

### electrs

Settings from the electrs documentation (`doc/config.md` and `doc/usage.md`
in its repository) that matter here:

- Bitcoin Core runs with `-server=1 -rest=1 -prune=0`. Pruning must be
  disabled. `txindex` is allowed but not needed.
- electrs listens on `127.0.0.1:50001` unless told otherwise. The setting
  is `electrum_rpc_addr` in the configuration file, `--electrum-rpc-addr`
  on the command line, or `ELECTRS_ELECTRUM_RPC_ADDR` in the environment.
- electrs does not offer TLS itself. Its documentation puts a TLS proxy in
  front of it, or a tunnel (see below).
- electrs serves the whole history of a script, however long. Version
  0.12.1 accepts `--index-lookup-limit`, but does not use it.

### Fulcrum

Settings from the Fulcrum `README.md` and `doc/fulcrum-example-config.conf`:

- Bitcoin Core runs with `txindex=1` and must not be pruned.
- `tcp` sets the plain listener. It is `0.0.0.0:50001` unless set, which
  accepts connections from other machines. Set `tcp = 127.0.0.1:50001` if
  you reach the server through a tunnel.
- `ssl` sets a TLS listener, such as `ssl = 0.0.0.0:50002`, together with
  `cert` and `key`, the paths of the certificate and its key in PEM format.
- `max_history` limits the lists Fulcrum serves for one script. It is
  125000 unless set, and at least 1000. Fulcrum cuts a longer list without
  saying so: the history of a script with more transactions is empty, a
  history that the mempool takes over the limit loses its mempool part, and
  the list of unspent outputs of a script with more of them loses its
  confirmed part. The scanner does not rely on the lists that can be cut
  (see [What the scan reads](#what-the-scan-reads)), and stops with an
  error that names `max_history` when a history is empty because of it.
  Raise the limit before you scan a script with a longer history, such as a
  busy service's deposit address.
- The scanner needs `blockchain.scripthash.get_first_use`, which Fulcrum
  has since version 1.9.6.

## Connect

On the machine that runs the server:

```bash
cargo run --features cli -- scan --electrum tcp://127.0.0.1:50001 bc1q...
```

Every other option of `scan` works as with `--esplora`. Standard error
first names the server software and the block the scan is read at.

### From another machine

Prefer a tunnel to opening the server's port. With SSH:

```bash
ssh -N -L 50001:127.0.0.1:50001 user@node
```

and then `--electrum tcp://127.0.0.1:50001` on your machine. When both
ends run OpenSSH 9.0 or newer, the tunnel's default key exchange combines a
post-quantum algorithm with X25519, so a recording of the tunnel does not
show the scripts to an attacker who later has a quantum computer. The TLS
section below says why that matters. `ssh -v` names the key exchange in
its line `kex: algorithm:`: `sntrup761x25519-sha512@openssh.com`, or
`mlkem768x25519-sha256`, the default from OpenSSH 10.0 on.

The scanner has no proxy support, so it cannot reach a `.onion` address on
its own.

### TLS

`ssl://HOST:PORT` connects with TLS. With nothing else given, the server
must present a certificate from a public authority for `HOST`, as a web
server does.

A home server usually has a self-signed certificate. Give its SHA-256
fingerprint instead:

```bash
cargo run --features cli -- scan --electrum ssl://node.local:50002 \
  --electrum-cert-sha256 AB:CD:...:EF bc1q...
```

Read the fingerprint on the server, from the certificate file, not over the
network:

```bash
openssl x509 -in server-cert.pem -noout -fingerprint -sha256
```

The part after `=` is the fingerprint, with or without the colons. The
scanner then accepts exactly that certificate. It does not check the name,
the dates or the X.509 version in it, but the server must still hold the
certificate's key. A certificate made with `openssl x509 -req`, as the
ElectrumX guide does, is of version 1, and works as well. When the
certificate is replaced, the fingerprint changes with it.

The TLS key exchange uses elliptic curves (P-384, X25519 or P-256), which
are not post-quantum. Someone who records the connection today could read
it once they have a quantum computer, and learn which scripts you asked
about. The holdings of those scripts are public anyway; their link to you
is what a recording would add. On a network you do not control, use an SSH
tunnel as above.

## What the scan reads

At the start, the scanner agrees on protocol version 1.4 with the server
and takes the server's tip as the as-of block. It refuses a server that
does not speak 1.4.

For each script it asks for the unspent outputs and the history, then the
transactions it needs to find the first spend. Each script's history is
read as of the as-of block, also when blocks arrive during the scan: an
output spent after the as-of block, in a block or in the mempool, is still
reported unspent. At the end the scanner reads the header at the as-of
height again and fails if it changed, which means the chain was
reorganised during the scan.

With Fulcrum, the scanner does not ask for the unspent outputs. It reads
every transaction of the history up to the as-of block and finds the
unspent outputs and the first spend in them. When Fulcrum answers an empty
history, the scanner asks for the script's first use, which Fulcrum reads
without `max_history`. If a transaction at or before the as-of block paid
to the script, the history was cut, and the scan ends with an error.

The server is trusted for what it says is confirmed and at which height.
Every transaction it sends is checked against its txid, so it cannot change
a transaction's content. Every unspent output it lists is checked against
the transaction that created it: the output must be there, pay to the
script, have the value listed, and not be spent in a block the scanner
read.

Options:

- `--max-txs` (1000 unless given) is how many transactions of one script's
  history are read, at most, to find its first spend and to check the
  unspent outputs the server lists. With Fulcrum it limits the whole
  history up to the as-of block. If the spend is not among
  them, or the history is longer, the scan ends with an error that names
  the script and the counts. Raise the limit and scan again. The scanner
  never reports a script as never spent because it stopped reading.
- `--delay-ms` (0 unless given) is a pause before each group of requests.
  Requests are sent in groups of up to 50.

## Check your server

`cargo test --all-features` checks the client against a fake server, in
memory and on a local socket. To scan the test vectors against your own
server:

```bash
PQ_ELECTRUM_URL=tcp://127.0.0.1:50001 cargo test --all-features --test live_electrum -- --ignored --nocapture
```

For an `ssl://` server with a self-signed certificate, also set
`PQ_ELECTRUM_CERT_SHA256` to its fingerprint. The test scans each vector
script on its own and compares the class with the vector file, as
`live_esplora` does for an Esplora server. A script whose history is longer
than the client reads is counted as a limit, not as a failure. It passes on
mainnet against a public ElectrumX 2.0.1 server, over TLS with a pinned
certificate of version 1.

To check a server, or a new version of one, before you rely on it, run it
on a regtest node. With electrs:

```bash
mkdir -p /tmp/pq-regtest
bitcoind -regtest -daemon -datadir=/tmp/pq-regtest -server -rest -txindex -fallbackfee=0.0002
bitcoin-cli -regtest -datadir=/tmp/pq-regtest generatetodescriptor 1 'raw(51)'
electrs --network regtest --daemon-dir /tmp/pq-regtest --db-dir /tmp/pq-regtest/electrs
PQ_REGTEST_DATADIR=/tmp/pq-regtest PQ_ELECTRUM_URL=tcp://127.0.0.1:60401 PQ_ELECTRUM_MAX_HISTORY=1000 cargo test --all-features --test regtest_electrum -- --ignored --nocapture --test-threads 1
PQ_REGTEST_DATADIR=/tmp/pq-regtest PQ_ELECTRUM_URL=tcp://127.0.0.1:60401 cargo test --all-features --test regtest_migration -- --ignored --nocapture
```

The block before electrs starts is needed: on a new chain, electrs 0.12.1
waits for the first block, and stops if a client asks for the tip while it
reads it.

With Fulcrum, in front of the same `bitcoind`, with its smallest
`max_history`:

```bash
mkdir -p /tmp/pq-regtest/fulcrum
printf 'datadir = /tmp/pq-regtest/fulcrum\nbitcoind = 127.0.0.1:18443\nrpccookie = /tmp/pq-regtest/regtest/.cookie\ntcp = 127.0.0.1:50001\nmax_history = 1000\n' > /tmp/pq-regtest/fulcrum.conf
Fulcrum /tmp/pq-regtest/fulcrum.conf
PQ_REGTEST_DATADIR=/tmp/pq-regtest PQ_ELECTRUM_URL=tcp://127.0.0.1:50001 PQ_ELECTRUM_MAX_HISTORY=1000 cargo test --all-features --test regtest_electrum -- --ignored --nocapture --test-threads 1
PQ_REGTEST_DATADIR=/tmp/pq-regtest PQ_ELECTRUM_URL=tcp://127.0.0.1:50001 cargo test --all-features --test regtest_migration -- --ignored --nocapture
```

The tests make their own transactions in new wallets of the node. The
first builds address reuse with every wallet address type, a spend in the
block that pays, P2PK and bare multisig outputs, and spends and payments
after the block it reads at, in blocks and in the mempool. It compares the
history of every script its transactions touch with what the blocks hold,
then reorganises the chain and expects the check of the as-of block to
fail. The second builds, in about 2000 transactions, a script with more
transactions than `PQ_ELECTRUM_MAX_HISTORY`, one with more unspent outputs,
and one whose mempool takes its history over it. Each history must equal
what the blocks hold, or be refused with an error that names
`max_history`; with Fulcrum, the test also checks that each of the three
lists is cut.

`regtest_migration` runs a whole migration. The holder's wallet reuses a
P2PKH, a P2SH-P2WPKH and a P2WPKH address and is paid to a taproot
address. The scan reads the wallet's descriptors through the server and
writes a batch that pays to a second wallet of the node. Each input must
name its key with the fingerprint and path that the holder's wallet derives
it from, as the node shows them, and a taproot input its internal key. The
holder's wallet signs each transaction, and the node must accept it as
built, with the fee in `batch.json`. Once they are mined, a second scan
finds nothing of the holder exposed, and a scan of the second wallet finds
the coins behind keys that only their hashes show.

Use a node you can throw away. The three tests together mine about 480
blocks, and regtest halves the block reward every 150 blocks: after three
or four runs, start with a new datadir.

CI runs the three tests with Fulcrum on every push to `main` and every
pull request, as above, on a new chain each time:
[`.github/workflows/regtest.yml`](../.github/workflows/regtest.yml). It
downloads Bitcoin Core and Fulcrum and checks each against the SHA-256 in
the workflow, which is the one their builders sign in the release.

electrs 0.12.1 and Fulcrum 2.1.4 with `max_history = 1000`, each in
front of Bitcoin Core 32.1, pass all three tests, also twice in a row on
the same node. Fulcrum also passes the first over TLS with a pinned
certificate, and the first two through an SSH tunnel of OpenSSH 9.6,
whose key exchange was `sntrup761x25519-sha512@openssh.com`.
