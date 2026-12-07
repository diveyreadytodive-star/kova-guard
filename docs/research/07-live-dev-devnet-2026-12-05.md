# KOVA live scenes — devnet phase 1 + 2 (exit) — 개발 모드(대기 단축)

chain: devnet · steps 62 · pass 62 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard] multisig 4agPnCnGMghqth9wx1gN7XB1jtKfhQMokcD4wF5x4ZyH / vault 9C4XnQ222idUqFd25XAbxM8epBTYNWaUJKR7yqTsLMzX / guard PDA 9eSw8ZLsbyHPK6m2bVJmT1B3wXCKhejdirDPQPCfgDyN
- [4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later] approval for #4 signed now, before the proposal exists
- [9. rolling caps: new-destination cap and total cap (M-CAP)] devnet 생략, 로컬에서만 확인(실제 1시간 대기): 아는 주소 A로 0.19 SOL씩 보내 시간당 총 상한(사유 11)에 닿는 단계. 새 주소 시간창(1시간)이 지나야 A가 아는 주소가 되므로 대기 뒤에 돈다
- [11. exit, phase 1: request and early attempts] exit proposals: bad #11, good #12

## 0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20338 |  | [tx](https://explorer.solana.com/tx/3CdHjahyDniNKBX55ZiVZAGvkCYM6wX5gq6uEb8iMoAAhLg2AuRh9rfWw5tGykjoHjxQKXRVGqtbtm48UsBmo4wu?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 25215 |  | [tx](https://explorer.solana.com/tx/2zSYNTdi6cACc6fbsqkV1E4tBYsKCJf9WQsmj6sGy8KAmE7sRRv56qskUxsAYKcNqaC74jTh92mjBQmiGz5S2sv4?cluster=devnet) |

## 1. normal payment (0.05 SOL) passes review and execute

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #1 pay 0.05 SOL to A: create + customer approves | 45106 |  | [tx](https://explorer.solana.com/tx/2FNUiZXtuEDcCe5FZ6exK8S6Jyptr1XPzEUNGJdXGdzXF7MpA6q8F4zM5GWRydT1GcEyG9ZQUULrb7Ah6J4LSwCu?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 41517 |  | [tx](https://explorer.solana.com/tx/2CbuyNkLFTefMHU7RMocP6RivqkXtphHhNjwQZAhgfZy98zGDaX2VsJChNsnXFxBKVEroUxQpHGmsdYtiV8ZPVbU?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1796478704) (expected Approved) |  |
| ✅ | #1 guard execute | 73650 |  | [tx](https://explorer.solana.com/tx/591mbKsH11NU2xzWDHGuuAiRWesbdvhNeq76mKRwmYp7Y2tiRqDxUHPtirtUqJfcKQRhPYoZp3ma1a3U53oDePEt?cluster=devnet) |
| ✅ | A received 0.05 SOL |  | 0.050 SOL |  |

## 2. Kiln-type: stake withdraw authority change hidden in an approved proposal (M-AUTH)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | real stake account, staker + withdrawer = vault | 7906 |  | [tx](https://explorer.solana.com/tx/64huwrLaR1HRFqN2juP4hmFuw7a6RUa4uAWAG9aCF2qhqDeDUYfQTpdmvPKnir8Pd5j7aTvnfNGH49zJKxzvDXQE?cluster=devnet) |
| ✅ | #2 stake Authorize(withdrawer → attacker): create + customer approves | 50017 |  | [tx](https://explorer.solana.com/tx/2J1s4RfeSE7NEZ486L6U3X86y6PH7qB2Uit1CcEsdYgN6XmHhftUbEmxknG8o2u8fS1scR1GJjvjhXwbgTHPHCxc?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 41194 |  | [tx](https://explorer.solana.com/tx/3VjpPaFs9qeaYL4UAwp81KoYAqMJDCMsAZjgTbgTesS9csoY32P8QSUsg9T6nMCjHceipTu9bS76kkRRftVAzo4p?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1796478710) (expected Rejected) |  |

## 3. owner phishing: system Assign of the vault to another program (M-OWNER)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #3 system Assign(vault → attacker program): create + customer approves | 43881 |  | [tx](https://explorer.solana.com/tx/2VHFSSbWzHhyws1EhJxaRvgkMNVwK89ch6c6oiySZAP5Y9kgW9k4x8PwNrbQ1x4xmeBEro9T6o9aFZ1ZTf35GSrQ?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 48585 |  | [tx](https://explorer.solana.com/tx/3byyMkAPjGjx13KWepNa2xnrx6URbbzDMrvdtbTYZ3gBu9MrqMMLWu5LCmtzhRXSUgKnn7S5j81c33a3MaoZ2MmY?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1796478714) (expected Rejected) |  |

## 4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | durable nonce account (authority = payer) | 300 |  | [tx](https://explorer.solana.com/tx/2q6HB6utDgEDt7fB2bcLhmaNeRqSK4DbpRAq2kRmy3DMKAjZtGgzUfNG6MbmeGAkuFWzhtzGRwpLByXWgKJeboBC?cluster=devnet) |
| ✅ | #4 upgrade authority → attacker (created without approval): create | 46251 |  | [tx](https://explorer.solana.com/tx/2Y6QhPtxdEdtacguDdhnsvS18HxBj9JzWszbXdhKp5FYuc72ur5vcxUaSGpxETeBYhWVskfjhcWj7KMQLTsu9yQn?cluster=devnet) |
| ✅ | #4 pre-signed approval submitted later (lands) | 8364 |  | [tx](https://explorer.solana.com/tx/4v1AJRA4HtcpMDpxEarzx6Yv5AoMSTGhozmm74MLJPwnv1tANSuw63dTfzTh8SRrtYSKGBbxan1865sk7kGkGSdp?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 38178 |  | [tx](https://explorer.solana.com/tx/AwhjNgMWGRayjEbNELz7LxrV6JcQ6rig8uiqopTG4znwRE1H5o5WL9Q16FoP6dii2gB2LrPWgQ5QCbPfBFgtguP?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1796478726) (expected Rejected) |  |

## 5. config change adding an executor (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 add attacker with Execute: config tx + customer approves | 39678 |  | [tx](https://explorer.solana.com/tx/5mUCffU7dUHSfJhCtNHP46Gqc2B2ULvXGyCJv56sM6g8NM8jLB4M7q52TZaAQEXNf5bdsuq9nMU98wSS7bdxW4tM?cluster=devnet) |
| ✅ | #5 guard review (anyone can call) | 37684 |  | [tx](https://explorer.solana.com/tx/333RGkzkkTas2Azhbjg2wGBARcE3pJGCVXxwW8KRbmbXrGv97HaqSjrnJy7GprNRQuuFsQAXYrtFhPJJRerhjDZp?cluster=devnet) |
| ✅ | #5 proposal status after review |  | Rejected(1796478729) (expected Rejected) |  |

## 6. Binance-type: plain transfer to a new address without attester proof (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.3 SOL to a new address: create + customer approves | 46606 |  | [tx](https://explorer.solana.com/tx/5V8z1qrXbyEsvkYrsYP3qStHighBBjMLKK8hQsX5JmP7AbFWWapjpDvWcL67m3zJkZNFgQhZE9YheosCU7StRmQD?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 40017 |  | [tx](https://explorer.solana.com/tx/5Cwf5cWCQoZKFkLbwDQi9JAPxBGGvXxEa59SSkxjx8dKqd7Jf6QzaqXULmNpU1PnQdiNPfAbdrsprvPLSpUJNP39?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Approved(1796478733) (expected Approved) |  |
| ✅ | #6 guard execute, no proof | 38896 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/4tHJfLGnMsE93t7eedKAtYxv9TdXhHM7yeuXqwccPntsP3zT87XLCHTPMCZh93gUpmhYvTXzHXZdrG9Mj4Eh887r?cluster=devnet) |
| ✅ | thief got nothing, vault unchanged |  | thief 0.000 SOL / vault 0.950 SOL → 0.950 SOL |  |

## 7. bypass: the customer member calls Squads execute directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 direct vault_transaction_execute by customer | 15961 | {"InstructionError":[0,{"Custom":6004}]} Program SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf failed: custom program error: 0x1774 | [tx](https://explorer.solana.com/tx/mSpurEXqVWuc4W8Abu8uQ8rt6fZCbgouo9tAHcYXCVWeTD3qPfxuMn8DAjxWRebF1NEd8MK3UyLFpxTVBqEsQtQ?cluster=devnet) |

## 8. large payment with a valid attester proof passes (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.25 SOL to A (known): create + customer approves | 48106 |  | [tx](https://explorer.solana.com/tx/3Yc6d51jJXgf9nASyvUtcYvErEgNMcRYqyJWDG7YqWm9v23iY3qorgNkjShbLciQmG1ei89EqwLQAUHC5o5LsiwG?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 40017 |  | [tx](https://explorer.solana.com/tx/SzhLWfBVHm3ksgFUqrwHSBye86p9tqECM8LA1fNwAh1w8NPEyQ7RyScqGHin8QnASvePFhTn7sTTe9DbtWDfdic?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1796478741) (expected Approved) |  |
| ✅ | #7 execute with a proof signed by the wrong key | 42634 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/3X8eE6fwLjRB8g7rWMrvZLVp95pbno3Jywi7Bn6EoJTic4nxxEMNaMdjQ8iPhjQv3GTZisDnPRgo6trHRWpZsnre?cluster=devnet) |
| ✅ | #7 execute with attester proof | 64315 |  | [tx](https://explorer.solana.com/tx/jTyn6pBtCreAN7B7u2a5BBtmLYRg6WbYFr7Geecp1MtVfo6xWLLnmmfNTctjpb2J11nxw73KiRuKqdfxCKsDtZN?cluster=devnet) |
| ✅ | A received 0.25 SOL |  | 0.250 SOL |  |

## 9. rolling caps: new-destination cap and total cap (M-CAP)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #8 pay 0.08 SOL to new B: create + customer approves | 45106 |  | [tx](https://explorer.solana.com/tx/213vT8ijZZ7Ua4c36u1CHQ7XnPPDQLLbTEooVKLfZnSTYVy4HWLc9HPe7SoXd6EZNsc7TAf3ng7d5CECDn6A4sMM?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 40017 |  | [tx](https://explorer.solana.com/tx/67odFmZbw3q9KWz4Azbj43MeKq2ZzyHbUFbsp6u2akdix4c3XgpG4TNojaSkTkguq8XqarMVnufZmDqkyETx91pr?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1796478748) (expected Approved) |  |
| ✅ | #8 execute (new-dest total 0.13 ≤ 0.15) | 74120 |  | [tx](https://explorer.solana.com/tx/5HPDS4A12ewCT3Sp7eGVJV7ZgipeoidFPT2UzQRcR6ccMsNY5JrxE4SGg46f1V9W6yS7NUrzUVGpEqm5UnM1KGpy?cluster=devnet) |
| ✅ | #9 pay 0.05 SOL to new C: create + customer approves | 52606 |  | [tx](https://explorer.solana.com/tx/54Rw6EWrTsiT7A5SyRrgB3xhxgbC2eYxJg7hAK2ALq5S5PJKXT8rRZsdfDqEBCLysNDrxAuShiknHJ6Uh6DSTWM8?cluster=devnet) |
| ✅ | #9 guard review (anyone can call) | 43017 |  | [tx](https://explorer.solana.com/tx/57DDe5PYwXhV97jHAGgHFqhiqU6uvxnfJQgvGDrK9Y3XZBS3MKPZfUuwhTMJGQ2BYM7bLNVPjX8UT7KNMvZHbvm6?cluster=devnet) |
| ✅ | #9 proposal status after review |  | Approved(1796478753) (expected Approved) |  |
| ✅ | #9 execute (new-dest total would be 0.18 > 0.15) | 39456 | kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/3bEPiN1jYsKuTGrZu9ihuPF2iH78yNCnakmPxYCe5YvvZRw4Cwx2VkqQFoqwJqYuzd8ZVENHkUphKJgdxiDo4Kkj?cluster=devnet) |

## 10. loosening the policy waits; Delay mode holds, then releases

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer set_policy(auth response Reject → Delay) = loosening | 12937 |  | [tx](https://explorer.solana.com/tx/3crimHvZ4VtSacwPpQdSFr8wFTLr9JoXwxvVefNxypkcPD9eV3Zub69JCYS6s5NPu76uLsP2UL4m5Dv2x12oJdBF?cluster=devnet) |
| ✅ | apply_policy right away (expects HoldNotElapsed) | 7013 | {"InstructionError":[0,{"Custom":6009}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/5VDUApebLXHuJEevTfkNZUYes7x7sjygnGijvmVcXeJFieoocwfB8Y8G8cSRsgafFF8UXs8x4yfMmYjE1hJ3RbD5?cluster=devnet) |
| ✅ | apply_policy after the delay | 11749 |  | [tx](https://explorer.solana.com/tx/4d2iT6TwgjDdkEveqYNYhAnVRipf6Tvkk7XmJf93fKUo662hAeJkBFwnSSrwNQeYhHkcgVdzqpgXHyLMstBnC7fC?cluster=devnet) |
| ✅ | #10 stake Authorize(withdrawer → new key), now in Delay mode: create + customer approves | 45529 |  | [tx](https://explorer.solana.com/tx/2HncKLgFBVoohJoZmbjomiiXB44YyqJzzvQpFmqfV6MedUo7bF5tanqPmXp8DY7VLJhDs86VZyTszHZ6amoTEqFq?cluster=devnet) |
| ✅ | #10 guard review (anyone can call) | 42916 |  | [tx](https://explorer.solana.com/tx/4cEbaNKT4ZrYD6vY8W39F5tNvveYBw5t7sVbuG58b2G2MjqJgdoVWrYuXxg4QWJM4J2jZVb6vQpdkRbzFHKN2hfN?cluster=devnet) |
| ✅ | #10 proposal status after review |  | Approved(1796478778) (expected Approved) |  |
| ✅ | #10 execute immediately (expects hold) | 27003 | kova: execute blocked, reason 13 | [tx](https://explorer.solana.com/tx/2SypSsdSb7ZqrHmMPWtx2dbiMaHosywZngF55LojzYhWiXxUF8Axy5doU4dDZ7ARQgejED1azCaiZ7z9aUEyJdsc?cluster=devnet) |
| ✅ | #10 execute after the hold | 61398 |  | [tx](https://explorer.solana.com/tx/4w5xzPmBJpSeBaH53eACqSKSMJYd9LHqWibe4M86tin63pDjMfLrU9wQzkSUCFFwdUjky7GX9Vtfcisanm9Vd5Rk?cluster=devnet) |
| ✅ | stake withdrawer changed only after the hold |  | 6dGeMFJztx2upHjBtfyMGxt7wcMkQdBdaiXYp6GknKQ6 |  |

## 11. exit, phase 1: request and early attempts

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 bad exit shape (guard out, nobody can execute): config tx + customer approves | 44060 |  | [tx](https://explorer.solana.com/tx/4jC3ppHeVVzqtVQghVT8kvQQ5Gq259nErei68Jr5DMhdUxkAAypx1kU9VNvMg8636jKZ6segVgoXetuZE6JYFzRJ?cluster=devnet) |
| ✅ | #12 exit: guard out, customer back 1-of-1: config tx + customer approves | 41166 |  | [tx](https://explorer.solana.com/tx/3Xj3anbJsmViB5pXV7AhqcdGPX2cJ2xMKfsqXeXkG8zFuvqNGtjzfydrzp454VNQMQve6GtU7qfaSt4tmUmWBucc?cluster=devnet) |
| ✅ | #12 exit before any request (expects ExitNotReady) | 11161 | {"InstructionError":[0,{"Custom":6011}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/5aYTRsvRNZ85SnnNhpEuTjw8MTnkzhB3AfWLMeAJmmzgnsbKak98YVXLGd84QavB2Gry7fBRFEikYcKm3YcXpp7x?cluster=devnet) |
| ✅ | customer request_exit (120 s exit clock starts, event emitted) | 15730 |  | [tx](https://explorer.solana.com/tx/5orosi3JQvBH5EXMHELZDNgEHT8dxqvSiJixtgk7WGzXYbuzWp6UbqMbaMfbSkCftpv1ysGTFhASLLQSsDcsb9Go?cluster=devnet) |
| ✅ | #12 exit right after the request (expects ExitNotReady) | 11163 | {"InstructionError":[0,{"Custom":6011}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/3MkYqrpPcA1JttTHigi49WHVdYNCvSGaL7qBvsh1trb6KZie7ZUwjzJCDGKyDietGYKmwa58K4ZzeEtNMJvQmYTN?cluster=devnet) |

## 12. exit, phase 2: after the delay anyone can finish it

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 bad shape (expects ExitInvalid) | 12928 | {"InstructionError":[0,{"Custom":6012}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177c | [tx](https://explorer.solana.com/tx/3T8Z1sMmUtoMyR9n93a95LZiy1tcbPVeksHDfDaRtsnTtRnZj6jMvjxf9abBoEQFMBGMJoaxovDUT5q6u6D5FEEG?cluster=devnet) |
| ✅ | #12 exit by an unrelated payer | 47551 | kova: guard exited | [tx](https://explorer.solana.com/tx/2uLmRTodA2pr5dD7dF4XRzBjXfZD82ow2xXCuT9qYmyuEM97fqdSWo2KatCpttvxfLL8fnehqfdnJN7FG7NqvCmV?cluster=devnet) |
| ✅ | multisig is customer-only 1-of-1 |  | before threshold 2 members [6, 3] → after threshold 1 members [7] |  |
| ✅ | #13 customer pays 0.01 SOL alone: create + customer approves | 51696 |  | [tx](https://explorer.solana.com/tx/4BVM6btozvUYbqDYgQHvuEsTCAZeyrK6FBjkL3tzKsFNJpZmi3D31tTgqxM97STNmuaZjsdg6VwYY4edredBgASd?cluster=devnet) |
| ✅ | #13 customer executes directly (guard gone) | 19889 |  | [tx](https://explorer.solana.com/tx/3ayxeFX2qfHA3rdhBn66pE6X2cYHLFLyBRVXHizEk61LY9GRGTVgt7h3EA6JLiALw7DY8g6eQhBCf6s2JsnnELnr?cluster=devnet) |
| ✅ | payment landed without the guard |  | 0.010 SOL |  |
