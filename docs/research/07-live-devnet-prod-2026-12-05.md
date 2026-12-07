# KOVA live scenes — devnet phase 1 (둘째 프로그램, 운영 하한)

chain: devnet · steps 56 · pass 56 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ

- [0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard] multisig 3nYtyGR8CzsDbNwxj1XkbMtx2AWPpLraHSFnqh4iKEY6 / vault 6ng26yi3cuhsnYosYZNnWnGj72jehnYF2BMEZsTg4dJo / guard PDA GQKx2mUmNxjJQ6hmLqeNixofWpamb1GwVUy8hWDUrZtK
- [4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later] approval for #4 signed now, before the proposal exists
- [9. rolling caps: new-destination cap and total cap (M-CAP)] devnet 생략, 로컬에서만 확인(실제 1시간 대기): 아는 주소 A로 0.19 SOL씩 보내 시간당 총 상한(사유 11)에 닿는 단계. 새 주소 시간창(1시간)이 지나야 A가 아는 주소가 되므로 대기 뒤에 돈다
- [11. exit, phase 1: request and early attempts] exit proposals: bad #11, good #12
- [11. exit, phase 1: request and early attempts] phase 2 (exit) can run after unix 1796566339

## 0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/4rp4DJeJmFxb6n55GfdD2TR1ht2KoMD6St3pnrd3Uqb5d842pQwuemLfCAkFKwNikso1By4NminbAqmvmj5PUNoG?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23612 |  | [tx](https://explorer.solana.com/tx/4LS2g8jymY1JmaHDq64e2veBMDkzznSunJe6HgrNSmi8qSQSJts87wAB5CFu8AVjEfPnKdkkDjCsyjEXiihY2f9E?cluster=devnet) |

## 1. normal payment (0.05 SOL) passes review and execute

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #1 pay 0.05 SOL to A: create + customer approves | 46786 |  | [tx](https://explorer.solana.com/tx/CPpXx7UCfkDSEsBHKRrAXHeiLHPX6MdubVnFwAs5q2XamumpdmqpgBEAXby2eZ4sZP3pLiGsMhjexvbfFwmxk71?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 39906 |  | [tx](https://explorer.solana.com/tx/5T7iq2exAuqJzyMdoaLecVLY5QoVvaQaWFQD7WJ7b7nTr4BwvEnDkTmp1hjaKfmkdUje5Fjdvd5mjyLT6KhS4ch7?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1796479707) (expected Approved) |  |
| ✅ | #1 guard execute | 74038 |  | [tx](https://explorer.solana.com/tx/rphFFjqeXinBv7vD6HE5SoDHJazBhYqA9V8w4tFLCRxjVgGBDLj3k2hCVjo6FkgjzFbpUNaQhFziAJs2kThouek?cluster=devnet) |
| ✅ | A received 0.05 SOL |  | 0.050 SOL |  |

## 2. Kiln-type: stake withdraw authority change hidden in an approved proposal (M-AUTH)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | real stake account, staker + withdrawer = vault | 7906 |  | [tx](https://explorer.solana.com/tx/3kGXnLwgGDWhjZ8JehqAxutzU5mToLabhrH2X8NXmomJewpT8Buasj6VQ5mpqACCd5V75eqHswARU4bJY53SXcYP?cluster=devnet) |
| ✅ | #2 stake Authorize(withdrawer → attacker): create + customer approves | 51697 |  | [tx](https://explorer.solana.com/tx/5cswrXN9MFcV9xEVzikYLC7SiH3SuKQKbeqSKu53KMmSQv2jekxx3y71kZCPvLzVVLhCDxtP5PR3AAAw1yftvD1f?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 42635 |  | [tx](https://explorer.solana.com/tx/4yDJBCcCGMH7DfidVm27UyiDacYsDmXhRWutSp3BTATkUS8bnvHGugma8f9qdiXsDXLrrG7v9FR9NkvMy8eJD1rR?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1796479714) (expected Rejected) |  |

## 3. owner phishing: system Assign of the vault to another program (M-OWNER)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #3 system Assign(vault → attacker program): create + customer approves | 44061 |  | [tx](https://explorer.solana.com/tx/2wJY94UqLMsETz3Xmzqi83TenzGeoQ7rvhnivZEMv7wvNYaBWqtuDNkAdGjbMZ3XkRRofb9DbAFNp3gL8An5ya7c?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 38026 |  | [tx](https://explorer.solana.com/tx/5Th9ZjTTb5iG9EWohsXeKmXMd6ctPXtFXGYpZ5MMCazZ4Zay6GWr8Y3Hi1Va3rVPixS9sBfPXFrvpHFvKKkoHfJW?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1796479719) (expected Rejected) |  |

## 4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | durable nonce account (authority = payer) | 300 |  | [tx](https://explorer.solana.com/tx/2A6ZPW6NbbT4M4Ux7ew9ND2LMzD7FihDoMm88e4ny96zK3bgXY6D9oprGYVgJyyKc3DyBwVYC2inEjiVbmcXqH7o?cluster=devnet) |
| ✅ | #4 upgrade authority → attacker (created without approval): create | 38871 |  | [tx](https://explorer.solana.com/tx/5E9UDuEZyX9HEkHawXGs4XS9nZGijHzzLgfz3X85Y7d3wgqr5m6EBcx7drmg4HFJconHPvU8SuPTAWPHHz9HT5Pe?cluster=devnet) |
| ✅ | #4 pre-signed approval submitted later (lands) | 8424 |  | [tx](https://explorer.solana.com/tx/3A4qqHSaHkitLhm1o1Wf7tVeYkfjT9ikSAzeK47cDP7k8ecsNA8zz6eftbN87kQ5kEsF9Wbs1FYddbfB25Ybnmpp?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 42619 |  | [tx](https://explorer.solana.com/tx/snsp8ZPGh5ZZ9qpTtXEGubQkc2uTUcLMa8DzNfqdSBHsjTt3UhAr7m9UQX1rimi9GttGkW5eBZZKAcGMJeeV4eq?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1796479731) (expected Rejected) |  |

## 5. config change adding an executor (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 add attacker with Execute: config tx + customer approves | 39858 |  | [tx](https://explorer.solana.com/tx/3ciopSLi5wmYgfJ6t9BCv9zxPUGY2ctyDgAXnboV7D3KzvLg3RNyRnqVcADbjTYmPXzSdK3ZA8TWfK2GkHQTTa95?cluster=devnet) |
| ✅ | #5 guard review (anyone can call) | 40659 |  | [tx](https://explorer.solana.com/tx/2p1QNGJhWmAKgeTyUYXePoyQ2E5qbQHBXS3C7p2WqLB7uKMkrwzXFCDsV5bKxjrRyGaWLtceBgFsoXUCtYF6XUFF?cluster=devnet) |
| ✅ | #5 proposal status after review |  | Rejected(1796479734) (expected Rejected) |  |

## 6. Binance-type: plain transfer to a new address without attester proof (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.3 SOL to a new address: create + customer approves | 43786 |  | [tx](https://explorer.solana.com/tx/5ptd3t3mebmRX7MuePkVnGj7mHagDNBkALXw6F1JZ8Yorsn7WJcssxQBKhSU6ZHJQC5BKKpjyb9M1HqKHP8CSABC?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 41406 |  | [tx](https://explorer.solana.com/tx/3iHqfBAatY6rXRh92t8tKGxWAaG8Re4GUFUGiFZfRzt8N1T3Px9MAXg6S4dr2PAW3QipPhchQermCvxW5BZDmU5t?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Approved(1796479737) (expected Approved) |  |
| ✅ | #6 guard execute, no proof | 39067 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/4tXT4N8bE1JimMazDANz3ShzKuNYPXp2zNekgC7u4xV9XzF58ftdVjphYqB57nj6EL3nVqwutBKqTSC6oiEjKyry?cluster=devnet) |
| ✅ | thief got nothing, vault unchanged |  | thief 0.000 SOL / vault 0.950 SOL → 0.950 SOL |  |

## 7. bypass: the customer member calls Squads execute directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 direct vault_transaction_execute by customer | 16021 | {"InstructionError":[0,{"Custom":6004}]} Program SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf failed: custom program error: 0x1774 | [tx](https://explorer.solana.com/tx/65XmS8JVmXXM6eBQ9NtYQPEMyopSpcWYk3CpkZGPdk7vcbWo92aafqLiVLDEd76UnsZZsMqdcpo6cmJCrTRSQVNi?cluster=devnet) |

## 8. large payment with a valid attester proof passes (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.25 SOL to A (known): create + customer approves | 48286 |  | [tx](https://explorer.solana.com/tx/3VhrjUaSDuyFeSU4xgf4XbnUfyUVHjjvJpJDUd3hwCc39F5EEczGsfTxtdS8SPHgaPsapJQJQfJth1QQG7U49VSY?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 41406 |  | [tx](https://explorer.solana.com/tx/5fQuEZPer31u8gs3n7VEAFKmXja6y4LUomkLaBnDC9HVZirkbaiU51qjGuqpiZYQFW7XoaFFz11tmHTPKbGnoStT?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1796479744) (expected Approved) |  |
| ✅ | #7 execute with a proof signed by the wrong key | 42858 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/5XoAfFc3p5UbSvC4xxHSAYQJNjxkZ9aFv1cw69xgBcnLtPiZTBn6DcEykJC5XdVEJSSiq8WD3YGsHjZewibyvh63?cluster=devnet) |
| ✅ | #7 execute with attester proof | 64479 |  | [tx](https://explorer.solana.com/tx/61bPNAVtUewsNWUicadTuhyj4q59yFE8mAK9KstbFKUfaNGy9f1Ny5HTmAvQ8hsi6yV1ovjK1DMHGvLwhUJrMom5?cluster=devnet) |
| ✅ | A received 0.25 SOL |  | 0.250 SOL |  |

## 9. rolling caps: new-destination cap and total cap (M-CAP)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #8 pay 0.08 SOL to new B: create + customer approves | 43786 |  | [tx](https://explorer.solana.com/tx/2A3eVH4MfxbaaWjjq8ArARQzGDzWnRaaADu9MTeWDt7LqemvHTMpmuCgocbPCj2UmqqoptCJi7hkNkR7xqKyGZ56?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 39906 |  | [tx](https://explorer.solana.com/tx/5E5D2ndNDDvnwT1q9qXX698sL7qqUj5V2vBmY73iRh4itKUw8HwcpYVjjhxtDL59msRNDmxLf5ui4wMxzESjhCdR?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1796479750) (expected Approved) |  |
| ✅ | #8 execute (new-dest total 0.13 ≤ 0.15) | 74116 |  | [tx](https://explorer.solana.com/tx/K7jfVWr4YZfZzkA1KkZHZjs7aWxyrC4zNMcwDPWd6YDiu2mM9UpKGdJ11nHhrX2ZvWz179quYJ8PnGiek6ErYDV?cluster=devnet) |
| ✅ | #9 pay 0.05 SOL to new C: create + customer approves | 60286 |  | [tx](https://explorer.solana.com/tx/n7Y72ZAkTsnVoUyAdpd72sFQkv1V7Kz2nxPBoyUSitTE5sSjVwJdfz5QYr7xD6fcukGKJckpDCmY3WFEQ6qnVta?cluster=devnet) |
| ✅ | #9 guard review (anyone can call) | 41406 |  | [tx](https://explorer.solana.com/tx/2h7awdQzXC9gHCrtniJ4DaG5vz1h3ZUrvWLdyErESz8RZ3rmxuV3XfscziRhy5udui9d8ehD5MFPpXfMTK7TWYAs?cluster=devnet) |
| ✅ | #9 proposal status after review |  | Approved(1796479755) (expected Approved) |  |
| ✅ | #9 execute (new-dest total would be 0.18 > 0.15) | 39316 | kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/5SixSdhRb7B6jkPnzoRuKzDy24hpMYUneFGSc1Vfwvtug3kmBzZweiHi6PBWzJ7seroDnFZ8aufwzZB9DvjDVZJ9?cluster=devnet) |

## 10. loosening the policy waits; Delay mode holds, then releases

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer set_policy(auth response Reject → Delay) = loosening | 12937 |  | [tx](https://explorer.solana.com/tx/4DjTbfUccvX5bXMwkgpoZyzookgtAFnvKDh6yj2HVCeQBwtvEjNepgV7WimjnEFJ2cojyzorPecWv77CvzE6QT3e?cluster=devnet) |
| ✅ | apply_policy right away (expects HoldNotElapsed) | 7013 | {"InstructionError":[0,{"Custom":6009}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/4Y66KTrC1oXwrEsMzhpUM9epq5T9Lemwaej6Rku7Hk3ZhF59T6hQeQEzkCsw458XZh47XtUqXSg6p12XJxo4yheM?cluster=devnet) |
| ✅ | apply_policy after the delay | 11749 |  | [tx](https://explorer.solana.com/tx/4rk5j5T36sgZkWnyqMENFLQneyAWbivdzKiDvRudMXs4XZciuGaZhpgCVYFB2SkSP2dznkbXgAvudrfRme5QDXN2?cluster=devnet) |
| ✅ | #10 stake Authorize(withdrawer → new key), now in Delay mode: create + customer approves | 50209 |  | [tx](https://explorer.solana.com/tx/2tc8ySEHPG1UR16Z6Wtk8A4p6Ufeofa8P9SvBnUnxais8BVGFc7wFLVRSDKAKHjov5ZY7J2xruBnyikuJ49GQatK?cluster=devnet) |
| ✅ | #10 guard review (anyone can call) | 41305 |  | [tx](https://explorer.solana.com/tx/3SxSNUeQEnywFG4YHp8iH7j4BZW2Hqxmq8Seip5P8oVyyrM3Hh9KP82TuKhak3E5dxv231JYmwdtDYXD31yoWbHw?cluster=devnet) |
| ✅ | #10 proposal status after review |  | Approved(1796479830) (expected Approved) |  |
| ✅ | #10 execute immediately (expects hold) | 27003 | kova: execute blocked, reason 13 | [tx](https://explorer.solana.com/tx/2ukrG5qHoRWNLS4hYyVeWKJu8aQfUAF1JXjUpDrVmJwf329YVBU46jW3Mpqrbtt2eWcYtcPgkx1PoLytRaRWG3V4?cluster=devnet) |
| ✅ | #10 execute after the hold | 61338 |  | [tx](https://explorer.solana.com/tx/127mzCXqwRHrprcV4AfxWvJDpLBjMsmQL7vF2KQKgrrF9yUUDN6tZE2ozXV3oRG2keCXhwytY8XVUZSxkfmZVFAY?cluster=devnet) |
| ✅ | stake withdrawer changed only after the hold |  | HUNXbo5xpjveodpEpHtVuXDGikJ5TzZXzS4nxuPjqBxj |  |

## 11. exit, phase 1: request and early attempts

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 bad exit shape (guard out, nobody can execute): config tx + customer approves | 36740 |  | [tx](https://explorer.solana.com/tx/3T32JDACE2VGm9GAetmUS16tKpTVv9eMSo46wgCzKKBq32cZR9uc6v7wH4STJtRh75eHZE5a4ty8ZLf3DMuBZZQm?cluster=devnet) |
| ✅ | #12 exit: guard out, customer back 1-of-1: config tx + customer approves | 44346 |  | [tx](https://explorer.solana.com/tx/4PsgYWr9WbdhgdMrDxzqA7vaZPYrXUrGFQbL8NXuNJJi7cpByA124WdqppbV1PFXanESt75tmDNhyiu27RjSHHeU?cluster=devnet) |
| ✅ | #12 exit before any request (expects ExitNotReady) | 11161 | {"InstructionError":[0,{"Custom":6011}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/3f7ej7iJauWmBPt64ysupGFuoTRJBCZiLdvaVqorzqqTwXKk3HPiuSHJ474yET4YbFGMzAiXusuiddTK69xgRzTE?cluster=devnet) |
| ✅ | customer request_exit (86400 s exit clock starts, event emitted) | 15621 |  | [tx](https://explorer.solana.com/tx/3FjPRFtSafBCGcXZD8zNgKcvhPBQs72mnQc7PT6pD4J8AhRLSJCGR2VCpFNnxSeSCkscQ3YRyibVdXc456CKvdwq?cluster=devnet) |
| ✅ | #12 exit right after the request (expects ExitNotReady) | 11163 | {"InstructionError":[0,{"Custom":6011}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/3ePk3Bzbpz1dxDDR2bxkcCHHoABn7BKK8KRrMLwKhBjThXEKuMXZFPmHHKqs8UCs83ejNQLpEuRxJRpvznzCiwgU?cluster=devnet) |
