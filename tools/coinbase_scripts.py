"""Prints the output scripts of the coinbase transactions of blocks FIRST to
LAST as scan input: a comment line, then `script:<hex>`, for every output.

    python3 tools/coinbase_scripts.py https://blockstream.info/api 1 100

Reads an Esplora server. Python 3, standard library only."""

import json
import sys
import time
import urllib.request


def get(base, path):
    for attempt in range(5):
        try:
            with urllib.request.urlopen(base + path, timeout=60) as response:
                return response.read().decode()
        except OSError:
            time.sleep(2**attempt)
    sys.exit(f"{path}: no answer from the server")


def main():
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    base, first, last = sys.argv[1].rstrip("/"), int(sys.argv[2]), int(sys.argv[3])
    for height in range(first, last + 1):
        block = get(base, f"/block-height/{height}").strip()
        coinbase = json.loads(get(base, f"/block/{block}/txs"))[0]
        if not coinbase["vin"][0].get("is_coinbase"):
            sys.exit(f"block {height}: the first transaction is not a coinbase")
        for n, out in enumerate(coinbase["vout"]):
            print(f"# block {height}, output {n}, {out['value']} sat, {out['scriptpubkey_type']}")
            print(f"script:{out['scriptpubkey']}")
        time.sleep(0.2)


if __name__ == "__main__":
    main()
