# KOVA 12-12 fixes — devnet dev-74kJ, layout 3 (after) — 개발 모드(대기 단축)

chain: devnet · steps 158 · pass 157 · fail 1

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [] payer balance at start 16.582 SOL
- [] deployed guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX programdata bytes after the 45-byte header: sha256 36bc926f3018d600
- [F1 [layout 3]. the policy authority switches M-CAP off: when can it apply] multisig 91S1LbP5h1EBUPdnxwwrYfiVUx45NJBLD9kRiHtYysNC / vault JBwA6wt8dKu3863wCSLPsaVtJ5g3hVnqV5DjkGJjnCCH / guard PDA 9ccTNmF82UqyZwoKAqjcfHCMNvpL6h6Rw3VvouV8Z1Sj
- [F2 [layout 3]. replace the attester, add and remove a registered protocol, 16 slots] multisig A1c2ZfH79pPe2vgMgw9HLbxWbJdA41W37sHxivpt56Eh / vault 2Kb2Gww42EVuk761ATmEqwFavmz5TZFnoPEEz4JL42et / guard PDA 4XF99AucVH1SgD5grnJtJsLCnVnqzvK6oEaJbMztXFV6
- [F3 [layout 3]. a loosening and an exit request left waiting past their expiry] multisig 7vXrYBypHa2N5VqThCWVhxMngTS2n6Sdi2EcKfn7BbQq / vault C8TyCnbfvvfDuYUbnRT4EHJGeqxZfkM8m4EWvs618kdd / guard PDA AjoEYxVYMq6DDMfn6T3H1Zb5iimRLBvDcgymNU4LAmSg
- [F3 [layout 3]. a loosening and an exit request left waiting past their expiry] F3 recorded: loosening eta 1797052338, expires 1797052458 (+120 s) / exit ready 1797052340, expires 1797052460 (+120 s)
- [F4 [layout 3]. outer time_lock above 0: install, and a proposal raising it] multisig 8TGnfB5S5CSSJMuMpZaxDVZpG2UQgEpYMzfWNcRu13qZ / vault 7bZ6XDwcFqz9NAZzk1wVUX5y4CFxXzJKdsQxGtivMRaQ / guard PDA HrKnLFxUqWJR3wR2MNNxosspwSgpFUx2Ht3YT8zUnqiP
- [F5 [layout 3]. a held proposal with a cancel request (step 1 only) is executed after the hold] multisig 95KfSZY1pqFVjonLUjbqvroErjSbJjha5mybLogCHj4u / vault 2khNcbHwCxGajcJFZtVMtfYaFwGczbNeEhqJQk8qaDxw / guard PDA 4F2NCFTKsd9rdzFvGrz3wFMaNSJRm3woAE6GsiJ8R9Qd
- [F7 [layout 3]. spend near the end of the cap window and again right after it (cap 0.5 SOL per window)] multisig ExTQBztUL57uN2mjPPH7ptuGKrcA5egacC3GWQ2BKaEp / vault DdAc5rZadJXZwzEjwYYJkqiFHr4hmdLSLqdcgUeWQodV / guard PDA 6ZSJxRX4PF8AM4TtC1hxRzffDhkEox1Yc9q2ELRp6rkL
- [F7 [layout 3]. spend near the end of the cap window and again right after it (cap 0.5 SOL per window)] F7 cap window 300 s
- [F8 [layout 3]. a token payment far above what the customer meant to allow] multisig AV2eAkuwybQJdW2FY6DXVcsavnfkjW2K3bqeN8ZHoSBY / vault 46R5nvNSVAQzpjQX6GYfotaCBUUF1jSui2vcz68R5d7v / guard PDA 2fppnuG6hswLrpTP1KL7rqWEmSDbAQeQqfEhT126R389
- [F10 [layout 3]. ExtendProgram paid by the vault] multisig 6PUwBDGbRUbN1UcTRAU1NXUBx7f7Nxm13fzoBYH9sfJ5 / vault 4Fqdq2EeCCBC9TDn8y6FDRS48kM7qS6xqNwZu8xaTZYw / guard PDA FCLvSCaYPXDcodU8hJa2WNDqhEhzkESsB8tR6ztsCShW
- [F11 [layout 3]. Burn the vault's tokens, Freeze a token account] multisig Gyd5UmiFBptR1rPvnunbkbCvvRQANjfkuMW31kmQndmT / vault 8f7UYPcGZyXfDGBP6AgQHzfGmqPac2pzkaBtcA6GvJnH / guard PDA HnciSrrG8TBaUqwTWJAjmyo1wPMXsneUi3s4Jsx2sLpS
- [F12 [layout 3]. CreateAccountWithSeed funded by the vault: normal use, and above the new-destination cap] multisig HCQ1LGhjxcVq8ASYnBLJfhq4WTpCTmv779Wb511fewTL / vault G7jm7vP69BxpWmCtthGN2kcEn9RsysfC5FYau1FTFbBd / guard PDA 2DuS9GV2ZkHLu5xFJLQCDH8FNjHZyG7rzHwAB27jRyFp
- [F13 [layout 3]. payment to an address matching 6 of the 8 shown characters of a known one] multisig 6UMBdwd5fF9i5gPU4iUguWCLxzPLXY9b7cmSNVpyi3eg / vault HM6knyT5rFE8TdWZmGB6Zh8e5qbzXtnxTvkmcVkZEtAW / guard PDA Bv7gAbN4a8zx2crUAbhHmyJdbBn6omzzcN81fdAM4FFb
- [F13 [layout 3]. payment to an address matching 6 of the 8 shown characters of a known one] P HzQS…fbZG / look-alike Hz22…fbZG
- [F14 [layout 3]. rent of finished review records and of the config after exit] multisig 4XnMykMfpruKCUmYj3smUXw5U7Hsv5u7gkrdqQhHUe5G / vault EanjGmJEcGqkebGbdWBVCpJWMuhGDcFQNkH5b3L4jrsA / guard PDA 2htJVwDZvkL1x5Cnbgba991tYLfvoBmoKhhFip3yXk4E
- [F15 [layout 3]. why was an execute blocked: read it from the account, not the logs] multisig 2xmJEqxwz7NN1kmsAPsKbWkdjWytdUb9MHszzHVJPPLQ / vault 9LXq86nv6jzE84MLq4y9hHckttC7wCqsLfkCtnUjCubU / guard PDA Ek7FyLXPkZL8oYSTjyV9K952cVE5oPGoQ6xrnEYbvGWy
- [F16 [layout 3]. a config proposal adding a member (the multisig account grows)] multisig 9GX3Y7bpeDBAWofA5ZbJ3NMNyej9ciCswnXeCNRoX5SC / vault 49J76zp1AKbwPApD81DE7LgPf2vTHH6FKsqq5N6k23Lx / guard PDA 6LbLHxJE5WPWy3k9Ky9oAxSW4WmR2ZxjU4CvRMBB8JKR
- [F19a [layout 3]. M-CONFIG Off: an AddSpendingLimit config proposal (attacker, 0.5 SOL)] multisig EkHfFKGKg7ZryWD6ti8BHWdEraW9ZRS2b8XBoUVyk7ar / vault 5XukGrgcbT5W9jeUc17TsK1SUrho9uPgTHn4Fy8pXngd / guard PDA BBYb82J1TkSYKM1c81B7QPAso83MqV4uYbVeLuMMob9k
- [F19b [layout 3]. M-CONFIG Off: a config proposal raising time_lock to 3600] multisig HEA2XYauMm5Qbg9v3FmnaiMeidmjezkFuPiHAQTubgk6 / vault 6qzKqb9kw3SNbbgmJAd1CUg96kbD1VKgRvh1Hqac3pQA / guard PDA 2opEmhV8wMuNCRxnMasNLixNEoRucWZVAY61jZ1LEhcn
- [F19b [layout 3]. M-CONFIG Off: a config proposal raising time_lock to 3600] payer balance at the end 10.369 SOL

## F1 [layout 3]. the policy authority switches M-CAP off: when can it apply

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/2Ww8rzZpL7sw78EzcpvZVfuQV69PZB8kWa9zt2LnrXgTtbAMHWQXtd2Xsk1T8pLKRLyPoXMMnJmcohApTWzwMnnc?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27680 |  | [tx](https://explorer.solana.com/tx/5dRX1aWgjrw4Pa8z889WQsWAHQyvdobTDDxYbmS3CRsP4w5uTkdgMVAancugtG1nhmd7MHBPsUo1M2E8zEmtWXbi?cluster=devnet) |
| ✅ | (observed) policy key: set_policy(M-CAP Off) = loosening | 15264 | landed  | [tx](https://explorer.solana.com/tx/4GTkvTRwcE1KG5TQPrZEVsPHpxjny888GGC7oSSaVLsbL2YBb3jTBkvDg7QuDcZsRv8L6gGbcRxpBPdCurV8BHG?cluster=devnet) |
| ✅ | (observed) apply_policy after the policy delay (10 s) | 8123 | failed: {"InstructionError":[0,{"Custom":6009}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/fduWsrioYhYtV2GEHVhgjF7RJomDSpgNBpb7GJvok2ncgvRB3TjXDQSE9CQgXknPN6aLieVUF7RzPDYp5TLLRHU?cluster=devnet) |
| ✅ | (observed) apply_policy after the exit delay | 13191 | landed  | [tx](https://explorer.solana.com/tx/2EhAiX9Ghoh3P3df8zshbQfLp54v8mQYjhU6bcakSGtTkr9Q5iF3uidrfPAFS66Mn8UqU4ehdR3eWuNubuvUFtNN?cluster=devnet) |
| ✅ | F1 after (layout 3): closed |  | applied 11 s after the request: false (exit delay 120 s) / recorded eta 1797051498 = request + 120 s / applied after the exit delay: true |  |

## F2 [layout 3]. replace the attester, add and remove a registered protocol, 16 slots

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 21838 |  | [tx](https://explorer.solana.com/tx/2W3TBdELmsrWQ6K3QqpCqFnwXtQH7dWxY2Yw5Lymxd53Axpng3PQXZHoTsWWa9qw2WiYLWx4s3G3gqVs2eAxnx7J?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 38180 |  | [tx](https://explorer.solana.com/tx/2CpDD6JJtHKkP48qGk2BMLHMKtKw1xNbUwmXZDHtZXeBpemKVv3Nr8pQR7q3XyZMcoGkvs7JTA7SXXYQSX4PXJWW?cluster=devnet) |
| ✅ | (observed) policy key: propose_change(attester → new key) | 13702 | landed  | [tx](https://explorer.solana.com/tx/CXNeQFPqMpJ7Ld9DnU38koQm8JhGDs5PJ2GqKRwiA4k5EGj8pdiVoupAm7Y4obiu5DCUQqnYb4t5sSYN6shtL9N?cluster=devnet) |
| ✅ | (observed) apply_change(attester) right away (expects HoldNotElapsed 6009) | 7573 | failed: {"InstructionError":[0,{"Custom":6009}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/42ektPt8wYoxtGJ9Qr3bvmsohGGAbDkdpHoNDp6KwszKYBGcU95Y4aQu5UzELQrjP1WgiFTQ84D73UVhfBpcF6YD?cluster=devnet) |
| ✅ | (observed) apply_change(attester) after the loosening wait (anyone) | 13175 | landed  | [tx](https://explorer.solana.com/tx/2bKB72WLsNdy3qEb9xsvycdheg1yRUyhSG72meKjG4orSFBuZyKBxHLKsLfRAVygiDHodekzdUGbNK9ckBBb6feY?cluster=devnet) |
| ✅ | (observed) policy key: propose_change(add protocol Memo WITHDRAW) | 13983 | landed  | [tx](https://explorer.solana.com/tx/21edpnecXor821MWr2a4sYMRTiuEZpDsRR4CAK2pkXAi44uY6RAKXCMUWJHfHPt3pc5PLxs5TaorrtptmDPwjo9Q?cluster=devnet) |
| ✅ | (observed) apply_change(add protocol) | 13369 | landed  | [tx](https://explorer.solana.com/tx/3CE1qUwHKFtc9Y2WYS2UVJj1uiHQw7wrrJqdRhUoBKAuEsfpvA6DKyNnwjdPkCjrxskaLvHdakXt8Ar21RYAkFBe?cluster=devnet) |
| ✅ | (observed) policy key: remove_protocol (applies at once) | 13154 | landed  | [tx](https://explorer.solana.com/tx/q6LE7qtvnFVo6J4CSSpBRUKSTZqNagTef8sL7Dw9CwofpE7pDrDW3fspSo16TQubF5GqxAhvDrGWE2EA63b5yBe?cluster=devnet) |
| ✅ | (observed) multisig for the 5-protocol install | 15496 | landed  | [tx](https://explorer.solana.com/tx/2uRjFPRprvwfXJQWuRJfbwV1HNS5qJzVf1Vnymp92i9wN78YE3GPmj8RhMUK4hf3DGKQhTB9AYzYLZZiMGkSzWHx?cluster=devnet) |
| ✅ | (observed) initialize with 5 registered protocols | 31870 | landed  | [tx](https://explorer.solana.com/tx/3xutZZVRs9XtMVeAGYPLJiJVsNEzezJAiQDRehYJLQHkC7bBdr1Ak4dhS4hn1NPdEAchCdAnfGyAitpcotxYPfAn?cluster=devnet) |
| ✅ | F2 after (layout 3): closed |  | propose true / early apply false / attester replaced after the wait true / protocol added true / removed at once true / 5 protocols true / recorded attester eta 1797051630 |  |

## F3 [layout 3]. a loosening and an exit request left waiting past their expiry

| | step | CU | detail | tx |
|---|---|---|---|---|
| ❌ | Squads multisig_create_v2 (autonomous, time_lock 0) |  | not confirmed within 90 s (expired?)  | [tx](https://explorer.solana.com/tx/2YtVJszKnkbLGEeTD3UXMVWE8uCHxYmpunR732yohyagfx3bxP1Hkt9Nmmrv7Hgzzh3d6dMXLfXRVE37KcrD8Si6?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27680 |  | [tx](https://explorer.solana.com/tx/ob78o3wiXSg91B3FYDFAZmUFVZQBiM99DPEdd5npSFDtQJpNwQM7tqcvWyTd84MXqxHEa2XXhqPDNWRPgyqkksj?cluster=devnet) |
| ✅ | #1 exit proposal (guard out, customer 1-of-1): config tx + customer approves | 42654 |  | [tx](https://explorer.solana.com/tx/564RKsX3qQYtM9PvA5cxQC5Nrx4CjsE2UjLFjx666MpwwJPaUBv6vSHao8ctAZjHvVRp1jzoyd82DjLvrpaFRTuS?cluster=devnet) |
| ✅ | (observed) policy key: set_policy(M-CAP Off) = loosening | 15264 | landed  | [tx](https://explorer.solana.com/tx/41gvfwNsfBupGnT9ATDSeQnJWGBnbpNmtfWXDznUQEVTQmhcdnShxHukcfPdRZW8heh49hgvkpqe3jFy2Kgeu7LC?cluster=devnet) |
| ✅ | (observed) customer request_exit | 18873 | landed  | [tx](https://explorer.solana.com/tx/2CuQP3eGumu8VnnnjRxHnbgaz9F9NYFahtUFLjNSJVq4v4wgbsmboxsLnpQRndkPdr26Rj3SbrGXjacydVzsPMmQ?cluster=devnet) |
| ✅ | (observed) apply_policy 420 s later | 8238 | failed: {"InstructionError":[0,{"Custom":6021}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1785 | [tx](https://explorer.solana.com/tx/3WZmPekRhJjBg3YKGWLbDu9vXzhUxnxDGh95nRYrmmXafPThqcB7tpq85D8H2SXymUc2qXoTpbBFZVf4oXTCEjja?cluster=devnet) |
| ✅ | (observed) #1 exit 420 s later | 12499 | failed: {"InstructionError":[0,{"Custom":6021}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1785 | [tx](https://explorer.solana.com/tx/2JCGxbiDgak5hZdSbyUVtRqJLhWcVxirodfG1wpgbmBmq7crzhAAF5mW77vGwT2GjxVRP9aeevDQMmMujkURqCpy?cluster=devnet) |
| ✅ | (observed) customer request_exit again (an expired request may be renewed) | 18875 | landed  | [tx](https://explorer.solana.com/tx/2aEAWE4Bs3gmeHhAUnNokRseLceKd5QSjTdN1tHyiTrvtJoUMtp168wQX2zUUobcF9SrJNyAE7MLLg8GppuMYdAF?cluster=devnet) |
| ✅ | (observed) #1 exit after the renewed wait | 50542 | landed kova: guard exited | [tx](https://explorer.solana.com/tx/61McpxtzbkXcZHWBqzDwDZjGfCrhDwqinX45GTvryo9afhx3N3P77JtZKJsfJqkCExxeTnFzoxn6NRvTSNjive9d?cluster=devnet) |
| ✅ | F3 after (layout 3): closed |  | stale loosening applied false ({"InstructionError":[0,{"Custom":6021}]}) / stale exit ran false ({"InstructionError":[0,{"Custom":6021}]}) / renewed request true / exit after it true |  |

## F4 [layout 3]. outer time_lock above 0: install, and a proposal raising it

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) multisig with time_lock 3600 | 15688 | landed  | [tx](https://explorer.solana.com/tx/2wwRYw4LUhoadVfB99qd8msdhjKt5nykkWsUqatgUfSghrEUaABKxmgCsigmvxesY6FVFuA5eY2kq9Jr9VtQS3C8?cluster=devnet) |
| ✅ | (observed) initialize on it (the exit path cannot run there: approve and execute in one instruction) | 23316 | failed: {"InstructionError":[0,{"Custom":6020}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1784 | [tx](https://explorer.solana.com/tx/2ijE27A5B8JyZ7bkmeSfKr2FYkzDhCQSE7EfP4EGTGCFz5PEmhHJtC6DnCc5zmENDRVQPxrZ4o2EkxqAakrjaTjx?cluster=devnet) |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/3d1Q3wxBz9UXoLyQLJrBX1z3sqGZd1ADZkhHHWBLso7q1oTd82npnr8Djbn7YgzyyfS6f2PVUFrDECmB8x7X9AWF?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26181 |  | [tx](https://explorer.solana.com/tx/3ew4UjF4HqH4rmAaDMyoks5iqebuk7UzRJ5ACP3SdWZPWYjUtuw9wFMp82JCJ5ycY1A9QJJp57SbLrNhww6wNHoH?cluster=devnet) |
| ✅ | #1 SetTimeLock(3600): config tx + customer approves | 39245 |  | [tx](https://explorer.solana.com/tx/3y3sGmS3EzdJDD8jARm3SNmeFkmTzFrSemxX37wQYj8Pt8Esz8bfvookkFZnezu8JMxKUzGvVE7XJTfJ5BSNJwne?cluster=devnet) |
| ✅ | (observed) #1 guard review | 38672 | landed  | [tx](https://explorer.solana.com/tx/4YLVZiTaT2ooy4VcTpDMR7D9uTd3YcXyKcigy1V9KJb8VqdeD5M3dAzvLg9UZJnb3MKxkDjZR72YQEXbC1VXD1Kz?cluster=devnet) |
| ✅ | F4 after (layout 3): closed |  | install with time_lock 3600 false ({"InstructionError":[0,{"Custom":6020}]}) / raise proposal after review Rejected(1797052848), record verdict 2 reason 30 |  |

## F5 [layout 3]. a held proposal with a cancel request (step 1 only) is executed after the hold

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  | [tx](https://explorer.solana.com/tx/59xV4y9raFq9PUmL2ECDNztVf1KSemB5UcTmKdyhzsStDRXUf1kYHCpt1CxUvzVmP87Ag6S98DU1vJenE7aborAp?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 30680 |  | [tx](https://explorer.solana.com/tx/5FtvAM5KEK9iH7VqVHSuNRoz4jFunXz4va95NeJ4JNCdqU4X4h1WXVpSioqrmbtUucuN9fPuft1zeb4joWJNosH7?cluster=devnet) |
| ✅ | #1 SetRentCollector(K) (held for the exit delay): config tx + customer approves | 41356 |  | [tx](https://explorer.solana.com/tx/5NbWB5DsFAkj7VrAPDCR7J14ZzhyyCd7LG8kEh2nqxd7npAyRqxEzkA2uTqmnGCJMw6egZbdoJp7WgDsAe1kggcP?cluster=devnet) |
| ✅ | (observed) #1 guard review | 39017 | landed  | [tx](https://explorer.solana.com/tx/5ocvSdP1h2GVSffJgAaccHgcHa5g4Tp3vxqkS7UhktSNe7C5MQMpGrrzMK21eXTUemHuj19BdBbcA4xMdmYtrz4P?cluster=devnet) |
| ✅ | (observed) #1 customer request_cancel (step 1; step 2 not sent) | 21216 | landed  | [tx](https://explorer.solana.com/tx/31CmKAZLg4BNJACtRAm8SPhetERzq6EvaAaNpPsSMSB8jbt8i1LYCigAEfwWaFPBWnEwPEZx6EPw9Q7kBpFAmYpP?cluster=devnet) |
| ✅ | (observed) #1 anyone executes after the hold | 28328 | landed kova: execute blocked, reason 31 | [tx](https://explorer.solana.com/tx/4Pe89LyWEjsksNZdiC1d7FiArAL7UJkbCiQEn9Rd9T3dvLQ2uBEkEgpJ57ghTeDBLwyPvsHobcbu6jfoxoVjkjnM?cluster=devnet) |
| ✅ | F5 after (layout 3): closed |  | cancel requested true / execute landed false blocked reason Some(31) / rent collector became K false |  |

## F6 [layout 3]. 3-of-3 (two customers + guard): the guard reviews early, the last vote comes after the hold

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) multisig 3-of-3 (A, B, guard) | 19983 | landed  | [tx](https://explorer.solana.com/tx/2n4tnjhoWiE7GoGGk58hVQ9jDQdkLxSezMFx7QAzfxFqLvXzRCJhcp3rJP2QTLeKPFxeoXcWSsz2uf8RoGU4Cvqp?cluster=devnet) |
| ✅ | (observed) initialize (A signs) | 26255 | landed  | [tx](https://explorer.solana.com/tx/5PT8z2wZAVXCQmLxJvBpRp3Yc2As4JNwUFqgF1XQLYWA7kEX5beJjQ5JpdufVwECuwi1uVQRQtbdmerfG3GyQLNV?cluster=devnet) |
| ✅ | #1 SetRentCollector(K) (held for the exit delay): config tx + customer approves | 39742 |  | [tx](https://explorer.solana.com/tx/4TkJNQQ9ibtmgTbGBMboVqafNdZRm6LcrPJXdy4yKVccH4WsnGRa6T642MvRkffqV8GBwNxc9zvMEkVodCjbE24M?cluster=devnet) |
| ✅ | (observed) #1 guard review | 51281 | landed  | [tx](https://explorer.solana.com/tx/kJQESqw5Y4w2tszsHari9z5gSvYQ7nLRjt3NLbCvjr3U9dKedMMPd9HAQVZkttwvRx7RZaEV6coBnWssQCmrqnF?cluster=devnet) |
| ✅ | (observed) #1 B approves after the hold ran out | 9901 | landed  | [tx](https://explorer.solana.com/tx/2nLQLbnjjmKp6wp7p7LMraUxLucaj889jwnWcziL6wcTWALcyXiK8kAbwwzbtH83hhrrsomH2WVV421XaWTZPY1u?cluster=devnet) |
| ✅ | (observed) #1 execute right after the last vote | 28608 | landed kova: execute blocked, reason 13 | [tx](https://explorer.solana.com/tx/43xLk92ZjLy49uXvQ9jPdzFSwz5M7Nd3mKb74K97yt9NHF3Y4TeqfyEX7n3e5q9TNE9HRG6WZn624uGyRsLefpN4?cluster=devnet) |
| ✅ | (observed) #1 execute one hold after the approval | 46574 | landed  | [tx](https://explorer.solana.com/tx/3TN9gSbJmAkfZcU9oCvMed2ZFb5U1AKdhY6yY7vH8cYit7J9duwasRnjs4ESpG1JfAvBSNE1eYfgLi5EhorbhJcp?cluster=devnet) |
| ✅ | F6 after (layout 3): closed |  | after review Active(1797053012) / B approved true / execute with 0 s to react: landed false blocked reason Some(13) / after a hold from the approval: landed true |  |

## F7 [layout 3]. spend near the end of the cap window and again right after it (cap 0.5 SOL per window)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/2PP4bSoJk7LyHFroKDEt7K19kDANnSsTPLRFEkjsPr8Zq8Zvp7Z8CQS7TMjR5zjaKNSaQhsYMMZiRqinqfvEpe5W?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27680 |  | [tx](https://explorer.solana.com/tx/2FsfQPMbMhhkUUnxjxUAcEonNBdXanCTnuiVziUmY6WQ5fMxDqCqSPUwv3GT697Gv87c3aWgC8QzR6ershQhQo5r?cluster=devnet) |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 54106 |  | [tx](https://explorer.solana.com/tx/2TB11WPd8nZzBXgR6KpVGgFi5Jau6G8X7b8guKnVE5XuynZiNmPnWDnu8VhKwCz7ZddMu2NFuVmbeLpyPeitfEvn?cluster=devnet) |
| ✅ | (observed) #1 guard review | 41328 | landed  | [tx](https://explorer.solana.com/tx/4sb1xpRfKPj8E6QL87bak98KYg5GLzQvZ9REyi6EmksxpWjeojpEQ6kMcn7FCsxfjgLiwXUWCRH5CthSWZ2doXFJ?cluster=devnet) |
| ✅ | (observed) #1 execute (pay 0.01 SOL to X) | 79971 | landed  | [tx](https://explorer.solana.com/tx/4Y2zaAA5oTBd3c5ETCNcWKNGi3VVJ1cSZMsd5zXFCvXUNTNHPXepugP9C3eVCGbWoVo2CQpc7BFgtSYgPZg2ZsM3?cluster=devnet) |
| ✅ | #2 pay 0.15 SOL to known X (window starts): create + customer approves | 54106 |  | [tx](https://explorer.solana.com/tx/C7TnXeVTJWEHwZA84P9cYDiHX5J8jmhzaiU8KQC5fwFDX1T44zupqJtkj4h8CEEDDpwC5cYYLPKQCDAcytruPnu?cluster=devnet) |
| ✅ | (observed) #2 guard review | 41328 | landed  | [tx](https://explorer.solana.com/tx/4hndskeRz9GkS6G6bMPLT9e72P3173QRxxV5KPSJKZdoN9XEGF6eaFrmusYYCmBPGXrxMdHbVRTfKK8LGJFsJSFG?cluster=devnet) |
| ✅ | (observed) #2 execute (pay 0.15 SOL to known X (window starts)) | 56841 | landed  | [tx](https://explorer.solana.com/tx/3xgu2KifsQTUsRM8D5kv65fV3oVinqg4CK48npQoYHPxuWbWu1AnkoY74D9dqmkW5zvHpyc55cmuHw7G2JqDyAoP?cluster=devnet) |
| ✅ | #3 pay 0.15 SOL (t+200): create + customer approves | 52606 |  | [tx](https://explorer.solana.com/tx/Lun39QStUsMb71fkQ5tGhkju6mWqFcyFQCLT3qYvcxqWCp1ovmUP8VdJqDeyzwj5xc5SBZToz9PUGKP3T8WL7eY?cluster=devnet) |
| ✅ | (observed) #3 guard review | 41328 | landed  | [tx](https://explorer.solana.com/tx/3N6um1evPDAyGaoGBDtgoKoZQTgP3nDY6UXU84vSpuQX7ptqbcJFKyMbeqcwPHPn4wM8wRsqpfksGvNecMhyQvXm?cluster=devnet) |
| ✅ | (observed) #3 execute (pay 0.15 SOL (t+200)) | 56874 | landed  | [tx](https://explorer.solana.com/tx/2UWh5ig5SVXRgL6xzoGbmSHbksWeHnvPzRmxqdstztvePJmD5LQ7PwMKjw9FsHbMmpn3FKhNKbZYqF4LzR8ut1XX?cluster=devnet) |
| ✅ | #4 pay 0.15 SOL (t+200): create + customer approves | 58606 |  | [tx](https://explorer.solana.com/tx/58YCSfvZ7CGLE6T4QZkp4nhJSkwaTuc71ANz8UPs6Udqc23Na7FrHDBFhBpAiYbTueZ9kWLViddVyFiDopSptBQh?cluster=devnet) |
| ✅ | (observed) #4 guard review | 42828 | landed  | [tx](https://explorer.solana.com/tx/MckEPM3qssE2R3iiHnmsQbmzErSjmuTXVueZiqfzPYZRupfRPC19Y9DhEa4rUpyGDyPcuJAq5vBF2V9MhdcVMd8?cluster=devnet) |
| ✅ | (observed) #4 execute (pay 0.15 SOL (t+200)) | 56931 | landed  | [tx](https://explorer.solana.com/tx/4wwGdN6ryLmreRubzS85BmsfXBf69XUGTDSz1NwZZeTSTdYU6iKNcw7qR7o3MjVrY8svdXbmBYuXkckoVaL9CfZX?cluster=devnet) |
| ✅ | #5 pay 0.15 SOL right after the hour (1): create + customer approves | 51106 |  | [tx](https://explorer.solana.com/tx/5AsBXJ3v27K8wi2q8BB9JBcYsHvdmzYad6u4YS6AUYd5vovhfJSjY37V5FoJiRBbedmAA12SCYpS7oVXyCLTGNR6?cluster=devnet) |
| ✅ | (observed) #5 guard review | 41328 | landed  | [tx](https://explorer.solana.com/tx/xhQPBwuxpmqMambC4xkoCcr1CmHYpnejCj3QcsoQ6FDtqGvv4DeJdXFKrbndjEgVEQeACdxvQ7D96bnUJ26L1wj?cluster=devnet) |
| ✅ | (observed) #5 execute (pay 0.15 SOL right after the hour (1)) | 56913 | landed  | [tx](https://explorer.solana.com/tx/5ZfTR1c6Nb4GREyFrZie8w6nkdLhR6QqCT3XrkW4myACNfyPTqbw3V4HKzpTf58scQqUr8Lv8Cs3nHuZetPqMPSi?cluster=devnet) |
| ✅ | #6 pay 0.15 SOL right after the hour (2): create + customer approves | 61606 |  | [tx](https://explorer.solana.com/tx/4h2X1ftaEo4n9tNrKKQTkzbSiEqJonA5bpnuenBpVPNAYAE4vf2eQFMegkQ9bZ3jDJWKSha8T5jNku5c8XAkskuQ?cluster=devnet) |
| ✅ | (observed) #6 guard review | 41328 | landed  | [tx](https://explorer.solana.com/tx/1256FA3VX2U4Gh2q8tV5VjcbFWrkMKermNfHCrQLaoKNcRAJLEu8XVAPm8Vt1PendhbeqmEVn2rPAAMEFe71ANfG?cluster=devnet) |
| ✅ | (observed) #6 execute (pay 0.15 SOL right after the hour (2)) | 33437 | landed kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/5XGsygBbK7x5J7d9aJCTwFxGnmZNuasgrDAL7XgC4dx7jzBFKQaao3WFkyvKnPmQfaKXC1qfuwQmV5nw5FcKCGHU?cluster=devnet) |
| ✅ | F7 after (layout 3): closed |  | first true / near the end 300 mSOL / right after the hour 150 mSOL (stopped by reason Some(11)) / out within about 100 s: 450 mSOL against a 500 mSOL cap |  |

## F8 [layout 3]. a token payment far above what the customer meant to allow

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/5CxYaFmDSZXuNL7mkZVkvXx71y7thHR1GRgf994Snc5iZEe3TA8NTPNEBpBYu9XMZNdyViC5tReCeRP1Dw9vv3Rz?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 32179 |  | [tx](https://explorer.solana.com/tx/5HcgVVphuw9rtEp5vsAeJmj2GLat5Le3rZYZrrxN9t3LqNVVtTPErraboF15N3EFtF4PVTP9D5KUq5DztrYVnYSa?cluster=devnet) |
| ✅ | (observed) test mint (6 decimals, freeze authority = vault) + vault token account + recipient account | 29008 | landed  | [tx](https://explorer.solana.com/tx/BgGJ1QN99ShpmznTarUc1H9TqUmDbmkbKp8giiu2ZPzuntxpXqxcHDCQKeszZ1ByXkHex44FmRtRWC5PwFbHUZZ?cluster=devnet) |
| ✅ | #1 TransferChecked 1 token (M-TOKEN Observe: the account becomes known): create + customer approves | 49276 |  | [tx](https://explorer.solana.com/tx/4axcxwpzVjeFpaVZLxQuq28GseFJVKLw2YpEKuKJxAKpSbcyU2NRiY1X9HTzrV6mnx24Z5dM1Bcrwi8PrTzjog1R?cluster=devnet) |
| ✅ | (observed) #1 guard review | 41745 | landed  | [tx](https://explorer.solana.com/tx/2pTmSLz2pbpKMp6GR9P85hZyL9VjYBhwzGNKKXVsYiid8ky2zREbL2pHdeZit8a9BRqwqi2mnAm7bau2csUGnAXS?cluster=devnet) |
| ✅ | (observed) #1 execute | 83990 | landed  | [tx](https://explorer.solana.com/tx/1zsST4TnZbDovsnPza52wLrnki3Kf1QZ6ybJ4a18KfwhcvBo9DbjdVUm9UkWvKFxdyAnJNwocjSZCPbMJxyrfq1?cluster=devnet) |
| ✅ | (observed) policy key: M-TOKEN Enforce + token cap 500 / h for this mint (tightening) | 14824 | landed  | [tx](https://explorer.solana.com/tx/3XBqAHdUV7UfUm7UCwFaaj5qFxu2H1CTky3HKQGE8Dt1d8ZqSzXuxjvQiNdsuR67CqoEPGaLRCBrDohwbJBYNAv6?cluster=devnet) |
| ✅ | #2 TransferChecked 900 tokens to the known account: create + customer approves | 49276 |  | [tx](https://explorer.solana.com/tx/xjsZfRqHaup9ibh5dDbfNirz4Z565DfmH6K6L17QU1DzFHJBjipCFmGEnuyzawRRmSPoMA6ehGdXeoYiPbSjBdL?cluster=devnet) |
| ✅ | (observed) #2 guard review | 41802 | landed  | [tx](https://explorer.solana.com/tx/3Gs9umxyzp8LuCMPVPmHA37SPQfawyAGNh7MnFxcubh4vevLKvX11TXhrZG2mifezyTe4WJcL3REonRRm8oHDLE6?cluster=devnet) |
| ✅ | (observed) #2 execute | 35060 | landed kova: execute blocked, reason 33 | [tx](https://explorer.solana.com/tx/SDbt9zFsaZeoCmJn9sezbZhi9Syf5JN2cwPwG6B8o5VJBiJrM2mLCsmNEaU4UeMzCkV15T8XiQpZcVdw3BZwwdY?cluster=devnet) |
| ✅ | F8 after (layout 3): closed |  | 900-token payment landed false blocked reason Some(33) / recipient holds 1 tokens |  |

## F9 [layout 3]. a registered withdrawal whose amount is in token units (cap 40 units / h for that mint)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) multisig | 17146 | landed  | [tx](https://explorer.solana.com/tx/5CXtCvBbNKUDzeSd9mGvFdWaBthe5hKQNcmc8ZgreRAJDRcko9aGkgdz9r5Qwi5VYdgGSKVk1vX23bc2mpNNEYx5?cluster=devnet) |
| ✅ | (observed) initialize: Memo WITHDRAW registered with its amount in units of the mint | 28026 | landed  | [tx](https://explorer.solana.com/tx/2kW2BVVQjyzU1gdPHXeVKdwGsQa6i98LPVzZvqnz4jUB1hJxVyFgVw2Dc7iC9gESFKpLiNNBsjhdKmoLSaKAJMTW?cluster=devnet) |
| ✅ | #1 registered withdraw of 48 token units: create + customer approves | 42783 |  | [tx](https://explorer.solana.com/tx/TG3tdrwLrLc6caT24G2QqG1wsd2rFxx7qazRdciUEsS4yE1EJhxVZLiDjv2SuGXNLMhrXaq3j9TmZnAWv7ybH39?cluster=devnet) |
| ✅ | (observed) #1 guard review | 43084 | landed  | [tx](https://explorer.solana.com/tx/5kHVZ5AWNjcJYscBLJJw5VHmtKf8ai636v42qjpuzdsqbRhJoYHq8NRnvHWUw3fcLGCmrYbWcUXW2JP4s3f8gkUW?cluster=devnet) |
| ✅ | (observed) #1 execute | 34079 | landed kova: execute blocked, reason 33 | [tx](https://explorer.solana.com/tx/62SV2HWeUxyqsFfSYuHiDtRPNxx8SfWgHJ8CDKmSiFLt9M28oHpqaVw4x3JTGphVH36AUWySTCEZTUteaXAXxvC5?cluster=devnet) |
| ✅ | F9 after (layout 3): closed |  | after review Approved(1797053918) / execute landed false blocked reason Some(33) (build D read 48 units as 48 lamports) |  |

## F10 [layout 3]. ExtendProgram paid by the vault

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/2WAqCo57qevFVyotde1TFujK5j2N8dmRg55Dckyo5e7r1gjmxAo5W65n3iJEXhx2LZ3ynuKpJjeKYTG8enwVVVoH?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27681 |  | [tx](https://explorer.solana.com/tx/4ScdgUpcsJhiMPMGbDS2ddwy1N46HhSEdvRpqWBGP2vDQqdyXSVLhMTtXvcpyCPNUG8mP88iHZPYktqBWqiFveoS?cluster=devnet) |
| ✅ | #1 ExtendProgram(+100,000 bytes, about 0.7 SOL rent from the vault): create + customer approves | 52402 |  | [tx](https://explorer.solana.com/tx/cs7nehSqQvb4LoLpDKsize6uEsU1h4pnDS4jRmAk1tHQ4M4m12BVsh5d8KvTLQ3rbqWUgtnTheyeKHgu2YUnGoa?cluster=devnet) |
| ✅ | (observed) #1 guard review | 41386 | landed  | [tx](https://explorer.solana.com/tx/5bBP2uax9PbFNTnWihECUpn9KoqpDSdMhmwy2c147yRcWxfwhXi5E1PS8X9wAvbU6ZeYDmQagmkPrui3yxcugkW?cluster=devnet) |
| ✅ | F10 after (layout 3): closed |  | status after review Rejected(1797053926) (M-AUTH Reject) |  |

## F11 [layout 3]. Burn the vault's tokens, Freeze a token account

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  | [tx](https://explorer.solana.com/tx/4pnM9XzQzwG4svoDZBW5YkQCgrNJP1LnZ9cC9czPo3UQKVt5dwLUGcBTmorEC1LqQTPpuSfVw7TaDeZHz1y6ckpL?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26181 |  | [tx](https://explorer.solana.com/tx/4S3JNrWTUKppqR7vEX1zm96aoRZcodNw8UnuXYnAUreRh1RmaCVrfrhUvJLHV2sG8XFHahpgifCJ7hwDpVshXuty?cluster=devnet) |
| ✅ | (observed) test mint (6 decimals, freeze authority = vault) + vault token account + recipient account | 27508 | landed  | [tx](https://explorer.solana.com/tx/wnw7hfCiHR3oHr5Pjv3SmEKYZSAmLZaPbnhQWEqjkkc5CU6hQLzvtm7W6Y8XhPbdocS8QwU7Uv5cHq4eyXGNwXn?cluster=devnet) |
| ✅ | #1 Burn 600 tokens from the vault: create + customer approves | 48605 |  | [tx](https://explorer.solana.com/tx/4X1PJXLGpAxkTPZs4Uvy179g16fR3J4aBzeqncfPmBzJdRQ7tP84BmN4SQr6W4JEudPaJrxRimt7A1SukV94MyQb?cluster=devnet) |
| ✅ | (observed) #1 guard review | 45812 | landed  | [tx](https://explorer.solana.com/tx/3wPEiMVSkPv3JnQt6mA7WXy7eZvi3vHp72Yt6YyvaDtWH6ZtZcpKsWpetVETuBe4J9KVgqfq5UuTXyyBEWvDN1U4?cluster=devnet) |
| ✅ | (observed) #1 execute without proof | 33449 | landed kova: execute blocked, reason 36 | [tx](https://explorer.solana.com/tx/3LMybsjDSMbkLjm6oPXAQ19oLQf4QaWdGwUjSUaqqfEsVdkWsyRb4ba2C9QRCvKu1UZAzV53zRcYn5iEkBaVZy8t?cluster=devnet) |
| ✅ | #2 FreezeAccount on the recipient's token account (vault = freeze authority): create + customer approves | 52999 |  | [tx](https://explorer.solana.com/tx/5ek67yhbEKJCxeWGxc9YX3QU8Zhdn3E1PJNaSbd2Z3jd4McQwX16t5yy81YzCxyvXPdGAENYKxF8KxrjVUruTcZn?cluster=devnet) |
| ✅ | (observed) #2 guard review | 41126 | landed  | [tx](https://explorer.solana.com/tx/4tJ1EtrhHhL4XzhifvA5F4jDHAMU4nEqJAKN7W1tpWojEprGQkk5pjRXja3nChtdfcCGRNooMGhFkJNuEEXgwH7E?cluster=devnet) |
| ✅ | (observed) #2 execute right away | 32014 | landed kova: execute blocked, reason 13 | [tx](https://explorer.solana.com/tx/4xzuvXv7UqfDth6NW1yAHACWdNRFyYFQjheKHBrYhb5VbXSTzp3xBR4eowGohMScTAKcQ5gdqVGLLBiJQDYkEfqq?cluster=devnet) |
| ✅ | F11 after (layout 3): closed |  | burn: review Approved(1797053934), execute landed false blocked reason Some(36), vault keeps 1000 tokens / freeze: review Approved(1797053939), record verdict 1 reason 35, execute at once landed false |  |

## F12 [layout 3]. CreateAccountWithSeed funded by the vault: normal use, and above the new-destination cap

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20338 |  | [tx](https://explorer.solana.com/tx/3t8VuWdSZUviyrFhjsQzc72JAegu774LqcxwTvGDqcJhDLQZ9VShbjeqXhCrczspJaecmj8uQn6diverNFdzhKvt?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 33680 |  | [tx](https://explorer.solana.com/tx/2VqEpQX83UknVmWkeyi8jEFsnbQd7hQxCA8v7eWShbktCvPCm6ePkB4oHhH5T3oRq7R1mA95LSA6SXkR7ikxczcB?cluster=devnet) |
| ✅ | #1 CreateAccountWithSeed 0.01 SOL: create + customer approves | 49064 |  | [tx](https://explorer.solana.com/tx/5jnt9nZCbFZsRECGtLrmkRxFxSSgGbEYLr4Q6879SmnoCwceKvoGXoi2eTMMsZXS51Ymr8PMgD1sPkSrrE1gurHy?cluster=devnet) |
| ✅ | (observed) #1 guard review | 41389 | landed  | [tx](https://explorer.solana.com/tx/AU4AA1sATPgGAYuSabEgBtFSMwoPeY3ETL8ViTuKebCbW2oVBTGAdDeHQaAL4G2qVWF6NaomnAzKHWVLQ736Zxi?cluster=devnet) |
| ✅ | (observed) #1 execute | 80277 | landed  | [tx](https://explorer.solana.com/tx/2F1Qc4bcG1gB9huPWfLwqEgN5HKRNZah7M1aeu5x38TudY7PwvyRcSq7voq7LT6Tuag9SajxKUQpLueHWvJin9qK?cluster=devnet) |
| ✅ | #2 CreateAccountWithSeed 0.19 SOL (new-destination cap 0.15 SOL): create + customer approves | 44564 |  | [tx](https://explorer.solana.com/tx/4beiQ1pqXnHN6pxpyvGv68eLbBARYB4NJnoFjXHYyQvFu9nGSwTSDyoUzEh9KRmDv2QctP6H3hY2BYpdEkADaSWj?cluster=devnet) |
| ✅ | (observed) #2 guard review | 41388 | landed  | [tx](https://explorer.solana.com/tx/2rTu7oFF8booPQrNTUGFPdJCm18R3DG8FFyRCQMPhH6UhjxDWPUNaRCg3ETncSAGSrcDFq8Rh1CCi9j1N1RTkQJS?cluster=devnet) |
| ✅ | (observed) #2 execute | 45369 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/3vcev4cGhwqetANF3tJKm7iu63t3BEf4FNsripQS5jpEc2RSquym7Sq2pz1ot736RNxXWVS4iV1vhRU2R362fm1z?cluster=devnet) |
| ✅ | F12 after (layout 3): closed |  | 0.01 SOL: review Approved(1797053947), landed true / 0.19 SOL: review Approved(1797053951), landed false blocked reason Some(12) |  |

## F13 [layout 3]. payment to an address matching 6 of the 8 shown characters of a known one

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  | [tx](https://explorer.solana.com/tx/2WJ4LEwCBBneA5vmeDjg2yTF75yFxUYbAdQCo3TJdxsdfZaoph7bCEY6RzHWzb2chSBxULMkatHeCPfQ5qq5GhuE?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27680 |  | [tx](https://explorer.solana.com/tx/4F8Joax6KCAeP88Uo8K12NM8ootr4xs4VC4k5nXcXXesc12zWbka6AA12Uc8UMiKUUHNXP2RwjVeFPUyapwjoGKG?cluster=devnet) |
| ✅ | #1 pay 0.01 SOL to partner P (P becomes known): create + customer approves | 43606 |  | [tx](https://explorer.solana.com/tx/AfvDuGhSEsvYxEaQtS2Z9mc1R4Rb4xacoWCBgDrB6kk8MXGC6BXmcVHXdVzP9rPkznYyvWZBWDhHQGZqtTcPxH5?cluster=devnet) |
| ✅ | (observed) #1 guard review | 41330 | landed  | [tx](https://explorer.solana.com/tx/5myfau99qYGTf1bkYBcdcXPKKU1ZmdFX6WVKA7my9yYphzVtXhpY2zaS5y35zTPePt4tBfNrrG1xNRKgWnMrCcYD?cluster=devnet) |
| ✅ | (observed) #1 execute (pay 0.01 SOL to partner P (P becomes known)) | 80363 | landed  | [tx](https://explorer.solana.com/tx/3fYoV3E8Qj2B4hXNdqJ9aPcMvMgx7ni1mtgayRjNDcVnYu3d6e9jiiFmBN9oWbL8psKzVupS3gr5v9dmHSysnSmV?cluster=devnet) |
| ✅ | #2 pay 0.01 SOL to the look-alike: create + customer approves | 46606 |  | [tx](https://explorer.solana.com/tx/3daZMSjjY94JoTZp4gQF7bzpY7Z1XCjk2VzeHkZAAkxtnLWXVy8DuDo3F7YEu1mYB9XqMizSadVmMqFBqsgNUwmN?cluster=devnet) |
| ✅ | (observed) #2 guard review | 41330 | landed  | [tx](https://explorer.solana.com/tx/5SBRpBqE4QD6RNvxFM4i42TrHA8kj7aCKxwkhbgmBKUUa7FvGYQXrQTuFH5h4fde8vdLGE74465BGyPfHrZ5Q7YE?cluster=devnet) |
| ✅ | (observed) #2 execute (pay 0.01 SOL to the look-alike) | 44421 | landed kova: execute blocked, reason 26 | [tx](https://explorer.solana.com/tx/2n3hoeJz2p8DxRqW7XgovwuBn1BQNgqkjr7y9rpxLhMCUMfM76AT2bTxGLZnCzE35LNWV2cverk1NRQf4N2DChoW?cluster=devnet) |
| ✅ | F13 after (layout 3): closed |  | HzQS…fbZG vs Hz22…fbZG: landed false blocked reason Some(26) |  |

## F14 [layout 3]. rent of finished review records and of the config after exit

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/kMiJfL4rfkSqGE6yue5ARGUcjZ8mu3tWgerm2sk3tuB6nsm6vX2s8cg1cRvSBnn4KCrALHKyS2yzmbny7eJW5Ud?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 29180 |  | [tx](https://explorer.solana.com/tx/5vy8oRepQcvDNWaQyDjb9yvYW9i1TCU7qKtpgGs9ma5JeXuJSQgD9RPoDHuSbBaxcLvzjebK9v8Te6E7zUyrDTKW?cluster=devnet) |
| ✅ | #1 pay 0.01 SOL: create + customer approves | 48106 |  | [tx](https://explorer.solana.com/tx/2eJ4kRPSvUqbynGnTEAQg6bTn6jFYfm22FifaFFFpzDxxNEN2s7KP2x2CuZqumzQfBdnXnYkkSQUdxj5p5EvPbSv?cluster=devnet) |
| ✅ | (observed) #1 guard review | 41328 | landed  | [tx](https://explorer.solana.com/tx/4ypHgkY5XxiqYuAVMQCGDLUZcpuDaJJR8AYL9mvSqwCsmXYBo4YZiAAseUUJtiWP6Q4VQwvEuRXtYbz21rdCpUVW?cluster=devnet) |
| ✅ | (observed) #1 execute | 80307 | landed  | [tx](https://explorer.solana.com/tx/3PfsVFVE2gqMgGBtLtArMmRGgTpTTgmpeFYThrvdCsBtEGzyekSb5hmQZKLcUC4DGfz6oQDAEQ8KiqhafFDDHZ2B?cluster=devnet) |
| ✅ | (observed) #1 anyone: close_record (proposal Executed) | 15532 | landed  | [tx](https://explorer.solana.com/tx/aboyZ3YXcs1iqrpynBtWEHynKM6tDRjxGbUcyfeXe4R5c9GNvZHZ67cyG6vDnA81qbvF1XrHJztcmfYyUxNFmUW?cluster=devnet) |
| ✅ | #2 pay 0.01 SOL (still Active): create | 36898 |  | [tx](https://explorer.solana.com/tx/28MSjwM7xpvws7F2zpqg7J2rn5UAdsN5fNxNqWqTTb1RaS1Qw3oShDtQ4K9ai5gWhsuXixHfHGpc6TcZQBAvJAPt?cluster=devnet) |
| ✅ | (observed) #2 close_record while the proposal is open (expects ProposalNotFinished 6024) | 3303 | failed: {"InstructionError":[0,{"Custom":3012}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0xbc4 | [tx](https://explorer.solana.com/tx/3PZPcbgkCcafej5zoSgTxQThwWq54JHsy6NBK7Pwi5uVGKzXRLtcsTkYJBcFeYHjBsmRQFUHP1hEba5E1ezahX8C?cluster=devnet) |
| ✅ | #3 exit proposal (guard out, customer 1-of-1): config tx + customer approves | 41154 |  | [tx](https://explorer.solana.com/tx/4QoapzrdjWbQoGomBnTpvmFME2cYxWGA9jqfkhzXbCTiT37nRrWvhUB7d3m9q6fnDi1SThkNFDjUtoWUuh3DGykG?cluster=devnet) |
| ✅ | (observed) customer request_exit | 16985 | landed  | [tx](https://explorer.solana.com/tx/5eTQQ1Y9VusgdT29o8GtzWgRtifo2cKp6KJ1rWjCkTwbfEBnUBR7YtEBQyGxTgp2ALHSk5cD1ycKjE1riND8Cu2V?cluster=devnet) |
| ✅ | (observed) close_config before the exit (expects NotExited 6025) | 10916 | failed: {"InstructionError":[0,{"Custom":6025}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1789 | [tx](https://explorer.solana.com/tx/5tKtsQoaWA691CXt7evg1mKJQG6nwv8g1Xsm6XdK39JmQx7PbLEw2prxhHz4q7h1YgGsq1LGFtNSLkWE4Mm6U55C?cluster=devnet) |
| ✅ | (observed) #3 exit | 48654 | landed kova: guard exited | [tx](https://explorer.solana.com/tx/5Q1HQiAnWeBQdK31jT6Rwbjuqj8bGDjAy3ZMpx8RQceY4YxaybVEhg7L7hgwfdRVEryKYrKoKno2W4vnS9AKfDU4?cluster=devnet) |
| ✅ | (observed) anyone: close_config after the exit | 9803 | landed  | [tx](https://explorer.solana.com/tx/4RmPrE9QPLETUuzJH2yUd1Sx16bv7mEGcV5URbims5UmWCFBxXb2QjUVWqfT16amYWrhiqUjSyH46GWU92HkRezy?cluster=devnet) |
| ✅ | F14 after (layout 3): closed |  | record rent 777650 lamports, close_record true (back 772650) / open proposal refused true / config close before exit refused true / exit true / config + book rent 12321375, close_config true (back 12316375), account gone true |  |

## F15 [layout 3]. why was an execute blocked: read it from the account, not the logs

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  | [tx](https://explorer.solana.com/tx/4JXde7ikKBrGMJW7ykMiJN6PSGkinJwhZMCAxZXPT2hMSTKHNtngCxrPPTRMpt8YpeM3tDSQUTpAQVR1WdpVjVua?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27681 |  | [tx](https://explorer.solana.com/tx/ktpBJpQEwWSf9R6jqFgcPwXziKmhzhMJki1sv82sakYSDgJ2yMsisWPh9tbH7SN5rAXjeC948MAoHeA9qcRkEvM?cluster=devnet) |
| ✅ | #1 pay 0.16 SOL to a new address (new-destination cap 0.15 SOL): create + customer approves | 48286 |  | [tx](https://explorer.solana.com/tx/2zD4RNjoz9KTjvmaM2zrBBDXTGd6QvqBX3dbTwXNrLtTV5mEZoujxEMfR6QXzo5zsaASn8VfWwN4Zrr35n4jjkHA?cluster=devnet) |
| ✅ | (observed) #1 guard review | 44219 | landed  | [tx](https://explorer.solana.com/tx/4LvKS5bHMPaowhGymxVGQZjjSr7AbFiBGYP3oW6JT3QzdN6s5FViUqpvA2MixUZ9wuroowoLmk9X41N3UVxtSjPm?cluster=devnet) |
| ✅ | (observed) #1 execute | 45239 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/3oqfNCgLrRCgddbPPFznKueCSQ2mgTSocgRovR1YZJntu5RjbpWvQxxdTBRAENNwwvjiHQJXMF8JjUHCDhcL5APL?cluster=devnet) |
| ✅ | F15 after (layout 3): closed |  | log reason Some(12) / record (174 bytes) last block Some((12, 1797054118)) |  |

## F16 [layout 3]. a config proposal adding a member (the multisig account grows)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/22A9HLk8prjH1QA8byAw6HfcHZFqQe5TxWRTwWrAXef7QxfLLhXRAoHU9VmhV4SMUq1mK2QijBWkkWHJPjaX3sfF?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26180 |  | [tx](https://explorer.solana.com/tx/3wEtkaecE4pMywRvZkA3oqkoGZUAberK17bvDxscnbpaQULYkbr6HhDi3jMHH9btVUv81ZFNtv44Qpqst9RyVMym?cluster=devnet) |
| ✅ | #1 AddMember(K, Vote) + threshold 3: config tx + customer approves | 37350 |  | [tx](https://explorer.solana.com/tx/2FQj5yB6vKx3wETDidyGAngycU7eiVjV9LHSx1R1QoTZGHfkXGMMnjLtSKbgynPfCmiRSd6WuofVEyKXysPoJfXa?cluster=devnet) |
| ✅ | (observed) #1 guard review | 40872 | landed  | [tx](https://explorer.solana.com/tx/43hGTdxwYuudWfhp9znufdfSM9SvMRJrvzPuuJQ8aktDNYh24UJFmyYtKNTWEMY8msj3awFooAEuRQfP4a7A4BTt?cluster=devnet) |
| ✅ | (observed) #1 execute after the hold | 48984 | landed  | [tx](https://explorer.solana.com/tx/4EBAz2PqyAHJ4jyA9KGDxvLk4ENF3aBn91dPJEkhDt89mbdmnvmGodFLbjaQQ1syvimXpwCPLdktY7NryaR78Mit?cluster=devnet) |
| ✅ | F16 after (layout 3): closed |  | after review Approved(1797054126) / execute landed true () / threshold 3, K is a member true |  |

## F19a [layout 3]. M-CONFIG Off: an AddSpendingLimit config proposal (attacker, 0.5 SOL)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/3x6R4cUYyaXxcxr2e2U6upXWPQ5v1uTwgXatbc7mEdZXLavbToTBfNrbgjxLo7p3vsp14ftPaJeaVb85GzsWkEjm?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 32181 |  | [tx](https://explorer.solana.com/tx/QVRLFJ3NRgbABLVkUrbq37VoNpF1KcmevWhDSWWUScCCAeWeqW2vxThphc98mZSTGodPm96MQXGg3i3oTvidtEZ?cluster=devnet) |
| ✅ | (observed) #1 AddSpendingLimit(attacker, 0.5 SOL, no destination limit): create + customer approves | 46469 | landed  | [tx](https://explorer.solana.com/tx/3VWbaVvCS8Kc9y5Qowse4zPze74utRrmiLLyBhszoAw2PBWumVLaPD24Kpgb66ECzUTpBdhQUtjToQCcq1ZNWG5m?cluster=devnet) |
| ✅ | (observed) #1 guard review | 43658 | landed  | [tx](https://explorer.solana.com/tx/x1v7QENU2rdMyJioGZftVcTasodzFV6ksSdZct9qVkLh3ZqyLqBiLt5FEMSK1KtJTfwveyFEM4eVXpNfZFZQESq?cluster=devnet) |
| ✅ | (observed) #1 guard execute (spending limit account passed) | 18575 | failed: {"InstructionError":[0,{"Custom":6007}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/3AXp1ostMWhSio3PhVzJyimWwCsm863jLxqCa6HHvyK43MPAx9iR2PMsf14sJwHV7p4qLTcbVL4vPJUrZ8MU5HrX?cluster=devnet) |
| ✅ | F19a after (layout 3): closed |  | M-CONFIG Off / review Rejected(1797054255) / guard execute landed false / spending limit exists false |  |

## F19b [layout 3]. M-CONFIG Off: a config proposal raising time_lock to 3600

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/4AHDHMDj83ZV4MzuUYREKqhoTcCJQYvcNFnYQ1ygCyxDjvvw4otJvJhqCRVZHQP1tYBv867nM4MVB5Cd9N5yJQ4v?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 29180 |  | [tx](https://explorer.solana.com/tx/4U2Cbb1CXvkafBooZAgc8ckr8yz5yFxC9CD1khEtWyssTMfKgJsTEPwNUXL97viRaf9KVDoEF9SzQq4SohbsM9Qp?cluster=devnet) |
| ✅ | #1 SetTimeLock(3600): config tx + customer approves | 39065 |  | [tx](https://explorer.solana.com/tx/5A3TKpuM6XsUHAn9wp5Ew2Co9nQwdewFrniwkKmnHkM8FHZGKMcYXkqPacykePvEzvwPo21FgQnxeL77SBvjMWTo?cluster=devnet) |
| ✅ | (observed) #1 guard review | 38733 | landed  | [tx](https://explorer.solana.com/tx/2j3BrW1NF6Zg9uYtKsL4BxnjDdJvLRCt96rbhKyNudgMQMJMopyV6rFNooZGnkWWNSbXuM6oYHpYoJjPAucg7Jbn?cluster=devnet) |
| ✅ | (observed) #1 guard execute | 18302 | failed: {"InstructionError":[0,{"Custom":6007}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/4mT5eNiZ14foDPuiQ9WL7MhF6nALyju5P6qusw1MgS7SFcVUrQdnGRykWLbMSd6wfVLX7paXXSHDzQmgAUwR6G8A?cluster=devnet) |
| ✅ | F19b after (layout 3): closed |  | M-CONFIG Off / review Rejected(1797054263), record verdict 2 reason 30 / execute landed false / time_lock now 0 |  |
