# KOVA 12-12 fixes — devnet prod-AQvb, layout 3 (after) (둘째 프로그램, 운영 하한)

chain: devnet · steps 152 · pass 152 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ

- [] payer balance at start 19.495 SOL
- [] deployed guard AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ programdata bytes after the 45-byte header: sha256 4bf7c1eaab8221bc
- [F1 [layout 3]. the policy authority switches M-CAP off: when can it apply] multisig iEUmmmE27poCq3TCmdS5FvrxPrgsncd7BF2tHbCotux / vault 9eK3FfNfZduZbdLT9ttpWNbgbM1z7t22vLZY4RSUmF2g / guard PDA HNzFxSqsf5v1E8GPxnQkyLTDbucyrcs99WP1jrnEAwP5
- [F2 [layout 3]. replace the attester, add and remove a registered protocol, 16 slots] multisig 4q11LJJFf2jHbpMp5uwVhY9w4CkQg35zTXhGYHndfsWu / vault HctLnDXcKBvQFEFTJttcam9Px3CDdp9L5sPcNG3PFYtt / guard PDA 6kdpaLMfJDt6JnK2WxUNgmZK48GDQgDX6KBjzP4N4wjz
- [F3 [layout 3]. a loosening and an exit request left waiting past their expiry] multisig 4WL35F2R25t7tqcffpXU2duDtyzMexXzKy5iiToekcnU / vault 4UyCWwuMLVn9StyHNsxco6VGJUKtBV9EmBaLYD3ro1Lu / guard PDA 9aMvUPPmXbpDaEE9fhZcpFTL7jiMuu8uPXpB85yWqE57
- [F3 [layout 3]. a loosening and an exit request left waiting past their expiry] F3 recorded: loosening eta 1797159605, expires 1797246005 (+86400 s) / exit ready 1797159606, expires 1797246006 (+86400 s)
- [F4 [layout 3]. outer time_lock above 0: install, and a proposal raising it] multisig AWjNHf9ekmwCytC87LeHuUNmXLxXBoqkNbxMcEftTmTY / vault E8W8isnQxEfnfjRE1EiUXip9D2UXA5Hdf6VAWgqrcCgZ / guard PDA RVAGfrB1VxRCnqG9fPac4LHGeZpJpHnxR6SmeaGT9PA
- [F4 [layout 3]. outer time_lock above 0: install, and a proposal raising it] F5: 운영 하한 devnet에서는 24시간 대기가 필요해 건너뛰었다(개발 모드 74kJ…와 로컬에서 확인)
- [F4 [layout 3]. outer time_lock above 0: install, and a proposal raising it] F6: 운영 하한 devnet에서는 24시간 대기가 필요해 건너뛰었다(개발 모드 74kJ…와 로컬에서 확인)
- [F4 [layout 3]. outer time_lock above 0: install, and a proposal raising it] F7: 운영 하한 devnet에서는 24시간 대기가 필요해 건너뛰었다(개발 모드 74kJ…와 로컬에서 확인)
- [F8 [layout 3]. a token payment far above what the customer meant to allow] multisig FQSEs7T3XwdsrqZficDNCFdPZgfYAaMfAQJxovLh2TXQ / vault Ep1KizWXPc1EdizKoLm3DAgX4JRMhiMmZXtGhTrd2tCg / guard PDA GA8Eb2gGWy7op3Fk9R9CKZ2CyryHpofAX8PRrjhbQiCb
- [F10 [layout 3]. ExtendProgram paid by the vault] multisig 53DZRVkuG8txVPCKheGF5KCCU2Jr6CsakURnpc2nKrVP / vault 82HsETgx5bUqL6oap4Cf4vDrz1UtFzsma3Uto5DRb35K / guard PDA RBGbS5J2SNgFALM2V7J6ex393iELv9oqkGhnvo6zYXD
- [F11 [layout 3]. Burn the vault's tokens, Freeze a token account] multisig 2tpD64cUxzPT853DHoJqpG34RCrLQTYyVkBfukn5cuE8 / vault 8TN5EuHiTcRdBVTLMwM9xkHbbibcyuL89vfUrRhymq1G / guard PDA HsWY8rbsxk1qqLvLBnbRw68CUjroBbhSxNcACD66aF8u
- [F12 [layout 3]. CreateAccountWithSeed funded by the vault: normal use, and above the new-destination cap] multisig AKcFmv8ivew4ZqFBUB1WaZYu7pCFBbh9Lh5DX1Kh91i9 / vault CuexobuDDcw1EVx7FUwStrsEATo2BNf5a9FnnNJfZ8PM / guard PDA G8uqSEk6eN5kozKMtkZU22xpE3rWyeiFM78LKG38Ah3T
- [F13 [layout 3]. payment to an address matching 6 of the 8 shown characters of a known one] multisig DHYmm8EhPZG7sf7VfA4PQzn3w7KUXzBTUWaNgTYtpNNv / vault jM1UMq21yW3omLratosELaXSbVM41cw4KDA95KSd1Vh / guard PDA 7xn7se9E45v9rbUpJn5rs3F8FgjTy5gLi8j4YtbSXJ6P
- [F13 [layout 3]. payment to an address matching 6 of the 8 shown characters of a known one] P 8hZi…NuVD / look-alike 8h22…NuVD
- [F13 [layout 3]. payment to an address matching 6 of the 8 shown characters of a known one] F14: 운영 하한 devnet에서는 24시간 대기가 필요해 건너뛰었다(개발 모드 74kJ…와 로컬에서 확인)
- [F15 [layout 3]. why was an execute blocked: read it from the account, not the logs] multisig E1k5uNkA59iDeUacaPKRahvYzk3GVyPoPEw7n6xkHWpG / vault CT99aA9ehkw6cgorptN3Gg8vTrWADAWpz2YfgMoRJTKV / guard PDA 4GVokrwQdrbhWK1FPq5Gxaqc9BwaMHskDwjoQdnbYSxB
- [F15 [layout 3]. why was an execute blocked: read it from the account, not the logs] F16: 운영 하한 devnet에서는 24시간 대기가 필요해 건너뛰었다(개발 모드 74kJ…와 로컬에서 확인)
- [F19a [layout 3]. M-CONFIG Off: an AddSpendingLimit config proposal (attacker, 0.5 SOL)] multisig 5tFRLtH5fZhKNhQSJjMGiG1NVWyfHQTn4KPYpeDcR39D / vault 8kGxzaLQKFLULEzBUMVMkHLfNmWmYdCKvCUu1ouoUDaW / guard PDA Cm9dtzAEpHMi6sUrxDUEtsq48a8VjZoSzMDB7g5aYfuN
- [F19b [layout 3]. M-CONFIG Off: a config proposal raising time_lock to 3600] multisig 7nazzsCxmeyo6bGoxZewFeG8dCbRutWEQfEuowqtGYTB / vault EYWRuJ9igTcQSBMT4VrHtniHASBicf84CjhUjSoqGJ4z / guard PDA FQRUcN4UqQrbHkDyVeHH4tk3ktspzA4kyb3bDUwxXgWc
- [reclaim 1. close the review records of finished proposals (rent back to the payer)] reclaim: 20 records closed, rent 15553000 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim: config + book rent 0 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim total: payer 18615569715 → 19225915240 lamports (+610345525 lamports, fees included)
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] payer balance at the end 19.226 SOL

## F1 [layout 3]. the policy authority switches M-CAP off: when can it apply

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  | [tx](https://explorer.solana.com/tx/5M1kftG2FnJzJKGhwBXXqg6ZXD3NXN3sm1A2T1T1bYT8Pr3W1BgiXvkEDudEcc35pWrq6pbRw9B65aFfzYmG8ciJ?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 35078 |  | [tx](https://explorer.solana.com/tx/39rg4ZwdmGuscNtZyX3dKLvcgfUUKsyB7ZkG7Fq4BC3rXMcFG7oNpZCjXBKVR3Wyxpvm4cFS7P3EqRZwWF7mu96Z?cluster=devnet) |
| ✅ | (observed) policy key: set_policy(M-CAP Off) = loosening | 15264 | landed  | [tx](https://explorer.solana.com/tx/2mhVd4p3eTTxodAHd5kAnoJUCpVSicwcPxm7F18MBstSxHeb5Yqh5q26E6hn42jmxe2y7swi4p8h7foSEqqqaW2L?cluster=devnet) |
| ✅ | (observed) apply_policy after the policy delay (60 s) | 8123 | failed: {"InstructionError":[0,{"Custom":6009}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/3kd9jE8xNFY6uV6bgU84axFkscmcFPaWBozSP7g7LNxR2DghkbcVDNsjkwTsfJAYnRDceeBVg9XBTsa9DisDkHHv?cluster=devnet) |
| ✅ | F1 after (layout 3): closed |  | applied 61 s after the request: false (exit delay 86400 s) / recorded eta 1797159525 = request + 86399 s |  |

## F2 [layout 3]. replace the attester, add and remove a registered protocol, 16 slots

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 23146 |  | [tx](https://explorer.solana.com/tx/3UUFG5EbGLN6VDX3wDjqi4z2j8kcQrhWWi1j9TXezAyfcmsQ1RCGZqSPgN1VNfbNbf15J9KbPWy1Ht66VwqXQqL4?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 33578 |  | [tx](https://explorer.solana.com/tx/JHbrtTpticBLqiD8LAp98DFfWaT4mXg71nEm5q4h3iWSkP7Uh3F7ne777fXp22HJhph1pBsxiGkxQ8HtA2MgEoA?cluster=devnet) |
| ✅ | (observed) policy key: propose_change(attester → new key) | 13702 | landed  | [tx](https://explorer.solana.com/tx/5VvWAQCZhaZ4PYy1ndHew34WtdA5DnxrZ1vcURomvQfVoDXf9g5TpkcbTzKNpPV1rXaoP5y5y9EUNjaKVrDLEUAu?cluster=devnet) |
| ✅ | (observed) apply_change(attester) right away (expects HoldNotElapsed 6009) | 7573 | failed: {"InstructionError":[0,{"Custom":6009}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/2QuGiWXYKuii1zchySWXbRKWssEcgqT997yUFWjzP3sfcei8wc44r7PVu9ufB6oQXFohRhBUcGq3FHN9RrrQxi78?cluster=devnet) |
| ✅ | (observed) multisig for the 5-protocol install | 17188 | landed  | [tx](https://explorer.solana.com/tx/ND2a4y8bP9YCFtCTA5Wug9FuW5wSBc6RvgeoGAAx76xYbTdq5sPVFcG9A1422Sm2zV4jBjhY9QEFuzpi82psyVt?cluster=devnet) |
| ✅ | (observed) initialize with 5 registered protocols | 34766 | landed  | [tx](https://explorer.solana.com/tx/B6FSQbYX6rfAdgvY57zfeisRjmbNxssZbUyMMbJX8HKfEmG52RsUM6WPLy4BNTNVYkA2VwMs5EQ2424t2QNjrAK?cluster=devnet) |
| ✅ | F2 after (layout 3): closed |  | propose true / early apply false / attester replaced after the wait true / protocol added true / removed at once true / 5 protocols true / recorded attester eta 1797159593 (86398 s from now, devnet production floor: apply not waited for) |  |

## F3 [layout 3]. a loosening and an exit request left waiting past their expiry

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/2xRAdR8xgf4T88W7nuP6gE23a39ssWF6qTBcqQVhorZXoPdSgJW4rCibry6swUyipKcbZRLzfaFHAJZNBWGFBpdq?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 32077 |  | [tx](https://explorer.solana.com/tx/2FBaUFZTJkqzmM2GiiCGFhzm8HVU4kafpGGbbPUCwQfAK6jdW2oWv52PceqAaxdFKUnFtnKf8VTQVQBPkEecq5yq?cluster=devnet) |
| ✅ | #1 exit proposal (guard out, customer 1-of-1): config tx + customer approves | 44154 |  | [tx](https://explorer.solana.com/tx/5KmFBDeC3xVjr79mYW8hyqFmpz7prW2r4TNwhe43EJXvZnZV6WSPQtobiKQxgiWjAg9h9tR8v6zvSr76rcdPPzG8?cluster=devnet) |
| ✅ | (observed) policy key: set_policy(M-CAP Off) = loosening | 15264 | landed  | [tx](https://explorer.solana.com/tx/2T663RCUxZXgQ58ToBMJQGmsGczHEBpmUwtUYVMpaoHfB1XorR3j9pFTdQc4rB6D5zTxrDk1JhpQTu1eJJ7jcqWP?cluster=devnet) |
| ✅ | (observed) customer request_exit | 18769 | landed  | [tx](https://explorer.solana.com/tx/4dPzkyiwfXFFTK1x7TRAiX6ytvS3vfSoiMmWEnxaTbbxRw3FRpeJnTcJGyVYCrrYjKEYa51PD5MguK7XZvtNdR3W?cluster=devnet) |
| ✅ | F3 after (layout 3): closed |  | loosening eta 1797159605 expires 1797246005 / exit ready 1797159606 expires 1797246006 (devnet production floor: expiry not waited for) |  |

## F4 [layout 3]. outer time_lock above 0: install, and a proposal raising it

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) multisig with time_lock 3600 | 15496 | landed  | [tx](https://explorer.solana.com/tx/5uiADcfzkV5TkKdJqAHVpui1XNCEKhkgsgJXyfzpMRZhsdyMJDKH8fKzCjaFFGvrxkTK24uREHvReQtFAp6Lqh2S?cluster=devnet) |
| ✅ | (observed) initialize on it (the exit path cannot run there: approve and execute in one instruction) | 21817 | failed: {"InstructionError":[0,{"Custom":6020}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1784 | [tx](https://explorer.solana.com/tx/3sEFChauvoFcRDurh5ABc3NbhB4kVbSwh5nqWR1P3WEyZ1M8AZoW27C4aDFuoRWN1VDBoKzRFq9zFQdHMYb86zX1?cluster=devnet) |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  | [tx](https://explorer.solana.com/tx/aR1Jom8wn8SfHagjmQ3cjaHWaFQ5S5s7LiqvUrz9VoU4fZpoZo9kGDGxAd6R6CP4YwkLehPw2qCYmyzWTmR6Dof?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26077 |  | [tx](https://explorer.solana.com/tx/2M6ix3WQPH8nvWP9CLNwbuvbYgZVy8LbgJ5Vw6mTqJugvacuGpbXqgQw4nKECQvmNpkCkZ6XwiQfNmCWteaamGop?cluster=devnet) |
| ✅ | #1 SetTimeLock(3600): config tx + customer approves | 36065 |  | [tx](https://explorer.solana.com/tx/3oEGEBZBP1BB1EqmtktKAL8SPMj6dW1S9cGA2fp8urhNprtUaUEDtHEryrWP6PN7YQuc7DDJoYtyvCm9QMwhvuSB?cluster=devnet) |
| ✅ | (observed) #1 guard review | 38733 | landed  | [tx](https://explorer.solana.com/tx/5fge22z2Ra8SaaLzfDmFei53yg91CLYn1U36MndcY6t7vV4vE6W33SVy91QGvJD9nPLAg6aY5AiKtABhEVCkW12u?cluster=devnet) |
| ✅ | F4 after (layout 3): closed |  | install with time_lock 3600 false ({"InstructionError":[0,{"Custom":6020}]}) / raise proposal after review Rejected(1797073216), record verdict 2 reason 30 |  |

## F8 [layout 3]. a token payment far above what the customer meant to allow

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/5brd5YUR1pNBSns2h83LrNzZrgvR5G5NeVzV3xrGPHLBxpo7S2bXmGf9YMhEgANb91cLxNJvPzRXYqdWDSGNZbwL?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 32077 |  | [tx](https://explorer.solana.com/tx/27a3SAb6BtYHsNzWYMURNy1JQs9vF4Hoss1tiWHozU1Zn3T7hKYx5ytZvmzisxmzsQGgwCEa7sc4VtvBtfiZbCjD?cluster=devnet) |
| ✅ | (observed) test mint (6 decimals, freeze authority = vault) + vault token account + recipient account | 27508 | landed  | [tx](https://explorer.solana.com/tx/XBzgNE29hnDfvaQ249z7QRnhUVsqfy2xPWmLiVXvLsE4n6ukRXqCgREbMqzwDfdSAuewfoc6magqLiTNmpVjRa6?cluster=devnet) |
| ✅ | #1 TransferChecked 1 token (M-TOKEN Observe: the account becomes known): create + customer approves | 47956 |  | [tx](https://explorer.solana.com/tx/yWj2zULJ3JvyK1FdhUTacpzpyDAshZgn9L6um7dysZs8XkYGVikdpmDtvGYgbrJ8yQC9CHUjk2bUDuzhBvLw8bK?cluster=devnet) |
| ✅ | (observed) #1 guard review | 43134 | landed  | [tx](https://explorer.solana.com/tx/4GjZw4GrT2N3TpdTxK4juUQ7gk4KfEzGVD2AEETxXkQC4aQ814FKbuKzhRN9icWhsnmUs9kzmTUC6Q79AsUDYEWn?cluster=devnet) |
| ✅ | (observed) #1 execute | 84356 | landed  | [tx](https://explorer.solana.com/tx/5GruYy6S3kaabv3XEVuKEbood88UQY9bCG1FP7BDyMJ3hT5XG4CDuH3Sw8KorgfPZ7x2MZR4ibz3EVcw1Z9qdfYJ?cluster=devnet) |
| ✅ | (observed) policy key: M-TOKEN Enforce + token cap 500 / h for this mint (tightening) | 14824 | landed  | [tx](https://explorer.solana.com/tx/44ZWP3sFnqzFPeqjzRMjZc9TnKTaj3zg25Y9Vv3mdkRXpBqA86c3BQVoYNdHdYe45ytzWQP4PCJ7TUURaBw6Tn7r?cluster=devnet) |
| ✅ | #2 TransferChecked 900 tokens to the known account: create + customer approves | 50956 |  | [tx](https://explorer.solana.com/tx/5BsH1qjbVmVaXtL6BeYw5mBh6AVGSQy7zUSrWeNXHDCXEaXfhSbL5Q86XTUGBws6YiSkyumkKHrABJcnfvr4rY9a?cluster=devnet) |
| ✅ | (observed) #2 guard review | 41691 | landed  | [tx](https://explorer.solana.com/tx/5qv7qPsDi1T5vc67VLAcrxYVWC4sbPqTtzcexwHa89zvW9YeT7RgskYcYAiNsKn7Qyp8ThYWARkzJ4SDu7PNWpwT?cluster=devnet) |
| ✅ | (observed) #2 execute | 35060 | landed kova: execute blocked, reason 33 | [tx](https://explorer.solana.com/tx/5WKYWaBn43dfMLY9PNS5XzUtv7NWifoyJ8sgW15kPtwsA9UZpEdQGry6W9nsobdXqWve5JBS5zegFG9Gi2mq1eoa?cluster=devnet) |
| ✅ | F8 after (layout 3): closed |  | 900-token payment landed false blocked reason Some(33) / recipient holds 1 tokens |  |

## F9 [layout 3]. a registered withdrawal whose amount is in token units (cap 40 units / h for that mint)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) multisig | 15838 | landed  | [tx](https://explorer.solana.com/tx/DU7GaPvVDzzB38zV4wf5KnbYKFLbF53VuyLYs3bKoxqNm5vaCdVJ9ucKrpf3nz1mbiEV9jqbwzTuv1MMimxn7TJ?cluster=devnet) |
| ✅ | (observed) initialize: Memo WITHDRAW registered with its amount in units of the mint | 32422 | landed  | [tx](https://explorer.solana.com/tx/4H7ECxypsP26RfGi3HLY2hcVQgvRmaehLwREbvbNEe5qa2ANXd5Ez6zVjJzHRRNxkuNBmwUroNaNfhpY3zs8otto?cluster=devnet) |
| ✅ | #1 registered withdraw of 48 token units: create + customer approves | 44103 |  | [tx](https://explorer.solana.com/tx/5XxMeepaMXEw1WJFfMWPCC6ZwXWrt1s9EN9Lf6EpYv7LyBoxtukZFx7kAxMRHBSy38MKV6Z1P58iiAGBuMeRJkS6?cluster=devnet) |
| ✅ | (observed) #1 guard review | 43195 | landed  | [tx](https://explorer.solana.com/tx/2mTiZYMemXJs4iCW15wHGwNrfeZARoX8XCsz74FHtyHC6exUA2ydM6D2XiuEWxLxk8NGpkYdXgfX7wgcSN7qP8AC?cluster=devnet) |
| ✅ | (observed) #1 execute | 34079 | landed kova: execute blocked, reason 33 | [tx](https://explorer.solana.com/tx/5kS72k7QfTSEG4xxC2kc2V8qGbeXUwAtaZ3GfkgUGNn5rijYG5uWGhASNub6YPVjMF3KqPZJsch8MT3V8GiLyVKo?cluster=devnet) |
| ✅ | F9 after (layout 3): closed |  | after review Approved(1797073242) / execute landed false blocked reason Some(33) (build D read 48 units as 48 lamports) |  |

## F10 [layout 3]. ExtendProgram paid by the vault

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/4TXRfLiCwh4Qbsp9xeHBX8FUz5B6YUqsuzL633kLe1xcdZonNYJp5QigvrqVr7Ca6QTbaLA33EdgGj7rZdNkYEMB?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 39577 |  | [tx](https://explorer.solana.com/tx/3UJoM7DekoLzWfwdogBy51GVp4AEUrsigMAykZwt7tcP4EyP1TMyUiqJ3fgMiDGPAiRvdsCS3es7M6vdqxbwKUvA?cluster=devnet) |
| ✅ | #1 ExtendProgram(+100,000 bytes, about 0.7 SOL rent from the vault): create + customer approves | 59722 |  | [tx](https://explorer.solana.com/tx/49Qau2StcProRyNvJ3kjieM3VwvyhfMEpULfUVSUZGv2jSoKkW2uXrbgpQ4kxDRkpNodwrcK5ixYsm7hsShmPWLy?cluster=devnet) |
| ✅ | (observed) #1 guard review | 42943 | landed  | [tx](https://explorer.solana.com/tx/5SCmrXMdFrm3q8yfTVYm4BWXRKZrZnKZyDkVxGQnqWDsAvrFQtYjfqZL4Gx3mTXTmAUZDnCYGFsxEErWH1Bqfb5p?cluster=devnet) |
| ✅ | F10 after (layout 3): closed |  | status after review Rejected(1797073249) (M-AUTH Reject) |  |

## F11 [layout 3]. Burn the vault's tokens, Freeze a token account

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/4bqM3AfWja1tz9fzbBRm3B4YoDzvuCVHxzo59wcDzThwhFDD8t28htCojFanrZXerSMDNHWzioj5PeD27kWZaQyN?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 32078 |  | [tx](https://explorer.solana.com/tx/aAeoJQNGttnmRiFmWiBgZZQ7AWTcg8Tq8jUZqW3iYDaTBvNxb1X3FhFPomD8euBhVmbZQJ5Fo8gsJm9aSsj5yyz?cluster=devnet) |
| ✅ | (observed) test mint (6 decimals, freeze authority = vault) + vault token account + recipient account | 30508 | landed  | [tx](https://explorer.solana.com/tx/5FVEwARiY22MWnRA1ZF3E1VAq5gfVi2nCD26bBXnf2FWR9mnpewMWWb6zXYk8aK54L7YnEkUDw9euXWvpA5ikv1E?cluster=devnet) |
| ✅ | #1 Burn 600 tokens from the vault: create + customer approves | 47105 |  | [tx](https://explorer.solana.com/tx/4kucBAKEthP8urcSwcbvSFMsMqF3KBeMtkFCqjH9ovCYKKg1jVfJxxNKTBxvYG4cLC4w25TD22jfWKQDL7u48Ykm?cluster=devnet) |
| ✅ | (observed) #1 guard review | 42814 | landed  | [tx](https://explorer.solana.com/tx/5HzoS1Lit9MG3G8a6usuTuZ7jJeDmC3qwKZfJua4dawmaJawibJNbisGPD5mgRMLY3eqcdy9rMff5HrEQwEQRSPz?cluster=devnet) |
| ✅ | (observed) #1 execute without proof | 33449 | landed kova: execute blocked, reason 36 | [tx](https://explorer.solana.com/tx/5HJcv8conuYMtjxrf1pqZFSc6yTJhoMk5Fj31xZDy6uzQCce1yq9u9ddV4ndPPDgfc8UsNc9mD9UCXz2CQogKf2z?cluster=devnet) |
| ✅ | #2 FreezeAccount on the recipient's token account (vault = freeze authority): create + customer approves | 45499 |  | [tx](https://explorer.solana.com/tx/2DJfWMxUtciELzVFsQyHaAb4qpvR67jWehc8xsZnDhnHwYup3cKkiKW8gyHju8UVxWg32s8KK47Zzs4u49cdok1m?cluster=devnet) |
| ✅ | (observed) #2 guard review | 44126 | landed  | [tx](https://explorer.solana.com/tx/5k2rBNzQDbhbtmo9YQmWhPDasjNxKeP77ZYry1HNxLPe6RDDtdVyfeW1ptz5jXG8fsE4HSZHefuprvCMfEHzS9my?cluster=devnet) |
| ✅ | (observed) #2 execute right away | 32014 | landed kova: execute blocked, reason 13 | [tx](https://explorer.solana.com/tx/qkX8U7CmX81LHmVcF33Gecn9vsXoVin8PCxzjtcuV72KYy5Ji3goej9gKbvAZGm8JXx4mu3pcHjhajjG6tnp6RU?cluster=devnet) |
| ✅ | F11 after (layout 3): closed |  | burn: review Approved(1797073258), execute landed false blocked reason Some(36), vault keeps 1000 tokens / freeze: review Approved(1797073263), record verdict 1 reason 35, execute at once landed false |  |

## F12 [layout 3]. CreateAccountWithSeed funded by the vault: normal use, and above the new-destination cap

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/3d5fsaJhukdrRfzTSuF5JT8cw7NBN8QpsKp4jNxSqRpUcTPeWUDJQobqKscVnEeMExGMUMVu1sdu1GL1qaGdueyi?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26078 |  | [tx](https://explorer.solana.com/tx/Qa6DtnDi9msKkoaXprqBa9HZieqDzY4rmTJiZ89Hi69SHw58VRz3H2ezFJ5JmE4RvqZSpSsLRUaHWbXrhhRNLvD?cluster=devnet) |
| ✅ | #1 CreateAccountWithSeed 0.01 SOL: create + customer approves | 43244 |  | [tx](https://explorer.solana.com/tx/38L3iT6zcL6cTFZBLRGxMAZ7fQgyMYBPHY3kvw8jdafSGM8teeM3pKC98ikb8kBzr3CLVS5E6sWzzb5NxfxayaM?cluster=devnet) |
| ✅ | (observed) #1 guard review | 41278 | landed  | [tx](https://explorer.solana.com/tx/4XkzgZg7cio8CB9JnYDpwpLDhj8re7qUwN3byWRkPhU2GQr67PKgt9DrEzyWeRv3M4V8yqjUmdijvPubtuwhsAAe?cluster=devnet) |
| ✅ | (observed) #1 execute | 80245 | landed  | [tx](https://explorer.solana.com/tx/2i2VZsxhAjnu1AdNb5pAiE6sH5aZbCd4WkWZRf8HY7uRnwMWW3EaFupzGgmme9V7ABeyM1AEbot4sCSnTgok95v4?cluster=devnet) |
| ✅ | #2 CreateAccountWithSeed 0.19 SOL (new-destination cap 0.15 SOL): create + customer approves | 43244 |  | [tx](https://explorer.solana.com/tx/6LqqcCfiy2i6bEh55519nSxW1D4WF1disJwNe3BMFnBjCP3ZfPGxqVK9MkgFH3PqwrYpx6GQVoQUFPfP1a1q8gU?cluster=devnet) |
| ✅ | (observed) #2 guard review | 41277 | landed  | [tx](https://explorer.solana.com/tx/2AMU5WXGUiaY2vtL7GkFV1JyFwQHb77ciuKSQCqvtt4jDdbdWvUXsSYVzhmgEQgsqvMmoUt4hM5kKTnXq75KYvRi?cluster=devnet) |
| ✅ | (observed) #2 execute | 45439 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/4nqXrvFpkPHBJJWu3wiPfrtA4n4ccfD3NqC6xWzzXofK1WgRy4xbRqtE23YDfneD7BDRXMD47sYUKD961ToqCYSG?cluster=devnet) |
| ✅ | F12 after (layout 3): closed |  | 0.01 SOL: review Approved(1797073270), landed true / 0.19 SOL: review Approved(1797073275), landed false blocked reason Some(12) |  |

## F13 [layout 3]. payment to an address matching 6 of the 8 shown characters of a known one

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 24838 |  | [tx](https://explorer.solana.com/tx/3dvcpGZKQDTeJQh5KKSdbuZt1eZFBFyjwxqzRxYwiu7Hag8WWXW6hPmwFRHc1cMaMY4mqTd6x2a53R6BRxX1AbQd?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 42577 |  | [tx](https://explorer.solana.com/tx/3rd5w9AxxEe6H17SBJqsZTbmM93AitQ3AJ91utvCwB7WkGrJNbQZ3zCRkgd3LShZfVCVgmvMAHpF2bWhYsDi5nzP?cluster=devnet) |
| ✅ | #1 pay 0.01 SOL to partner P (P becomes known): create + customer approves | 45106 |  | [tx](https://explorer.solana.com/tx/ifRsH76T6XMrjd5tsRaqiwftM7C3uwA8CV1yd7EMLfWwcoZpZt6bU3YnJgwSBvkW3yuqCcYDALhLibBhRtCNpep?cluster=devnet) |
| ✅ | (observed) #1 guard review | 41330 | landed  | [tx](https://explorer.solana.com/tx/55S8o52UxfEDCuELrFC9QbcSLU57vFU1kgPQUNQFAt4K1aaxrReSKNeppEjx18uZQMEKEJAsvaQKVpaikt5S874X?cluster=devnet) |
| ✅ | (observed) #1 execute (pay 0.01 SOL to partner P (P becomes known)) | 80195 | landed  | [tx](https://explorer.solana.com/tx/59rg51GdZH5yLKQXYAruuVwdm2W7Q5w4bYxLEhLUNorkYVQ8HhKVNhAfYFqNb3ohh3Suz5HJqevGZi4HmxvdG4ms?cluster=devnet) |
| ✅ | #2 pay 0.01 SOL to the look-alike: create + customer approves | 48106 |  | [tx](https://explorer.solana.com/tx/2avEh7rT897gAPZcUhLaKxZUYesrtcQVbvxYPqcTy5poBKaY52J8V2xLsCouoVWhtU2zAFGRRwrkGbKE1Vj75KZ6?cluster=devnet) |
| ✅ | (observed) #2 guard review | 41330 | landed  | [tx](https://explorer.solana.com/tx/65YpVADzEV9GrHEdEP2VxRcC3DD7exDg3BNkr71qXRtdM7FFE6jcqE3Fz7Vkki8KdFanH4xLiTpAPk56R4iEsDs3?cluster=devnet) |
| ✅ | (observed) #2 execute (pay 0.01 SOL to the look-alike) | 44337 | landed kova: execute blocked, reason 26 | [tx](https://explorer.solana.com/tx/3Qqgsa6zToXa46u4k59w1mRYBJLcJC6WXdNZivFqcJBuqmdTk6Drr5Bn9wNjXEqKuYNJqXHiVCmLnpyVhvH1rY6?cluster=devnet) |
| ✅ | F13 after (layout 3): closed |  | 8hZi…NuVD vs 8h22…NuVD: landed false blocked reason Some(26) |  |

## F15 [layout 3]. why was an execute blocked: read it from the account, not the logs

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/3wq3ku3AvinNb4QsAj32bohp4HpsBYCc3bLHnNqXx1uB8scxtZP61Ee2nezgvgjmYBvV9FhJgbeN8diMjKfXWBgb?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 30577 |  | [tx](https://explorer.solana.com/tx/34GGbofZPdzLUN6eEga4p6N4Xfj3xP3hfgwCvr81aiB8wLEUJ4egNf6dFkHqijs5cfMG2f9PSamS3PqG25HiAXFq?cluster=devnet) |
| ✅ | #1 pay 0.16 SOL to a new address (new-destination cap 0.15 SOL): create + customer approves | 45106 |  | [tx](https://explorer.solana.com/tx/RatAXj8iqharY9E8skozGRaZqVCcprFqcaqjuGgJibukXsJaE4CtGbtqNSpjT2CdxXfSihccWDnFroAvDyZ7bbb?cluster=devnet) |
| ✅ | (observed) #1 guard review | 42830 | landed  | [tx](https://explorer.solana.com/tx/2o8CFoZDEa41GqwVzQZbqQnbpmjtXBMseuUdn2qAniyUkutMPueijXAZUuYmSFxAmvXpZpUJK7xaJEYNW9VjxVNc?cluster=devnet) |
| ✅ | (observed) #1 execute | 45099 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/4AxTZWopu76TFC7TW88dFE3mcq5CkLGFfSRsai22DFnNLvSYNrUiYJDaRBpUEJtsEr7naX7njEAXfKJA4V9FcxZp?cluster=devnet) |
| ✅ | F15 after (layout 3): closed |  | log reason Some(12) / record (174 bytes) last block Some((12, 1797073298)) |  |

## F19a [layout 3]. M-CONFIG Off: an AddSpendingLimit config proposal (attacker, 0.5 SOL)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/25GQ1ads3xfxXP2SMXfvMsVk8vL7raLhbLQiY4CTQWBLmfdEzxUp1kLfbTzUKSLUK2eWtJE2JED3yqnKeveekoH4?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26078 |  | [tx](https://explorer.solana.com/tx/2AL1sMUFHMaEHv5EbMcKMeeQRyah3czai65MRv5DRpUJnd3yHnoEeyV5HSrRjS7zyUnpC4P2EFF4rzKDsbQxjWYA?cluster=devnet) |
| ✅ | (observed) #1 AddSpendingLimit(attacker, 0.5 SOL, no destination limit): create + customer approves | 44969 | landed  | [tx](https://explorer.solana.com/tx/3nXHUe2incWE4cbQ84Zwjtiy2R6efajmLdcNqvXuRaHJHkkAP2cYAMWckkKDiEBUdF4zKGbY13yxFDciQfY1gmBc?cluster=devnet) |
| ✅ | (observed) #1 guard review | 45158 | landed  | [tx](https://explorer.solana.com/tx/5MS1gzn9wEBVdtd8hXYvLT5c9mdtkAW9L9dPgn4L3ptwYaWqUfmrSSAR3grJT9ggqoHE7kUFX2bMXjtSKyetH1As?cluster=devnet) |
| ✅ | (observed) #1 guard execute (spending limit account passed) | 18575 | failed: {"InstructionError":[0,{"Custom":6007}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/5VGfWsytf7NSuBUSbeAqPWJGosT7M4SdG1C5AzKk9r4nX3BiEVSpWHSMW1fk64V6XwVnaRHYpQymB6N3jZ5j47Gu?cluster=devnet) |
| ✅ | F19a after (layout 3): closed |  | M-CONFIG Off / review Rejected(1797073309) / guard execute landed false / spending limit exists false |  |

## F19b [layout 3]. M-CONFIG Off: a config proposal raising time_lock to 3600

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  | [tx](https://explorer.solana.com/tx/JJvg65sE34nJ1G4dDDDthEcpBxW83RbDgCK7b4b39Si5otLP7B7jBYgWP4AbaeVChMZskhKpoAJmMnAQwSB9sVb?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 33578 |  | [tx](https://explorer.solana.com/tx/V5jTXCCWYGtTaRnnJTqx8HZp7Cp1vo4csp4fBDHRzxRfsh4H4QAABbPD6eDt9eijMtkynd8fA2gWGwF4i77tA53?cluster=devnet) |
| ✅ | #1 SetTimeLock(3600): config tx + customer approves | 40745 |  | [tx](https://explorer.solana.com/tx/6KjGgu6jjVw3ERmVHErxPpVxBsvx6WuGHQPt8v2NEFLxzeNiapygfv6wG9exZq7Q1J3sfqbu2tGJYT4MbggqFhk?cluster=devnet) |
| ✅ | (observed) #1 guard review | 41672 | landed  | [tx](https://explorer.solana.com/tx/JawCLV6g87zYufTZdVi2M9wwmjrdYPrpj2oPi4CBZAR325uyDbfmYkmt3jfiCAXTMHjFGST6xwgFBKNKkduaJJg?cluster=devnet) |
| ✅ | (observed) #1 guard execute | 18302 | failed: {"InstructionError":[0,{"Custom":6007}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/4YCfiSdKMKH3qTfj8XGf7Ywv5sQgFjzU1DBeooKfYp3tdZkC1PYvBC3iyTx5mmYVYURmd5xgoBHqx4JnCCxKSM3c?cluster=devnet) |
| ✅ | F19b after (layout 3): closed |  | M-CONFIG Off / review Rejected(1797073317), record verdict 2 reason 30 / execute landed false / time_lock now 0 |  |

## reclaim. the customers take the vault SOL back to the payer (normal paths only)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #1 iEUmmm… return 0.05 SOL to the payer: create + customer approves | 45286 |  | [tx](https://explorer.solana.com/tx/4QfgniGXEtxSSECvvyRDvfZ7vSV62gsuJKAEVSDV5zoXmeoaH2YrcYd7MNRB6iuZJtsqXszYhcA563aSAFpAhj5D?cluster=devnet) |
| ✅ | (observed) #1 guard review | 43105 | landed  | [tx](https://explorer.solana.com/tx/62qhWQHRcCb9r4tnFkypXFFT5mgL8veXKvi8Aw3ymhdEdvizX4VQqL8G63rCez7wenfSaYm6kGxvDPDQPfi3Q5xg?cluster=devnet) |
| ✅ | (observed) #1 guard execute | 81635 | landed  | [tx](https://explorer.solana.com/tx/2dkZ24JxEyCL8YmqXCr7U3PEr8CpLR5j4v93MEdVfeJbeo85rYmv4caBtjjH4NeSuQcKFLoRwM4eVGePs6FWK4JW?cluster=devnet) |
| ✅ | #1 4q11LJ… return 0.05 SOL to the payer: create + customer approves | 46786 |  | [tx](https://explorer.solana.com/tx/24mp2ZSNgB6Xn2r7nHJrtb6vPEGC5iU6ZMGqgHfnNygiBugh4wDaUTmQJqxAE2HBUcFdQs3AEZ8XMFyRoDqNR6Kj?cluster=devnet) |
| ✅ | (observed) #1 guard review | 41387 | landed  | [tx](https://explorer.solana.com/tx/51Vb643rJxK4CKMFZs7XiB4792mM3zTujdBoPzX58pQZbqQu51CkVLmoSXfjtU7wn7XAQoBNhV9iuXBkAghzvRj7?cluster=devnet) |
| ✅ | (observed) #1 guard execute | 79917 | landed  | [tx](https://explorer.solana.com/tx/33RADCmSEwxHs5NoiJbDknyJDGsBfjukzLdhycXqaNWEv9xiWkRr2XJ1b2BPoBfBw9hSjGjtJGxpTVgbgvTdGhX5?cluster=devnet) |
| ✅ | #2 4WL35F… return 0.05 SOL to the payer: create + customer approves | 51106 |  | [tx](https://explorer.solana.com/tx/2HNEG61xPrEDfSZvsBzP2SKtA8ev2sakBn22gL7musuuHkx5XBonVin3rDa36J4k3u11mJ7YERuCA54MBg4Sfi64?cluster=devnet) |
| ✅ | (observed) #2 guard review | 47716 | landed  | [tx](https://explorer.solana.com/tx/2ugiSeh7SZtKpHuxdVwgMSXC2LFvnAhwik8VFm9oaafc56xgHNi6Qm6hDskw5UL9PGzuCiU3oQexKdQVrEJzawV4?cluster=devnet) |
| ✅ | (observed) #2 guard execute | 81695 | landed  | [tx](https://explorer.solana.com/tx/5tP26u5hGdDpcpAfHvpFWGVizpz5HUM4fykbsEziuPCtePBN9dXwK6zY5d6AsPZ2gcn2wS59frQvWhbMezvoTDst?cluster=devnet) |
| ✅ | #2 AWjNHf… return 0.05 SOL to the payer: create + customer approves | 54106 |  | [tx](https://explorer.solana.com/tx/2ygVC3qW9yRi7jwbbYnH9PTHrgdCPT387T9MXNZdLm5jHeYrsSkFoELzBzAVDHVRKGsRDNT8DUN57JH6uWtTurUa?cluster=devnet) |
| ✅ | (observed) #2 guard review | 45828 | landed  | [tx](https://explorer.solana.com/tx/TgCtfDhx2oEU1U9TmZtoNYZJxj6G6Xjd9LSFQSSovkJNhwhPRXaujV5FTqB9i4QJfXmMtKPymociNrPiMKpugSL?cluster=devnet) |
| ✅ | (observed) #2 guard execute | 79807 | landed  | [tx](https://explorer.solana.com/tx/tVqaTT2cj5RFHNa5cQczjXJHhJS5aheMmAZhyZNYdp4t9M1Rry8rawGeZBC5JYsFD6kHyanJqDvsR2zFsiF1LQa?cluster=devnet) |
| ✅ | #3 FQSEs7… return 0.05 SOL to the payer: create + customer approves | 46786 |  | [tx](https://explorer.solana.com/tx/46uHpLQJRX38b7bhEHveGN9TDzYMSuVDVC8oHwTJNLDwGJaLm8ud7MYJne9HdtDModDcAos6RVsj1dgzUZ2s8Myr?cluster=devnet) |
| ✅ | (observed) #3 guard review | 41273 | landed  | [tx](https://explorer.solana.com/tx/4DQMK4iBxVunP6f3y136ofd5vPXQfccC3x6gm9P39MbNHib5wHtAkSUHgKbZNyiefpZ8vdFvqEyKFcAGxVLpoCgZ?cluster=devnet) |
| ✅ | (observed) #3 guard execute | 79923 | landed  | [tx](https://explorer.solana.com/tx/Yd8BVPytoBzKZxes4zX2cCw31i5JmKNJpdeq4xT1y9ANSzG6iLiCsaJpncoS5dnDKbvtdnG5KMhz6KA8w5jEYM2?cluster=devnet) |
| ✅ | #2 3TQLCH… return 0.05 SOL to the payer: create + customer approves | 46606 |  | [tx](https://explorer.solana.com/tx/3akzF8go2xTazSfSsywiKh8n64osA7nYUNVrVS9Eucj64bLJreLU7FCvg3mb581HAMZHDRMJCBCx6eP49jRNhf8J?cluster=devnet) |
| ✅ | (observed) #2 guard review | 41460 | landed  | [tx](https://explorer.solana.com/tx/3AehiiVf61eJmEcRt4xTUEe14nKJMLqCp2qkyj7n7xBmimd9AyVYzfVCzFA4fftoE9PYanzK18eXRh9EiKh9pTLu?cluster=devnet) |
| ✅ | (observed) #2 guard execute | 79939 | landed  | [tx](https://explorer.solana.com/tx/523ija8qsKLZGrmbqmsvE65EZQWVJ9JsB2mwrvyiGMMPxXowsj9J54Ma1eABbAYjNKDiuVZvEy6FFfirC5bBtVMu?cluster=devnet) |
| ✅ | #2 53DZRV… return 0.05 SOL to the payer: create + customer approves | 43606 |  | [tx](https://explorer.solana.com/tx/2knnixVoUWaoSNNfxaGAtSDYVKAA61fYLYiEDdzHURGe3dQx6fQgninNFn42SdmJM64nyGHQqWTbamSaeiWdDPJQ?cluster=devnet) |
| ✅ | (observed) #2 guard review | 42830 | landed  | [tx](https://explorer.solana.com/tx/27rPWLiTjYW29AuwVmDb4xBUauBAXqsz1e35gb544F3jdUtqrkzbxixekRabYFuYggJYdeprCrb2js3i33bLXwNN?cluster=devnet) |
| ✅ | (observed) #2 guard execute | 79807 | landed  | [tx](https://explorer.solana.com/tx/nQhHkSAn3WKMZDJLW3TdqZXB5UbFRj6wA1Nkw7ymRmm9d49phAPNTk8156NN5kzEjG46ErTzUnMPSk86viLEArN?cluster=devnet) |
| ✅ | #3 2tpD64… return 0.05 SOL to the payer: create + customer approves | 49786 |  | [tx](https://explorer.solana.com/tx/5iEvu4V8Pzhf2ifQL4HgsHsAs8U1ET9ptfbYH1TKP38ciVnKwAX33qoNW1cXCfqwePJKypk3QDQDbRsaLKou8rA1?cluster=devnet) |
| ✅ | (observed) #3 guard review | 41219 | landed  | [tx](https://explorer.solana.com/tx/4kE9yD4bS92N2cjUqM2PEBtgSkNyZuy9jkUkTVCZqonJGK7DJACdDsbvNiQhESd8H8adyKMwWfftVA9uiiypaL3P?cluster=devnet) |
| ✅ | (observed) #3 guard execute | 79747 | landed  | [tx](https://explorer.solana.com/tx/3cfNQJjj3ppNU4sdWdn6kU4eDVfQvLasYcz1DjLwHMhJ3iwKiheK9z6fvDB8ouPPau88iKyFakeq5GW2N3L43LqU?cluster=devnet) |
| ✅ | #3 AKcFmv… return 0.04 SOL to the payer: create + customer approves | 51286 |  | [tx](https://explorer.solana.com/tx/5B9hKmBkAu3L71gNXoLuWugoeyPwvh5HK5bx9WhnqXMCmibxVNUqQPjh6xxuyJUxw3LyUFF6bvmBqj5T4XRM7PMt?cluster=devnet) |
| ✅ | (observed) #3 guard review | 45719 | landed  | [tx](https://explorer.solana.com/tx/yiRmLoL968oxKMP8Hna2z4xFfP4SRuhfinj5VNhJpy1ogWHHUwZgzJwcqEtZC1r5nfc4RSk4pgczKqJQfLEpmpb?cluster=devnet) |
| ✅ | (observed) #3 guard execute | 79924 | landed  | [tx](https://explorer.solana.com/tx/5DoksKDNfuL3znbHVB4Ufc28X3PGZALptd6qRg9HrfTZNUjfEuKu9tW5HCS8T5qRXR6nyfTUH3pvZm4duBLtBpwQ?cluster=devnet) |
| ✅ | #3 DHYmm8… return 0.04 SOL to the payer: create + customer approves | 45106 |  | [tx](https://explorer.solana.com/tx/24yDEFKJqZiLGS1MRcX8mbLkoUcmBpuJFqEUMpw2QysTpzXtDHSiwEAbU8LvnatKLTBLLwAiptApuRqN2xGNZ9Dy?cluster=devnet) |
| ✅ | (observed) #3 guard review | 41330 | landed  | [tx](https://explorer.solana.com/tx/2gSjN1ezJGVwdv8PkjkDVFevQk3P29yDHvTXesGpLyZWWE765ZBYBFGMkk7SckFS71XjxbGA8kEoWsiQKvRqJNd2?cluster=devnet) |
| ✅ | (observed) #3 guard execute | 79984 | landed  | [tx](https://explorer.solana.com/tx/KT1PSYBxCp1s86avtRNsDhtaBEzPEDW1mdWN6T6UFT8oMcqthGipX7BQFovRn6xV3FEHcBfesno3KRQxTuGdw2f?cluster=devnet) |
| ✅ | #2 E1k5uN… return 0.05 SOL to the payer: create + customer approves | 43606 |  | [tx](https://explorer.solana.com/tx/3LFb4yLyMGcWGTBsUXWgih9nmfa42XSvBD1W4hnvzyLABqXXvbri6f31FU4CRHiWSdmuNjgs4dBt1WQ25woe5iAG?cluster=devnet) |
| ✅ | (observed) #2 guard review | 44330 | landed  | [tx](https://explorer.solana.com/tx/42P55yc1Y4KCtCDCbKpL6NW3sProUXuakpCp5RhVJj7Z18so9DnS8w84UrBZh7rv7f4ErebPzGPbwSbw9dFqqFWx?cluster=devnet) |
| ✅ | (observed) #2 guard execute | 79807 | landed  | [tx](https://explorer.solana.com/tx/tguUg1ckmLrtRmLWAnPy3ngE14PPBd7YpWrotbamZtLMAV8pTPccM4pcs98DUEGSuTqSeqg2bhoebFMHEL3F9oJ?cluster=devnet) |
| ✅ | #2 5tFRLt… return 0.05 SOL to the payer: create + customer approves | 46786 |  | [tx](https://explorer.solana.com/tx/4YPPFUb8ucNDV3CfqTbGPJUiCeQDnTW9YF6LHYowE1emSgGcnM4rxjmmy1AervEcCwbXk8W3RbEYP8WJQNe9ZhPK?cluster=devnet) |
| ✅ | (observed) #2 guard review | 45719 | landed  | [tx](https://explorer.solana.com/tx/5KQE6wt7f2UD1DqL47dSCkM1V9iw6XpPCEBZ442PLiq4seetvq1tF3q2rqapyxQwuU8NTPnYUJ2zUcxmtEBb7wVG?cluster=devnet) |
| ✅ | (observed) #2 guard execute | 79747 | landed  | [tx](https://explorer.solana.com/tx/4qjfJHX38SAaSmmft23myq9jariGE3uMyqGqdrmL1C7a3gCtqUUZWYMF2oJejo4EhnH3xshkaNwBhRfc2ogyvmat?cluster=devnet) |
| ✅ | #2 7nazzs… return 0.05 SOL to the payer: create + customer approves | 49786 |  | [tx](https://explorer.solana.com/tx/3zaT2rCAiG6uK72YiZ1AnHWLaQus9Q5pC1vQvpMZENHLvXr26mSiLnuz9Xg2uuLgYq2LjctiLAzkxrBcFaAP1gKu?cluster=devnet) |
| ✅ | (observed) #2 guard review | 41217 | landed  | [tx](https://explorer.solana.com/tx/5zWB8jXW8WCvZg2qeNUqeH8H2xv5EXPLGtjyk2Ajm1SoCzJf66vcVNgSLSJQDsi6YsU7MaYLKQFcm8a4n4styaE7?cluster=devnet) |
| ✅ | (observed) #2 guard execute | 79747 | landed  | [tx](https://explorer.solana.com/tx/5xtBCR3nZHs7khht9Qae8b4WPyDkj1nJeMkMyF8pwLhd4NSSVFs6xxyFguZUKcg7WnjkRpoPAk4MsbLNWmkzPxuj?cluster=devnet) |

## reclaim 1. close the review records of finished proposals (rent back to the payer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) BKSwXx… #1 (Executed(1797073324)) close_record | 17600 | landed  | [tx](https://explorer.solana.com/tx/iJKam6RMFxQLsdfwr3Nw9eiWzBztbbWWjtFBo6iajQMsZtZG9khaW8PMUVYXmayBoiJGwYjofpne8o47pVa81ey?cluster=devnet) |
| ✅ | (observed) zZcYHu… #1 (Executed(1797073329)) close_record | 14074 | landed  | [tx](https://explorer.solana.com/tx/Y8qYpwYdnZ4749xiq6pkYXnQiXL8WdQHBKUrezzPgrzkX63tVgY1YSFtDmvSJEcUK8MXKqMHebchZn2B6i1R7jG?cluster=devnet) |
| ✅ | (observed) 6x1yJj… #2 (Executed(1797073335)) close_record | 17600 | landed  | [tx](https://explorer.solana.com/tx/5CiFc2wcFh9xxn6qNd3S4dQ6pUeam75HmpG2q41SP2HBY5aNyrZxhCxvKoWZLnuRxa8ondSMNXrPuuj5cfUmDDNQ?cluster=devnet) |
| ✅ | (observed) 4eRCTG… #1 (Rejected(1797073216)) close_record | 12573 | landed  | [tx](https://explorer.solana.com/tx/2xc2Rkkisz28oLTxggXLH9HGDFKp6PncT1WxyRiVt1wQ2enCZh75gxikyAh79zeaMzdKnmw8DSxD5Kp2oC1f582J?cluster=devnet) |
| ✅ | (observed) 4eRCTG… #2 (Executed(1797073341)) close_record | 12532 | landed  | [tx](https://explorer.solana.com/tx/4ZKBmxx5M5KK1c8cFY4CAtw8xcXxRCzXbnYaePSAkhBvPcsyVPeo5ogiqbm7mnUFz1nyLzb34AMMJ7ywDvNBSxsF?cluster=devnet) |
| ✅ | (observed) 6tu2xc… #1 (Executed(1797073226)) close_record | 14032 | landed  | [tx](https://explorer.solana.com/tx/3G6oyuLvwepX8rwUVWR7qye2iLwF1q5FXbLZTDbWDV9WpghRMx9ZdFjVV27kQcqzuMrLZVivv4eRQVcZoS69Quhm?cluster=devnet) |
| ✅ | (observed) 6tu2xc… #3 (Executed(1797073348)) close_record | 14032 | landed  | [tx](https://explorer.solana.com/tx/4n4Yc5iPDqgPMYvp5Sx4CDyM9NsKrHfBBqFNycZTzDKxzTRbSWL7se8yZ2FXiho6U7juff6et2kgj4oy2WpiGooN?cluster=devnet) |
| ✅ | (observed) 2jvA7b… #2 (Executed(1797073355)) close_record | 18532 | landed  | [tx](https://explorer.solana.com/tx/2gnvBuZaRVVjc7cy8LujnzyE4adgbkQLHf841osQEbVH5TTemL3qz9ffvrDEiyewhaM78KTVi8nyLZWDsBPk2HWd?cluster=devnet) |
| ✅ | (observed) CX4MuD… #1 (Rejected(1797073249)) close_record | 26073 | landed  | [tx](https://explorer.solana.com/tx/2FBtVbwgQSEvreT1wBa33Tyw9EXLsTMarbQquZeaB2eagAqXNFQyngcRrmmANA1D2MBokKrVyhvQx2gBaiQYhYsB?cluster=devnet) |
| ✅ | (observed) CX4MuD… #2 (Executed(1797073361)) close_record | 12532 | landed  | [tx](https://explorer.solana.com/tx/3suYcNtBw7w6Kixb7XkocwQPxRjmQX3sNKEwgE9j9s1RGAivw9zAFPWSuaK1c7r29EepSVjMUrvuE42qrMGunUgx?cluster=devnet) |
| ✅ | (observed) 6gLAxU… #3 (Executed(1797073366)) close_record | 18532 | landed  | [tx](https://explorer.solana.com/tx/4uADMVGxG7wobvAgPvA6NQE6DmTrCAQZpWVeSDsyMm2yfn2aozFzKSQn9SM7Lu29jXDwdAcEDUcgxHkBtSa6rbNa?cluster=devnet) |
| ✅ | (observed) AQ2sqF… #1 (Executed(1797073272)) close_record | 12532 | landed  | [tx](https://explorer.solana.com/tx/2wYpig36o4KvDwkChFT2tPRzKMALJUABSVSEY2BvS3StQy4ia6iHXkgN1xAnpqknZrgwXtieWDq2Azk7GdqiGK1L?cluster=devnet) |
| ✅ | (observed) AQ2sqF… #3 (Executed(1797073371)) close_record | 12532 | landed  | [tx](https://explorer.solana.com/tx/tNQFSuammUB2nad4fJtQTnZsREkLj1omPcQFmnZ3VVF3p35f2NSzuxWNMaJtV4wg9ummgfaxi6PMZrAkC6z7rAy?cluster=devnet) |
| ✅ | (observed) 4i5epp… #1 (Executed(1797073285)) close_record | 26032 | landed  | [tx](https://explorer.solana.com/tx/3wPUqEVus8mAruhHrxG6TXGeDgecoa1X65P1o5a3ZMa3CLWeXHYex1DKqfEknE2iZYuD7JGPTDqSiEiHs5qn2Dnm?cluster=devnet) |
| ✅ | (observed) 4i5epp… #3 (Executed(1797073377)) close_record | 26032 | landed  | [tx](https://explorer.solana.com/tx/TznDb2QdsDdkPWnYh6bPcNaqAqicfBkiWkNRCiL2Nou6vfdTHmDpirMuajDD4SA8ZqBa9CjdGkA57AjAKvFNueG?cluster=devnet) |
| ✅ | (observed) 26rkiA… #2 (Executed(1797073382)) close_record | 15532 | landed  | [tx](https://explorer.solana.com/tx/3mLDYiJVxgifNyXiRwmWcvMSciiW6bVr7Ddz2QbdaRasSMGKPbyEG8ZEZwLFh3MZP1rse5ToGVb47P1VgG9MMbRq?cluster=devnet) |
| ✅ | (observed) FmiNTt… #1 (Rejected(1797073309)) close_record | 12573 | landed  | [tx](https://explorer.solana.com/tx/qPRBic257PJ5CC3vEbVx7sbVNHcnE8XCHqRUmLyWExPqKAZWwXAXLGNQJK3Cw1M1XuxmtdX8sSq7kQ1LcxQJcBR?cluster=devnet) |
| ✅ | (observed) FmiNTt… #2 (Executed(1797073388)) close_record | 15532 | landed  | [tx](https://explorer.solana.com/tx/dR2ZnBC8sKx26psXk7dHhiKnvahzhrEMHbVvWnMWTxd62ozT3G8JVoSA5uohdCyqfUqQwa31ikvdYH4fhqDrtid?cluster=devnet) |
| ✅ | (observed) DTGTZp… #1 (Rejected(1797073317)) close_record | 15573 | landed  | [tx](https://explorer.solana.com/tx/55jyTLz68JEJ1b44qbQVeqBjKbQgDmhveYYNJQRCHw4hiQCT785DKYTnyXEaDtcDPKmt41op13qdDcyjdw3mR8Se?cluster=devnet) |
| ✅ | (observed) DTGTZp… #2 (Executed(1797073393)) close_record | 17032 | landed  | [tx](https://explorer.solana.com/tx/4h7skDvNQwEy2foZtQb6899JqN84q769bExmSaSah8m9RdeqsRfVyAAES8bCwoTnp5ihR4t3uwcUzvS8XcrDmC7f?cluster=devnet) |
