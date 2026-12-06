# Changelog

The changes in each version of pq-exposure. The specification has versions
of its own; a report names the one it follows in `spec_version`.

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
