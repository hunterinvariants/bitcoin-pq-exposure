# Exposure report

Chain state at block 979091 (`0000000000000000000051599192a8c833f4be7b73d8c435e15aae3f30d93235`), read through the `esplora` backend at detection level 1. Specification 0.4.0, scenario set 2026-12.

## Summary

| Class | Meaning | Key groups | Unspent outputs | Value |
|---|---|--:|--:|--:|
| `at_rest_by_type` | The key is in the script itself | 100 | 107 | 4,918.00034331 BTC |
| **Total** | | **100** | **107** | **4,918.00034331 BTC** |

**Exposed at rest:** 4,918.00034331 BTC in 107 unspent outputs, 100.0 % of the value scanned. The keys of these outputs are already known, so an attacker who can derive a private key from its public key does not have to wait for a spend.

**Outside the scan set:** the keys of 100 key groups also hold 9.86122244 BTC in 1129 unspent outputs on other scripts, 9.86122244 BTC of it exposed at rest. These scripts are not in the scan set, so their coins are in none of the totals above and in no plan. The key groups below list them.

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
- The keys of 100 key groups also hold 9.86122244 BTC on scripts outside the scan set (`OUTSIDE_SCAN_SET`). This plan leaves those coins out. Scan their scripts too to move them with the rest of their groups.

## Key groups

All scripts of one key are one key group: a reveal of the key exposes every output in it. Within each class the groups are ordered by value.

### `at_rest_by_type`: the key is in the script itself

100 key groups, 4,918.00034331 BTC, and 9.86122244 BTC outside the scan set. Long-exposure attack: affected. Short-exposure attack: affected.

1. p2pk script `41047fcd0b4211b1c3cde62dcea8da19…c61fc1ac`: **50.00007777 BTC** in 2 unspent outputs
   - Key group `kg_3e9e3a983a1ebe5b`
   - Outside the scan set: `1FERXfs9RYGhhLe2yBsSqYfSqtmUEBUSTc`: **0.00003870 BTC** in 7 unspent outputs
   - Reasons: `P2PK`
   - Flags: `MULTI_UTXO`
   - Plan: `sweep`, rank 1, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 269 vB, 2,690 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 281 vB, 2,810 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 281 vB, 2,810 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 281 vB, 2,810 sat
   - Unspent outputs: `3c0db11484606a63b04ef4b8adcd665655939d3932ab1ebe90d1dfc5f077ca95:0` (50.00000000 BTC), `48fd11fe6afe22ba59742537efb26c1abcd110a981c7aecb2ccac37ba68ff58f:0` (0.00007777 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:43` (0.00000588 BTC), `239cfce453bd562b3cc820e4bb9178fe4816bc73ab62292f33088d1893b1a3ec:210` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:142` (0.00000547 BTC), `a66b0e20ca318ff84dd5da4c099fb9bcaee60bbc2da637b912bfb73345ffc9e9:65` (0.00000547 BTC), `d9e92b201f6f0191e77d2201a70ba5569af99cd48a536cc1e80f1da4e92d51c5:0` (0.00000548 BTC), `eae4537e85ef54cb20408a385115f0cf88090f27609d4fa0f384b4aa633999a8:71` (0.00000547 BTC), `ed69cda90538a919920dfba951e7fbb7d108bf0883ec80295a1e9c6cf88b0815:344` (0.00000546 BTC)
2. p2pk script `410496b538e853519c726a2c91e61ec1…c858eeac`: **50.00005777 BTC** in 3 unspent outputs
   - Key group `kg_348dc4a6a27203ca`
   - Outside the scan set: `12c6DSiU4Rq3P4ZxziKxzrL5LmMBrzjrJX`: **1.35275617 BTC** in 230 unspent outputs
   - Reasons: `P2PK`
   - Flags: `MULTI_UTXO`
   - Plan: `sweep`, rank 2, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 383 vB, 3,830 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 395 vB, 3,950 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 395 vB, 3,950 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 395 vB, 3,950 sat
   - Unspent outputs: `0e3e2357e806b6cdb1f70b54c3a3a17b6714ee1f0e68bebb44a74b1efd512098:0` (50.00000000 BTC), `308bc3b8c3987ce86f2af1c32a6e8727f18cb151604b26ab0ce6b21ae5b500b1:0` (0.00005000 BTC), `a2e6580599d949ebcdebd85888e7abbf3ce5113bbaa276bb2ce0b722fcaa3aa2:1` (0.00000777 BTC)
   - Unspent outputs outside the scan set: `00fa670fa984664087cdf2d8671670c45b31999054e1b9686a736b4e328853fc:0` (0.00026872 BTC), `02b903fb08006254e1bc2932488690711ab358a6a52818d887c2a2c80456d861:0` (0.00020581 BTC), `032b4552566b224c4a326d3d27add9becc9d8c8225f2c2b7b958914d9a3a25bc:1` (0.00000600 BTC), `038b25a681b9df1757ee80b83641c8cf99b0943915d91ce053ece9a35a07a101:0` (0.00366500 BTC), `05376bd18b2114e6852a60b9a108134187e273fcbaca8a063031e5b3c09a1f2d:0` (0.00000546 BTC), `053a89cb60f52443e1a8dcdf2920d465784f885719c6f009955bc9ff24c04e15:0` (0.00140956 BTC), `0567d30eea5a902c0a1bb980566d9b470f02468bcf08dd3eda10c263a52c91b6:0` (0.00000548 BTC), `05f3c95c6b2925a60c178f40f19e6e5bb2987183b74b83c8db74b6d0d90ad2ec:1` (0.00000600 BTC), `065ef6b1463f552f675622a5d1fd2c08d6324b4402049f68e767a719e2049e8d:86` (0.00010000 BTC), `099b083d3d98bb5bec0e1429094b19f877bb72c30c0e55f0af1441ab5efe0b73:0` (0.00004200 BTC), and 220 more in the JSON report
3. p2pk script `41047211a824f55b505228e4c3d5194c…316b77ac`: **50.00005777 BTC** in 3 unspent outputs
   - Key group `kg_64e70afbb9250d07`
   - Outside the scan set: `1HLoD9E4SDFFPDiYfNYnkBLQ85Y51J3Zb1`: **0.07910347 BTC** in 77 unspent outputs
   - Reasons: `P2PK`
   - Flags: `MULTI_UTXO`
   - Plan: `sweep`, rank 3, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 383 vB, 3,830 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 395 vB, 3,950 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 395 vB, 3,950 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 395 vB, 3,950 sat
   - Unspent outputs: `363b51af1b3892fe94df43d2287161d8f6d904934af6fe78b7eca840f11bfa01:0` (0.00005000 BTC), `972f52ddbab7114c901d6b42610bbe48312dbaad5bba77b008a50d32481ec7c7:1` (0.00000777 BTC), `9b0fc92260312ce44e74ef369f5c66bbb85848f2eddd5a7a1cde251e54ccfdd5:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0691088057a5b9089b7e3fbf3d86b2890815a1ad846ca611af2007fb49a59077:0` (0.00005000 BTC), `06a4d353173922affa91395f8b30f29f8cb8939857edccd344c3f3cba746aeca:1` (0.00000600 BTC), `093d3bbce853ba18dcff296123ed427995d87c3ccdf0b8b9f0d07339de14cb7b:0` (0.00010941 BTC), `0986d70aaa03213135998cf1a9b8a33012c033c6607584e84b8ae33d49fadce3:0` (0.00000001 BTC), `0b067c97b09371239169d6068e71893e14d08818d30a6453e598c0779737991a:1` (0.00001000 BTC), `1051a47a29925b7c026bc4b6c18c4fd59f716327a2a853e6b52b5e7ca4921d04:0` (0.00002366 BTC), `1063b5a6e721baad445daaaeceeb33cd4009ea5cd94dacd78b145e104dc33421:0` (0.01250000 BTC), `1071ab11c4765bd74beb3d1891694108f4f56b356a4ff6e6213a424748ef6c1f:0` (0.00000600 BTC), `132b820987320c3b5d672bb5fdb73f4ccb127daba7fd083d8e77e366490bb17d:0` (0.00011500 BTC), `139dd9a57a0e2540d0a75949acc0a0bd09c66cff6a29882dd6d580061767c037:0` (0.00000546 BTC), and 67 more in the JSON report
4. p2pk script `410456579536d150fbce94ee62b47db2…facfd8ac`: **50.00005000 BTC** in 2 unspent outputs
   - Key group `kg_0a036aba2f3c5a38`
   - Outside the scan set: `1JfbZRwdDHKZmuiZgYArJZhcuuzuw2HuMu`: **0.00523051 BTC** in 12 unspent outputs
   - Reasons: `P2PK`
   - Flags: `MULTI_UTXO`
   - Plan: `sweep`, rank 4, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 269 vB, 2,690 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 281 vB, 2,810 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 281 vB, 2,810 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 281 vB, 2,810 sat
   - Unspent outputs: `63522845d294ee9b0188ae5cac91bf389a0c3723f084ca1025e7d9cdfe481ce1:0` (50.00000000 BTC), `9d66b5d55c7f0a28cedb931aecc13f71b69b35ab4d6565fa69f515b2a514eb5a:0` (0.00005000 BTC)
   - Unspent outputs outside the scan set: `06d7d63d6c1966a378bbbd234a27a5b583f37d3bdf9fb9ef50f4724c86b4559b:1` (0.00500000 BTC), `092704c4efb9b499c8aceeba1dcb02e2d6abacc180dc9ebe587408a0dafa264e:36` (0.00000546 BTC), `1f03c7e3cfc27af1bc05713993c4ab513c3d7d2cee53ef2a435ac72cc0e7c498:0` (0.00002000 BTC), `406eaaad8756ff80d5fda77986eabea0f52e66e0d549118215f857a9c31ebfee:6279` (0.00000547 BTC), `4375caef82ff5a337c80bde68177bbba02cbd7f8b90052d000a81290d53e957e:157` (0.00000547 BTC), `4be56ef1468caf5b6dc948519ba6bdb6a6ad093f36f82b36a6591d015ae0d40b:382` (0.00000547 BTC), `8f716720ef9caf72149e262748e543df1fc2996cb5ae95d6cec2678dd06601ce:14` (0.00000588 BTC), `a9cdd7553f3ff8bee37f24c8f6f77d37ebf15ba6c484979377b86d196e3c67ef:0` (0.00014891 BTC), `b565336983c6139e2fd4d5bdd127d7a8b94e9d2dba084a97c002871766a079f3:0` (0.00001000 BTC), `b60ea2c75e07113de3104236fc0b6742a9b5b3401aaf1df40f7233a18c619e9e:0` (0.00000600 BTC), and 2 more in the JSON report
5. p2pk script `410494b9d3e76c5b1629ecf97fff95d7…3cd5aaac`: **50.00005000 BTC** in 2 unspent outputs
   - Key group `kg_1a727f5b8af6a6d6`
   - Outside the scan set: `1FvzCLoTPGANNjWoUo6jUGuAG3wg1w4YjR`: **0.00663817 BTC** in 42 unspent outputs
   - Reasons: `P2PK`
   - Flags: `MULTI_UTXO`
   - Plan: `sweep`, rank 5, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 269 vB, 2,690 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 281 vB, 2,810 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 281 vB, 2,810 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 281 vB, 2,810 sat
   - Unspent outputs: `999e1c837c76a1b7fbb7e57baf87b309960f5ffefbf2a9b95dd890602272f644:0` (50.00000000 BTC), `bbebeb0e826b016fa96a7c61802b61263d900f02949a6cd430562ad9c5737304:0` (0.00005000 BTC)
   - Unspent outputs outside the scan set: `092704c4efb9b499c8aceeba1dcb02e2d6abacc180dc9ebe587408a0dafa264e:30` (0.00000546 BTC), `0a2afb62e1e0945fcf95e0079ebf17c2cf1eb8bed2954ae76079c7f2b8c6d3a5:0` (0.00000800 BTC), `0b8ec4a917852ee57a5e81f0748d147fc51b94a774031b32b64d9c5c3ca777f1:0` (0.00001670 BTC), `0e0d9a956b370c5fb628149b94c2bea6e84906c47b1b7bf7cfd17bcba2078cc8:1` (0.00011983 BTC), `1bd23b08f5aa97d69dec3eeb8a35a9fe0d1eac9dfde06dd47ec3ad71e8fca368:0` (0.00000800 BTC), `273a65ac2155eed9ca7ae2927faf68e8679a461bb20fb694420cf73f231de5bd:0` (0.00000747 BTC), `2c704295e7292783eb9cac2d421ef3a922b0a087d66df4a0a50ebfbd2b0ebec7:0` (0.00000700 BTC), `39d466d99ce780555cd21b397df7096ced932e1b5c7e0c34cf622d2bf9397034:0` (0.00001111 BTC), `3bb3cd4358707727bc4df2454bfec67e8e46c2903cbd1c0b9e483fd86508f12e:0` (0.00010000 BTC), `3bde4f8829fc488288d8de3f0e3a23deed57323cac12728182981df68fe19aa9:1` (0.00001000 BTC), and 32 more in the JSON report
6. p2pk script `4104184f32b212815c6e522e66686324…efb867ac`: **50.00005000 BTC** in 2 unspent outputs
   - Key group `kg_64ae8f3e48f1928c`
   - Outside the scan set: `15ubicBBWFnvoZLT7GiU2qxjRaKJPdkDMG`: **0.06829846 BTC** in 19 unspent outputs
   - Reasons: `P2PK`
   - Flags: `MULTI_UTXO`
   - Plan: `sweep`, rank 6, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 269 vB, 2,690 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 281 vB, 2,810 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 281 vB, 2,810 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 281 vB, 2,810 sat
   - Unspent outputs: `637571f61146edb77e4bd9f7662bb48f2486e947cf483d50aace9a764d3114ab:0` (0.00005000 BTC), `df2b060fa2e5e9c8ed5eaf6a45c13753ec8c63282b2688322eba40cd98ea067a:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0c799d457af674d0dec53ea66262d921a5abeccaf4df8734b51124813c51e496:0` (0.00010000 BTC), `3d0193b24b61571e5c4e8d38762c69ff8f43c56581df1f1a9e4341ce1d0db847:1` (0.00010000 BTC), `4057e910155cb2e3c645a0a1e5881782837690ddcb2698ba8e2565a1404d6ae5:0` (0.02500000 BTC), `406eaaad8756ff80d5fda77986eabea0f52e66e0d549118215f857a9c31ebfee:6278` (0.00000547 BTC), `42da5419f89d3d1d311c63114beb5767b7c21b1942c3fdda377228485feb6ef9:0` (0.00000600 BTC), `4375caef82ff5a337c80bde68177bbba02cbd7f8b90052d000a81290d53e957e:182` (0.00000547 BTC), `45a9cae2ba434a0c5661b89a49fa21cd545a997796ce634e11fdd079b2b0e87b:0` (0.00000548 BTC), `45cf1d9428b5bdbb3d7821b80dbf088d1a8568bc71156d65f853e4d7deba1ae7:1` (0.00500000 BTC), `4be56ef1468caf5b6dc948519ba6bdb6a6ad093f36f82b36a6591d015ae0d40b:366` (0.00000547 BTC), `56db178678b24f9da98413a2d328827644a854c3d39e465857b42c60a23a9ba3:0` (0.00000546 BTC), and 9 more in the JSON report
7. p2pk script `41041ff327e119b244f3c6140c13f94f…ad838aac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_031d2bc0d87b6466`
   - Outside the scan set: `1Ky8dP7oR1cBeg1MzkrgHAeHAHyn92DCar`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 7, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `41b48c64cba68c21e0b7b37f589408823f112bb7cbccef4aece29df25347ffb4:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:57` (0.00000588 BTC), `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:163` (0.00000547 BTC), `621781a99042137cb18a35b676a1d42e2846bfa3bb70dc5489087ac3a20c7561:375` (0.00000547 BTC), `65b01b81c346f3e5f3585956978e148f5b2c7354179b29b0f8f8047fe143a3bd:0` (0.00000548 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:278` (0.00000546 BTC)
8. p2pk script `4104ea258025b3a5fa9352ab84951c11…66d208ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_09932c99f8b13d9f`
   - Outside the scan set: `18p2otBZ33Ytgk3afUrHsmiPrFLNPiM4G5`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 8, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `19521c62482ac299b37c8ae4eab67abd150e3c21dc66b7e2b0919444769ee2ed:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:39` (0.00000588 BTC), `2d6501ef2cf32ea4926823db198ba6dc81a6f2e06c0d607e56330a458819aaa4:0` (0.00000548 BTC), `70dbcc3faad42c12db5f85df8cb8695dd8267972ab4594b80a6d005e563cf903:88` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:468` (0.00000547 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:319` (0.00000546 BTC)
9. p2pk script `4104d3a4fd2722f5754102b96cd8b8ec…987b34ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_0b2690cedd1d3c3b`
   - Outside the scan set: `18a3JX7ZZvu5CdaqY33RxzXB3ytEjspsGq`: **0.25003323 BTC** in 7 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 9, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `f399cb6c5bed7bb36d44f361c29dd5ecf12deba163470d8835b7ba0c4ed8aebd:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:11` (0.00000588 BTC), `15efe7f6db50723d2d465e184e9af74bfc6bcd8c6f64c580deee37fa60ce8e54:0` (0.25000000 BTC), `62dbf5c52214a481837128a7b38acf8874c2f8173e698bbc82a8aebf654b5790:148` (0.00000547 BTC), `9f154eb553e978027fbaf509c53207af55f9578762f5a767cb88149a3c421461:0` (0.00000548 BTC), `bc8b4fbdb062b6c79bac0a3b5db1282ea4ce8dc94cdb6ff69d79143262915731:488` (0.00000547 BTC), `dc23a5c7603c2b055a27213189f4b65dafd700b4550dbf17e32ee775d7827473:170` (0.00000547 BTC), `dfa327e160b0e68390065158a4fb86c91f7219c8a47bd2c5a2b16f4bf2cec1b6:92` (0.00000546 BTC)
10. p2pk script `410433b8523d01fa02c9ff12b73bb4e6…41479cac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_0ca5295e3eff56f4`
   - Outside the scan set: `135uQWV3vn5JNgQrWcLd6gWr9S2ybj2BB7`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 10, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `c39bde3039372f835ca96f15d5f38df585fac24a316d28cb5febae7c4af15cb4:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:465` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:531` (0.00000547 BTC), `c74d59ef2de2029bc5f45d74673f05e743ceab463c1685ae72e33bd0527b9d80:7` (0.00000588 BTC), `d9fea7b83de72fbc1241164cc75003f80d3dc1e1949051e81ef547fd85194755:0` (0.00000548 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:311` (0.00000546 BTC)
11. p2pk script `41043fcbb41d06811e2df06c70dbf78e…a908fcac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_0d5105d8cf09e851`
   - Outside the scan set: `12GBk2eiu3AEVvNYTwWYnUz49ecRjJ1CR6`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 11, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `701ce76c033e0b03fa79503770a5874840373e30cd9c1eca472ec66617f3a3ee:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:46` (0.00000588 BTC), `3e7712db2d88e365cec0f6d6d96b4f5ef602d6adc5dbda5b43edbe7883e5d973:0` (0.00000548 BTC), `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:497` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:386` (0.00000547 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:283` (0.00000546 BTC)
12. p2pk script `41041ef7071c442fef11b695edb2c555…6486feac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_0dd21e8e19b22c2e`
   - Outside the scan set: `1Kc4RPywLu8bK7JvTQJY1MWHo1S4jqQfzM`: **0.00003870 BTC** in 7 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 12, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `d3dc9be5d58809579e56cdd64e78257ecd24e2726cf26ef0a698f4e5c07670b5:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:38` (0.00000588 BTC), `239cfce453bd562b3cc820e4bb9178fe4816bc73ab62292f33088d1893b1a3ec:82` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:464` (0.00000547 BTC), `8fc2b01e7006170cf141cb846013657b5638aff14678eb130cd3a3d003bd98ae:0` (0.00000548 BTC), `cd9184359d7cce8fd56e293f753b8ddef4fa80711e850586107973eff5858d64:165` (0.00000547 BTC), `eae4537e85ef54cb20408a385115f0cf88090f27609d4fa0f384b4aa633999a8:98` (0.00000547 BTC), `ed69cda90538a919920dfba951e7fbb7d108bf0883ec80295a1e9c6cf88b0815:345` (0.00000546 BTC)
13. p2pk script `4104ad6f8b8c71859ab32eb863c88f33…96c88fac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_0e6b621a7da1c55e`
   - Outside the scan set: `1DRzyGtGkXYnFz9n9qxnTFbGpYBv4FNmYM`: **0.00003870 BTC** in 7 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 13, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `81b896b98663fb6238c9643545eba3a1b32933f96e1a33d122efed5ab7165f2d:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `239cfce453bd562b3cc820e4bb9178fe4816bc73ab62292f33088d1893b1a3ec:134` (0.00000547 BTC), `34f66d8492b53737341364055c8f78427d10e4d2b13479db19f2bcb8bce06afa:0` (0.00000548 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:293` (0.00000547 BTC), `a66b0e20ca318ff84dd5da4c099fb9bcaee60bbc2da637b912bfb73345ffc9e9:116` (0.00000547 BTC), `c74d59ef2de2029bc5f45d74673f05e743ceab463c1685ae72e33bd0527b9d80:14` (0.00000588 BTC), `eae4537e85ef54cb20408a385115f0cf88090f27609d4fa0f384b4aa633999a8:179` (0.00000547 BTC), `ed69cda90538a919920dfba951e7fbb7d108bf0883ec80295a1e9c6cf88b0815:355` (0.00000546 BTC)
14. p2pk script `4104804d71f6a91c908a973cae7ef436…dd61edac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_0e992b19f97af6fe`
   - Outside the scan set: `1MKRkcXG7cUb83EGNjK5TSHcKgVjVMTou5`: **0.00342632 BTC** in 9 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 14, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `bdeaa0089cd84670da5e6385f0185c2d7978bf57a1aa5540d3ff3b3eabaa1210:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:16` (0.00000588 BTC), `15f54555834c7caad479c3680a2dacccaed97deca58630e7b4c6afbc19cdffb1:0` (0.00002100 BTC), `1bc476130527183084ea99e4ba7bd8afc933754809aa09d749cede989b46799b:1` (0.00002112 BTC), `267448b2d9d02afbe5b91e202abeb1ed052edfec18bcbd069f34b94b76f55154:150` (0.00000547 BTC), `384bdb9f59a249d6c2540d4517fafd3071b7a22ae79a249d53a90c676e52a8db:0` (0.00000548 BTC), `6bf0f37746c4806638d35844cb14b7f2921a1351ff9304c98536f77fe9e97a61:1` (0.00330000 BTC), `9e1749e584bcd34faebd123ae76c479a45ca57217d55e560e9050ea9f2744693:0` (0.00000600 BTC), `c91c6fa18a0a0a0922260757ac7e7b9f42169f5c06e2a30cb276f4d902af165b:0` (0.00005591 BTC), `ed69cda90538a919920dfba951e7fbb7d108bf0883ec80295a1e9c6cf88b0815:175` (0.00000546 BTC)
15. p2pk script `4104180bfa57bff462c7641fa0b91efe…4edbf3ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_0f50f1defb8c7c5f`
   - Outside the scan set: `1BTsxjF9rXtFvUZ2UFditbeUpohGgKCxUt`: **0.00031182 BTC** in 6 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 15, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `223b0620a8f1c1f23a2ebf8032ed11321b921017d01974e74cddd651319b5474:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `092704c4efb9b499c8aceeba1dcb02e2d6abacc180dc9ebe587408a0dafa264e:115` (0.00000546 BTC), `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:17` (0.00000588 BTC), `2ab71668f8f1590e96fae94b028c52f0e5da129ff78487e972666f9e18da5c95:0` (0.00000827 BTC), `a0c939b1afde6120489c84a7a7e9fc37c9c0240bae76c2d30b682bb45031a08d:0` (0.00000673 BTC), `a19b20c1a987ce134d1e0bbf0276820931213f645f44bcfc8f131a1bbfcd9254:0` (0.00028000 BTC), `f473756cb2c4d9ab06d30e96b11213d6379e275c3660b256a6c4a5b16eeaaf98:0` (0.00000548 BTC)
16. p2pk script `410455f09e54cc544e9f61d0394db1be…8d0b34ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_16d41c65c5640ceb`
   - Outside the scan set: `1FaUNstQc4FUena9XodmbfHgoMD9yKpT4d`: **0.00003870 BTC** in 7 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 16, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `32edede0b7d0c37340a665de057f418df634452f6bb80dcb8a5ff0aeddf1158a:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:32` (0.00000588 BTC), `239cfce453bd562b3cc820e4bb9178fe4816bc73ab62292f33088d1893b1a3ec:113` (0.00000547 BTC), `731e6b065ef877e5d72611d0e85517b779992ae0d3d1e9817924bbd66576fec6:0` (0.00000548 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:399` (0.00000547 BTC), `a66b0e20ca318ff84dd5da4c099fb9bcaee60bbc2da637b912bfb73345ffc9e9:24` (0.00000547 BTC), `eae4537e85ef54cb20408a385115f0cf88090f27609d4fa0f384b4aa633999a8:156` (0.00000547 BTC), `ed69cda90538a919920dfba951e7fbb7d108bf0883ec80295a1e9c6cf88b0815:360` (0.00000546 BTC)
17. p2pk script `41046154d4ed678ddf5fbb9e09ef7d1c…185e36ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_17c47757051a9abe`
   - Outside the scan set: `1KzvBTUbdwNBXiTkzr1msFUtPf7Vu2zLiu`: **0.06753642 BTC** in 4 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 17, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `1484c18ba443b13851098597d8cb6d49d5983eab63c53d6b0dcc565612e7ca6b:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:22` (0.00000588 BTC), `4d3eb9c15f16098cfc48ff7f6a4edaedddefd9773196430b22003233446ee1f5:0` (0.06751960 BTC), `66c64efce432fba19ac80a6e25f4ab8b5ac64a65069c8336112d19124e782b10:0` (0.00000548 BTC), `dfa327e160b0e68390065158a4fb86c91f7219c8a47bd2c5a2b16f4bf2cec1b6:176` (0.00000546 BTC)
18. p2pk script `4104aef905809d1004da2b0187dd5198…ded840ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_1a5ff6ddc6cc0c34`
   - Outside the scan set: `1DmKBaveG8iQA7nTGpRQ1bf8cJ7zqSMCjJ`: **0.00088793 BTC** in 9 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 18, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `9e2eaf1d7e5178a2d116f331c340f1f7fd6de7540783ac36a7054fe9a4d64943:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `092704c4efb9b499c8aceeba1dcb02e2d6abacc180dc9ebe587408a0dafa264e:92` (0.00000546 BTC), `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:5` (0.00000588 BTC), `22601338a0099d91e19e9b48602e4a16d27a62f4602145a664abcb291bace579:0` (0.00068479 BTC), `505a464b1aaedc2b1834b4f9a4bbeb1048387d0ee490fb854cea8eced7b89326:295` (0.00000547 BTC), `59ccece772b8f176ec4e252417b6dbbe6f94d58ae60af917db95dff6cc7e9e59:0` (0.00016391 BTC), `98a9b6abf87469eb411789c3189e8b8e7ed20757d105d05b8731d8325f2283c7:336` (0.00000547 BTC), `a4e007bc7f5ae570c006fcca7c5b23f0df65b9e383cdf8e0ae614fc339e34fc4:0` (0.00000548 BTC), `bc6282cb17de2e6596d833de85fc11b694ffaa7220cb717d5f68b9fd9b2730f1:0` (0.00000600 BTC), `c0d470f27fb0a2df840caf1988eda53eeb624d79e6567febb25ed05624aa7a3f:141` (0.00000547 BTC)
19. p2pk script `4104da82f7361830281e40cf9a8fbc5f…30dd8bac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_1a7a70b29f776ebc`
   - Outside the scan set: `1BEKzoSq5kTRNhL9ezh8KJ5vt2NzigQV2K`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 19, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `ddd4d06365155ab4caaaee552fb3d8643207bd06efe14f920698a6dd4eb22ffa:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:30` (0.00000588 BTC), `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:86` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:331` (0.00000547 BTC), `b6e3303799378cdba3edd57ce2f2e4a41877de654e03da24bb2f25ab4a5c66a2:0` (0.00000548 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:330` (0.00000546 BTC)
20. p2pk script `4104737918981d5f4caa7efd6c11cccd…44204cac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_1dd8bc0b649bcaa7`
   - Outside the scan set: `19X7soRFwUCRX8aUc3NrRZddHgpLmFmpzc`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 20, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `47c981c4193d62d9d33b59fe1a6de9c27ff78d9f9003325b61e686a720673626:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:115` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:195` (0.00000547 BTC), `c74d59ef2de2029bc5f45d74673f05e743ceab463c1685ae72e33bd0527b9d80:25` (0.00000588 BTC), `d42994243479196221ca60657be7dffa15f4b1176603bbc758a396fa3347cb95:0` (0.00000548 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:309` (0.00000546 BTC)
21. p2pk script `4104fcc2888ca91cf0103d8c5797c256…6425ddac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_1f140dac59f5bcc7`
   - Outside the scan set: `15yN7NPEpu82sHhB6TzCW5z5aXoamiKeGy`: **0.00293049 BTC** in 14 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 21, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `d3ad39fa52a89997ac7381c95eeffeaf40b66af7a57e9eba144be0a175a12b11:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `092704c4efb9b499c8aceeba1dcb02e2d6abacc180dc9ebe587408a0dafa264e:53` (0.00000546 BTC), `0d0bdc45d4b65bee1480e12a1bee9672ed85df317b7e926f2dc63b1146156547:0` (0.00203376 BTC), `185e2bab5091a0a2d583c55795228535356401d0c3364f2ad7fce7b0d3c8b1cf:12` (0.00010000 BTC), `196f13e0ce709bf24eeecb9e07b50dd1c84bf801ca1daae1e1377e0ecefe1f83:0` (0.00000600 BTC), `1b6f140c999cd8ded465c9f86cf503c7ecd8d55877e553ad1315ffe24b1b1683:0` (0.00010000 BTC), `2171f2a942aefdd6903a56ad49a78beba06522fc1eb8808c5a57b4714a1059d2:0` (0.00000546 BTC), `505a464b1aaedc2b1834b4f9a4bbeb1048387d0ee490fb854cea8eced7b89326:269` (0.00000547 BTC), `6ac0cb559517f62d6e2c99931f0647b14ab849e93a2ae6e84d2c0d37ffaa7197:0` (0.00020000 BTC), `80d7d0ae5f9ee8f6111dd223f4271be8d698cbb4575a29e06cc68ff5513fa97e:0` (0.00004068 BTC), `8f716720ef9caf72149e262748e543df1fc2996cb5ae95d6cec2678dd06601ce:3` (0.00000588 BTC), and 4 more in the JSON report
22. p2pk script `41041ada81ea00c11098d2f52c20d5aa…feb0c5ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_24720d8e1c30f12c`
   - Outside the scan set: `17iyRRXBHJKbv5DKPPkttWewm3CHdNPGQd`: **0.00679491 BTC** in 11 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 22, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `540a7e54fd64478554519f1b2d643ecc888c5030631487f9cfc530b71d281309:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `092704c4efb9b499c8aceeba1dcb02e2d6abacc180dc9ebe587408a0dafa264e:29` (0.00000546 BTC), `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:34` (0.00000588 BTC), `41655b7c56ee1e6155fd91d8d55e5c31e3c590ea9d374102dfeda621eea79c1f:0` (0.00006879 BTC), `4375caef82ff5a337c80bde68177bbba02cbd7f8b90052d000a81290d53e957e:103` (0.00000547 BTC), `627a816cf31aedb1b05ecf24cfbe66dfbb909885a65158532b491836db0a54b3:0` (0.00005320 BTC), `8d15cbc839fe29726d33618bada48c6260e4178d8a17a9857ddf4045c144a727:8` (0.00465000 BTC), `8da27e83d95dfe2af167b99c553d69e65ee8188d730a5bbfeb7d3b593cbb765a:5` (0.00056000 BTC), `8efb0be559ea251459184beca257fb36746a6c7464098b1bed2d12bb1383713b:0` (0.00100000 BTC), `98a9b6abf87469eb411789c3189e8b8e7ed20757d105d05b8731d8325f2283c7:559` (0.00000547 BTC), `a1434b39db0d5aad8470fdb2f8362a564ff817c2198004a6045fd0faa9f26b09:16` (0.00043516 BTC), and 1 more in the JSON report
23. p2pk script `4104066687fe17381d3ea7490b084a2e…06d492ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_24f7afab1f59fae7`
   - Outside the scan set: `1UZhhzWo85osGzNrs1BVjoE3FP8ea2umX`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 23, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `f15c7c51118c1dc93129a9f4999c7768ef2ff8cda3230f56d32576518c5f9349:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:49` (0.00000588 BTC), `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:556` (0.00000547 BTC), `621781a99042137cb18a35b676a1d42e2846bfa3bb70dc5489087ac3a20c7561:365` (0.00000547 BTC), `89cf9d36430e9ca811cbaab044d3a986d83b889c5623558720984977bd9d9180:0` (0.00000548 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:290` (0.00000546 BTC)
24. p2pk script `4104be296437b546e1c6e70d2f98552c…9f9163ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_26ca0626113a0cd6`
   - Outside the scan set: `1yNErqkG6GFaQTkRjrp38nqpVFn7QJnhV`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 24, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `d0d31488af1205e17630a459d0e2874d18e3102bee42b4dd3806dd9169638b66:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:108` (0.00000547 BTC), `621781a99042137cb18a35b676a1d42e2846bfa3bb70dc5489087ac3a20c7561:218` (0.00000547 BTC), `bd8ec61e3da309d5b802ee749837c542f031925d40c96230cf1d93f7cc0bb7ff:0` (0.00000548 BTC), `c74d59ef2de2029bc5f45d74673f05e743ceab463c1685ae72e33bd0527b9d80:20` (0.00000588 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:284` (0.00000546 BTC)
25. p2pk script `410438a186480a0dba427b44e72dbcfa…274091ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_29bd29c7d703c585`
   - Outside the scan set: `14UyXKWBcVHYcqSpxYcmR9JLZu6pArwDrd`: **4.38245489 BTC** in 7 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 25, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `9635054e3de101ea39dcfa5f4cec63ceb1205db6e0a99304c8db2b3a162137e4:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `086d5408dc30e47163278573383963218b49ce734e7a51fc9aa80524e9e4cbec:0` (0.00000548 BTC), `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:42` (0.00000588 BTC), `0ec26aa39edb881853d84d959ec16c7ec8dc88fed3f8127a15da78da4a7e2b7d:99` (0.00000547 BTC), `330f89d40fcfebba8d1a0d521b291a32198aa92035559df74108ac32c666b7b1:0` (4.00000000 BTC), `71b206db08f4726393bbf110d89f2d8413b333be07edf1efbf3bde9270ba0dba:0` (0.19801980 BTC), `c0ebb2464078947e26c7200603f22a08d920b9c9abad67f4094500dbc26eaeb3:0` (0.18441280 BTC), `dfa327e160b0e68390065158a4fb86c91f7219c8a47bd2c5a2b16f4bf2cec1b6:13` (0.00000546 BTC)
26. p2pk script `41046312c744cb656147691503095902…042f11ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_31e6a32a0d219fa1`
   - Outside the scan set: `1DpSDwF12wX5ogkS2HXabT7iWtCkAqJD9k`: **0.00003870 BTC** in 7 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 26, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `e690daeb9f73d29d8a22cb4b5ec29970e9b32283d4376adeaad8691ccb449a68:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:21` (0.00000588 BTC), `0f9503a23cf4a70f0dc74d91bfcc385770aad8c4983a73ffc4ac0df87bb54eb9:0` (0.00000548 BTC), `239cfce453bd562b3cc820e4bb9178fe4816bc73ab62292f33088d1893b1a3ec:238` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:373` (0.00000547 BTC), `a66b0e20ca318ff84dd5da4c099fb9bcaee60bbc2da637b912bfb73345ffc9e9:10` (0.00000547 BTC), `eae4537e85ef54cb20408a385115f0cf88090f27609d4fa0f384b4aa633999a8:399` (0.00000547 BTC), `ed69cda90538a919920dfba951e7fbb7d108bf0883ec80295a1e9c6cf88b0815:339` (0.00000546 BTC)
27. p2pk script `41042b08ebb6ada0057e47a125d0a2e9…ca7d28ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_3269b568f71d5df6`
   - Outside the scan set: `1Fi7o3BKMcT82NVtnMRNqsj8aE5CWbAo4z`: **0.00301463 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 27, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `e0175970efb4417950921bfcba2a3a1e88c007c21232ff706009cc70b89210b4:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `092704c4efb9b499c8aceeba1dcb02e2d6abacc180dc9ebe587408a0dafa264e:51` (0.00000546 BTC), `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:4` (0.00000588 BTC), `1134834101ed93b7c65d522627de74a75dc5287b1cf335d55ed683db1d6f039b:0` (0.00277560 BTC), `4b9d7db8d79a69b69b958f3e7099c0da787308c15ee79371026c2ded7df2014b:0` (0.00022221 BTC), `ba3587d6060506c7f8c0b9715311bd22c38218628008bb1826611cafcd0e0132:0` (0.00000548 BTC)
28. p2pk script `410492ade9a7a1fde25016c02d223e2f…4c248aac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_3368faa318ed182c`
   - Outside the scan set: `1Bhq4Uz1Cg8vZLWy5uT3X3Ea3XDSNvkvCM`: **0.00004417 BTC** in 8 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 28, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `2f5c03ce19e9a855ac93087a1b68fe6592bcf4bd7cbb9c1ef264d886a785894e:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:27` (0.00000588 BTC), `218a5a076fb060dfd0a8ced96d44dd9542a9e558b6d3308ea6b1f92b935980c9:150` (0.00000547 BTC), `33e81c1374ac7a6a4b0c5cfa867e84c5523f134592b6529b9b7bc6a1b7a3abf0:0` (0.00000548 BTC), `5f280d9b6d0dd79af7bc48446801d9220d2b8c0926458082f91c2ccb890902f5:371` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:246` (0.00000547 BTC), `a4799c57df75d2570162d53695df1e3d9c35f3fc71de6d182f80710d64fc0a5f:471` (0.00000547 BTC), `ad10d21e0e12626ff8a0b5919ce43d4949bd96dd9bd59aec3ee40db51e3f421f:355` (0.00000547 BTC), `ed69cda90538a919920dfba951e7fbb7d108bf0883ec80295a1e9c6cf88b0815:201` (0.00000546 BTC)
29. p2pk script `4104cc8d85f5e7933cb18f13b97d165e…2e0ba1ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_343a777e871d95c4`
   - Outside the scan set: `1J6PYEzr4CUoGbnXrELyHszoTSz3wCsCaj`: **0.00013374 BTC** in 20 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 29, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `a6f7f1c0dad0f2eb6b13c4f33de664b1b0e9f22efad5994a6d5b6086d85e85e3:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `239cfce453bd562b3cc820e4bb9178fe4816bc73ab62292f33088d1893b1a3ec:100` (0.00000547 BTC), `3f184ca05d8d7c8e0d11e550ce897cb4a9f52c6e599fd22d62603aa82ac17de8:0` (0.00000570 BTC), `3f64f5a48fd860d4fb192df1988954a062303226eb80fad6c3379f8e3ec0a20c:0` (0.00000548 BTC), `406eaaad8756ff80d5fda77986eabea0f52e66e0d549118215f857a9c31ebfee:6282` (0.00000547 BTC), `4fd07bfc09e31eb2a27bf4873af6aebefdfad7a920aeb2cf04e58cc62cab8bd0:0` (0.00000546 BTC), `5570099b4c974df32705415329a5d1dbd75e7d8c1982db9f711d2ecc4daff1b9:0` (0.00000600 BTC), `560b57b385f49efd263b5528d40b54a193eff61ec58abfa589ff95b42ef835bb:0` (0.00002000 BTC), `596e2a816c6b0d83f9b1b2ba1ab47aa63aa06451bcb2b95335cb21b7cc14d818:0` (0.00000700 BTC), `63fc8344f68031d9fd268285788da6dc1a19121bc7ba5f82e4690a8dc7f74a0a:0` (0.00000546 BTC), `672ee3dfef7f1b90293a3776c3995d0c84ebe82f94a5d7403f0bcc51fce5eb1f:0` (0.00000546 BTC), and 10 more in the JSON report
30. p2pk script `4104a4a43c49a491bcad58a1578ddeed…562c29ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_38d7cb4d65435dbe`
   - Outside the scan set: `136g5f3pBidF6q8udL5GGb66CzG7AzBNwv`: **0.00082776 BTC** in 6 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 30, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `d17b9c9c609309049dfb9005edd7011f02d7875ca7dab6effddf4648bb70eff6:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `092704c4efb9b499c8aceeba1dcb02e2d6abacc180dc9ebe587408a0dafa264e:94` (0.00000546 BTC), `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:31` (0.00000588 BTC), `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:370` (0.00000547 BTC), `7aaada0c16d7176f487824377928575cc3fc3ca1fe33e58d7e0409cbe65b0c62:3` (0.00080000 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:190` (0.00000547 BTC), `e5d41953448960d5be4950763d9e00c17565442b9919b8a58dcbb0c73644f50b:0` (0.00000548 BTC)
31. p2pk script `41045c1f2f8b3f3e51ff51a7230dcc4c…43af60ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_3912f53c56ff4ea7`
   - Outside the scan set: `17xQEk6df1Zyzvzs3oLPU9k5BZ85uGxC19`: **0.00465276 BTC** in 6 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 31, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `b3f978e6ee5e91662af30a634b3f3268c6f5d34aac1eb54e6cc9535026f5084f:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `092704c4efb9b499c8aceeba1dcb02e2d6abacc180dc9ebe587408a0dafa264e:39` (0.00000546 BTC), `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:36` (0.00000588 BTC), `4375caef82ff5a337c80bde68177bbba02cbd7f8b90052d000a81290d53e957e:17` (0.00000547 BTC), `4be56ef1468caf5b6dc948519ba6bdb6a6ad093f36f82b36a6591d015ae0d40b:487` (0.00000547 BTC), `e472c0ce4d7b56e3a5a50bbd5b3737a2f56486a9cbfb76a117da069480c56219:0` (0.00000548 BTC), `f9bda7e127700d404e4738b1ee0d6772be7390e914cc1209e8cc41bb152e385e:6` (0.00462500 BTC)
32. p2pk script `4104580bf58d578798b7ac68e19e933f…cacdacac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_3986ede4d5bb5ffa`
   - Outside the scan set: `1KMYVBvfMAUZH4gpRknxvKxbqATMAfuu4x`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 32, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `9f94cc5c9211258c39f048f4da42dd3048e4d1434c2eff2d28dbf3b3612775c6:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `00eb756839f5dab4561b7ccb157226aec4b73bab6c676f1ef3aa2b9e9167b5a9:0` (0.00000548 BTC), `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:103` (0.00000547 BTC), `621781a99042137cb18a35b676a1d42e2846bfa3bb70dc5489087ac3a20c7561:313` (0.00000547 BTC), `c74d59ef2de2029bc5f45d74673f05e743ceab463c1685ae72e33bd0527b9d80:12` (0.00000588 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:318` (0.00000546 BTC)
33. p2pk script `4104c26035a5e1e1db8b18043d1b31ce…68185cac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_39b7ee0c882f4260`
   - Outside the scan set: `1PHB5i7JMEZCKvcjYSQXPbi5oSK8DoJucS`: **0.00003776 BTC** in 6 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 33, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `86b33edba8ff663b0f73ef487e4433f34d26ef91de15659d2cc09594d27b52cb:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0c8742805a685bd70a0fea421d565172d56aa9327f19120a4d49aed26b66f3ad:0` (0.00000548 BTC), `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:14` (0.00000588 BTC), `1f0b15e35d16a7c837b157cd93259c0cecf0e3407ddda33f2b5832dd27f3849b:168` (0.00000546 BTC), `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:239` (0.00000547 BTC), `621781a99042137cb18a35b676a1d42e2846bfa3bb70dc5489087ac3a20c7561:47` (0.00000547 BTC), `eb12badb1399db8fe7cf37031835aced343b5cb3d99de9ca554e1f5e5f466519:0` (0.00001000 BTC)
34. p2pk script `41042f1c4a33266a8d0560b16a1ca359…e78247ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_41182bf7c070072a`
   - Outside the scan set: `19knNYsDH25AsBGhhoaxnmUKrn9WkVMSUi`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 34, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `bc0f0f8b3235421a036122299db7046a00c3a7cd1d650de3d92969780b873728:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:41` (0.00000588 BTC), `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:55` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:200` (0.00000547 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:320` (0.00000546 BTC), `eb8025d7d6070b751fcc6327d39c2b726c886d9365ef9b761beed134a131ae5a:0` (0.00000548 BTC)
35. p2pk script `410408ce279174b34c077c7b2043e3f3…49e2bcac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_41ee33faf7ad73c6`
   - Outside the scan set: `1GkQmKAmHtNfnD3LHhTkewJxKHVSta4m2a`: **0.00107868 BTC** in 22 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 35, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `20251a76e64e920e58291a30d4b212939aae976baca40e70818ceaa596fb9d37:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `092704c4efb9b499c8aceeba1dcb02e2d6abacc180dc9ebe587408a0dafa264e:97` (0.00000546 BTC), `1390826065ed10335700ab47ffbd629ab625d167c12fdb0a290fffca04e329dc:0` (0.00001000 BTC), `1f1a974bb158149ba74c302bdcd5b72ff264ae1f73f389aaac0542d1cead9750:0` (0.00000600 BTC), `21854a2d47833a2704e5cffdc6df20110caa1fc6d71d3e91b0f12b5a169edeca:5` (0.00045278 BTC), `38d294e7d3a985bb923094f69eff44dab22c68f32643ddbe6411fe34cf696807:2` (0.00001000 BTC), `406eaaad8756ff80d5fda77986eabea0f52e66e0d549118215f857a9c31ebfee:6280` (0.00000547 BTC), `4cd487ba6ccd37ea051f706cc3d69ee4747456ca7a572391f5dcfbe8b127272f:0` (0.00001000 BTC), `4cd487ba6ccd37ea051f706cc3d69ee4747456ca7a572391f5dcfbe8b127272f:2` (0.00007500 BTC), `62780a774fb33ac15345f776407b6e62107f0e94ed5d272aa9b0fa45bd4728c1:2` (0.00001000 BTC), `66b19b4ec50b1b943ef33b544a93a48d59bca0520381c1fc2099a6d161d670cd:0` (0.00001000 BTC), and 12 more in the JSON report
36. p2pk script `41045ca3b93e90fe9785734e07c8e564…b63264ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_46bb0371d59af168`
   - Outside the scan set: `1LPBetDzQ3cYwqQepg4teFwR7FnR1TkMCM`: **0.00003229 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 36, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `a3e0b7558e67f5cadd4a3166912cbf6f930044124358ef3a9afd885ac391625d:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `70dbcc3faad42c12db5f85df8cb8695dd8267972ab4594b80a6d005e563cf903:98` (0.00000547 BTC), `81a44c381ba789f3032c9ff24bb61e42ee37d3e6a95054127f5c7cd7c3c08a6d:0` (0.00001000 BTC), `8e30e2b430c6d9338816feaa5ed50fa724a7fd994488c044669e898b5692d4ff:0` (0.00000548 BTC), `8f716720ef9caf72149e262748e543df1fc2996cb5ae95d6cec2678dd06601ce:18` (0.00000588 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:255` (0.00000546 BTC)
37. p2pk script `4104f0d742c83392ae7f885fca7739a1…a561e5ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_4cd294c13ac3e5c5`
   - Outside the scan set: `1KmbQCNdfCDkEB6yWw5iLjBTGJ5MYptqAL`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 37, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `5c4c653395879f5992949b3e28bb0be7b27d49e9e11d64899c5de30928d4ad99:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `014eec9c75e39480166b77a2ea1b517377e6aab3da034c8c0ce6062ad0e9518f:0` (0.00000548 BTC), `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:264` (0.00000547 BTC), `621781a99042137cb18a35b676a1d42e2846bfa3bb70dc5489087ac3a20c7561:531` (0.00000547 BTC), `c74d59ef2de2029bc5f45d74673f05e743ceab463c1685ae72e33bd0527b9d80:2` (0.00000588 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:323` (0.00000546 BTC)
38. p2pk script `410408ab2f56361f83064e4ce51acc29…cfdc6bac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_4d95d64b6140c57d`
   - Outside the scan set: `15ubjFzmWVvj3TqcpJ1bSsb8joJ6gF6dZa`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 38, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `ee1afca2d1130676503a6db5d6a77075b2bf71382cfdf99231f89717b5257b5b:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:3` (0.00000588 BTC), `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:428` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:34` (0.00000547 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:266` (0.00000546 BTC), `e78349b7d7376fa50f86f11a4afb48dcc50a09805321af07071dea82f3207f4c:0` (0.00000548 BTC)
39. p2pk script `41049530a4ab6a53952c94488cada1f7…702e5bac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_55fc08ef810948ae`
   - Outside the scan set: `16kf2cAY8V7iZjX21Pm8znMJxqa2TYcqQ5`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 39, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `82a1e1731a9b22fdea55c09f2fac191a89efee127956fcfef65caab70f54002d:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:44` (0.00000588 BTC), `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:463` (0.00000547 BTC), `6d74eb3278294fc0995a4edeb8fd501197535d468e7742c7e9d47e7ce29c6152:0` (0.00000548 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:357` (0.00000547 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:313` (0.00000546 BTC)
40. p2pk script `4104a59e64c774923d003fae7491b2a7…530555ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_563447dd264d8ff1`
   - Outside the scan set: `16LoW7y83wtawMg5XmT4M3Q7EdjjUmenjM`: **0.02344718 BTC** in 13 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 40, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `8aa673bc752f2851fd645d6a0a92917e967083007d9c1684f9423b100540673f:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `16f1700c7e2868c3199befd3ae5f454a7ae0e9371ebd49c58ba64063a333a01e:0` (0.02000000 BTC), `3a2b6cde0813bec598a3702b5a7a1c38022fa9869c64f33b4d51a080f93fb1e4:1` (0.00082854 BTC), `406eaaad8756ff80d5fda77986eabea0f52e66e0d549118215f857a9c31ebfee:6281` (0.00000547 BTC), `49c21170fb1744dc0eadb8afa5c1052d4953aa41484e5bf9ac176a05b1fa9136:0` (0.00002659 BTC), `72fff186d0c98823588c378bef22e2e9410d606f99c2b090d5af8ada7fc54137:0` (0.00000600 BTC), `8319cd37209641ff5e8bdde3a7eda7b9684b0b1ca9b8ef2220ff357bc71a138b:0` (0.00000548 BTC), `86605d353aaae38414445c460d33d48fef6491bd196033c8068ebdea69860061:1` (0.00001800 BTC), `8f716720ef9caf72149e262748e543df1fc2996cb5ae95d6cec2678dd06601ce:16` (0.00000588 BTC), `9ba35f27db33b9936d913ad2e4ab9e11800f8c63b579ebeb57f3d8ff44c53bb1:1` (0.00251030 BTC), `a7a25d9626272b167723bbb2d54902d821bdfe34d363bd2577d38f1e23bdb80f:1` (0.00001000 BTC), and 3 more in the JSON report
41. p2pk script `4104c6b866deb67d6f20d7030817e1af…1e072eac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_566a4237212f620a`
   - Outside the scan set: `16cAVR3SQbNzu8KZtGdo8cG1iueWpcngxz`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 41, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `33a4592d4d8dc04304361ad7bcd96fe23fa801db6d7d917074f75c732079a569:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `4056a922d48e07bdf24457839bc18c2e01c25ffa7e71f5be015d02d9e8f09e1f:0` (0.00000548 BTC), `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:475` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:519` (0.00000547 BTC), `c74d59ef2de2029bc5f45d74673f05e743ceab463c1685ae72e33bd0527b9d80:21` (0.00000588 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:301` (0.00000546 BTC)
42. p2pk script `4104ce29c26fb59eadf6b9b38a3e7f52…4bc24eac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_5a98e0f4507fd0c4`
   - Outside the scan set: `1NHHWnZKTetjZZfAbVjTS9EHQafdH6xn8a`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 42, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `d05d256fbd5845b30039e37d48215788a4e438249048c47ddb9c83cd927d4d5a:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0d5e0008abaa0812ca438c74ca09347db58ae2c11898d1794c32515dfa4d64f8:0` (0.00000548 BTC), `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:19` (0.00000588 BTC), `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:261` (0.00000547 BTC), `621781a99042137cb18a35b676a1d42e2846bfa3bb70dc5489087ac3a20c7561:584` (0.00000547 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:265` (0.00000546 BTC)
43. p2pk script `4104480b0d9f662fa54744f9da98a467…dd9b59ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_607f6cdc32550423`
   - Outside the scan set: `16jZuw5nwn3ZgzWYrRvhi8NZW2b1NRk6S7`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 43, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `0731f33cf07a2e5f749a2910c437a015968e1fc2ed79c95634829167db280c4f:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:47` (0.00000588 BTC), `1a6569f1edea35532086c49b6b7558d39c8666050d3eb2ebff370d8b2062a565:0` (0.00000548 BTC), `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:341` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:508` (0.00000547 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:326` (0.00000546 BTC)
44. p2pk script `410418b81a849bb96e40b9317cb8daf6…38b1b2ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_61e9048460c76636`
   - Outside the scan set: `1Bq1TLyuvZLvu73eueduUMhBL2QfYDeoNt`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 44, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `cc4d0dd009ccf08805d9dca9232a47c60681375312a520f3609045649c2a1690:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `20648345f5c618090010f378419ad2f56d4021b7d7f1e912541638de7df2e378:0` (0.00000548 BTC), `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:492` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:164` (0.00000547 BTC), `c74d59ef2de2029bc5f45d74673f05e743ceab463c1685ae72e33bd0527b9d80:19` (0.00000588 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:310` (0.00000546 BTC)
45. p2pk script `41040baf81984793a57324f886d6a9a0…3a4ad0ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_62724011c1dd0ca9`
   - Outside the scan set: `1KDnp5D9sEUNGFY2z4JiKhwfbm7zqYp4Bz`: **0.00003870 BTC** in 7 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 45, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `67c1e8143bb6ad221a4ce77d6c8be68f2e25e0743f51b2db1a7b22bab59014dc:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:9` (0.00000588 BTC), `239cfce453bd562b3cc820e4bb9178fe4816bc73ab62292f33088d1893b1a3ec:242` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:271` (0.00000547 BTC), `b2410aea99cb4bfa335d81608b16f8af35ec40a13d21de74c1127e367f44cbbb:0` (0.00000548 BTC), `cd9184359d7cce8fd56e293f753b8ddef4fa80711e850586107973eff5858d64:230` (0.00000547 BTC), `eae4537e85ef54cb20408a385115f0cf88090f27609d4fa0f384b4aa633999a8:59` (0.00000547 BTC), `ed69cda90538a919920dfba951e7fbb7d108bf0883ec80295a1e9c6cf88b0815:340` (0.00000546 BTC)
46. p2pk script `4104bff063a080c07aa9d8e7038c9d1b…8e7f12ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_669a634880387acd`
   - Outside the scan set: `15VF3MsCzjHmFQ3wK3SMrTEBTmFY8zhJnU`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 46, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `9b0f52332d7d013b49016416c4818b5abb80b01ca526b7b813830348ad2321be:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:8` (0.00000588 BTC), `360af57ce17e70009b09e022749565cfdb10512dbcaa40a64b4478eb359f6edc:0` (0.00000548 BTC), `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:447` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:54` (0.00000547 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:270` (0.00000546 BTC)
47. p2pk script `41049977f4ef44b1c7c3854e52c3706c…9fadfdac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_6783253773968db5`
   - Outside the scan set: `17uWtnxcJdpH7pEXXmr1SLrohVxe18B3fD`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 47, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `b17fc28c1dc15ca4b05bf4784419c145b14e79ece54c793656997984c4e46715:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:51` (0.00000588 BTC), `70dbcc3faad42c12db5f85df8cb8695dd8267972ab4594b80a6d005e563cf903:71` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:342` (0.00000547 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:324` (0.00000546 BTC), `ed4822362dec1ce1a598a9b4377333f88fa29e6dc715124392c8a5deb339dd88:0` (0.00000548 BTC)
48. p2pk script `4104d5897fd3690b923198285547881b…603132ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_6808b6ac436b3fd6`
   - Outside the scan set: `15eCuQ4Kd25VDhtv9Pko6DL3tt1ACa3tR8`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 48, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `12272d79ff1fbc1238d78d7d6e0e75c5f0e7aae7925e4f59b96b02fc2cd82bfc:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:269` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:45` (0.00000547 BTC), `c74d59ef2de2029bc5f45d74673f05e743ceab463c1685ae72e33bd0527b9d80:8` (0.00000588 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:331` (0.00000546 BTC), `e8763ed36e3db5387b6a8a5821da399ea851576706c46e6d4e9449e38c1b4746:0` (0.00000548 BTC)
49. p2pk script `410478ebe2c28660cd2fa1ba17cc04e5…52a6adac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_69ca09f94f9556bd`
   - Outside the scan set: `1PYELM7jXHy5HhatbXGXfRpGrgMMxmpobu`: **0.06123265 BTC** in 12 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 49, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `3b96bb7e197ef276b85131afd4a09c059cc368133a26ca04ebffb0ab4f75c8b8:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0f8d4c73afd27edb3a5760f31e87226aea2ada0b55f8fa1e62c0c86d7cee33c5:0` (0.03000000 BTC), `3d19cf1cea373075d28df387bd408fe23c1816bc1484663ac2822d742bca52b8:0` (0.00000548 BTC), `505a464b1aaedc2b1834b4f9a4bbeb1048387d0ee490fb854cea8eced7b89326:181` (0.00000547 BTC), `7307aa053fee854a50e432e07f177fc0ab012f4b584daf02b5a81f71cb54a117:1` (0.00100000 BTC), `898d1c624a78216181703abf08b07262116d6b22d32349419db5839dabe3952f:0` (0.03000000 BTC), `8f716720ef9caf72149e262748e543df1fc2996cb5ae95d6cec2678dd06601ce:5` (0.00000588 BTC), `924b58017beb6aee807575729e0ece34d47b1dcd60014d6ef47d09b089fa895a:0` (0.00000546 BTC), `98a9b6abf87469eb411789c3189e8b8e7ed20757d105d05b8731d8325f2283c7:302` (0.00000547 BTC), `b576be019fc1422b60d4373f83d0726df6903708511c512948e99307fd354ec1:0` (0.00007183 BTC), `c0d470f27fb0a2df840caf1988eda53eeb624d79e6567febb25ed05624aa7a3f:79` (0.00000547 BTC), and 2 more in the JSON report
50. p2pk script `4104a48c81c934bd903ab347c7fb03d6…eac505ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_6a173092e52ae8c5`
   - Outside the scan set: `1BnhHuk62o9tPuG5JerexTX3MhnR8sobLm`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 50, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `c184c93d7494f4096e9e9cb420f7d74c79c4ffd2806d68ff03bb7633bbf21d67:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:270` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:185` (0.00000547 BTC), `c74d59ef2de2029bc5f45d74673f05e743ceab463c1685ae72e33bd0527b9d80:13` (0.00000588 BTC), `cdc829529d4b92c8c7e9e53ae034c93e5292b575ed32e735fda80fc515214b4a:0` (0.00000548 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:328` (0.00000546 BTC)
51. p2pk script `410439fc9a6971cd37f858dca09e8550…238c36ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_6bed3a05f50cf87d`
   - Outside the scan set: `19CAnt15TpQrJ9gjmdZZsLcwRj8E1mkqPP`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 51, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `fd83acf6e35be34a654ae53fbdc43ae4a7c4e1bcc334064a6360bf6b32339fcb:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:55` (0.00000588 BTC), `70dbcc3faad42c12db5f85df8cb8695dd8267972ab4594b80a6d005e563cf903:109` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:72` (0.00000547 BTC), `cc9e0b14234de57698909faec6ad5037de7a970c4006f378a6decc93f8b86f9b:0` (0.00000548 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:286` (0.00000546 BTC)
52. p2pk script `4104e70a02f5af48a1989bf630d92523…2d8a93ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_6c90d295099718f6`
   - Outside the scan set: `13A1W4jLPP75pzvn2qJ5KyyqG3qPSpb9jM`: **0.04737521 BTC** in 7 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 52, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `2d05f0c9c3e1c226e63b5fac240137687544cf631cd616fd34fd188fc9020866:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `1b590ccbdeb5659772c69e8aee4bc7eeafec7573ddb1254b97a512f56162fd9c:0` (0.00000548 BTC), `22965c151d850b5c7d98561e5432459141b1321a299cdcac1764f540eef56451:0` (0.00002367 BTC), `58f9cd5aa788f5893997a359ac318c3ad585dad2148d49ec8dff48adafe0bac9:0` (0.00008240 BTC), `98120f3d9834dc61839339123001717218428397ea8ab48412e53aa2bb8fbd64:0` (0.04532403 BTC), `983ae77727f4ebe2043fae39ff9087a845d6c0b068a6170d70652aad5a14b791:11` (0.00192829 BTC), `c74d59ef2de2029bc5f45d74673f05e743ceab463c1685ae72e33bd0527b9d80:22` (0.00000588 BTC), `dfa327e160b0e68390065158a4fb86c91f7219c8a47bd2c5a2b16f4bf2cec1b6:206` (0.00000546 BTC)
53. p2pk script `4104462b00d67b254e4b10de6fe0b277…d0bb31ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_776666a42a5c2f41`
   - Outside the scan set: `1DnzNm7QC479kSydvzmgb16X2c5GwRVzs1`: **0.00003870 BTC** in 7 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 53, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `27c4d937dca276fb2b61e579902e8a876fd5b5abc17590410ced02d5a9f8e483:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:25` (0.00000588 BTC), `239cfce453bd562b3cc820e4bb9178fe4816bc73ab62292f33088d1893b1a3ec:263` (0.00000547 BTC), `4a010e606cb528025bdd74bbb55a15b931c08efa3899259b460e57e87d8866dd:0` (0.00000548 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:255` (0.00000547 BTC), `a66b0e20ca318ff84dd5da4c099fb9bcaee60bbc2da637b912bfb73345ffc9e9:374` (0.00000547 BTC), `eae4537e85ef54cb20408a385115f0cf88090f27609d4fa0f384b4aa633999a8:226` (0.00000547 BTC), `ed69cda90538a919920dfba951e7fbb7d108bf0883ec80295a1e9c6cf88b0815:354` (0.00000546 BTC)
54. p2pk script `410476a73b9d3afd848cbe8c99a0b1cc…6707e3ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_793160d2c7a2fb96`
   - Outside the scan set: `1KSHc1tmsUhS9f1TD6RHR8Kmwg9Zv8WhCt`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 54, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `2306da842919574ed10ee9c211508b2bae2e8729b2fa5e83b4173831b89d2c28:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `621781a99042137cb18a35b676a1d42e2846bfa3bb70dc5489087ac3a20c7561:551` (0.00000547 BTC), `70dbcc3faad42c12db5f85df8cb8695dd8267972ab4594b80a6d005e563cf903:47` (0.00000547 BTC), `8f01e28846a702532b344d1de28cad7fe88dd721fe042d6bd2f1c0f6a4d1c43f:0` (0.00000548 BTC), `c74d59ef2de2029bc5f45d74673f05e743ceab463c1685ae72e33bd0527b9d80:11` (0.00000588 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:314` (0.00000546 BTC)
55. p2pk script `4104c00009ba97102d1bd4703d13d0eb…de4e2eac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_7973a89a7ced9979`
   - Outside the scan set: `18GyZ216oMhpCbZ7JkKZyT8x68v2a8HuNA`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 55, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `8f2cd8d8c2b4ac9162cd8fb11856982ca1bb33898d19f6b50d8361b1318b7dc0:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:379` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:235` (0.00000547 BTC), `938f56894d31e1840df2080b83aaa7323431b2d87cefd815a7fac4192cff7a9e:0` (0.00000548 BTC), `c74d59ef2de2029bc5f45d74673f05e743ceab463c1685ae72e33bd0527b9d80:17` (0.00000588 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:322` (0.00000546 BTC)
56. p2pk script `4104c9eb99d7bbbd9acfab695c8aa8b9…aba662ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_7a5166efa1536a53`
   - Outside the scan set: `1HjE5zRg4eYm7jCHB9oSH5WbyZdH1GE2Ns`: **0.00003870 BTC** in 7 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 56, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `439aee1e1aa6923ad61c1990459f88de1faa3e18b4ee125f99b94b82e1e0af5f:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:28` (0.00000588 BTC), `239cfce453bd562b3cc820e4bb9178fe4816bc73ab62292f33088d1893b1a3ec:187` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:216` (0.00000547 BTC), `a66b0e20ca318ff84dd5da4c099fb9bcaee60bbc2da637b912bfb73345ffc9e9:126` (0.00000547 BTC), `b4ebdfefc7a0baaeec5205b60ba3ec94fbb0b64cb776ad745e7406939bb398ce:0` (0.00000548 BTC), `eae4537e85ef54cb20408a385115f0cf88090f27609d4fa0f384b4aa633999a8:379` (0.00000547 BTC), `ed69cda90538a919920dfba951e7fbb7d108bf0883ec80295a1e9c6cf88b0815:353` (0.00000546 BTC)
57. p2pk script `4104c5a68f5fa2192b215016c5dfb384…4e6f68ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_7b163dc92f22b934`
   - Outside the scan set: `17abzUBJr7cnqfnxnmznn8W38s9f9EoXiq`: **0.00102776 BTC** in 6 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 57, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `9962d5c704ec27243364cbe9d384808feeac1c15c35ac790dffd1e929829b271:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `092704c4efb9b499c8aceeba1dcb02e2d6abacc180dc9ebe587408a0dafa264e:79` (0.00000546 BTC), `125c70942e4f811f94ab355070dd7e5a3eaca36ce5d9a4eed2dee2fefa72b7cd:1` (0.00100000 BTC), `876317f5832ecbac2a452003c87f1ea45d878992b1b79486b75f671391c57c49:0` (0.00000548 BTC), `8f716720ef9caf72149e262748e543df1fc2996cb5ae95d6cec2678dd06601ce:6` (0.00000588 BTC), `98a9b6abf87469eb411789c3189e8b8e7ed20757d105d05b8731d8325f2283c7:202` (0.00000547 BTC), `c0d470f27fb0a2df840caf1988eda53eeb624d79e6567febb25ed05624aa7a3f:417` (0.00000547 BTC)
58. p2pk script `41046cc86ddcd0860b7cef16cbaad7fe…8b5b76ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_7f994465892dc0c5`
   - Outside the scan set: `1dyoBoF5vDmPCxwSsUZbbYhA5qjAfBTx9`: **0.00079870 BTC** in 8 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 58, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `f8325d8f7fa5d658ea143629288d0530d2710dc9193ddc067439de803c37066e:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `092704c4efb9b499c8aceeba1dcb02e2d6abacc180dc9ebe587408a0dafa264e:95` (0.00000546 BTC), `239cfce453bd562b3cc820e4bb9178fe4816bc73ab62292f33088d1893b1a3ec:111` (0.00000547 BTC), `65916aee7913a7bf95055dfff7b198d11ecc12ecb9fa5393f2a93fd2f6433e99:14` (0.00076000 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:257` (0.00000547 BTC), `8f716720ef9caf72149e262748e543df1fc2996cb5ae95d6cec2678dd06601ce:4` (0.00000588 BTC), `9b00af71e0a48823cebc6fbd6c9b9a60ab517b6b70d2e030ee61fd9be519d6dd:0` (0.00000548 BTC), `a66b0e20ca318ff84dd5da4c099fb9bcaee60bbc2da637b912bfb73345ffc9e9:183` (0.00000547 BTC), `eae4537e85ef54cb20408a385115f0cf88090f27609d4fa0f384b4aa633999a8:233` (0.00000547 BTC)
59. p2pk script `4104f5efde0c2d30ab28e3dbe804c1a4…f0e883ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_82c28860e569e3c7`
   - Outside the scan set: `1P9VmZogiic8d5ZUVZofrdtzXgtpbG9fop`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 59, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `9b9e461221e5284f3bfe5656efdc8c7cc633b2f1beef54a86316bf2ae3a3e230:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:2` (0.00000588 BTC), `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:467` (0.00000547 BTC), `d9b1c0349ff66c61695c07be1ad9e3cf1232bd788f82ebe0c30ef57335e7f440:0` (0.00000548 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:267` (0.00000546 BTC), `f34977b8f192305ceb8b0d8ff5ced4867bd8aad1b0de01f2839f6e667b8dcfcd:191` (0.00000547 BTC)
60. p2pk script `410426f1f79f707063f225a9d48097d0…a14aa6ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_83046a314956df73`
   - Outside the scan set: `1DmJE9Z1Teye3JmxhoDUcmnMmubCg8dNtF`: **0.00003870 BTC** in 7 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 60, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `561eebc615218a12a9588ac78dde63aa56f3b1b43eb17174d2f093d1e2d1ca73:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `239cfce453bd562b3cc820e4bb9178fe4816bc73ab62292f33088d1893b1a3ec:198` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:58` (0.00000547 BTC), `a66b0e20ca318ff84dd5da4c099fb9bcaee60bbc2da637b912bfb73345ffc9e9:355` (0.00000547 BTC), `c74d59ef2de2029bc5f45d74673f05e743ceab463c1685ae72e33bd0527b9d80:5` (0.00000588 BTC), `eae4537e85ef54cb20408a385115f0cf88090f27609d4fa0f384b4aa633999a8:313` (0.00000547 BTC), `ed69cda90538a919920dfba951e7fbb7d108bf0883ec80295a1e9c6cf88b0815:342` (0.00000546 BTC), `f027864dbbe79e6ea585de2c5c948715389fb3e650f69e08411955e4c6908b3d:0` (0.00000548 BTC)
61. p2pk script `41042cf59fafd089a348c58342835736…c1e716ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_87d6bec2addcee80`
   - Outside the scan set: `17x23dNjXJLzGMev6R63uyRhMWP1VHawKc`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 61, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `f5e26c8b82401c585235c572ba8265f16f7d9304ed8e31c198eab571754f5331:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:13` (0.00000588 BTC), `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:50` (0.00000547 BTC), `5c1e0898ca2f997fd6668b880ff258e248cd4da298873a100ab022a0ce469722:0` (0.00000548 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:245` (0.00000547 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:268` (0.00000546 BTC)
62. p2pk script `4104a5f1b7ea48a8d5913bfc569b1b9e…c64202ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_8c6851404f6441a2`
   - Outside the scan set: `14U5EYTN54agAngQu92D9gESvHYfKw8EqA`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 62, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `382501ac2d50c5944465c2c316dbe2c70f23dd0de73ea86d339ea5f2bca7b648:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:59` (0.00000588 BTC), `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:195` (0.00000547 BTC), `6335e08c582ddeea67acbbbd177b90e95a21c49917b11de1bbf56fdb371f74eb:0` (0.00000548 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:392` (0.00000547 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:315` (0.00000546 BTC)
63. p2pk script `4104b949980bb46aee11510519b4af0d…0f216eac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_8ec87ea65ab56e5e`
   - Outside the scan set: `1Bw7RG9a19SjCNszmXQZhBwe1gEj4Vb2JZ`: **0.00003459 BTC** in 6 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 63, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `2b9905f06583c01454f10f720b5709e3b667c9dd3d9efc423c97b7e70afdc0c9:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:15` (0.00000588 BTC), `1c16c701b8ed6cc2b7228da48e6a8d713ee56e207d6c3c5f1efe3bed183191c3:0` (0.00000548 BTC), `1f0b15e35d16a7c837b157cd93259c0cecf0e3407ddda33f2b5832dd27f3849b:173` (0.00000546 BTC), `776f5378dfae56ba5cda5e99eced51453ea56ac0879b40a5240a8bb708635d48:1` (0.00000683 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:99` (0.00000547 BTC), `eae4537e85ef54cb20408a385115f0cf88090f27609d4fa0f384b4aa633999a8:16` (0.00000547 BTC)
64. p2pk script `4104bb31566291ceb63ed600b0c29d68…985518ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_936c25b61812bb3e`
   - Outside the scan set: `16bo8EmUnLJAmtDNavgcs1BQ5rU4YcR9UC`: **0.00799863 BTC** in 7 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 64, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `852b1997ed935ba638078998e2d15bc8a91b8ad232e2d988e22c969eba3bafe0:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `092704c4efb9b499c8aceeba1dcb02e2d6abacc180dc9ebe587408a0dafa264e:23` (0.00000546 BTC), `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:18` (0.00000588 BTC), `4375caef82ff5a337c80bde68177bbba02cbd7f8b90052d000a81290d53e957e:198` (0.00000547 BTC), `4be56ef1468caf5b6dc948519ba6bdb6a6ad093f36f82b36a6591d015ae0d40b:430` (0.00000547 BTC), `918b1a3a7af789a0512b71ed2a4a78dc1f7b7b1fc4bbf3d37369917931a7ed19:0` (0.00000548 BTC), `96456989a0ef611044663a13199d7984ccf862c7948899d440ba574e065f7f5f:1` (0.00012207 BTC), `e4adb0e7ab6b3794a0bbf11a674f7896e036ae49be53acbaa055185050837c6c:0` (0.00784880 BTC)
65. p2pk script `410427df882a156b4c29a4d05eec8d0c…bcea24ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_947161d2d643a240`
   - Outside the scan set: `1AQ2m6GH78oLgZYCdueUb4Zjxg1L6BkHZM`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 65, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `04391286b3aefbb5df4cdb515ac7fce7942525fa602e1d7757e90a4fd41a1e20:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:23` (0.00000588 BTC), `70dbcc3faad42c12db5f85df8cb8695dd8267972ab4594b80a6d005e563cf903:60` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:119` (0.00000547 BTC), `c7c6a1c774817135db81da4642a1a9d71902d40a65f8f96ee1adb0efc7177dae:0` (0.00000548 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:280` (0.00000546 BTC)
66. p2pk script `41042a988f492cef43f38089fc1a6f11…b2d6aeac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_959f5d1fc8080151`
   - Outside the scan set: `1AiE8NiskCXRovzHdVzAjydQ9V8Dv7Hiy8`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 66, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `ae6eedf8e47ac6dda10ca9f3334bd3031795c55a124948003acd944ebd31fee1:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:45` (0.00000588 BTC), `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:441` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:273` (0.00000547 BTC), `97645268274d30380379998b94d6fa3b021342b8d7979ce9bf644f91023d8825:0` (0.00000548 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:304` (0.00000546 BTC)
67. p2pk script `41044ec8b0fcf5304f08f97348130e5c…206072ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_95e1b369542e188d`
   - Outside the scan set: `1FnbdYntfohuZ1EhZ7f9oiT2R5sDsZBohL`: **0.00003870 BTC** in 7 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 67, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `d472546c5171ea73bc9000f2994f069631c7706f5e922e2fe5f8e50e0402bed6:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:58` (0.00000588 BTC), `239cfce453bd562b3cc820e4bb9178fe4816bc73ab62292f33088d1893b1a3ec:239` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:140` (0.00000547 BTC), `a66b0e20ca318ff84dd5da4c099fb9bcaee60bbc2da637b912bfb73345ffc9e9:205` (0.00000547 BTC), `e24194561551d470ced74736f4e54c0d3c4c68d3aa4f5c4a6d2b128b3da02ec3:0` (0.00000548 BTC), `eae4537e85ef54cb20408a385115f0cf88090f27609d4fa0f384b4aa633999a8:415` (0.00000547 BTC), `ed69cda90538a919920dfba951e7fbb7d108bf0883ec80295a1e9c6cf88b0815:347` (0.00000546 BTC)
68. p2pk script `4104c50039dc8f8f4878f3d56d88befe…69fd66ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_98a2f1d86ec7db70`
   - Outside the scan set: `1PHG1AoZJ5yyg6MV2fkqYCuDDik2NTfzfm`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 68, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `3226a75aaf23565ab1f4b4d3cf7f945e188b1ef35d14bba50bd3ee05df985490:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `2196b9fb5beed4f15c7c590e7f4cbbaf2ce29cc8c8694f2ae94e8b36f3af533d:0` (0.00000548 BTC), `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:358` (0.00000547 BTC), `621781a99042137cb18a35b676a1d42e2846bfa3bb70dc5489087ac3a20c7561:496` (0.00000547 BTC), `c74d59ef2de2029bc5f45d74673f05e743ceab463c1685ae72e33bd0527b9d80:16` (0.00000588 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:293` (0.00000546 BTC)
69. p2pk script `4104a449ee292e46745b6e8e350a0477…cdedd3ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_9a728222daee6a7e`
   - Outside the scan set: `1DEwdHYmo8q6AhSHG7UgxEjttNMFdw9e7u`: **0.00003870 BTC** in 7 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 69, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `9efa6cb3b8cca3c9387144f397f80e7b4bc2dd86026fdd308625a2e100a08d5a:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:24` (0.00000588 BTC), `239cfce453bd562b3cc820e4bb9178fe4816bc73ab62292f33088d1893b1a3ec:174` (0.00000547 BTC), `8807f06e9468187f54df94164072a04f56e9766819038317944147a58074a35e:0` (0.00000548 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:103` (0.00000547 BTC), `a66b0e20ca318ff84dd5da4c099fb9bcaee60bbc2da637b912bfb73345ffc9e9:291` (0.00000547 BTC), `eae4537e85ef54cb20408a385115f0cf88090f27609d4fa0f384b4aa633999a8:304` (0.00000547 BTC), `ed69cda90538a919920dfba951e7fbb7d108bf0883ec80295a1e9c6cf88b0815:356` (0.00000546 BTC)
70. p2pk script `4104655798e5ce83da2f24955e163968…e5a5d5ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_a48590d987ced96d`
   - Outside the scan set: `1DpJP16GXSht3hJ5DZDumKcwAFqQQVkffN`: **0.00003870 BTC** in 7 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 70, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `6d344eb5d67ed329a1c1d7603bba4b85d5916435b49f7a585bb370b76820287d:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:20` (0.00000588 BTC), `239cfce453bd562b3cc820e4bb9178fe4816bc73ab62292f33088d1893b1a3ec:126` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:469` (0.00000547 BTC), `a66b0e20ca318ff84dd5da4c099fb9bcaee60bbc2da637b912bfb73345ffc9e9:266` (0.00000547 BTC), `e3ca7ac6114595a397f13acbd68a05a1b63cd97c73e43cad802f98b53b969f99:0` (0.00000548 BTC), `eae4537e85ef54cb20408a385115f0cf88090f27609d4fa0f384b4aa633999a8:159` (0.00000547 BTC), `ed69cda90538a919920dfba951e7fbb7d108bf0883ec80295a1e9c6cf88b0815:341` (0.00000546 BTC)
71. p2pk script `4104e0041b4b4d9b6feb7221803a35d9…a77499ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_a8750f7619ddb27a`
   - Outside the scan set: `1CYG7y3fukVLdobqgUtbknwWKUZ5p1HVmV`: **0.03579228 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 71, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `50748b7a193a0b23f1e9494b51131d2f954cc6cf4792bacc69d207d16002080d:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `3fad794a884fdbe30fec74b224efda2fa035eb05f7944050183826073ee05f41:0` (0.03577000 BTC), `8f716720ef9caf72149e262748e543df1fc2996cb5ae95d6cec2678dd06601ce:8` (0.00000588 BTC), `dfa327e160b0e68390065158a4fb86c91f7219c8a47bd2c5a2b16f4bf2cec1b6:228` (0.00000546 BTC), `e0647ca1b72b93e22d89d1af0896ba55a9f480fb1a6b63b689ec7ac353f86371:0` (0.00000548 BTC), `e39514261a4603bbe90b8305fdda996668e2dd5d14c88a19e9cc488d1625c92f:0` (0.00000546 BTC)
72. p2pk script `4104212f1e2bc4abbef7682da4e136de…afd563ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_a9d681147755eabe`
   - Outside the scan set: `12jiJuWynwFcqbNyoay5Sy9pmJn9dsFRgh`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 72, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `edb7b78f88263e5c47717ee0761131683e85cc31beeac9a98554917c30686440:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:326` (0.00000547 BTC), `8cba72fa57638399b3857141bca804352cb6bfbc7822b4d02c178895a3c14de9:0` (0.00000548 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:563` (0.00000547 BTC), `c74d59ef2de2029bc5f45d74673f05e743ceab463c1685ae72e33bd0527b9d80:9` (0.00000588 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:285` (0.00000546 BTC)
73. p2pk script `4104db2bfc4aee47f0b45ae88bc76431…5e3af2ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_abc02619a79f8539`
   - Outside the scan set: `133xmQyVGHnyQwr2pYNiHUMeDUS3mYVsB7`: **0.00003229 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 73, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `797556eb999f8fdfd8198dd9ea80723409a359ddcd75c4a54a511970745812f0:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0037c6fa4c735b24d8e3909aa48c01062459c8aab3ab5b6aa53a476cc1e9de5a:0` (0.00000548 BTC), `1f011611c35205f007ac3ea41faa55f2460a0f9619ec795f4d9d196f4737ed84:194` (0.00000547 BTC), `8e2d0762014810b2d11cb45a7a341ad9613d17e3d470cc1a3ab9638f19f7f276:426` (0.00001000 BTC), `c74d59ef2de2029bc5f45d74673f05e743ceab463c1685ae72e33bd0527b9d80:10` (0.00000588 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:256` (0.00000546 BTC)
74. p2pk script `41045180728bae477149c556f55987b9…6b72bbac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_ac5f63898cfbfd3e`
   - Outside the scan set: `12ti6ZDtjJTFnfSXJD1yZeojFdc1u4nJcS`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 74, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `fb9967077804b9a4b7f5c80f7d8c567639cc14b17955da27c10b9947ddbd1825:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:436` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:527` (0.00000547 BTC), `c74d59ef2de2029bc5f45d74673f05e743ceab463c1685ae72e33bd0527b9d80:23` (0.00000588 BTC), `d9c2473d2820f36361468eb33528d9bab342a4fe3827d7a78681bd710649c93c:0` (0.00000548 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:289` (0.00000546 BTC)
75. p2pk script `4104cf37a46b304e4dad17e081361502…8f59feac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_ad5520f182001aac`
   - Outside the scan set: `1DJkjSqW9cX9XWdU71WX3Aw6s6Mk4C3TtN`: **0.00004682 BTC** in 4 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 75, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `f925f26deb2dc4696be8782ab7ad9493d04721b28ee69a09d7dfca51b863ca23:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:1` (0.00000588 BTC), `607529e3949c63ff60f3a49a7f3ba0a34a2f651f8aaddeec9ca0c29495b3cdac:0` (0.00003000 BTC), `e004dff97472995caec2d16b4bf00fd107f6992dc3a6d3fe50aaf082b878e411:0` (0.00000548 BTC), `ed69cda90538a919920dfba951e7fbb7d108bf0883ec80295a1e9c6cf88b0815:195` (0.00000546 BTC)
76. p2pk script `41048644947f13359243d46be6436fb0…db8417ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_ae45bb68421467db`
   - Outside the scan set: `18K6LJ9wFKSkYDA3dspswRPWiPgNZKvN7d`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 76, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `194c9715279d8626bc66f2b6552f2ae67b3df3a00b88553245b12bffffad5b59:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:33` (0.00000588 BTC), `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:466` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:179` (0.00000547 BTC), `da7645ee8368ba53dcacde95ec7f034e3b113c30eb94631c1055f741269b58e9:0` (0.00000548 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:295` (0.00000546 BTC)
77. p2pk script `41048bc631c0da8fa813d18cc2cbe895…67a1c2ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_aea589cbf98bf560`
   - Outside the scan set: `1NnYa2jL24hLgXBbk3TAXHANUQEzXNnSHg`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 77, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `aa5f3068b53941915d82be382f2b35711305ec7d454a34ca69f8897510db7ab8:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:54` (0.00000588 BTC), `621781a99042137cb18a35b676a1d42e2846bfa3bb70dc5489087ac3a20c7561:322` (0.00000547 BTC), `70dbcc3faad42c12db5f85df8cb8695dd8267972ab4594b80a6d005e563cf903:85` (0.00000547 BTC), `c6dce94d250a90e338f968d5fa1d52cfe07f54a2a134177324fd16103a667faa:0` (0.00000548 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:306` (0.00000546 BTC)
78. p2pk script `41043e8ac6b8ea64e85928b6469f17db…02b30eac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_afecac38079aca12`
   - Outside the scan set: `1DMGtVnRrgZaji7C9noZS3a1QtoaAN2uRG`: **0.00015049 BTC** in 4 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 78, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `e1afd89295b68bc5247fe0ca2885dd4b8818d7ce430faa615067d7bab8640156:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `092704c4efb9b499c8aceeba1dcb02e2d6abacc180dc9ebe587408a0dafa264e:141` (0.00000546 BTC), `13e714d312630d7265249903517ce8aad9ba194b12166429cef9ef3b851e7898:0` (0.00013367 BTC), `8f716720ef9caf72149e262748e543df1fc2996cb5ae95d6cec2678dd06601ce:7` (0.00000588 BTC), `efdac07258720ef2a48345a2d90b693f6fe53e8d5c9328428c70e621d9e01bfb:0` (0.00000548 BTC)
79. p2pk script `4104cad6127556bbeb5753c0e9a0c137…1985caac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_b1158b42011935b2`
   - Outside the scan set: `1h2Znru8Y624tuVnu1UgUujNACTzaFABz`: **0.00003870 BTC** in 7 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 79, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `3c6f58905f06a9fe9b4313a88827c43dbfb0156fcc3b17bb311d51e8be6746f5:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:37` (0.00000588 BTC), `239cfce453bd562b3cc820e4bb9178fe4816bc73ab62292f33088d1893b1a3ec:26` (0.00000547 BTC), `790badddd1c7a035de81fffbc06e3bf0b295167176afc5fb40788f74f9c81901:0` (0.00000548 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:115` (0.00000547 BTC), `a66b0e20ca318ff84dd5da4c099fb9bcaee60bbc2da637b912bfb73345ffc9e9:137` (0.00000547 BTC), `eae4537e85ef54cb20408a385115f0cf88090f27609d4fa0f384b4aa633999a8:414` (0.00000547 BTC), `ed69cda90538a919920dfba951e7fbb7d108bf0883ec80295a1e9c6cf88b0815:365` (0.00000546 BTC)
80. p2pk script `4104a43f4de451f220ee2606ed798837…2e4e2fac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_b3581ff01ca31654`
   - Outside the scan set: `1G43MvhzCqRz1ctsQUmgU4LgLuSVdfU557`: **0.00003870 BTC** in 7 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 80, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `230cf03a6ce420eaa42e3c64feebb47920f3470efb4323b4574b4b6e5a004f65:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0c4032b34ac627a38dbf0dae8566a806a4cb335b38e4d7d6d159fbe4dd6d9f81:0` (0.00000548 BTC), `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:10` (0.00000588 BTC), `239cfce453bd562b3cc820e4bb9178fe4816bc73ab62292f33088d1893b1a3ec:92` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:91` (0.00000547 BTC), `a66b0e20ca318ff84dd5da4c099fb9bcaee60bbc2da637b912bfb73345ffc9e9:34` (0.00000547 BTC), `eae4537e85ef54cb20408a385115f0cf88090f27609d4fa0f384b4aa633999a8:200` (0.00000547 BTC), `ed69cda90538a919920dfba951e7fbb7d108bf0883ec80295a1e9c6cf88b0815:338` (0.00000546 BTC)
81. p2pk script `4104c8e38a2d330ef2c1317df46c906e…6bd9b6ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_c231159b082e7e59`
   - Outside the scan set: `1H2nuVj2EnEVoYSw3opGjVxJdDqnehiYWN`: **0.00004870 BTC** in 8 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 81, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `b5015619429af022efa69e0401891a92533b1852f214b68504c2e435a8cb7d0e:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `03f702fee1822077b8dc3a25d31d6a9f5ebf904efd7acfac41fe77f82a569b4f:0` (0.00000548 BTC), `239cfce453bd562b3cc820e4bb9178fe4816bc73ab62292f33088d1893b1a3ec:264` (0.00000547 BTC), `4123b95aa2d46e76f4c71855c8644249731ae535d00f56da5199fe131632ba05:1` (0.00001000 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:406` (0.00000547 BTC), `a66b0e20ca318ff84dd5da4c099fb9bcaee60bbc2da637b912bfb73345ffc9e9:208` (0.00000547 BTC), `c74d59ef2de2029bc5f45d74673f05e743ceab463c1685ae72e33bd0527b9d80:26` (0.00000588 BTC), `eae4537e85ef54cb20408a385115f0cf88090f27609d4fa0f384b4aa633999a8:151` (0.00000547 BTC), `ed69cda90538a919920dfba951e7fbb7d108bf0883ec80295a1e9c6cf88b0815:194` (0.00000546 BTC)
82. p2pk script `4104977367164ca24f1f2de2e2cfb9e5…7b2a37ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_c2382f60d8cf5fe6`
   - Outside the scan set: `16kktFTqsruEfPPphW4YgjktRF28iT8Dby`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 82, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `e79fc1dad370e628614702f048edc8e98829cf8ea8f6615db19f992b1be92e44:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:314` (0.00000547 BTC), `6de70bb28abc586574c3bdc7b98495808d44f0d0629af5b7be0f59e3eb9a548c:0` (0.00000548 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:288` (0.00000547 BTC), `8f716720ef9caf72149e262748e543df1fc2996cb5ae95d6cec2678dd06601ce:17` (0.00000588 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:269` (0.00000546 BTC)
83. p2pk script `4104e049e5c6fb83743c8ef0a640cc82…cc879dac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_c46f9017973d2022`
   - Outside the scan set: `1D2zWLwXkdgFw5VtcYVtBhZuq5j4qwiRQP`: **0.00011869 BTC** in 4 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 83, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `f69778085f1e78a1ea1cfcfe3b61ffb5c99870f5ae382e41ec43cf165d66a6d9:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `07b40c7c13ebfe5d9ea9cb77e5d7b22f3760aaa0d9b92334e8b1a0cc0f17bc1d:0` (0.00000548 BTC), `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:29` (0.00000588 BTC), `6cbaed8197e91bba1c09a1d1a67e6f18536c422515cbd2addc114819f7f16574:266` (0.00000546 BTC), `9eae9269cb119d9a8fbf5868f024e5fa4756a4f5cf123ebd78b08a51c63dd305:0` (0.00010187 BTC)
84. p2pk script `410443e7444ce6d177ed64331242f38f…25d004ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_c6e750705b39c613`
   - Outside the scan set: `1JgpRwCt8rm29g3y4FkVKWWck8qEeKgfZv`: **0.00042132 BTC** in 25 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 84, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `807822a80b4ed7b7dfbe560a79705c62a71e48be9dbcce152ab70f94b1eb4307:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `092704c4efb9b499c8aceeba1dcb02e2d6abacc180dc9ebe587408a0dafa264e:110` (0.00000546 BTC), `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:53` (0.00000588 BTC), `0e856ab123d5be425e63229201c7a72035f193cb1f0439690743fe68110ff628:0` (0.00000548 BTC), `0fe6026313740bc54936cd4edc041966ea019449675914f64c523c4f001ed8e8:0` (0.00000546 BTC), `239cfce453bd562b3cc820e4bb9178fe4816bc73ab62292f33088d1893b1a3ec:54` (0.00000547 BTC), `347f42ca31ab6af1233703285e5302fb3021abb0aa1362fc7c63097dac5b315c:0` (0.00010000 BTC), `42a5a53534f88976bb6771df1aa83abc3af9fe1120f478f4bdac1f121b294a8d:0` (0.00000555 BTC), `4db32e3186fba17dbb54cc97882fb7e5a142d1184af64296d8c900583a557aa3:0` (0.00000546 BTC), `5f3dafcdd142358b332e0939d37174b76472735df8df29325901d2c7d18a152c:461` (0.00000546 BTC), `67821aa3311364a990bc649eebb79962d39840fd64e5ccdf73f1d07c744174ff:0` (0.00010000 BTC), and 15 more in the JSON report
85. p2pk script `41048e2c3ad3142a375ee969eccb3e14…346d03ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_c79bd72065278813`
   - Outside the scan set: `1GnYgH4V4kHdYEdHwAczRHXwqxdY7xars1`: **3.00002776 BTC** in 6 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 85, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `c361e2f4581f035dd58b99788347884e046e47b4c17ec347344ff8b24cd377ec:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:12` (0.00000588 BTC), `7af7ac3177885b35e8fd3a16794c2dc8957a4ba1a8ff8b149ccf171da34d31a0:533` (0.00000547 BTC), `89aeb19007d4312019be56d845545ec367312ae1b2c6043a345afb60bc08b887:0` (3.00000000 BTC), `d269c8c868556acaff6e2ffc979b3cb8a28e1e524bdbeecf1dbdb86cc296a18f:0` (0.00000548 BTC), `dfa327e160b0e68390065158a4fb86c91f7219c8a47bd2c5a2b16f4bf2cec1b6:24` (0.00000546 BTC), `fc677f428be4603d5e37ab1eb99f14959d51c684d54e1a3ffa93771979dd67cb:102` (0.00000547 BTC)
86. p2pk script `410466997c6a5c2d1a61b07dccc317f3…049125ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_d00676f0a8847bb4`
   - Outside the scan set: `12XPHPCGYz1WgRhquiAfVeAyjZ7Gbdpih3`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 86, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `5f716bfbb5be57a4f2283509938898cffe7971af12adb152a058ac02405c85d8:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `471b0c82a7cec481d590a2decfd823ea07bffa9ce29561d03d9dec782093448e:0` (0.00000548 BTC), `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:438` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:225` (0.00000547 BTC), `c74d59ef2de2029bc5f45d74673f05e743ceab463c1685ae72e33bd0527b9d80:18` (0.00000588 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:282` (0.00000546 BTC)
87. p2pk script `41043cba05459e89a46f9f3ef8e01d07…a2cea1ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_d6f6192e27d5c619`
   - Outside the scan set: `192kkZSRQHrS4dnBoPGgoYB6WeC1HXyYZe`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 87, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `a09c89d2a31440658a42ec97aeee0d36b01529e45b315922e2aa2955334d1821:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:35` (0.00000588 BTC), `70dbcc3faad42c12db5f85df8cb8695dd8267972ab4594b80a6d005e563cf903:100` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:233` (0.00000547 BTC), `adeaebb6e6a1e4a3925be4cb715244676d9f362505a4f213ea1eb40e54cd0bdf:0` (0.00000548 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:317` (0.00000546 BTC)
88. p2pk script `41049523af765da5408d0a4f9d33af2e…770ac3ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_d90a649f75d4aa67`
   - Outside the scan set: `1JXLFv719ec3bzTXaSq7vqRFS634LErtJu`: **0.00042922 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 88, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `43c39b8b3728c6cb26fae0fc18803ca6cf43e15fde218e3dfbd54e633cf6753e:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `092704c4efb9b499c8aceeba1dcb02e2d6abacc180dc9ebe587408a0dafa264e:108` (0.00000546 BTC), `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:7` (0.00000588 BTC), `1276d77e996c7198e0e6c4c2a7e94a0f6ebc7df57d34b2cfaea5578a80f7ea26:0` (0.00040693 BTC), `505a464b1aaedc2b1834b4f9a4bbeb1048387d0ee490fb854cea8eced7b89326:131` (0.00000547 BTC), `c43593efcc6364eb90e5ad10c373f4b07ebcc316f3cc1ce963b358b48d2240f5:0` (0.00000548 BTC)
89. p2pk script `4104931ec0965431158d18f122abc012…aadd0eac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_e23bd097cef79444`
   - Outside the scan set: `1PeWcJrkpHMnUs3t5GvuwcHh1oBHYNoDwG`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 89, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `f01d7897ca02ed20dfb5544b3c1228e225fd97b72510d40af6c9d8e489033a74:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:50` (0.00000588 BTC), `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:351` (0.00000547 BTC), `621781a99042137cb18a35b676a1d42e2846bfa3bb70dc5489087ac3a20c7561:50` (0.00000547 BTC), `7339214e64a2c1224c76e44b8c31754816c9501c676912ea17335f444a50fc29:0` (0.00000548 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:312` (0.00000546 BTC)
90. p2pk script `4104916315e2bfc2affe420b84b949e5…e76a95ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_e27228203eb77815`
   - Outside the scan set: `1NHVxANujgiDvPxNLQ1cc5B8AEisnx2Yz6`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 90, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `81fb4b1430e5c2cdee38be1a147c45fe23b38bbad0375ff67dc64450844445be:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:531` (0.00000547 BTC), `5d54112b9e48a020f0239ef2b82fe18c128f5266b0080a89970189d63b5de293:0` (0.00000548 BTC), `621781a99042137cb18a35b676a1d42e2846bfa3bb70dc5489087ac3a20c7561:578` (0.00000547 BTC), `c74d59ef2de2029bc5f45d74673f05e743ceab463c1685ae72e33bd0527b9d80:3` (0.00000588 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:327` (0.00000546 BTC)
91. p2pk script `410419ba01c19d1c68af6bc780289ec1…b56dc5ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_e2b47d4201819c3d`
   - Outside the scan set: `197x9cjGHGq9ah4AAwduRbu48J9PLiwcFD`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 91, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `ebdb8335d5b148e9cc1b1bb795ee619a649bd1638e5514fdfc3004b1c56fd6a4:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:48` (0.00000588 BTC), `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:371` (0.00000547 BTC), `8335348742f6c4c27c040d72116568af56fe8381c14523307e25f3a36c37552c:0` (0.00000548 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:424` (0.00000547 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:277` (0.00000546 BTC)
92. p2pk script `4104cd2f49d4c04cb91fed784dc604f8…c58715ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_e50dd05948d7fc6a`
   - Outside the scan set: `1LNV5xnjneJwXc6jN8X2co586gjiSz6asS`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 92, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `71cbe112176d6dc40490dde588798bd75de80133438016a0c05754d74ee1925a:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `4bf087c0d30e0b33f4991c16e560a3112304407c5eadbe42b173575350a18b52:537` (0.00000547 BTC), `621781a99042137cb18a35b676a1d42e2846bfa3bb70dc5489087ac3a20c7561:331` (0.00000547 BTC), `739ef1a595315e98f652294435271d3ce9af406a675a7962b296b739a3707890:0` (0.00000548 BTC), `c74d59ef2de2029bc5f45d74673f05e743ceab463c1685ae72e33bd0527b9d80:15` (0.00000588 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:308` (0.00000546 BTC)
93. p2pk script `4104d2b452aa16024f4eb306bfc304e7…399a34ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_e835c5ba1e610ed6`
   - Outside the scan set: `1K2UaAY9jfz7wUxadbD3ivBLGqrcF4ai8M`: **0.00003870 BTC** in 7 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 93, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `dea3224cc1333edf41b3b97913d8b2a6402bddf6132f2137e003b535369f9ae1:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:56` (0.00000588 BTC), `239cfce453bd562b3cc820e4bb9178fe4816bc73ab62292f33088d1893b1a3ec:181` (0.00000547 BTC), `4b130ad4ece523561aac6a75743773baec54c3bf2008d668a8da0d6477ae8c34:0` (0.00000548 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:13` (0.00000547 BTC), `cd9184359d7cce8fd56e293f753b8ddef4fa80711e850586107973eff5858d64:8` (0.00000547 BTC), `eae4537e85ef54cb20408a385115f0cf88090f27609d4fa0f384b4aa633999a8:321` (0.00000547 BTC), `ed69cda90538a919920dfba951e7fbb7d108bf0883ec80295a1e9c6cf88b0815:359` (0.00000546 BTC)
94. p2pk script `4104e761595b66d7c108dcec83722a23…a1fa45ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_ee81467bee390369`
   - Outside the scan set: `1HWP2q1RjpRbjm2K5ZPFnnfbnpNjN7XJWj`: **0.00003870 BTC** in 7 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 94, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `9a3d8485cde248ab7dcea68c5a8539498ecb8ad337f2574fc2143d2f644b2e1d:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `239cfce453bd562b3cc820e4bb9178fe4816bc73ab62292f33088d1893b1a3ec:112` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:444` (0.00000547 BTC), `a12381fa99488d2e5ed754ddcd793b68358f0fc059ea7ea50afef4986df59929:0` (0.00000548 BTC), `a66b0e20ca318ff84dd5da4c099fb9bcaee60bbc2da637b912bfb73345ffc9e9:204` (0.00000547 BTC), `c74d59ef2de2029bc5f45d74673f05e743ceab463c1685ae72e33bd0527b9d80:6` (0.00000588 BTC), `eae4537e85ef54cb20408a385115f0cf88090f27609d4fa0f384b4aa633999a8:84` (0.00000547 BTC), `ed69cda90538a919920dfba951e7fbb7d108bf0883ec80295a1e9c6cf88b0815:366` (0.00000546 BTC)
95. p2pk script `4104440de3fdefd849e2d4725cef4dcc…b12153ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_f42f194e2483a22a`
   - Outside the scan set: `1GPrHBrbFjzGVTwA4P4y5QnaDhd3GCYU5x`: **0.00003870 BTC** in 7 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 95, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `bdc5121446fd203abbf0e4d13fe99594dc3dc4c1cb95504feb459e8982d923be:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0ce08c3177d06d6ddff6ac109571c24c287d4b7f0081c03d152d19861ea14ba2:0` (0.00000548 BTC), `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:52` (0.00000588 BTC), `239cfce453bd562b3cc820e4bb9178fe4816bc73ab62292f33088d1893b1a3ec:179` (0.00000547 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:15` (0.00000547 BTC), `a66b0e20ca318ff84dd5da4c099fb9bcaee60bbc2da637b912bfb73345ffc9e9:257` (0.00000547 BTC), `eae4537e85ef54cb20408a385115f0cf88090f27609d4fa0f384b4aa633999a8:255` (0.00000547 BTC), `ed69cda90538a919920dfba951e7fbb7d108bf0883ec80295a1e9c6cf88b0815:363` (0.00000546 BTC)
96. p2pk script `41041a24b5639c12b2b0a612011eb780…f4053fac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_f5d9ec6cb184a6a1`
   - Outside the scan set: `1AqC4PhwYf7QAyGBhThcyQCKHJyyyLyAwc`: **0.00003911 BTC** in 7 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 96, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `e1cf3476234d8446653ad52a8939ed792003eefdcd0e897319ab9d2cb4c14c8c:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:6` (0.00000588 BTC), `239cfce453bd562b3cc820e4bb9178fe4816bc73ab62292f33088d1893b1a3ec:183` (0.00000547 BTC), `3669f9a76c971f80d8c489d869b6b990a0258ce371c0785e35d1728e856b4f51:0` (0.00000548 BTC), `a3eaeace8d2cde3024d12a98ff129a0a1fe52f45cbe299b6024a6556cc73dea0:1` (0.00000588 BTC), `cd9184359d7cce8fd56e293f753b8ddef4fa80711e850586107973eff5858d64:167` (0.00000547 BTC), `eae4537e85ef54cb20408a385115f0cf88090f27609d4fa0f384b4aa633999a8:397` (0.00000547 BTC), `ed69cda90538a919920dfba951e7fbb7d108bf0883ec80295a1e9c6cf88b0815:337` (0.00000546 BTC)
97. p2pk script `4104e869b280ddc2eb25995d46264e9b…e84173ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_f6e328d86556b368`
   - Outside the scan set: `1BwWdLV5wbnZvSYfNA8zaEMqEDDjvA99wX`: **0.00002776 BTC** in 5 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 97, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `5ed287fa7b07229b53b15c6ad95ab49c1c222aa0fcfa2dd6603fa8492fae54c6:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `5c993b296e513f92e140f5cb2ffaba586601f1d17d7415fe5783c129315c52a6:0` (0.00000548 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:37` (0.00000547 BTC), `c74d59ef2de2029bc5f45d74673f05e743ceab463c1685ae72e33bd0527b9d80:24` (0.00000588 BTC), `e3f39b45038c81cda6388b29d3eabf670f85746a8fe784b0b51d30637184c10b:329` (0.00000546 BTC), `eae4537e85ef54cb20408a385115f0cf88090f27609d4fa0f384b4aa633999a8:85` (0.00000547 BTC)
98. p2pk script `410494a494a15a35b0fb7d69d03e1a08…64ac24ac`: **50.00000000 BTC** in 1 unspent output
   - Key group `kg_feb3e2fe15d121ea`
   - Outside the scan set: `1281ZBYNe7qJGMsGgHL2YgUEEFwCdXQwBq`: **0.00002229 BTC** in 4 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 98, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `fe9ccc6c8b44c67ab170135d4148d6424e748f7549547d8174d59b5127df0102:0` (50.00000000 BTC)
   - Unspent outputs outside the scan set: `0dc9878452ff8c64a9b95210141bd80fe85ce9ef33d3bbdf118a0a077a5a6a90:40` (0.00000588 BTC), `810fca2a7e0feee7c940117d684c320791887ec02e4cf01d87bf6e2214c45b80:169` (0.00000546 BTC), `8eeacc40538b094b17f2e278dd53a2f6f68e7126ee81bff0ea3bec2fd9a42f66:451` (0.00000547 BTC), `9f7bd35a00b40729decf31fa9a8640c546b26f7035a830a86cb7c22e98dde6a2:0` (0.00000548 BTC)
99. p2pk script `410411db93e1dcdb8a016b49840f8c53…b412a3ac`: **18.00000000 BTC** in 1 unspent output
   - Key group `kg_786929a9e558952c`
   - Outside the scan set: `12cbQLTFMXRnSzktFkuoG3eHoMeFtpTu3S`: **0.44412447 BTC** in 138 unspent outputs
   - Reasons: `P2PK`
   - Plan: `sweep`, rank 99, to `p2wpkh_fresh` (`EXPOSED_AT_REST`, `OUTSIDE_SCAN_SET`)
   - Options: `p2wpkh_fresh` (standard, exact): 1 transaction, 155 vB, 1,550 sat; `p2wsh_fresh` (standard, exact): 1 transaction, 167 vB, 1,670 sat; `pqb` (nonstandard, vendor): no size; `p2mr` (draft, estimate): 1 transaction, 167 vB, 1,670 sat; `p2mr_shrincs` (research, estimate): 1 transaction, 167 vB, 1,670 sat
   - Unspent outputs: `828ef3b079f9c23829c56fe86e85b4a69d9e06e5b54ea597eef5fb3ffef509fe:1` (18.00000000 BTC)
   - Unspent outputs outside the scan set: `0120f1df1117007b68f753da2f4f0efe61ea35b3122e46203fd0b0f4df71fe69:2` (0.00001000 BTC), `02344506944d59266b83b4d489f944308a21a306d5eadabfff51983d5611394a:0` (0.00099887 BTC), `0259713cf98049818691cfa9bf8628823a3eae437e3287ce4896ad3871f65c89:1` (0.00002580 BTC), `05fbc003d85387e7b533fa1204fef8f95d7a5d166265d010dfb8fac71e154df1:0` (0.00001501 BTC), `077303e26bb8012a49dbfb2970c1a4d8376493f75f1d53df951fe6f80068b393:2` (0.00029700 BTC), `0841452a3006f3380212cbcc750a7c617ef6e62af4c751c05f2d6bb72742ef24:0` (0.00000546 BTC), `09e1e23f3f63c288e64d370b33062e4f6164553d3d1b09909cd4e391692b136b:0` (0.00000570 BTC), `0b49e4e83c75005c9863ab868fe7d548451f38095ac79c3304ff012a815ca451:0` (0.00010000 BTC), `0d03eb1e3d6d34638e8fd0e250090f980fc8b94ecf7a6ddeb2111c0bb917a2ae:0` (0.00012073 BTC), `0fc8aa8f0cf52bae75c17167ad438a6e9a6f9c72b35991d6a5efbc9a050b6d60:0` (0.11000000 BTC), and 128 more in the JSON report
100. p2pk script `4104fd024595ebaa7a83bd672cd7d59e…be0da6ac`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_8c247b47ae4436ab`
   - Outside the scan set: `1AiBYt8XbsdyPAELFpcSwRpu45eb2bArMf`: **0.00000588 BTC** in 1 unspent output
   - Reasons: `P2PK`
   - Plan: `none` (`NO_UTXO`, `OUTSIDE_SCAN_SET`)
   - Unspent outputs outside the scan set: `c74d59ef2de2029bc5f45d74673f05e743ceab463c1685ae72e33bd0527b9d80:4` (0.00000588 BTC)

## Codes in this report

- `P2PK`: the script is a public key followed by OP_CHECKSIG.
- `MULTI_UTXO`: two or more unspent outputs on one key. The first spend shows the key for all of them.
- `EXPOSED_AT_REST`: the key is exposed at rest. Move the coins to the target.
- `NO_UTXO`: the group holds nothing at this block, so there is nothing to move.
- `OUTSIDE_SCAN_SET`: the keys of the group also hold coins on scripts outside the scan set, which this plan leaves out. Scan those scripts too, for example with the descriptor of their type, to plan them with the rest of the group.

## What this scan cannot see

- `spend_only` means that no reveal was found at this detection level. It is not proof that nobody knows the key.
- At detection level 1 a key is found on chain only where it was shown by a script of the scan set or its sibling scripts.
- Coins of a key outside the scan set are found only on the P2PKH, P2WPKH and P2SH-P2WPKH scripts of its key hash, or of the key of a P2PK script.
- Unconfirmed transactions were not read. A key shown by one is not reported, and an output it spends is missing.
- Keys given away off chain are known only if they were declared.
- `unknown` is never a sign that an output is safe.
