# KOVA live scenes — devnet M-TOKEN / M-LOOKALIKE (둘째 프로그램, 운영 하한)

chain: devnet · steps 70 · pass 70 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ

- [22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)] multisig 5Qd7zpHKkjm5qQPiWQGkNW9YaEAz9XBvReXUgQCTRJV8 / vault EJ6uhiapKPQJEWrQznqzYfVQniPapkLifeZmSzfLYUuA / guard PDA FHZQGhkaLjEN4xN1pY7RzW4QPkQLJMjNHi1KcLUTmcXY
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] P Ao8s…vCah = Ao8s38crgi829AAtVHVjEeScZiqN4ZNEqB2YknB4vCah
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] look-alike Ao8s…vCah = Ao8s38crgi829AAtVHVjEe1zZiqN4ZNEqB2YknB4vCah
- [24. registered protocol withdrawal: amount read from the data, or proof every time] multisig CjpUWLkPYPBJH7UBzwmeHQ7mTKNHwQ28kHwMeTzUGvvK / vault GMWJUEXhtLZM3v9LMSi5zoynoKy227WseMeCsUu4vzrC / guard PDA 9sWVB1SS44Pf3KkJSNejzkFUdf3UGQ7T6t3KS8PfPk3z
- [reclaim 1. close the review records of finished proposals (rent back to the payer)] reclaim: 12 records closed, rent 9331800 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim: config + book rent 0 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim total: payer 18203571190 → 18287441840 lamports (+83870650 lamports, fees included)

## 22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/arXwTJMuse4p7Lng95n7yv1coWn3bqnKAsBoxq7o2QhQwtnVMPiVDioHH1Med92LKsBthcRL9pF6jY6wcrpHGKE?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 35078 |  | [tx](https://explorer.solana.com/tx/2eN4DmEyAs2W6LatcsmDgo3qHqkktEMCECCfVRejLuDboDADEAYXHaKx5eXHSBuvvHnCN8tPDtybwQntqWJV3n8j?cluster=devnet) |
| ✅ | test mint (6 decimals) + vault token account + 1,000 tokens + recipient account | 27496 |  | [tx](https://explorer.solana.com/tx/4b1YqX7FLMaGc7zSyAEkFnBdCSKcocf6yAkndvkTxW9zp3YeVgtyNU9KQmyfG3HgQYbTjozdGGz4nw7YEn44n7QU?cluster=devnet) |
| ✅ | #1 TransferChecked 100 tokens to a new token account: create + customer approves | 46456 |  | [tx](https://explorer.solana.com/tx/5xvV2WFc1ecr6MdMW2runu4pQxCBTKfUH5kdHKJB7fLtqmQfHWjuKiHatwDpo66izp8X8NqvVxYQePcjAm44jSBX?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 41635 |  | [tx](https://explorer.solana.com/tx/NUcVa7WQj8RQeLxKHTYS31MjHhDUJU6oZrDU2eLzx8qQ49vqptNSWufuu1e6is1HVvZJ5Xz5QgqooiA7fyaEURr?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1797074356) (expected Approved) |  |
| ✅ | #1 execute without proof (new token account) | 45885 | kova: execute blocked, reason 25 | [tx](https://explorer.solana.com/tx/5gNKpCZubAHxJEspmHoe8Qd7dw8ce8BqarCDT1JDE6hiMnu94YYYffVxkkeWHY64KMxJQKRiDE2eQPMnZJUuRiYb?cluster=devnet) |
| ✅ | #1 execute with attester proof | 86476 |  | [tx](https://explorer.solana.com/tx/2KbxuCQCV5t2UkBQZnRErSfQCQKJknVyVihs5aedVNLZrSPBFzH99JdryvbcYNW9HXLdcqcWFeqHFkZuRzbam6Dg?cluster=devnet) |
| ✅ | recipient token balance |  | 100 tokens |  |
| ✅ | #2 Approve(attacker, u64::MAX) on the vault token account: create + customer approves | 48605 |  | [tx](https://explorer.solana.com/tx/25xiiYfiPNoMNG4foh7w9Fgu7wBX9ihUMvduj2kKf3w5JDwF5XB5ctB8ovXYhqp9kifgHxYTv29sYR6bdSCyi7mk?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 39455 |  | [tx](https://explorer.solana.com/tx/2mens3fmaESWpx5a4z5kXGbyQiEERLoYsSbZTwiGa8xA3dHUwBgrfiYz1TBqW6eNZMWjEDceA5ZGMRZMVdXNy1rb?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1797074363) (expected Rejected) |  |
| ✅ | #3 SetAuthority(AccountOwner → attacker): create + customer approves | 46422 |  | [tx](https://explorer.solana.com/tx/2zsEvfWvhQqsnvzehUFk5XbVuMyXypfP5Y1QT8Az4KMW9Ewi4PVa6wCPV6EGXy2nLqSLachswi5iaQURwbZSEe47?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 39414 |  | [tx](https://explorer.solana.com/tx/5jjywWXwLBQgPRHWeEJFRk3t5Jo4uixedrZ5fWz8BQ8pevKntgkx8SSH3fGoppSkFsnFZcC8C87sDZR42UUT5C1a?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1797074366) (expected Rejected) |  |
| ✅ | #4 CloseAccount sending rent to attacker: create + customer approves | 43999 |  | [tx](https://explorer.solana.com/tx/4ZS6CxY2zqmbYBg2VvJ23WqYhxtyP9JKZy5ZsWs4qX4Hg2X3Gqoj2RjKtp8nRUzJyzFDgrTxQNCoYNwAGRtaQb6S?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 45467 |  | [tx](https://explorer.solana.com/tx/NDkmY2k1B95W5mZiiDLiiuFJLYbishjNSLKxqAqAvsJ2b9NHL6M3dEz9WfrcKd5kigDLEZdn1PTMGRuaUQehttb?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1797074369) (expected Rejected) |  |
| ✅ | #5 MintTo attacker (vault as mint authority, Cashio/Wormhole shape): create + customer approves | 45605 |  | [tx](https://explorer.solana.com/tx/4rdQUwKzQKoN7XrWPM1nQAQFNpNEpdWvPnbN6fnRBNRFuiWZfWa83oNGoAtQt4UqJQSrMQGCQkpEnkpgV7p7VCDh?cluster=devnet) |
| ✅ | #5 guard review (anyone can call) | 39457 |  | [tx](https://explorer.solana.com/tx/GojbJvGSTG6x7iGKRTVEdLsP5TJRtMpnfKm4XqsCMBsVeiZULFK8mmffBeqHrJUF2sWZy4suqP5L1fCoEh4CgVE?cluster=devnet) |
| ✅ | #5 proposal status after review |  | Rejected(1797074373) (expected Rejected) |  |

## 23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.01 SOL to partner P: create + customer approves | 43786 |  | [tx](https://explorer.solana.com/tx/3EtoJZ2rPGuA9yYLd5PxVfzuKXqEzFrG569uauGNSCVkDPYDoSGiVzsw12YRymadeDHrkL4VMr8jBDrUNPYnohcL?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 41217 |  | [tx](https://explorer.solana.com/tx/3QqoSqLf98LrYb4ZjPdGva49JopPHookEpv2uvN4Z1o6yVNvCwmdwGmRgmqmiKUgLWcmoKEVqWSHZeZXe28W4xXQ?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Approved(1797074376) (expected Approved) |  |
| ✅ | #6 execute (P becomes a known destination) | 80311 |  | [tx](https://explorer.solana.com/tx/3mM65jzxwCTAAuM2r3vxV9vnfWUjYRus61ZZbqEkp9saRgC6f94VTHKRH9tWdLVdbjxjCsxWtYKuDd6Ppnu2dNmp?cluster=devnet) |
| ✅ | #7 pay 0.01 SOL to the look-alike: create + customer approves | 45286 |  | [tx](https://explorer.solana.com/tx/TWVcyvFy1YoYhXuaQuRr5b33979z4CjrgZFqtdwgL4kKo7PY6oNhp9FgbebtbZYmWTPU5cKqxM2CkT1zvMKfaAF?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 42717 |  | [tx](https://explorer.solana.com/tx/6532AScs6bh8o1rexufh6AAtzKHkur5e2REfs5LZ5Cn1pMHtXHezh51PoQKLg1ssoBj2bMB9ijRtcwFQZYQ2ykER?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1797074381) (expected Approved) |  |
| ✅ | #7 execute (looks like P, never paid) | 44458 | kova: execute blocked, reason 26 | [tx](https://explorer.solana.com/tx/GUxCdhmePA7D3J7qwTCXbkfghHqP2SzBtPeGHMm4kRakUkSKD6XvbpuTGBDPdCdiPsBFxXRsF9mJVSSvc6RsCHg?cluster=devnet) |
| ✅ | look-alike received nothing |  | 0.000 SOL |  |
| ✅ | #8 pay 0.01 SOL to an unrelated new address: create + customer approves | 45286 |  | [tx](https://explorer.solana.com/tx/2UncvcBT369737eoyC95fV67wd86pnjybXN5y8u4vxr4twHqy1BQthQRncFhaBCydnM32iU9Vje4Cvb6eA4JWQCH?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 44217 |  | [tx](https://explorer.solana.com/tx/2kNdL2rCao31ykXxwRKcG32EJV2W7nL1rPTYDtZS1TvM13emHy4nGpg3rqReTjU87DSbDFDiUi1QpzShE8yatDAE?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1797074386) (expected Approved) |  |
| ✅ | #8 execute (new but not a look-alike) | 79808 |  | [tx](https://explorer.solana.com/tx/5Z6io3Mye81Q6Q3GwGe7Hv2JKrsM83AygY3DeN1CZ2AXSSN8SKDuGrzSd7hBLcgadVMku6gVR9qVrQzXhaxT1uLg?cluster=devnet) |

## 24. registered protocol withdrawal: amount read from the data, or proof every time

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  | [tx](https://explorer.solana.com/tx/2v8eFEQX2hQzaRtFkrJ76Y7YaXxeWR9TXs4Cgq4pm4n4HiHZvzq6qMpm2fsAduDqb2NgSs7UGR7c6CJabgLgCf4w?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26576 |  | [tx](https://explorer.solana.com/tx/P3snbWWuYyYCgHx8znvnu8rHaa7Kas6h4X6fX5hz1NKUht5uzZZhaa8r7A4R3oPRbUkY57FSziZ3VkHvY23eQXv?cluster=devnet) |
| ✅ | #1 registered withdraw, amount 48 lamports: create + customer approves | 51603 |  | [tx](https://explorer.solana.com/tx/zzhTiuhUSHVJP8hKsUGxPtUTBL3XreMz7Eh4TtU5HoMMcUKfpmC3spvbU2HhHfLat32kHP9Lau6BQpM6oR991FT?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 41466 |  | [tx](https://explorer.solana.com/tx/3fNY9FveJqEzUBcGFPW61nt2kh7UNWYnrKVa1eREr5AERAiYn5YfxSpKgGPVRbHQzMmw3sTtT6UH5dxzJ3rXztBs?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1797074394) (expected Approved) |  |
| ✅ | #1 execute (small: no proof needed) | 91245 |  | [tx](https://explorer.solana.com/tx/4va2B42f5uEjkyPpReAzXUUbXAQDSAyp4Y9vCD76MiXsjn2Rr2wbg6bBvVyuLw4jLG73Sh2e7cMMkV3igYmpXPVx?cluster=devnet) |
| ✅ | #2 registered withdraw, amount 0.808 SOL: create + customer approves | 48603 |  | [tx](https://explorer.solana.com/tx/5EuxNDuvEryU648JtGTzDs19ZbqH6qy7MTiGJxWE7UCBaYrKBWCu6YAr1H2o2H5rnGHHnjHrF5a9WJLbiA6gXZGg?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 44466 |  | [tx](https://explorer.solana.com/tx/4g1HPMBZVUSYdyXw6v5Rb67edCnmoAi37Q6xtqd5N4gLjvT5wPpNXdZMiGruy3m8Gv9MHLn51ADtECdXuozT1vg6?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Approved(1797074399) (expected Approved) |  |
| ✅ | #2 execute (above the 0.2 SOL proof threshold) | 32810 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/4U44SLKjTnbZkZ3r1QYHrBxZM41VQkobniQrbS1j2rTXg859LisEAaSSCS3uwUMokRN89C6AtbMqPgSurNxKQ6a6?cluster=devnet) |
| ✅ | #3 registered WithdrawPnl-type call, no amount in the data: create + customer approves | 44043 |  | [tx](https://explorer.solana.com/tx/4hxqXDd6PhfBSJ34w4AuJoTnJuuFPMfJSdxX87BSUpUwQV2Nx81phLotWpYwmgGQTcALYpMhFYTJWB774PnikYdU?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 42970 |  | [tx](https://explorer.solana.com/tx/5KboaTR2zNAhw8T1xjUKz3orcBej6GH4wNc11qED4P7AKmpdNMXYbzNJmgZMk5VFEFg15sn33ujaKuCKq6n7LL8G?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Approved(1797074407) (expected Approved) |  |
| ✅ | #3 execute without proof (size unknown) | 32819 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/5rLpbFMZAGwMDWNs4ZvNe2zDZ7g9TRbxk3bBaRrK9nTfGbt3LdeEvCSTdBMpTkttSGmycBraHTEMFH1wSAgM62pK?cluster=devnet) |
| ✅ | #3 execute with attester proof | 75206 |  | [tx](https://explorer.solana.com/tx/Uq11Cx2nFZb4wY8RmWemYb9kBFL25b1AHxtegGSJLp1VsVvRCz1ee4gFy1saHjLFpGtqFTmHnjhVWt6xQQ7cs3Q?cluster=devnet) |
| ✅ | #4 same protocol, an instruction that was not registered: create + customer approves | 44043 |  | [tx](https://explorer.solana.com/tx/4EnrHxEtCr14g4sq5NgkjK8MNSV9oW2hVwzm4UTsjVBHRUNN8DBvaG98MQP5EVFdA1Drr5MPqq8cRxevNP633GLC?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 39568 |  | [tx](https://explorer.solana.com/tx/2rkA9G78SoA3hm4W6s3Pe7ZqcLYRPZ662gYDGpHPKMht1rReVUDoPeCfPvgrkbq1GqEuDdzJUAehP7XzMVpBLMB1?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1797074413) (expected Rejected) |  |

## reclaim. the customers take the vault SOL back to the payer (normal paths only)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #9 5Qd7zp… return 0.03 SOL to the payer: create + customer approves | 49786 |  | [tx](https://explorer.solana.com/tx/5hDbsFRf5uBcWE7SSBztWgDV23PS5b5C7vYxSsNQ5cfDg9btG9QHsBxkSNTTfxqJCrT7BRYAEQWnSwnPHLoZrQjT?cluster=devnet) |
| ✅ | (observed) #9 guard review | 44217 | landed  | [tx](https://explorer.solana.com/tx/5XbVFXb9a58xWBPKNPLPtRojqazJkbhCw7fdZAjNVfbiertNr2LbX7f5tU8AFchEZgK3WHCa64XY9bBdkJ6MUwcq?cluster=devnet) |
| ✅ | (observed) #9 guard execute | 80161 | landed  | [tx](https://explorer.solana.com/tx/4bfP8RrLZwX9umnWPnsmdqSkELuHSsktTY3AE6w4jJfNVkYUfxQS9orCKtfLWJeizbG5F99tj2mQXmg8Gx7jXaPX?cluster=devnet) |
| ✅ | #5 CjpUWL… return 0.05 SOL to the payer: create + customer approves | 48106 |  | [tx](https://explorer.solana.com/tx/5MyqiimFix4aS3QRqEU4BgBPqvmw1v1aH3fAXBDcJxyXk9d8ATrfQECx32buStrHvchZ6k1jXhBDMhat8fwgcXmw?cluster=devnet) |
| ✅ | (observed) #5 guard review | 41443 | landed  | [tx](https://explorer.solana.com/tx/3yjSa855s4eiA71pQtMYgzGZHnKxVrjTBxGM8D1fCBHyuMnAT3NZnggV2Hda4j6Cf1mqT29bm6ZqwJoRcFG8xgU1?cluster=devnet) |
| ✅ | (observed) #5 guard execute | 80099 | landed  | [tx](https://explorer.solana.com/tx/Em6EBj5V4njc64tEJsSSoUqo9Fy8AEYtAPc4eKgS5Q2NagXN2Px6W5uB75HdRvvHyaoDJshpwkvR3dVvz77XyGu?cluster=devnet) |

## reclaim 1. close the review records of finished proposals (rent back to the payer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) Cm2Xqq… #1 (Executed(1797074360)) close_record | 14032 | landed  | [tx](https://explorer.solana.com/tx/5du5E4TLjvM4fwNrRFQhSAdCHpLy6k2KdG3DAbJ1mGbLf8jms3CofDU4Uvit6CbgsjKYR6W9TmooKNRSgqjTuH2F?cluster=devnet) |
| ✅ | (observed) Cm2Xqq… #2 (Rejected(1797074363)) close_record | 14073 | landed  | [tx](https://explorer.solana.com/tx/4tLjUQZUyrtv7CtVppx6saUUWmyaK2mkEApL1pL3rvPcDKjnVy2G56d5KWpbBBLcM4fU9B115tiQfPrG1DZ2gYa6?cluster=devnet) |
| ✅ | (observed) Cm2Xqq… #3 (Rejected(1797074366)) close_record | 14073 | landed  | [tx](https://explorer.solana.com/tx/4ZKUnaKCmUxzRdF3wpe8MzRBWrUjE1wTHRWxGEa5fMBjyHUjDv2qcLV4jtFAc6RbSaB9XEfKVZaXwSc53yjem4mp?cluster=devnet) |
| ✅ | (observed) Cm2Xqq… #4 (Rejected(1797074369)) close_record | 14073 | landed  | [tx](https://explorer.solana.com/tx/4SEpdvY692ZefFKFfmuw5a2UYHsWyAbr41hyNxXgSZBjUfePHDa9Cd3hc1Ami1L11frDrTg1NLst8dQZwouUGc1E?cluster=devnet) |
| ✅ | (observed) Cm2Xqq… #5 (Rejected(1797074373)) close_record | 14073 | landed  | [tx](https://explorer.solana.com/tx/sPvVKKhRScJ5aUoBediCE8V5hHLDfWFvCCKNbdeNJnjNLQYuFgkNtKAnWRqFX88tyxfSDCbTvPF8n7KBANLKqNg?cluster=devnet) |
| ✅ | (observed) Cm2Xqq… #6 (Executed(1797074377)) close_record | 14032 | landed  | [tx](https://explorer.solana.com/tx/33fmBoN57cCJQc1dJZgtnRcfmD8GBQVZncf5cif87qM38fdaxmHPxcw5R1aeowYcHk9rAf2tVnEMrwiAZmj86Tz1?cluster=devnet) |
| ✅ | (observed) Cm2Xqq… #8 (Executed(1797074388)) close_record | 14032 | landed  | [tx](https://explorer.solana.com/tx/4JoyFAYCkrUzfoohX5ngGJ7391g1Wz5E73xRxvxChvpPWUTnY2ZB8oqnMbDKK2c6zvMW5fMhmrN7z8jh75XMLqQL?cluster=devnet) |
| ✅ | (observed) Cm2Xqq… #9 (Executed(1797074419)) close_record | 14032 | landed  | [tx](https://explorer.solana.com/tx/9KT7YtSNtsyChaa2G6PUEVwNwiM5mHLLC7WPmdPEinNeegEcFZT6XYqz3u6MUp6JgYhm1pEguUetp1TdgZb64Nj?cluster=devnet) |
| ✅ | (observed) HVQ1V3… #1 (Executed(1797074396)) close_record | 15532 | landed  | [tx](https://explorer.solana.com/tx/5zG9tfVs5eCC3BcWeJtWwZ3CJsp8mqSSUYHTedxtch9mVDMtFTsmcmejYADRhsjC3YvC51RJrTnmJ58yMiNqyiU9?cluster=devnet) |
| ✅ | (observed) HVQ1V3… #3 (Executed(1797074410)) close_record | 14032 | landed  | [tx](https://explorer.solana.com/tx/39EJD52QqqDE4obSaB4irzP4jLR6tzgM3FHSbGJ4dq4Zsgz7MpoQ6Rn858f2aj5uMgrJ5PcnsjwC1o1jjMjfBskK?cluster=devnet) |
| ✅ | (observed) HVQ1V3… #4 (Rejected(1797074413)) close_record | 14073 | landed  | [tx](https://explorer.solana.com/tx/3JKW6CgSUe2hwiMdMpcCMxBrE8M2xBgswnmzBvjzwgZVUFtRZnyKctNjsfz4efU8sPmVtFSYRNgGFUVHXRMtBvdt?cluster=devnet) |
| ✅ | (observed) HVQ1V3… #5 (Executed(1797074425)) close_record | 14032 | landed  | [tx](https://explorer.solana.com/tx/3dFWPZKqQfbvcvmrLwYis75rrqPrYpcA2U4ieZQ7kESHTfBc8P25Zim68LtkiRDmjgeXPKQJJZ8fDtRMou3o762A?cluster=devnet) |
