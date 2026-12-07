# KOVA live scenes — devnet phase 1 + 2 (exit) — 개발 모드(대기 단축)

chain: devnet · steps 62 · pass 62 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard] multisig FdB5xca7tX6EB5TCc6mCV4Z2CxPiXMeWwPNbV6ZNyM4m / vault FxwF9wPSShKa1499vxG3TCjzxVJQ6Qvh8e2MixqMqDtq / guard PDA 2bjJzKN2vot7K5hVdDeuGusuzQQu5vxupRDbTLFV6rRc
- [4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later] approval for #4 signed now, before the proposal exists
- [9. rolling caps: new-destination cap and total cap (M-CAP)] devnet 생략, 로컬에서만 확인(실제 1시간 대기): 아는 주소 A로 0.19 SOL씩 보내 시간당 총 상한(사유 11)에 닿는 단계. 새 주소 시간창(1시간)이 지나야 A가 아는 주소가 되므로 대기 뒤에 돈다
- [11. exit, phase 1: request and early attempts] exit proposals: bad #11, good #12

## 0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  | [tx](https://explorer.solana.com/tx/2AKjYcvBZ13P1LF76gVvCzerEu13UCp67W9HPUPYKD5B5QwGTpEvZcg3FLpyL66ZKGb4zUAVQy84t7jTJXmeN7EX?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20715 |  | [tx](https://explorer.solana.com/tx/2AttPoLy2fLXhrCPjJv9hvhyQWBg2d4HBj5ybhV3pmxZ9PHWB65h4aYvhWHT9NwLnDppjrCHwn8UWAjFLbznyDEo?cluster=devnet) |

## 1. normal payment (0.05 SOL) passes review and execute

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #1 pay 0.05 SOL to A: create + customer approves | 52606 |  | [tx](https://explorer.solana.com/tx/4yHsKWExEMAk8eAeTyB1MNMwhjwQdPRdsAbVmgpy7hsUGNcQJkfQ8uY1Wpmg3cxHXzQ8qeq6iTC7pwtD9JQMuA8h?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 40017 |  | [tx](https://explorer.solana.com/tx/4KRHnmTwRQrmHTF2Sv4HDR6apdEyed5SMZt7mFrE1n4SQGfakUc6vtyHmbnNL44j7GM3NZcD7LyJvSog7ku5p9cg?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1796619311) (expected Approved) |  |
| ✅ | #1 guard execute | 74098 |  | [tx](https://explorer.solana.com/tx/5CnaY2dPMmDi3Sf9BDu8HipqBs2FxQY3jFW8uwWCojXK8xphaCXHEYMNc9xNGqkv2PCrPHpw9x2ToHNKt1VTEnvF?cluster=devnet) |
| ✅ | A received 0.05 SOL |  | 0.050 SOL |  |

## 2. Kiln-type: stake withdraw authority change hidden in an approved proposal (M-AUTH)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | real stake account, staker + withdrawer = vault | 7906 |  | [tx](https://explorer.solana.com/tx/27iygUPmHCsfDXz5Z7jQ2v9CzfswtyPc8oZBbXPMjxAxggaiv9EqShydS25dqwYyxjptYzJDB6GX1JfPspeM8BG4?cluster=devnet) |
| ✅ | #2 stake Authorize(withdrawer → attacker): create + customer approves | 47017 |  | [tx](https://explorer.solana.com/tx/3eYZM4qvceHqdJ2zg8VQfTtyjWk9C5sK8MwsLmtFdWC1pXyRs2nQ22Uc3sp8mSFLVX9a9mwqoE8d12R8RYyoBzm?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 38194 |  | [tx](https://explorer.solana.com/tx/49dXZQ6xruxjdgjfn3nAZHBSiprNdC4a4U6SNNqBVk9rsnQXzQioMridrjYzntFvxzaSAsSjecDBQ97g7oqve8Lh?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1796619317) (expected Rejected) |  |

## 3. owner phishing: system Assign of the vault to another program (M-OWNER)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #3 system Assign(vault → attacker program): create + customer approves | 45381 |  | [tx](https://explorer.solana.com/tx/5Sq7FPRoFsfANjE3HP7zMtTyfLwQd879BdZUQhFbBjGUhoVQSvMdomgPTHTFrK2GUMZKJCLfFbdeKUaCZ3symJGb?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 39585 |  | [tx](https://explorer.solana.com/tx/4BDZHRQahAs3msHDnf5aG9PD481HF1A6pap7C4ViaxEfXCrmvEP717mqxHX8uH6L9sT4i1LYzANvLURpatCVvYed?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1796619321) (expected Rejected) |  |

## 4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | durable nonce account (authority = payer) | 300 |  | [tx](https://explorer.solana.com/tx/27yqpLzjvqiuYkMXMfZmtzLhwPA7V2EQ7rrSA3pFvZHBJhB5jzRnQQ78bkXPFjAaEnXxVtxRw8KNUFMS5RC8kpLS?cluster=devnet) |
| ✅ | #4 upgrade authority → attacker (created without approval): create | 37251 |  | [tx](https://explorer.solana.com/tx/27rLnkS5dHti4pMW5JiadHWSxVK3T6KuiEnb7h9h8Dgrd8suZUpXJNZnCVtxc8pg4hr7KFqwEFqNqUyBHDudpxUW?cluster=devnet) |
| ✅ | #4 pre-signed approval submitted later (lands) | 8364 |  | [tx](https://explorer.solana.com/tx/fW6U5vfzgXR9hRAbXc1CCBZMLSFr6Qqykq5QnpG7XT8PeymZKFbUF1QfKJbQfWdfrsU8C5Geq4u3jbmZ6Mg19bC?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 39678 |  | [tx](https://explorer.solana.com/tx/47qsCQcdxcZiGDS1R25XSi5KtEhpGYw2Go1MwKMszzRDoEXHcTXwAScEzAw5Mf5zkUp47fjXvaPE8SCqMYVKdZxJ?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1796619332) (expected Rejected) |  |

## 5. config change adding an executor (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 add attacker with Execute: config tx + customer approves | 44178 |  | [tx](https://explorer.solana.com/tx/2TjsStBsZG6BHGTqpo8CcEQ35g4Y4tx8Jhvzm4jChMT8Ak7ov4KC333XkLhfaJyiVCPyAspfjj8StdwvNynJxhEf?cluster=devnet) |
| ✅ | #5 guard review (anyone can call) | 37720 |  | [tx](https://explorer.solana.com/tx/3ubDV7vmagczGrg3asG3b8C5AsaxqyEwCkvocWLDSAvivYx2y6UFa2HpHLYq8RHk8XiXFRBwjQhE2J5nFr7Kv3iK?cluster=devnet) |
| ✅ | #5 proposal status after review |  | Rejected(1796619335) (expected Rejected) |  |

## 6. Binance-type: plain transfer to a new address without attester proof (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.3 SOL to a new address: create + customer approves | 43606 |  | [tx](https://explorer.solana.com/tx/35dyPd4EsQQZz4y7my5Dk889CuiGVB38c61nqroYyWpupLD4xL3swGprQ8ZvS3rMLgLkSfKp59Ebo1BMhT9iL6hu?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 40017 |  | [tx](https://explorer.solana.com/tx/39Vh8jPsCcn9b2tYJTkChtvUqBKJqXFt7sFmLN7W6dXtCZ4V2y8hMNBJoFvVUUVvkNwZiFz46hBPtztioALJZKBE?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Approved(1796619338) (expected Approved) |  |
| ✅ | #6 guard execute, no proof | 39291 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/64v5oFxJJ9mF4GYmBpH9hUfkwSCsLYirbSiNnrACuT4szREabYhHKoM6btgrkUTNBR73GK9vBQWzhvAH8nGvawXH?cluster=devnet) |
| ✅ | thief got nothing, vault unchanged |  | thief 0.000 SOL / vault 0.950 SOL → 0.950 SOL |  |

## 7. bypass: the customer member calls Squads execute directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 direct vault_transaction_execute by customer | 15961 | {"InstructionError":[0,{"Custom":6004}]} Program SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf failed: custom program error: 0x1774 | [tx](https://explorer.solana.com/tx/44LC4qe8gtbnvigZBF2Dh1qmCcY8x7DRn6VWek3vr64FS5thQRf67hE8EueTc4Ya1Ue2HQTdy7PJuPAR6Mz6EbHp?cluster=devnet) |

## 8. large payment with a valid attester proof passes (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.25 SOL to A (known): create + customer approves | 48106 |  | [tx](https://explorer.solana.com/tx/QWQCmHsjQ4HwVvhQhi2oXqqaBpM8oEyf2SygzsBbmKQ2Dk79iCVyXgPk1f2V6Hkd2DvZ5RBTbvce4zt1k3eJ1vL?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 40017 |  | [tx](https://explorer.solana.com/tx/5ZYvLL9zaQg5hNu2QcXVa8kVanZwGSveQL2hmho8xYS2ZQiDfbCaxPWkYwMtaEWekn3L5uxdLXoGka2jhWsGh4XV?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1796619345) (expected Approved) |  |
| ✅ | #7 execute with a proof signed by the wrong key | 42858 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/PX77McQRsPv3wUSrTjX1xwPLZMLyEe8VPNh1y8h7z2qzsA1c4S6zr3nts19HJ7Y8CuH1rwrakScwuEz5PcVGEti?cluster=devnet) |
| ✅ | #7 execute with attester proof | 64539 |  | [tx](https://explorer.solana.com/tx/X7NiQdnCFDLa2yLLLji53ZEiDZatbSNVbp9zvnTrzSSBuSuV3u8TuCgFpGtPgacZViGM35SwfVaJn2E2QMkABDQ?cluster=devnet) |
| ✅ | A received 0.25 SOL |  | 0.250 SOL |  |

## 9. rolling caps: new-destination cap and total cap (M-CAP)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #8 pay 0.08 SOL to new B: create + customer approves | 43606 |  | [tx](https://explorer.solana.com/tx/3tgPzS8ecJyv3eTze23QABThCg2qVkY1kNnvpVnZiWMoBhtRjEwt1LKc3HL71YjW1CBkzxz8KW522HJnnakaz3U3?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 40017 |  | [tx](https://explorer.solana.com/tx/4gyUG7DvcnpYMm88rsoZyFscXAarVzdwmNec8FZntgEFiP1yhUt8fidqXyuohsL9GK2gNA7fQEkssV7CAYMAfZUp?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1796619353) (expected Approved) |  |
| ✅ | #8 execute (new-dest total 0.13 ≤ 0.15) | 74064 |  | [tx](https://explorer.solana.com/tx/4hsNpiRCTYPgHXYEL7RE3PnpgvLwXHxUmFYu6m2xnm2hCHsoKuTFSkrGkNky9vQWzbHrTk9Zm1vMrvfzQzFogctH?cluster=devnet) |
| ✅ | #9 pay 0.05 SOL to new C: create + customer approves | 45106 |  | [tx](https://explorer.solana.com/tx/2myewrRYhbzUWxzHkeyVPMuB9EwSvzg37aZrjXkwEe4zvdttfVz4KMjjDwoAWuGz6h2WnzPDwcSvTFm9QvkNWoYB?cluster=devnet) |
| ✅ | #9 guard review (anyone can call) | 43017 |  | [tx](https://explorer.solana.com/tx/3MjdcF4yiGcbJU4YJZHrxzdnko8uAXtsfWJyN1RFow9oRHyRJmn2i2wvYaZ72WGBGw9o88N5wYYo63ZThoT5nYH6?cluster=devnet) |
| ✅ | #9 proposal status after review |  | Approved(1796619357) (expected Approved) |  |
| ✅ | #9 execute (new-dest total would be 0.18 > 0.15) | 39456 | kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/35doQPeGxxK31qS3GPJA4pkz9z2f24BuQ5v9sc7jtUPNFUZvSLCu6cpHQMGLdtTphwrRQnRToxmFXq5yQZE35yDC?cluster=devnet) |

## 10. loosening the policy waits; Delay mode holds, then releases

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer set_policy(auth response Reject → Delay) = loosening | 12937 |  | [tx](https://explorer.solana.com/tx/3bXNPyj61fK6uNBNCCqP5C1RRhbGTWPiUhhVsarf6JtaTV7tRQDWszUVJL2RWRSJWd2dLvbiCuWHaGqR486kid7W?cluster=devnet) |
| ✅ | apply_policy right away (expects HoldNotElapsed) | 7013 | {"InstructionError":[0,{"Custom":6009}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/5M3kn2GS7qWtrVZbSFKfiG89AhFQhChihYp5B44UcvBYyLXH8GhqANL5kwobM35M4pancaHBU5q7qEg7Zc21S2Rf?cluster=devnet) |
| ✅ | apply_policy after the delay | 11749 |  | [tx](https://explorer.solana.com/tx/4tEoS4bLmZVesAiJibwrCTi9CqUiJUiNLhZ29SNiHYr72qWysEZC182nFV8BRb188J99MzsPUQ5WPVeMjddb5WCp?cluster=devnet) |
| ✅ | #10 stake Authorize(withdrawer → new key), now in Delay mode: create + customer approves | 45529 |  | [tx](https://explorer.solana.com/tx/3gwZzifdXZNQyZpqk6YouK7RVqEkGHxunsycDbjqdTDoqK7NfCWs4hwWArF6mtojENyvYRg5zvb9ZX7pp4wAEhpn?cluster=devnet) |
| ✅ | #10 guard review (anyone can call) | 39916 |  | [tx](https://explorer.solana.com/tx/2B4xsjT9k8vAMmNrAZ6dyu62uzU2XD7SyEYEVs8pGtNAaxvihBaZ4Sk59LhU4duPvhY4ZjZBdeNWGVzTE7vstVuJ?cluster=devnet) |
| ✅ | #10 proposal status after review |  | Approved(1796619382) (expected Approved) |  |
| ✅ | #10 execute immediately (expects hold) | 27003 | kova: execute blocked, reason 13 | [tx](https://explorer.solana.com/tx/5xi71Wgwvy18hcueTzipxo1umqwmBVAeS6ddooL6pXxztwddYM22hmjDy4vqQLU2jnfcUHou21xDpqiq5fzwqvey?cluster=devnet) |
| ✅ | #10 execute after the hold | 61398 |  | [tx](https://explorer.solana.com/tx/35P3vy9hVHnE88EnGYFbzrTRpKKn33WoMzzMAiZsKaWqzwGMwzEZv4EQDLxhKzfRt8sXnnJqx7dP3P2x8zpT9uth?cluster=devnet) |
| ✅ | stake withdrawer changed only after the hold |  | 9uhkS3xWSuQtfNzGyXoLM8HhVjEEdmjf9fd8cj2SRZgp |  |

## 11. exit, phase 1: request and early attempts

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 bad exit shape (guard out, nobody can execute): config tx + customer approves | 36560 |  | [tx](https://explorer.solana.com/tx/2d3xH445rMKUTgUKfjZkRYmeNBXxdakQTNdBy1Z77yy3Hn4EZ3wBzcrCztQtgj9ARC9zbUEh3UNeupgNkLsaHCsY?cluster=devnet) |
| ✅ | #12 exit: guard out, customer back 1-of-1: config tx + customer approves | 39666 |  | [tx](https://explorer.solana.com/tx/3GRF5sm8WzpF6RFiSSRbzCV4jSVxHZxLYui6A6L8w6bwawXym4bWLwmLhj2BcHJ2y2pT9nwqup8H3oF7HxL6ijHi?cluster=devnet) |
| ✅ | #12 exit before any request (expects ExitNotReady) | 11161 | {"InstructionError":[0,{"Custom":6011}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/23dVAb9ePRNdbLyCvUPX6vEKD5HUx8EUYZZHJvDuKZ4sREX1HjnpodL4tsqiThyNZvMSS42xw2GWo4pG7qZX1cho?cluster=devnet) |
| ✅ | customer request_exit (120 s exit clock starts, event emitted) | 15730 |  | [tx](https://explorer.solana.com/tx/5WC66hnegoreGSv4K1kcSsCDhFJuPyj85cTVkASPPqRjjYJgqSPGBftbVEBQYurezHJChkojWEhu5MR4Q8w8UPFZ?cluster=devnet) |
| ✅ | #12 exit right after the request (expects ExitNotReady) | 11163 | {"InstructionError":[0,{"Custom":6011}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/hkBW2CAJzUPm7wkuTNYxLiGtsoydRXXNPNbHAz2pKCGoRFYycF2rMCBt1NujjbcWZMQ5AkSuTfzoytVrLmQBVBK?cluster=devnet) |

## 12. exit, phase 2: after the delay anyone can finish it

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 bad shape (expects ExitInvalid) | 12928 | {"InstructionError":[0,{"Custom":6012}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177c | [tx](https://explorer.solana.com/tx/tPVEQ86QUWwKzhAby2rJk31hbUFsnG81LxvnhZaqyj79JQPfC9r9VZCeAaqMQ6ECunZDXEL7otqLdzYHMJmbnJq?cluster=devnet) |
| ✅ | #12 exit by an unrelated payer | 47551 | kova: guard exited | [tx](https://explorer.solana.com/tx/4tEriFH6jXanWAQLxPXbdZFtxmYPXfTEFBmG2mMrqg1on6eTf9Mbwwocj1gGXDxuEZoQath2NZ8NwDRUqKFizfku?cluster=devnet) |
| ✅ | multisig is customer-only 1-of-1 |  | before threshold 2 members [6, 3] → after threshold 1 members [7] |  |
| ✅ | #13 customer pays 0.01 SOL alone: create + customer approves | 45696 |  | [tx](https://explorer.solana.com/tx/4Q9nrxX46pP3iKFopiV926oLFsj39FuziGoBVJ2i5xBnD7LpXSfmHuCPB1eFEX5LcDhD3j7wfq1pfpFJq4oyJnze?cluster=devnet) |
| ✅ | #13 customer executes directly (guard gone) | 19889 |  | [tx](https://explorer.solana.com/tx/3MM8abFoaVh2sFHNbKDnkWc8d19SYuodhghQJk9LM2pcknSH1F5VcBPS1gj3BCmeutwNKKn56GLLorBQKcqXS7fD?cluster=devnet) |
| ✅ | payment landed without the guard |  | 0.010 SOL |  |
