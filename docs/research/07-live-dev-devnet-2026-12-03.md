# KOVA live scenes — devnet phase 1 + 2 (exit) — 개발 모드(대기 단축)

chain: devnet · steps 62 · pass 60 · fail 2

> 빌드: 세대 C(12-03 결함 수정 뒤, 탈출 권한 분리까지), 개발 모드(대기 단축) 빌드 sha256 앞 16자 `3346d65c5ec78534`, 74kJ…에 12-03 배포. 세대 구분은 `docs/explainer.md` 7.1.

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard] multisig DemAKHgUyfUpJfgJeeYgTrwb7BvVZMm4Vp7EFtrsL26v / vault GmFgNCWELxDc7EnR3somQpRWh4Feo7ZvDZLTpVcGjbwA / guard PDA DEXJtRMg192tcUE7FobpGnybP9rHXSpeTqyrJkLQW5sv
- [4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later] approval for #4 signed now, before the proposal exists
- [9. rolling caps: new-destination cap and total cap (M-CAP)] devnet 생략, 로컬에서만 확인(실제 1시간 대기): 아는 주소 A로 0.19 SOL씩 보내 시간당 총 상한(사유 11)에 닿는 단계. 새 주소 시간창(1시간)이 지나야 A가 아는 주소가 되므로 대기 뒤에 돈다
- [11. exit, phase 1: request and early attempts] exit proposals: bad #11, good #12

## 0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  | [tx](https://explorer.solana.com/tx/Gnp667CXB1J3ENcrKJtqH9guGXWvtQTS2Lgp749PJtLGvbnk4uF9JJ2nVgT5c2CQQVyJqDihnCcK7dbDbWyNAL9?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20710 |  | [tx](https://explorer.solana.com/tx/2K5zqRcTC6vXUUaVrPMikAjwFinvKaMJZKr2wQCyMQLfPVeb2ntQKp37NxZR4vKQnXVohhYEdYeWAHh3nKQXthvi?cluster=devnet) |

## 1. normal payment (0.05 SOL) passes review and execute

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #1 pay 0.05 SOL to A: create + customer approves | 51286 |  | [tx](https://explorer.solana.com/tx/2NUg58bop8XTH69azCKDAp4k5pS6iYCFKBs18zk8KG7ETteuckCjR1aYmodSuxS71DLeiX8Mc6g5KGMSsfYvced3?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 39875 |  | [tx](https://explorer.solana.com/tx/33bDPj99fmHNzWfAiDsuFFZ1doEkQvDn3Us3XhEZh4NRAGUsmUTf1c3hb9mvr4HMECdboQ8GNAKqjY32VFNerLfa?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1796284494) (expected Approved) |  |
| ✅ | #1 guard execute | 73847 |  | [tx](https://explorer.solana.com/tx/2vrRRm4RpkEsRUvHXgmgMuYE2C34RqcdSpAC825kYP5vPvabQVqruL5UvicWFb5xKhXU4KG3HZTk14UCdAb6YswW?cluster=devnet) |
| ✅ | A received 0.05 SOL |  | 0.050 SOL |  |

## 2. Kiln-type: stake withdraw authority change hidden in an approved proposal (M-AUTH)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | real stake account, staker + withdrawer = vault | 7906 |  | [tx](https://explorer.solana.com/tx/523EYU7TRMx1AgxtbiDJ17Zo24sMVAhrk6a3iCmbRcXsVL64pdcExp5rKhb618Ty8ZqFBbBGPFLAB1VU3t7G4QSy?cluster=devnet) |
| ✅ | #2 stake Authorize(withdrawer → attacker): create + customer approves | 54697 |  | [tx](https://explorer.solana.com/tx/4AkjDKLgugFNXEaiEHvQ7ziGbxKvzidzTmXPHxQjCCrNxHF1X7SSBvGFdDpD39tT2swizzCBjRFGUGrZ5TfddS2e?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 38103 |  | [tx](https://explorer.solana.com/tx/6TbV1HZH3DM9x5RshADZ9j7Q96LsMxHbEh77ufRVF5GvEeLovTcPnPbnLBEux2UYGigoLUjmm1sCwPRM7ModmBN?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1796284500) (expected Rejected) |  |

## 3. owner phishing: system Assign of the vault to another program (M-OWNER)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #3 system Assign(vault → attacker program): create + customer approves | 50061 |  | [tx](https://explorer.solana.com/tx/61gwemrBS6xGSexWQnS9VGb8YSG5qhC7jGL5gnrMLSdKKyLXbRtPgmqhuUMR5FhtLuck8ahNkiWjfyTZX1LrnEUd?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 37997 |  | [tx](https://explorer.solana.com/tx/3b5cGEkUt38atcU8skccf1wtX3x9yodavRa5ErcmC1ojZ4R4NAVH5YhPgEXiHdqjmd4tLYKxtMNFD77oxxZTuYHG?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1796284504) (expected Rejected) |  |

## 4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | durable nonce account (authority = payer) | 300 |  | [tx](https://explorer.solana.com/tx/56mj1wjQGC8swU2EHWm9Kcw9gwff4T9MVAqdhSDHdKQ23NYdoLGJ6eE6ruVegCdkhWHaH5YbZa6K9GCFKLmGnnC2?cluster=devnet) |
| ✅ | #4 upgrade authority → attacker (created without approval): create | 43371 |  | [tx](https://explorer.solana.com/tx/Xmbti9GkEQttyhpwSGY1Vjrt5VsaWen9tjsGKVP7vTZ1W48STz6cGL2WFA9dMah4UK7UiKd2bjimobbpMyy5nA8?cluster=devnet) |
| ✅ | #4 pre-signed approval submitted later (lands) | 8424 |  | [tx](https://explorer.solana.com/tx/4ZSn7nXsPrCCWckfdGCm4fdosEeyJ4GGd3De6qFbvdTK8rucoWtb6DBexqMRjEjjZdhnAhHGQC7DtYEjQzDeBvBw?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 39585 |  | [tx](https://explorer.solana.com/tx/hHecLA2W7nbFbyhxxY9CZinhwNZfpmbK1mCc69ZYcBL2uMYzUVM64G1MrvLPXEMREKQjRfU64391MHmnq4x5VCq?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1796284517) (expected Rejected) |  |

## 5. config change adding an executor (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 add attacker with Execute: config tx + customer approves | 38358 |  | [tx](https://explorer.solana.com/tx/3yC3jff5aZHDjc1fo2NGnXoiYSM6ongxw7PUE43BzMntPsETYUjtsF6GYzBH614o86tBFFySX7WgfYNr7vm5R7iZ?cluster=devnet) |
| ✅ | #5 guard review (anyone can call) | 37645 |  | [tx](https://explorer.solana.com/tx/2fqQX9MUXkF4WshzMG1Afz9sLKgxPjCyMVBf1HgSCE2SqUMyL1dpAYp7ztELmctBBK7qRnLU1QXx73NSmzSoDvz7?cluster=devnet) |
| ✅ | #5 proposal status after review |  | Rejected(1796284520) (expected Rejected) |  |

## 6. Binance-type: plain transfer to a new address without attester proof (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.3 SOL to a new address: create + customer approves | 51286 |  | [tx](https://explorer.solana.com/tx/VBvxjdE3UxEyxVu8GUcYzx73w1ckt2b9nrzvPsrXa7otMBPfveARtTFKBKGWNM9up6qvMpdDsjE1TscE2xSVbhW?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 41375 |  | [tx](https://explorer.solana.com/tx/tkg8BBBqpZcAC7frbW9TQpWanwvfTcDgvE3trSxEweP72hannSTZpxBNDivpLDaMbUhKW8i9astrqbSpPvFQTtu?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Approved(1796284524) (expected Approved) |  |
| ✅ | #6 guard execute, no proof | 39003 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/oKqtDews3b5PSnzj6ny8H2h8LCULDwTuWH74Z8F1VFN2Pt3aRjZQUs4i2M2C5ZvK89rGg9RpwaaC8ApJNFgkoXR?cluster=devnet) |
| ✅ | thief got nothing, vault unchanged |  | thief 0.000 SOL / vault 0.950 SOL → 0.950 SOL |  |

## 7. bypass: the customer member calls Squads execute directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 direct vault_transaction_execute by customer | 16021 | {"InstructionError":[0,{"Custom":6004}]} Program SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf failed: custom program error: 0x1774 | [tx](https://explorer.solana.com/tx/AwGJbTbfjLPWj6jfEG3h7AXwyarWWEJF4GuewAtq1YjPQmi9UtqTnKr73XNnsCUud4FkDFCDH9eU1HzkNLwj6Wo?cluster=devnet) |

## 8. large payment with a valid attester proof passes (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.25 SOL to A (known): create + customer approves | 51286 |  | [tx](https://explorer.solana.com/tx/2VgrseqsJZ8vjB1DJzv4cKYX4LqjfwyB7LTEWpGmRJBv1sLuWkRytSNBNyJXywhwosWcc8ZSkDq1fBjoN8LEXRvB?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 41375 |  | [tx](https://explorer.solana.com/tx/3e1wU9EdgJrKUmpSPQUfKQCC37AhxM6wwcFTiFbWMe68jDBdgqZdajBfJRy9vcmWRepj973Rp6QjJeeJDRU3sEs9?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1796284531) (expected Approved) |  |
| ✅ | #7 execute with a proof signed by the wrong key | 42735 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/xQHvUCZJYd45SRk6T8x64G4WS2WaivjWaNtmUefANrB97M6QUsWpDBSbBbKjvxReRARjRXaHhmXP1unpGRDRWAf?cluster=devnet) |
| ❌ | #7 execute with attester proof | 41630 | kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/2q1d76169JJsDPGdUSF64BVRQ5r2H3EY66fMpkqpwRYAQp6qFEYva1128LMcXevjpAg3JNU5ZzJH9JrrEdBgckFm?cluster=devnet) |
| ❌ | A received 0.25 SOL |  | 0.000 SOL |  |

> 메모(12-03, 본부 지시로 실패 그대로 기록): 증명은 통과했고(사유 10이 아님), 새 주소 상한(사유 12)에서 막혔다. M7a 수정(첫 지급 뒤 1시간이 지나야 아는 주소)과, 증명 기준(0.2 SOL)이 새 주소 상한(0.15 SOL)보다 큰 장면 정책이 맞물린 결과다. 12-02 빌드 B에서는 통과했다. 코드와 정책은 고치지 않았다.

## 9. rolling caps: new-destination cap and total cap (M-CAP)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #8 pay 0.08 SOL to new B: create + customer approves | 48286 |  | [tx](https://explorer.solana.com/tx/MTJCeUsiq1w2yXct2guoy2Dkow6hbZypNF7ffTC3pjVUXk4VdSdxd3nfRi2CyR16ifZc8R3QNoKtQQwestHVMm3?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 39875 |  | [tx](https://explorer.solana.com/tx/3oV44PtnMxKwHDPrc7KKkSCDq3TDu8hMLBH87M8pBxKjvaAYNTRd3uRsrqpQxjZWMHC3ARU1m21tKsWrRiFZXqRo?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1796284538) (expected Approved) |  |
| ✅ | #8 execute (new-dest total 0.13 ≤ 0.15) | 74064 |  | [tx](https://explorer.solana.com/tx/558x43Au9uAr2vE5Cktu6xc3rFWzMws2t1s5iaCrj5TRHLBrywVNusLf92vmpp6RTB4eWBp151ajfQDG6kPv44Sp?cluster=devnet) |
| ✅ | #9 pay 0.05 SOL to new C: create + customer approves | 54286 |  | [tx](https://explorer.solana.com/tx/36ubdxwmHoGniCbetWuh5gQPUMTB7EKs1wcpawVBmN3ik2GovWQA6j59vzR78hiA55CJ92t3pdUGnrDBDjamQsst?cluster=devnet) |
| ✅ | #9 guard review (anyone can call) | 47375 |  | [tx](https://explorer.solana.com/tx/5Y7XwG9ebC9Nd9ArH1ZbXuCRbjUJvbEAUWRN5ZKZdMp92D7mBNWZ7VRpWNav5osVad9q38S8iZgEuhyJSxHGcra6?cluster=devnet) |
| ✅ | #9 proposal status after review |  | Approved(1796284544) (expected Approved) |  |
| ✅ | #9 execute (new-dest total would be 0.18 > 0.15) | 39531 | kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/38QaNSrdXtEYov2YKpjTfYFjpJjBvfZEbMfHhVcb7LHT2nJNtd9gBNSgZKWqqraEp5uBJSyR96axjm7KTq76h9oo?cluster=devnet) |

## 10. loosening the policy waits; Delay mode holds, then releases

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer set_policy(auth response Reject → Delay) = loosening | 12926 |  | [tx](https://explorer.solana.com/tx/2BUKLMJw929ydhC9eHgVof5j1fvdquQEV9VeJM7kHRAm74UQ1SoNrqYDt24x8XQKB1WvuCGubqEKcNEeSqCVm6Qc?cluster=devnet) |
| ✅ | apply_policy right away (expects HoldNotElapsed) | 7024 | {"InstructionError":[0,{"Custom":6009}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/215thR3BxZiCxfRg9mpjLgAk6SCfDc68JqVgYprZeFJPr2U8Upw3p88BTuDneVg32R5RCy4nnPFtQEpchHhrYANK?cluster=devnet) |
| ✅ | apply_policy after the delay | 11762 |  | [tx](https://explorer.solana.com/tx/43w86Ea9Tstha5HzqdiXJWbTM6deHUj7ZfArQkUj2rVGKbyZURQnZcwyAXRgy63UE8w6gcP7hbavyAkS2duRcbdb?cluster=devnet) |
| ✅ | #10 stake Authorize(withdrawer → new key), now in Delay mode: create + customer approves | 65209 |  | [tx](https://explorer.solana.com/tx/3s9NWLkUZpej8ynGYkbRxRYmR4bQ4RUfvqHoEqwUn1EPJd1F9S6GyMZ9zggFNHrgQvps5y6DDHQUxbx1YgmS2Pse?cluster=devnet) |
| ✅ | #10 guard review (anyone can call) | 53271 |  | [tx](https://explorer.solana.com/tx/5gZXtP4ULmHnzabyQ4uZ3js3UGWwWaeMV53nMgrn2mqj1ynfm32TxftZxbncaNbK3gAg1AYJbryp2ggkDJgNsEeC?cluster=devnet) |
| ✅ | #10 proposal status after review |  | Approved(1796284569) (expected Approved) |  |
| ✅ | #10 execute immediately (expects hold) | 26968 | kova: execute blocked, reason 13 | [tx](https://explorer.solana.com/tx/5w84RTM3NoVKyctTZ6rQTjidd89DBGgD6SuPmaDywoFwXNUZap5Ucg7GjHyCbZiYRvPypbYDjaiQVhEckijG4hXt?cluster=devnet) |
| ✅ | #10 execute after the hold | 61286 |  | [tx](https://explorer.solana.com/tx/r1EcUGKA2anj3HWbyxs8LKdruvaZAzKm6kNfR2d79rg5Xa5D8m7MAesuJCX37PMRYdXrMzSk5BD9LFMLu7vBUr4?cluster=devnet) |
| ✅ | stake withdrawer changed only after the hold |  | F2ZjKsYE7Kyaj2HFNkRTpBQf4KydDa76cWbWkBsREmXR |  |

## 11. exit, phase 1: request and early attempts

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 bad exit shape (guard out, nobody can execute): config tx + customer approves | 38240 |  | [tx](https://explorer.solana.com/tx/3tVbyou1UqbS4WP2tmBmrWu5UKa3gRXeYbsTJLzrVuBtrocvHXpEifwJYtL5bA7iSiHxLGNDfQ4MJvcE4JgCBMfx?cluster=devnet) |
| ✅ | #12 exit: guard out, customer back 1-of-1: config tx + customer approves | 39846 |  | [tx](https://explorer.solana.com/tx/3TwLMrK6FYSr3cpvnX3c4LLxmywVdMRAMCubMRsGVxsNN4Q4k49dPV95yv1yJ2fnwaoF8AXUNCVr3VC9PSVzFEMj?cluster=devnet) |
| ✅ | #12 exit before any request (expects ExitNotReady) | 11159 | {"InstructionError":[0,{"Custom":6011}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/5dcr4xddTBi7AcjbeP33tb9Q2iV12iD6ES6ENj9WqwMXmkTyoKnqtMAGoR74HoQi3f2Y8bLe1UFQieDN14yimy5F?cluster=devnet) |
| ✅ | customer request_exit (120 s exit clock starts, event emitted) | 15725 |  | [tx](https://explorer.solana.com/tx/3N2trNfB5fkDo6aJYK9RoKXZAx6Vob4Ltug89DHzhFp5YsBskFcGvcntdxJzJwVUEy93C17BhvHiXncUNcAMSgM4?cluster=devnet) |
| ✅ | #12 exit right after the request (expects ExitNotReady) | 11161 | {"InstructionError":[0,{"Custom":6011}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/4hcXGaDeJbWQa6YbLzjCGBsCGY7ajBRe3q1yfd8r6MpnYZjmLX5Tx9fDuwP4YWBfGjyDubV3N5oCpzuS4GP17woQ?cluster=devnet) |

## 12. exit, phase 2: after the delay anyone can finish it

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 bad shape (expects ExitInvalid) | 12909 | {"InstructionError":[0,{"Custom":6012}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177c | [tx](https://explorer.solana.com/tx/4if23D6vbSV3G68w85BJuraKBFNAEmzrWMrMApms2JiHB6Xq44RGd1vaJAyHkAJaBKKwEzUdLUqpnpqcEM9RioYc?cluster=devnet) |
| ✅ | #12 exit by an unrelated payer | 47279 | kova: guard exited | [tx](https://explorer.solana.com/tx/5WM1BVX59sGp9ZmoCC7v4r829PMrtUnm6fpa296FXngEjUUsqjkKmE1fCYT1ionkTG9TmHPgEKFR4qYWAnb5oDkp?cluster=devnet) |
| ✅ | multisig is customer-only 1-of-1 |  | before threshold 2 members [3, 6] → after threshold 1 members [7] |  |
| ✅ | #13 customer pays 0.01 SOL alone: create + customer approves | 47196 |  | [tx](https://explorer.solana.com/tx/3vMEbj3UmaR2Pq4NivKbxL1dkfwpM1GLXfgt3u4kzxM83LRDpUcwQa9iFKpUSwpjFUBqgvGYzFTFcCDfBdEaDFqV?cluster=devnet) |
| ✅ | #13 customer executes directly (guard gone) | 19889 |  | [tx](https://explorer.solana.com/tx/4A4vVqzZvuY5cP26RW6F4hu1jicik8jVaVywJPnqvjLdYWMJmW5dPMc5MzirNy4pfPpVriRAzajXsU3czr2mcn5p?cluster=devnet) |
| ✅ | payment landed without the guard |  | 0.010 SOL |  |
