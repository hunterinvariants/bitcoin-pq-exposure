# Exposure report

Chain state at block 978700 (`00000000000000000001d25d48bddbe862d92973336bfcbda402f3cec368a369`), read through the `memory` backend at detection level 1. Specification 0.5.0, scenario set 2026-12.

## Summary

| Class | Meaning | Key groups | Unspent outputs | Value |
|---|---|--:|--:|--:|
| `at_rest_by_type` | The key is in the script itself | 3 | 6 | 50.02075160 BTC |
| `at_rest_by_history` | The key has appeared on chain | 4 | 9 | 130,015.22193298 BTC |
| `at_rest_declared` | The key is known off chain, as declared | 1 | 2 | 69,370.16628020 BTC |
| `spend_only` | A hash hides the key until it is spent | 3 | 6 | 117,882.97857536 BTC |
| `not_applicable` | No elliptic-curve key controls the output | 4 | 1 | 0.00000001 BTC |
| `unknown` | The scanner cannot analyse the script | 1 | 0 | 0.00000000 BTC |
| **Total** | | **16** | **24** | **317,318.38754015 BTC** |

**Exposed at rest:** 199,435.40896478 BTC in 17 unspent outputs, 62.9 % of the value scanned. The keys of these outputs are already known, so an attacker who can derive a private key from its public key does not have to wait for a spend.

**Outside the scan set:** the keys of 2 key groups also hold 0.00002293 BTC in 4 unspent outputs on other scripts, 0.00002293 BTC of it exposed at rest. These scripts are not in the scan set, so their coins are in none of the totals above and in no plan. The key groups below list them.

## Declarations

- `XPUB_SHARED` for `bc1qa5wkgaew2dkv56kfvj49j0av5nml45x9ek9hz6`: "invented for test vector tv13-p2wpkh-declared-xpub, says nothing about the owner"

## Plan

Registry `2026-12`, feerate 6 sat/vB. Sizes and fees are upper bounds: every signature is counted at the largest size a standard signature can have.

| Action | Key groups | Unspent outputs | Value | Transactions | Size | Fees |
|---|--:|--:|--:|--:|--:|--:|
| `sweep` | 6 | 14 | 199,435.40894826 BTC | 6 | 1,876 vB | 11,256 sat |
| `hold` | 5 | 10 | 117,882.97859189 BTC | - | - | - |
| `none` | 5 | 0 | 0.00000000 BTC | - | - | - |

### Sweep, in this order

| Rank | Key group | Class | Value | To | Transactions | Size | Fee |
|--:|---|---|--:|---|--:|--:|--:|
| 1 | `kg_57e04062e0c58da8` | `at_rest_by_history` | 130,010.07837046 BTC | `p2wsh_fresh` | 1 | 333 vB | 1,998 sat |
| 2 | `kg_348dc4a6a27203ca` | `at_rest_by_type` | 50.02006337 BTC | `p2wpkh_fresh` | 1 | 629 vB | 3,774 sat |
| 3 | `kg_b8796a6b43d67b71` | `at_rest_by_history` | 5.12207649 BTC | `p2wpkh_fresh` | 1 | 178 vB | 1,068 sat |
| 4 | `kg_3ed3266ccf48228b` | `at_rest_by_history` | 0.02146951 BTC | `p2wpkh_fresh` | 1 | 401 vB | 2,406 sat |
| 5 | `kg_3c955c3f3f893da6` | `at_rest_by_type` | 0.00068823 BTC | `p2wpkh_fresh` | 1 | 157 vB | 942 sat |
| 6 | `kg_3b3b4e517229446f` | `at_rest_declared` | 69,370.16628020 BTC | `p2wpkh_fresh` | 1 | 178 vB | 1,068 sat |

- Each key group moves in its own transactions, to keys that were never used. Moving several groups in one transaction would save fees and link them on chain; this plan does not do it.
- The standard targets protect coins at rest against `long_exposure` only. A sweep shows the old key while it waits for confirmation, and coins moved now have to move again once a target that protects against `short_exposure` is active.
- 1 key group exposed at rest holds nothing now. Coins sent to its scripts later are exposed as soon as they arrive.
- The keys of 2 key groups also hold 0.00002293 BTC on scripts outside the scan set (`OUTSIDE_SCAN_SET`). This plan leaves those coins out. Scan their scripts too to move them with the rest of their groups.

## Key groups

All scripts of one key are one key group: a reveal of the key exposes every output in it. Within each class the groups are ordered by value.

### `at_rest_by_type`: the key is in the script itself

3 key groups, 50.02075160 BTC. Long-exposure attack: affected. Short-exposure attack: affected.

1. p2pk script `410496b538e853519c726a2c91e61ec1…c858eeac`, `12c6DSiU4Rq3P4ZxziKxzrL5LmMBrzjrJX`: **50.02006337 BTC** in 4 unspent outputs
   - Key group `kg_348dc4a6a27203ca`
   - Reasons: `P2PK`, `KEY_SEEN_ELSEWHERE`
   - Evidence for `KEY_SEEN_ELSEWHERE`: output 0 of transaction `0e3e2357e806b6cdb1f70b54c3a3a17b6714ee1f0e68bebb44a74b1efd512098` in block 1
   - Exposed since block 1
   - Flags: `MULTI_UTXO`
   - Plan: `sweep`, rank 2, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 629 vB, 3,774 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 641 vB, 3,846 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 641 vB, 3,846 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 641 vB, 3,846 sat
   - Unspent outputs: `0e3e2357e806b6cdb1f70b54c3a3a17b6714ee1f0e68bebb44a74b1efd512098:0` (50.00000000 BTC), `308bc3b8c3987ce86f2af1c32a6e8727f18cb151604b26ab0ce6b21ae5b500b1:0` (0.00005000 BTC), `cb2679bfd0a557b2dc0d8a6116822f3fcbe281ca3f3e18d3855aa7ea378fa373:0` (0.00001337 BTC), `d6be34ccf6edddc3cf69842dce99fe503bf632ba2c2adb0f95c63f6706ae0c52:1` (0.02000000 BTC)
2. `bc1p5d7rjq7g6rdk2yhzks9smlaqtedr4dekq08ge8ztwac72sfr9rusxg3297`: **0.00068823 BTC** in 2 unspent outputs
   - Key group `kg_3c955c3f3f893da6`
   - Reasons: `P2TR_OUTPUT_KEY`
   - Flags: `MULTI_UTXO`
   - Plan: `sweep`, rank 5, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 157 vB, 942 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 169 vB, 1,014 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 169 vB, 1,014 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 169 vB, 1,014 sat
   - Unspent outputs: `33e794d097969002ee05d336686fc03c9e15a597c1b9827669460fac98799036:1` (0.00067230 BTC), `d6c4c00bfff21ed716789b27cad422ef3a61e6db7a7c6f7442aad7c80690633f:0` (0.00001593 BTC)
3. bare_multisig script `514104cc71eb30d653c0c3163990c47b…42af52ae`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_a027bacf55e6eded`
   - Reasons: `BARE_MULTISIG`
   - Keys: 1 of 2 needed to spend
   - Plan: `none` (`NO_UTXO`)

### `at_rest_by_history`: the key has appeared on chain

4 key groups, 130,015.22193298 BTC, and 0.00002293 BTC outside the scan set. Long-exposure attack: affected. Short-exposure attack: affected.

1. `bc1qgdjqv0av3q56jvd82tkdjpy7gdp9ut8tlqmgrpmv24sq90ecnvqqjwvw97`: **130,010.07837046 BTC** in 2 unspent outputs
   - Key group `kg_57e04062e0c58da8`
   - Reasons: `SPENT_SAME_SCRIPT`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `7910fdb3063ddd617eee659bfba1852f2e68be80e4e772590be3bcfe2ac944a4` in block 899592
   - Exposed since block 899592
   - Flags: `MULTI_UTXO`
   - Keys: 3 of 5 needed to spend
   - Plan: `sweep`, rank 1, to `p2wsh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wsh_fresh` (standard, exact): 1 transaction, 333 vB, 1,998 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 333 vB, 1,998 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 333 vB, 1,998 sat
   - Unspent outputs: `0c3a384d2d9f2dbd668b572e43eadca18b37228d1b8a498e424bd3e75bb3c715:0` (0.00000546 BTC), `7910fdb3063ddd617eee659bfba1852f2e68be80e4e772590be3bcfe2ac944a4:1` (130,010.07836500 BTC)
2. `bc1qm34lsc65zpw79lxes69zkqmk6ee3ewf0j77s3h`: **5.12207649 BTC** in 2 unspent outputs
   - Key group `kg_b8796a6b43d67b71`
   - Outside the scan set: `1M6V17HCv255sevEvB4P9fjZYoJC6z9NBJ`, `3M1yMSrjGZRVwz78a65cx6d5vkkGkx5sZN`: **0.00001200 BTC** in 2 unspent outputs
   - Reasons: `SPENT_SAME_SCRIPT`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `395d4958df7928c485416b597dd4f8007395e3f983163d7794cd63c59cdbed55` in block 973754
   - Exposed since block 973754
   - Flags: `MULTI_UTXO`
   - Plan: `sweep`, rank 3, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 178 vB, 1,068 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 190 vB, 1,140 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 190 vB, 1,140 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 190 vB, 1,140 sat
   - Unspent outputs: `38f55a62881b9613c9a0421bd4a67d57c826dcd11d04c9ed55235acaf828cd73:0` (5.12143810 BTC), `54d6a058c30a631fc2de95c91ffa48c531ae5ac160bd02c846195b3ece705022:1` (0.00063839 BTC)
   - Unspent outputs outside the scan set: `9fe2f315866a8d740011c1195ecd6ca8cfc473e6450c1afc42525fc9d38cf1bd:1` (0.00000600 BTC), `9fe2f315866a8d740011c1195ecd6ca8cfc473e6450c1afc42525fc9d38cf1bd:2` (0.00000600 BTC)
3. `1dice8EMZmqKvrGE4Qc9bUFf9PX3xaYDp`: **0.02146951 BTC** in 2 unspent outputs
   - Key group `kg_3ed3266ccf48228b`
   - Reasons: `SPENT_SAME_SCRIPT`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `eebbf6cc82c223def845695dc756454e1cfc5b9a0e095d2833624cab276b9401` in block 471276
   - Exposed since block 471276
   - Flags: `MULTI_UTXO`
   - Plan: `sweep`, rank 4, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 401 vB, 2,406 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 413 vB, 2,478 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 413 vB, 2,478 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 413 vB, 2,478 sat
   - Unspent outputs: `9c87b4ba69db08978257ec8268d1c24fd138836443a5dc390188b0a70eec21bd:6` (0.00000001 BTC), `aed8102c032873feef81866fa20dc11486047981d87d053585c28668c6f12a88:1` (0.02146950 BTC)
4. `bc1qr3zln6475yp6lpcjtjs7y4r2td9mgs8jpc3u0m`, `3M219KR5vEneNb47ewrPfWyb5jQ2DjxRP6`: **0.00001652 BTC** in 3 unspent outputs
   - Key group `kg_ddacc51308c8629e`
   - Outside the scan set: `13aVkQXADbRQFE8BCziV4a3Hn1nzprSxAD`: **0.00001093 BTC** in 2 unspent outputs
   - Reasons: `SPENT_SAME_SCRIPT`, `SPENT_SIBLING_SCRIPT`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `a28bc0a68ca5350a2ef39960094548f72783754e892982563d98aeed0a5c9664` in block 978609
   - Evidence for `SPENT_SIBLING_SCRIPT`: input 0 of transaction `a28bc0a68ca5350a2ef39960094548f72783754e892982563d98aeed0a5c9664` in block 978609, which spent `3M219KR5vEneNb47ewrPfWyb5jQ2DjxRP6`
   - Exposed since block 978609
   - Flags: `MULTI_UTXO`, `UNECONOMIC`
   - Plan: `hold` (`HOLD_UNECONOMIC`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 292 vB, 1,752 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 304 vB, 1,824 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 304 vB, 1,824 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 304 vB, 1,824 sat
   - Unspent outputs: `6b1d3aaff63b9c3d7eea91fd2a5b81827077bc96151b3e4fc692c5a6fee3b262:0` (0.00000546 BTC), `ea05ae48db1f0186dbb722063cecbcaea3f23ce4c785f3a7b112aa794c1e0d40:0` (0.00000560 BTC), `fbbf922a77d64ec425cd98138ffa387da771ce71a2f310bb4b9bec8a8c884e77:0` (0.00000546 BTC)
   - Unspent outputs outside the scan set: `25a70b037a76051161dd621bd20539a63b50db49cd6d7fc9c8dcd9d7f36700e8:2` (0.00000546 BTC), `25a70b037a76051161dd621bd20539a63b50db49cd6d7fc9c8dcd9d7f36700e8:3` (0.00000547 BTC)

### `at_rest_declared`: the key is known off chain, as declared

1 key group, 69,370.16628020 BTC. Long-exposure attack: affected. Short-exposure attack: affected.

1. `bc1qa5wkgaew2dkv56kfvj49j0av5nml45x9ek9hz6`: **69,370.16628020 BTC** in 2 unspent outputs
   - Key group `kg_3b3b4e517229446f`
   - Reasons: `XPUB_SHARED`
   - Flags: `MULTI_UTXO`
   - Plan: `sweep`, rank 6, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 178 vB, 1,068 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 190 vB, 1,140 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 190 vB, 1,140 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 190 vB, 1,140 sat
   - Unspent outputs: `0d13a52e3b640d05cdf31b41f335b327f126cb79d9eec1e2bc46556ef30a0b57:0` (1.00000000 BTC), `3f036ff88bb851b57a1e28780dbce35a6457a8b57995c095b55b3b0cf48ba9fd:0` (69,369.16628020 BTC)

### `spend_only`: a hash hides the key until it is spent

3 key groups, 117,882.97857536 BTC. Long-exposure attack: not affected. Short-exposure attack: affected once spent.

1. `1FeexV6bAHb8ybZjqQMjJrcCrHGW9sb6uF`: **79,956.00100000 BTC** in 2 unspent outputs
   - Key group `kg_9c985cadf5f462a8`
   - Reasons: `HASHED_NEVER_SHOWN`
   - Flags: `MULTI_UTXO`
   - Plan: `hold` (`HOLD_NOT_EXPOSED`)
   - Options: `p2wpkh_fresh` (standard, exact): no size; `p2wsh_fresh` (standard, exact): no size; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): no size; `p2mr_shrincs` (research, estimate): no size
   - Unspent outputs: `4168b0204c96cf05ca0c375467526f36d85aa9eb2f980c09b60db58198a78355:1` (0.00100000 BTC), `e67a0550848b7932d7796aeea16ab0e48a5cfe81c4e8cca2c5b03e0416850114:0` (79,956.00000000 BTC)
2. `3LQUu4v9z6KNch71j7kbj8GPeAGUo1FW6a`: **37,926.97748289 BTC** in 2 unspent outputs
   - Key group `kg_6e7b82f1c8b6f26d`
   - Reasons: `HASHED_NEVER_SHOWN`
   - Flags: `MULTI_UTXO`, `SCRIPT_UNKNOWN`
   - Plan: `hold` (`HOLD_NOT_EXPOSED`)
   - Options: `p2wsh_fresh` (standard, exact): no size; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): no size; `p2mr_shrincs` (research, estimate): no size
   - Unspent outputs: `1b652192e01e33fa5b31bac71a70005b5d1757a724c565a354a8fda86f213ce4:1` (37,926.97744959 BTC), `f95e5381e2237c7f5a21f7a5ac9bf99a91b6a094e8906d7bb6e90b953297bad3:0` (0.00003330 BTC)
3. `1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa`: **0.00009247 BTC** in 2 unspent outputs
   - Key group `kg_6191c3b590bfcfa0`
   - Reasons: `HASHED_NEVER_SHOWN`
   - Flags: `MULTI_UTXO`
   - Plan: `hold` (`HOLD_NOT_EXPOSED`)
   - Options: `p2wpkh_fresh` (standard, exact): no size; `p2wsh_fresh` (standard, exact): no size; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): no size; `p2mr_shrincs` (research, estimate): no size
   - Unspent outputs: `54e48e5f5c656b26c3bca14a8c95aa583d07ebe84dde3b7dd4a78f4e4186e713:946` (0.00000001 BTC), `be6a362c351379b4c53c27a99f4eb928ec182ade1231b0b8cae0d46d1c3e7424:1` (0.00009246 BTC)

### `not_applicable`: no elliptic-curve key controls the output

4 key groups, 0.00000001 BTC. Long-exposure attack: not affected. Short-exposure attack: not affected.

1. bare_multisig script `5141e4cf0200067daf13255044462d31…5cf953ae`: **0.00000001 BTC** in 1 unspent output
   - Key group `kg_24794bb2457e6e37`
   - Reasons: `UNSPENDABLE`
   - Plan: `hold` (`HOLD_NO_KEY`)
   - Unspent outputs: `54e48e5f5c656b26c3bca14a8c95aa583d07ebe84dde3b7dd4a78f4e4186e713:0` (0.00000001 BTC)
2. op_return script `6a2f49206c696b65205363686e6f7272…75673432`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_6a2356b240e6d9eb`
   - Reasons: `UNSPENDABLE`
   - Plan: `none` (`NO_UTXO`)
3. witness_invalid script `00050102030405`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_a2989dd36a0d6134`
   - Reasons: `UNSPENDABLE`
   - Plan: `none` (`NO_UTXO`)
4. `bc1pfeessrawgf`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_a6fe0f77b8f1ea88`
   - Reasons: `NO_EC_KEY`
   - Plan: `none` (`NO_UTXO`)

### `unknown`: the scanner cannot analyse the script

1 key group, 0.00000000 BTC. Long-exposure attack: unknown. Short-exposure attack: unknown.

1. `bc1zzmv50jjgxxhww6ve4g5zpewrkjqhr06fyujpm20tuezdlxmfphcqfc80ve`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_be9c1885b46e85f6`
   - Reasons: `UNKNOWN_WITNESS_VERSION`
   - Plan: `none` (`NO_UTXO`)

## Codes in this report

- `P2PK`: the script is a public key followed by OP_CHECKSIG.
- `BARE_MULTISIG`: the script is a bare multisig with valid keys in it.
- `P2TR_OUTPUT_KEY`: a Taproot output: its output key is in the script.
- `SPENT_SAME_SCRIPT`: a confirmed input spent an output with this script and showed the key, or the script behind its hash.
- `SPENT_SIBLING_SCRIPT`: a confirmed input spent another script of the same key hash and showed the key.
- `KEY_SEEN_ELSEWHERE`: the key appears elsewhere on chain, in an output or an input.
- `XPUB_SHARED`: declared: the xpub or descriptor was given to a third party.
- `HASHED_NEVER_SHOWN`: a hash hides the key, and no reveal was found.
- `UNSPENDABLE`: the output can never be spent.
- `NO_EC_KEY`: the output can be spent without an elliptic-curve signature.
- `UNKNOWN_WITNESS_VERSION`: a witness version that has no meaning in consensus yet.
- `MULTI_UTXO`: two or more unspent outputs on one key. The first spend shows the key for all of them.
- `SCRIPT_UNKNOWN`: P2SH or P2WSH whose contents are unknown, so the keys inside are unknown too.
- `UNECONOMIC`: at this feerate a sweep would leave less than the dust limit after its fee.
- `EXPOSED_AT_REST`: the key is exposed at rest. Move the coins to the target.
- `HOLD_NOT_EXPOSED`: a hash hides the key. Moving the coins would show it and gain nothing. When they are spent, spend the whole group at once.
- `HOLD_UNECONOMIC`: the key is exposed, but a sweep would cost more than it saves.
- `HOLD_NO_KEY`: no elliptic-curve key controls the output, so there is no key to move away from.
- `NO_UTXO`: the group holds nothing at this block, so there is nothing to move.
- `OUTSIDE_SCAN_SET`: the keys of the group also hold coins on scripts outside the scan set, which this plan leaves out. Scan those scripts too, for example with the descriptor of their type, to plan them with the rest of the group.

## What this scan cannot see

- `spend_only` means that no reveal was found at this detection level. It is not proof that nobody knows the key.
- At detection level 1 a key is found on chain only where it was shown by a script of the scan set or its sibling scripts.
- Coins of a key outside the scan set are found only on the P2PKH, P2WPKH and P2SH-P2WPKH scripts of its key hash, or of the key of a P2PK script.
- Unconfirmed transactions were not read. A key shown by one is not reported, and an output it spends is missing.
- Keys given away off chain are known only if they were declared.
- `unknown` is never a sign that an output is safe.
