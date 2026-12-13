# KOVA live scenes — devnet registered program-authority rotation (scenes 26-30) — 개발 모드(대기 단축)

chain: devnet · steps 39 · pass 39 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [26. install with M-AUTH response "registered rotation only" (policy authority = a separate registrar)] multisig AMPnV8PKcqKk8sPx5r4EbVLyBxSQY6WPdBQU6XDWipx6 / vault GCmTSrMZaVJaRssXi2uYxa9m64H9RB4bEJkdNLpsdLDT / guard PDA EYtnbWxBgRMLaf3vvr6nzmc7ET2wS7EhfV4pmfx4fupA / registrar VbKZFJUr5eLUdm7dWxdp478EeiadtMkuy9GuT3Nj8YW / target program 7V3cWYwSy7nyWoqAGWBh4SgJ6wGDtbPGpgfpuacDzGQD (programdata HKE1DPgYNxgqWhpbHsm1u9R4vi6cgZawrAsc8RQHudXB)
- [30. left waiting for kova watch: one registered rotation, one without registration] left for kova watch on AMPnV8PKcqKk8sPx5r4EbVLyBxSQY6WPdBQU6XDWipx6: #4 registered (expires unix 1797056773), #5 not registered. The target program's upgrade authority stays with vault GCmTSrMZaVJaRssXi2uYxa9m64H9RB4bEJkdNLpsdLDT

## 26. install with M-AUTH response "registered rotation only" (policy authority = a separate registrar)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 + fund the registrar 0.02 SOL | 17338 |  | [tx](https://explorer.solana.com/tx/2pwzveqp8JTFrwSYQCmsKoyxKifGHtU8MXTRipWWj8AWJX9k1hq7wiedAqn8eCCL5N3iZNEzcA1ys6svYXPbMmuN?cluster=devnet) |
| ✅ | KOVA initialize (auth_response 2 = registered rotation only, policy authority = registrar, customer signs) | 29180 |  | [tx](https://explorer.solana.com/tx/66jF2NUvZZLzD1YKH5GZBgVv9zubUAkcVVyJmcPdQL2kb5Zh3mBwMaGRTBtm77xvtvnzAsk5PEbbLq8yikShCA8S?cluster=devnet) |

## 27. a registered rotation: blocked (29) without the receipt, executes with it

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | setup: target program upgrade authority payer → vault (payer signs) | 2370 |  | [tx](https://explorer.solana.com/tx/2qaPE74z5iVgu2EgW1JTMQnPxjfnNUqzNp7X6ZsbLjkRk4VFvCNp3JRjesfbWJiXqhMmihYbgcfHKArx8JTd9aq4?cluster=devnet) |
| ✅ | #1 rotate the upgrade authority vault → payer: create + customer approves | 45459 |  | [tx](https://explorer.solana.com/tx/3oiioNfohbfoghnzRE18Vqi4vVi23SSQYpvrRN24KM8GRJqwBhmvdsYhapaWyHLSKqjxaEiV29BzBhSsYrXoz9Rv?cluster=devnet) |
| ✅ | #1 guard review | 45727 |  | [tx](https://explorer.solana.com/tx/5X9bdeotUw5HkfSWseJwGystLGc1BGbWUYW3cS97TPJNchTdAdUa7AmrDcidUN8iw9sMbAujphrPg9M43FZ7ztEg?cluster=devnet) |
| ✅ | #1 review record: Hold, reason 29 (RotationApprovalRequired) |  | verdict 1 reason 29 reviewed_at 1797056601 hold_until 1797056611 |  |
| ✅ | #1 execute after the hold, no registration (expects blocked, reason 29) | 33378 | kova: execute blocked, reason 29 | [tx](https://explorer.solana.com/tx/4oo8EEQuX8g7BEoFYrbjXeLRzm96QdUPNje9njDocJ6KT3YZ4vNB7j5Eu47kdMcSBzpWCYfw9phpjkq7eUKkpSJe?cluster=devnet) |
| ✅ | upgrade authority is still the vault |  | Some(GCmTSrMZaVJaRssXi2uYxa9m64H9RB4bEJkdNLpsdLDT) |  |
| ✅ | registrar register_rotation #1 (expires in 70 s, emits RotationRegistered) | 25112 |  | [tx](https://explorer.solana.com/tx/2tLMdRHRKnmqQ3PxKqasyMmtHPAmSmBTRZuNsRgfpkTn81kh3NtbHudXy6q94XArnDrNMX9H4dvaHVjH8wL9Bjvt?cluster=devnet) |
| ✅ | #1 execute with the receipt as the last account | 62018 |  | [tx](https://explorer.solana.com/tx/3aMpp1CmVfC5MV7dTzS3s2n4sKAuphypPRimPDU31Sp9MCHZUr526rH5jEMdimxTPqRtLqregydarWvPfVEw1ery?cluster=devnet) |
| ✅ | #1 proposal status |  | Executed(1797056620) |  |
| ✅ | upgrade authority moved to the successor (payer) |  | Some(4VG6wXfgJLJFFgxrLPSZzRfZqTqAgSzGcCSJwehUaP9T) |  |
| ✅ | registrar close_rotation #1 (rent back, emits RotationClosed) | 8168 |  | [tx](https://explorer.solana.com/tx/565MRSa5dTNvPoQWV9A2kkyjYkwrGZj3C7M6aovGJ1i2j9dLM1NTnfk6HfscRyYTCj594Pexd7eH8rfq29Pody2q?cluster=devnet) |

## 28. an expired registration blocks (29); close and register again, then it executes

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | setup: target program upgrade authority payer → vault (payer signs) | 2370 |  | [tx](https://explorer.solana.com/tx/2PMgNqc3nCcjzweWvwWyozFxFTpSn4C23ATAERj4reLZR83Y8zmARoCzi8JK2Rv5Lr3BkuN9RsddbePDRHjDq1Vo?cluster=devnet) |
| ✅ | #2 rotate the upgrade authority vault → payer: create + customer approves | 43959 |  | [tx](https://explorer.solana.com/tx/JH8Yvj5adtNjetGSA7AB1usuQg4A7bDMnEyCEBGnE4dWpA4Hs6RHExhMrFMRVD9GQmNh4afchwovMkUwkJC2yE6?cluster=devnet) |
| ✅ | #2 guard review | 41227 |  | [tx](https://explorer.solana.com/tx/3gtc1YJrA3jw5BFfTprk2aQ1GMmd9NEhdrF6z3dKGoEmRjrC5KBiGWSZzp6BXuerNFGnGuQ5rtJ3XJgaaRvGMw8i?cluster=devnet) |
| ✅ | #2 review record: Hold, reason 29 (RotationApprovalRequired) |  | verdict 1 reason 29 reviewed_at 1797056627 hold_until 1797056637 |  |
| ✅ | registrar register_rotation #2 (expires in 20 s) | 26612 |  | [tx](https://explorer.solana.com/tx/4ENVoiQcp9QVYuRvnTJTygKguUzGDLFs5YPXQ1Wd7h84CDodu673rhrdtW559SNZZQ3Uo91waJj5pWySkMT241L?cluster=devnet) |
| ✅ | #2 execute with the expired receipt (expects blocked, reason 29) | 35277 | kova: execute blocked, reason 29 | [tx](https://explorer.solana.com/tx/53gCKbg4REAJqtzBMowf98uhtRBTh99nwqdsBDHtj9FJk1gBwvd7TFCA993M2kq7nrPndbsSEDYgSxWi98gNUt1t?cluster=devnet) |
| ✅ | upgrade authority is still the vault |  | Some(GCmTSrMZaVJaRssXi2uYxa9m64H9RB4bEJkdNLpsdLDT) |  |
| ✅ | registrar registers #2 again without closing (expects already in use) | 11271 | {"InstructionError":[0,{"Custom":0}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x0 | [tx](https://explorer.solana.com/tx/2q1WSiZCyL1smhWk5vxmV3jQZaudDSTFETHQ3pg7bK1DuFuKsr2MrcPVVQ2QY6NQiW1WKKEPmWBRPY6u7FWpPNPS?cluster=devnet) |
| ✅ | registrar close_rotation + register_rotation #2 in one transaction | 36280 |  | [tx](https://explorer.solana.com/tx/3PWGua2eo16XXqUBVBNgWR1PxUPUg4FXQ4LmVyWCdk56sXxMEse4vQFwMT48LEHdknvpedwFHm2AWsMjpZN6vJLP?cluster=devnet) |
| ✅ | #2 execute with the new receipt | 63518 |  | [tx](https://explorer.solana.com/tx/6599p6EuUStoUHhwrgTPC5wJGatzcYwCoC3NxpXDjhJBC95SCQ2rmSxc3faAe7d9eDQjT97KqTVdZD2BeWwS8Z2i?cluster=devnet) |
| ✅ | upgrade authority moved to the successor (payer) |  | Some(4VG6wXfgJLJFFgxrLPSZzRfZqTqAgSzGcCSJwehUaP9T) |  |
| ✅ | registrar close_rotation #2 | 9668 |  | [tx](https://explorer.solana.com/tx/2uDypwCk95dAz6myNicF98RYjHiAofZvJKiwvKDft6hzGjM7M5RB1F8JrkHeaWuVi54MDoJPdpxGvgrTCTXmzVMj?cluster=devnet) |

## 29. other authority changes stay rejected under "registered rotation only" (program upgrade)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #3 program Upgrade from a buffer (loader 3): create + customer approves | 47259 |  | [tx](https://explorer.solana.com/tx/3QNnks8KkZiJ7kcANbpFqXb9KAhvtELoELLxtifEbz5yaiX1G6dZuYWHinmGDd4y1sgFQqTK5Loh1GRxJR96S8Ky?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 42725 |  | [tx](https://explorer.solana.com/tx/4M5t72FUtzg25zZkTGu1wrz1vZC9Zf22MyPy1D3gdKZBwHpfRTtqmUi5r2diE3QT83rTnEvoUitKGUX2dEerSUSv?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1797056691) (expected Rejected) |  |
| ✅ | #3 review record: Reject, reason 1 (AuthChange) |  | verdict 2 reason 1 reviewed_at 1797056691 hold_until 1797056691 |  |
| ✅ | registrar register_rotation #3 for the Upgrade proposal (expects 6018) | 27774 | {"InstructionError":[0,{"Custom":6018}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1782 | [tx](https://explorer.solana.com/tx/2Soa7j95ZfYUMeQgYZABgVJ9hF3VR52cnNhD7vmq46Vkry8mzn6Kgm1PFWSPBV9A2yNA8rUsDD23cFGkGbS2oD2z?cluster=devnet) |

## 30. left waiting for kova watch: one registered rotation, one without registration

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | setup: target program upgrade authority payer → vault (payer signs) | 2370 |  | [tx](https://explorer.solana.com/tx/4UDKW6w7nGpNgm6P2xEnqGwdbD3D2hKRMdKnF2mr66ZxvUdy2uVX1NGjSuNf7Fd5Ldm6BkWh5WKNKZiS8TmKt8oG?cluster=devnet) |
| ✅ | #4 rotation A (will be registered, left waiting): create + customer approves | 45459 |  | [tx](https://explorer.solana.com/tx/5X9X1CEPTmExcUJdBg3jnhk6SRk9CLQVWYdGiMtR25DQEb6XY6hw3LCpnnfC9v6Yepzf2vmczecBwt4VJ9quHVuB?cluster=devnet) |
| ✅ | #4 guard review | 42727 |  | [tx](https://explorer.solana.com/tx/45SknLb7Eixa8qkjm1ZgcxwVfjwUSQ1vgh3nfCwrAsk4HRA6KEW1jY9hwLU1c1QGsGLiMZHVsz6uyc74NEmRdKEo?cluster=devnet) |
| ✅ | #4 review record: Hold, reason 29 (RotationApprovalRequired) |  | verdict 1 reason 29 reviewed_at 1797056697 hold_until 1797056707 |  |
| ✅ | registrar register_rotation #4 (expires in 7 days, expects RotationTooLong) | 30531 | {"InstructionError":[0,{"Custom":6026}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x178a | [tx](https://explorer.solana.com/tx/H8ka7dn9p8kDh7ChxZN2KWr8BGrcM2fFdzTv9sDNKbvKFpRHENQDcwdu7sUyshjxgdBzVxNWiDJEtUdrscTxXHW?cluster=devnet) |
| ✅ | registrar register_rotation #4 (expires within the hold plus one exit delay) | 29612 |  | [tx](https://explorer.solana.com/tx/52Z7T2LHGUmyCxs1YbwkNkjCRGWgCveJSUEouGsFMdmieGkuFvLV6jmThHKYLwfoUm3m2x1PkDiTPDJfYR7TAueL?cluster=devnet) |
| ✅ | #5 rotation B (no registration, left waiting): create + customer approves | 43959 |  | [tx](https://explorer.solana.com/tx/5rb78nMcWTxQ2ZS2HRkSSgZatNjThncg8akS9BWmUD1cYgoig57PigNn3PGT7dPTT5VMzU81JdCyzeSZvQF5yE1y?cluster=devnet) |
| ✅ | #5 guard review | 44227 |  | [tx](https://explorer.solana.com/tx/4TUbek9pGRxAv9V2WF8HY1YGYHSC6Pf4riVx6vm3bmanrHp2PSY6bcoy7WkMe1XVdkba42KEAPUrQ4eAcGvw94tC?cluster=devnet) |
| ✅ | #5 review record: Hold, reason 29 (RotationApprovalRequired) |  | verdict 1 reason 29 reviewed_at 1797056707 hold_until 1797056717 |  |
