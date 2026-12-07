#!/usr/bin/env python3
"""Verify the cost-model and plan vectors, and the registry they use.

This is NOT the scanner. It is a second, independent reading of sections 9
to 11 of spec/exposure-taxonomy.md:

- the registry follows the rules of section 9;
- each input vector is a real mainnet input: its transaction hashes to its
  txid, its items are what the input table of section 10 says, it opens the
  script it spends, and the table gives exactly its weight once the real
  signature lengths are put in. With the largest signatures it gives the
  weight the vector states;
- each plan vector gets the stated options, flags, actions, codes and ranks
  when rules P1 to P4 are applied to it.

    python3 tools/check_plan.py
    python3 tools/check_plan.py --esplora https://blockstream.info/api

The second form also fetches the transaction each input spends and checks the
script stated for it. Standard library only.
"""
import argparse
import hashlib
import json
import os
import sys
import urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SPEC = os.path.join(ROOT, "spec")

MAX_STANDARD_TX_WEIGHT = 400_000
ECDSA = 72      # largest standard ECDSA signature with its sighash byte
SCHNORR = 64    # BIP-340 signature with the default sighash
DUST_RELAY_SAT_PER_KVB = 3000
COMPRESSED = 33

STATUSES = ["standard", "nonstandard", "draft", "research"]
BASES = ["exact", "estimate", "vendor"]
SCENARIOS = ["long_exposure", "short_exposure"]
PLAN_CODES = ["EXPOSED_AT_REST", "HOLD_NOT_EXPOSED", "HOLD_UNECONOMIC", "HOLD_NO_KEY",
              "REVIEW_UNKNOWN", "NO_UTXO", "SPLIT", "SIZE_UNKNOWN", "OUTSIDE_SCAN_SET"]


class Failure(Exception):
    pass


def require(cond, message):
    if not cond:
        raise Failure(message)

# ----------------------------------------------------------------- bytes ---


def sha256(b):
    return hashlib.sha256(b).digest()


def dsha256(b):
    return sha256(sha256(b))


def _ripemd160_py(msg):
    """Pure-Python RIPEMD-160, used when OpenSSL does not provide it."""
    rl = [list(range(16)),
          [7, 4, 13, 1, 10, 6, 15, 3, 12, 0, 9, 5, 2, 14, 11, 8],
          [3, 10, 14, 4, 9, 15, 8, 1, 2, 7, 0, 6, 13, 11, 5, 12],
          [1, 9, 11, 10, 0, 8, 12, 4, 13, 3, 7, 15, 14, 5, 6, 2],
          [4, 0, 5, 9, 7, 12, 2, 10, 14, 1, 3, 8, 11, 6, 15, 13]]
    rr = [[5, 14, 7, 0, 9, 2, 11, 4, 13, 6, 15, 8, 1, 10, 3, 12],
          [6, 11, 3, 7, 0, 13, 5, 10, 14, 15, 8, 12, 4, 9, 1, 2],
          [15, 5, 1, 3, 7, 14, 6, 9, 11, 8, 12, 2, 10, 0, 4, 13],
          [8, 6, 4, 1, 3, 11, 15, 0, 5, 12, 2, 13, 9, 7, 10, 14],
          [12, 15, 10, 4, 1, 5, 8, 7, 6, 2, 13, 14, 0, 3, 9, 11]]
    sl = [[11, 14, 15, 12, 5, 8, 7, 9, 11, 13, 14, 15, 6, 7, 9, 8],
          [7, 6, 8, 13, 11, 9, 7, 15, 7, 12, 15, 9, 11, 7, 13, 12],
          [11, 13, 6, 7, 14, 9, 13, 15, 14, 8, 13, 6, 5, 12, 7, 5],
          [11, 12, 14, 15, 14, 15, 9, 8, 9, 14, 5, 6, 8, 6, 5, 12],
          [9, 15, 5, 11, 6, 8, 13, 12, 5, 12, 13, 14, 11, 8, 5, 6]]
    sr = [[8, 9, 9, 11, 13, 15, 15, 5, 7, 7, 8, 11, 14, 14, 12, 6],
          [9, 13, 15, 7, 12, 8, 9, 11, 7, 7, 12, 7, 6, 15, 13, 11],
          [9, 7, 15, 11, 8, 6, 6, 14, 12, 13, 5, 14, 13, 13, 7, 5],
          [15, 5, 8, 11, 14, 14, 6, 14, 6, 9, 12, 9, 12, 5, 15, 8],
          [8, 5, 12, 9, 12, 5, 14, 6, 8, 13, 6, 5, 15, 13, 11, 11]]
    kl = [0x00000000, 0x5A827999, 0x6ED9EBA1, 0x8F1BBCDC, 0xA953FD4E]
    kr = [0x50A28BE6, 0x5C4DD124, 0x6D703EF3, 0x7A6D76E9, 0x00000000]
    m32 = 0xFFFFFFFF

    def rol(x, n):
        return ((x << n) | (x >> (32 - n))) & m32

    def f(j, x, y, z):
        if j == 0:
            return x ^ y ^ z
        if j == 1:
            return (x & y) | (~x & m32 & z)
        if j == 2:
            return (x | (~y & m32)) ^ z
        if j == 3:
            return (x & z) | (y & (~z & m32))
        return x ^ (y | (~z & m32))

    h = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0]
    data = msg + b"\x80" + b"\x00" * ((55 - len(msg)) % 64) + (8 * len(msg)).to_bytes(8, "little")
    for off in range(0, len(data), 64):
        x = [int.from_bytes(data[off + 4 * i: off + 4 * i + 4], "little") for i in range(16)]
        al, bl, cl, dl, el = h
        ar, br, cr, dr, er = h
        for rnd in range(5):
            for i in range(16):
                t = (rol((al + f(rnd, bl, cl, dl) + x[rl[rnd][i]] + kl[rnd]) & m32, sl[rnd][i]) + el) & m32
                al, el, dl, cl, bl = el, dl, rol(cl, 10), bl, t
                t = (rol((ar + f(4 - rnd, br, cr, dr) + x[rr[rnd][i]] + kr[rnd]) & m32, sr[rnd][i]) + er) & m32
                ar, er, dr, cr, br = er, dr, rol(cr, 10), br, t
        t = (h[1] + cl + dr) & m32
        h = [t, (h[2] + dl + er) & m32, (h[3] + el + ar) & m32, (h[4] + al + br) & m32, (h[0] + bl + cr) & m32]
    return b"".join(v.to_bytes(4, "little") for v in h)


def ripemd160(b):
    try:
        return hashlib.new("ripemd160", b).digest()
    except (ValueError, TypeError):
        return _ripemd160_py(b)


def hash160(b):
    return ripemd160(sha256(b))


def compact_size(n):
    return 1 if n < 253 else 3 if n <= 0xFFFF else 5 if n <= 0xFFFFFFFF else 9


def push_bytes(n):
    return 1 if n == 0 else 1 + n if n <= 75 else 2 + n if n <= 255 else 3 + n if n <= 65535 else 5 + n


class Reader:
    def __init__(self, b):
        self.b, self.i = b, 0

    def take(self, n):
        require(self.i + n <= len(self.b), "transaction ends early")
        out = self.b[self.i:self.i + n]
        self.i += n
        return out

    def u(self, n):
        return int.from_bytes(self.take(n), "little")

    def varint(self):
        v = self.u(1)
        return v if v < 0xFD else self.u({0xFD: 2, 0xFE: 4, 0xFF: 8}[v])

    def varbytes(self):
        return self.take(self.varint())


def parse_tx(raw):
    r = Reader(raw)
    version = r.take(4)
    segwit = raw[4:6] == b"\x00\x01"
    if segwit:
        r.take(2)
    body_start = r.i
    vin = []
    for _ in range(r.varint()):
        prev = r.take(36)
        vin.append({"prev_txid": prev[:32][::-1].hex(), "prev_vout": int.from_bytes(prev[32:], "little"),
                    "scriptsig": r.varbytes(), "witness": []})
        r.take(4)
    vout = []
    for _ in range(r.varint()):
        value = r.u(8)
        vout.append({"value": value, "spk": r.varbytes()})
    body_end = r.i
    if segwit:
        for i in vin:
            i["witness"] = [r.varbytes() for _ in range(r.varint())]
    locktime = r.take(4)
    require(r.i == len(raw), "trailing bytes after transaction")
    txid = dsha256(version + raw[body_start:body_end] + locktime)[::-1].hex()
    return {"txid": txid, "segwit": segwit, "vin": vin, "vout": vout}


def script_pushes(script):
    """The pushes of a push-only script, or None if it has another opcode."""
    out, i = [], 0
    while i < len(script):
        op = script[i]
        i += 1
        if op == 0:
            out.append(b"")
            continue
        if op <= 75:
            n = op
        elif op in (0x4C, 0x4D, 0x4E):
            w = {0x4C: 1, 0x4D: 2, 0x4E: 4}[op]
            n = int.from_bytes(script[i:i + w], "little")
            i += w
        else:
            return None
        if i + n > len(script):
            return None
        out.append(script[i:i + n])
        i += n
    return out


def is_key(b):
    return (len(b) == 33 and b[0] in (2, 3)) or (len(b) == 65 and b[0] in (4, 6, 7))


def checksig_shape(script):
    """('p2pk', None) for <key> OP_CHECKSIG, ('multi', m) for m <keys> n
    OP_CHECKMULTISIG, None for anything else."""
    n = len(script)
    if n in (35, 67) and script[0] == n - 2 and script[-1] == 0xAC and is_key(script[1:-1]):
        return ("p2pk", None)
    if n >= 4 and script[-1] == 0xAE and 0x51 <= script[0] <= 0x60 and 0x51 <= script[-2] <= 0x60:
        m, total = script[0] - 0x50, script[-2] - 0x50
        pushes = script_pushes(script[1:-2])
        if pushes is not None and len(pushes) == total and all(len(p) in (33, 65) for p in pushes) and 1 <= m <= total:
            return ("multi", m)
    return None

# ------------------------------------------------------------ cost model ---


def satisfaction(script):
    shape = checksig_shape(script)
    if shape is None:
        return None
    if shape[0] == "p2pk":
        return ["ecdsa"]
    return [0] + ["ecdsa"] * shape[1]


def template(kind):
    """(scriptSig items, witness items) per the input table of section 10, or
    None where the table cannot say. An item is 'ecdsa', 'schnorr' or a length."""
    k = kind["kind"]
    if k == "p2pk":
        return ["ecdsa"], []
    if k == "p2pkh":
        return ["ecdsa", kind["key_bytes"]], []
    if k == "p2wpkh":
        return [], ["ecdsa", kind["key_bytes"]]
    if k == "p2sh_p2wpkh":
        return [22], ["ecdsa", kind["key_bytes"]]
    if k in ("p2sh", "p2sh_p2wsh", "p2wsh"):
        script = bytes.fromhex(kind["redeem_script"] if k == "p2sh" else kind["witness_script"])
        items = satisfaction(script)
        if items is None:
            return None
        items = items + [len(script)]
        return {"p2sh": (items, []), "p2sh_p2wsh": ([34], items), "p2wsh": ([], items)}[k]
    if k == "p2tr_key_path":
        return [], ["schnorr"]
    if k == "bare_multisig":
        return [0] + ["ecdsa"] * kind["required"], []
    raise Failure(f"unknown input kind {k}")


def input_weight(tmpl, sig_lengths=None):
    """(base bytes, witness bytes or None). Signatures take their largest size
    unless sig_lengths gives them in order."""
    sigs = iter(sig_lengths) if sig_lengths is not None else None

    def length(item):
        if isinstance(item, int):
            return item
        if sigs is not None:
            return next(sigs)
        return ECDSA if item == "ecdsa" else SCHNORR
    script_sig, witness = tmpl
    sig_len = sum(push_bytes(length(i)) for i in script_sig)
    base = 32 + 4 + compact_size(sig_len) + sig_len + 4
    if not witness:
        return base, None
    items = 0
    for i in witness:
        n = length(i)
        items += compact_size(n) + n
    return base, compact_size(len(witness)) + items


def tx_weight(inputs, output_script_bytes):
    output = 8 + compact_size(output_script_bytes) + output_script_bytes
    base = 4 + compact_size(len(inputs)) + sum(b for b, _ in inputs) + compact_size(1) + output + 4
    with_witness = [w for _, w in inputs if w is not None]
    witness = 2 + sum(with_witness) + (len(inputs) - len(with_witness)) if with_witness else 0
    return 4 * base + witness


def vbytes(weight):
    return -(-weight // 4)


def fee(vb, sat_per_kvb):
    return -(-vb * sat_per_kvb // 1000)


def dust(output_script_bytes):
    return DUST_RELAY_SAT_PER_KVB * (8 + compact_size(output_script_bytes) + output_script_bytes + 67) // 1000


def sweep_cost(inputs, output_script_bytes, sat_per_kvb):
    """Rule P1: inputs fill one transaction after the other, in the order given."""
    batches = [[]]
    for inp in inputs:
        if batches[-1] and tx_weight(batches[-1] + [inp], output_script_bytes) > MAX_STANDARD_TX_WEIGHT:
            batches.append([])
        batches[-1].append(inp)
    sizes = [vbytes(tx_weight(b, output_script_bytes)) for b in batches]
    return {"transactions": len(batches), "est_vbytes": sum(sizes), "fee_sat": sum(fee(v, sat_per_kvb) for v in sizes)}

# --------------------------------------------------------------- registry ---


def check_registry(reg):
    require(reg.get("registry_version"), "the registry has no version")
    ids = set()
    for e in reg["entries"]:
        require(set(e) <= {"id", "construction", "status", "spec", "cost_basis", "protects", "keys",
                           "output_script_bytes", "notes"}, f"{e.get('id')}: unknown field")
        require(e["id"] and all(c.islower() or c.isdigit() or c == "_" for c in e["id"]), f"bad id {e['id']!r}")
        require(e["id"] not in ids, f"{e['id']} is given twice")
        ids.add(e["id"])
        require(e["status"] in STATUSES and e["cost_basis"] in BASES and e["keys"] in ("one", "any"),
                f"{e['id']}: bad status, cost basis or keys")
        require(e["protects"] and all(s in SCENARIOS for s in e["protects"]), f"{e['id']}: bad protects")
        size = e["output_script_bytes"]
        require(size is None or 1 <= size <= 10000, f"{e['id']}: bad output size")
        require(e["cost_basis"] != "exact" or size is not None, f"{e['id']}: exact without a size")
        require(e["cost_basis"] != "vendor" or size is None, f"{e['id']}: vendor with a size")
        require(e["status"] != "standard" or e["cost_basis"] == "exact", f"{e['id']}: standard but not exact")
    require(any(e["status"] == "standard" and e["keys"] == "any" for e in reg["entries"]),
            "no standard target takes any script")

# ------------------------------------------------------------------- plan ---


def plan_group(g, reg, sat_per_kvb):
    utxos = sorted(g["utxos"], key=lambda u: (u["outpoint"].split(":")[0], int(u["outpoint"].split(":")[1])))
    value = sum(u["value_sat"] for u in utxos)
    if not utxos:
        return {"options": [], "flags": [], "plan": {"action": "none", "codes": ["NO_UTXO"]}}, value
    if g["class"] == "not_applicable":
        return {"options": [], "flags": [], "plan": {"action": "hold", "codes": ["HOLD_NO_KEY"]}}, value
    if g["class"] == "unknown":
        return {"options": [], "flags": [], "plan": {"action": "review", "codes": ["REVIEW_UNKNOWN"]}}, value
    templates = [template(u["input"]) if u.get("input") else None for u in utxos]
    inputs = None if None in templates else [input_weight(t) for t in templates]
    options, costs = [], []
    for e in reg["entries"]:
        if e["keys"] == "one" and g.get("keys_total") != 1:
            continue
        size = e["output_script_bytes"] if e["cost_basis"] != "vendor" else None
        cost = sweep_cost(inputs, size, sat_per_kvb) if inputs is not None and size is not None else None
        option = {"target": e["id"], "status": e["status"], "cost_basis": e["cost_basis"]}
        option.update(cost or {})
        options.append(option)
        costs.append((e, cost))
    standard = [(e, c) for e, c in costs if e["status"] == "standard"]
    target, cost = min(standard, key=lambda ec: ec[0]["output_script_bytes"])
    uneconomic = cost is not None and value < cost["fee_sat"] + dust(target["output_script_bytes"])
    flags = ["UNECONOMIC"] if uneconomic else []
    if g["class"] == "spend_only":
        p = {"action": "hold", "codes": ["HOLD_NOT_EXPOSED"]}
    elif uneconomic:
        p = {"action": "hold", "codes": ["HOLD_UNECONOMIC"]}
    else:
        codes = ["EXPOSED_AT_REST"]
        if cost is None:
            codes.append("SIZE_UNKNOWN")
        elif cost["transactions"] > 1:
            codes.append("SPLIT")
        p = {"action": "sweep", "codes": codes, "target": target["id"]}
    return {"options": options, "flags": flags, "plan": p}, value


def plan(groups, reg, sat_per_kvb):
    out = {}
    for g in groups:
        out[g["id"]], value = plan_group(g, reg, sat_per_kvb)
        out[g["id"]]["_key"] = (g["class"] == "at_rest_declared", -value, g["id"])
    sweeps = sorted((k for k in out if out[k]["plan"]["action"] == "sweep"), key=lambda k: out[k]["_key"])
    for rank, k in enumerate(sweeps, 1):
        out[k]["plan"]["rank"] = rank
    for v in out.values():
        del v["_key"]
    return out


def expand(groups):
    """A utxo with `count` stands for that many outputs that differ only in
    their outpoint: txid `prefix` padded with the index, vout 0."""
    out = []
    for g in groups:
        utxos = []
        for u in g["utxos"]:
            if "count" in u:
                for n in range(u["count"]):
                    utxos.append({"outpoint": f"{u['txid_prefix']}{n:0{64 - len(u['txid_prefix'])}x}:0",
                                  "value_sat": u["value_sat"], "input": u.get("input")})
            else:
                utxos.append(u)
        out.append(dict(g, utxos=utxos))
    return out

# ------------------------------------------------------------------ checks ---


def is_signature(item, which):
    if which == "schnorr":
        return len(item) == 64
    # DER, then the sighash byte
    return 9 <= len(item) <= 73 and item[0] == 0x30 and item[1] == len(item) - 3


def check_input(v, fixtures):
    path = os.path.join(fixtures, v["txid"] + ".hex")
    raw = bytes.fromhex(open(path).read().strip())
    tx = parse_tx(raw)
    require(tx["txid"] == v["txid"], "fixture does not hash to its txid")
    txin = tx["vin"][v["vin"]]
    kind = v["input"]
    tmpl = template(kind)
    require(tmpl is not None, "the input table gives no template")

    # the items on chain, in template order
    pushes = script_pushes(txin["scriptsig"])
    require(pushes is not None, "scriptSig is not push-only")
    require(len(pushes) == len(tmpl[0]) and len(txin["witness"]) == len(tmpl[1]),
            f"items differ from the template: {len(pushes)} pushes, {len(txin['witness'])} witness items")
    seen = []
    for want, got in list(zip(tmpl[0], pushes)) + list(zip(tmpl[1], txin["witness"])):
        if isinstance(want, int):
            require(len(got) == want, f"an item of {len(got)} bytes where the template has {want}")
        else:
            require(is_signature(got, want), f"an item of {len(got)} bytes is no {want} signature")
            seen.append(len(got))
    require(seen == v["signature_bytes_seen"], f"signature lengths {seen}")

    # the input opens the script it spends
    spk = bytes.fromhex(v["spent_script_pubkey"])
    k = kind["kind"]
    items = pushes + txin["witness"]
    if k == "p2pk":
        require(checksig_shape(spk) == ("p2pk", None), "spent script is not P2PK")
    elif k == "p2pkh":
        require(spk[:3] == bytes([0x76, 0xA9, 0x14]) and hash160(items[1]) == spk[3:23], "key does not open P2PKH")
    elif k == "p2wpkh":
        require(spk[:2] == bytes([0, 20]) and hash160(items[1]) == spk[2:], "key does not open P2WPKH")
    elif k == "p2sh_p2wpkh":
        require(items[0] == bytes([0, 20]) + hash160(items[2]), "redeem script is not P2WPKH of the key")
        require(hash160(items[0]) == spk[2:22], "redeem script does not open P2SH")
    elif k == "p2sh":
        require(items[-1].hex() == kind["redeem_script"] and hash160(items[-1]) == spk[2:22], "redeem script")
    elif k == "p2sh_p2wsh":
        ws = txin["witness"][-1]
        require(ws.hex() == kind["witness_script"] and items[0] == bytes([0, 32]) + sha256(ws), "witness script")
        require(hash160(items[0]) == spk[2:22], "redeem script does not open P2SH")
    elif k == "p2wsh":
        ws = txin["witness"][-1]
        require(ws.hex() == kind["witness_script"] and spk == bytes([0, 32]) + sha256(ws), "witness script")
    elif k == "p2tr_key_path":
        require(len(spk) == 34 and spk[:2] == bytes([0x51, 0x20]), "spent script is not P2TR")
    elif k == "bare_multisig":
        require(checksig_shape(spk) == ("multi", kind["required"]), "spent script is not this multisig")

    # the table, with the real signatures, gives the real weight
    base = 32 + 4 + compact_size(len(txin["scriptsig"])) + len(txin["scriptsig"]) + 4
    witness = None
    if txin["witness"]:
        witness = compact_size(len(txin["witness"])) + sum(compact_size(len(w)) + len(w) for w in txin["witness"])
    measured = 4 * base + (witness or 0)
    require(measured == v["weight_seen"], f"input weighs {measured}, vector says {v['weight_seen']}")
    b, w = input_weight(tmpl, seen)
    require(4 * b + (w or 0) == measured, f"template with real signatures gives {4 * b + (w or 0)}, input weighs {measured}")
    b, w = input_weight(tmpl)
    require(4 * b + (w or 0) == v["weight"], f"template gives {4 * b + (w or 0)}, vector says {v['weight']}")
    return txin


def check_transaction(v, reg):
    entry = next(e for e in reg["entries"] if e["id"] == v["target"])
    inputs = []
    for i in v["inputs"]:
        inputs += [input_weight(template(i["input"]))] * i.get("count", 1)
    weight = tx_weight(inputs, entry["output_script_bytes"])
    require(weight == v["weight"], f"weight {weight}, vector says {v['weight']}")
    require(vbytes(weight) == v["vbytes"], f"{vbytes(weight)} vB, vector says {v['vbytes']}")


def check_plan_case(case, reg):
    rate = case["feerate_sat_kvb"]
    got = plan(expand(case["groups"]), reg, rate)
    for want in case["expected"]:
        mine = got[want["id"]]
        for field in ("options", "flags", "plan"):
            require(mine[field] == want.get(field, []), f"{want['id']} {field}: got {mine[field]}, vector says {want.get(field)}")


def fetch(base, path):
    req = urllib.request.Request(base.rstrip("/") + path, headers={"User-Agent": "plan-check"})
    with urllib.request.urlopen(req, timeout=60) as resp:
        return resp.read().decode()


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--vectors", default=os.path.join(SPEC, "test-vectors", "plan-v0.2.json"))
    ap.add_argument("--esplora", help="also check each spent script against this Esplora API")
    args = ap.parse_args()
    vectors = json.load(open(args.vectors))
    registry_path = os.path.join(SPEC, "registry", vectors["registry_version"] + ".json")
    reg = json.load(open(registry_path))
    fixtures = os.path.join(os.path.dirname(args.vectors), "fixtures")

    failures = 0

    def run(name, fn, *a):
        nonlocal failures
        try:
            fn(*a)
            print(f"ok    {name}")
        except Failure as e:
            failures += 1
            print(f"FAIL  {name}: {e}")

    run(f"registry {reg['registry_version']}", check_registry, reg)
    for v in vectors["inputs"]:
        def one(v=v):
            txin = check_input(v, fixtures)
            if args.esplora:
                raw = bytes.fromhex(fetch(args.esplora, f"/tx/{txin['prev_txid']}/hex").strip())
                prev = parse_tx(raw)
                require(prev["txid"] == txin["prev_txid"], "spent transaction does not hash to its txid")
                require(prev["vout"][txin["prev_vout"]]["spk"].hex() == v["spent_script_pubkey"], "spent script differs")
        run(v["id"], one)
    for v in vectors["transactions"]:
        run(v["id"], check_transaction, v, reg)
    for case in vectors["plans"]:
        run(case["id"], check_plan_case, case, reg)
    total = 1 + len(vectors["inputs"]) + len(vectors["transactions"]) + len(vectors["plans"])
    print(f"\n{total - failures} of {total} passed")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
