# Exposure taxonomy, reason codes and test vectors

| | |
|---|---|
| Spec version | 0.5.0 (draft) |
| Scenario set | 2026-12 |
| Registry | [`registry/2026-12.json`](registry/2026-12.json) |
| Report schema | [`report.schema.json`](report.schema.json) |
| Batch schema | [`batch.schema.json`](batch.schema.json) |
| Exposure vectors | [`test-vectors/v0.1.json`](test-vectors/v0.1.json), checked by [`tools/check_vectors.py`](../tools/check_vectors.py) |
| Plan vectors | [`test-vectors/plan-v0.2.json`](test-vectors/plan-v0.2.json), checked by [`tools/check_plan.py`](../tools/check_plan.py) |
| Batch vectors | [`test-vectors/batch-v0.3.json`](test-vectors/batch-v0.3.json), checked by [`tools/check_batch.py`](../tools/check_batch.py) |

This document defines how a scanner classifies Bitcoin outputs by how far their
public keys are exposed to an attacker with a quantum computer, which codes it
uses to explain each classification, what moving a key group costs, how a
migration plan is ordered, and how the plan becomes unsigned transactions.
The classification can be reviewed and tested on its own, without a scanner.
The Rust crate in this repository implements detection level 1 of sections 3
to 8, the registry, cost model and plan of sections 9 to 11, and the unsigned
transactions of section 13. It does not show the saving of batching groups,
which rule P5 allows.

The key words MUST, MUST NOT, SHOULD and MAY are used as in RFC 2119.

## 1. Scope

In scope: exposure classes, reason codes, flags, scenario outcomes, the
migration-target registry, the cost of moving funds, planning rules, the
report fields that carry them, unsigned transactions for the plan, and test
vectors.

Out of scope: key generation, signing, broadcasting, and any estimate of
when a cryptographically relevant quantum computer (CRQC) will exist. The
spec says what an attacker with a stated capability could do. It does not
say how likely that attacker is.

**Exposed does not mean at risk today.** Every class and scenario below
describes a precondition for an attack, not an attack that is known to be
possible now. Reports MUST keep the two apart in their wording.

## 2. Terms

**Public key.** A byte string that is a valid SEC1 encoding of a secp256k1
point (33 bytes with prefix `02`/`03`, 65 bytes with prefix `04`, `06` or
`07`), or a 32-byte x-only key with a valid x coordinate. A push of the right
length that is not a valid point is data, not a key.

**Revealed.** A key or script is revealed once its bytes are visible to the
attacker: in a scriptPubKey, in a scriptSig, in a witness, or through an
off-chain channel.

**Long exposure attack / short exposure attack.** As defined in BIP-360. A long
exposure attack works on keys that stay revealed for longer than a spending
transaction needs to confirm. A short exposure attack must recover the key
while the spending transaction is still unconfirmed, so it needs a faster
machine.

**Scan set.** The scriptPubKeys the user asks about, given directly or derived
from descriptors.

**As-of block.** The block (height and hash) at which the chain state is read.
All classifications are statements about that block.

**Declaration.** A statement by the user about exposure that cannot be seen on
chain (section 5.3).

## 3. Unit of classification: the key group

Exposure is a property of key material, not of an output. Two outputs locked by
the same key are exposed together, whatever their address format. The scanner
therefore classifies **key groups** and assigns every output to exactly one.

An example from the test vectors: `tv07` is a P2WPKH script that was never
spent from, and its key is public all the same, because a spend from the
P2SH-P2WPKH script of the same key showed it. Checked one output at a time, it
would look safe.

A key group is a set of scriptPubKeys from the scan set, joined by these rules:

- **G1.** Identical scriptPubKeys are in the same group.
- **G2.** Single-key scripts that commit to the same 20-byte key hash `h` are in
  the same group: P2PKH(`h`), P2WPKH(`h`) and P2SH-P2WPKH(`h`), the last being
  the P2SH script of redeem script `0014 h`.
- **G3.** Every public key the scanner learns (from a scriptPubKey, a revealed
  script, an input, or a descriptor) MUST be expanded into the single-key
  scripts it can lock and matched against the scan set: P2PK with the
  compressed and with the uncompressed encoding, and the three G2 scripts for
  the hash of each encoding. P2WPKH and P2SH-P2WPKH over the hash of an
  uncompressed key are non-standard to spend but valid under current
  consensus, so they are included. Matches join the group. Expanding to the
  BIP-86 P2TR script of the key is OPTIONAL.
- **G4.** A multi-key script is its own group, and so is a script with
  `BARE_OTHER_KEY` (section 5.1). Their keys are learned keys for G3.

The group id is `kg_` followed by the first 16 hex characters of the SHA-256 of
the lexicographically smallest scriptPubKey in the group.

When the scan set comes from descriptors, the scanner also records the
**account** (the xpub or descriptor) each group was derived from. A declaration
made for an account applies to all of its groups. This is why no separate rule
is needed for "xpub plus one broken child key": once an xpub is known to an
attacker, every unhardened child public key is known to them, so every group of
that account is already exposed at rest. The fact that one recovered child
private key then yields all the others lowers the attacker's cost. It does not
change the class.

**Scripts outside the scan set.** A key of the scan set can lock scripts that
are not in it, and what they hold is the holder's as much as what the scan set
holds. The scanner reads some of them (section 7, level 1 duty 3). Those that
hold unspent outputs at the as-of block are reported with the key group of
the script they were read for, apart from what the group holds in the scan
set: they are not members of the group, their outputs are marked in `outputs`,
and they count towards none of the group's `utxos`, `value_sat`, flags,
options or plan (section 12). A spend from one of them is evidence like a
spend from any script the scanner reads.

The account id is `acct_` followed by the first 16 hex characters of the
SHA-256 of the account's scriptPubKeys at index 0, one for each derivation
path: distinct, sorted lexicographically, and each serialized as in a
transaction output (CompactSize length, then the script). The id does not
contain the xpub and does not depend on how the descriptor is written. Two
accounts with different derivation paths get different ids.

A descriptor tells the scanner what is behind a script: the public key, the
redeem script, the witness script. The scanner uses this in two ways. The keys
are learned keys for rule G3, and a P2SH or P2WSH script that a descriptor
names is not `SCRIPT_UNKNOWN` (section 6). A key that is known only from the
user's own descriptor has not been revealed. It is never a reason from section
5.2.

## 4. Exposure classes

| Class | Meaning | Seen by |
|---|---|---|
| `at_rest_by_type` | The key is in the scriptPubKey itself. | everyone |
| `at_rest_by_history` | The key, or the script containing it, has appeared on chain. | everyone |
| `at_rest_declared` | The key is known off chain, according to the user. | whoever received it |
| `spend_only` | A hash hides the key. No reveal was found and none was declared. | nobody, until it is spent |
| `not_applicable` | No elliptic-curve key controls the output. | n/a |
| `unknown` | The scanner cannot analyse the script. | n/a |

Rules:

- **C1.** The scanner collects every reason code (section 5) that applies to a
  group. The class is the first class in the table order above that has at
  least one of those reasons.
- **C2.** `HASHED_NEVER_SHOWN` is emitted only when no `at_rest_*` reason
  applies.
- **C3.** Exposure is monotone. A group that is `at_rest_*` at one block is
  `at_rest_*` at every later block. Moving funds to a new key creates a new
  group. It does not un-reveal the old key.
- **C4.** `spend_only` means "no evidence found at this detection level"
  (section 7). It is never a proof that the key is unknown to everyone.
- **C5.** `unknown` MUST NOT be reported or summarised as safe.
- **C6.** A reason from section 5.1 counts for a group only if the script it
  comes from has appeared in an output at or before the as-of block. A script
  that exists only in the scan set has published nothing: the P2PK form of a
  `combo()` descriptor that was never paid to does not expose the P2WPKH
  outputs of the same key. If no script of the group has ever appeared on
  chain, the group is classified from all of its scripts as they stand. History
  reasons and declarations are not restricted by this rule.

For a multi-key script the report also carries `keys_required` and
`keys_total`. A revealed 3-of-5 script is at rest; the attacker needs three of
the five keys. For P2TR `keys_required` is always 1, including outputs whose
output key is a MuSig or FROST aggregate: the attacker targets the single
output key. A script with `BARE_OTHER_KEY` carries neither: its shape does not
say how many of its keys a spend needs.

## 5. Reason codes

Each code belongs to exactly one class.

### 5.1 `at_rest_by_type`: decided by the scriptPubKey alone

| Code | Applies when |
|---|---|
| `P2PK` | The script is `<key> OP_CHECKSIG` with a valid key. |
| `BARE_MULTISIG` | The script is `m <key>… n OP_CHECKMULTISIG` and at least `m` of the pushes are valid keys. |
| `P2TR_OUTPUT_KEY` | Witness v1 with a 32-byte program that is a valid x coordinate. |
| `BARE_OTHER_KEY` | Any other bare script with a valid key under a signature check (below). |

`BARE_OTHER_KEY` applies to a scriptPubKey that has none of the shapes of
sections 5.1 and 5.4 and is not hashed, whose pushes all end within the
script, and that has a valid key under a signature check: a push of the key
right before `OP_CHECKSIG` or `OP_CHECKSIGVERIFY`, or the key among the pushes
of `m <push>… n` right before `OP_CHECKMULTISIG` or `OP_CHECKMULTISIGVERIFY`,
where `m` and `n` are `OP_1` to `OP_16`, `m` is at most `n`, and there are `n`
pushes. Any push opcode counts, not only the shortest. The scanner does not
check whether the rest of the script can be satisfied: the key is in the
clear either way. A script without such a key is `UNPARSED_SCRIPT`.

`P2TR_OUTPUT_KEY` applies to every Taproot output, whether or not the wallet
intends to use the key path. An internal key with no known discrete logarithm
does not help: the attacker solves for the tweaked output key that is in the
scriptPubKey and signs a key-path spend with it. A scanner MUST NOT downgrade a
P2TR output because of anything it knows about the internal key or the script
tree.

### 5.2 `at_rest_by_history`: decided by chain data up to the as-of block

| Code | Applies when | Level |
|---|---|---|
| `SPENT_SAME_SCRIPT` | A confirmed input spent an output with this exact scriptPubKey. The input shows the key (P2PKH, P2WPKH), or the redeem or witness script and with it every key inside (P2SH, P2WSH). | 1 |
| `SPENT_SIBLING_SCRIPT` | A confirmed input spent a sibling script under rule G2 and showed the key. | 1 |
| `KEY_SEEN_ELSEWHERE` | The key appears on chain anywhere else: in the clear in an output (P2PK, bare multisig, `BARE_OTHER_KEY`), or inside a script or witness shown by an unrelated input. | 2, or 1 if the other script is in the scan set |
| `MEMPOOL_REVEAL` | An unconfirmed transaction the backend currently holds shows the key. | 1, if the backend has a mempool |

Receiving more than once on an address is **not** a reason code. Only a spend
reveals a hashed key. Multiple unspent outputs on one key are recorded with the
`MULTI_UTXO` flag (section 6), because they matter when the key is first used.

Every `at_rest_by_history` reason MUST come with at least one evidence object:

```json
{"reason": "SPENT_SAME_SCRIPT", "kind": "input", "txid": "…", "vin": 0, "height": 471276}
{"reason": "SPENT_SIBLING_SCRIPT", "kind": "input", "txid": "…", "vin": 0, "height": 978609, "sibling_script": "a914…87"}
{"reason": "KEY_SEEN_ELSEWHERE", "kind": "output", "txid": "…", "vout": 0, "height": 1}
```

Any qualifying evidence is valid; two scanners may cite different transactions
for the same group. `exposed_since_height` is the lowest height among the
evidence a scanner reports. Reporting the earliest reveal is RECOMMENDED.

### 5.3 `at_rest_declared`: supplied by the user

| Code | Declared fact |
|---|---|
| `XPUB_SHARED` | The account's xpub or descriptor was given to a third party (wallet backend, cosigner, coordinator, tax or accounting tool). |
| `SIGNED_MESSAGE` | The key signed a message that left the user's hands. The signature allows the key to be recovered. |
| `LN_CHANNEL_ANNOUNCED` | The output funds an announced Lightning channel, so its funding keys were gossiped. |
| `FORK_CHAIN_SPEND` | The same key spent coins on a chain that forked from Bitcoin. |
| `BROADCAST_UNCONFIRMED` | A transaction showing the key was broadcast and never confirmed (replaced or dropped). |
| `DECLARED_OTHER` | Any other off-chain disclosure. Requires a free-text note. |

A declaration names a code and a target: a scriptPubKey, a key group, or an
account. Declarations are part of the scanner's input and MUST be echoed in the
report.

### 5.4 Other classes

| Code | Class | Applies when |
|---|---|---|
| `HASHED_NEVER_SHOWN` | `spend_only` | P2PKH, P2SH, P2WPKH or P2WSH with no `at_rest_*` reason. |
| `UNSPENDABLE` | `not_applicable` | `OP_RETURN`; a version 0 witness program that is neither 20 nor 32 bytes long (BIP-141 fails it); or a P2PK, bare multisig or P2TR shape without enough valid keys to ever be satisfied. |
| `NO_EC_KEY` | `not_applicable` | Spendable without any elliptic-curve signature (for example pay-to-anchor). |
| `UNKNOWN_WITNESS_VERSION` | `unknown` | A witness program whose version has no active consensus meaning. |
| `UNPARSED_SCRIPT` | `unknown` | Any other script the scanner does not understand: none of the shapes above and no key under a signature check (section 5.1). |

## 6. Flags

Flags record facts that matter for planning but are not exposure.

| Flag | Meaning |
|---|---|
| `MULTI_UTXO` | The key group holds two or more unspent outputs at the as-of block. The first spend reveals the key for all of them. |
| `SCRIPT_UNKNOWN` | P2SH or P2WSH whose contents are known neither from a spend nor from a descriptor. The number and kind of keys inside are unknown. |
| `UNECONOMIC` | At the report's feerate, a sweep of the group would leave less than the dust threshold (section 11, rule P4). Set only in a report with a plan. |

## 7. Detection levels and limits

A scanner states the level it ran at. A report without a level is not
conforming.

**Level 1** (required). The scanner MUST:

1. parse every scriptPubKey itself and not rely on a backend's type label
   (backends disagree: see vector `tv02`);
2. read the spend history of every script in the scan set up to the as-of
   block;
3. read the history of the sibling scripts of every key hash in the scan set
   (rule G2), whether or not those siblings are in the scan set, and report
   the unspent outputs of those outside it (section 3). This includes the key
   hash of a P2SH-P2WPKH script that a descriptor names or a spend from it
   shows, and the hash of the key of a P2PK script in the encoding the script
   has (rule G3);
4. apply rule G3 to every key it learns.

**Level 2** (optional). Level 1 plus a chain-wide index of revealed public
keys: every key in the clear in any output and every key shown by any input.
This is what makes `KEY_SEEN_ELSEWHERE` detectable for scripts outside the scan
set. Vectors `tv09` and `tv10` need it.

Limits that hold at every level:

- Off-chain exposure is invisible unless declared.
- A reveal in a transaction that never confirmed, or in a block that was later
  reorganised away, still happened. The scanner sees it only while its backend
  does.
- Keys shared with wallets or chains outside the scan set are not linked.
  Coins of a key of the scan set on a script outside it are found on the
  scripts of level 1 duty 3 only: not on the P2PK scripts of a key behind a
  hash, and not on the scripts over the hash of a key's other encoding.
- The result is only as complete as the backend's history.

**Backends.** A scanner MUST derive scripts locally and MUST NOT send xpubs or
descriptors to a backend. Querying a backend the user does not control tells it
which scripts belong together, so it SHOULD require an explicit opt-in.

## 8. Scenarios

A scenario is a capability assumption, not a forecast. Scenario set `2026-12`
defines two, using the BIP-360 terms:

| Scenario | Assumption |
|---|---|
| `long_exposure` | An attacker can recover a private key from a public key, but needs longer than a transaction takes to confirm. |
| `short_exposure` | An attacker can recover a private key within the time a transaction waits for confirmation. |

Outcomes follow from the class alone:

| Class | `long_exposure` | `short_exposure` |
|---|---|---|
| `at_rest_by_type`, `at_rest_by_history`, `at_rest_declared` | `affected` | `affected` |
| `spend_only` | `not_affected` | `affected_on_spend` |
| `not_applicable` | `not_affected` | `not_affected` |
| `unknown` | `unknown` | `unknown` |

Notes:

- `spend_only` is `not_affected` under `long_exposure` only if the group is
  later spent in one go (rule P1). A partial spend turns the rest into
  `at_rest_by_history`.
- `affected_on_spend` means the coins are safe while they sit, and every
  spend that needs an elliptic-curve signature can be raced.
- For `at_rest_declared`, `affected` refers to the parties that hold the key
  material, and anyone it leaks to.

New scenario sets get a new identifier. Existing identifiers never change
meaning.

## 9. Migration-target registry

The registry lists output constructions a group could be moved to. It is
versioned separately from this spec because the proposals change faster than
the taxonomy. Each version is published as data, in
`registry/<version>.json`. A scanner MAY read a newer registry file than the
one it was built with.

| Field | Values |
|---|---|
| `id` | registry identifier: lower case letters, digits and `_` |
| `construction` | what the output is |
| `status` | `standard`: valid and relayed today. `nonstandard`: valid under current consensus, not relayed by default. `draft`: needs a consensus change, has a numbered BIP draft. `research`: needs a consensus change, no complete numbered proposal. |
| `spec` | reference and version, for example `bip360@0.12.1` |
| `cost_basis` | `exact`: computed from serialized sizes. `estimate`: derived from a draft that may change. `vendor`: taken from the publisher, not reproduced. |
| `protects` | scenarios the target protects against once funds are there |
| `keys` | `one`: the target holds a single key. `any`: it can hold any script. |
| `output_script_bytes` | length of the target's scriptPubKey, or `null` where the registry gives no size |
| `notes` | optional remarks |

A registry file MUST meet these rules; a scanner MUST refuse one that does
not:

- ids are unique, and every entry protects against at least one scenario;
- an `exact` entry has `output_script_bytes`, and a `vendor` entry has none;
- a `standard` entry is `exact`;
- at least one `standard` entry takes `any` script, so that every key group
  has a default target (rule P2);
- a field the scanner does not know is an error, not something to skip.

Registry `2026-12`:

| id | Construction | `status` | `spec` | `cost_basis` | `protects` | `keys` | Output bytes |
|---|---|---|---|---|---|---|--:|
| `p2wpkh_fresh` | P2WPKH on a key that was never used or shared | `standard` | BIP-141 | `exact` | `long_exposure` | `one` | 22 |
| `p2wsh_fresh` | P2WSH on a script whose keys were never used or shared | `standard` | BIP-141 | `exact` | `long_exposure` | `any` | 34 |
| `pqb` | Fireblocks "Post-Quantum Bitcoin" output | `nonstandard` | vendor publication of 2026-12-01 | `vendor` | `long_exposure`, `short_exposure` (vendor claim) | `any` | |
| `p2mr` | BIP-360 pay-to-Merkle-root with Schnorr leaves | `draft` | `bip360@0.12.1` | `estimate` | `long_exposure` | `any` | 34 |
| `p2mr_shrincs` | P2MR leaf checked with a SHRINCS hash-based signature | `research` | SHRINCS draft | `estimate` | `long_exposure`, `short_exposure` | `any` | 34 |

Notes:

- SHRINCS is a signature scheme, not an output type, so it appears only in
  combination with an output type that can host it.
- Under `bip360@0.12.1` a P2MR script tree of depth zero can be spent by
  anyone. A P2MR target needs at least two leaves.
- Only `standard` targets may be selected by default. All others are listed
  for information, with their status shown next to every number derived from
  them.
- Moving out of any existing output takes an elliptic-curve signature. Under
  `short_exposure` the migration transaction is itself exposed while it waits.
- Holding is a plan action (section 11), not a registry entry.

## 10. Cost model

The cost model gives the size and fee of a **sweep**: transactions that spend
unspent outputs of one key group and pay a single output of a registry
target. The size is an upper bound. A real sweep of the same outputs is never
larger, and is usually a few bytes smaller.

**Inputs.** An input is described by the items it puts on chain:

| Script spent | scriptSig items | Witness items |
|---|---|---|
| P2PK | signature | |
| P2PKH | signature, key | |
| P2WPKH | | signature, key |
| P2SH-P2WPKH | redeem script (22 bytes) | signature, key |
| P2SH with redeem script R | satisfaction of R, then R | |
| P2SH-P2WSH with witness script W | redeem script (34 bytes) | satisfaction of W, then W |
| P2WSH with witness script W | | satisfaction of W, then W |
| P2TR | | Schnorr signature |
| bare multisig, m of n | empty item, then m signatures | |

The satisfaction of `<key> OP_CHECKSIG` is one signature. The satisfaction of
`m <key>… n OP_CHECKMULTISIG` is one empty item and m signatures, because
OP_CHECKMULTISIG takes one item more than it needs. For any other script, and
for a P2SH or P2WSH whose script is not known, the model gives no size. This
includes a scriptPubKey with `BARE_OTHER_KEY`, which has no row in the table.

**Item sizes.**

- An ECDSA signature counts 72 bytes with its sighash byte. That is the
  largest a standard signature can be: DER with a 33-byte r and a 32-byte s
  (policy requires a low s), plus one. Wallets that grind for a low r write
  71 bytes.
- A Schnorr signature counts 64 bytes: a sweep signs with the default
  sighash, which adds no byte.
- A key counts its length, 33 or 65 bytes, once the scanner has seen the key
  anywhere: in an input, in an output, or in a descriptor. A P2WPKH key that
  was never seen counts 33 bytes, because an uncompressed key cannot be spent
  from a version 0 witness under standard policy. A P2PKH key that was never
  seen has no known length, so its input has no size.
- A P2TR output is taken as spent by its key path. The scanner does not see a
  script tree behind the output key.

**Serialization.** In a scriptSig, an item of n bytes takes a minimal push:
1 byte for n = 0, 1 + n up to 75, 2 + n up to 255, 3 + n up to 65,535. In a
witness it takes CompactSize(n) + n, and the witness starts with the
CompactSize of its item count. An input with a scriptSig of s bytes has
36 + CompactSize(s) + s + 4 bytes outside the witness.

**Transactions.** A sweep transaction has a 4-byte version, the CompactSize
of the input count, the inputs, the CompactSize of the output count (one),
the output, and a 4-byte locktime. The output takes 8 + CompactSize(k) + k
bytes for a target scriptPubKey of k bytes (`output_script_bytes`). Its
weight is 4 times these bytes. If any input has a witness, add 2 for the
marker and flag, each witness, and 1 for the empty witness of each input
without one. The size is the virtual size of BIP-141: the weight divided by
4, rounded up. Bitcoin Core counts a transaction as larger when it has many
signature operations for its weight. None of the inputs above has enough to
reach that.

**Batches.** The inputs of a group are ordered by outpoint: the txid as
usually written in hex, then the output index as a number. They fill one
transaction until the next input would take it above 400,000 weight units,
Bitcoin Core's `MAX_STANDARD_TX_WEIGHT`. Then the next transaction starts.

**Fee.** Each transaction pays ceil(size × feerate). The feerate is given in
sat/vB with at most three decimals, so every fee is exact. The cost of a
sweep is the number of transactions, the sum of their sizes and the sum of
their fees.

**Dust.** Bitcoin Core does not relay an output worth less than its dust
threshold: 3 sat/vB times the size of the output plus 67 bytes, for an output
that is a witness program. That is 294 sat for a P2WPKH output and 330 sat
for a 34-byte one. Every target of registry `2026-12` is a witness program.

**Cost basis.** For a `standard` target the numbers follow from serialized
sizes alone and are `exact`. An `estimate` target is sized by the same rules
with the output size its draft gives; the number changes when the draft
does. A `vendor` target gets no number. The cost of spending from the target
later is not part of the sweep.

## 11. Planning rules

The plan orders work. It does not say when to do it; that depends on which
scenario the user wants to be covered against. A plan is made for a feerate
and a registry version, both stated in the report.

- **P1. Key-atomic.** All unspent outputs of a key group go into the same
  sweep. If they do not fit into one standard transaction, they fill
  consecutive transactions (section 10) and the plan carries `SPLIT`. Whatever
  is left behind sits under a key the spend has just shown.
- **P2. Actions.** Each group gets one action:

  | Action | Given to | Plan code |
  |---|---|---|
  | `none` | groups without an unspent output | `NO_UTXO` |
  | `sweep` | `at_rest_*` groups | `EXPOSED_AT_REST` |
  | `hold` | `spend_only` groups | `HOLD_NOT_EXPOSED` |
  | `hold` | `at_rest_*` groups flagged `UNECONOMIC` | `HOLD_UNECONOMIC` |
  | `hold` | `not_applicable` groups | `HOLD_NO_KEY` |
  | `review` | `unknown` groups | `REVIEW_UNKNOWN` |

  `NO_UTXO` comes first. `UNECONOMIC` comes before `EXPOSED_AT_REST`: an
  `at_rest_*` group with that flag gets `hold`, as in the example in
  section 12 (110 vbytes at 6 sat/vB cost more than the 560 sat it holds).

  A sweep goes to the **default target**: of the `standard` targets that take
  the group, the one with the shortest output, the first in registry order
  on a tie. A target with `keys: one` takes a group only if the group's
  `keys_total` is 1. A sweep whose size the cost model cannot give carries
  `SIZE_UNKNOWN` next to `EXPOSED_AT_REST`; it is still a sweep.

  A group that holds unspent outputs outside the scan set (section 3)
  carries `OUTSIDE_SCAN_SET` after its other codes, whatever its action.
  The plan is made for the scan set and leaves those outputs out: the
  signer that holds the keys may not know their scripts. Scanned with the
  scan set, they join the group and its plan.

  `hold` is the correct answer for a `spend_only` group as long as no selected
  target protects against `short_exposure`: moving it to another hashed
  elliptic-curve output reveals the old key and buys nothing.
- **P3. Rank.** `sweep` groups are ranked from 1: publicly exposed
  (`at_rest_by_type`, `at_rest_by_history`) before `at_rest_declared`; then
  group value, highest first; then group id. Other actions are not ranked.
- **P4. Uneconomic.** A group is `UNECONOMIC` when the value left after the
  fee of a sweep to its default target, at the report's feerate, is below the
  dust threshold of that target (section 10). Without a size the flag is not
  set. A `spend_only` group can carry the flag; its action stays `hold` with
  `HOLD_NOT_EXPOSED`.
- **P5. No silent linking.** Batching several key groups into one transaction
  saves fees and links the groups on chain. A planner MUST NOT do it by
  default. It MAY show the saving and the groups that would be linked.
- **P6. Codes, not scores.** Every plan entry carries its codes and the
  exposure reasons behind them. There is no numeric risk score.

| Plan code | Meaning |
|---|---|
| `EXPOSED_AT_REST` | The key is exposed at rest: sweep the group. |
| `HOLD_NOT_EXPOSED` | A hash hides the key. A move would show it and gain nothing. |
| `HOLD_UNECONOMIC` | The key is exposed, but a sweep would leave less than the dust threshold. |
| `HOLD_NO_KEY` | No elliptic-curve key controls the outputs. |
| `REVIEW_UNKNOWN` | The scanner cannot analyse the script. |
| `NO_UTXO` | The group holds nothing at the as-of block. |
| `SPLIT` | The sweep needs more than one transaction (rule P1). |
| `SIZE_UNKNOWN` | The cost model cannot size the sweep: the key or the script behind a hash is not known, or the cost model has no input for the script (section 10). |
| `OUTSIDE_SCAN_SET` | The group's keys also hold coins on scripts outside the scan set. The plan leaves them out. |

**Options.** A group in an `at_rest_*` class or `spend_only` with at least
one unspent output lists, in registry order, every target that takes it. An
option carries the target's `status` and `cost_basis`, and `transactions`,
`est_vbytes` and `fee_sat` for a sweep of the whole group to it, where the
cost model gives a size.

## 12. Report fields

Exposure lives on the key group. Outputs point to their group.

```json
{
  "spec_version": "0.5.0",
  "scenario_set": "2026-12",
  "registry_version": "2026-12",
  "as_of": {"height": 978700, "block_hash": "0000…a369"},
  "backend": {"kind": "esplora", "detection_level": 1},
  "parameters": {"feerate_sat_vb": 6},
  "declarations": [],
  "outputs": [
    {"outpoint": "ea05…0d40:0", "value_sat": 560, "script_pubkey": "0014…", "script_type": "p2wpkh", "key_group": "kg_…"}
  ],
  "key_groups": [
    {
      "id": "kg_…",
      "scripts": ["0014…"],
      "utxos": 1,
      "value_sat": 560,
      "exposure": {
        "class": "at_rest_by_history",
        "reasons": ["SPENT_SIBLING_SCRIPT"],
        "evidence": [{"reason": "SPENT_SIBLING_SCRIPT", "kind": "input", "txid": "a28b…9664", "vin": 0, "height": 978609, "sibling_script": "a914…87"}],
        "exposed_since_height": 978609
      },
      "flags": ["UNECONOMIC"],
      "attributes": {"keys_required": 1, "keys_total": 1},
      "scenarios": {"long_exposure": "affected", "short_exposure": "affected"},
      "options": [
        {"target": "p2wpkh_fresh", "status": "standard", "cost_basis": "exact", "transactions": 1, "est_vbytes": 110, "fee_sat": 660},
        {"target": "p2wsh_fresh", "status": "standard", "cost_basis": "exact", "transactions": 1, "est_vbytes": 122, "fee_sat": 732},
        {"target": "pqb", "status": "nonstandard", "cost_basis": "vendor"},
        {"target": "p2mr", "status": "draft", "cost_basis": "estimate", "transactions": 1, "est_vbytes": 122, "fee_sat": 732},
        {"target": "p2mr_shrincs", "status": "research", "cost_basis": "estimate", "transactions": 1, "est_vbytes": 122, "fee_sat": 732}
      ],
      "plan": {"action": "hold", "codes": ["HOLD_UNECONOMIC"]}
    }
  ],
  "summary": {
    "by_class": {"at_rest_by_history": {"key_groups": 1, "utxos": 1, "value_sat": 560}},
    "by_action": {"hold": {"key_groups": 1, "utxos": 1, "value_sat": 560}}
  }
}
```

The plan entry of a sweep names its rank and its default target:

```json
{"action": "sweep", "codes": ["EXPOSED_AT_REST"], "rank": 1, "target": "p2wpkh_fresh"}
```

Unspent outputs on scripts outside the scan set (section 3) are listed in
`outputs` with `"outside_scan_set": true`, and the key group they belong to
sums them up apart from its own:

```json
{"outpoint": "6b1d…b262:0", "value_sat": 546, "script_pubkey": "a914…87", "script_type": "p2sh", "key_group": "kg_…", "outside_scan_set": true}
{"id": "kg_…", "scripts": ["0014…"], "utxos": 1, "value_sat": 560, "outside_scan_set": {"scripts": ["a914…87"], "utxos": 2, "value_sat": 1092}}
```

- `outside_scan_set` of a key group lists the scripts outside the scan set
  that hold unspent outputs, and their number and value. A group without
  such a script has no `outside_scan_set`, and an output of the scan set has
  no `outside_scan_set` field.
- `summary.outside_scan_set` gives these totals by class: the key groups
  that hold something outside the scan set, and what they hold there.
  `summary.by_class` and `summary.by_action` count the scan set only.
- `parameters.feerate_sat_vb` is a JSON number in sat/vB with at most three
  decimals.
- `summary.by_action` counts key groups, unspent outputs and value per
  action. For `sweep` it adds `transactions`, `est_vbytes` and `fee_sat`,
  summed over the sweeps whose size is known at their default target, and
  `size_unknown`, the number of sweeps without a size, where there is one.

**Determinism.** Given the same scan set, declarations, as-of block, spec
version, scenario set, registry version, feerate and detection level, two
conforming scanners MUST agree on every group's membership, class, reasons,
flags, scenario outcomes, options, action, codes, rank and target, and, read
from the same chain, on the scripts outside the scan set it lists. Evidence
and `exposed_since_height` may differ.

`script_type` is one of `p2pk`, `p2pkh`, `p2sh`, `p2wpkh`, `p2wsh`, `p2tr`,
`bare_multisig`, `op_return`, `p2a`, `witness_invalid`, `witness_unknown` and
`nonstandard`. It names the shape of the scriptPubKey only. A `bare_multisig`
whose pushes are not keys is still `bare_multisig`; the reason code says
whether it holds keys. A script with `BARE_OTHER_KEY` is `nonstandard`.

A report that covers exposure only omits `registry_version`, `parameters`,
`options`, `plan` and `summary.by_action`, and no group carries
`UNECONOMIC`.

When scripts come from descriptors, the report lists the accounts, each key
group names the accounts its scripts were derived from, and a declaration made
for an account is echoed with the account id:

```json
{
  "accounts": [{"id": "acct_…", "scripts": 6}],
  "declarations": [{"code": "XPUB_SHARED", "account": "acct_…"}],
  "key_groups": [{"id": "kg_…", "scripts": ["0014…"], "accounts": ["acct_…"]}]
}
```

`scripts` is the number of the account's scripts in the scan set. A report
MUST NOT contain the xpub or the descriptor: a report is made to be passed on,
and passing on the xpub is what `XPUB_SHARED` describes.

**Schema.** [`report.schema.json`](report.schema.json) is a JSON Schema
(draft 2020-12) for the report. A conforming report validates against it. The
schema checks names, types and codes. The rules that tie fields to each
other, such as a class to its reasons or a fee to its size, are checked by
the test vectors.

## 13. Unsigned transactions

A planner MAY turn the plan into unsigned transactions in the PSBT format
(BIP-174). It sees no private key and signs nothing. The holder checks each
transaction on the signer that holds the keys, signs it there and broadcasts
it.

**Destinations.** The holder names where the coins go, as watch-only output
descriptors: `wpkh()` for target `p2wpkh_fresh` and `wsh()` for
`p2wsh_fresh`, at most one of each. Each key in it is an extended public key
whose last step is the wildcard `*`, with no hardened step after the key,
and the descriptor has one derivation path. A destination is the
scriptPubKey of the descriptor at one index. A planner MUST NOT take a
destination from anywhere else, such as an address typed in on its own: a
descriptor ties every destination to keys the holder's signer can
recognize. With a key origin (`[fingerprint/path]`) in front of each key, a
signer can also show that the destination is its own.

- **T1. Own transactions.** The transactions of a `sweep` group are its
  batches (section 10), in that order. Each spends all of its inputs to one
  output. No transaction spends outputs of two key groups (rule P5). A group
  is built whole or not at all: if one of its transactions cannot be
  written, none is. Groups with any other action get no transaction.
- **T2. Target.** A group goes to its default target if the holder gave a
  descriptor for it. Otherwise it goes to the first other `standard` target,
  in registry order, that takes the group and has a descriptor; its size and
  fee are then those of that target. Without either it is not built
  (`NO_DESTINATION`). A sweep whose size the cost model cannot give is not
  built (`NO_SIZE`).
- **T3. Fresh destinations.** Every transaction pays to a destination of its
  own. Destinations are taken in index order, starting at the index the
  holder names (default 0), for the groups in rank order and their
  transactions in batch order. An index is skipped when its scriptPubKey, or
  any single-key script of one of its keys (rule G3), has appeared on chain
  at or before the as-of block or is in the scan set, or when the scan saw
  one of its keys. Like the scan, this sees only what detection level 1
  sees: a key of a multisig destination that was shown in a multisig
  outside the scan set is not found. A destination MUST NOT derive from an
  extended key that the holder declared shared (`XPUB_SHARED`): every key
  it derives counts as shown.
- **T4. Transaction.** Version 2. The inputs in batch order, each with
  sequence `0xfffffffd`, so that the holder can replace the transaction with
  one that pays a higher fee. Lock time is the as-of height, as Bitcoin Core
  sets it against fee sniping. One output: the destination, with the value
  of the inputs minus the fee. The fee is ceil(size × feerate), with the
  size of section 10 for this transaction and its destination. The size is
  an upper bound, so the signed transaction pays at least the feerate.
- **T5. Fee cap.** The holder sets a cap in sat for each transaction. A
  group with a transaction whose fee would be above the cap is not built
  (`ABOVE_FEE_CAP`). Nor is a group with a transaction whose output would be
  worth less than the dust threshold of its destination (`BELOW_DUST`). This
  can happen although the plan sweeps the group: rule P4 looks at the whole
  group and its default target. Once a transaction is written, its fee is
  computed again from the PSBT alone: the values of the outputs it spends,
  read from the previous transactions it carries, minus the value of its
  output. If that is not the fee it was built with, or is above the cap,
  the build stops and writes nothing.
- **T6. PSBT fields.** A version 0 PSBT. Every input carries the whole
  previous transaction (`non_witness_utxo`). Hardware signers ask for it
  also for segwit inputs, because it proves the value being spent. A segwit
  input also carries the output it spends (`witness_utxo`), a P2SH input its
  redeem script, and a P2WSH or P2SH-P2WSH input its witness script. The
  output carries the witness script of a `wsh()` destination and the key
  origins (BIP-32 derivation) that the descriptor gives. An input whose
  script comes from an account carries what the account's descriptor gives
  for that script: the key origins of its keys, and for P2TR the internal
  key, the merkle root, the leaf scripts and the key origins with their
  leaf hashes (BIP-371). A signer finds its keys by them, a hardware signer
  without a wallet in front of it too. An input whose script was given on
  its own carries none: nothing tells the planner where its key comes from,
  so the wallet that signs adds them from its own descriptors. No sighash
  type is set, so signers use `SIGHASH_ALL`. Before writing a PSBT, a
  planner MUST check that every previous transaction hashes to the txid of
  the outpoint and that the output it spends has the scriptPubKey and value
  the scan reported, and that the descriptor of an input's account gives
  the scriptPubKey the input spends.

A sweep group that is not built gets the first of these codes that applies:

| Build code | Meaning |
|---|---|
| `NO_SIZE` | The cost model cannot size the sweep, so its fee cannot be set. |
| `NO_DESTINATION` | No destination was given for a target that takes the group. |
| `ABOVE_FEE_CAP` | A transaction of the group would pay more than the cap. |
| `BELOW_DUST` | A transaction of the group would leave less than the dust threshold. |

**The batch.** The transactions and what they were built from form one JSON
document. It is kept apart from the report: the report is made to be passed
on, and the batch names the holder's new addresses.

```json
{
  "spec_version": "0.5.0",
  "registry_version": "2026-12",
  "as_of": {"height": 978799, "block_hash": "00000000000000000001ed66...0f8e51"},
  "parameters": {"feerate_sat_vb": 6, "max_fee_sat": 10000},
  "destinations": [
    {"account": "acct_f1797e1c3250131a", "target": "p2wpkh_fresh", "first_index": 1, "used": [1], "skipped": []}
  ],
  "transactions": [
    {
      "key_group": "kg_b",
      "rank": 1,
      "number": 1,
      "of": 1,
      "target": "p2wpkh_fresh",
      "inputs": [
        {"outpoint": "fb9a77f7...8b1b7d5a:0", "value_sat": 990000000, "input": {"kind": "p2wpkh", "key_bytes": 33}}
      ],
      "destination": {
        "account": "acct_f1797e1c3250131a",
        "index": 1,
        "script_pubkey": "00149c90f934ea51fa0f6504177043e0908da6929983"
      },
      "est_vbytes": 110,
      "fee_sat": 660,
      "value_sat": 989999340,
      "unsigned_txid": "5764d859...98207102",
      "psbt": "cHNidP8BAFIC..."
    }
  ],
  "not_built": [{"key_group": "kg_a", "rank": 2, "code": "NO_DESTINATION"}]
}
```

This is case `bt03` of the batch vectors (section 14), with hashes and the
PSBT shortened: a 2-of-3 group cannot go to the only destination given.

`destinations` lists one entry per descriptor, in the order given, with the
indexes the batch uses and those it skipped. An `input` is written as in the
plan vectors (section 14). `unsigned_txid` is the id of the transaction as
built; it stays the same after signing only when every input is a segwit
input. `psbt` is the PSBT in Base64. Transactions are listed in rank order,
then by number. A batch MUST NOT contain a descriptor or an extended key; the
account id stands for them. Its schema is
[`batch.schema.json`](batch.schema.json).

## 14. Test vectors

`test-vectors/v0.1.json` holds 19 vectors. Each is one scriptPubKey scanned on
its own, without descriptors, at as-of block 978700. A vector carries the
expected script type, class, reasons, flags and scenario outcomes, and the
evidence for history reasons.

- `needs_chain` is false where the script alone decides the result.
- `utxo_examples` lists outputs of the script that were unspent at the as-of
  block. It is a sample, not the full set. Two entries are given where the
  vector expects `MULTI_UTXO`.
- `outside_examples` (since 0.4.0) lists outputs that were unspent at the
  as-of block on other scripts of the vector's key: the sibling scripts that
  level 1 duty 3 reads (section 7). Each entry names its `script_pubkey`. A
  scan of the vector's script alone reports them outside the scan set, with
  the vector's key group, and with none of them in the group's totals. It is
  a sample too. Vectors `tv01`, `tv05`, `tv06` and `tv07` have them.
- `min_level` is the detection level needed to reach the expected result. A
  level 1 scanner given only the script of `tv09` or `tv10` reports
  `spend_only`; it reaches the expected result once the script that shows the
  key is in the scan set too.
- `fixtures/<txid>.hex` holds the raw transaction of every evidence object
  and of every example output, so that a scanner can be tested without a
  backend. Each file hashes to its name.

| Vector | Script | Class | Reasons | Tests |
|---|---|---|---|---|
| `tv01` | P2PK | `at_rest_by_type` | `P2PK` | Block 1 coinbase. |
| `tv02` | bare multisig | `at_rest_by_type` | `BARE_MULTISIG` | 1-of-2 with valid keys. Script only. |
| `tv03` | P2TR | `at_rest_by_type` | `P2TR_OUTPUT_KEY` | Never spent from, still exposed. |
| `tv04` | P2PKH | `at_rest_by_history` | `SPENT_SAME_SCRIPT` | Classic address reuse. |
| `tv05` | P2WPKH | `at_rest_by_history` | `SPENT_SAME_SCRIPT` | Same, native SegWit. |
| `tv06` | P2SH | `at_rest_by_history` | `SPENT_SAME_SCRIPT` | Redeem script is nested P2WPKH. |
| `tv07` | P2WPKH | `at_rest_by_history` | `SPENT_SIBLING_SCRIPT` | Never spent from; key shown by `tv06`. |
| `tv08` | P2WSH | `at_rest_by_history` | `SPENT_SAME_SCRIPT` | 3-of-5 witness script shown. |
| `tv09` | P2PKH | `at_rest_by_history` | `KEY_SEEN_ELSEWHERE` | Key is the P2PK key of `tv01`. Level 2. |
| `tv10` | P2PKH | `at_rest_by_history` | `KEY_SEEN_ELSEWHERE` | Key shown by the genesis coinbase. Level 2. |
| `tv11` | P2PKH | `spend_only` | `HASHED_NEVER_SHOWN` | 701 outputs received, none spent. |
| `tv12` | P2WPKH | `spend_only` | `HASHED_NEVER_SHOWN` | 208 outputs received, none spent. |
| `tv13` | P2WPKH | `at_rest_declared` | `XPUB_SHARED` | `tv12` plus an invented declaration. |
| `tv14` | P2SH | `spend_only` | `HASHED_NEVER_SHOWN` | Contents unknown (`SCRIPT_UNKNOWN`). |
| `tv15` | bare multisig | `not_applicable` | `UNSPENDABLE` | Data pushes, no valid key. |
| `tv16` | `OP_RETURN` | `not_applicable` | `UNSPENDABLE` | Script only. |
| `tv17` | pay-to-anchor | `not_applicable` | `NO_EC_KEY` | Script only. |
| `tv18` | witness v2 | `unknown` | `UNKNOWN_WITNESS_VERSION` | BIP-360 example address. Script only. |
| `tv19` | witness v0, 5-byte program | `not_applicable` | `UNSPENDABLE` | Invalid program length. Script only. |

Not yet covered by a vector: `BARE_OTHER_KEY`, `MEMPOOL_REVEAL`,
`UNPARSED_SCRIPT`, the declared codes other than `XPUB_SHARED`, and anything
that needs more than one script in the scan set (rules G2 to G4 and C6). The
reference implementation tests those rules by combining vectors, in
`tests/groups.rs`.

### What the checker establishes

`tools/check_vectors.py` verifies the vector file, not a scanner.

Proven locally, from bytes:

- each address encodes its scriptPubKey, and the script parses as the stated
  type;
- class, reasons, flags and scenario outcomes are consistent with sections 4
  to 8;
- each evidence transaction hashes to its txid, and the cited input or output
  really contains the key or script that opens the vector's hash commitment;
- each example UTXO is an output of its transaction that pays the vector's
  script the stated value;
- each outside example is an output of its transaction that pays the stated
  value to a sibling script of the vector's key hash, of the hash of its P2PK
  key, or of the key hash in the nested P2WPKH redeem script its evidence
  shows, and not to the vector's own script.

The transactions are read from `fixtures/` where present, so these also hold
with `--offline`.

Taken from the backend:

- that an evidence transaction is confirmed at the stated height;
- that a "never spent from" script has no spend, and that each example UTXO
  and each outside example exists at the stated height and is unspent.

It also warns about a sibling script that holds unspent outputs at the tip
and has no outside example; a payment after the as-of block is no failure.

The backend is asked about its tip, not about the as-of block. For `at_rest_*`
vectors this makes no difference (rule C3). A `spend_only` vector goes stale
the day its script is spent from; the checker then reports `STALE` and the
vector has to be re-pinned or replaced.

### Plan vectors

`test-vectors/plan-v0.2.json` holds the vectors of sections 9 to 11, for
registry `2026-12`:

- `inputs`: 10 real mainnet inputs, one for each row of the input table of
  section 10, from a P2PK spend in block 170 to a P2TR key-path spend.
  `weight_seen` is the weight of the input on chain. With the signature
  lengths it really has (`signature_bytes_seen`) the table gives exactly that
  weight, and with the largest signatures it gives `weight`.
- `transactions`: 7 sweeps built from the table, with their weight and
  virtual size: the 110 vbytes of the example above, a transaction without
  any witness, a mix of inputs with and without one, 253 inputs, and a
  scriptSig of more than 252 bytes.
- `plans`: 9 sets of key groups as a planner sees them: class,
  `keys_total`, and unspent outputs with what spending each takes. With a
  feerate in sat per 1000 vbytes, each set lists the options, flags and plan
  entry every group gets.

`tools/check_plan.py` checks the registry file and these vectors with the
standard library only. From bytes it proves that each input transaction
hashes to its txid, that the input carries the items its row says, that it
opens the script it spends, and that the table gives its weight. With
`--esplora` it also fetches the transactions the inputs spend and compares
their scripts. The plan vectors it recomputes from the rules.

### Batch vectors

`test-vectors/batch-v0.3.json` holds 10 cases of section 13. They spend the
outputs that the 10 inputs of the plan vectors spent, read at an as-of
block before each was spent: block 169 for the P2PK output, 165083 for the
bare multisig and 978799 for the rest. The transactions that created those
outputs are in `fixtures/`.

- `coins` are the outputs, with their script, value and what spending them
  takes. A case groups them into key groups with a class, as the plan
  vectors do.
- `seen` is the rest of the chain the cases read: a script and the input
  that spent from it. A case sees it if its block is at or before the
  case's as-of block. Nothing else has appeared on that chain, so a
  destination that has been used on mainnet but is not listed is fresh to
  the builder.
- `scan_set` and `keys_seen` add scripts of the scan set and keys the scan
  saw. A coin whose `input` is null is one the scan cannot size.
- The destinations are the BIP-84 test account and the master keys of
  BIP-32 test vectors 1 and 2. Their private keys are public: never send
  coins to them.
- `expected` is the batch, with every PSBT in full.

| Case | Shows |
|---|---|
| `bt01` | One P2WPKH output to the first index tried. |
| `bt02` | Indexes skipped because a script was spent from, is in the scan set, or has a key the scan saw. |
| `bt03` | A 2-of-3 group without a `wsh()` destination (`NO_DESTINATION`) next to one that is built. |
| `bt04` | A single-key group sent to `p2wsh_fresh`, the only destination given. |
| `bt05` | A cap of 1000 sat that stops one group (`ABOVE_FEE_CAP`). |
| `bt06` | 48000 sat at 450 sat/vB: worth a sweep to P2WPKH, not to P2WSH (`BELOW_DUST`). |
| `bt07` | Eight kinds of input, each its own group, to both destinations in rank order. |
| `bt08` | The P2PK output of block 9, with lock time 169. |
| `bt09` | A bare 1-of-2 multisig. |
| `bt10` | A P2SH output whose redeem script is not known (`NO_SIZE`). |

`tools/check_batch.py` checks them with the standard library only. It
checks every coin and every seen script against its transaction, derives
the destinations with its own BIP-32 and secp256k1 code, applies rules T1
to T5 with the planner of `tools/check_plan.py`, and reads every PSBT byte
by byte against rules T4 to T6. Splitting a group over two transactions
needs more inputs than mainnet gives here; the reference implementation
tests it in `tests/build.rs`.

## 15. Open questions

1. **Hash strength.** P2PKH, P2WPKH and P2SH commit with 160 bits, P2WSH with
   256. This version does not model the difference.
2. **Rescue eligibility.** BIP-361 leaves room for a later recovery path based
   on proving knowledge of a seed. Whether a group's keys derive from a BIP-39
   seed could become a declared attribute.
3. **Automatic detection of declared codes.** Announced Lightning channels and
   fork-chain spends are public data. They are declarations here only because
   no backend for them is specified.
4. **Level 2 index.** How the revealed-key index is built, shipped and verified
   is not specified.
5. **Cost of the second move.** Spending from a target later (a P2MR leaf, a
   hash-based signature) costs more than spending from today's outputs. It
   matters when targets are compared and is not part of the sweep. The drafts
   do not fix those sizes yet.
6. **`pqb` entry.** It rests on the vendor's description and has to be pinned
   to a specific revision and reviewed before any number derived from it is
   shown.
7. **Taproot key linking.** Whether grouping by internal key (known from a
   descriptor or a script-path spend) is worth requiring.
8. **Dust inside a group.** Rule P1 puts every output of a group into the
   sweep, also outputs worth less than the fee for their own input. Whether a
   plan should leave those behind, exposed, is open.

## 16. Changes

**0.5.0.** Defines `BARE_OTHER_KEY` (section 5.1): which keys of a bare script
without a shape of its own are under a signature check. Such a script was
`UNPARSED_SCRIPT` and is now `at_rest_by_type`. It is its own key group and
its keys are learned keys (rule G4): once it is on chain, they expose the
hashed scripts of the same keys in the scan set (`KEY_SEEN_ELSEWHERE`). It
carries no `keys_required` or `keys_total` (section 4), and its sweep has no
size (sections 10 and 11). No vector holds such a script, so the exposure,
plan and batch vectors still apply. Reports and batches now carry
`spec_version` 0.5.0.

**0.4.0.** Level 1 reports what the scripts outside the scan set that it
reads hold (sections 3, 7 and 12): `outside_scan_set` in the key group, in
`outputs` and in the summary. It also reads the sibling scripts of the key
hash a spend from a P2SH-P2WPKH script shows, and of the hash of the key of a
P2PK script (section 7). A group that holds coins outside the scan set
carries the plan code `OUTSIDE_SCAN_SET` (section 11). Sections 4 to 6 did
not change, so the exposure vectors still apply; four of them gain
`outside_examples` (section 14). In section 13, an input whose script comes
from an account now carries the key origins of its keys (rule T6), which
closes open question 9. No input of the batch vectors comes from an
account, so they still apply: a batch built now differs from theirs only in
`spec_version`. Reports and batches now carry `spec_version` 0.4.0.

**0.3.0.** Adds unsigned transactions (section 13): destinations from
watch-only descriptors, rules T1 to T6, the build codes, the batch with its
schema, and the batch vectors. Sections 3 to 12 did not change, so the
exposure and plan vectors still apply; reports now carry `spec_version`
0.3.0.

**0.2.0.** Adds the cost model (section 10); the `keys`, `output_script_bytes`
and `notes` fields of the registry and its publication as a file; the default
target; the `none` action with `NO_UTXO`; the plan codes `SPLIT` and
`SIZE_UNKNOWN`; `rank` and `target` in the plan entry; `summary.by_action`;
the report schema; and the plan vectors. Rule P4 now compares the value left
after the fee with the dust threshold instead of with zero. Sections 3 to 8
did not change, so the exposure vectors of 0.1.0 still apply.
