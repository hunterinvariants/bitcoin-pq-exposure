# Exposure report

Chain state at block 979092 (`0000000000000000000083fa27bd294454151546c033bf9d97e6be7ad323a632`), read through the `esplora` backend at detection level 1. Specification 0.4.0, scenario set 2026-12.

## Summary

| Class | Meaning | Key groups | Unspent outputs | Value |
|---|---|--:|--:|--:|
| `at_rest_by_history` | The key has appeared on chain | 40 | 0 | 0.00000000 BTC |
| **Total** | | **40** | **0** | **0.00000000 BTC** |

**Exposed at rest:** 0.00000000 BTC in 0 unspent outputs. The keys of these outputs are already known, so an attacker who can derive a private key from its public key does not have to wait for a spend.

## Accounts

| Account | Scripts used | Scripts looked up | Gap limit |
|---|--:|--:|--:|
| `acct_a829a399a7e73ff4` | 40 | 83 | 20 |

## Declarations

- `XPUB_SHARED` for account `acct_a829a399a7e73ff4`

## Plan

Registry `2026-12`, feerate 10 sat/vB. Sizes and fees are upper bounds: every signature is counted at the largest size a standard signature can have.

| Action | Key groups | Unspent outputs | Value | Transactions | Size | Fees |
|---|--:|--:|--:|--:|--:|--:|
| `none` | 40 | 0 | 0.00000000 BTC | - | - | - |

- 40 key groups exposed at rest hold nothing now. Coins sent to their scripts later are exposed as soon as they arrive.

## Key groups

All scripts of one key are one key group: a reveal of the key exposes every output in it. Within each class the groups are ordered by value.

### `at_rest_by_history`: the key has appeared on chain

40 key groups, 0.00000000 BTC. Long-exposure attack: affected. Short-exposure attack: affected.

1. `bc1q22mq4ml9m8y5hptn4qmcj3r9aywgzkspvu0ygc`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_00a16f7b058acf2f`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `c750fbfeb025d74d6e58afd78c7508bfbd6ec759b0fe3cfc07691208d3251fc3` in block 799078
   - Exposed since block 799078
   - Plan: `none` (`NO_UTXO`)
2. `bc1qrz46a4gt0sghvvyt4gy5kp2rswmhtufv6sdq9v`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_1606bbaa62099837`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `20f49e444a0b989dee5e5564a3428cda9e0c02d9ba6d29c3a6d387fe79ab2dc6` in block 720708
   - Exposed since block 720708
   - Plan: `none` (`NO_UTXO`)
3. `bc1qyz8kumx7yr33tfymev6f0ttgrncvmpxtqgr7z0`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_1e0b56b84f0fd190`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `bda5d0b96e4e3c8e55b1bded3bcf80a715712c506105d87168383f5ff7caf793` in block 923733
   - Exposed since block 923733
   - Plan: `none` (`NO_UTXO`)
4. `bc1qzsyz2kyt838yc0f8j9j6evrdufu09ze3gjypxk`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_23a8550b0a8461c8`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `b26032c04a277339a77725928d63c0535719bd8dcea5dcc0078c3fa67d87c842` in block 853089
   - Exposed since block 853089
   - Plan: `none` (`NO_UTXO`)
5. `bc1q8c6fshw2dlwun7ekn9qwf37cu2rn755upcp6el`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_2564829f057b29aa`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `c9fe41e18ba7f97e413a63e0ca1a8ed3bf550670a70417de8851ba5c0f530e5d` in block 718069
   - Exposed since block 718069
   - Plan: `none` (`NO_UTXO`)
6. `bc1q4fxs7lhw70m7nn7u6hqsa0glyt045ls5vdl6hs`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_2da9a59ea85928b5`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `28a9123eb7e5a88eed19476af002a3b14ce47beeb8c02646c0534bb9c9fc46e8` in block 719087
   - Exposed since block 719087
   - Plan: `none` (`NO_UTXO`)
7. `bc1qrmxgay29sg36z4fjkgzqfjtar0xuztpnkatckh`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_3f6371bae1b299ac`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 1 of transaction `4b23fef0c10fdc1b618593cab2d858c1eb3970772f30d4a44b1ac6bc929f1068` in block 850688
   - Exposed since block 850688
   - Plan: `none` (`NO_UTXO`)
8. `bc1q5nlgay52lh6segw8cmsxu2x0kgfphf57a00fd9`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_44d74dadb681eaf1`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `b90eaff564d170f076d48b4272304d8f2285afa59e3ba23855041d529b27941c` in block 925129
   - Exposed since block 925129
   - Plan: `none` (`NO_UTXO`)
9. `bc1qgr7f3jfuzhpe45h3dnqxxjr3ml0de4ad2w3ysd`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_44ed3d29f81b16ea`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `2bef7538cb2e56cfc307d568e476d88d2db592cafd7ee4bd451733801b09d52f` in block 718447
   - Exposed since block 718447
   - Plan: `none` (`NO_UTXO`)
10. `bc1q2q04566wllnzvl73x2a3dwdk8ga2xukc6ez47h`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_4bd37c1dc78abcfb`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `472afffe7818815a202e5b6d48d419c2837ff98048b76f1b3d03360cb45fa8f3` in block 925673
   - Exposed since block 925673
   - Plan: `none` (`NO_UTXO`)
11. `bc1q8jkgp7wyyc47h5fj83y3pc5r2n24u6thcdxe04`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_5030b8d07dca64d7`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `fa78c1fb88eff55a4edf7fd758aaa22ab882362f37999f8f9d43e6b0f634962e` in block 964105
   - Exposed since block 964105
   - Plan: `none` (`NO_UTXO`)
12. `bc1qp59yckz4ae5c4efgw2s5wfyvrz0ala7rgvuz8z`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_5dfdf22542a887b2`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `SPENT_SIBLING_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 1 of transaction `e2af6479b2ac4e0c515b4e2d89ade68a18179dda948e4c37f0ea9a2024107541` in block 662906
   - Evidence for `SPENT_SIBLING_SCRIPT`: input 0 of transaction `04d552fdcff328bd935054a9866e164b913f4c181b5eb6855c6fba5e7eea349f` in block 931768, which spent `12Bx82ZNx4sZVRfHcBDyEYEevnfSyeYBfG`
   - Exposed since block 662906
   - Plan: `none` (`NO_UTXO`)
13. `bc1qfp32zz2wenptc9nvu7v9qedhf8vdkufljq8qzx`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_649adb77e50bb4ad`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `9f3e90d36c37cc5025dce7a3fedabcace7e6391470642e148a4927ba268b47e4` in block 947623
   - Exposed since block 947623
   - Plan: `none` (`NO_UTXO`)
14. `bc1qut5hjrs2l8lxk5rrmt9a0s0z9237h44szk0fyr`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_652f722066f6ccf0`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `a69c360c7588a96b92a8d0858b5852c097e84da1cd1607f014937185e244d571` in block 803662
   - Exposed since block 803662
   - Plan: `none` (`NO_UTXO`)
15. `bc1q0tdmtp8kf2hk6hfh2xxd2e276tzur85pgps9au`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_65e6de646a787945`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `001a40654d0eaa62cf016f88613ae9c182440dc25d2cd27f1e4b2a7ee2e27574` in block 963966
   - Exposed since block 963966
   - Plan: `none` (`NO_UTXO`)
16. `bc1qf60uv69k0prrdxkpmh94u9cwmkpkl0t0r02hgh`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_669f3d899c00b7c4`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `96021da39010ce18684c844c610b54490f8162450aafd94bba6ad0909ad1b4be` in block 721967
   - Exposed since block 721967
   - Plan: `none` (`NO_UTXO`)
17. `bc1q990czzvkezpdypzzdfukw00dlm8rayerq67dd0`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_66b174a78cd73df6`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 1 of transaction `4a62230ed89f1298fe597f1b67e4613eadd89c7857abae9a45f777f8fb9dadf6` in block 892423
   - Exposed since block 892423
   - Plan: `none` (`NO_UTXO`)
18. `bc1q27yd7vz8m5kz230wuyncfe3pyazez6ah58yzy0`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_6cb59fa1de513182`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `1d1a4ceb9979076ae1d7a5f2705a491e23b610d45ba0872460e744dc01ef5d11` in block 721655
   - Exposed since block 721655
   - Plan: `none` (`NO_UTXO`)
19. `bc1qkhslxah97xmmckp2qj3re0z8sry4pagm08s56x`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_81dc0ad41f7ea4f0`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `1f2e531315036eddfe55569ac5e913ec7e720cd5fad9912ab358c8551762dda4` in block 860181
   - Exposed since block 860181
   - Plan: `none` (`NO_UTXO`)
20. `bc1qnjg0jd8228aq7egyzacy8cys3knf9xvrerkf9g`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_82a463e8b2543e34`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `5a5947e08a64c25ec92bdfd5ff1dda2ad079ba85ac41536b1ed468f29de736db` in block 664033
   - Exposed since block 664033
   - Plan: `none` (`NO_UTXO`)
21. `bc1qy62dyq937vfjr5e8tj3ltx7zc6fw958tmvqa5l`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_836a7713e5c093c5`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `f02de76842b564c7729574b8d17bf4b840db56859012b787e8eccaf41ec6cfc4` in block 723768
   - Exposed since block 723768
   - Plan: `none` (`NO_UTXO`)
22. `bc1qgtus5u58avcs5ehpqvcllv5f66dneznw3upy2v`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_854913005530f072`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `e3999769b0762426bd16bb9a56f94119a517efaed57a3c8314a96e1da482a51d` in block 720037
   - Exposed since block 720037
   - Plan: `none` (`NO_UTXO`)
23. `bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_8a0774acb07f01db`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `SPENT_SIBLING_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `0138cafe28dca21d8fff257865115f16675c1f424df17765e8b7d412671d7ba2` in block 909745
   - Evidence for `SPENT_SIBLING_SCRIPT`: input 0 of transaction `59f59e5264fcf4913813266515b7d73968556e7edbe25223070f0dccc6d10777` in block 719378, which spent `1JaUQDVNRdhfNsVncGkXedaPSM5Gc54Hso`
   - Exposed since block 719378
   - Plan: `none` (`NO_UTXO`)
24. `bc1qd30z5a5e50jtgx28rvt64483tq65r9pkj623wh`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_a06561fda44c4cf0`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `bba5d564a8821f8dac4bab82094dd7c69019e8f68df4296b4b4af4a0f3d5e572` in block 718674
   - Exposed since block 718674
   - Plan: `none` (`NO_UTXO`)
25. `bc1qhxgzmkmwvrlwvlfn4qe57lx2qdfg8phycnsarn`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_a6c2a2669fe53dee`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `7c0f97fc920c6b64a10121d41e9c0520061aaf09302511454f06641d4b4a9445` in block 717702
   - Exposed since block 717702
   - Plan: `none` (`NO_UTXO`)
26. `bc1qerhm9gq6e8gfespketn85mynlp5hzdsuqqal0d`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_a905225a2982a26c`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `e35afdd0710d0604b33a79f79b0ee689834c0f43460a2a05b3a4e5f90a406f35` in block 854365
   - Exposed since block 854365
   - Plan: `none` (`NO_UTXO`)
27. `bc1q7ynxq7vj5uevr243zalsyguttmn636wh7dkml0`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_ae74ff9612a27e1d`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `5666cdc528467ac0566a8d356105a636f0c55437cf2083d33185b362735108e7` in block 799073
   - Exposed since block 799073
   - Plan: `none` (`NO_UTXO`)
28. `bc1q8txvqq8kr0nhkatkrmeg7zaj45zpsef2ylc9pq`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_b3b67bc3f2a31b3c`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `2a4a603fcd3ac8ae856a726516a07ef7cf250968bbf62c146f88489e92b99620` in block 719042
   - Exposed since block 719042
   - Plan: `none` (`NO_UTXO`)
29. `bc1qm97vqzgj934vnaq9s53ynkyf9dgr05rargr04n`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_c3332d8963d37766`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `1604909adccbd9bbd7c92c4ee8a7152caea8058a1f5380453a98186979358809` in block 666542
   - Exposed since block 666542
   - Plan: `none` (`NO_UTXO`)
30. `bc1qa7h7t5pls8m5s6jx50kz8ear6qv6vgmekfvqd4`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_cbc140c0ae256058`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `e9985e3fe6c3d5357369e00ca88b77b8436083f70a05294a1ad3bb905f557c37` in block 855555
   - Exposed since block 855555
   - Plan: `none` (`NO_UTXO`)
31. `bc1qgl5vlg0zdl7yvprgxj9fevsc6q6x5dmcyk3cn3`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_d2dfba2532840dbb`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `SPENT_SIBLING_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `e2af6479b2ac4e0c515b4e2d89ade68a18179dda948e4c37f0ea9a2024107541` in block 662906
   - Evidence for `SPENT_SIBLING_SCRIPT`: input 0 of transaction `8f072d21430c68b8f75acd48f166d666e9f3f52df661a74e8622f395cba50bac` in block 931771, which spent `17ZDsck7dRdhVvnYfANNnSv522xhsDPJMd`
   - Exposed since block 662906
   - Plan: `none` (`NO_UTXO`)
32. `bc1qzlf4ug5zas4ywhdfy2acjd5fqp98gwy7eupkus`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_d8351324f4207e47`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 1 of transaction `b26032c04a277339a77725928d63c0535719bd8dcea5dcc0078c3fa67d87c842` in block 853089
   - Exposed since block 853089
   - Plan: `none` (`NO_UTXO`)
33. `bc1qxr4fjkvnxjqphuyaw5a08za9g6qqh65t8qwgum`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_dec63453cdba1990`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `4624c56706dd5c59ac95fb79babee2930fa2d6a9c980e26d0fbba0a26cfec5e5` in block 718291
   - Exposed since block 718291
   - Plan: `none` (`NO_UTXO`)
34. `bc1qtet8q6cd5vqm0zjfcfm8mfsydju0a29ggqrmu9`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_dfe8099ae7fa5c7b`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `11df6f007da9fdb62e4bdc05b164881e08f0bfcd5d40337476ce7535e404b3e7` in block 716079
   - Exposed since block 716079
   - Plan: `none` (`NO_UTXO`)
35. `bc1qa47zdjm62q238yed4q5wugtrxl08xy6h73axwn`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_e319dd69aab5bbaf`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `b67a8b77dc13e41fc985ff46cfe2de6e594dea36ac10680e795171083200ad3e` in block 851510
   - Exposed since block 851510
   - Plan: `none` (`NO_UTXO`)
36. `bc1q7kv2wwzgh2zej88ywrjvnpvmqy2emefc8ar3za`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_eb45290488edb1ca`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `1e117c200c30cacf341e35e979f2ebcc795f56fdc758508635f258dbe4164635` in block 720377
   - Exposed since block 720377
   - Plan: `none` (`NO_UTXO`)
37. `bc1qgpwuwm334d2qlt2rr5nrc0van2lt6ax7h3r3km`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_eb5cc27161f2db8e`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `3504428dbc5760dd6eb6fb510438c2082860dff4aeb838187f83d5bf3c70afb6` in block 946791
   - Exposed since block 946791
   - Plan: `none` (`NO_UTXO`)
38. `bc1qncdts3qm2guw3hjstun7dd6t3689qg4230jh2n`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_f1ba17235186bb3f`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `9f3dbe0da718398178955cbe386813f8f6ed709f525fb5bf2885ba3545276ed3` in block 718069
   - Exposed since block 718069
   - Plan: `none` (`NO_UTXO`)
39. `bc1qnpzzqjzet8gd5gl8l6gzhuc4s9xv0djt0rlu7a`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_f68e0f56963e47c1`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `41ebc06b00370741a193b11bfd19964dfdfe520ea4e603c2bf61ecb7abd1370e` in block 666309
   - Exposed since block 666309
   - Plan: `none` (`NO_UTXO`)
40. `bc1qgswpjzsqgrm2qkfkf9kzqpw6642ptrgzapvh9y`: **0.00000000 BTC** in 0 unspent outputs
   - Key group `kg_fba562fda899591e`, account `acct_a829a399a7e73ff4`
   - Reasons: `SPENT_SAME_SCRIPT`, `XPUB_SHARED`
   - Evidence for `SPENT_SAME_SCRIPT`: input 0 of transaction `3e9d3acd5b4e11d8a2f460b936e28669d25cb7ae9dd99b066960eb0d7c058ab8` in block 718071
   - Exposed since block 718071
   - Plan: `none` (`NO_UTXO`)

## Codes in this report

- `SPENT_SAME_SCRIPT`: a confirmed input spent an output with this script and showed the key, or the script behind its hash.
- `SPENT_SIBLING_SCRIPT`: a confirmed input spent another script of the same key hash and showed the key.
- `XPUB_SHARED`: declared: the xpub or descriptor was given to a third party.
- `NO_UTXO`: the group holds nothing at this block, so there is nothing to move.

## What this scan cannot see

- `spend_only` means that no reveal was found at this detection level. It is not proof that nobody knows the key.
- At detection level 1 a key is found on chain only where it was shown by a script of the scan set or its sibling scripts.
- Coins of a key outside the scan set are found only on the P2PKH, P2WPKH and P2SH-P2WPKH scripts of its key hash, or of the key of a P2PK script.
- Unconfirmed transactions were not read. A key shown by one is not reported, and an output it spends is missing.
- Keys given away off chain are known only if they were declared.
- `unknown` is never a sign that an output is safe.
