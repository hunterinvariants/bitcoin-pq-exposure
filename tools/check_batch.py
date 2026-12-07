#!/usr/bin/env python3
"""Verify the batch vectors of section 13.

This is NOT the builder. It is a second, independent reading of section 13 of
spec/exposure-taxonomy.md:

- every output a case spends is checked against its transaction in
  fixtures/: the transaction hashes to its txid, the output has the stated
  script and value, and the input kind fits the script;
- every script listed as seen is checked the same way: the transaction
  hashes to its txid and the input opens the script;
- the destinations are derived from the descriptors with this file's own
  BIP-32 and secp256k1 code, and the fresh indexes are found by rule T3;
- the groups are planned by tools/check_plan.py, and rules T1, T2 and T5
  give the transactions, targets, fees and codes the case must show;
- every PSBT is read byte by byte and compared with what rules T4 and T6
  say it holds, and its fee is read back from the previous transactions it
  carries.

    python3 tools/check_batch.py

Standard library only.
"""
import argparse
import base64
import hashlib
import hmac
import importlib.util
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SPEC = os.path.join(ROOT, "spec")

_spec = importlib.util.spec_from_file_location("check_plan", os.path.join(ROOT, "tools", "check_plan.py"))
cp = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(cp)
require, Failure = cp.require, cp.Failure

SEQUENCE = 0xFFFFFFFD
HARDENED = 0x80000000

# --------------------------------------------------- secp256k1 and BIP-32 ---

P = 2**256 - 2**32 - 977
N = 0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141
G = (0x79BE667EF9DCBBAC55A06295CE870B07029BFCDB2DCE28D959F2815B16F81798,
     0x483ADA7726A3C4655DA4FBFC0E1108A8FD17B448A68554199C47D08FFB10D4B8)


def point_add(a, b):
    if a is None:
        return b
    if b is None:
        return a
    if a[0] == b[0] and (a[1] + b[1]) % P == 0:
        return None
    if a == b:
        lam = 3 * a[0] * a[0] * pow(2 * a[1], P - 2, P) % P
    else:
        lam = (b[1] - a[1]) * pow(b[0] - a[0], P - 2, P) % P
    x = (lam * lam - a[0] - b[0]) % P
    return x, (lam * (a[0] - x) - a[1]) % P


def point_mul(k, point):
    out = None
    while k:
        if k & 1:
            out = point_add(out, point)
        point = point_add(point, point)
        k >>= 1
    return out


def lift(key):
    require(len(key) == 33 and key[0] in (2, 3), "not a compressed key")
    x = int.from_bytes(key[1:], "big")
    y = pow((x * x * x + 7) % P, (P + 1) // 4, P)
    require((y * y - x * x * x - 7) % P == 0, "key is not on the curve")
    return x, y if y % 2 == key[0] % 2 else P - y


def compressed(point):
    return bytes([2 + point[1] % 2]) + point[0].to_bytes(32, "big")


def uncompressed(point):
    return b"\x04" + point[0].to_bytes(32, "big") + point[1].to_bytes(32, "big")


B58 = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"


def b58check(text):
    n = 0
    for c in text:
        n = n * 58 + B58.index(c)
    raw = n.to_bytes((n.bit_length() + 7) // 8, "big")
    raw = b"\x00" * (len(text) - len(text.lstrip("1"))) + raw
    data, check = raw[:-4], raw[-4:]
    require(cp.dsha256(data)[:4] == check, "bad base58 checksum")
    return data


def xpub(text):
    data = b58check(text)
    require(len(data) == 78 and data[:4] == bytes.fromhex("0488b21e"), "not a mainnet xpub")
    return {"chain_code": data[13:45], "key": data[45:]}


def child(xk, i):
    require(i < HARDENED, "a public key has no hardened child")
    digest = hmac.new(xk["chain_code"], xk["key"] + i.to_bytes(4, "big"), hashlib.sha512).digest()
    tweak = int.from_bytes(digest[:32], "big")
    require(tweak < N, "invalid child")
    point = point_add(point_mul(tweak, G), lift(xk["key"]))
    require(point is not None, "invalid child")
    return {"chain_code": digest[32:], "key": compressed(point)}


def p2pkh(h):
    return bytes([0x76, 0xA9, 0x14]) + h + bytes([0x88, 0xAC])


def p2wpkh(h):
    return bytes([0, 20]) + h


def p2sh(h):
    return bytes([0xA9, 0x14]) + h + bytes([0x87])


def p2wsh(script):
    return bytes([0, 32]) + cp.sha256(script)


def key_scripts(key):
    """Rule G3: every single-key script the key can lock, in both encodings."""
    out = set()
    for form in (key, uncompressed(lift(key))):
        h = cp.hash160(form)
        out |= {p2pkh(h), p2wpkh(h), p2sh(cp.hash160(p2wpkh(h))), bytes([len(form)]) + form + b"\xac"}
    return out

# ------------------------------------------------------------ descriptors ---


def parse_key(text):
    m = re.fullmatch(r"(?:\[([0-9a-f]{8})((?:/\d+h)*)\])?(xpub\w+)((?:/\d+)*)/\*", text)
    require(m, f"not a ranged key: {text}")
    xk = xpub(m.group(3))
    fingerprint = bytes.fromhex(m.group(1)) if m.group(1) else cp.hash160(xk["key"])[:4]
    origin = [int(s[:-1]) | HARDENED for s in m.group(2).split("/")[1:]] if m.group(2) else []
    steps = [int(s) for s in m.group(4).split("/")[1:]]
    return {"xpub": xk, "fingerprint": fingerprint, "path": origin + steps, "steps": steps}


def parse_descriptor(text):
    m = re.fullmatch(r"wpkh\((.*)\)", text)
    if m:
        return {"target": "p2wpkh_fresh", "keys": [parse_key(m.group(1))]}
    m = re.fullmatch(r"wsh\(sortedmulti\((\d+),(.*)\)\)", text)
    require(m, f"not a destination this checker reads: {text}")
    return {"target": "p2wsh_fresh", "required": int(m.group(1)), "keys": [parse_key(k) for k in m.group(2).split(",")]}


def derive(desc, index):
    """The destination at one index: its script, the witness script of a
    wsh(), and each key with its fingerprint and full path."""
    keys = []
    for k in desc["keys"]:
        xk = k["xpub"]
        for step in k["steps"] + [index]:
            xk = child(xk, step)
        keys.append((xk["key"], k["fingerprint"], k["path"] + [index]))
    if desc["target"] == "p2wpkh_fresh":
        return {"script": p2wpkh(cp.hash160(keys[0][0])), "witness_script": None, "keys": keys}
    ordered = sorted(k[0] for k in keys)
    ws = bytes([0x50 + desc["required"]]) + b"".join(b"\x21" + k for k in ordered) + bytes([0x50 + len(ordered), 0xAE])
    return {"script": p2wsh(ws), "witness_script": ws, "keys": keys}


def serialized_script(script):
    require(len(script) < 253, "script too long for this checker")
    return bytes([len(script)]) + script


def account_id(scripts):
    """Section 3: the id of the scripts at index 0."""
    return "acct_" + cp.sha256(b"".join(serialized_script(s) for s in sorted(set(scripts)))).hex()[:16]

# ------------------------------------------------------------------- PSBT ---


def parse_unsigned(raw):
    r = cp.Reader(raw)
    version = r.u(4)
    require(raw[4:6] != b"\x00\x01" or len(raw) < 10, "the unsigned transaction is in the witness format")
    inputs = []
    for _ in range(r.varint()):
        prev = r.take(36)
        script_sig = r.varbytes()
        inputs.append((prev[:32][::-1].hex(), int.from_bytes(prev[32:], "little"), script_sig, r.u(4)))
    outputs = [(r.u(8), r.varbytes()) for _ in range(r.varint())]
    locktime = r.u(4)
    require(r.i == len(raw), "trailing bytes after the unsigned transaction")
    return {"version": version, "inputs": inputs, "outputs": outputs, "locktime": locktime,
            "txid": cp.dsha256(raw)[::-1].hex()}


def read_map(r):
    entries = {}
    while True:
        key = r.varbytes()
        if not key:
            return entries
        require(key not in entries, f"key {key.hex()} is given twice")
        entries[key] = r.varbytes()


def parse_psbt(raw):
    require(raw[:5] == b"psbt\xff", "no PSBT magic")
    r = cp.Reader(raw)
    r.take(5)
    glob = read_map(r)
    require(set(glob) == {b"\x00"}, f"global keys {[k.hex() for k in glob]}: only the unsigned transaction is set")
    tx = parse_unsigned(glob[b"\x00"])
    inputs = [read_map(r) for _ in tx["inputs"]]
    outputs = [read_map(r) for _ in tx["outputs"]]
    require(r.i == len(raw), "trailing bytes after the PSBT")
    return tx, inputs, outputs


def derivation(fingerprint, path):
    return fingerprint + b"".join(p.to_bytes(4, "little") for p in path)


def serialized_output(value, script):
    return value.to_bytes(8, "little") + serialized_script(script)

# ------------------------------------------------------------------ rules ---


def check_coin(coin, fixtures):
    raw = bytes.fromhex(open(os.path.join(fixtures, coin["outpoint"].split(":")[0] + ".hex")).read().strip())
    tx = cp.parse_tx(raw)
    txid, vout = coin["outpoint"].split(":")
    require(tx["txid"] == txid, "fixture does not hash to its txid")
    out = tx["vout"][int(vout)]
    spk = bytes.fromhex(coin["script_pubkey"])
    require(out["spk"] == spk and out["value"] == coin["value_sat"], f"{coin['outpoint']} is not the stated output")
    kind = coin["input"]
    if kind is None:
        return tx
    k = kind["kind"]
    shapes = {
        "p2pk": lambda: cp.checksig_shape(spk) == ("p2pk", None),
        "p2pkh": lambda: len(spk) == 25 and spk[:3] == bytes([0x76, 0xA9, 0x14]),
        "p2wpkh": lambda: len(spk) == 22 and spk[:2] == bytes([0, 20]),
        "p2sh_p2wpkh": lambda: spk == p2sh(cp.hash160(bytes.fromhex(coin["redeem_script"])))
        and bytes.fromhex(coin["redeem_script"])[:2] == bytes([0, 20]) and len(coin["redeem_script"]) == 44,
        "p2sh": lambda: spk == p2sh(cp.hash160(bytes.fromhex(kind["redeem_script"]))),
        "p2sh_p2wsh": lambda: spk == p2sh(cp.hash160(p2wsh(bytes.fromhex(kind["witness_script"])))),
        "p2wsh": lambda: spk == p2wsh(bytes.fromhex(kind["witness_script"])),
        "p2tr_key_path": lambda: len(spk) == 34 and spk[:2] == bytes([0x51, 0x20]),
        "bare_multisig": lambda: cp.checksig_shape(spk) == ("multi", kind["required"]),
    }
    require(shapes[k](), f"{coin['outpoint']}: the script is not {k}")
    return tx


def check_seen(seen, fixtures):
    raw = bytes.fromhex(open(os.path.join(fixtures, seen["txid"] + ".hex")).read().strip())
    tx = cp.parse_tx(raw)
    require(tx["txid"] == seen["txid"], "fixture does not hash to its txid")
    spk = bytes.fromhex(seen["script_pubkey"])
    witness = tx["vin"][seen["vin"]]["witness"]
    require(len(spk) == 22 and spk[:2] == bytes([0, 20]) and len(witness) == 2 and p2wpkh(cp.hash160(witness[1])) == spk,
            "the input does not open the script")


def split(weights, script_bytes):
    """Rule P1: the inputs fill one transaction after the other."""
    batches = [[]]
    for i, w in enumerate(weights):
        if batches[-1] and cp.tx_weight([weights[j] for j in batches[-1]] + [w], script_bytes) > cp.MAX_STANDARD_TX_WEIGHT:
            batches.append([])
        batches[-1].append(i)
    return batches


class Fresh:
    """Rule T3 for one destination."""

    def __init__(self, desc, first, seen, scan_set, keys_seen):
        self.desc, self.next, self.used, self.skipped = desc, first, [], []
        self.seen, self.scan_set, self.keys_seen = seen, scan_set, keys_seen

    def take(self):
        for _ in range(201):
            d = derive(self.desc, self.next)
            self.next += 1
            scripts = {d["script"]}
            for key, _, _ in d["keys"]:
                scripts |= key_scripts(key)
            if not (scripts & (self.seen | self.scan_set)) and not any(k[0] in self.keys_seen for k in d["keys"]):
                self.used.append(self.next - 1)
                return self.next - 1, d
            self.skipped.append(self.next - 1)
        raise Failure("no fresh index")


def expected_batch(case, vectors, reg):
    """What section 13 says the batch of a case is, apart from the PSBTs."""
    coins = vectors["coins"]
    rate, cap, as_of = case["feerate_sat_kvb"], case["max_fee_sat"], case["as_of"]["height"]
    groups = [{"id": g["id"], "class": g["class"], "keys_total": g["keys_total"],
               "utxos": [{"outpoint": coins[c]["outpoint"], "value_sat": coins[c]["value_sat"],
                          "input": coins[c]["input"], "coin": c} for c in g["coins"]]} for g in case["groups"]]
    planned = cp.plan(groups, reg, rate)
    seen = {bytes.fromhex(s["script_pubkey"]) for s in vectors["seen"] if s["height"] <= as_of}
    scan_set = {bytes.fromhex(coins[c]["script_pubkey"]) for g in case["groups"] for c in g["coins"]}
    scan_set |= {bytes.fromhex(s) for s in case.get("scan_set", [])}
    keys_seen = {bytes.fromhex(k) for k in case.get("keys_seen", [])}
    descs = [parse_descriptor(vectors["destinations"][name]) for name in case["to"]]
    fresh = [Fresh(d, case["first_index"], seen, scan_set, keys_seen) for d in descs]
    by_target = {d["target"]: i for i, d in enumerate(descs)}
    entries = {e["id"]: e for e in reg["entries"]}

    transactions, not_built = [], []
    order = sorted((planned[g["id"]]["plan"]["rank"], g["id"], g) for g in groups if planned[g["id"]]["plan"]["action"] == "sweep")
    for rank, gid, g in order:
        utxos = sorted(g["utxos"], key=lambda u: (u["outpoint"].split(":")[0], int(u["outpoint"].split(":")[1])))
        templates = [cp.template(u["input"]) if u["input"] else None for u in utxos]
        if None in templates:
            not_built.append({"key_group": gid, "rank": rank, "code": "NO_SIZE"})
            continue
        default = planned[gid]["plan"]["target"]
        takes = [e["id"] for e in reg["entries"] if e["status"] == "standard" and (e["keys"] == "any" or g["keys_total"] == 1)]
        target = default if default in by_target else next((t for t in takes if t in by_target), None)
        if target is None:
            not_built.append({"key_group": gid, "rank": rank, "code": "NO_DESTINATION"})
            continue
        size = entries[target]["output_script_bytes"]
        weights = [cp.input_weight(t) for t in templates]
        txs = []
        for batch in split(weights, size):
            vb = cp.vbytes(cp.tx_weight([weights[i] for i in batch], size))
            fee = cp.fee(vb, rate)
            value_in = sum(utxos[i]["value_sat"] for i in batch)
            txs.append(([utxos[i] for i in batch], vb, fee, value_in))
        if any(fee > cap for _, _, fee, _ in txs):
            not_built.append({"key_group": gid, "rank": rank, "code": "ABOVE_FEE_CAP"})
            continue
        if any(value_in < fee + cp.dust(size) for _, _, fee, value_in in txs):
            not_built.append({"key_group": gid, "rank": rank, "code": "BELOW_DUST"})
            continue
        for number, (inputs, vb, fee, value_in) in enumerate(txs, 1):
            f = fresh[by_target[target]]
            index, d = f.take()
            transactions.append({
                "key_group": gid, "rank": rank, "number": number, "of": len(txs), "target": target,
                "inputs": [{"outpoint": u["outpoint"], "value_sat": u["value_sat"], "input": u["input"]} for u in inputs],
                "destination": {"account": account_id([derive(f.desc, 0)["script"]]), "index": index,
                                "script_pubkey": d["script"].hex()},
                "est_vbytes": vb, "fee_sat": fee, "value_sat": value_in - fee,
                "_derived": d, "_coins": [u["coin"] for u in inputs],
            })
    destinations = [{"account": account_id([derive(f.desc, 0)["script"]]), "target": f.desc["target"],
                     "first_index": case["first_index"], "used": f.used, "skipped": f.skipped} for f in fresh]
    return destinations, transactions, not_built


def check_psbt(got, want, case, vectors, fixtures):
    coins = vectors["coins"]
    raw = base64.b64decode(got["psbt"], validate=True)
    tx, inputs, outputs = parse_psbt(raw)
    require(tx["version"] == 2, "version is not 2")
    require(tx["locktime"] == case["as_of"]["height"], "lock time is not the as-of height")
    require([(t, v) for t, v, _, _ in tx["inputs"]] == [tuple(i["outpoint"].split(":")[:1]) + (int(i["outpoint"].split(":")[1]),)
                                                       for i in want["inputs"]], "inputs are not the batch, in order")
    require(all(s == b"" and q == SEQUENCE for _, _, s, q in tx["inputs"]), "a scriptSig is set or a sequence is not fffffffd")
    derived = want["_derived"]
    require(tx["outputs"] == [(want["value_sat"], derived["script"])], "the output is not the destination with the value left")
    require(tx["txid"] == got["unsigned_txid"], "unsigned_txid is not the id of the unsigned transaction")

    spent = 0
    for (txid, vout, _, _), fields, coin_id in zip(tx["inputs"], inputs, want["_coins"]):
        coin = coins[coin_id]
        kind = coin["input"]["kind"]
        allowed = {b"\x00", b"\x01", b"\x04", b"\x05"}
        # no coin of the vectors comes from an account, so no input carries key origins (rule T6)
        require(set(fields) <= allowed, f"input fields {[k.hex() for k in fields]}: only the UTXOs and scripts are set")
        prev = cp.parse_tx(fields[b"\x00"])
        require(prev["txid"] == txid, "the previous transaction is not the one the input spends")
        out = prev["vout"][vout]
        spent += out["value"]
        segwit = kind in ("p2wpkh", "p2sh_p2wpkh", "p2sh_p2wsh", "p2wsh", "p2tr_key_path")
        require((b"\x01" in fields) == segwit, f"{kind}: witness_utxo is {'missing' if segwit else 'set'}")
        if segwit:
            require(fields[b"\x01"] == serialized_output(out["value"], out["spk"]), "witness_utxo is not the output spent")
        redeem = {"p2sh_p2wpkh": lambda: bytes.fromhex(coin["redeem_script"]),
                  "p2sh": lambda: bytes.fromhex(coin["input"]["redeem_script"]),
                  "p2sh_p2wsh": lambda: p2wsh(bytes.fromhex(coin["input"]["witness_script"]))}.get(kind)
        require(fields.get(b"\x04") == (redeem() if redeem else None), f"{kind}: redeem script")
        witness = coin["input"].get("witness_script")
        require(fields.get(b"\x05") == (bytes.fromhex(witness) if witness else None), f"{kind}: witness script")
    require(spent - want["value_sat"] == got["fee_sat"], "the fee read from the PSBT differs")
    require(got["fee_sat"] <= case["max_fee_sat"], "the fee is above the cap")

    want_out = {b"\x02" + key: derivation(fp, path) for key, fp, path in derived["keys"]}
    if derived["witness_script"] is not None:
        want_out[b"\x01"] = derived["witness_script"]
    require(outputs == [want_out], "the output fields are not the destination's scripts and key origins")


def check_case(case, vectors, reg, fixtures):
    batch = case["expected"]
    require(batch["spec_version"] == vectors["spec_version"] and batch["registry_version"] == vectors["registry_version"],
            "versions")
    require(batch["as_of"] == case["as_of"], "as_of")
    require(round(batch["parameters"]["feerate_sat_vb"] * 1000) == case["feerate_sat_kvb"]
            and batch["parameters"]["max_fee_sat"] == case["max_fee_sat"], "parameters")
    destinations, transactions, not_built = expected_batch(case, vectors, reg)
    require(batch["destinations"] == destinations, f"destinations: vector says {batch['destinations']}, rules give {destinations}")
    require(batch["not_built"] == not_built, f"not_built: vector says {batch['not_built']}, rules give {not_built}")
    require(len(batch["transactions"]) == len(transactions), "number of transactions")
    for got, want in zip(batch["transactions"], transactions):
        public = {k: v for k, v in want.items() if not k.startswith("_")}
        mine = {k: v for k, v in got.items() if k not in ("unsigned_txid", "psbt")}
        require(mine == public, f"{got['key_group']} {got['number']}: vector says {mine}, rules give {public}")
        check_psbt(got, want, case, vectors, fixtures)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--vectors", default=os.path.join(SPEC, "test-vectors", "batch-v0.3.json"))
    args = ap.parse_args()
    vectors = json.load(open(args.vectors))
    reg = json.load(open(os.path.join(SPEC, "registry", vectors["registry_version"] + ".json")))
    fixtures = os.path.join(os.path.dirname(args.vectors), "fixtures")

    failures = 0

    def run(name, fn, *a):
        nonlocal failures
        try:
            fn(*a)
            print(f"ok    {name}")
        except (Failure, KeyError, ValueError, IndexError) as e:
            failures += 1
            print(f"FAIL  {name}: {e!r}" if not isinstance(e, Failure) else f"FAIL  {name}: {e}")

    for name, coin in vectors["coins"].items():
        run(name, check_coin, coin, fixtures)
    for seen in vectors["seen"]:
        run(f"seen {seen['script_pubkey']}", check_seen, seen, fixtures)
    for case in vectors["cases"]:
        run(case["id"], check_case, case, vectors, reg, fixtures)
    total = len(vectors["coins"]) + len(vectors["seen"]) + len(vectors["cases"])
    print(f"\n{total - failures} of {total} passed")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
