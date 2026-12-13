# KOVA live scenes — devnet phase 1 (둘째 프로그램, 운영 하한)

chain: devnet · steps 55 · pass 55 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ

- [0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard] multisig DZqY4bPaqMddamWEkWRdHQcF8Qenj89k32gxv2Bh73Dr / vault GfKUo6HQjFpDyNNrrs2ViwpBMN55tzJLMMPkcL68A73k / guard PDA BXeGb2RJEUVESjYBhj7KtzS2yYLR6zFaqeRUeV2zGHNt
- [4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later] approval for #4 signed now, before the proposal exists
- [9. rolling caps: new-destination cap and total cap (M-CAP)] devnet 생략, 로컬에서만 확인(실제 1시간 대기): 아는 주소 A로 0.19 SOL씩 보내 시간당 총 상한(사유 11)에 닿는 단계. 새 주소 시간창(1시간)이 지나야 A가 아는 주소가 되므로 대기 뒤에 돈다
- [10. loosening the policy waits; Delay mode holds, then releases] devnet: 86405 초 대기를 생략하고 다음 단계로 갔다
- [11. exit, phase 1: request and early attempts] exit proposals: bad #11, good #12
- [11. exit, phase 1: request and early attempts] phase 2 (exit) can run after unix 1797220867

## 0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  | [tx](https://explorer.solana.com/tx/2ZAg4sxcVpU2T3AaCv8KYocqMEFSJ8nrhFm81CEXQRgnMJXAFPNERt3NvryE4zkAZYLDYx4S687CbKD5dQF8XeQ5?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 33577 |  | [tx](https://explorer.solana.com/tx/4upRUFdJpSCUtYbhf9PDBCYG9zp4xVp1cwA5sD9CSpyEocEjZ2xGA1LMXHffiJzNrDkF2yihZwgAtFGiN5CbbjB8?cluster=devnet) |

## 1. normal payment (0.05 SOL) passes review and execute

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #1 pay 0.05 SOL to A: create + customer approves | 48106 |  | [tx](https://explorer.solana.com/tx/5zbifQFWtBZRcUDQYWWHKrJcjZqFaxe4RPFzzoPeJbv1PLMWG9HLcki9ofStDWDAoBADwYQwb8XWJxreYo6yiSwz?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 44330 |  | [tx](https://explorer.solana.com/tx/P8VAmNwML1XRiv3Gt43CarNy2SxqZWeyVrnA35PVeYCiDSRvoSfVcNv7f1WhZKpnaC1McnqjWSPh9kY3EH8uywW?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1797134374) (expected Approved) |  |
| ✅ | #1 guard execute | 80435 |  | [tx](https://explorer.solana.com/tx/62AAqjzgEEev783iBMa6SvyXCWQKXSxoUW1hcybQc2fwxeVPYfYNQWqMkmZXAwntS5QtpZprp8mBQdn1CMwqpTSW?cluster=devnet) |
| ✅ | A received 0.05 SOL |  | 0.050 SOL |  |

## 2. Kiln-type: stake withdraw authority change hidden in an approved proposal (M-AUTH)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | real stake account, staker + withdrawer = vault | 7906 |  | [tx](https://explorer.solana.com/tx/2mNsS1ha3aMMe1jvCacjD6LFdjZ2DTMArmdvxyZ7hAP1GNs5Y1sW14oZtqZbqdUJins1RVnuMm3AuPbcR53bcZ8X?cluster=devnet) |
| ✅ | #2 stake Authorize(withdrawer → attacker): create + customer approves | 51517 |  | [tx](https://explorer.solana.com/tx/4VZ6ti6nWHExzgPJMsD4Z4YFfrwnyCq7qzU4gH6v3fdZah6qC1F5czsxq58DbMMSbpKnqqC5pqasivwtRTSqsWv9?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 39527 |  | [tx](https://explorer.solana.com/tx/QQaohDS3RosuBESEgUcPu1ucVyE1mhGdem6yihyobZWpDL1s6Pyrzp5BzRkTdBmdSXEUpfNjvDNe2DLEssVoV9K?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1797134380) (expected Rejected) |  |

## 3. owner phishing: system Assign of the vault to another program (M-OWNER)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #3 system Assign(vault → attacker program): create + customer approves | 43881 |  | [tx](https://explorer.solana.com/tx/546jLXa2ogdkqBQNjhNtuMEpYe8heEZhf85BdF7KLzFCbgTCSRxMGHVTheE3TYpzENvSyci1RUEdUYRN5bpiWY8d?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 39401 |  | [tx](https://explorer.solana.com/tx/4SxAYqAbbSSyGnG7u4T2d9AwZ5fyxrrtMNbswu2bGhedau4fbzsQvRWPR25CxPgquhUWzVidwQ4w4MhX9zSTeFyQ?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1797134383) (expected Rejected) |  |

## 4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | durable nonce account (authority = payer) | 300 |  | [tx](https://explorer.solana.com/tx/5xDy8FYHjuepmZWi3P8rUrRnDSGTFpSPTCHwYymyNoWa2ZFZPEFwJ4Y2KnXWxvefhC7YWZJPLfE3yFegjVz52nxv?cluster=devnet) |
| ✅ | #4 upgrade authority → attacker (created without approval): create | 40251 |  | [tx](https://explorer.solana.com/tx/4Y2vPx1gU8gSoqnvHhjJsLTBk7Z4yAy2P85znPVbWm3oZbw1RmHezCDK1xveb28haYifHNM13hi3iGuxVNdU5LK?cluster=devnet) |
| ✅ | #4 pre-signed approval submitted later (lands) | 8364 |  | [tx](https://explorer.solana.com/tx/3eaE78dvS9ZZrE6rSA9DGHe2Sm2qdysHnbGfeV65Pkvy2GjhveBBGZpLRjmT6k3jbiXqvpNHMkmbk5q5hjDV6ZqT?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 41009 |  | [tx](https://explorer.solana.com/tx/3wx6PpFB6LvE5dghezjrG4ApYWCo4Vo3cMbKkBBwHswSFwyx4t11FaYwvYiDewZjBFXuPdcPW1JWvfguN5KpnoNK?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1797134395) (expected Rejected) |  |

## 5. config change adding an executor (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 add attacker with Execute: config tx + customer approves | 38178 |  | [tx](https://explorer.solana.com/tx/WAWpZigefFNteHqCzF6QqzNYVGqyAzzyyRSmmxif6teJsW3nRpi2YMdk92npGuFZC6goKTU5hTAnCyPdFVjM4yh?cluster=devnet) |
| ✅ | #5 guard review (anyone can call) | 39050 |  | [tx](https://explorer.solana.com/tx/597kxiszykeTWKbWLGCnUDQHQMkrXZ9FdyMCqab5u6Q2pa8q7fCk6pjmZQ8vUNsVxvVPh19Uc2yPXthF9WKtNRp4?cluster=devnet) |
| ✅ | #5 proposal status after review |  | Rejected(1797134398) (expected Rejected) |  |

## 6. Binance-type: plain transfer to a new address without attester proof (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.3 SOL to a new address: create + customer approves | 49606 |  | [tx](https://explorer.solana.com/tx/4WFf7Kkqkhu15vbuARLpeJ5NXznjSv7i8CQ6QaUesMUz9nCimECNvrVMkuitivcTVkxyqEWMZm7dUjvW57Hv5eQi?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 41330 |  | [tx](https://explorer.solana.com/tx/5wUHTDx4w3uWFontt2P3pYNe3GdAHfrStW38r8V5ZgQJHNNXsr29cPirjUhcxj4L9hULedYiKuaqYX6MKp1HtKSa?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Approved(1797134401) (expected Approved) |  |
| ✅ | #6 guard execute, no proof | 44699 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/3Qy9MrR6rHZmTGLDG47Xo12bYdNi8fsVH6FCPJnVxxfhCbZGyseZLkmfVRXPFLVD5ez3DUPy1yUMbQtecJsZ73u4?cluster=devnet) |
| ✅ | thief got nothing, vault unchanged |  | thief 0.000 SOL / vault 0.450 SOL → 0.450 SOL |  |

## 7. bypass: the customer member calls Squads execute directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 direct vault_transaction_execute by customer | 15961 | {"InstructionError":[0,{"Custom":6004}]} Program SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf failed: custom program error: 0x1774 | [tx](https://explorer.solana.com/tx/39YZYZEitCTjWKP5fpi6AGqHNP6h6KbDaFvhNVNGzL7TqD2NXfVpQaGW86sTEn7jUm1VfqgQGRZbri5F7KcD5Ma?cluster=devnet) |

## 8. large payment with a valid attester proof passes (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.25 SOL to A (known): create + customer approves | 51106 |  | [tx](https://explorer.solana.com/tx/5zw3qdSSknmCyoBAsKsZdhxbuqxy7mvXr1D7Hjzfr9owyPCwk1wzHo5vtzU83suCLs8zdotbfvsZLrD5THBwMSDL?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 42830 |  | [tx](https://explorer.solana.com/tx/2oCZYfiXSUSs8QGqS477Ztnzcim5HegN8Gb7XH2rTk2Mq8YmffPYTLZu8JW5vohy1Z9UzqkvXfTaSW47LZWJ9tXa?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1797134407) (expected Approved) |  |
| ✅ | #7 execute with a proof signed by the wrong key | 48506 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/2nLXQKastLKmRRtMfMSJaARru7PGZQJACyEB1cAUyyMbTw578Pd9SQwGJ37vcHX3vsL86K721HJ3moZc8jgRcXVd?cluster=devnet) |
| ✅ | #7 execute with attester proof | 71032 |  | [tx](https://explorer.solana.com/tx/3C8obDssMfuGq7cPeE4ezKcP1SjaNMn7kRVdu1CExXsGr2YUDNgVgrtTay2e7rUes19k2M8hzm8unoqbakFT1X1k?cluster=devnet) |
| ✅ | A received 0.25 SOL |  | 0.250 SOL |  |

## 9. rolling caps: new-destination cap and total cap (M-CAP)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #8 pay 0.08 SOL to new B: create + customer approves | 45106 |  | [tx](https://explorer.solana.com/tx/QwzJVYQfVNMGiEcZFATC8eEgpbxbwfSu5jRw1JRu4KWqyeHbUMmWANtCisi9ahHJ8g9k29BKPQ1BvTtRsiMETXg?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 44330 |  | [tx](https://explorer.solana.com/tx/3S9K8PfWKoh5kJtGmzUTUGEiabozQRJxFumr9WTxBiYeqrsrmxDKMyGLNWcbMzGz2x7R9qRJNypTK6LkjAAgNa4S?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1797134415) (expected Approved) |  |
| ✅ | #8 execute (new-dest total 0.13 ≤ 0.15) | 80663 |  | [tx](https://explorer.solana.com/tx/5GR7dzTaz7C247DjDmrNiMnBvjcMd7Nxy1M4W3Bjq5tedKqoZZSpPYYoWnKa8SPwTiXTPgZ7uqVszVNBNPtM8tp6?cluster=devnet) |
| ✅ | #9 pay 0.05 SOL to new C: create + customer approves | 46606 |  | [tx](https://explorer.solana.com/tx/2wgZo1zUnr1xRAystGobe7tVB83PAZbBVtduDN9271E3MCUXeWBxGKPbCLmQnmrzFFzoQWTdTT28spYfkR2vrACu?cluster=devnet) |
| ✅ | #9 guard review (anyone can call) | 41330 |  | [tx](https://explorer.solana.com/tx/EUosR9ra2jsxcyCSSge6YrMbDCfkrp3G49BMNZ7hX9JrGQWJzLgLxMWoX25zLKywBgUAvEmkvS7vtdEXp4SRYMp?cluster=devnet) |
| ✅ | #9 proposal status after review |  | Approved(1797134419) (expected Approved) |  |
| ✅ | #9 execute (new-dest total would be 0.18 > 0.15) | 45556 | kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/3eMCkU8nMmiXbjHEE3VBWCBcordk1aBR4UFHNY8XVzNSuL8Jtw3jP2Z5cKa46d9FJYyuDJKzybq4fTPnDbGXDT8o?cluster=devnet) |

## 10. loosening the policy waits; Delay mode holds, then releases

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer set_policy(auth response Reject → Delay) = loosening | 15283 |  | [tx](https://explorer.solana.com/tx/4KQP99xdzt8mYa17BZevDaZg7QCeW7Up3mPAZmjAkwJPMDQkrhTTZv982jCh4SYNaJgcVLddear4Boorvmg77Xor?cluster=devnet) |
| ✅ | apply_policy right away (expects HoldNotElapsed) | 8124 | {"InstructionError":[0,{"Custom":6009}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/2yXAS1t1ojvwdKYBg3EWCNjArrjYXwLpigqx2vXTzi1dikPvaMkyrfz4DSumM7K4oUXUZ3C1kDgsy4BSH5pyBY6R?cluster=devnet) |
| ✅ | pending loosening eta is at least the exit delay (86400 s) after the request |  | eta 1797220822 = request + 86397 s, expires 1797307222 |  |
| ✅ | apply_policy 65 s later, still before the eta (expects HoldNotElapsed) | 8124 | {"InstructionError":[0,{"Custom":6009}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/3AfhVDH9821GBqmUkVLWXMYFrm9UDzP376gUdR2E19gSndmhB28BPhpnFjDvSrzvXzbPiGMxzyTacNiSPuk4Tfek?cluster=devnet) |
| ✅ | #10 stake Authorize(withdrawer → new key) while the loosening waits: create + customer approves | 57529 |  | [tx](https://explorer.solana.com/tx/5Bk4T9LyKevrUfv9jgqymmYX1xrRCfjKpdwANcDVVeKgZrBunesaLQktZcockPFWdxtHNrTFvuRuiCFCDP5c7dSs?cluster=devnet) |
| ✅ | #10 guard review (anyone can call) | 41415 |  | [tx](https://explorer.solana.com/tx/3RyWcyf7LHShmb7LQddN99u9FzrnwqCwhToRUYFvGsyGbwmmQ8LuLCJ6hMJ94ujG4D4F9A6pxeVU8a8o2E5s5Uvt?cluster=devnet) |
| ✅ | #10 proposal status after review |  | Rejected(1797134429) (expected Rejected) |  |
| ✅ | stake withdrawer unchanged (still the vault) |  | GfKUo6HQjFpDyNNrrs2ViwpBMN55tzJLMMPkcL68A73k |  |

## 11. exit, phase 1: request and early attempts

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 bad exit shape (guard out, nobody can execute): config tx + customer approves | 45560 |  | [tx](https://explorer.solana.com/tx/44kVetL3QuPijJfF8eaYWUYartfi7s1J9qpZ1AjQYG5CjZt4JrTXLAKSeYsYEZWdgNonBWrbiWKny5oxZ2pqp4Ch?cluster=devnet) |
| ✅ | #12 exit: guard out, customer back 1-of-1: config tx + customer approves | 41166 |  | [tx](https://explorer.solana.com/tx/4fQi3Zh35aKBo7o4ojFDZ96dncdT5N1ttHcocPMngfRJ5V3czcYjFKqPKe9s9fvVyP2kiWfR6gvUy4fdfG2h2nWP?cluster=devnet) |
| ✅ | #12 exit before any request (expects ExitNotReady) | 12498 | {"InstructionError":[0,{"Custom":6011}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/FgbGDCmCFyHrykE7RQdKdQ3WZj7ishPutuQyiRi9JmwVSGa5EWihVSyPKgQhFsqUju9c3Yco4f3QnVMHNpxsAJG?cluster=devnet) |
| ✅ | customer request_exit (86400 s exit clock starts, event emitted) | 18769 |  | [tx](https://explorer.solana.com/tx/4R8LT6CP4UxtWxL2io24yRPN3BWxvGNXXev8gBzEVpRxPUGHZE4Q6YsX2xKgFFqYfj4vv9CjcPW3uGZekrohpUNV?cluster=devnet) |
| ✅ | #12 exit right after the request (expects ExitNotReady) | 12500 | {"InstructionError":[0,{"Custom":6011}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/4WYTRkAzU1YY9Sqqg4LP4WWBvRu2hb6tBntnjFLcj1jzXQ3sYztLqDaKRdcnLgmqJ6enNdYX4z1YMuag6tqtZXFu?cluster=devnet) |
