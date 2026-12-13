# KOVA live scenes — devnet phase 1 + 2 (exit) — 개발 모드(대기 단축)

chain: devnet · steps 75 · pass 75 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard] multisig Kz2ugP4qp62cFw5KEeprJfT58gB4eTAqGABYJ8P6Wbi / vault GUHTC1ZJQZnxQvUwwLRw8LhrME3usRhA1yPf1MWoh2gt / guard PDA J3PLVPahbSUkDVAA4GcvvnL87iV1PhoTamwLjfNWPsHg
- [4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later] approval for #4 signed now, before the proposal exists
- [9. rolling caps: new-destination cap and total cap (M-CAP)] devnet 생략, 로컬에서만 확인(실제 1시간 대기): 아는 주소 A로 0.19 SOL씩 보내 시간당 총 상한(사유 11)에 닿는 단계. 새 주소 시간창(1시간)이 지나야 A가 아는 주소가 되므로 대기 뒤에 돈다
- [11. exit, phase 1: request and early attempts] exit proposals: bad #11, good #12
- [reclaim 1. close the review records of finished proposals (rent back to the payer)] reclaim: 10 records closed, rent 7776500 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim: config + book rent 12321375 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim total: payer 14680875282 → 14809242432 lamports (+128367150 lamports, fees included)

## 0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  | [tx](https://explorer.solana.com/tx/47EWFjAs3nGP4Fks5kKVqV69aTYKCdoorbnaq4fYnVVnuLx8oEhEVv81ckMyrLguyKAxtoCAaaV7BKo2zgD66s1i?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27681 |  | [tx](https://explorer.solana.com/tx/3Vw9DJCUEGKHqz1nByed5YzDgUB4gxnRD9UnYb6sgEjhJQtsRfmtqnjnRbs3PeuT6Doa7c4kpBWLqv9fpY5nGZH4?cluster=devnet) |

## 1. normal payment (0.05 SOL) passes review and execute

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #1 pay 0.05 SOL to A: create + customer approves | 43786 |  | [tx](https://explorer.solana.com/tx/28zFJ3EfJUNrcghMeaq8ciDNZScDUZriQunh83yAAh9gbS8j5msPTT6AD6wTsJPLDSDTb35DVLxMWC3qp7WxAEFM?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 42717 |  | [tx](https://explorer.solana.com/tx/NyK4S1NEkvKWgTNBWBYwCEyGAcx6KR72xLdh7Y9vdTpu2j4wVFtZLKUSnAJNyV7eyaHJcVyNYKoXXbn442UTfTf?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1797134646) (expected Approved) |  |
| ✅ | #1 guard execute | 80235 |  | [tx](https://explorer.solana.com/tx/4sjoiCWZUxhqoBsrUBT4VoUjStS21CtQ6PPLe7z8yW5cu8zLeXeaGf817gTcyhvcSPuPfpDYr9AHrppQ5Lzf8LoW?cluster=devnet) |
| ✅ | A received 0.05 SOL |  | 0.050 SOL |  |

## 2. Kiln-type: stake withdraw authority change hidden in an approved proposal (M-AUTH)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | real stake account, staker + withdrawer = vault | 7906 |  | [tx](https://explorer.solana.com/tx/5L5uJYy2nPePvKEekPdfunaELKaRwjPiEK2tKw2YsEPeaYwuzXXQLKchFN4GE6V3fufaHkrGff8crM7jjxcCwt5q?cluster=devnet) |
| ✅ | #2 stake Authorize(withdrawer → attacker): create + customer approves | 50197 |  | [tx](https://explorer.solana.com/tx/55f5qFTsQdzaz2CBV7Pw59e9D37krWdD1Y1PM7WV2eDP9EyoxzyhwKY3asB5iGM5Yq6mie58V6aJog7VFVS2mtL2?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 39470 |  | [tx](https://explorer.solana.com/tx/2unRECfEQ2pkZuxo7NqMb3vEmPoXD1yVBhJFdfsrfSCDNBLNLrfdDJ6PGhshWDJrRPLKdxbM1gQN7kxPcWcZshqT?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1797134652) (expected Rejected) |  |

## 3. owner phishing: system Assign of the vault to another program (M-OWNER)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #3 system Assign(vault → attacker program): create + customer approves | 48561 |  | [tx](https://explorer.solana.com/tx/EssxN18SqDvnZCQGgyJvY7uzJQ6SueeGWTL8pF1VzNMG6m8WDeQnDtARZ5UnMim7hkkaggMmtqJGmdYnSEu9yyJ?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 43840 |  | [tx](https://explorer.solana.com/tx/36QVcw9FsFpuTjksckVDBvrXE8f7fqQDgZJnm45z4FUZiiUFVMh3BvJRp7yM8q6Uj3UrjGREd6LNdCtW2QU8C6Th?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1797134655) (expected Rejected) |  |

## 4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | durable nonce account (authority = payer) | 300 |  | [tx](https://explorer.solana.com/tx/4PVyFvWqV2FdyL7bMvngRitxea4VrBkmuAN61vGECBtrHSPjxXtgBgS44Exe2hHu46vHfebYFRS1mQLgMKZ6omNM?cluster=devnet) |
| ✅ | #4 upgrade authority → attacker (created without approval): create | 37371 |  | [tx](https://explorer.solana.com/tx/3nbLuB7mUhvuwNv8wNkPBvzhmbTpQ1LRdeZsRQyainPFvjhavS5aayGxPRJ4zNKgVhNguE4rzakJmxMxbSsrzMpW?cluster=devnet) |
| ✅ | #4 pre-signed approval submitted later (lands) | 8424 |  | [tx](https://explorer.solana.com/tx/5f22JRVo8rffCYpD1R9k6CtbGtPEnGqNK4jrEgUDmJ6cGstor76yneFWnaVTSLpdcYPzkCxWHfUWEFo9vxHRqqG?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 39452 |  | [tx](https://explorer.solana.com/tx/5oBQz9A9TfpQjD5GiiFMMCPtDDBmhbCT1Nto3uZEhwNiFoHBZGMJgNUU7Y8SPQf7n2jykbB25gQGP4p5Rdo9jmTj?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1797134666) (expected Rejected) |  |

## 5. config change adding an executor (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 add attacker with Execute: config tx + customer approves | 38358 |  | [tx](https://explorer.solana.com/tx/32guJL5jvgmg4BK4NHJQCfMZJSJs91zikeWdVsjYPHz5hvFjLhJukYzpP4uPedXb4UowZMVuEaEwMicp6j4usMi2?cluster=devnet) |
| ✅ | #5 guard review (anyone can call) | 43489 |  | [tx](https://explorer.solana.com/tx/tTCz84PM6Wee6BYW3raNkeunsAVVk7ExHbjjJdMMLrFSAwiPFoKQ1WRgnsYDg4RcMo4ug4WrBH6nkHZpsZwtmVb?cluster=devnet) |
| ✅ | #5 proposal status after review |  | Rejected(1797134670) (expected Rejected) |  |

## 6. Binance-type: plain transfer to a new address without attester proof (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.3 SOL to a new address: create + customer approves | 48286 |  | [tx](https://explorer.solana.com/tx/3fwqemQVeeyuXbVvhqUVByqJzJF69Vkgq6XYemAjQimLxMyQZbh4Y39U8YhLvhzD9rngByLnXxNTSjj98ciepE8W?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 41217 |  | [tx](https://explorer.solana.com/tx/7UhS2ppLAWNLYwGkoD11F6nA1XeBzPmAvqd8SP3QNK5M1LyEymBbWg7McnD8dj3AysiduPXMeCRt9GdGfarhLG5?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Approved(1797134673) (expected Approved) |  |
| ✅ | #6 guard execute, no proof | 44699 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/4V7TUz9SeFt79GN835QSZFaA917fCaQMSkhn8pKkAFWwvtC4Ycirw7v5UynkQzaLKXQ1usCSY389zaAdwXBCyBsZ?cluster=devnet) |
| ✅ | thief got nothing, vault unchanged |  | thief 0.000 SOL / vault 0.450 SOL → 0.450 SOL |  |

## 7. bypass: the customer member calls Squads execute directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 direct vault_transaction_execute by customer | 16021 | {"InstructionError":[0,{"Custom":6004}]} Program SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf failed: custom program error: 0x1774 | [tx](https://explorer.solana.com/tx/64yTYyuEBQiu6WoxPG6sNCngTwA9XVEKBT2hDNxiGYGVtbWNA5m3tK3MeiFoFn7qx7wKZGzG77DBPHgDHCiDo2Gi?cluster=devnet) |

## 8. large payment with a valid attester proof passes (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.25 SOL to A (known): create + customer approves | 45286 |  | [tx](https://explorer.solana.com/tx/yvjXT3e8jqVrMuX5p1XL9uph2abB12Xzosy8w9TuPH2WAbsQ5a2SqmDtPW5bw6VA7s9SKiJfQKEdWFcq5d2EwkY?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 41217 |  | [tx](https://explorer.solana.com/tx/4F5BT5RvBCJ4K5Nk3j9JQ8wjGfGpmpVPuoaW7Tri3oY6eeSWJvedRqkac4LTijw4qp8cJMtd313LFaXT7VUfmyJg?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1797134679) (expected Approved) |  |
| ✅ | #7 execute with a proof signed by the wrong key | 48436 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/27rzjqNGU5ahMacRtsbC6W4ezxXkeyABXRYuUk4Wq74juF1kmLZLk4R8p5ZjkExWKghNpJM7yexpQ5uZbkA7xGCQ?cluster=devnet) |
| ✅ | #7 execute with attester proof | 70902 |  | [tx](https://explorer.solana.com/tx/6Unyp5UoMTHvkfEigPoak69pXMbFLx7XA6JT3JYQHmSTeZjPk5AGMeSgRsGzzDRxV4yKuPDbM8epws4RxDiZxik?cluster=devnet) |
| ✅ | A received 0.25 SOL |  | 0.250 SOL |  |

## 9. rolling caps: new-destination cap and total cap (M-CAP)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #8 pay 0.08 SOL to new B: create + customer approves | 51286 |  | [tx](https://explorer.solana.com/tx/4AdAHEp1mE7JukoHgYb4TdNJvWdxq8Ju4sVmZsrw451XhDxbb7hFiypG4L6GCoXchhrmB5o93dLTRFZcQMs4qA6v?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 47217 |  | [tx](https://explorer.solana.com/tx/km19MQEUy8B1AbUDWiFk4Sm5vPyJmrc1cwKRY4tyu7QTuSy4qwAN1zqqX5eKjGL3Pf95fubcw5D3RDxu9EKHwCs?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1797134686) (expected Approved) |  |
| ✅ | #8 execute (new-dest total 0.13 ≤ 0.15) | 80605 |  | [tx](https://explorer.solana.com/tx/Aji9nQ9PvSUzVrBXLXLNjn21pTHa8NdLXH7PdpH7MnkVCQqk3hL1KNREB1e8MCj77QMgyqkLaLZMp5FnyHQbVJ6?cluster=devnet) |
| ✅ | #9 pay 0.05 SOL to new C: create + customer approves | 43786 |  | [tx](https://explorer.solana.com/tx/3YsUk7aKEzCu4S2P45Vy39tceqgMVLvDmG3oFmLrFDaPx3YFGkHuSChBXeLuNtv9XYGsHxFU9sxt759yL5Nh2wd5?cluster=devnet) |
| ✅ | #9 guard review (anyone can call) | 44217 |  | [tx](https://explorer.solana.com/tx/3wjiXkUTapLsUj9U4KcpuRvHf5HfuECJ7DUkfKTHiJLZb5eYN2DgEoR8ds5d6PgRSuVU8jN9ySqxy2xcJmY1Ym1Y?cluster=devnet) |
| ✅ | #9 proposal status after review |  | Approved(1797134691) (expected Approved) |  |
| ✅ | #9 execute (new-dest total would be 0.18 > 0.15) | 45501 | kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/3he5pG7bp9ZDZiVSGuNMwkmvSxinJEvzmETxXm3pfM7kii49FbMQ4SyEzu6Fuwsg76RbxLboMMY5xSRtZd5haw6a?cluster=devnet) |

## 10. loosening the policy waits; Delay mode holds, then releases

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer set_policy(auth response Reject → Delay) = loosening | 15283 |  | [tx](https://explorer.solana.com/tx/4co3HhzMMZEJ7JEd1UngzfKpAN6rf43pSgo29yE8jTSPLzsBbskMEEXhu3jRijoQ88xF1ZUU3y7FRo2rv4tBjS1u?cluster=devnet) |
| ✅ | apply_policy right away (expects HoldNotElapsed) | 8124 | {"InstructionError":[0,{"Custom":6009}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/38owdvPBoT3QASbKLhzYnRnLmy1Z5srVwJ2eWZPBxFWvtJykvDevcVLabZP2AfLG2Us4TZ2GRmRzMz7PVNDyr8ms?cluster=devnet) |
| ✅ | apply_policy after the delay | 13191 |  | [tx](https://explorer.solana.com/tx/4Ps5HLhoFfwzC6AjnK7kqDVcdYojHnf7TWURq9NSfQGqPXtSsTACTaJbWrJUAoCjorojmjdkwfM6b73nsVwh581j?cluster=devnet) |
| ✅ | #10 stake Authorize(withdrawer → new key), now in Delay mode: create + customer approves | 44209 |  | [tx](https://explorer.solana.com/tx/4RqLitq1XUSyXQo5bfwQmzcj9ykkCZgk954MDs2WHezX3wNTcRBFJgdUxUJ6AdM5x1sL3TpCjCKzyeng9Xz3kGXi?cluster=devnet) |
| ✅ | #10 guard review (anyone can call) | 41141 |  | [tx](https://explorer.solana.com/tx/3FscS4nKeCuQGfQj16p9SKApnzM1PftFfyw9MUQ92cTPTK2HTLh8R2DUMdUhojPMAMid3QAMcvFRd7d9pWzpSqgu?cluster=devnet) |
| ✅ | #10 proposal status after review |  | Approved(1797134826) (expected Approved) |  |
| ✅ | #10 execute immediately (expects hold) | 32029 | kova: execute blocked, reason 13 | [tx](https://explorer.solana.com/tx/49oFxKD1ho9kdjqMdXWUFVHYt4AK6bUrJGBJkiwHAH3Lpyh5nz6E5wdGrMvcJ1urjRhh5e9uhe2n1SRgbLMXEycD?cluster=devnet) |
| ✅ | #10 execute after the hold | 67979 |  | [tx](https://explorer.solana.com/tx/2YChTDNHifnpM95rVSfW1CYsbHj3zfoR9DfNtpGaRNgtjxG55KDzLFPfenhHaW5AkNLg5gMaZEPUdeeEW4Z5d4ix?cluster=devnet) |
| ✅ | stake withdrawer changed only after the hold |  | F4cBdtmnJguFkMbnZTz3zAyt6numZNbzch6vSuoJHbNy |  |

## 11. exit, phase 1: request and early attempts

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 bad exit shape (guard out, nobody can execute): config tx + customer approves | 36740 |  | [tx](https://explorer.solana.com/tx/49EFHQM7ufVmhK2GTMiRNd8cRN8utVXLjygYf6V7tdtZJDf4rafLFegby47dQsA2KsXgkrQt5s1djHECaXz3rwzc?cluster=devnet) |
| ✅ | #12 exit: guard out, customer back 1-of-1: config tx + customer approves | 41346 |  | [tx](https://explorer.solana.com/tx/5zbZi8181wzJgvdg4kgLfpvkgCC2y4zYVqbkg8Ng4mCg798AMWZz9A9epfZsu1yD95yz3aRH3nLnxQewKVopvMAo?cluster=devnet) |
| ✅ | #12 exit before any request (expects ExitNotReady) | 11930 | {"InstructionError":[0,{"Custom":6011}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/UJmKGiimTJvj3BdkyP3LZUvmbzpzpSP5LrLUDCp81WZech5um3rugiFQ2zwjq5LavfMK4TSs3ocWuB8KHikqBSa?cluster=devnet) |
| ✅ | customer request_exit (120 s exit clock starts, event emitted) | 16979 |  | [tx](https://explorer.solana.com/tx/5Lct4dFw5kzpWVndmJpSpiTKAy7VKcWwgxeFNr7AYgdrTnwqqtbDyiicvagPLqvWdpLjKwx5rELUyDryEnAk9AVY?cluster=devnet) |
| ✅ | #12 exit right after the request (expects ExitNotReady) | 11932 | {"InstructionError":[0,{"Custom":6011}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/4rFwNQvVaGFgQPCDWPLbJCt6gKZ3u558xsDDSz8g9EryAaEg7AAbPX8rY4roVKAbheihVhjGfD7jew2uAtj8yKNC?cluster=devnet) |

## 12. exit, phase 2: after the delay anyone can finish it

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 bad shape (expects ExitInvalid) | 13682 | {"InstructionError":[0,{"Custom":6012}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177c | [tx](https://explorer.solana.com/tx/5rqQjH8NabcgnqpLLJzQB6HrYZhjeFvztEHZZwstD2duMAT8M3mm2734vPqT5gFfbW1CuNzzfQiRBzEHKUrpcpMa?cluster=devnet) |
| ✅ | #12 exit by an unrelated payer | 48384 | kova: guard exited | [tx](https://explorer.solana.com/tx/4b1DjHRJ7BfL85X4cLckdyhCnLVWeDpML8By51wZgNgLZW46wQ3QyezTgwzZV5wMTwpPEvQATfyViLp2ztVGgfDr?cluster=devnet) |
| ✅ | multisig is customer-only 1-of-1 |  | before threshold 2 members [3, 6] → after threshold 1 members [7] |  |
| ✅ | #13 customer pays 0.01 SOL alone: create + customer approves | 44196 |  | [tx](https://explorer.solana.com/tx/mBJF8PhFg6UYLmqVAxAV926SAjoDtacVsJkoECiZWYjSFH4XAF9SgrEZeTxH8CZkVnGCC2FpBt5Du5pTJAZ455x?cluster=devnet) |
| ✅ | #13 customer executes directly (guard gone) | 19889 |  | [tx](https://explorer.solana.com/tx/5yrkZNAtXW952VborPrUxgEALkSX1z6zkuvVrRdeYdchuSNpwnP8oMsPhvqVjUREBJbLcxyzzDsBfUmsB4XSiRF3?cluster=devnet) |
| ✅ | payment landed without the guard |  | 0.010 SOL |  |

## reclaim. the customers take the vault SOL back to the payer (normal paths only)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #14 Kz2ugP… return 0.11 SOL to the payer: create + customer approves | 50196 |  | [tx](https://explorer.solana.com/tx/53hD4D7vou6bHubZdEgjXZiZjez5CD1ADaA6nVJzaBqcYE2CwCfVCFtptiQ7UQE24TVkuWjjgbaS4yo1yLXTmrvT?cluster=devnet) |
| ✅ | (observed) #14 customer executes at Squads (guard gone after the exit) | 19888 | landed  | [tx](https://explorer.solana.com/tx/TiYvw9PaxNYauvNoXRuDALLJUCV64QNnY61rcf7WvHvHynLittNTfZGN22G84bqpXH1vX3fPvmBHAAiVbQqsJ9Y?cluster=devnet) |

## reclaim 1. close the review records of finished proposals (rent back to the payer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) GpMhQU… #1 (Executed(1797134647)) close_record | 13612 | landed  | [tx](https://explorer.solana.com/tx/mxFCE5yGGH17z7znDMdnNkCEi6GthhjyjeDmvgjPaZBCsx1xb769n2jmAbWXaiEWUPMeU4usG5J7tcYxm4adVmP?cluster=devnet) |
| ✅ | (observed) GpMhQU… #2 (Rejected(1797134652)) close_record | 16612 | landed  | [tx](https://explorer.solana.com/tx/27rjWmDLezD9jzQq9SeNVL3d65LpJcZxNmDQRkh41D9kdaheJ72RoGMXHjBq9PctF4xUGT3Zxxtu1CCcftP99maW?cluster=devnet) |
| ✅ | (observed) GpMhQU… #3 (Rejected(1797134655)) close_record | 19612 | landed  | [tx](https://explorer.solana.com/tx/4poZvCsXYNaUGtTUKEAc4fiHqiu3HGcrT8bNJqU8LruEMoDFoNLbQ1RijUpGj2W15zKE2t5MW1GGdtj6jpPJrGMh?cluster=devnet) |
| ✅ | (observed) GpMhQU… #4 (Rejected(1797134666)) close_record | 15112 | landed  | [tx](https://explorer.solana.com/tx/5yjJcXCyAwZFQQAZdK3MwkcsLWJppPaTx1UTuMtC5D8mR2L7cLiqAWFCeqn4A87hpypno2g4EP38KJDSaNvuyG1K?cluster=devnet) |
| ✅ | (observed) GpMhQU… #5 (Rejected(1797134670)) close_record | 13612 | landed  | [tx](https://explorer.solana.com/tx/3PEzqiJbatYsJLBjvoZZXftkSy9M699XT13QRLhZm7XJafyb4CrqRmd1mKPGGP3YJNLisYrD4YLeYFN4Qpt2s19z?cluster=devnet) |
| ✅ | (observed) GpMhQU… #6 (Approved(1797134673)) close_record | 15112 | landed  | [tx](https://explorer.solana.com/tx/2BcswgiJTuoHE6tgmx8CFUDoqeJb7vTowekivxRidin6MyNZaNpA1GQwEgjveSPLrRApbXtibi7yn2hMLoRGYyZZ?cluster=devnet) |
| ✅ | (observed) GpMhQU… #7 (Executed(1797134683)) close_record | 13612 | landed  | [tx](https://explorer.solana.com/tx/3Q47AooM9PkbhURDiXY8hwJwXhYPYK48yVpH7TF3SiDFD9RLSoT9xHvFeJWnWK3TSsJodsZ8kk7uPb5rENiW3QnY?cluster=devnet) |
| ✅ | (observed) GpMhQU… #8 (Executed(1797134688)) close_record | 18112 | landed  | [tx](https://explorer.solana.com/tx/3ABtZzis2z1VFV88azxGvMJkfE4qU8cbAeMb7ERRmLsecNAWzyjZ5zYLjD1WHmxV9qHbrmCALLxmmu8pzYHq5SWN?cluster=devnet) |
| ✅ | (observed) GpMhQU… #9 (Approved(1797134691)) close_record | 13612 | landed  | [tx](https://explorer.solana.com/tx/5QQvWoetxEyoaE9xCvguH1xiBhATQ4ygyesmQsKLGwWjJw4Zn5BtkUytwdzNhtjTt2yPwTwZUNsLigo7kZFACMHF?cluster=devnet) |
| ✅ | (observed) GpMhQU… #10 (Executed(1797134844)) close_record | 13612 | landed  | [tx](https://explorer.solana.com/tx/4E96cnWVuWAqR6mjMF7ouLMpEghgvLepVWVqWWtL4t3vJbcQk4XnkzMa8wYyLVUPWCsCDWQ2CREqfBeVYyXLuFC7?cluster=devnet) |

## reclaim 2. close the config and book of guards that exited (rent back to the install payer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) Kz2ugP… close_config after the exit | 9803 | landed  | [tx](https://explorer.solana.com/tx/3BXJdHnbcjzusAhY3VKv2HWfBuaPiCAXyaiVEkATwi7eu5LiFtXERJndE5MVXw13JvU2YEXjeoE93SKRuv85n1rA?cluster=devnet) |
