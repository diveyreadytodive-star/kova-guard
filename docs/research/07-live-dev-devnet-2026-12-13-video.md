# KOVA live scenes — devnet phase 1 + 2 (exit) — 개발 모드(대기 단축)

chain: devnet · steps 75 · pass 75 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard] multisig DCEKn9ii4jPg6RMogXknHuDCMBBzkJEUk92xwkHJQjm9 / vault Emp1e3uphEHDjYMSw24BfCsLZekPq55NySS9mUby6JaF / guard PDA BWTQyYMx55LbjN61XAjQ77zvoNf2BmSGTgFsoTWhZv7W
- [4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later] approval for #4 signed now, before the proposal exists
- [9. rolling caps: new-destination cap and total cap (M-CAP)] devnet 생략, 로컬에서만 확인(실제 1시간 대기): 아는 주소 A로 0.19 SOL씩 보내 시간당 총 상한(사유 11)에 닿는 단계. 새 주소 시간창(1시간)이 지나야 A가 아는 주소가 되므로 대기 뒤에 돈다
- [11. exit, phase 1: request and early attempts] exit proposals: bad #11, good #12
- [reclaim 1. close the review records of finished proposals (rent back to the payer)] reclaim: 10 records closed, rent 7776500 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim: config + book rent 12321375 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim total: payer 17661021590 → 17789388740 lamports (+128367150 lamports, fees included)

## 0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  | [tx](https://explorer.solana.com/tx/3zPQ9TNjya6SfMaJLcKZA3ABV8m1SxSdGCQdCVNh2a79PY9huTYo6Ko5bs5RnJJYmxh2SFTsoH7nHRYtyYz5RPM4?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27681 |  | [tx](https://explorer.solana.com/tx/3yqHZcAyxNfUf2KukN2dEyTCYcRAfawxGB3wqR5ox3JzuDtjGq7N5J7zLGcjTyJ3Uwt4yXBb6J1mQDMmdSubY7se?cluster=devnet) |

## 1. normal payment (0.05 SOL) passes review and execute

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #1 pay 0.05 SOL to A: create + customer approves | 49786 |  | [tx](https://explorer.solana.com/tx/4uqwhLR7zKm8HFzNofck1PVDSCJrzL1YYbTZQHS1QMUF5M6oPnLpF89hT8A25v2mBGb9g7511Yzy3xHZ76RLwVrY?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 44219 |  | [tx](https://explorer.solana.com/tx/4WqDyZzeC6RNq8tuHLG8cpTYsKCSrFsdAtsS6zEghDvSd8BaBgZ6yy5TTMkYwHRyJ7sZX1qBT1QtwjfHVSpaLFLL?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1797093150) (expected Approved) |  |
| ✅ | #1 guard execute | 80163 |  | [tx](https://explorer.solana.com/tx/3PGXq5B2UZptgW63N8RfeDMz34nZPNAnHY6LHdoqJnCqKfo5Hfs123CbvAbfTfowvdUHu63QS4CbMGAY7HzL61R4?cluster=devnet) |
| ✅ | A received 0.05 SOL |  | 0.050 SOL |  |

## 2. Kiln-type: stake withdraw authority change hidden in an approved proposal (M-AUTH)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | real stake account, staker + withdrawer = vault | 7906 |  | [tx](https://explorer.solana.com/tx/Ap1QMPu6h3Tv946yLcyDsenZ7x2Ezsb8ByuuvEc2RZfvYt9w2XCNnx5aRZUUqtas3SDVM86ngZKZVfzKrCcLrDi?cluster=devnet) |
| ✅ | #2 stake Authorize(withdrawer → attacker): create + customer approves | 48697 |  | [tx](https://explorer.solana.com/tx/3Wmr1kJZz73HcHA9u3FAghPHjTXuBza4heWVYGfSsF1HYXnL2Qj4RyMRCLXJgxkb9277y7NqdMrRfCW5L6dLuggi?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 39468 |  | [tx](https://explorer.solana.com/tx/2K1rFvyE5YpkAiZjfcUCzztZHQaHqXa2pa4YfBHQxLBdmEmhYxL3Y5zhLaWBWHXdFAe2vX2cVx9nYy9ewsbMPMff?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1797093157) (expected Rejected) |  |

## 3. owner phishing: system Assign of the vault to another program (M-OWNER)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #3 system Assign(vault → attacker program): create + customer approves | 44061 |  | [tx](https://explorer.solana.com/tx/4YAMS8fxAbnF4EstF7QRBysEW9YAJhvrh754iBArJDfhusUzskJ4i53n5zQ1PpXkWtQuxWzr9N396hkqP6MEtJck?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 40842 |  | [tx](https://explorer.solana.com/tx/5pRcpN58kBPq9S3tGxKusKSm1uasDSJ1E2tXp1AySt7vutDgnW8aPUSh78UVauJ1TbYihhwDMRwJ3kTxfrMAzXCX?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1797093162) (expected Rejected) |  |

## 4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | durable nonce account (authority = payer) | 300 |  | [tx](https://explorer.solana.com/tx/5Js3Y18sDPqFSAAhLV9EykpkkveEkcJtbBGMKB49R2RPwFNemvKPPtNoTadBw1Jgzv8fEKsC28G5xhYfgtFVofN1?cluster=devnet) |
| ✅ | #4 upgrade authority → attacker (created without approval): create | 37371 |  | [tx](https://explorer.solana.com/tx/291WmQdKbExWS7ptMdDQ8Rgp8gYSK3Li8tHsyQnoH1cCGihoTGCvaB1wTuFYhwngRePeyUr999Yk8nBEZ6HTEQ9H?cluster=devnet) |
| ✅ | #4 pre-signed approval submitted later (lands) | 8424 |  | [tx](https://explorer.solana.com/tx/f1gmMEFq9eP1sFbUyE87nQKWhzanrmox2zNu47hENNcuFdk5aP2o2qPuyW8r1HQHhDyH3YzWQY1kbVtjet4VWdX?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 42450 |  | [tx](https://explorer.solana.com/tx/5SXeo3RttUBkcfFbQcrdKjGWCpWJ2UTWwfufho5SGyFJr25Y1DcfrPXJFneymswMXFtC9zi1adEpLqKXhBUozpdS?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1797093174) (expected Rejected) |  |

## 5. config change adding an executor (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 add attacker with Execute: config tx + customer approves | 39858 |  | [tx](https://explorer.solana.com/tx/2hA4r17QZiFybyBJQHi9ioeeoP4GvHA6Q4waQwF69AX5xebEgn5onBWn2siqa8eGmVns73p571pwtAjCmR6Dj3iA?cluster=devnet) |
| ✅ | #5 guard review (anyone can call) | 38989 |  | [tx](https://explorer.solana.com/tx/5bGbH8nn9vqmmbK3x1ightrJ9NH88gXrQvr1exbH2FNrhRyNXaLEDi6HFhpJPKB5NsQdjBEH9gEetp1Tzd2YccRa?cluster=devnet) |
| ✅ | #5 proposal status after review |  | Rejected(1797093178) (expected Rejected) |  |

## 6. Binance-type: plain transfer to a new address without attester proof (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.3 SOL to a new address: create + customer approves | 46786 |  | [tx](https://explorer.solana.com/tx/SwdWba29465CYfD8vErFdnApR1qB2wYMaMZDQ46hnACa8DrKtMQVxU6wa4ohrhr16FzdXBjAqQNQgyVJiLWR3MB?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 41219 |  | [tx](https://explorer.solana.com/tx/5T2HgSDK7Pef23KecaVJ5qK4LuAP9qWbNmWTZC9NiEpg3NAYBiy773jCo1sbdZmHX5xxYiDm4cvT9AmdeFaCDYVi?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Approved(1797093181) (expected Approved) |  |
| ✅ | #6 guard execute, no proof | 44576 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/4hNF3AiD4fzHKhNq7ztqnZTbCT4Rym7rkLWbbHsNxc3hg7Fev46NHgr17D1PhB27ysrbwZGyFfCwM5AyZ7CJgSc8?cluster=devnet) |
| ✅ | thief got nothing, vault unchanged |  | thief 0.000 SOL / vault 0.450 SOL → 0.450 SOL |  |

## 7. bypass: the customer member calls Squads execute directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 direct vault_transaction_execute by customer | 16021 | {"InstructionError":[0,{"Custom":6004}]} Program SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf failed: custom program error: 0x1774 | [tx](https://explorer.solana.com/tx/4UNL7HMJtL9KiTLt3eXF6w2SJo8e6kPX819ekiEC9QCRQkYVLz57Nzva1xXZ2su6csirVUMca3Gsq7QVEhFqXvMM?cluster=devnet) |

## 8. large payment with a valid attester proof passes (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.25 SOL to A (known): create + customer approves | 45286 |  | [tx](https://explorer.solana.com/tx/xX2LHdwmd738Wo8E2oC5m1aLPPJKUxx7ejUeynE7kS549YYXeYqTQ5sFgdqQQgVYbQSe7WjSSmAYetzESWpntJc?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 41219 |  | [tx](https://explorer.solana.com/tx/qfKYbQVocDqGeg36KRCawT2qHdHJQi9AAnBriiMUpaTBCN37Gw365RBqMZgPQ4JXYnEU5Py1shn682eukkorrXs?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1797093188) (expected Approved) |  |
| ✅ | #7 execute with a proof signed by the wrong key | 48467 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/q1ENbYdDLJsMC1hP8p1xKanh9MNANMX16JBenuy7rWk4wJLN4SzQA5xbPScp8qDr6kFp9DRRiot9bHyQN1j5rrH?cluster=devnet) |
| ✅ | #7 execute with attester proof | 70808 |  | [tx](https://explorer.solana.com/tx/4yPGRQxxpCTBZrpzUj8DPgbqaY71VM2NyWtibbh7cRXdqUVivwL1RNUBUTvymcmn7kXvWHXEdXs9KcUfHX5pDsF4?cluster=devnet) |
| ✅ | A received 0.25 SOL |  | 0.250 SOL |  |

## 9. rolling caps: new-destination cap and total cap (M-CAP)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #8 pay 0.08 SOL to new B: create + customer approves | 46786 |  | [tx](https://explorer.solana.com/tx/3eyTahzr5FQcfzospUTNxiW6hHVf3FG4ec7nMqtmqJMq8RTXSoKB4BgwYyHFak4wwmQ5WyofBxDBcNvTsdBh5Eu5?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 41219 |  | [tx](https://explorer.solana.com/tx/2cm5KMqxqTUhf7qLF6NX2Bsm5qbUerGeKQiDR46NpB17RG7wJtmdnTGdySomMud2Pch8GGuwrdjuCF8WGHZXbKkQ?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1797093195) (expected Approved) |  |
| ✅ | #8 execute (new-dest total 0.13 ≤ 0.15) | 80396 |  | [tx](https://explorer.solana.com/tx/2YGeszuBQPxwdcpAV6teC2C3kPL2SeLoHJHHCt3vH19CuXaB2mj3S8kvvMaz55wxifnf7dDkS9q4UpKfGBEZGCza?cluster=devnet) |
| ✅ | #9 pay 0.05 SOL to new C: create + customer approves | 49786 |  | [tx](https://explorer.solana.com/tx/21D3kYX9SqQaM1b2NFudT1jE1khzsMQ6fPHRyzdZ6LE5ry5WQ9i8P9gAa7ZGAqdgf3UyzqkEGMD6fKJUW6LrWFNJ?cluster=devnet) |
| ✅ | #9 guard review (anyone can call) | 41219 |  | [tx](https://explorer.solana.com/tx/5dGVxrKjR4SG9QoppKKUw74Z2qLzxtZdFy1EM1Ljddb8a8dJUE2JwxGyf48W5ZjcyQrFaxLvrsq3xULy4GmqTWmn?cluster=devnet) |
| ✅ | #9 proposal status after review |  | Approved(1797093199) (expected Approved) |  |
| ✅ | #9 execute (new-dest total would be 0.18 > 0.15) | 45513 | kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/5FvvhPd2NgyhiRp32NCRe8XUcrT9dMqihBuB3ZtCcrih8KRzcbmUg4iuaofas3BZg8xNchWBcdyHG4M9s287FcJG?cluster=devnet) |

## 10. loosening the policy waits; Delay mode holds, then releases

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer set_policy(auth response Reject → Delay) = loosening | 15283 |  | [tx](https://explorer.solana.com/tx/5o43tB83k1Hq9km6K4684KUi3zJw6sL6jkFrDGrMPd5F63aEgPiBKvGFWUEo67WGzq8Yib9Z74iSehATKpqnfauY?cluster=devnet) |
| ✅ | apply_policy right away (expects HoldNotElapsed) | 8123 | {"InstructionError":[0,{"Custom":6009}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/3jW7MKbTnh4vrQQDbRYiCXKr6dtdy7oNSBh35VQ3npmicVQCXmDHjqKsqvVWU5wLRCkmNKyNR79qdzJ44EVz2jYV?cluster=devnet) |
| ✅ | apply_policy after the delay | 13191 |  | [tx](https://explorer.solana.com/tx/5thbUQQrFop5dH3jx44LryhucKbxwTy8k6sj47bs6EyLjvRwwj6sQhq4UgSVB7BjXCNgo9E2YLiFUbBcU8vsC5FS?cluster=devnet) |
| ✅ | #10 stake Authorize(withdrawer → new key), now in Delay mode: create + customer approves | 54709 |  | [tx](https://explorer.solana.com/tx/2N2gBhTG6uLpsYw5zPp8qjS2AMoTsUU96HcuTyN3pSCxE9Y6tQ66oAHG29sPPC7kDpfoX7RiR2aNP6W7gNqrfXPM?cluster=devnet) |
| ✅ | #10 guard review (anyone can call) | 41141 |  | [tx](https://explorer.solana.com/tx/yT6dhhvB2TMa8ZqUj83DnhYF14FHRNqahM3bQ1GJcuX4FJBiE6NNyJQcsDKdbTDsifBDohccrEyQQBd3atRpgxd?cluster=devnet) |
| ✅ | #10 proposal status after review |  | Approved(1797093334) (expected Approved) |  |
| ✅ | #10 execute immediately (expects hold) | 32029 | kova: execute blocked, reason 13 | [tx](https://explorer.solana.com/tx/2SuviG8uD4jwH1nU2WmL87FCi1WWiyDHWgX9guW62t1zGLnhutYaSKqxFbvJBVTueK2PvkUNBYtVxtuCNx2NPMos?cluster=devnet) |
| ✅ | #10 execute after the hold | 67855 |  | [tx](https://explorer.solana.com/tx/5cFSL6h7ZQF4PmPvVBDNn4qjcKPtkSGSuBe7crXvZMPPE4ottecEFwYQ2edjgERd2Ntd1eGu2G4EHpLKFKtXGi2?cluster=devnet) |
| ✅ | stake withdrawer changed only after the hold |  | FsuScBpEWnwu5ASVTTFawhrPPCGuHkTQUd6GZZE2dPCg |  |

## 11. exit, phase 1: request and early attempts

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 bad exit shape (guard out, nobody can execute): config tx + customer approves | 45740 |  | [tx](https://explorer.solana.com/tx/eofAiLhkrxnFgrsiQBW696wV8gc93iNHK4BDwTpfyCm65S4gstWqMKrnxhWnEmWr9Gsw4vGTp8uPZF1siLUdbWw?cluster=devnet) |
| ✅ | #12 exit: guard out, customer back 1-of-1: config tx + customer approves | 42846 |  | [tx](https://explorer.solana.com/tx/5FpHtKanFWBbhvFr4srXQSYz6xHWHxvXMHkHeGWnfNH4FUh8Bk2cvnkPF9rsakCtkVhDPvhoR14tnWZsm2XaPpui?cluster=devnet) |
| ✅ | #12 exit before any request (expects ExitNotReady) | 11930 | {"InstructionError":[0,{"Custom":6011}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/3LRs533iERmqWQ4o2VhuM6GpkdWEwksmNr5Ki4dTjVvPSyenstg3dmpXLwE2UhpJU2KEACkeTUaCh2kHZCXnnmxD?cluster=devnet) |
| ✅ | customer request_exit (120 s exit clock starts, event emitted) | 16979 |  | [tx](https://explorer.solana.com/tx/4p3nrXLrhPo2qPStk2RoHjyLisH2aT7s3pFdCGURJUXBhrHb7f6RdVtp5vVoB87zXuV5TTbYJzrccbMMQcd8cif8?cluster=devnet) |
| ✅ | #12 exit right after the request (expects ExitNotReady) | 11932 | {"InstructionError":[0,{"Custom":6011}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/te62WeWaHC5UV7DZnLK7jHE3Gwd8eDuebpGVWy4TJa2PcnVYk6CqGSQ2pQrx5cGRLAXsBWzB1GgPCfUwu6y3Lia?cluster=devnet) |

## 12. exit, phase 2: after the delay anyone can finish it

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 bad shape (expects ExitInvalid) | 13682 | {"InstructionError":[0,{"Custom":6012}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177c | [tx](https://explorer.solana.com/tx/4RRi3dutpP8G3avyjqNLSgXTJdYo296QoduTVZWbqkX6kx3NZKodcWqHCaf4n6rcEBYmz8rkrnFd1S39SfWu4Qge?cluster=devnet) |
| ✅ | #12 exit by an unrelated payer | 48384 | kova: guard exited | [tx](https://explorer.solana.com/tx/3jtsCHmvNBvUvPMqqpMc1XRDB9WJSgUJhw76mzhx8XaaUqzZymLbw2MbgKH4WMptvyiuijbQeu9oG2H5APeS4txw?cluster=devnet) |
| ✅ | multisig is customer-only 1-of-1 |  | before threshold 2 members [3, 6] → after threshold 1 members [7] |  |
| ✅ | #13 customer pays 0.01 SOL alone: create + customer approves | 45696 |  | [tx](https://explorer.solana.com/tx/4pCBKBvqGNnfAz5hunumCShnReAz1iBj92txG92ig5BUNsZB7452ru5zEuC8hkk2bgaimP1XiwJqSVfNpKYt9KHL?cluster=devnet) |
| ✅ | #13 customer executes directly (guard gone) | 19889 |  | [tx](https://explorer.solana.com/tx/5BU1re3SbUX44v2iqmTgNHgjDmybLLzvAxKJ1CnP1douJpAikiUX7WTiiUexByqysRb3NGi6w3oXEuiCYBBqwsKx?cluster=devnet) |
| ✅ | payment landed without the guard |  | 0.010 SOL |  |

## reclaim. the customers take the vault SOL back to the payer (normal paths only)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #14 DCEKn9… return 0.11 SOL to the payer: create + customer approves | 44196 |  | [tx](https://explorer.solana.com/tx/BdAnQ25Mzsk9kRh83uMvrChZ6xFcmbQZ6dn6KKz9oETmR2dS39k3veQYua61rcp7YZe9exLTK3g6rgdDVXnra1t?cluster=devnet) |
| ✅ | (observed) #14 customer executes at Squads (guard gone after the exit) | 19888 | landed  | [tx](https://explorer.solana.com/tx/4X5HencLGnjSyBcxtBbK9B3BbSvPZX5vwTSnnybQR4LHsTxgtbuyXcf6TJAW9o4AGWjteNbUL7A8C6WvxTGhyboz?cluster=devnet) |

## reclaim 1. close the review records of finished proposals (rent back to the payer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) 2YqNMb… #1 (Executed(1797093152)) close_record | 18112 | landed  | [tx](https://explorer.solana.com/tx/4YD9Y1fSiNYENR2KnJeFA1gHA2Yr4aEHE8VKzguqo1pFb6WaCnnbc4h1Q6iNxgQkKfQgY9WgzywfrWNmrB3yPUmH?cluster=devnet) |
| ✅ | (observed) 2YqNMb… #2 (Rejected(1797093157)) close_record | 15112 | landed  | [tx](https://explorer.solana.com/tx/jsPQYGcieGrABJzDiv5upWodjLbxdqWgNHGLPKcshfWiTFaiAPRm9mAkB2rkafjmZU4BCFXU2qxg6wbs16Xe2zo?cluster=devnet) |
| ✅ | (observed) 2YqNMb… #3 (Rejected(1797093162)) close_record | 13612 | landed  | [tx](https://explorer.solana.com/tx/3W324TqAMbG47Jx2GZZZVgj6SamKkmofgphsqZiLtKggjA8fu9S7PqgpuuvoAPGur7rLyeKSxsWzc5wsNzFcF1Pk?cluster=devnet) |
| ✅ | (observed) 2YqNMb… #4 (Rejected(1797093174)) close_record | 13612 | landed  | [tx](https://explorer.solana.com/tx/Yn4QYNERaB1sxurHtgo97QzoncNBdZMxBuNwNY2ZtAEHEJuciPqdXHT5bzoURBjfpk3Q6eKwAHYAf6Ms2TyEYMb?cluster=devnet) |
| ✅ | (observed) 2YqNMb… #5 (Rejected(1797093178)) close_record | 15112 | landed  | [tx](https://explorer.solana.com/tx/5E1Byi3jfit63tXZU8JhYtcdZaidPxuwuodxMbSWF256xuV8FsaJzz4h1zoeh6Wg8CoWBaKFs21R6BMVYiMZVzBa?cluster=devnet) |
| ✅ | (observed) 2YqNMb… #6 (Approved(1797093181)) close_record | 13612 | landed  | [tx](https://explorer.solana.com/tx/27MHgZ5CaPEh84pquVv1rCWcCKsHcco5z51zrePL7bPvJeZK3qYnEqjwykLMt27GMyKwXut93HjBAG5PC6ugnyZm?cluster=devnet) |
| ✅ | (observed) 2YqNMb… #7 (Executed(1797093192)) close_record | 13612 | landed  | [tx](https://explorer.solana.com/tx/4iC5ZPYPoimytWCCZ6qrWxwja1772nDkCG2TvMKegYfPEHr2CAF6DR8XLBKtipkVMmFzRdJUuDvKwFHPpjmtSuEf?cluster=devnet) |
| ✅ | (observed) 2YqNMb… #8 (Executed(1797093196)) close_record | 13612 | landed  | [tx](https://explorer.solana.com/tx/2yPU8a6V2e61w6H7k4pFcRAxdxCFmbJdaxfw6ecpiLugcvsN6xAY5LizvasmZFpNPbNfaU9bDBeoYb8AJ3JD9R9t?cluster=devnet) |
| ✅ | (observed) 2YqNMb… #9 (Approved(1797093199)) close_record | 13612 | landed  | [tx](https://explorer.solana.com/tx/45JhQt3DAtxa5bvMd5d1DQ1URvExcF7tzVvT1sxN3WFiztzN8okB8Dsum6iuttYn5T4xE52vCCgXfqBj77KkGT82?cluster=devnet) |
| ✅ | (observed) 2YqNMb… #10 (Executed(1797093352)) close_record | 15112 | landed  | [tx](https://explorer.solana.com/tx/4CPhazDvW7eEfHq993UchyFJdWTqQebB4b6Jabw3T5ohPVmQJo87wF9nPkbCLemtaccuuLJpFuQckhnSfyacP33G?cluster=devnet) |

## reclaim 2. close the config and book of guards that exited (rent back to the install payer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) DCEKn9… close_config after the exit | 9803 | landed  | [tx](https://explorer.solana.com/tx/2fuuuvm4MK5HtXCzp4A5o9qrPPh5j1xzZqtTYh4gGBrESfPMhsFKQRm8M6LTboYHXn1daK9Ba4kxTDfNFHuMcfLh?cluster=devnet) |
