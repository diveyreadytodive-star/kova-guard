# KOVA live scenes — devnet phase 1 + 2 (exit) — 개발 모드(대기 단축)

chain: devnet · steps 62 · pass 62 · fail 0

> 빌드: 세대 C(12-03, 증명 면제까지), 개발 모드(대기 단축) 빌드 sha256 앞 16자 `bd1b82c9faeda2c8`, 74kJ…에 12-03 배포(운영 빌드는 `fa5e9a60875dce7f`). 세대 구분은 `docs/explainer.md` 7.1.

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard] multisig A5KZWsAQUPUtZuK5ZF99Dso72RNttmQmcbNKxNTJGtV2 / vault 847Y3NDnv3FUhh2m5HtDpW8BxMteMDqKXELERvz3KDFj / guard PDA 4oi46yXh7uz1JkyEb7HXdK52RVKnC6SJfEnUsAKiM9yt
- [4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later] approval for #4 signed now, before the proposal exists
- [9. rolling caps: new-destination cap and total cap (M-CAP)] devnet 생략, 로컬에서만 확인(실제 1시간 대기): 아는 주소 A로 0.19 SOL씩 보내 시간당 총 상한(사유 11)에 닿는 단계. 새 주소 시간창(1시간)이 지나야 A가 아는 주소가 되므로 대기 뒤에 돈다
- [11. exit, phase 1: request and early attempts] exit proposals: bad #11, good #12

## 0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/4VfysRQheKrbJndje9A6hmyTJWzfFXN8wzMpEYrQuvTM68QNkJqCchxc8Eb6czMJNJQcYyjaMmbAvmq9SS8uYjXY?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 31209 |  | [tx](https://explorer.solana.com/tx/2SKREXivt6gpxKjk8spYZdpEViZFdCvAZspJBRmt7mKZ5sbHkbiQwqGNdk12iPE6krUB6CNDk6ECfZryriekX42Y?cluster=devnet) |

## 1. normal payment (0.05 SOL) passes review and execute

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #1 pay 0.05 SOL to A: create + customer approves | 49606 |  | [tx](https://explorer.solana.com/tx/466qTzRSoTVeYacL7gNBzLuuwdoWitKC5G4R2rd27Y9ecd7Ji7fKtnUzftpV1FyeqPb8DH2fv2tdipgK3HYUJTH4?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 41486 |  | [tx](https://explorer.solana.com/tx/3dyegD6viqopStrBQ49uBT1i9rgjgX3uSnPq3LsgJsVaTJ9f9ioMehr2h26aSVax8SFP51KKb4epNGqY7gTxgssc?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1796287695) (expected Approved) |  |
| ✅ | #1 guard execute | 74003 |  | [tx](https://explorer.solana.com/tx/4HqPJhrfCD8qtZdurQYrcFiheqN28wQnL3kY7M7TP5HiKip2WsFENJVWz6vbLFUL6z7MfPP56HWJmLN3S51MwAMK?cluster=devnet) |
| ✅ | A received 0.05 SOL |  | 0.050 SOL |  |

## 2. Kiln-type: stake withdraw authority change hidden in an approved proposal (M-AUTH)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | real stake account, staker + withdrawer = vault | 7906 |  | [tx](https://explorer.solana.com/tx/3jQaQFDfDRK4pjjgek9PvTftojdgWof2MGuBH27f9FTgjXAVZ6DBbF3MoTrUPA6nD5DKvi6DVpp3NjYrcVUPKz7H?cluster=devnet) |
| ✅ | #2 stake Authorize(withdrawer → attacker): create + customer approves | 50017 |  | [tx](https://explorer.solana.com/tx/RBrRhi9cCnVFe8nvNW7bfABkR6zDqBF2Zsvt3kXptmz44gp5rjjRPXSzH7kqKYeZQrK58qYbpvoUnyEAazwt2Po?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 38162 |  | [tx](https://explorer.solana.com/tx/379MQ8SDfCZXLquMFKpDxTrAhPMbxYRrPj2qD2bQUhsaBAevSS82BWzZXQHSmn8WGEuWSZGQd1HU6y4UiECW96xn?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1796287702) (expected Rejected) |  |

## 3. owner phishing: system Assign of the vault to another program (M-OWNER)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #3 system Assign(vault → attacker program): create + customer approves | 52881 |  | [tx](https://explorer.solana.com/tx/4hwtRoNcptdUAjqveJRVp79Ax5XennhmVjCmWGi5qzcuXKbft8uVgQyP9Am78XQDYue3HAP5rcUG3tM9mupLPoxR?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 38056 |  | [tx](https://explorer.solana.com/tx/3xTm9j3B8EbktU56N1znBHy7Lrh3RZjoC3ATwRdRtCMxP3i1UenuBbnqtGhsZJBTSiQ9Ki5vs24KceL5kybaQTTT?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1796287705) (expected Rejected) |  |

## 4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | durable nonce account (authority = payer) | 300 |  | [tx](https://explorer.solana.com/tx/2M8H4XBRr95E2SaTkqPxPpiVo9QLF6badVrJcEeA4vjmVmJotCo6ShxKePi7dPVCbBMAY8tyWbqdjUGb5CVodi3D?cluster=devnet) |
| ✅ | #4 upgrade authority → attacker (created without approval): create | 44751 |  | [tx](https://explorer.solana.com/tx/5QjBrkz15DEQvucKQQxNMQy57ZphnCCXU91G9xyqkEh9x18qKqe5D3BAbH7QC3xt3frL8zHfTFiSjb2vq2AZwfLM?cluster=devnet) |
| ✅ | #4 pre-signed approval submitted later (lands) | 8364 |  | [tx](https://explorer.solana.com/tx/iJQN8UZ3bMYwWEg662hxjWBaKGg3SDE8gwuE8jbjtwy74Mcz3u7WbxUk5sJgjHcbyHGghjhnHui4FkY4f85upS6?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 38144 |  | [tx](https://explorer.solana.com/tx/2AihR9SJSUezvkA3FCeu6zKWmMrBE2Hd5wmjY7iniKyy1ptbCcvmdgH87TEqqneB4mGbegrLMt1a5kH8cRs7LBM2?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1796287716) (expected Rejected) |  |

## 5. config change adding an executor (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 add attacker with Execute: config tx + customer approves | 39678 |  | [tx](https://explorer.solana.com/tx/3fYaHF3f67HXgkbsAR3Hd746C4JN5VWznS1auBbmYcPZRrWWvXGveN1v8FkpBYNiHCnUjDNYpi8QvuUB5Aim56r2?cluster=devnet) |
| ✅ | #5 guard review (anyone can call) | 39206 |  | [tx](https://explorer.solana.com/tx/r296PC1n1nTH7dWV7z7wKtATZZLqiwRdz23XCFAwDsVkF8sqyGprDaw1iziiMA2zfsdUwZvW8rxLxUBDwPE6Pmc?cluster=devnet) |
| ✅ | #5 proposal status after review |  | Rejected(1796287720) (expected Rejected) |  |

## 6. Binance-type: plain transfer to a new address without attester proof (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.3 SOL to a new address: create + customer approves | 46606 |  | [tx](https://explorer.solana.com/tx/eJeHYaqwUt7zeyeCr8AyBRSTM4p1YgBwHL6nysVq4qCeSb91DLQBK2AudQ7syTvSk43cC9jErNxGpjzJ1R3vuyc?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 39986 |  | [tx](https://explorer.solana.com/tx/MFsRPgAT7JQCTqm3kNvrZshtCt3JdUbNaWpq4jrfAoM9ZpNANAySZS2vxZGGzkL4AA7boNEX2cHA5zSXFmVNW9Q?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Approved(1796287722) (expected Approved) |  |
| ✅ | #6 guard execute, no proof | 39268 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/4Exge5XKdmkTGt2S3EJnnrjyJ9ZNSQzZNSiSmDwrKwrBLoNCA2KGzZ1D2LAan6GtgCHYovUoAU2nW5BuqNz9NqCf?cluster=devnet) |
| ✅ | thief got nothing, vault unchanged |  | thief 0.000 SOL / vault 0.950 SOL → 0.950 SOL |  |

## 7. bypass: the customer member calls Squads execute directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 direct vault_transaction_execute by customer | 15961 | {"InstructionError":[0,{"Custom":6004}]} Program SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf failed: custom program error: 0x1774 | [tx](https://explorer.solana.com/tx/2cXYgQgCjMQbsMPWvat3yqZ1X3TWeovJijXxMLBGSHDSh6e4ocfhPiPubYRoh12V7ubr8Yyy1uozMTT2vKzsGyAB?cluster=devnet) |

## 8. large payment with a valid attester proof passes (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.25 SOL to A (known): create + customer approves | 45106 |  | [tx](https://explorer.solana.com/tx/5joYLKozKeC27JvM5QcJqxtLWp3cCwxW6phzo3jCdFap8QYZSbvPzQ5Qg2neGBEdhQRaDjYybjEp2nH4sRTLpfqF?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 39986 |  | [tx](https://explorer.solana.com/tx/57F1YPx8wqNDxxDf5oraVK1MzMHMXoyyRWoSuVnyTrbx8V5SWQerdEWaKcQLRsSMg9Lqf1QruazSW1EYNpUXJ6jZ?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1796287729) (expected Approved) |  |
| ✅ | #7 execute with a proof signed by the wrong key | 42790 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/K8HwZxWj9AuEGZAVRTvQzw5MdQD5ffdbWPswNZXHjGgKogN747N2Akp44yaapX8aSzfg9962byBDCFdfBGyb2vz?cluster=devnet) |
| ✅ | #7 execute with attester proof | 64471 |  | [tx](https://explorer.solana.com/tx/4YKKPJtsuC1swNQNhaaYRswEnLF7EgkyJ9SnyJM7dFDhTMYNJHtKaeg1hq8vDqcVP8izj7WY8icVzREftMkc6Xa2?cluster=devnet) |
| ✅ | A received 0.25 SOL |  | 0.250 SOL |  |

## 9. rolling caps: new-destination cap and total cap (M-CAP)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #8 pay 0.08 SOL to new B: create + customer approves | 45106 |  | [tx](https://explorer.solana.com/tx/MTnK5DPd7BUPCV3D7xXGsBzTWgTp9feF9SvS9ZjWEQfDuVVRRNmfNY7zUpueSzbKR88wCxK8hcChEsAN3UiM9wU?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 39986 |  | [tx](https://explorer.solana.com/tx/2KnUmJonEH5bpR2eh2dRaX2urRBvpP1VX6Zy2PhWf7f9Q5L9nwaC44LsRFx1ciGsxCMV8Aw9eMNRSLpaPKuXd749?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1796287736) (expected Approved) |  |
| ✅ | #8 execute (new-dest total 0.13 ≤ 0.15) | 73745 |  | [tx](https://explorer.solana.com/tx/3uLo1AQjLZXojk6joUjsZsiz2jnP9eLoBQm4xqc2fQprNLt1RDQCyfbqvFJLNkMyNPbaZq61qB57bHDR3SiUrN98?cluster=devnet) |
| ✅ | #9 pay 0.05 SOL to new C: create + customer approves | 49606 |  | [tx](https://explorer.solana.com/tx/2CSWhAfANxtdGwyUvZ5U1XiHWXwS3AhnceBQwGnkMYKxMaNScHV9LBaaUnS7fXYMdFdy5RACfUadyGdfkSm8x2CV?cluster=devnet) |
| ✅ | #9 guard review (anyone can call) | 39986 |  | [tx](https://explorer.solana.com/tx/4bYkFVWKnvnBjwezhBBK1oDmAP9qg7pwTi8n1sTks3zs9dPuY6H6pHJ77N32yzVAuWBNSgxRAJop3cXuXuHrstgf?cluster=devnet) |
| ✅ | #9 proposal status after review |  | Approved(1796287741) (expected Approved) |  |
| ✅ | #9 execute (new-dest total would be 0.18 > 0.15) | 39545 | kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/5jhcE7bEa1d85MU1LLAqBrwtK1DPuYgqGKkNzsGN6cHtEt5Maxj5dMwFmkWyqFFLULpWmyJZBDynzpWzXwVwzbNx?cluster=devnet) |

## 10. loosening the policy waits; Delay mode holds, then releases

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer set_policy(auth response Reject → Delay) = loosening | 12926 |  | [tx](https://explorer.solana.com/tx/5GW31YGTEvxQHfZvKYzQLMr3UNvicpzLNNVWfPBnkwJkASqZQA6qvic2qRLDcw7QunAeZkrBVoW7ij1pcwm5FkPF?cluster=devnet) |
| ✅ | apply_policy right away (expects HoldNotElapsed) | 7024 | {"InstructionError":[0,{"Custom":6009}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/63XSpZdHZCNtR1m4fTCpPQcuikY4K5a4GaNwrujp6K68QnAE2eFe53pz1H1r7b8f6nDb11sV6BUeUSgkZ92uitep?cluster=devnet) |
| ✅ | apply_policy after the delay | 11762 |  | [tx](https://explorer.solana.com/tx/y88txKddokrJYCjGHnruzxoKvQNsy5RZJi7Wh9LCh5MyFJKG5KCxrmwdXwuqdKJ9nSvF5CxNEJEjTn7Eb7rpPSU?cluster=devnet) |
| ✅ | #10 stake Authorize(withdrawer → new key), now in Delay mode: create + customer approves | 48529 |  | [tx](https://explorer.solana.com/tx/AmmnohZSiy9VsasUmGSuV7g7Hmb7Zqc2xTM4pY4iJp99ndsWvcD5rfHnTArG17VCnzzMghEAVQyCtXTD5RyPCj6?cluster=devnet) |
| ✅ | #10 guard review (anyone can call) | 41382 |  | [tx](https://explorer.solana.com/tx/37nzfysLkZtFoAHKKaBayxF4AmLg1viprovuYZy3B3SiXrFioycdeA4bFB5L7VyVyfapWTGSNb4kc6NLYzJp77qE?cluster=devnet) |
| ✅ | #10 proposal status after review |  | Approved(1796287766) (expected Approved) |  |
| ✅ | #10 execute immediately (expects hold) | 26968 | kova: execute blocked, reason 13 | [tx](https://explorer.solana.com/tx/3pjYokC5g11AfnaiWyZ6N1Rb4bjzDfDkoH9EuXVpzNdRVDk4Bpmy5n5ZVhR8ZF1xjBcpreugjGDuVXXi8cNuUQTA?cluster=devnet) |
| ✅ | #10 execute after the hold | 61358 |  | [tx](https://explorer.solana.com/tx/3iNEaq1DEwMqyR7cdq6247CFVzPicqCXjPSBUYyYgcAtyXLy6yjkGpkPTjyFMjHVdmDdjLpWB1T4XWPBWBAoY2Vv?cluster=devnet) |
| ✅ | stake withdrawer changed only after the hold |  | FdvomBjBknmBmGjAqJBwdqNvdFqFtqfYu1H2ekgK21pP |  |

## 11. exit, phase 1: request and early attempts

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 bad exit shape (guard out, nobody can execute): config tx + customer approves | 42560 |  | [tx](https://explorer.solana.com/tx/3ED3SxzJv16XMqkMAbX9VqQgQJW1owTBEWYngsZeTHEZwHAr3oVszy68JN1WtxvArR658cTBAynJYSnrRqwJyoEA?cluster=devnet) |
| ✅ | #12 exit: guard out, customer back 1-of-1: config tx + customer approves | 44166 |  | [tx](https://explorer.solana.com/tx/5uRWosM6sei9ZP6CJF5BJjJMqomDszsbtRBDXw2uTYRkwJ5aSp9zCddPmCC5nG4sY5PaEHkjUqody5WikMBNX2rB?cluster=devnet) |
| ✅ | #12 exit before any request (expects ExitNotReady) | 11159 | {"InstructionError":[0,{"Custom":6011}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/4fqe15hWLZnW9CSFmGBLYF7sbvDrXhVSGPCpxBG2JMbXC5A7Mx3ginm9edLdchNfewFNoreVmswAnNC3qpn1pejY?cluster=devnet) |
| ✅ | customer request_exit (120 s exit clock starts, event emitted) | 15730 |  | [tx](https://explorer.solana.com/tx/54CuWE5B3t8kvzRmV6pyuHcn8JnHLJRiNesji6CSGV2T6N9bQTCmE4HBdUiMw1dXCrbnRuPN6LT8CZRygPSG8dUq?cluster=devnet) |
| ✅ | #12 exit right after the request (expects ExitNotReady) | 11161 | {"InstructionError":[0,{"Custom":6011}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/3Kwh21w1g8mkgxSkWBgW3rHyFhErMd77YzXE9TVvmLdUdUi9KdmJCQRP45nvH52F2iRNnjAuEzsHZSYAPrLwRW8Q?cluster=devnet) |

## 12. exit, phase 2: after the delay anyone can finish it

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 bad shape (expects ExitInvalid) | 12926 | {"InstructionError":[0,{"Custom":6012}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177c | [tx](https://explorer.solana.com/tx/4Ks18CbnnrrWbwk6DRk6cJ9rDpNV1vs7CbJaPW5pT9sJsfUEsn7wC939umoKVEaY2nxKk6o3mxfKyLMp6YV5VV8X?cluster=devnet) |
| ✅ | #12 exit by an unrelated payer | 47549 | kova: guard exited | [tx](https://explorer.solana.com/tx/3HnD6NgWpUaC7N2Uifa9gNYfbnMSSvzN2B9azrHxwvTzY7rN59vh8Lsxo4Zy3F4cD4siM8cNgLhDvKLevLfCBv2Y?cluster=devnet) |
| ✅ | multisig is customer-only 1-of-1 |  | before threshold 2 members [6, 3] → after threshold 1 members [7] |  |
| ✅ | #13 customer pays 0.01 SOL alone: create + customer approves | 48696 |  | [tx](https://explorer.solana.com/tx/3GzocB4WvQbaUiWAWDBbE7h18cEqQJbtMvRG3Hmsu9DcMCeDcbNobpYZFDcvE4DP2iDQmvivEgVxq34HvrXbBXon?cluster=devnet) |
| ✅ | #13 customer executes directly (guard gone) | 19889 |  | [tx](https://explorer.solana.com/tx/2v6QwENbnhTkoA38spnXHjNpXAX62Yazd6o695LoBTFgEZkd9WKf8gbW5oXdrZhQKA917qj7ZA8dDiPy8uFDyTxp?cluster=devnet) |
| ✅ | payment landed without the guard |  | 0.010 SOL |  |
