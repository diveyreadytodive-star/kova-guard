# KOVA live scenes — devnet phase 1 + 2 (exit) — 개발 모드(대기 단축)

chain: devnet · steps 62 · pass 62 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard] multisig B8tDKnGVLs7Zkun3TbWTgvXkMewAXNGU3a8MavtgWaAF / vault 2u5rrYDkCiNFncdwTfJo5hq8yngibWanR2Bt4T9Tw7RU / guard PDA 2TQvzWqxcN7ab9Efz4imAiXdvkcBQtvwkaWd3cf5a5Ls
- [4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later] approval for #4 signed now, before the proposal exists
- [9. rolling caps: new-destination cap and total cap (M-CAP)] devnet 생략, 로컬에서만 확인(실제 1시간 대기): 아는 주소 A로 0.19 SOL씩 보내 시간당 총 상한(사유 11)에 닿는 단계. 새 주소 시간창(1시간)이 지나야 A가 아는 주소가 되므로 대기 뒤에 돈다
- [11. exit, phase 1: request and early attempts] exit proposals: bad #11, good #12

## 0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/3Q8uC7M6A4eq2EAfLENA8QuucgD1DeJKJQysi5eku1bj3mDrKpjJBwZ98YL4nByYG6L17cEFhkEHQpz4tYG3CvKA?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 25215 |  | [tx](https://explorer.solana.com/tx/2rP2UM66GbtgDxDJDeSGxQpRAz1gbQyhycsJtvdBFAQBqGqWPc5FufRjyB3G8pwtgLP7XfhFaGyoKutFTGUAs8cP?cluster=devnet) |

## 1. normal payment (0.05 SOL) passes review and execute

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #1 pay 0.05 SOL to A: create + customer approves | 48106 |  | [tx](https://explorer.solana.com/tx/ikypKJzca512qif92z85cXFbyFJ2ft6kH4BDNvfDdjKLmSztqzAKacM5kaNS3ZLYk4YrZDNxbidD39j7HPBivpi?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 44515 |  | [tx](https://explorer.solana.com/tx/3i5nQZVBJJtppSqcDnE55Wdq1XFy8vJdGy9ufxtd7FuQkgbXQRCFCMeec1CvdhhrNu1F4bafzsJT8fsSu4jGgUUQ?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1796617143) (expected Approved) |  |
| ✅ | #1 guard execute | 74070 |  | [tx](https://explorer.solana.com/tx/WRc3uo1sfAvmnMKB4hxv8NS2eJVocQ4xFxp5wmZFPftiqVdwQqqkBBJfx9cmmqQG3wNdemWSHwj5kaWKFgDaLxV?cluster=devnet) |
| ✅ | A received 0.05 SOL |  | 0.050 SOL |  |

## 2. Kiln-type: stake withdraw authority change hidden in an approved proposal (M-AUTH)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | real stake account, staker + withdrawer = vault | 7906 |  | [tx](https://explorer.solana.com/tx/AMbCWHcH1yF8cdvHnap14VPJQMBMk8QXCdd6EmuoWEKGGEUxvrP6JRHdJpt3KnS2M7UZNUZDLrVno11BW5NjsQe?cluster=devnet) |
| ✅ | #2 stake Authorize(withdrawer → attacker): create + customer approves | 45517 |  | [tx](https://explorer.solana.com/tx/3MSPYUZZ3g8axdSAgtuvwv5Sqw6qmKREEC66JbtzMPRLF8JvVcf4i5aD1jEyErNkkhtqAo3Hj3CcScxHUYx7WJ5s?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 38194 |  | [tx](https://explorer.solana.com/tx/5ez3ugQeYfxTR2YtW7S5sFJTkGDMscg4384F1s3iz53fsmEqWTVVQ3rnCDwkJ4eaLhA2nvXbY4R8pwL9LxpHFHqU?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1796617149) (expected Rejected) |  |

## 3. owner phishing: system Assign of the vault to another program (M-OWNER)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #3 system Assign(vault → attacker program): create + customer approves | 48381 |  | [tx](https://explorer.solana.com/tx/4T1m7Lds7kFbErLqxNMTtVHBUzDgp69pwZ4q4499o1ntz8kcJ9XxMTQyjFJmjuofqFfSRWQh211jAV3aiC23NsHR?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 39583 |  | [tx](https://explorer.solana.com/tx/2mwrWeZRELJ4YgxdmBbP17jPHLRV6gEE8NKasguuSocSbqfV2qqQqjTyP5z2gz62sySPpKCNYL3F4Pm4dwuRCRVV?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1796617152) (expected Rejected) |  |

## 4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | durable nonce account (authority = payer) | 300 |  | [tx](https://explorer.solana.com/tx/CJaJ2G57tMTXmu5h8rD2ASvYpBB5XaPnwjNq5GeCeGFFnFkmihdT36Sr4tU9z4hpb2BnSXGWuS4Q4YfXHSmwWPf?cluster=devnet) |
| ✅ | #4 upgrade authority → attacker (created without approval): create | 38751 |  | [tx](https://explorer.solana.com/tx/XGnzzSp9tq9wZyRPfbW3xXf2YegeQi3CNBBkeUqvUPM1SD5quw2NFNsfJbV1vTAvsMXJRsAAwj5H5ZsvgsTqmUW?cluster=devnet) |
| ✅ | #4 pre-signed approval submitted later (lands) | 8364 |  | [tx](https://explorer.solana.com/tx/4Wtttyp4PKjqTChbg1oALTdCQKzpt6wZbhXyyq8Qgp58gr67XDYWYhKGmk5RXfasVm9EQWcSbTUMa9kuJLozj5dj?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 41178 |  | [tx](https://explorer.solana.com/tx/45yowySijLH6TxMyTXSCMz2x9CCyHUifFKzNnkbHWPfJVftzN2uBEFr35g6wnHS6hPLh6WoRfUU1A3xJNRmPYjq5?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1796617164) (expected Rejected) |  |

## 5. config change adding an executor (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 add attacker with Execute: config tx + customer approves | 39678 |  | [tx](https://explorer.solana.com/tx/5XzJQdJgnHafREm7VqpxMrNeat1hKQFnw5avHKibvNT2UahfrshTok76DAtQjfZQW6wVjfze9apQvLZUqs8GWAsK?cluster=devnet) |
| ✅ | #5 guard review (anyone can call) | 37684 |  | [tx](https://explorer.solana.com/tx/vTZDSDPuhxiGtjE6pnkA5C3sTmryQNgbXQsX3oUMtzaThbRfQfsj854HmTPkYAFU32NE42Mx6ror2obmSisL3pg?cluster=devnet) |
| ✅ | #5 proposal status after review |  | Rejected(1796617167) (expected Rejected) |  |

## 6. Binance-type: plain transfer to a new address without attester proof (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.3 SOL to a new address: create + customer approves | 45106 |  | [tx](https://explorer.solana.com/tx/2QuLkB15tLhwrhAD22jU9BnYdDBU3CsZrRKTAdKrcdhydduRgSWk8CttvPyNkqidSCfhm2krq3tSdAuBntnBsZpP?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 41515 |  | [tx](https://explorer.solana.com/tx/5JWfHJ5VEs5rR1oPhYE69Nk3uh4v2nveP9PRjLBpHwrZmoqWArMmSnRvdbCMAj5Zkx2keaNdBowkC6oT7Pjqe7p7?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Approved(1796617170) (expected Approved) |  |
| ✅ | #6 guard execute, no proof | 39277 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/3jrpbM6kc16Q68jAnTzTsZep1ZNmcoGAfG2SYeEtVYoEp9Q2LdkGr39cwqFeN3ugimWn4EG9HaK79oZZjfdQRpvz?cluster=devnet) |
| ✅ | thief got nothing, vault unchanged |  | thief 0.000 SOL / vault 0.950 SOL → 0.950 SOL |  |

## 7. bypass: the customer member calls Squads execute directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 direct vault_transaction_execute by customer | 15961 | {"InstructionError":[0,{"Custom":6004}]} Program SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf failed: custom program error: 0x1774 | [tx](https://explorer.solana.com/tx/5zNJRQKx6mhym5oZWuqDkdrcxSczMbcfM3CCTAevaSosy8u8dRaqUsNjf5dJoUmzrLPmAAttknQjzNv22XA5C4mA?cluster=devnet) |

## 8. large payment with a valid attester proof passes (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.25 SOL to A (known): create + customer approves | 54106 |  | [tx](https://explorer.solana.com/tx/2K96NxC94XURUL5ucy5NJ78mnR8yp1kMPV4DepAQa9bcc7ahtQsBDWL1o9iG1T44fk8rsGqkF9WKqBRtvcw4pGZZ?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 43015 |  | [tx](https://explorer.solana.com/tx/38fky8iwnWVktGS4RXVr1qWQ6mbiqBqUmREZ7GGguWFG6JEKiX4etdrMJS3FLrdYA8aBDrh94NMETte7SkU9DLuL?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1796617177) (expected Approved) |  |
| ✅ | #7 execute with a proof signed by the wrong key | 42844 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/6gyE5P9W3oWaJYTh5VPkW1Cq85wMUQnS4aL8rC21ZcrfYFLmfcGaSD23KRnWjaf9cSrTEjpZqf22nvGnSd8PDAn?cluster=devnet) |
| ✅ | #7 execute with attester proof | 64525 |  | [tx](https://explorer.solana.com/tx/gVyRgo9LT5pCFVg8pRVa7h7vHpY8QwgQrzkdr8zvPBTsK9S5e8Z12kJbiyv8DA1Kgt6SkQENvvpHAnApG3DskT7?cluster=devnet) |
| ✅ | A received 0.25 SOL |  | 0.250 SOL |  |

## 9. rolling caps: new-destination cap and total cap (M-CAP)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #8 pay 0.08 SOL to new B: create + customer approves | 45106 |  | [tx](https://explorer.solana.com/tx/5KPnnhcRKQM8gk2RJNCejZ4Vri5SFtovjPZJ1iaDXREb2ox9he3c4ppa7C1XTDFb39No31FQVEkVzP3M2hfJPPmw?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 40015 |  | [tx](https://explorer.solana.com/tx/5bkbMmgdFhaeGews4mSv8Q3W91tUixVRnChEpTJjaDpuGMaRJtixZ8gk8Tbes9yaVLn9c7TD2ZjLUhGnjBDVM4HN?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1796617183) (expected Approved) |  |
| ✅ | #8 execute (new-dest total 0.13 ≤ 0.15) | 74148 |  | [tx](https://explorer.solana.com/tx/RkgcWrSgFkWWGJUUkZ4ePv7YrtUUN7TWMrjsQCA2asr1ibT9gd4dRNSRF7SRupwQ7ZtkWSCL1kuNL4rbughx6yp?cluster=devnet) |
| ✅ | #9 pay 0.05 SOL to new C: create + customer approves | 46606 |  | [tx](https://explorer.solana.com/tx/4hmz5DxG8Uy1ZK4YDjLYHnRxLBUhUV78kKRDvqVWdtudhh44vMAqYrVeGDf8GVjSMimAE2KFySbKaNQNcFqHjL4P?cluster=devnet) |
| ✅ | #9 guard review (anyone can call) | 43015 |  | [tx](https://explorer.solana.com/tx/2EmkLK6D14o8iEWzZNscUyhMiouob1PbWcmLtL1CbjwgUVeqtqbDNHYpP59X7ucdKP7MSbQEDnrFWusAx8HrLfLa?cluster=devnet) |
| ✅ | #9 proposal status after review |  | Approved(1796617188) (expected Approved) |  |
| ✅ | #9 execute (new-dest total would be 0.18 > 0.15) | 39526 | kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/vtddxKnBvgw5Z65Kd4P69hZ9o9wvqF355zRv5nmDCciJzCasa3PfWG5Fyfq5uYf2MPshQfq6zhweBmmu2iCoVBL?cluster=devnet) |

## 10. loosening the policy waits; Delay mode holds, then releases

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer set_policy(auth response Reject → Delay) = loosening | 12937 |  | [tx](https://explorer.solana.com/tx/5HBU6NAXTYKJDJmJoC4UzrD5yd1QyULYsLzVjjWTgLGENfuB8ogXf7zZBLJ9g7BLEVbUYtJSppsWPMRuvZYv3zVj?cluster=devnet) |
| ✅ | apply_policy right away (expects HoldNotElapsed) | 7013 | {"InstructionError":[0,{"Custom":6009}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/2zxJKVsQomw5581vj3ZWLqpqJNtSHE4KFWEziQpLc22wJasyvoK8yVzUWc21rWr3EWDw4BDmYpdKAymSx9qKJ9xk?cluster=devnet) |
| ✅ | apply_policy after the delay | 11749 |  | [tx](https://explorer.solana.com/tx/63qt9mwE7KotFAdmYstFinTst69pCL9hcs4RwPMtL8FTFjK8CQk5KhPWe9RtUimVztx3vVctxft56F2uBGKeKK2n?cluster=devnet) |
| ✅ | #10 stake Authorize(withdrawer → new key), now in Delay mode: create + customer approves | 50029 |  | [tx](https://explorer.solana.com/tx/5qxcJzTzmNTvqBxMfVvk1ATKpzHkXdq1xHNvD9rpCv2H3CXVhYgUUAzujjfL2sEbr5g9UvYBjdyJL3fjrZgScu98?cluster=devnet) |
| ✅ | #10 guard review (anyone can call) | 45916 |  | [tx](https://explorer.solana.com/tx/3Ltmf7bADcJdxhesCzpUAbzB3tyQNyrxiZSZYnQu4XFeauD1FuufNTSQAG7PN1JrS5QFBWc3SCKErL9gYHosEHZZ?cluster=devnet) |
| ✅ | #10 proposal status after review |  | Approved(1796617212) (expected Approved) |  |
| ✅ | #10 execute immediately (expects hold) | 27003 | kova: execute blocked, reason 13 | [tx](https://explorer.solana.com/tx/5tdVEMUtHF7HXPo4x33VfgPUwUCxKUqHamp1d1rdAd8hCbjSDBHtXtDHL5cnGqTcdXWFHj3ESE6Fhyb7AJhDK6Y1?cluster=devnet) |
| ✅ | #10 execute after the hold | 61398 |  | [tx](https://explorer.solana.com/tx/3BvbgqzyaXp8etLRxkv6dUeFXNtL2rWbKH6uE998n2sKD3s1PKyx52WMG529iYoWgKcZxM7ETZ6KgkryEKLRqdmc?cluster=devnet) |
| ✅ | stake withdrawer changed only after the hold |  | G2Q27Tdxp2gX8VC8tc34eD1jqipf56a2AjxptQ1PJDFG |  |

## 11. exit, phase 1: request and early attempts

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 bad exit shape (guard out, nobody can execute): config tx + customer approves | 39560 |  | [tx](https://explorer.solana.com/tx/5C9YbTTEv4hw4ms7c21ETrMDn9zHHdnMVyx4Q94CRnjGPQXjNicQQD8qhL9yx27hZaPReHVuqu7D7aqgFR1nUgBz?cluster=devnet) |
| ✅ | #12 exit: guard out, customer back 1-of-1: config tx + customer approves | 41166 |  | [tx](https://explorer.solana.com/tx/3G3FAeVMpWwn5cKpKh5TF5uo5LMNKPCwy5XEBiydQrTudndaDdDJBLwfij2mEcmwbeuCcYQAmzH4jPQzURVmHXGq?cluster=devnet) |
| ✅ | #12 exit before any request (expects ExitNotReady) | 11161 | {"InstructionError":[0,{"Custom":6011}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/39fkvshrwE4qfsZivSviY2tn6Go5uCe2S9z77GXspZxtbdEokZ5fsnspTMz22N6tjYZSViLbDcvCAg2D88HfaAP7?cluster=devnet) |
| ✅ | customer request_exit (120 s exit clock starts, event emitted) | 15730 |  | [tx](https://explorer.solana.com/tx/41KLLmQWuCcLGZbJmAp576Naf7Ncua2aCKRNT6m9vWfmK2HEp4hnGf6L7ssEoo9HPTVTkoSCEmSPKRQaEQdSNH6D?cluster=devnet) |
| ✅ | #12 exit right after the request (expects ExitNotReady) | 11163 | {"InstructionError":[0,{"Custom":6011}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/3tGoubPUVnFrpUryUnCCrDhEJczwbYgiRBPNHhbEiBbwYE4ZK4YUWg2A3vMdrTHS9teVhPrG2BbRhoE89H3ySKDb?cluster=devnet) |

## 12. exit, phase 2: after the delay anyone can finish it

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 bad shape (expects ExitInvalid) | 12928 | {"InstructionError":[0,{"Custom":6012}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177c | [tx](https://explorer.solana.com/tx/FzNdFGXAnh2jqAfL99JgThXf8z9P62siVSeeDBKj1ipH5oQhiVibZimvZChs1fR184S7UhheWsiCyfjCYKDpapY?cluster=devnet) |
| ✅ | #12 exit by an unrelated payer | 47551 | kova: guard exited | [tx](https://explorer.solana.com/tx/5YKW127TURbJYCtpPN3vs17XEHdcERtro7ZQcYtk9mgNA4EfBT9WRdYVQ5gNrPrxCeDUi5Zwt6KfEYsQ4ZaGE43G?cluster=devnet) |
| ✅ | multisig is customer-only 1-of-1 |  | before threshold 2 members [6, 3] → after threshold 1 members [7] |  |
| ✅ | #13 customer pays 0.01 SOL alone: create + customer approves | 50196 |  | [tx](https://explorer.solana.com/tx/2T2GB1nM1Zrg4j8n9kcyqN3PSoHZ1pCdCBpzPWv4JXKghyA7qSQDDDv3x9XA35PkBcL7UPWPJCX28pN2QuCm27JM?cluster=devnet) |
| ✅ | #13 customer executes directly (guard gone) | 19889 |  | [tx](https://explorer.solana.com/tx/5t9iU1HCaDExnmMAM7rByg24WQPCpqdgkg8at7BybshtdUvu2qZs4G4K68bUAmgCKEhRPyfg1dCNHCWfjpbXr59S?cluster=devnet) |
| ✅ | payment landed without the guard |  | 0.010 SOL |  |
