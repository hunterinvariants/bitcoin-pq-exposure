# Exposure report

Chain state at block 978845 (`000000000000000000009e632213f10985fb0c660dab0e8a3b9f46c15c5773b5`), read through the `esplora` backend at detection level 1. Specification 0.3.0, scenario set 2026-12.

## Summary

| Class | Meaning | Key groups | Unspent outputs | Value |
|---|---|--:|--:|--:|
| `at_rest_by_type` | The key is in the script itself | 100 | 107 | 4,918.00034331 BTC |
| **Total** | | **100** | **107** | **4,918.00034331 BTC** |

**Exposed at rest:** 4,918.00034331 BTC in 107 unspent outputs, 100.0 % of the value scanned. The keys of these outputs are already known, so an attacker who can derive a private key from its public key does not have to wait for a spend.

## Plan

Registry `2026-12`, feerate 10 sat/vB. Sizes and fees are upper bounds: every signature is counted at the largest size a standard signature can have.

| Action | Key groups | Unspent outputs | Value | Transactions | Size | Fees |
|---|--:|--:|--:|--:|--:|--:|
| `sweep` | 99 | 107 | 4,918.00034331 BTC | 99 | 16,257 vB | 162,570 sat |
| `none` | 1 | 0 | 0.00000000 BTC | - | - | - |

### Sweep, in this order

| Rank | Key group | Class | Value | To | Transactions | Size | Fee |
|--:|---|---|--:|---|--:|--:|--:|
| 1 | `kg_3e9e3a983a1ebe5b` | `at_rest_by_type` | 50.00007777 BTC | `p2wpkh_fresh` | 1 | 269 vB | 2,690 sat |
| 2 | `kg_348dc4a6a27203ca` | `at_rest_by_type` | 50.00005777 BTC | `p2wpkh_fresh` | 1 | 383 vB | 3,830 sat |
| 3 | `kg_64e70afbb9250d07` | `at_rest_by_type` | 50.00005777 BTC | `p2wpkh_fresh` | 1 | 383 vB | 3,830 sat |
| 4 | `kg_0a036aba2f3c5a38` | `at_rest_by_type` | 50.00005000 BTC | `p2wpkh_fresh` | 1 | 269 vB | 2,690 sat |
| 5 | `kg_1a727f5b8af6a6d6` | `at_rest_by_type` | 50.00005000 BTC | `p2wpkh_fresh` | 1 | 269 vB | 2,690 sat |
| 6 | `kg_64ae8f3e48f1928c` | `at_rest_by_type` | 50.00005000 BTC | `p2wpkh_fresh` | 1 | 269 vB | 2,690 sat |
| 7 | `kg_031d2bc0d87b6466` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 8 | `kg_09932c99f8b13d9f` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 9 | `kg_0b2690cedd1d3c3b` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 10 | `kg_0ca5295e3eff56f4` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 11 | `kg_0d5105d8cf09e851` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 12 | `kg_0dd21e8e19b22c2e` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 13 | `kg_0e6b621a7da1c55e` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 14 | `kg_0e992b19f97af6fe` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 15 | `kg_0f50f1defb8c7c5f` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 16 | `kg_16d41c65c5640ceb` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 17 | `kg_17c47757051a9abe` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 18 | `kg_1a5ff6ddc6cc0c34` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 19 | `kg_1a7a70b29f776ebc` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 20 | `kg_1dd8bc0b649bcaa7` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 21 | `kg_1f140dac59f5bcc7` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 22 | `kg_24720d8e1c30f12c` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 23 | `kg_24f7afab1f59fae7` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 24 | `kg_26ca0626113a0cd6` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 25 | `kg_29bd29c7d703c585` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 26 | `kg_31e6a32a0d219fa1` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 27 | `kg_3269b568f71d5df6` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 28 | `kg_3368faa318ed182c` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 29 | `kg_343a777e871d95c4` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 30 | `kg_38d7cb4d65435dbe` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 31 | `kg_3912f53c56ff4ea7` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 32 | `kg_3986ede4d5bb5ffa` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 33 | `kg_39b7ee0c882f4260` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 34 | `kg_41182bf7c070072a` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 35 | `kg_41ee33faf7ad73c6` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 36 | `kg_46bb0371d59af168` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 37 | `kg_4cd294c13ac3e5c5` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 38 | `kg_4d95d64b6140c57d` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 39 | `kg_55fc08ef810948ae` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 40 | `kg_563447dd264d8ff1` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 41 | `kg_566a4237212f620a` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 42 | `kg_5a98e0f4507fd0c4` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 43 | `kg_607f6cdc32550423` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 44 | `kg_61e9048460c76636` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 45 | `kg_62724011c1dd0ca9` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 46 | `kg_669a634880387acd` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 47 | `kg_6783253773968db5` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 48 | `kg_6808b6ac436b3fd6` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 49 | `kg_69ca09f94f9556bd` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 50 | `kg_6a173092e52ae8c5` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 51 | `kg_6bed3a05f50cf87d` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 52 | `kg_6c90d295099718f6` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 53 | `kg_776666a42a5c2f41` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 54 | `kg_793160d2c7a2fb96` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 55 | `kg_7973a89a7ced9979` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 56 | `kg_7a5166efa1536a53` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 57 | `kg_7b163dc92f22b934` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 58 | `kg_7f994465892dc0c5` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 59 | `kg_82c28860e569e3c7` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 60 | `kg_83046a314956df73` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 61 | `kg_87d6bec2addcee80` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 62 | `kg_8c6851404f6441a2` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 63 | `kg_8ec87ea65ab56e5e` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 64 | `kg_936c25b61812bb3e` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 65 | `kg_947161d2d643a240` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 66 | `kg_959f5d1fc8080151` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 67 | `kg_95e1b369542e188d` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 68 | `kg_98a2f1d86ec7db70` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 69 | `kg_9a728222daee6a7e` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 70 | `kg_a48590d987ced96d` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 71 | `kg_a8750f7619ddb27a` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 72 | `kg_a9d681147755eabe` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 73 | `kg_abc02619a79f8539` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 74 | `kg_ac5f63898cfbfd3e` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 75 | `kg_ad5520f182001aac` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 76 | `kg_ae45bb68421467db` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 77 | `kg_aea589cbf98bf560` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 78 | `kg_afecac38079aca12` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 79 | `kg_b1158b42011935b2` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 80 | `kg_b3581ff01ca31654` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 81 | `kg_c231159b082e7e59` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 82 | `kg_c2382f60d8cf5fe6` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 83 | `kg_c46f9017973d2022` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 84 | `kg_c6e750705b39c613` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 85 | `kg_c79bd72065278813` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 86 | `kg_d00676f0a8847bb4` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 87 | `kg_d6f6192e27d5c619` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 88 | `kg_d90a649f75d4aa67` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 89 | `kg_e23bd097cef79444` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 90 | `kg_e27228203eb77815` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 91 | `kg_e2b47d4201819c3d` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 92 | `kg_e50dd05948d7fc6a` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 93 | `kg_e835c5ba1e610ed6` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 94 | `kg_ee81467bee390369` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 95 | `kg_f42f194e2483a22a` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 96 | `kg_f5d9ec6cb184a6a1` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 97 | `kg_f6e328d86556b368` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 98 | `kg_feb3e2fe15d121ea` | `at_rest_by_type` | 50.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |
| 99 | `kg_786929a9e558952c` | `at_rest_by_type` | 18.00000000 BTC | `p2wpkh_fresh` | 1 | 155 vB | 1,550 sat |

- Each key group moves in its own transactions, to keys that were never used. Moving several groups in one transaction would save fees and link them on chain; this plan does not do it.
- The standard targets protect coins at rest against `long_exposure` only. A sweep shows the old key while it waits for confirmation, and coins moved now have to move again once a target that protects against `short_exposure` is active.
- 1 key group exposed at rest holds nothing now. Coins sent to its scripts later are exposed as soon as they arrive.

## Key groups

All scripts of one key are one key group: a reveal of the key exposes every output in it. Within each class the groups are ordered by value.

### `at_rest_by_type`: the key is in the script itself

100 key groups, 4,918.00034331 BTC. Long-exposure attack: affected. Short-exposure attack: affected.

1. p2pk script `41047fcd0b4211b1c3cde62dcea8da19…c61fc1ac`: **50.00007777 BTC** in 2 unspent outputs
   - Key group `kg_3e9e3a983a1ebe5b`
   - Reasons: `P2PK`
   - Flags: `MULTI_UTXO`
   - Plan: `sweep`, rank 1, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 269 vB, 2,690 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 281 vB, 2,810 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 281 vB, 2,810 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 281 vB, 2,810 sat
   - Unspent outputs: `3c0db11484606a63b04ef4b8adcd665655939d3932ab1ebe90d1dfc5f077ca95:0` (50.00000000 BTC), `48fd11fe6afe22ba59742537efb26c1abcd110a981c7aecb2ccac37ba68ff58f:0` (0.00007777 BTC)
2. p2pk script `410496b538e853519c726a2c91e61ec1…c858eeac`: **50.00005777 BTC** in 3 unspent outputs
   - Key group `kg_348dc4a6a27203ca`
   - Reasons: `P2PK`
   - Flags: `MULTI_UTXO`
   - Plan: `sweep`, rank 2, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 383 vB, 3,830 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 395 vB, 3,950 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 395 vB, 3,950 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 395 vB, 3,950 sat
   - Unspent outputs: `0e3e2357e806b6cdb1f70b54c3a3a17b6714ee1f0e68bebb44a74b1efd512098:0` (50.00000000 BTC), `308bc3b8c3987ce86f2af1c32a6e8727f18cb151604b26ab0ce6b21ae5b500b1:0` (0.00005000 BTC), `a2e6580599d949ebcdebd85888e7abbf3ce5113bbaa276bb2ce0b722fcaa3aa2:1` (0.00000777 BTC)
3. p2pk script `41047211a824f55b505228e4c3d5194c…316b77ac`: **50.00005777 BTC** in 3 unspent outputs
   - Key group `kg_64e70afbb9250d07`
   - Reasons: `P2PK`
   - Flags: `MULTI_UTXO`
   - Plan: `sweep`, rank 3, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 383 vB, 3,830 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 395 vB, 3,950 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 395 vB, 3,950 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 395 vB, 3,950 sat
   - Unspent outputs: `363b51af1b3892fe94df43d2287161d8f6d904934af6fe78b7eca840f11bfa01:0` (0.00005000 BTC), `972f52ddbab7114c901d6b42610bbe48312dbaad5bba77b008a50d32481ec7c7:1` (0.00000777 BTC), `9b0fc92260312ce44e74ef369f5c66bbb85848f2eddd5a7a1cde251e54ccfdd5:0` (50.00000000 BTC)
4. p2pk script `410456579536d150fbce94ee62b47db2…facfd8ac`: **50.00005000 BTC** in 2 unspent outputs
   - Key group `kg_0a036aba2f3c5a38`
   - Reasons: `P2PK`
   - Flags: `MULTI_UTXO`
   - Plan: `sweep`, rank 4, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 269 vB, 2,690 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 281 vB, 2,810 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 281 vB, 2,810 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 281 vB, 2,810 sat
   - Unspent outputs: `63522845d294ee9b0188ae5cac91bf389a0c3723f084ca1025e7d9cdfe481ce1:0` (50.00000000 BTC), `9d66b5d55c7f0a28cedb931aecc13f71b69b35ab4d6565fa69f515b2a514eb5a:0` (0.00005000 BTC)
5. p2pk script `410494b9d3e76c5b1629ecf97fff95d7…3cd5aaac`: **50.00005000 BTC** in 2 unspent outputs
   - Key group `kg_1a727f5b8af6a6d6`
   - Reasons: `P2PK`
   - Flags: `MULTI_UTXO`
   - Plan: `sweep`, rank 5, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 269 vB, 2,690 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 281 vB, 2,810 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 281 vB, 2,810 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 281 vB, 2,810 sat
   - Unspent outputs: `999e1c837c76a1b7fbb7e57baf87b309960f5ffefbf2a9b95dd890602272f644:0` (50.00000000 BTC), `bbebeb0e826b016fa96a7c61802b61263d900f02949a6cd430562ad9c5737304:0` (0.00005000 BTC)
6. p2pk script `4104184f32b212815c6e522e66686324…efb867ac`: **50.00005000 BTC** in 2 unspent outputs
   - Key group `kg_64ae8f3e48f1928c`
   - Reasons: `P2PK`
   - Flags: `MULTI_UTXO`
   - Plan: `sweep`, rank 6, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 269 vB, 2,690 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 281 vB, 2,810 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 281 vB, 2,810 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 281 vB, 2,810 sat
   - Unspent outputs: `637571f61146edb77e4bd9f7662bb48f2486e947cf483d50aace9a764d3114ab:0` (0.00005000 BTC), `df2b060fa2e5e9c8ed5eaf6a45c13753ec8c63282b2688322eba40cd98ea067a:0` (50.00000000 BTC)
7. p2pk script `41041ff327e119b244f3c6140c13f94f…ad838aac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_031d2bc0d87b6466`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 7, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `41b48c64cba68c21e0b7b37f589408823f112bb7cbccef4aece29df25347ffb4:0` (50.00000000 BTC)
8. p2pk script `4104ea258025b3a5fa9352ab84951c11…66d208ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_09932c99f8b13d9f`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 8, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `19521c62482ac299b37c8ae4eab67abd150e3c21dc66b7e2b0919444769ee2ed:0` (50.00000000 BTC)
9. p2pk script `4104d3a4fd2722f5754102b96cd8b8ec…987b34ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_0b2690cedd1d3c3b`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 9, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `f399cb6c5bed7bb36d44f361c29dd5ecf12deba163470d8835b7ba0c4ed8aebd:0` (50.00000000 BTC)
10. p2pk script `410433b8523d01fa02c9ff12b73bb4e6…41479cac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_0ca5295e3eff56f4`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 10, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `c39bde3039372f835ca96f15d5f38df585fac24a316d28cb5febae7c4af15cb4:0` (50.00000000 BTC)
11. p2pk script `41043fcbb41d06811e2df06c70dbf78e…a908fcac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_0d5105d8cf09e851`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 11, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `701ce76c033e0b03fa79503770a5874840373e30cd9c1eca472ec66617f3a3ee:0` (50.00000000 BTC)
12. p2pk script `41041ef7071c442fef11b695edb2c555…6486feac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_0dd21e8e19b22c2e`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 12, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `d3dc9be5d58809579e56cdd64e78257ecd24e2726cf26ef0a698f4e5c07670b5:0` (50.00000000 BTC)
13. p2pk script `4104ad6f8b8c71859ab32eb863c88f33…96c88fac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_0e6b621a7da1c55e`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 13, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `81b896b98663fb6238c9643545eba3a1b32933f96e1a33d122efed5ab7165f2d:0` (50.00000000 BTC)
14. p2pk script `4104804d71f6a91c908a973cae7ef436…dd61edac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_0e992b19f97af6fe`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 14, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `bdeaa0089cd84670da5e6385f0185c2d7978bf57a1aa5540d3ff3b3eabaa1210:0` (50.00000000 BTC)
15. p2pk script `4104180bfa57bff462c7641fa0b91efe…4edbf3ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_0f50f1defb8c7c5f`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 15, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `223b0620a8f1c1f23a2ebf8032ed11321b921017d01974e74cddd651319b5474:0` (50.00000000 BTC)
16. p2pk script `410455f09e54cc544e9f61d0394db1be…8d0b34ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_16d41c65c5640ceb`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 16, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `32edede0b7d0c37340a665de057f418df634452f6bb80dcb8a5ff0aeddf1158a:0` (50.00000000 BTC)
17. p2pk script `41046154d4ed678ddf5fbb9e09ef7d1c…185e36ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_17c47757051a9abe`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 17, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `1484c18ba443b13851098597d8cb6d49d5983eab63c53d6b0dcc565612e7ca6b:0` (50.00000000 BTC)
18. p2pk script `4104aef905809d1004da2b0187dd5198…ded840ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_1a5ff6ddc6cc0c34`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 18, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `9e2eaf1d7e5178a2d116f331c340f1f7fd6de7540783ac36a7054fe9a4d64943:0` (50.00000000 BTC)
19. p2pk script `4104da82f7361830281e40cf9a8fbc5f…30dd8bac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_1a7a70b29f776ebc`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 19, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `ddd4d06365155ab4caaaee552fb3d8643207bd06efe14f920698a6dd4eb22ffa:0` (50.00000000 BTC)
20. p2pk script `4104737918981d5f4caa7efd6c11cccd…44204cac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_1dd8bc0b649bcaa7`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 20, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `47c981c4193d62d9d33b59fe1a6de9c27ff78d9f9003325b61e686a720673626:0` (50.00000000 BTC)
21. p2pk script `4104fcc2888ca91cf0103d8c5797c256…6425ddac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_1f140dac59f5bcc7`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 21, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `d3ad39fa52a89997ac7381c95eeffeaf40b66af7a57e9eba144be0a175a12b11:0` (50.00000000 BTC)
22. p2pk script `41041ada81ea00c11098d2f52c20d5aa…feb0c5ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_24720d8e1c30f12c`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 22, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `540a7e54fd64478554519f1b2d643ecc888c5030631487f9cfc530b71d281309:0` (50.00000000 BTC)
23. p2pk script `4104066687fe17381d3ea7490b084a2e…06d492ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_24f7afab1f59fae7`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 23, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `f15c7c51118c1dc93129a9f4999c7768ef2ff8cda3230f56d32576518c5f9349:0` (50.00000000 BTC)
24. p2pk script `4104be296437b546e1c6e70d2f98552c…9f9163ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_26ca0626113a0cd6`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 24, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `d0d31488af1205e17630a459d0e2874d18e3102bee42b4dd3806dd9169638b66:0` (50.00000000 BTC)
25. p2pk script `410438a186480a0dba427b44e72dbcfa…274091ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_29bd29c7d703c585`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 25, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `9635054e3de101ea39dcfa5f4cec63ceb1205db6e0a99304c8db2b3a162137e4:0` (50.00000000 BTC)
26. p2pk script `41046312c744cb656147691503095902…042f11ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_31e6a32a0d219fa1`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 26, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `e690daeb9f73d29d8a22cb4b5ec29970e9b32283d4376adeaad8691ccb449a68:0` (50.00000000 BTC)
27. p2pk script `41042b08ebb6ada0057e47a125d0a2e9…ca7d28ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_3269b568f71d5df6`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 27, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `e0175970efb4417950921bfcba2a3a1e88c007c21232ff706009cc70b89210b4:0` (50.00000000 BTC)
28. p2pk script `410492ade9a7a1fde25016c02d223e2f…4c248aac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_3368faa318ed182c`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 28, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `2f5c03ce19e9a855ac93087a1b68fe6592bcf4bd7cbb9c1ef264d886a785894e:0` (50.00000000 BTC)
29. p2pk script `4104cc8d85f5e7933cb18f13b97d165e…2e0ba1ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_343a777e871d95c4`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 29, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `a6f7f1c0dad0f2eb6b13c4f33de664b1b0e9f22efad5994a6d5b6086d85e85e3:0` (50.00000000 BTC)
30. p2pk script `4104a4a43c49a491bcad58a1578ddeed…562c29ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_38d7cb4d65435dbe`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 30, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `d17b9c9c609309049dfb9005edd7011f02d7875ca7dab6effddf4648bb70eff6:0` (50.00000000 BTC)
31. p2pk script `41045c1f2f8b3f3e51ff51a7230dcc4c…43af60ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_3912f53c56ff4ea7`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 31, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `b3f978e6ee5e91662af30a634b3f3268c6f5d34aac1eb54e6cc9535026f5084f:0` (50.00000000 BTC)
32. p2pk script `4104580bf58d578798b7ac68e19e933f…cacdacac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_3986ede4d5bb5ffa`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 32, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `9f94cc5c9211258c39f048f4da42dd3048e4d1434c2eff2d28dbf3b3612775c6:0` (50.00000000 BTC)
33. p2pk script `4104c26035a5e1e1db8b18043d1b31ce…68185cac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_39b7ee0c882f4260`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 33, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `86b33edba8ff663b0f73ef487e4433f34d26ef91de15659d2cc09594d27b52cb:0` (50.00000000 BTC)
34. p2pk script `41042f1c4a33266a8d0560b16a1ca359…e78247ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_41182bf7c070072a`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 34, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `bc0f0f8b3235421a036122299db7046a00c3a7cd1d650de3d92969780b873728:0` (50.00000000 BTC)
35. p2pk script `410408ce279174b34c077c7b2043e3f3…49e2bcac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_41ee33faf7ad73c6`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 35, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `20251a76e64e920e58291a30d4b212939aae976baca40e70818ceaa596fb9d37:0` (50.00000000 BTC)
36. p2pk script `41045ca3b93e90fe9785734e07c8e564…b63264ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_46bb0371d59af168`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 36, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `a3e0b7558e67f5cadd4a3166912cbf6f930044124358ef3a9afd885ac391625d:0` (50.00000000 BTC)
37. p2pk script `4104f0d742c83392ae7f885fca7739a1…a561e5ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_4cd294c13ac3e5c5`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 37, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `5c4c653395879f5992949b3e28bb0be7b27d49e9e11d64899c5de30928d4ad99:0` (50.00000000 BTC)
38. p2pk script `410408ab2f56361f83064e4ce51acc29…cfdc6bac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_4d95d64b6140c57d`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 38, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `ee1afca2d1130676503a6db5d6a77075b2bf71382cfdf99231f89717b5257b5b:0` (50.00000000 BTC)
39. p2pk script `41049530a4ab6a53952c94488cada1f7…702e5bac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_55fc08ef810948ae`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 39, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `82a1e1731a9b22fdea55c09f2fac191a89efee127956fcfef65caab70f54002d:0` (50.00000000 BTC)
40. p2pk script `4104a59e64c774923d003fae7491b2a7…530555ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_563447dd264d8ff1`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 40, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `8aa673bc752f2851fd645d6a0a92917e967083007d9c1684f9423b100540673f:0` (50.00000000 BTC)
41. p2pk script `4104c6b866deb67d6f20d7030817e1af…1e072eac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_566a4237212f620a`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 41, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `33a4592d4d8dc04304361ad7bcd96fe23fa801db6d7d917074f75c732079a569:0` (50.00000000 BTC)
42. p2pk script `4104ce29c26fb59eadf6b9b38a3e7f52…4bc24eac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_5a98e0f4507fd0c4`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 42, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `d05d256fbd5845b30039e37d48215788a4e438249048c47ddb9c83cd927d4d5a:0` (50.00000000 BTC)
43. p2pk script `4104480b0d9f662fa54744f9da98a467…dd9b59ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_607f6cdc32550423`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 43, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `0731f33cf07a2e5f749a2910c437a015968e1fc2ed79c95634829167db280c4f:0` (50.00000000 BTC)
44. p2pk script `410418b81a849bb96e40b9317cb8daf6…38b1b2ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_61e9048460c76636`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 44, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `cc4d0dd009ccf08805d9dca9232a47c60681375312a520f3609045649c2a1690:0` (50.00000000 BTC)
45. p2pk script `41040baf81984793a57324f886d6a9a0…3a4ad0ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_62724011c1dd0ca9`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 45, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `67c1e8143bb6ad221a4ce77d6c8be68f2e25e0743f51b2db1a7b22bab59014dc:0` (50.00000000 BTC)
46. p2pk script `4104bff063a080c07aa9d8e7038c9d1b…8e7f12ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_669a634880387acd`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 46, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `9b0f52332d7d013b49016416c4818b5abb80b01ca526b7b813830348ad2321be:0` (50.00000000 BTC)
47. p2pk script `41049977f4ef44b1c7c3854e52c3706c…9fadfdac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_6783253773968db5`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 47, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `b17fc28c1dc15ca4b05bf4784419c145b14e79ece54c793656997984c4e46715:0` (50.00000000 BTC)
48. p2pk script `4104d5897fd3690b923198285547881b…603132ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_6808b6ac436b3fd6`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 48, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `12272d79ff1fbc1238d78d7d6e0e75c5f0e7aae7925e4f59b96b02fc2cd82bfc:0` (50.00000000 BTC)
49. p2pk script `410478ebe2c28660cd2fa1ba17cc04e5…52a6adac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_69ca09f94f9556bd`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 49, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `3b96bb7e197ef276b85131afd4a09c059cc368133a26ca04ebffb0ab4f75c8b8:0` (50.00000000 BTC)
50. p2pk script `4104a48c81c934bd903ab347c7fb03d6…eac505ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_6a173092e52ae8c5`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 50, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `c184c93d7494f4096e9e9cb420f7d74c79c4ffd2806d68ff03bb7633bbf21d67:0` (50.00000000 BTC)
51. p2pk script `410439fc9a6971cd37f858dca09e8550…238c36ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_6bed3a05f50cf87d`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 51, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `fd83acf6e35be34a654ae53fbdc43ae4a7c4e1bcc334064a6360bf6b32339fcb:0` (50.00000000 BTC)
52. p2pk script `4104e70a02f5af48a1989bf630d92523…2d8a93ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_6c90d295099718f6`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 52, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `2d05f0c9c3e1c226e63b5fac240137687544cf631cd616fd34fd188fc9020866:0` (50.00000000 BTC)
53. p2pk script `4104462b00d67b254e4b10de6fe0b277…d0bb31ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_776666a42a5c2f41`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 53, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `27c4d937dca276fb2b61e579902e8a876fd5b5abc17590410ced02d5a9f8e483:0` (50.00000000 BTC)
54. p2pk script `410476a73b9d3afd848cbe8c99a0b1cc…6707e3ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_793160d2c7a2fb96`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 54, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `2306da842919574ed10ee9c211508b2bae2e8729b2fa5e83b4173831b89d2c28:0` (50.00000000 BTC)
55. p2pk script `4104c00009ba97102d1bd4703d13d0eb…de4e2eac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_7973a89a7ced9979`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 55, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `8f2cd8d8c2b4ac9162cd8fb11856982ca1bb33898d19f6b50d8361b1318b7dc0:0` (50.00000000 BTC)
56. p2pk script `4104c9eb99d7bbbd9acfab695c8aa8b9…aba662ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_7a5166efa1536a53`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 56, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `439aee1e1aa6923ad61c1990459f88de1faa3e18b4ee125f99b94b82e1e0af5f:0` (50.00000000 BTC)
57. p2pk script `4104c5a68f5fa2192b215016c5dfb384…4e6f68ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_7b163dc92f22b934`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 57, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `9962d5c704ec27243364cbe9d384808feeac1c15c35ac790dffd1e929829b271:0` (50.00000000 BTC)
58. p2pk script `41046cc86ddcd0860b7cef16cbaad7fe…8b5b76ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_7f994465892dc0c5`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 58, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `f8325d8f7fa5d658ea143629288d0530d2710dc9193ddc067439de803c37066e:0` (50.00000000 BTC)
59. p2pk script `4104f5efde0c2d30ab28e3dbe804c1a4…f0e883ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_82c28860e569e3c7`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 59, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `9b9e461221e5284f3bfe5656efdc8c7cc633b2f1beef54a86316bf2ae3a3e230:0` (50.00000000 BTC)
60. p2pk script `410426f1f79f707063f225a9d48097d0…a14aa6ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_83046a314956df73`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 60, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `561eebc615218a12a9588ac78dde63aa56f3b1b43eb17174d2f093d1e2d1ca73:0` (50.00000000 BTC)
61. p2pk script `41042cf59fafd089a348c58342835736…c1e716ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_87d6bec2addcee80`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 61, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `f5e26c8b82401c585235c572ba8265f16f7d9304ed8e31c198eab571754f5331:0` (50.00000000 BTC)
62. p2pk script `4104a5f1b7ea48a8d5913bfc569b1b9e…c64202ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_8c6851404f6441a2`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 62, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `382501ac2d50c5944465c2c316dbe2c70f23dd0de73ea86d339ea5f2bca7b648:0` (50.00000000 BTC)
63. p2pk script `4104b949980bb46aee11510519b4af0d…0f216eac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_8ec87ea65ab56e5e`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 63, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `2b9905f06583c01454f10f720b5709e3b667c9dd3d9efc423c97b7e70afdc0c9:0` (50.00000000 BTC)
64. p2pk script `4104bb31566291ceb63ed600b0c29d68…985518ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_936c25b61812bb3e`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 64, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `852b1997ed935ba638078998e2d15bc8a91b8ad232e2d988e22c969eba3bafe0:0` (50.00000000 BTC)
65. p2pk script `410427df882a156b4c29a4d05eec8d0c…bcea24ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_947161d2d643a240`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 65, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `04391286b3aefbb5df4cdb515ac7fce7942525fa602e1d7757e90a4fd41a1e20:0` (50.00000000 BTC)
66. p2pk script `41042a988f492cef43f38089fc1a6f11…b2d6aeac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_959f5d1fc8080151`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 66, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `ae6eedf8e47ac6dda10ca9f3334bd3031795c55a124948003acd944ebd31fee1:0` (50.00000000 BTC)
67. p2pk script `41044ec8b0fcf5304f08f97348130e5c…206072ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_95e1b369542e188d`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 67, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `d472546c5171ea73bc9000f2994f069631c7706f5e922e2fe5f8e50e0402bed6:0` (50.00000000 BTC)
68. p2pk script `4104c50039dc8f8f4878f3d56d88befe…69fd66ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_98a2f1d86ec7db70`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 68, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `3226a75aaf23565ab1f4b4d3cf7f945e188b1ef35d14bba50bd3ee05df985490:0` (50.00000000 BTC)
69. p2pk script `4104a449ee292e46745b6e8e350a0477…cdedd3ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_9a728222daee6a7e`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 69, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `9efa6cb3b8cca3c9387144f397f80e7b4bc2dd86026fdd308625a2e100a08d5a:0` (50.00000000 BTC)
70. p2pk script `4104655798e5ce83da2f24955e163968…e5a5d5ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_a48590d987ced96d`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 70, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `6d344eb5d67ed329a1c1d7603bba4b85d5916435b49f7a585bb370b76820287d:0` (50.00000000 BTC)
71. p2pk script `4104e0041b4b4d9b6feb7221803a35d9…a77499ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_a8750f7619ddb27a`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 71, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `50748b7a193a0b23f1e9494b51131d2f954cc6cf4792bacc69d207d16002080d:0` (50.00000000 BTC)
72. p2pk script `4104212f1e2bc4abbef7682da4e136de…afd563ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_a9d681147755eabe`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 72, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `edb7b78f88263e5c47717ee0761131683e85cc31beeac9a98554917c30686440:0` (50.00000000 BTC)
73. p2pk script `4104db2bfc4aee47f0b45ae88bc76431…5e3af2ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_abc02619a79f8539`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 73, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `797556eb999f8fdfd8198dd9ea80723409a359ddcd75c4a54a511970745812f0:0` (50.00000000 BTC)
74. p2pk script `41045180728bae477149c556f55987b9…6b72bbac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_ac5f63898cfbfd3e`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 74, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `fb9967077804b9a4b7f5c80f7d8c567639cc14b17955da27c10b9947ddbd1825:0` (50.00000000 BTC)
75. p2pk script `4104cf37a46b304e4dad17e081361502…8f59feac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_ad5520f182001aac`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 75, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `f925f26deb2dc4696be8782ab7ad9493d04721b28ee69a09d7dfca51b863ca23:0` (50.00000000 BTC)
76. p2pk script `41048644947f13359243d46be6436fb0…db8417ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_ae45bb68421467db`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 76, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `194c9715279d8626bc66f2b6552f2ae67b3df3a00b88553245b12bffffad5b59:0` (50.00000000 BTC)
77. p2pk script `41048bc631c0da8fa813d18cc2cbe895…67a1c2ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_aea589cbf98bf560`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 77, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `aa5f3068b53941915d82be382f2b35711305ec7d454a34ca69f8897510db7ab8:0` (50.00000000 BTC)
78. p2pk script `41043e8ac6b8ea64e85928b6469f17db…02b30eac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_afecac38079aca12`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 78, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `e1afd89295b68bc5247fe0ca2885dd4b8818d7ce430faa615067d7bab8640156:0` (50.00000000 BTC)
79. p2pk script `4104cad6127556bbeb5753c0e9a0c137…1985caac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_b1158b42011935b2`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 79, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `3c6f58905f06a9fe9b4313a88827c43dbfb0156fcc3b17bb311d51e8be6746f5:0` (50.00000000 BTC)
80. p2pk script `4104a43f4de451f220ee2606ed798837…2e4e2fac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_b3581ff01ca31654`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 80, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `230cf03a6ce420eaa42e3c64feebb47920f3470efb4323b4574b4b6e5a004f65:0` (50.00000000 BTC)
81. p2pk script `4104c8e38a2d330ef2c1317df46c906e…6bd9b6ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_c231159b082e7e59`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 81, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `b5015619429af022efa69e0401891a92533b1852f214b68504c2e435a8cb7d0e:0` (50.00000000 BTC)
82. p2pk script `4104977367164ca24f1f2de2e2cfb9e5…7b2a37ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_c2382f60d8cf5fe6`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 82, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `e79fc1dad370e628614702f048edc8e98829cf8ea8f6615db19f992b1be92e44:0` (50.00000000 BTC)
83. p2pk script `4104e049e5c6fb83743c8ef0a640cc82…cc879dac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_c46f9017973d2022`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 83, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `f69778085f1e78a1ea1cfcfe3b61ffb5c99870f5ae382e41ec43cf165d66a6d9:0` (50.00000000 BTC)
84. p2pk script `410443e7444ce6d177ed64331242f38f…25d004ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_c6e750705b39c613`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 84, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `807822a80b4ed7b7dfbe560a79705c62a71e48be9dbcce152ab70f94b1eb4307:0` (50.00000000 BTC)
85. p2pk script `41048e2c3ad3142a375ee969eccb3e14…346d03ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_c79bd72065278813`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 85, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `c361e2f4581f035dd58b99788347884e046e47b4c17ec347344ff8b24cd377ec:0` (50.00000000 BTC)
86. p2pk script `410466997c6a5c2d1a61b07dccc317f3…049125ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_d00676f0a8847bb4`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 86, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `5f716bfbb5be57a4f2283509938898cffe7971af12adb152a058ac02405c85d8:0` (50.00000000 BTC)
87. p2pk script `41043cba05459e89a46f9f3ef8e01d07…a2cea1ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_d6f6192e27d5c619`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 87, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `a09c89d2a31440658a42ec97aeee0d36b01529e45b315922e2aa2955334d1821:0` (50.00000000 BTC)
88. p2pk script `41049523af765da5408d0a4f9d33af2e…770ac3ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_d90a649f75d4aa67`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 88, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `43c39b8b3728c6cb26fae0fc18803ca6cf43e15fde218e3dfbd54e633cf6753e:0` (50.00000000 BTC)
89. p2pk script `4104931ec0965431158d18f122abc012…aadd0eac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_e23bd097cef79444`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 89, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `f01d7897ca02ed20dfb5544b3c1228e225fd97b72510d40af6c9d8e489033a74:0` (50.00000000 BTC)
90. p2pk script `4104916315e2bfc2affe420b84b949e5…e76a95ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_e27228203eb77815`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 90, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `81fb4b1430e5c2cdee38be1a147c45fe23b38bbad0375ff67dc64450844445be:0` (50.00000000 BTC)
91. p2pk script `410419ba01c19d1c68af6bc780289ec1…b56dc5ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_e2b47d4201819c3d`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 91, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `ebdb8335d5b148e9cc1b1bb795ee619a649bd1638e5514fdfc3004b1c56fd6a4:0` (50.00000000 BTC)
92. p2pk script `4104cd2f49d4c04cb91fed784dc604f8…c58715ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_e50dd05948d7fc6a`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 92, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `71cbe112176d6dc40490dde588798bd75de80133438016a0c05754d74ee1925a:0` (50.00000000 BTC)
93. p2pk script `4104d2b452aa16024f4eb306bfc304e7…399a34ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_e835c5ba1e610ed6`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 93, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `dea3224cc1333edf41b3b97913d8b2a6402bddf6132f2137e003b535369f9ae1:0` (50.00000000 BTC)
94. p2pk script `4104e761595b66d7c108dcec83722a23…a1fa45ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_ee81467bee390369`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 94, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `9a3d8485cde248ab7dcea68c5a8539498ecb8ad337f2574fc2143d2f644b2e1d:0` (50.00000000 BTC)
95. p2pk script `4104440de3fdefd849e2d4725cef4dcc…b12153ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_f42f194e2483a22a`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 95, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `bdc5121446fd203abbf0e4d13fe99594dc3dc4c1cb95504feb459e8982d923be:0` (50.00000000 BTC)
96. p2pk script `41041a24b5639c12b2b0a612011eb780…f4053fac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_f5d9ec6cb184a6a1`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 96, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `e1cf3476234d8446653ad52a8939ed792003eefdcd0e897319ab9d2cb4c14c8c:0` (50.00000000 BTC)
97. p2pk script `4104e869b280ddc2eb25995d46264e9b…e84173ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_f6e328d86556b368`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 97, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `5ed287fa7b07229b53b15c6ad95ab49c1c222aa0fcfa2dd6603fa8492fae54c6:0` (50.00000000 BTC)
98. p2pk script `410494a494a15a35b0fb7d69d03e1a08…64ac24ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_feb3e2fe15d121ea`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 98, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `fe9ccc6c8b44c67ab170135d4148d6424e748f7549547d8174d59b5127df0102:0` (50.00000000 BTC)
99. p2pk script `410411db93e1dcdb8a016b49840f8c53…b412a3ac`: **18.00000000 BTC** in 1 unspent output
   - Key group `kg_786929a9e558952c`
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 99, to `p2wpkh_fresh` (`EXPOSED_AT_REST`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `828ef3b079f9c23829c56fe86e85b4a69d9e06e5b54ea597eef5fb3ffef509fe:1` (18.00000000 BTC)
100. p2pk script `4104fd024595ebaa7a83bd672cd7d59e…be0da6ac`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_8c247b47ae4436ab`
   - Reasons: `P2PK`
   - Plan: `none` (`NO_UTXO`)

## Codes in this report

- `P2PK`: the script is a public key followed by OP_CHECKSIG.
- `MULTI_UTXO`: two or more unspent outputs on one key. The first spend shows the key for all of them.
- `EXPOSED_AT_REST`: the key is exposed at rest. Move the coins to the target.
- `NO_UTXO`: the group holds nothing at this block, so there is nothing to move.

## What this scan cannot see

- `spend_only` means that no reveal was found at this detection level. It is not proof that nobody knows the key.
- At detection level 1 a key is found on chain only where it was shown by a script of the scan set or its sibling scripts.
- Unconfirmed transactions were not read. A key shown by one is not reported, and an output it spends is missing.
- Keys given away off chain are known only if they were declared.
- `unknown` is never a sign that an output is safe.
