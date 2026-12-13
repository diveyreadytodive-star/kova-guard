# KOVA live scenes — devnet phase 1 (둘째 프로그램, 운영 하한)

chain: devnet · steps 55 · pass 55 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ

- [0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard] multisig E1sgpoZ4SBpHq4eUihe9PzaR39JDMY7cwDzmSPbisVyh / vault F8JJ1UhnZ2MtqfkFBeCAF9T2tdKtSxc2r7oX1rL74dDD / guard PDA AmWGcwBw3Q6mWDDCUfm2TVoYBhVSB5WCwkQnZiYy69Kt
- [4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later] approval for #4 signed now, before the proposal exists
- [9. rolling caps: new-destination cap and total cap (M-CAP)] devnet 생략, 로컬에서만 확인(실제 1시간 대기): 아는 주소 A로 0.19 SOL씩 보내 시간당 총 상한(사유 11)에 닿는 단계. 새 주소 시간창(1시간)이 지나야 A가 아는 주소가 되므로 대기 뒤에 돈다
- [10. loosening the policy waits; Delay mode holds, then releases] devnet: 86405 초 대기를 생략하고 다음 단계로 갔다
- [11. exit, phase 1: request and early attempts] exit proposals: bad #11, good #12
- [11. exit, phase 1: request and early attempts] phase 2 (exit) can run after unix 1797160657

## 0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/3ho9jCp33XWozLdk1dPUFY1z5j8PnqCb9ST41kkoVw2i2Gf2pvrD85A8Vh8buxUoMMbjKVB8kUeRBQNbAoFLmcFX?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27577 |  | [tx](https://explorer.solana.com/tx/5Lj8TW8L86FDpNdyHosv9ACzDgQsLPnEN7yhCuianMgJZCSYM9uXNbLvP2fKitDowTD1eUzwaeu275wdVerCbint?cluster=devnet) |

## 1. normal payment (0.05 SOL) passes review and execute

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #1 pay 0.05 SOL to A: create + customer approves | 48106 |  | [tx](https://explorer.solana.com/tx/3kmDdruT97gqQRpm2LVjGu319aKqYTZeqj5uD64a78zTHYJPet3NXYm1EfSnWrabXS5MZH8VjssDHxuf5r8KFJWg?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 45830 |  | [tx](https://explorer.solana.com/tx/5axei2G6t255gHttyqC63pPQpVgW7guV7HwceBfrmTxDP2FQwPn5e4WUbEiNXhYCVdwk98QwFJ6JeouoBfSjBjbP?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1797074162) (expected Approved) |  |
| ✅ | #1 guard execute | 80111 |  | [tx](https://explorer.solana.com/tx/5URfWHKdYL6ZVTomnSjB4eiEg5mMfaHSaiUdv4cskVh6tGkyen5TUaCA9MrwBsZTpTsZPbGTc71v6776NqfPKBF6?cluster=devnet) |
| ✅ | A received 0.05 SOL |  | 0.050 SOL |  |

## 2. Kiln-type: stake withdraw authority change hidden in an approved proposal (M-AUTH)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | real stake account, staker + withdrawer = vault | 7906 |  | [tx](https://explorer.solana.com/tx/2oLcZjYFrsaJmVPoKQuY3xLfktehYarNL76NYVWi6rCkyGzA67r3jvkxzBqxY9fgR1UHt8nvChhcknMhUHzeGqsp?cluster=devnet) |
| ✅ | #2 stake Authorize(withdrawer → attacker): create + customer approves | 47017 |  | [tx](https://explorer.solana.com/tx/4qTHs8ejogqXq3q4NyNagTemmcuvNUfyjB4AQQq8xjVMJYhaUrQovoTezKfYzJWbC5G4yVHeJQNiBycQLbgGDuGY?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 39529 |  | [tx](https://explorer.solana.com/tx/3e7T8RnHmmXLHAFT9YVqga7itWMr4oXZSDcrN7cpGFHZM9Es3orqYWTB7jAMC3gqnnom6gwhRqLF4dZC6MHE65iL?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1797074168) (expected Rejected) |  |

## 3. owner phishing: system Assign of the vault to another program (M-OWNER)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #3 system Assign(vault → attacker program): create + customer approves | 43881 |  | [tx](https://explorer.solana.com/tx/4WcMnbSeJCQMj1iHVL7ZfJZbaDootXmrCnZgztW1tcBBxM4v65YqUb4jhJVyZ3frW3qAkifJEwhBiWu1tzVCZ9TN?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 39401 |  | [tx](https://explorer.solana.com/tx/32xB8bJmT445EBe7xU5mK72sLpcQExLgLA5BbaWybPuMDboPX5yyYpW8xv8CiH9er7aHLciMxr3N6xiDKVs7zmnW?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1797074172) (expected Rejected) |  |

## 4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | durable nonce account (authority = payer) | 300 |  | [tx](https://explorer.solana.com/tx/4jJSY63fg3oVUYjaVKUx1YA7itDb6WCdwGfiY7tuXJFc67bpsqyEU6aPF6CBVL4z6E9Xu4aE75YDyDWcQkGZmWx6?cluster=devnet) |
| ✅ | #4 upgrade authority → attacker (created without approval): create | 35751 |  | [tx](https://explorer.solana.com/tx/3edxoWNwfCphFBdjdESQkJfrnaJvGzYLYvba8rKyd3ZLEXhSnK8TYHJLKvtrzhiW62HTxzBNemkXfVaRmSMVatvs?cluster=devnet) |
| ✅ | #4 pre-signed approval submitted later (lands) | 8364 |  | [tx](https://explorer.solana.com/tx/3u4ZapGuKMqh9iAkMR2DdzQcRTr4gSsNG4icWDDn2ZZPskGCNKtXvMqRCJEzFX7YkoRkSMYQrAbgbc1Rqo4pu2Lg?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 42511 |  | [tx](https://explorer.solana.com/tx/65jZSb5ckvD9Xj9kcXHqaW4PJT5g5TquYh2ogfoqwMN65ZfEeiAmxHbJQeM2ZR4zAAdx5rcoFBJZqoXdgxBpbnz9?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1797074183) (expected Rejected) |  |

## 5. config change adding an executor (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 add attacker with Execute: config tx + customer approves | 38178 |  | [tx](https://explorer.solana.com/tx/4DjQdjbmA1MDwA6W84YBU11cCdCLVQzCs52cYaq9QHNL9RXnR29Q2TfPD9FQYNKLJ3cEAw3pL5YbmkevZLJ4kw1h?cluster=devnet) |
| ✅ | #5 guard review (anyone can call) | 42050 |  | [tx](https://explorer.solana.com/tx/bKKJPdN2WzYTd5hX6LV3KM8NVQ2ga9ZXZuSJaNmX2dzYA8arW3nWk5QwzMVbzsif83ASGBQnwF9wMBjd9QnVkLY?cluster=devnet) |
| ✅ | #5 proposal status after review |  | Rejected(1797074186) (expected Rejected) |  |

## 6. Binance-type: plain transfer to a new address without attester proof (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.3 SOL to a new address: create + customer approves | 45106 |  | [tx](https://explorer.solana.com/tx/2ViGs3jYrLeTxBYNLiH6EM2ePaGJTcrbQjgdRtgXSPVX6WLvgWEoz8tUTXD36H1wQMiHBo7EQ5Yyb12uBj8ffzg4?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 44330 |  | [tx](https://explorer.solana.com/tx/5Zmh8afL9j3xSEy7Zofp2Z68AX4qKxTX8zfZodUi6okxh4tmUKpyvzgS3ULMhhzXQmyJr1uB6mEDvPQgR8Hh6rU3?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Approved(1797074189) (expected Approved) |  |
| ✅ | #6 guard execute, no proof | 44716 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/3uq5hz5YUQGHZVZ9SELox8jarhS1ePV9SXNnAFJup6fTsgVL3iP2hp1KMs2fDQUXM2T81ZCxLjHYq5x2ojkG4fgC?cluster=devnet) |
| ✅ | thief got nothing, vault unchanged |  | thief 0.000 SOL / vault 0.450 SOL → 0.450 SOL |  |

## 7. bypass: the customer member calls Squads execute directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 direct vault_transaction_execute by customer | 15961 | {"InstructionError":[0,{"Custom":6004}]} Program SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf failed: custom program error: 0x1774 | [tx](https://explorer.solana.com/tx/21MDWuuGD1VX1HhJjyF8hMyyuEK52JCgFF1X2WnRdBBCVbzgjuQC4iemgAXyAW8W8Sy9nif6HDQXwSozKDVaNXm2?cluster=devnet) |

## 8. large payment with a valid attester proof passes (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.25 SOL to A (known): create + customer approves | 49606 |  | [tx](https://explorer.solana.com/tx/3vUjzLQQaeCdDbJXgwvRvvhrSbTp2DgoV6iopQSzQMvL1cYZVEiPFQxrqzY3gcLUMMEtfPUSTP7c1duJ9t9zeqPm?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 51830 |  | [tx](https://explorer.solana.com/tx/3Zr2Pf8XPwzofwRx2KU9USyhowi4MwqpZpocyyDzdG5JftP4cw7sDeeyMDyUcF6nHJejyHrpqCJujUDkBWPYMi6Q?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1797074196) (expected Approved) |  |
| ✅ | #7 execute with a proof signed by the wrong key | 48411 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/5oCeUwypQgdG6Hv6CZ6s1Qjb1WNP3wNuVr5Q4CWXpZxidMADSg6AMgPB1nehzgiB7Dn7XS4hS5D3oKLdB9yxq1h8?cluster=devnet) |
| ✅ | #7 execute with attester proof | 70812 |  | [tx](https://explorer.solana.com/tx/ZyCE9hkUACEGS66biW95q63hrcDWBXESbLv9FZir3PjJphNcH1suTtLESFTdDEv862aWnpMxzdFFfL1iPmuUy6C?cluster=devnet) |
| ✅ | A received 0.25 SOL |  | 0.250 SOL |  |

## 9. rolling caps: new-destination cap and total cap (M-CAP)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #8 pay 0.08 SOL to new B: create + customer approves | 48106 |  | [tx](https://explorer.solana.com/tx/2KMtYanjaUX5xhqCAqQLnCQQobJJrjpC9hcbVxfLbPtyNufH1pVtr8FMx7SLZXcdVFQf8dXyBoTVWyJvMVMtLmms?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 41330 |  | [tx](https://explorer.solana.com/tx/47c4z7m3cA8ZQTbX4RUbZn5xfzHXKAx8Lecq8QQhSDwjwaUTCf3qXRXaTV3FE8hqd9qFcE5PJXgg1eqMUseDf6iw?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1797074204) (expected Approved) |  |
| ✅ | #8 execute (new-dest total 0.13 ≤ 0.15) | 80541 |  | [tx](https://explorer.solana.com/tx/2HzjbodYiBQRr2umtvhF69AoWNxWjkwj5oxx75G3L3TKad8sRfUwVooDiiY6mGYfMjkd4jbrzdf4poaEYXhH9GRw?cluster=devnet) |
| ✅ | #9 pay 0.05 SOL to new C: create + customer approves | 43606 |  | [tx](https://explorer.solana.com/tx/5VyRbqxqEJx9mbQArKRJkhea478Mp1VqcByH4mJ2tyZAHeKqAXdoYyJjW8W4YUymEmDhnhLm8eyJ425eUN6JDyQi?cluster=devnet) |
| ✅ | #9 guard review (anyone can call) | 41330 |  | [tx](https://explorer.solana.com/tx/ooj4TjX7Bq1ZMySFHDKZUQa14Vtd8yZJT9C4CA2tbct8FnGEvU3hPyBVwbCQ53C5HGiUqPUYrzyHigjh63v2s11?cluster=devnet) |
| ✅ | #9 proposal status after review |  | Approved(1797074208) (expected Approved) |  |
| ✅ | #9 execute (new-dest total would be 0.18 > 0.15) | 45529 | kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/52eFFPGEiTBDHo1gjUh2LLGfEfMha1fz4zS8rmexM3yeqc2D3nvFXfUPH6558dRk8nZuj2Ju821PR4aMfuzJKCqV?cluster=devnet) |

## 10. loosening the policy waits; Delay mode holds, then releases

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer set_policy(auth response Reject → Delay) = loosening | 15283 |  | [tx](https://explorer.solana.com/tx/3VTjTFUMtCoMtRMf1j9RLkuZ7ynmna6KPR1DH8ZqQTZsmWPPXsYR9gsKUBMhgurFMC5ZsRqFvJgg85EiSE9faEXf?cluster=devnet) |
| ✅ | apply_policy right away (expects HoldNotElapsed) | 8123 | {"InstructionError":[0,{"Custom":6009}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/5FQ8keqKbqNwxhb9LRAH3xnZjZePAprC3M5ooM1RxrBDGTHtDGAEffjzrevVBLaB8PtL9vUGSinvTFUsGbcXWpcq?cluster=devnet) |
| ✅ | pending loosening eta is at least the exit delay (86400 s) after the request |  | eta 1797160611 = request + 86397 s, expires 1797247011 |  |
| ✅ | apply_policy 65 s later, still before the eta (expects HoldNotElapsed) | 8123 | {"InstructionError":[0,{"Custom":6009}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/2orNG6mam688HjJ6SuXYi4VxEb6UqYaVRgtdTRgv5kXLFnQtiSyrSadjiHfkkh3fBE7mfTqjenoHiCKaFw58Bv3f?cluster=devnet) |
| ✅ | #10 stake Authorize(withdrawer → new key) while the loosening waits: create + customer approves | 44029 |  | [tx](https://explorer.solana.com/tx/Cm9TAZHt7V1j2WAnGRrmA8KaSZWrY89pQ4o3SauAndLzajeUgDURmPNFnhmgcoWeaW6BB74KiqXDX2pLSmfajnh?cluster=devnet) |
| ✅ | #10 guard review (anyone can call) | 41417 |  | [tx](https://explorer.solana.com/tx/2HyhXSRV4yjsMUDu91TsboxEuFY1S9tZquJcoiwt7bAdfj7ruFhcV5UGE3VKSiKw2Q6oveZtcFWx6snUNcw3S9yp?cluster=devnet) |
| ✅ | #10 proposal status after review |  | Rejected(1797074218) (expected Rejected) |  |
| ✅ | stake withdrawer unchanged (still the vault) |  | F8JJ1UhnZ2MtqfkFBeCAF9T2tdKtSxc2r7oX1rL74dDD |  |

## 11. exit, phase 1: request and early attempts

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 bad exit shape (guard out, nobody can execute): config tx + customer approves | 36560 |  | [tx](https://explorer.solana.com/tx/5pce1BnLjD1fiLrCRcYaPhtvZB6MDoW4go1oXe6XV8YKGzXJKssG9Dhjr96KSBESCJinJZh23YqGxGTwLd877PHe?cluster=devnet) |
| ✅ | #12 exit: guard out, customer back 1-of-1: config tx + customer approves | 41166 |  | [tx](https://explorer.solana.com/tx/5GKEtkFrwKA7UMAQZCh1Nj2DukMHuEkXPAUdmFoQBvXr2dTpGPjhMd95ULjSJUgcPvfYGNris1915Giet8iE1Rgb?cluster=devnet) |
| ✅ | #12 exit before any request (expects ExitNotReady) | 12498 | {"InstructionError":[0,{"Custom":6011}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/5fpLqVAiBXmgzouK4q4PnkKsPyuYHEWWfN6Viwgq988DZ3X8udaPEhvjvbnvySCx4GNuMkaYpiVGQWGADuwTSdCk?cluster=devnet) |
| ✅ | customer request_exit (86400 s exit clock starts, event emitted) | 18769 |  | [tx](https://explorer.solana.com/tx/4T9EDJB6uz6QjX71zK1BxA7CMTGiBYeKJuEApAcXXm1Bg7h2ZXNs8DiV5qm9kGAM9ogirzbW3Ywyeo1DBETCvu2B?cluster=devnet) |
| ✅ | #12 exit right after the request (expects ExitNotReady) | 12500 | {"InstructionError":[0,{"Custom":6011}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/DtC7VL7gDZQWeio7THf8HDBaoLTbGajzRgynDvoyuzT34Kj764J7FFyFHSiYBe7qUwd1gK2A6UQ6c9ZxwbKq6R1?cluster=devnet) |
