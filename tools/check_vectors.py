#!/usr/bin/env python3
"""Verify the exposure-taxonomy test vectors against the chain.

This is NOT the scanner. It checks that every claim in a test-vector file is
backed by data: addresses match scripts, script types parse as stated, evidence
transactions hash to their txid and really reveal the key or script, example
outputs pay the scripts they are listed for, and "never revealed" scripts have
no spends at the backend's tip.

    python3 tools/check_vectors.py spec/test-vectors/v0.1.json
    python3 tools/check_vectors.py --offline spec/test-vectors/v0.1.json
    python3 tools/check_vectors.py --esplora http://127.0.0.1:3000 <file>

Standard library only. The default backend is a public Esplora instance, which
is fine for these vectors because they are public, well-known scripts. Do not
point it at your own wallet's scripts unless the backend is yours.
"""
import argparse
import hashlib
import json
import os
import sys
import time
import urllib.error
import urllib.request

# --------------------------------------------------------------- taxonomy ---

CLASS_ORDER = ["at_rest_by_type", "at_rest_by_history", "at_rest_declared",
               "spend_only", "not_applicable", "unknown"]

REASONS = {
    "P2PK": "at_rest_by_type",
    "BARE_MULTISIG": "at_rest_by_type",
    "P2TR_OUTPUT_KEY": "at_rest_by_type",
    "BARE_OTHER_KEY": "at_rest_by_type",
    "SPENT_SAME_SCRIPT": "at_rest_by_history",
    "SPENT_SIBLING_SCRIPT": "at_rest_by_history",
    "KEY_SEEN_ELSEWHERE": "at_rest_by_history",
    "MEMPOOL_REVEAL": "at_rest_by_history",
    "XPUB_SHARED": "at_rest_declared",
    "SIGNED_MESSAGE": "at_rest_declared",
    "LN_CHANNEL_ANNOUNCED": "at_rest_declared",
    "FORK_CHAIN_SPEND": "at_rest_declared",
    "BROADCAST_UNCONFIRMED": "at_rest_declared",
    "DECLARED_OTHER": "at_rest_declared",
    "HASHED_NEVER_SHOWN": "spend_only",
    "UNSPENDABLE": "not_applicable",
    "NO_EC_KEY": "not_applicable",
    "UNKNOWN_WITNESS_VERSION": "unknown",
    "UNPARSED_SCRIPT": "unknown",
}

FLAGS = {"MULTI_UTXO", "SCRIPT_UNKNOWN", "UNECONOMIC"}

SCENARIOS = {  # class -> outcome per scenario
    "at_rest_by_type": {"long_exposure": "affected", "short_exposure": "affected"},
    "at_rest_by_history": {"long_exposure": "affected", "short_exposure": "affected"},
    "at_rest_declared": {"long_exposure": "affected", "short_exposure": "affected"},
    "spend_only": {"long_exposure": "not_affected", "short_exposure": "affected_on_spend"},
    "not_applicable": {"long_exposure": "not_affected", "short_exposure": "not_affected"},
    "unknown": {"long_exposure": "unknown", "short_exposure": "unknown"},
}

FIELD_P = 2**256 - 2**32 - 977  # secp256k1 field prime


def valid_x(x):
    return x < FIELD_P and pow((x * x * x + 7) % FIELD_P, (FIELD_P - 1) // 2, FIELD_P) == 1


def valid_point(b):
    """True if `b` is a SEC1 encoding of a secp256k1 point (hybrid 06/07 included)."""
    if len(b) == 33 and b[0] in (2, 3):
        return valid_x(int.from_bytes(b[1:], "big"))
    if len(b) == 65 and b[0] in (4, 6, 7):
        x, y = int.from_bytes(b[1:33], "big"), int.from_bytes(b[33:], "big")
        on_curve = x < FIELD_P and y < FIELD_P and (y * y - x * x * x - 7) % FIELD_P == 0
        return on_curve and (b[0] == 4 or b[0] == 6 + (y & 1))
    return False


def type_reason(typ, detail):
    """The reason code that follows from the scriptPubKey alone, or None."""
    if typ == "p2pk":
        return "P2PK" if valid_point(detail["pubkeys"][0]) else "UNSPENDABLE"
    if typ == "bare_multisig":
        usable = sum(valid_point(k) for k in detail["pubkeys"])
        return "BARE_MULTISIG" if usable >= detail["m"] else "UNSPENDABLE"
    if typ == "p2tr":
        return "P2TR_OUTPUT_KEY" if valid_x(int.from_bytes(detail["output_key"], "big")) else "UNSPENDABLE"
    if typ == "nonstandard" and detail.get("checked_keys"):
        return "BARE_OTHER_KEY"
    return {"op_return": "UNSPENDABLE", "witness_invalid": "UNSPENDABLE", "p2a": "NO_EC_KEY",
            "witness_unknown": "UNKNOWN_WITNESS_VERSION", "nonstandard": "UNPARSED_SCRIPT"}.get(typ)

# ----------------------------------------------------------------- hashes ---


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

# -------------------------------------------------------------- addresses ---


B58 = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"
B32 = "qpzry9x8gf2tvdw0s3jn54khce6mua7l"


def b58check_decode(s):
    n = 0
    for c in s:
        n = n * 58 + B58.index(c)
    raw = n.to_bytes(25, "big")
    if dsha256(raw[:21])[:4] != raw[21:]:
        raise ValueError("bad base58 checksum: " + s)
    return raw[0], raw[1:21]


def b58check_encode(version, payload):
    raw = bytes([version]) + payload
    raw += dsha256(raw)[:4]
    n = int.from_bytes(raw, "big")
    out = ""
    while n:
        n, r = divmod(n, 58)
        out = B58[r] + out
    return "1" * (len(raw) - len(raw.lstrip(b"\x00"))) + out


def _b32_polymod(values):
    gen = [0x3B6A57B2, 0x26508E6D, 0x1EA119FA, 0x3D4233DD, 0x2A1462B3]
    chk = 1
    for v in values:
        b = chk >> 25
        chk = (chk & 0x1FFFFFF) << 5 ^ v
        for i in range(5):
            chk ^= gen[i] if ((b >> i) & 1) else 0
    return chk


def _b32_hrp(hrp):
    return [ord(c) >> 5 for c in hrp] + [0] + [ord(c) & 31 for c in hrp]


def _convertbits(data, frm, to, pad):
    acc = bits = 0
    out = []
    for v in data:
        acc = (acc << frm) | v
        bits += frm
        while bits >= to:
            bits -= to
            out.append((acc >> bits) & ((1 << to) - 1))
    if pad and bits:
        out.append((acc << (to - bits)) & ((1 << to) - 1))
    elif not pad and (bits >= frm or ((acc << (to - bits)) & ((1 << to) - 1))):
        raise ValueError("bad bech32 padding")
    return out


def segwit_decode(addr):
    hrp, _, rest = addr.lower().rpartition("1")
    data = [B32.index(c) for c in rest]
    const = _b32_polymod(_b32_hrp(hrp) + data)
    ver = data[0]
    if hrp != "bc" or const != (1 if ver == 0 else 0x2BC830A3):
        raise ValueError("bad bech32(m) checksum: " + addr)
    return ver, bytes(_convertbits(data[1:-6], 5, 8, False))


def segwit_encode(ver, prog):
    data = [ver] + _convertbits(prog, 8, 5, True)
    const = 1 if ver == 0 else 0x2BC830A3
    pm = _b32_polymod(_b32_hrp("bc") + data + [0] * 6) ^ const
    return "bc1" + "".join(B32[d] for d in data + [(pm >> 5 * (5 - i)) & 31 for i in range(6)])


def address_to_spk(addr):
    if addr.lower().startswith("bc1"):
        ver, prog = segwit_decode(addr)
        return bytes([0x50 + ver if ver else 0, len(prog)]) + prog
    ver, h = b58check_decode(addr)
    if ver == 0:
        return b"\x76\xa9\x14" + h + b"\x88\xac"
    if ver == 5:
        return b"\xa9\x14" + h + b"\x87"
    raise ValueError("unsupported address version")

# ---------------------------------------------------------------- scripts ---


def script_ops(script):
    """Yield (opcode, pushed_data_or_None). Raises ValueError on truncation."""
    i = 0
    while i < len(script):
        op = script[i]
        i += 1
        if op <= 0x4E and op != 0:
            if op < 0x4C:
                n = op
            else:
                w = {0x4C: 1, 0x4D: 2, 0x4E: 4}[op]
                n = int.from_bytes(script[i:i + w], "little")
                i += w
            if i + n > len(script):
                raise ValueError("truncated push")
            yield op, script[i:i + n]
            i += n
        else:
            yield op, (b"" if op == 0 else None)


def is_pubkey(b):
    return (len(b) == 33 and b[0] in (2, 3)) or (len(b) == 65 and b[0] in (4, 6, 7))


def checked_keys(ops):
    """The valid keys a script checks a signature against, each once: a key
    pushed right before OP_CHECKSIG(VERIFY), and the keys among the pushes of
    `m <push>... n` right before OP_CHECKMULTISIG(VERIFY), 1 <= m <= n <= 16."""
    keys = []
    for i, (op, _) in enumerate(ops):
        pushes = []
        if op in (0xAC, 0xAD) and i >= 1:
            pushes = [ops[i - 1][1]]
        elif op in (0xAE, 0xAF) and i >= 1 and 0x51 <= ops[i - 1][0] <= 0x60:
            first = i - 1 - (ops[i - 1][0] - 0x50)
            if first >= 1 and 0x51 <= ops[first - 1][0] <= ops[i - 1][0]:
                pushes = [d for _, d in ops[first:i - 1]]
                if None in pushes:
                    pushes = []
        for d in pushes:
            if d is not None and valid_point(d) and d not in keys:
                keys.append(d)
    return keys


def classify_spk(spk):
    """Return (script_type, detail) from the scriptPubKey alone."""
    n = len(spk)
    if n and spk[0] == 0x6A:
        return "op_return", {}
    if n == 25 and spk[:3] == b"\x76\xa9\x14" and spk[23:] == b"\x88\xac":
        return "p2pkh", {"keyhash": spk[3:23]}
    if n == 23 and spk[:2] == b"\xa9\x14" and spk[22] == 0x87:
        return "p2sh", {"scripthash": spk[2:22]}
    if n in (35, 67) and spk[0] == n - 2 and spk[-1] == 0xAC and is_pubkey(spk[1:-1]):
        return "p2pk", {"pubkeys": [spk[1:-1]]}
    if 4 <= n <= 42 and spk[1] == n - 2 and (spk[0] == 0 or 0x51 <= spk[0] <= 0x60):
        ver, prog = (0 if spk[0] == 0 else spk[0] - 0x50), spk[2:]
        if ver == 0 and len(prog) == 20:
            return "p2wpkh", {"keyhash": prog}
        if ver == 0 and len(prog) == 32:
            return "p2wsh", {"witness_program": prog}
        if ver == 1 and len(prog) == 32:
            return "p2tr", {"output_key": prog}
        if ver == 1 and prog == b"\x4e\x73":
            return "p2a", {}
        if ver == 0:
            return "witness_invalid", {}  # BIP-141: a v0 program must be 20 or 32 bytes
        return "witness_unknown", {"version": ver}
    try:
        ops = list(script_ops(spk))
    except ValueError:
        return "nonstandard", {}
    if (len(ops) >= 4 and ops[-1][0] == 0xAE and 0x51 <= ops[0][0] <= 0x60
            and 0x51 <= ops[-2][0] <= 0x60 and len(ops) - 3 == ops[-2][0] - 0x50
            and all(d is not None and len(d) in (33, 65) for _, d in ops[1:-2])):
        return "bare_multisig", {"m": ops[0][0] - 0x50, "pubkeys": [d for _, d in ops[1:-2]]}
    keys = checked_keys(ops)
    return "nonstandard", ({"checked_keys": keys} if keys else {})

# ------------------------------------------------------------ transactions ---


class Reader:
    def __init__(self, b):
        self.b, self.i = b, 0

    def take(self, n):
        if self.i + n > len(self.b):
            raise ValueError("truncated transaction")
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
    """Return {'txid', 'vin': [{'scriptsig', 'witness'}], 'vout': [{'value', 'spk'}]}."""
    r = Reader(raw)
    version = r.take(4)
    segwit = raw[4:6] == b"\x00\x01"
    if segwit:
        r.take(2)
    body_start = r.i
    vin = []
    for _ in range(r.varint()):
        r.take(36)
        vin.append({"scriptsig": r.varbytes(), "witness": []})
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
    if r.i != len(raw):
        raise ValueError("trailing bytes after transaction")
    txid = dsha256(version + raw[body_start:body_end] + locktime)[::-1].hex()
    return {"txid": txid, "vin": vin, "vout": vout}


def input_candidates(txin):
    """Every data item an input puts on chain: scriptSig pushes and witness items."""
    items = list(txin["witness"])
    try:
        items += [d for _, d in script_ops(txin["scriptsig"]) if d]
    except ValueError:
        pass
    return items


def revealed_for(spk, items):
    """Does this set of on-chain data items open the commitment in `spk`?

    Returns a description, or None. A match is a hash preimage, so it proves
    the reveal without knowing which output the input spent.
    """
    typ, d = classify_spk(spk)
    if typ in ("p2pkh", "p2wpkh"):
        for it in items:
            if is_pubkey(it) and hash160(it) == d["keyhash"]:
                return "pubkey " + it.hex()
    if typ == "p2sh":
        for it in items:
            if hash160(it) == d["scripthash"]:
                return "redeem script " + it.hex()
    if typ == "p2wsh":
        for it in items:
            if sha256(it) == d["witness_program"]:
                return "witness script " + it.hex()
    return None

# ----------------------------------------------------------------- checks ---


class Esplora:
    """Minimal Esplora client: throttled, cached per run, retries when rate limited."""

    def __init__(self, base, delay=1.0):
        self.base, self.delay, self.cache = base.rstrip("/"), delay, {}

    def get(self, path):
        if path in self.cache:
            return self.cache[path]
        req = urllib.request.Request(self.base + path, headers={"User-Agent": "vector-check"})
        for attempt in range(6):
            time.sleep(self.delay)
            try:
                with urllib.request.urlopen(req, timeout=60) as resp:
                    self.cache[path] = resp.read().decode()
                    return self.cache[path]
            except urllib.error.HTTPError as e:
                if e.code not in (429, 502, 503) or attempt == 5:
                    raise
            except (urllib.error.URLError, OSError):  # dropped connection, timeout
                if attempt == 5:
                    raise
            time.sleep(5 * 2 ** attempt)

    def json(self, path):
        return json.loads(self.get(path))


def siblings(keyhash):
    """The P2PKH, P2WPKH and P2SH-P2WPKH scripts of a key hash (rule G2)."""
    p2wpkh = b"\x00\x14" + keyhash
    return [b"\x76\xa9\x14" + keyhash + b"\x88\xac", p2wpkh, b"\xa9\x14" + hash160(p2wpkh) + b"\x87"]


def key_hashes(typ, detail, redeems):
    """The key hashes whose siblings a level 1 scan of one script reads
    (section 7, duty 3): the script's own, the hash of a P2PK key, and that
    of a nested P2WPKH redeem script that a spend has shown."""
    hashes = [detail["keyhash"]] if "keyhash" in detail else []
    if typ == "p2pk":
        hashes += [hash160(k) for k in detail["pubkeys"] if valid_point(k)]
    for r in redeems:
        t, d = classify_spk(r)
        if typ == "p2sh" and t == "p2wpkh":
            hashes.append(d["keyhash"])
    return hashes


def keys_shown(items):
    """Public keys among the items, and among the pushes of items that parse as scripts."""
    keys = [it for it in items if is_pubkey(it)]
    for it in items:
        try:
            keys += [d for _, d in script_ops(it) if d and is_pubkey(d)]
        except ValueError:
            pass
    return keys


def spends(api, spk, as_of, max_pages=40):
    """Heights of the confirmed spends from spk: every one at or below as_of,
    and the lowest above it. Esplora lists a history newest first, and a short
    page is not proof of the last one, so the walk ends at an empty page."""
    base = "/scripthash/%s/txs/chain" % sha256(spk).hex()
    path, early, later = base, [], None
    for _ in range(max_pages):
        page = api.json(path)
        if not page:
            return early, later
        for tx in page:
            if any((i.get("prevout") or {}).get("scriptpubkey") == spk.hex() for i in tx["vin"]):
                h = tx["status"]["block_height"]
                if h <= as_of:
                    early.append(h)
                elif later is None or h < later:
                    later = h
        path = "%s/%s" % (base, page[-1]["txid"])
    raise RuntimeError("the history of the script is longer than %d pages" % max_pages)


def check_vector(v, api, as_of, fixtures):
    """Return a list of (level, message); level is 'ok', 'note', 'warn' or 'FAIL'."""
    out = []

    def ok(cond, msg):
        out.append(("ok" if cond else "FAIL", msg))
        return cond

    spk = bytes.fromhex(v["script_pubkey"])
    exp = v["expected"]
    flags = exp.get("flags", [])
    if v.get("address"):
        ok(address_to_spk(v["address"]) == spk, "address encodes script_pubkey")
    typ, detail = classify_spk(spk)
    ok(typ == exp["script_type"], "script parses as %s (got %s)" % (exp["script_type"], typ))

    reasons = exp["reasons"]
    undefined = [r for r in reasons if r not in REASONS] + [f for f in flags if f not in FLAGS]
    if not ok(not undefined, "reason codes and flags are defined %s" % (undefined or "")):
        return out
    top = min((REASONS[r] for r in reasons), key=CLASS_ORDER.index)
    ok(exp["class"] == top, "class is the highest-precedence class among the reasons (%s)" % top)
    ok(exp["scenarios"] == SCENARIOS[exp["class"]], "scenario outcomes follow from the class")
    implied = type_reason(typ, detail)
    if implied:
        ok(implied in reasons, "scriptPubKey alone implies %s" % implied)
    at_rest = [r for r in reasons if REASONS[r].startswith("at_rest")]
    ok(("HASHED_NEVER_SHOWN" in reasons) == (typ in ("p2pkh", "p2sh", "p2wpkh", "p2wsh") and not at_rest),
       "HASHED_NEVER_SHOWN is present exactly when a hashed script has no at-rest reason")
    declared = {d["code"] for d in v.get("declarations", [])}
    ok({r for r in reasons if REASONS[r] == "at_rest_declared"} == declared,
       "declared reasons equal the vector's declarations")
    history = [r for r in reasons if REASONS[r] == "at_rest_by_history"]
    ok(bool(history) == bool(v.get("evidence")), "history reasons come with evidence, and only they do")
    opened = "SPENT_SAME_SCRIPT" in reasons
    ok(("SCRIPT_UNKNOWN" in flags) == (typ in ("p2sh", "p2wsh") and not opened),
       "SCRIPT_UNKNOWN is set exactly for a script hash that was never opened")

    if not v.get("needs_chain", True):
        return out

    def raw_tx(txid):
        """Raw transaction from the fixtures directory, else from the backend, else None."""
        path = os.path.join(fixtures, txid + ".hex")
        if os.path.exists(path):
            with open(path) as f:
                return bytes.fromhex(f.read().strip())
        return bytes.fromhex(api.get("/tx/%s/hex" % txid).strip()) if api else None

    redeems = []  # scripts that a spend from this script has shown
    for ev in v.get("evidence", []):
        raw = raw_tx(ev["txid"])
        if raw is None:
            out.append(("note", "evidence %s...: offline and no fixture, not checked" % ev["txid"][:16]))
            continue
        tx = parse_tx(raw)
        if not ok(tx["txid"] == ev["txid"], "evidence tx hashes to %s..." % ev["txid"][:16]):
            continue
        if api:
            st = api.json("/tx/%s/status" % ev["txid"])
            ok(st.get("confirmed") and st.get("block_height") == ev["height"] <= as_of,
               "evidence is confirmed at height %s, not after as_of_height" % ev["height"])
        if ev["kind"] == "output":
            items = []
            shown = classify_spk(tx["vout"][ev["vout"]]["spk"])[1].get("pubkeys", [])
            where = "output %d" % ev["vout"]
        else:
            items = input_candidates(tx["vin"][ev["vin"]])
            shown = keys_shown(items)
            where = "input %d" % ev["vin"]
        if ev["reason"] == "SPENT_SAME_SCRIPT":
            rev = revealed_for(spk, items)
            ok(rev is not None, "%s opens this script's commitment" % where)
            if rev:
                out.append(("note", "revealed " + (rev if len(rev) < 100 else rev[:97] + "...")))
            if rev and rev.startswith("redeem script "):
                redeems.append(bytes.fromhex(rev.split()[-1]))
        elif ev["reason"] == "SPENT_SIBLING_SCRIPT":
            sib = bytes.fromhex(ev["sibling_script"])
            ok(sib != spk and revealed_for(sib, items) is not None, "%s opens the sibling script" % where)
            ok(any(hash160(k) == detail.get("keyhash") for k in shown),
               "the key revealed there hashes to this script's key hash")
        elif ev["reason"] == "KEY_SEEN_ELSEWHERE":
            ok(any(valid_point(k) and hash160(k) == detail.get("keyhash") for k in shown),
               "%s shows a key that hashes to this script's key hash" % where)
        else:
            ok(False, "evidence reason %s is not checkable" % ev["reason"])

    def pays(u, script, what):
        raw = raw_tx(u["txid"])
        if raw is None:
            out.append(("note", "%s %s...: offline and no fixture, not checked" % (what, u["txid"][:12])))
            return
        tx = parse_tx(raw)
        o = tx["vout"][u["vout"]] if u["vout"] < len(tx["vout"]) else None
        ok(tx["txid"] == u["txid"] and o is not None and o["spk"] == script and o["value"] == u["value_sat"],
           "%s %s...:%d pays %s the stated value"
           % (what, u["txid"][:12], u["vout"], "this script" if script == spk else "its script"))

    examples = v.get("utxo_examples", [])
    if len(examples) >= 2:
        ok("MULTI_UTXO" in flags, "two example UTXOs imply MULTI_UTXO")
    for u in examples:
        pays(u, spk, "utxo example")

    # Outputs of other scripts of the key, which a scan of this script alone
    # reports outside the scan set.
    others = list(dict.fromkeys(s for h in key_hashes(typ, detail, redeems) for s in siblings(h) if s != spk))
    outside = v.get("outside_examples", [])
    for u in outside:
        script = bytes.fromhex(u["script_pubkey"])
        ok(script in others, "outside example %s...:%d is on another script of this script's key"
           % (u["txid"][:12], u["vout"]))
        pays(u, script, "outside example")
    if api is None:
        return out

    st = api.json("/scripthash/" + sha256(spk).hex())
    spent = st["chain_stats"]["spent_txo_count"] + st["mempool_stats"]["spent_txo_count"]
    utxos = st["chain_stats"]["funded_txo_count"] - st["chain_stats"]["spent_txo_count"]
    if not opened and typ in ("p2pkh", "p2sh", "p2wpkh", "p2wsh"):
        if spent == 0:
            ok(True, "no spend from this script at the backend's tip")
        else:
            # The vector describes the script at as_of_height; a later spend does not change that.
            early, later = spends(api, spk, as_of)
            if early:
                ok(False, "the script was spent from at height %d, at or before as_of_height" % min(early))
            else:
                ok(True, "no spend from this script up to as_of_height (spent since, %s)"
                   % ("first at height %d" % later if later else "not yet confirmed"))
    if ("MULTI_UTXO" in flags) != (utxos >= 2):
        # the flag is defined at as_of_height; the tip can differ, so this is not a failure
        out.append(("warn", "MULTI_UTXO expectation differs from the tip (%d unspent outputs now)" % utxos))
    for what, u in [("utxo example", u) for u in examples] + [("outside example", u) for u in outside]:
        st = api.json("/tx/%s/status" % u["txid"])
        ok(st.get("confirmed") and st["block_height"] == u["height"] <= as_of,
           "%s existed at as_of_height (height %d)" % (what, u["height"]))
        osp = api.json("/tx/%s/outspend/%d" % (u["txid"], u["vout"]))
        h = (osp.get("status") or {}).get("block_height")
        ok(not osp.get("spent") or h is None or h > as_of,
           "%s was unspent at as_of_height" % what + (" (spent since)" if osp.get("spent") else ""))
    named = {u["script_pubkey"] for u in outside}
    for script in others:
        if script.hex() in named:
            continue
        st = api.json("/scripthash/" + sha256(script).hex())["chain_stats"]
        if st["funded_txo_count"] > st["spent_txo_count"]:
            # the tip, not as_of_height: a later payment is not a failure
            out.append(("warn", "script %s of the same key holds %d unspent outputs now and has no outside example"
                        % (script.hex(), st["funded_txo_count"] - st["spent_txo_count"])))
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("vectors")
    ap.add_argument("--esplora", default="https://blockstream.info/api", help="Esplora API base URL")
    ap.add_argument("--offline", action="store_true", help="only run checks that need no chain data")
    ap.add_argument("--delay", type=float, default=1.0, help="seconds between backend requests (default 1)")
    ap.add_argument("-v", "--verbose", action="store_true")
    args = ap.parse_args()

    with open(args.vectors) as f:
        doc = json.load(f)
    api = None if args.offline else Esplora(args.esplora, args.delay)
    fixtures = os.path.join(os.path.dirname(os.path.abspath(args.vectors)), "fixtures")
    if api:
        print("backend %s, tip %s" % (args.esplora, api.get("/blocks/tip/height").strip()))
        pinned = api.get("/block-height/%d" % doc["as_of"]["height"]).strip()
        if pinned != doc["as_of"]["block_hash"]:
            print("FAIL as_of block hash differs from the backend's chain")
            return 1
    failed = 0
    for v in doc["vectors"]:
        try:
            res = check_vector(v, api, doc["as_of"]["height"], fixtures)
        except Exception as e:  # a vector that cannot be checked is a failed vector
            res = [("FAIL", "%s: %s" % (type(e).__name__, e))]
        bad = [m for lvl, m in res if lvl == "FAIL"]
        failed += bool(bad)
        print("%-4s %s  (%d checks)" % ("FAIL" if bad else "ok", v["id"], sum(l in ("ok", "FAIL") for l, _ in res)))
        for lvl, m in res:
            if lvl in ("FAIL", "warn") or args.verbose:
                print("       %-4s %s" % (lvl, m))
    print("%d vectors, %d failed%s" % (len(doc["vectors"]), failed, " (offline: only fixture-backed checks ran)" if not api else ""))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
