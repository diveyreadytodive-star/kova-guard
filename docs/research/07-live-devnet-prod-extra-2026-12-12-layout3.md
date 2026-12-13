# KOVA live scenes — devnet extra cases (둘째 프로그램, 운영 하한)

chain: devnet · steps 68 · pass 64 · fail 4

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ

- [14. hidden instruction bundled with a normal payment] multisig BnaYiCRPtCpy4oUftwQeo6BoEMkSYzLfwQpPgK4fQrQh / vault 3MCPBkyKRG9CFbfwwKKRifC1kBmAtbhFmCxYLd6FHYuB / guard PDA GmEGGNQs3Pw1M81chFEoQAnQsJX6ajANAcvf6yBkzRQ8
- [20. Observe mode records instead of blocking (after the loosening delay)] devnet: 86405 초 대기를 생략하고 다음 단계로 갔다
- [21. an exit request can be cancelled] devnet: 86401 초 대기를 생략하고 다음 단계로 갔다
- [reclaim 1. close the review records of finished proposals (rent back to the payer)] reclaim: 7 records closed, rent 5443550 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim: config + book rent 0 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim total: payer 19569384115 → 19572092090 lamports (+2707975 lamports, fees included)

## 13. install is refused unless the guard is really required

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig: customer also has Execute (could run proposals alone) | 21496 |  | [tx](https://explorer.solana.com/tx/4PbrLLfgTHdn5e3SRYcLBHAAbxLQizKVZKWtaw4x3hbJ36k1PqgbGPzBUi4UagawTx36brf7HKECLTAawPFqfwYw?cluster=devnet) |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 29515 | {"InstructionError":[0,{"Custom":6000}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/2Tgx9oQSimz8AfiMYgmQXFiko6H4MTesRTDUnB5ZPh5Sy98mzsGdwdmoY6CbZm7JcPkgmo6gcqdHyTVY2dpYoL6s?cluster=devnet) |
| ✅ | Squads multisig: threshold 1 (customer alone reaches it) | 15496 |  | [tx](https://explorer.solana.com/tx/4v2A79DaayG41w5vpp9JnD9zRoGxjWxdnjAcC9PAjSTuyNYwwSDHnNF6CVQUtf5wR4f9bEkfxhWy5H97GNd8CJUd?cluster=devnet) |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 20593 | {"InstructionError":[0,{"Custom":6000}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/5JKze3HdAhZDigLGZRycvU8UxjoXYqVz9HAAPGQwTPrqPHyPn4Sq26fouhb3ka8vbGbeGt5Un2EpC3c9kVWjM9oc?cluster=devnet) |

## 14. hidden instruction bundled with a normal payment

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/3Ub1gobXs2dDZU8bZaeSr7YnyqjfenNPt3ZakDYAYYx9MBXBoPbpHTqwF1esEoPPFT2RpahCWKvJ6DfEpggbKAvt?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 33578 |  | [tx](https://explorer.solana.com/tx/3BafFbjTChcF8eyUcAZsoBHGyw1LoRCiVN7ycVrGaxWiJLeUWPsveMaqMKJN9cxcf2ubgaAZWfEtpkHTja2EeD4x?cluster=devnet) |
| ✅ | #1 pay 0.01 SOL + stake Authorize in one proposal: create + customer approves | 51778 |  | [tx](https://explorer.solana.com/tx/3BGsrvN6BMk3CkBcBFYCH4tJnUw4Tf5LahajB3D4Dx5yjCcLYsgqiNvEiPrAz492jEHPT3YNdmFwanDTbnXHVFfN?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 41704 |  | [tx](https://explorer.solana.com/tx/5fuqTbN5BFrq4dgKRdUUoTJTd7zBJ1YPf4JXhniDf51SWfpDafLtEoFyL4vx1GDSfaynA79zNCBST14AuGDakvxU?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Rejected(1797060624) (expected Rejected) |  |
| ✅ | #1 execute the rejected proposal (expects NotApproved) | 19747 | {"InstructionError":[0,{"Custom":6007}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/5K1LALd8r4WzUc1ddTWTC42BWefrTEntnyQ5NmXrsK9RoPMWLZWaq6Z8LunXdG7ZXAYDVHZfvQr2Vz59e1SQfSmC?cluster=devnet) |

## 15. fail-closed: calls the guard cannot interpret are rejected

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #2 unknown program (Memo) signed by the vault: create + customer approves | 42427 |  | [tx](https://explorer.solana.com/tx/672cnvZqijjrqaNEbAcjfLYoqv1ywg3FKFWCTKGp8U4GuLnUm9pPVX2jAgReUV7WBXB1tLhS5Qdu2jwe5gWCuRJQ?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 40832 |  | [tx](https://explorer.solana.com/tx/ypvB6GBLGZ2HkkFDhidsTSHNxu2b2uMAMDY9Zcr85QZyuDA7xs6DQJwTb91z6g2F62E2K9xjfRAVPjbFQabiWAA?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1797060631) (expected Rejected) |  |
| ✅ | #3 vault calls the KOVA guard itself: create + customer approves | 44077 |  | [tx](https://explorer.solana.com/tx/4wG5EBsczbxBSB1CXQm78ZCZbdApN6TooX8FXuPCFvcyjii98pDmjaiDP1KErB68LkNYBtYHJ15Ca5UxjgpFFQxY?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 40917 |  | [tx](https://explorer.solana.com/tx/5tbE5HAmJszH69odXhnp9V17d15dAm499YonWndS7UQL5NF2eWYWEfSG8FxG58di9NvS1rwRBUoWFGDKwUdNsv6L?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1797060646) (expected Rejected) |  |
| ✅ | #4 vault calls Squads (votes on a proposal): create + customer approves | 47105 |  | [tx](https://explorer.solana.com/tx/4vXH5UBGfTo7A6TkTphewqV38t9n3iKq1GmdCqPAAXijaHXq71YLnxeNp6exPzZu11FHU8pdeRhUmrqi4QZbEB1x?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 40922 |  | [tx](https://explorer.solana.com/tx/3krCEwXjvVzNX2oW93epqLYzVmMAuXgi8mBNshekfDVJyoxGqkUFAxBQ6PxA1pYoJitCgB7TtQbhhPHDuvM8WQqv?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1797060649) (expected Rejected) |  |

## 16. config: guard removal outside the exit path, spending limit (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 remove guard + threshold 1 (normal path): config tx + customer approves | 37400 |  | [tx](https://explorer.solana.com/tx/5XgGj7yjW82ebn5N1M5a3LmkLHyjDGDizrSPR5gqvFME6rrXacVtNL75BjLo5xKAf1pdNkibEa3foUSrcNiwEzQ7?cluster=devnet) |
| ✅ | #5 review on a guard-removal proposal (expects UseExitPath) | 23436 | {"InstructionError":[0,{"Custom":6013}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177d | [tx](https://explorer.solana.com/tx/3rpHkXwfZnLU3GBkZZJjQxF7f1uJHjo2BvKWDH7aLSAT4ia5TiVFgsTNs1EMobLHrxcQcGtetM3h6UDpz5omtcAQ?cluster=devnet) |
| ✅ | #5 still Active, nothing executable |  | Active(1797060651) |  |
| ✅ | #6 add a 1 SOL spending limit (bypasses votes): config tx + customer approves | 38969 |  | [tx](https://explorer.solana.com/tx/3VNEWvb6vmdLHpxYNmmSAUHAmruuBkt2Cb3f9exch3DqBSAD7xceV6pTRqQ1Gkjd9fEDmR9wP8QMMLtUwtntiKzS?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 40658 |  | [tx](https://explorer.solana.com/tx/tjuTcnwy3s25b2LNbk9MXWYWuAG9ykMsQixY5PwhCVY6sp3kSeNGnP7W5Rt8FDcz8FsuCE8NELdtD1EwtoM352o?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Rejected(1797060705) (expected Rejected) |  |

## 17. execute without a guard review

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.01 SOL to A: create + customer approves | 45286 |  | [tx](https://explorer.solana.com/tx/4SvWq9QhTagjbDmCVCTZYtjTiJhK6gksFXGKYXDP1pvpf9S2D8imge5bTUX7u2QNMwj1mQvLTcU6YxB7xJdmM9bR?cluster=devnet) |
| ✅ | #7 execute before review (no review record) | 9760 | {"InstructionError":[0,{"Custom":3012}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0xbc4 | [tx](https://explorer.solana.com/tx/cnS1uhoNV5LpsgmBh9ZD4qNwgKQUecF6nU1ytgsY4tXda5Wg8uXNuYBRFw2aWJCANdhcWqmhMoBqbzajkLpGW1F?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 41219 |  | [tx](https://explorer.solana.com/tx/2Smpagb5uXonS441fzqsmYV4zUggavGNauob2QF2bYDv2CD3BcVN5kRvdZxNuWZdCibHoXrTBxx1eSBN8uVK2qTQ?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1797060718) (expected Approved) |  |
| ✅ | #7 execute after review | 80191 |  | [tx](https://explorer.solana.com/tx/4yKP4UkQpnuJiqwQzHAt7xEqtVyGKhBLichemuYFQZWDCek6RyAqi5AJRhXMMeu9gpvN2JixDRqu9M1eYHZAzx6r?cluster=devnet) |

## 18. proof misuse: other proposal, expired, too long-lived (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ❌ | #8 pay 0.25 SOL to A (proposal X): create + customer approves |  | not confirmed within 90 s (expired?)  | [tx](https://explorer.solana.com/tx/2pFVu4bMcXsW4c7AvafVbQPdcgH4g8HjRxK6qV6RAdbcVViU4UnFxRz7gzyS7XurA7vKTAM6xoUvhuMMDXQqnbry?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 41219 |  | [tx](https://explorer.solana.com/tx/4APgrG2smtmPYQHK2Qmuq4Y79bDaAETbv1C68kfPY3iJTZ8FWGwrTbfdfsnjka4h2NLkWzUaekdjxzrj2Vp7nBs6?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1797061052) (expected Approved) |  |
| ✅ | #9 pay 0.25 SOL to A (proposal Y): create + customer approves | 45286 |  | [tx](https://explorer.solana.com/tx/5aJaoyFRSjEi586zCXbPZHSXhctqgLSimmfCDLzcY8Jv6hiKEjVMUFWxCJWuRZBGN9GuezKXFAf1AWsk5p9SaJUB?cluster=devnet) |
| ✅ | #9 guard review (anyone can call) | 42719 |  | [tx](https://explorer.solana.com/tx/5CspKFefrEe9rEUYDLwY5r6p55hEmeZzKayLbFLxxvDzrrbrAPxnMwNTg5B38ipkB5P5amEgqdKw6cMyjAVpUy6Z?cluster=devnet) |
| ✅ | #9 proposal status after review |  | Approved(1797061055) (expected Approved) |  |
| ✅ | #9 execute with the proof issued for #8 | 48523 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/3iskHik9BSJouC8NCF19EmAzQCcopa5ezmyf72KV2gMUZUaz7Xws63yAkvLCxNei9KDf8aff9nrfckeMeocy6iPX?cluster=devnet) |
| ✅ | #9 execute with an expired proof | 44792 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/2iTEZ4m9QhpyXzYcQnuM79ZWRGaTwzTGq2X6tdsJRCWXjx1cHeV4rf8sBV32PjFzWgo9nubG2jn8Nvy6Twde6eth?cluster=devnet) |
| ✅ | #9 execute with a proof valid for 1 h (max 10 min) | 44805 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/5cL17Nry376GwHomeEQK7bZf7HBLz4pvvrY1ti9GNdiRaqKbezhbPQskpmnxAXZ1aXHL5Q2HbRrrCYuKRSzadE89?cluster=devnet) |
| ✅ | #9 execute with its own fresh proof | 70822 |  | [tx](https://explorer.solana.com/tx/2YmLYauWcu5vCC5s5RHU2v5kDLpJBo9bxP3cwwxgAyNKmyUDb5ickcMinPFfvccrUKSzUJZaecbQmxbZwVmts7Cu?cluster=devnet) |

## 19. policy authority: only the customer, never below floors, tightening is instant

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | attacker key calls set_policy (expects has_one violation) | 8086 | {"InstructionError":[0,{"Custom":2001}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x7d1 | [tx](https://explorer.solana.com/tx/SjZs81xBiJG3saZTVZURejEc9ucNdQ3LnSHXKXsyQsG9iKNgjx4TdQUfkqu7HUsoYM6XT7bUdHh9uMg6J6teAJP?cluster=devnet) |
| ✅ | attacker key calls request_exit (not a customer member; expects NotCustomer) | 11329 | {"InstructionError":[0,{"Custom":6014}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177e | [tx](https://explorer.solana.com/tx/5jgRR3ruC8DyGLNY2TG3tgGTHx5ZccvbSnVwrJ3d8sXMKkZzS6Y3jTshqyYtw6ApHQZ4nT7stRmFPu76FqNPdrJi?cluster=devnet) |
| ✅ | customer sets delay 59 s (below the 60 s floor) | 8654 | {"InstructionError":[0,{"Custom":6001}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1771 | [tx](https://explorer.solana.com/tx/47e1KzrZvE5Soz5keJ8h3c765ZNkCGSKFkTzB2R66XLFW3oWYQZfhK7UjbY3pnbR5cLUdMmi7GZrxub5seZAV5Ko?cluster=devnet) |
| ✅ | customer tightens the cap to 0.05 SOL / h (applies at once) | 14693 |  | [tx](https://explorer.solana.com/tx/qkd3jxWRS3GM8cCFjee7jpytyF921ApqgzE6KPS1EyANryKfBnUMPcqX2tkY7zQabzXpP5UYLwTeG1t6QGp4uat?cluster=devnet) |
| ✅ | #10 pay 0.06 SOL to A: create + customer approves | 43798 |  | [tx](https://explorer.solana.com/tx/566Z8fW7AeZF3uFLFxRcjVFLxPTytJjPhf5pR9ZQ4jDRw8bquJxbHwWjQiqcM8eFmko1yeYpmQmoz2kHL1CLbByN?cluster=devnet) |
| ✅ | #10 guard review (anyone can call) | 45719 |  | [tx](https://explorer.solana.com/tx/kCqqpeFMu6G6FM9MjZabFbt3jHkhpoWC3jCHe7w1CpTMCxP8ykPLeX3MQZeZTLNjY5urTVxi9YArcGVb5NnjHZB?cluster=devnet) |
| ✅ | #10 proposal status after review |  | Approved(1797061137) (expected Approved) |  |
| ✅ | #10 execute right after tightening | 45469 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/3pnZ2kBLLx2EGUmjf7Fwp2XX1QQ3mcKxbZKnRSYaBQoiSxWNwVDyB1kUbUCWAE8KsCzkfkmf3Ffs247gxdb3i61K?cluster=devnet) |

## 20. Observe mode records instead of blocking (after the loosening delay)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer switches M-CAP to Observe (loosening, waits) | 15264 |  | [tx](https://explorer.solana.com/tx/5iot5wUwQ1okcuoV1pkxLXnExpzZWJfx9drxHaJ4mLtRoQyZ9BvA8TMXhU8h1gShJrmkYgXd5zZby1Q9YXQkxMCJ?cluster=devnet) |
| ✅ | #10 execute before the change applies | 47357 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/2x18R7ErHxdXjkFNdLyLsQmv6XLQHw4XLgRaSfd9KRNgsrfCvjepy2DbkmnEcfgy1WDAbCNQYnLxG1vcAywtaiCr?cluster=devnet) |
| ❌ | apply_policy (anyone) | 8123 | {"InstructionError":[0,{"Custom":6009}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/3Av6KwCthx3TDfiAvijyUKxj9ZWWsfWTrgLpzuvgYuFgM7LccNL2sjynJSPLM3CqBVZGVD5qhWQPZp5Tejboz5Zm?cluster=devnet) |
| ❌ | #10 execute in Observe mode (over cap, recorded) | 47357 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/3ife9oCZ7CxAmZyRUgeHaKLWAQRUrj4s2ytauXLB71FR7MHHfqk4P4TjFjannW7qfdHi78sGMehK479qpHKjs2WX?cluster=devnet) |
| ❌ | payment went through; the over-cap reason is recorded in the event |  | 0.000 SOL |  |

## 21. an exit request can be cancelled

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 exit: guard out, customer back 1-of-1: config tx + customer approves | 39846 |  | [tx](https://explorer.solana.com/tx/2BgnisrgNXANwB2oy1cujsXURRXkxvjJ6i98cxJ2Mo7A6FD7eUwQ5S1yHpEWDoexr5mR3rW5dWKmXkLs2fgvbqri?cluster=devnet) |
| ✅ | customer request_exit | 18764 |  | [tx](https://explorer.solana.com/tx/61g9c48JSx2khVLE93QBsBZ14WWKzex7SF44AEQ9PSf3MtAtKLRQdc6bddNs7E7AbiLykaJWRcFQo3KQNUKLXru2?cluster=devnet) |
| ✅ | second request_exit (expects ExitAlreadyRequested) | 12034 | {"InstructionError":[0,{"Custom":6010}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177a | [tx](https://explorer.solana.com/tx/4oEFftwXmP5jFQsLKfvMMiEqWEbVho4yECst5E3YXXqvXkCcod1ToM4qJMjyfDYtRPTTwPfUjHvsxjBtT2rdovw7?cluster=devnet) |
| ✅ | customer cancel_exit | 18407 |  | [tx](https://explorer.solana.com/tx/DxCyeieAAotJxeproEJvXRgj8BCLK2xgFwS4cr9rNK2ZAh73nVT3uAmMBJpx1MYk96bx7TriJJc3M3W6gMcdmKv?cluster=devnet) |
| ✅ | #11 exit after cancel (expects ExitNotReady) | 12498 | {"InstructionError":[0,{"Custom":6011}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/4YuXFPhSEu6PxKF9RMcUppB6onervkFep1Rauo2H8NuFKDXANmaJ5tqczwn1rdNynAjkQ7v12PLsk5tP4d2r11J3?cluster=devnet) |

## reclaim. the customers take the vault SOL back to the payer (normal paths only)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #12 BnaYiC… return 0.049 SOL to the payer: create + customer approves | 45298 |  | [tx](https://explorer.solana.com/tx/5oFFiziiSnBCeMKgeMVeNexdZaTxWKiV1sbYZJY314KhV1PPqqTCkpXPyFZsopXJVRmbh48gW1wUWGjN1KvEyodx?cluster=devnet) |
| ✅ | (observed) #12 guard review | 43107 | landed  | [tx](https://explorer.solana.com/tx/jPA8wKDHZJTP4oLTcPmQdwJsLWE1ReUztdfwyWZERrP9ViS4bfS5eFLZHiLofbbSPHzKhy8REDNgZwF95ae3gKw?cluster=devnet) |
| ✅ | (observed) #12 guard execute | 46969 | landed kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/NjfaMtBBGM3JgtX8z7NTRGL9ytExADmA8fbQYmm9wJiUvMRRVu5BPV5fejb6bRMDgzznBvLGKPNpB4pv66eBZ4Q?cluster=devnet) |

## reclaim 1. close the review records of finished proposals (rent back to the payer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) C9Ne9k… #1 (Rejected(1797060624)) close_record | 17641 | landed  | [tx](https://explorer.solana.com/tx/2pXErpoLfwRMcjunK8s6KDxYJNA4mZZznETUt24gBmLcs93quu6JDqoRWY7pyp2NPjzUh4HoMVRhjw1Rhzqju9Sy?cluster=devnet) |
| ✅ | (observed) C9Ne9k… #2 (Rejected(1797060631)) close_record | 13141 | landed  | [tx](https://explorer.solana.com/tx/5JHYfX32uskz4wLzrkLGySPXz6TpaKgyAswXpVmGXj7vhVRJnBnfGAsAt3YKKSfXtrMuUT8tetin21fhKwsJ84HQ?cluster=devnet) |
| ✅ | (observed) C9Ne9k… #3 (Rejected(1797060646)) close_record | 13141 | landed  | [tx](https://explorer.solana.com/tx/2n5xHbPsGHaFtcV7pifBjnBAxFHzFhH2rKVXg31oLrb2AuMBb1A8xk3vFWrm1H36eVDdcvtG1mQM1BGkJDwG1Ugu?cluster=devnet) |
| ✅ | (observed) C9Ne9k… #4 (Rejected(1797060649)) close_record | 16141 | landed  | [tx](https://explorer.solana.com/tx/4PsJxTejv4aYsTxRuyZFEUJZGCN5mjMc817nFfMwjd8RfottAsgbLvKFjDruxKyDsHXhMfpBpYbfrkJkErx4TuZY?cluster=devnet) |
| ✅ | (observed) C9Ne9k… #6 (Rejected(1797060705)) close_record | 13141 | landed  | [tx](https://explorer.solana.com/tx/5wWE8dGDLLtpiWKqq5u6WVjwHM3yDzGEnZaz8skXXVf2S2tfymUkr47AsCkiENaaBx6Y8FCrJM7AXeKBWFH9ry5U?cluster=devnet) |
| ✅ | (observed) C9Ne9k… #7 (Executed(1797060720)) close_record | 13100 | landed  | [tx](https://explorer.solana.com/tx/2F54U3nabt8PTatgEF4g9U6tVJYvHo4Nr4FzDS891d1X5M482iG3CAiW1Vzre1MVw5CAQXfwG5AjnhTZJwUansv5?cluster=devnet) |
| ✅ | (observed) C9Ne9k… #9 (Executed(1797061067)) close_record | 14600 | landed  | [tx](https://explorer.solana.com/tx/5T6QSUA4Rdk5kc5HMojeQaeFcyBifUCwntXX2iMdZZDmLFvhajvbmcAd8ZrKNNhavZ99chmeR3znmPFQdVv1KpVW?cluster=devnet) |
