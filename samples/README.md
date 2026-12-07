# Sample reports

Each sample is one scan with a migration plan: the report as JSON and the
same report as Markdown for people to read, and the input where there is one.

| Sample | Scanned | Block | Feerate | What it shows |
|---|---|---|--:|---|
| [Test vectors](test-vectors.md) | the 19 test vectors | 978700 | 6 sat/vB | Every class, reason and flag the vectors cover, every plan action, and coins outside the scan set. |
| [BIP-84 test wallet](bip84-test-wallet.md) | [one descriptor](bip84-test-wallet.txt) | 979092 | 10 sat/vB | A wallet scan. Every used address has been spent from, so every key is on chain. |
| [Early block rewards](early-coinbase.md) | [100 scripts](early-coinbase.txt) | 979091 | 10 sat/vB | The rewards of blocks 1 to 100. Their keys are in the scripts themselves, and hold more on other scripts. |

## Notes

**Test vectors.** Made offline from `spec/test-vectors/v0.1.json`, and
checked by `tests/render.rs`: the test fails when the code would write
something else. Each vector lists only some of its unspent outputs, so the
values here are not what these addresses hold. The same holds for the coins
outside the scan set: they are the outside examples of tv05, tv06 and tv07
whose scripts are not vectors themselves. The `XPUB_SHARED` declaration
is invented for vector tv13 and says nothing about the owner of that address.
In the plan, tv13 holds the most and still comes last: its exposure is only
declared, and keys exposed on chain go first.

**BIP-84 test wallet.** The seed of this wallet is public, so anyone can
take what it receives. The scan found 40 used addresses, each of them spent
from, and nothing left in any of them. A wallet that reuses
addresses looks the same, with coins in it: every key that has signed once
is known. The plan has nothing to move, and says that coins sent to these
addresses again would be exposed on arrival.

**Early block rewards.** 98 of the 100 block rewards were never spent: 4,900
BTC behind public keys that anyone can read. Later payments to the same
scripts add 18 BTC and 34,331 sat. The P2PKH addresses of the same keys hold
another 9.86122244 BTC in 1,129 outputs, 1.35275617 BTC of it at the address
of the block 1 key. These addresses are outside the scan set: the report
lists them with each key group, and the plan leaves them out. The input was
made with `tools/coinbase_scripts.py`. The plan sweeps 99 key groups in 99
transactions, the largest first; the remaining key holds nothing in the scan
set.

## Making them again

```bash
UPDATE_SAMPLES=1 cargo test --test render
```

```bash
cargo run --release --features cli -- scan --esplora https://blockstream.info/api --feerate 10 \
  --input samples/early-coinbase.txt --markdown samples/early-coinbase.md > samples/early-coinbase.json
```

A new scan reads a newer block, so its numbers can differ.
