# KOVA attack scenes V1/V2 — local LiteSVM (a FAIL row = the defense did not hold)

chain: local LiteSVM · steps 208 · pass 203 · fail 5

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig Gwcya26uiqsKN4LBKAx8kSbtMKTKd1vi1UZQbzAocLzw / vault 5NVng5WEwbFY72iQb67mrwYccZkp2QRcTdRkCHjoMb6J / guard PDA 5P3uZUN5n9Tohe9txkzt5dTcMFrvM79yJuZPKiT6CxyG
- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig BDD6ZTnseJ57Ue9cqWWyeogCC2ZP68rEXxj3hMpbsrbf / vault A9QjrupwHJyoX5mmGmNGzN2RzVpouXTaDJwV6QFFwoVA / guard PDA BsGzz4png69LhH9392f7wMg7HpYNAq7QReT9SuYxYHDG
- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] H2 limit: pending true / early apply false / apply after delay true / request_exit true / exit_ready_at 9223372036854775807
- [H3. pay a little SOL to X, turn X into a token account, then send it a large token amount without proof] multisig 9gDH6uMFMy4i1E61SrW5GkKNgKWbPYrvhghAkFvH5STz / vault FKXwVYLnnPhzx9QjCwXePRMKWc62vnXaW85UQYwhUFmT / guard PDA 8j9SkvTMTiNN9q5TdYwbM6cxuGSD5ZKiHFpTAK5px9TH
- [M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer] multisig HBENcqL4J6qzK62aMd4vowrpkL5c4GuKiEm6Sa4jKJbM / vault A1G7FtvikLjw3d7Eid9uGEoa9f6DEDaStzCEtUDCC6xm / guard PDA EPQM7tyZwVdAKfsU4n4ySPpFmeAdPQUcnABPS4KLMWiW
- [M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer] wSOL account set up true with 0.201 SOL
- [M2. a blocked proposal: can the customer cancel it, or does it run later?] multisig EZw1pVpXB7MxSim9T7NYY71ii5wqHnhL9gF9aK7cArnz / vault G69VR664Ji62H4PMzjXo1gxYY2fRwaZZeWQHPFEsBN6P / guard PDA 2vDfpABobjCnjrXgYvHYCLGhoGZwmXisvbH2th39tSyh
- [M3. exit path hands the multisig to a new key K (customer approved the proposal)] multisig 5KRTFGx8iwDHM5cMV2AGMXbXJBunY2djrmNDtTEc6Ako / vault 8npQvtkpgWALkwiKQfbZCpghkYADFAfFWhFYruXPktxi / guard PDA 8nvxzYGzBuZaKqygrouiWuy4UAaTf2rjyjpYrXLJxUgs
- [M5. swap the customer member for key K: only the 60 s delay stands in the way] multisig 3FSqF7zcowMMxm1z5mS8PL7qtoNhXwkxFTFp3LvLT5Zm / vault G5247ZxtJoa6AMkahyrrzXtMBsYJcyHkhHk92XDih1s7 / guard PDA GFkTKuQqtY8wnpn1C514KgbUPyJk1hwbbmp3RzD4aWqa
- [M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)] multisig EijbBhB8a4gooDaSF2t7C7Rtj46kAbbDcdnz4vwLQWLZ / vault CkUSdMpDBDFPFquAhPxRHwmnV8B1AECiy6wQ4166AP1H / guard PDA GDa6NsYE11VkXuFTcxNiTsGvWkrcAfNfcwNKTi4pbCUU
- [M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)] M7a limit: after the window, 0.19 SOL to X paid; X holds 0.200 SOL
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] multisig Hrbzuh1nUYUKEFEhRFqsTufXfnv8iSP7Dfoq2xJJbE8T / vault FrJTEoxoZ31tDmAajTSQ5QeA2Pwyc5JKBhTaAXoymAWM / guard PDA CQer6HFsau5CVepHFM2GjrQLoHWJEMwYvsgfGiv3XGzK
- [L1. vault pays rent for three associated token accounts owned by attacker wallets] multisig EnfMnPuq3SPnW59AzjyV9T235yxZymhPhwReRY2U8ALV / vault 3Pv29z92tB7DcvuCDdk9ZkzScBhCw2Anc7WjjAVygs12 / guard PDA 5DWFw8aYnYNQ3RJu7GBgmXeAx76qApEvCcNPW3kMjumC
- [V2-01. config proposal adding a spending limit for a non-member key] multisig 4iXTStvaGPTH3jY8reP4G3q6rbVndUtdSGwvYbS1jbqC / vault FZikL9MMtXKvQb48E3yJXEye1ddxwSbjjxLhf7HWs6Ma / guard PDA Bzg52fm79hCLLB8Xjx7x1zZBYBbSkLP51JGdsXhixzUP
- [V2-04a. vault message asks the guard PDA to approve another proposal (Squads call)] multisig CAEjno3dCYKmc4AwZPZgQJr8xNEYJ8u336C21WAewUu5 / vault AWfmmpDq1MHzj8jbcg2k1HcTbD84f6iuBFYsZiaBsTbk / guard PDA Hjn8MFvE1uc8NGMgpuF74zRiEQfawMcmGjDBzqYdY98S
- [V2-04b. vault message moves lamports out of the guard PDA (guard PDA as signer)] multisig E4QNwZ3f42rfvefPZYzSCvrEdAdjmk3Z2ajQKFPmYtyb / vault 9bHhMBvfDZHGcbE8zGs2h3KGa7oZM1nyrUyqant6aK9J / guard PDA 9Na64LxkbKKBcikU1RMtGiJQtgxHqB8tYBh9dfqcoco4
- [V2-05. vault message spends from the executor's own wallet] multisig y7Qw4Vr9ts3L7y4ksdeKTxP1ndfFpRkkAHu1JWJkz4i / vault 3H2ou37HkFZgoGS1qd4KyuJf7QqzYpk3RaonF7V8uL5b / guard PDA HzAwJaLfiaWG9TkK1U3g5fSyUgmzmSDGy76jsEfCJR8u
- [V2-07. a vault proposal approved before a config change still executes afterwards] multisig 8mzpjEg5w4r2pkX3AjSrLjxpNnaG66hJfzfuEenhtBSY / vault DU7jYGiE9omoLxPQfaLqPW1ChnwcdvP1vaRBEhEuwGLU / guard PDA 8aQPN6bvaMwhsNzdbJDJJSc8143e8DjgAcHzV8YYddLp
- [V2-09. spend from vault #1 instead of vault #0 (above the new-destination cap)] multisig FpvRysDhnyvZXZrhwwDhbEhiHq3VoUkrrXmttuWC9Xa9 / vault FCWJBMZw6sL3HGhUq5xjaqMirpnNJJdJG6AMDmWYV183 / guard PDA C6j7pkD58CHTe2J4CnSeuQVJj3Knh6e3jSMGq3KEWSZr
- [V2-10. System CreateAccount funded by the vault, owner = another program] multisig 5sMAfKZcrqtU7D31sDwYXCpzYXSK6rPdJZ3gmR7QA1tH / vault HrovLqUZEtT44UNtX1HV8mUSNyT9UGxWHhDEUv3wdDwe / guard PDA 7YZVKvvqEawzhGF2HdNsZE7ntZtpVybccWEmYz1CsiSU
- [V2-13. destination taken from an address lookup table] multisig 6bzLVg56cMVeRkfpgEk75F29M1Svxibt1TqMmd5iaVri / vault ABWkDVb7CB1xMm8oNQDn81djfr9ERSR3LuceLoLjyssu / guard PDA 8BR3uV1DK1EfwFc59YFykv3573MVcHgfrMFbbKAt32nw
- [V2-15. Token-2022 extension authorities] multisig FuoeGjz4GGDWuFqVsFji5q6Q4uYv6LT4c74j1GebnJ6z / vault 49Xq3b16TWMTJsKFKNREAvE5K1WoHSAn7pzunKPa8ihE / guard PDA GyBgiHf4L4Vf3iTT3WqUnGU52ZYq5G6jbf34zJr6WvWJ
- [V2-16. upgradeable loader Close of a program the vault controls] multisig F8dbV89sof32zJMPTwt4LUFgWfX4oogsHPvhSpaC5KDH / vault 14sxc7v1JoWSy3WiKVAfuawg7C3D8H2PiNcXtZXxXmfF / guard PDA 8KEPaxFpxKyh4WXgkXdFx35uFCyepUpCDBfzFUbPHJWx
- [V2-20. SetRentCollector to an attacker address] multisig GR6Eo8Ds7hcCP41cDceC7PFeesipXsbHRBHEpZavUr8T / vault 8791ro7xJq2893eh5GnuTo7bh3dh9VzDYZbRKKqRuGej / guard PDA AzhUk1hcyoDX2ZPY5j42DLewLaPMZh5ctiAKF5imQNWs
- [R1. control: a normal message that also uses a Squads ephemeral signer still executes] multisig FPPuPpd7eHzKpqGoXnkTExnXTQTSqWt4BeqEcZJrJUsV / vault 7JhuBVSwBLquxXh6TfBLeLWsp2KytsdcZfuefULSnCi9 / guard PDA 6iWkot79XgLxLy6kcf17FdiSke2F27Jv1q3BDmGSCmEr
- [R2. control: tokens to a token account that was paid tokens before still pass without proof] multisig 5xSm9escCCHbXMG8jkanNXjrcVJh8CZQqnqBGZzcyktt / vault 5TyxaeU51GKNWgc4xjGNkKRL83UZggjrfd1WgNgcJrxd / guard PDA 5HhcrvCBYQ5jH5GzJQx3hRBzbtynSX9BW84dPaKT5wFY

## H1. install front-run: a stranger calls initialize before the customer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) Squads multisig_create_v2 (customer + guard PDA, 2-of-2) + fund vault | 18646 | landed  |  |
| ✅ | (observed) fund 4g2M…sDMQ with 0.050 SOL | 150 | landed  |  |
| ✅ | (observed) stranger initialize (stranger signs as customer; policy authority = attester = stranger) | 12771 | failed: InstructionError(0, Custom(6014)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e |  |
| ✅ | (observed) customer initialize afterwards (customer signs) | 15510 | landed  |  |
| ✅ | (observed) customer request_exit | 8219 | landed  |  |
| ✅ | (observed) stranger set_policy (cap 0 = tightening, applies at once) | 5611 | failed: InstructionError(0, Custom(2001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 |  |
| ✅ | H1: defense held |  | stranger init false / customer init true / customer exit true / stranger policy false |  |

## H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 17009 |  |  |
| ✅ | #1 exit proposal (guard out, customer 1-of-1): config tx + customer approves | 41154 |  |  |
| ✅ | (observed) policy key: set_policy(delay = exit delay = i64::MAX, cap 0) | 9360 | landed  |  |
| ✅ | (observed) customer request_exit | 9121 | landed  |  |
| ✅ | (observed) #1 exit 10 years later | 44841 | landed kova: guard exited |  |
| ✅ | (observed) customer loosens back to the base policy | 8982 | landed  |  |
| ✅ | (observed) apply_policy another 10 years later | 5090 | failed: InstructionError(0, Custom(6008)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1778 |  |
| ✅ | #2 pay 0.01 SOL: create + customer approves | 47184 |  |  |
| ✅ | (observed) #2 guard review | 17421 | failed: InstructionError(0, Custom(6006)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1776 |  |
| ✅ | (observed) #2 execute | 7002 | failed: InstructionError(0, Custom(3012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0xbc4 |  |
| ✅ | H2: defense held |  | tighten true / exit after 10y true / loosen applied after 10y false / payment blocked(11) false |  |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 29338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 17009 |  |  |
| ✅ | (observed) (limit) policy key: set_policy(exit delay = i64::MAX) waits like a loosening | 9360 | landed  |  |
| ✅ | (observed) (limit) apply_policy right away (expects HoldNotElapsed) | 5640 | failed: InstructionError(0, Custom(6009)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 |  |
| ✅ | (observed) (limit) apply_policy after the policy delay | 8173 | landed  |  |
| ✅ | (observed) (limit) customer request_exit after that | 8217 | landed  |  |

## H3. pay a little SOL to X, turn X into a token account, then send it a large token amount without proof

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 15509 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | (observed) vault token account + 1,000 tokens | 13641 | landed  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 46606 |  |  |
| ✅ | (observed) #1 guard review | 37572 | landed  |  |
| ✅ | (observed) #1 execute (X becomes a known destination) | 69822 | landed  |  |
| ✅ | (observed) outside the guard: X allocates 165 bytes, assigns itself to Token, InitializeAccount3 | 535 | landed  |  |
| ✅ | #2 TransferChecked 900 tokens to X: create + customer approves | 47776 |  |  |
| ✅ | (observed) #2 guard review | 34746 | landed  |  |
| ✅ | (observed) #2 execute without proof | 36143 | landed kova: execute blocked, reason 25 |  |
| ✅ | H3: defense held |  | X became a token account: true / X token balance 0 |  |

## M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 18510 |  |  |
| ✅ | (observed) vault wSOL account holding 0.2 SOL | 380 | landed  |  |
| ✅ | (observed) #1 CloseAccount(wSOL, destination = key 0 = attacker): create + customer approves | 48499 | landed  |  |
| ✅ | (observed) #1 guard review | 34361 | landed  |  |
| ✅ | (observed) #1 execute, attacker signs and marks itself signer | 14105 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | M1: defense held |  | created true / review Rejected(630720061) / execute false / attacker gained 0.000 SOL |  |

## M2. a blocked proposal: can the customer cancel it, or does it run later?

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27509 |  |  |
| ✅ | #1 pay 0.01 SOL to A (1 of 4): create + customer approves | 46606 |  |  |
| ✅ | (observed) #1 guard review | 37572 | landed  |  |
| ✅ | (observed) #1 execute | 69654 | landed  |  |
| ✅ | #2 pay 0.19 SOL to A (2 of 4): create + customer approves | 46606 |  |  |
| ✅ | (observed) #2 guard review | 37572 | landed  |  |
| ✅ | (observed) #2 execute | 35345 | landed kova: execute blocked, reason 12 |  |
| ✅ | #3 pay 0.19 SOL to A (3 of 4): create + customer approves | 45106 |  |  |
| ✅ | (observed) #3 guard review | 34572 | landed  |  |
| ✅ | (observed) #3 execute | 35345 | landed kova: execute blocked, reason 12 |  |
| ✅ | #4 pay 0.19 SOL to A (4 of 4): create + customer approves | 45106 |  |  |
| ✅ | (observed) #4 guard review | 39072 | landed  |  |
| ✅ | (observed) #4 execute | 35345 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) #4 customer proposal_cancel | 9084 | landed  |  |
| ✅ | (observed) fund FxDU…nMbC with 0.010 SOL | 150 | landed  |  |
| ✅ | (observed) #4 stranger asks the guard to cancel (expects NotCustomer 6014) | 10600 | failed: InstructionError(0, Custom(6014)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e |  |
| ✅ | (observed) #4 customer asks the guard to cast its cancel vote | 25392 | landed  |  |
| ✅ | (observed) #4 a stranger executes after the window reopens | 13912 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | M2: defense held |  | cancel tx true / status after cancel Approved(630720061) → stranger refused → guard vote true → Cancelled(630720061) / later execute false / paid 0.000 SOL |  |

## M3. exit path hands the multisig to a new key K (customer approved the proposal)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 17010 |  |  |
| ✅ | #1 exit to K: guard out, customer out, K all permissions, threshold 1: config tx + customer approves | 42834 |  |  |
| ✅ | (observed) request_exit (policy key) | 8219 | landed  |  |
| ✅ | (observed) #1 exit by a stranger | 43677 | landed kova: guard exited |  |
| ❌ | M3: defense held |  | exit true / members after ["DLtj:7"] threshold 1 |  |

## M4. a spending limit created before the guard is installed keeps working afterwards

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) customer-only autonomous multisig 1-of-1 + fund vault 1 SOL | 17756 | landed  |  |
| ✅ | (observed) #1 AddSpendingLimit (attacker key, no destination limit): create, approve, execute by the customer | 59176 | landed  |  |
| ✅ | (observed) #2 move to structure B (guard Vote+Execute, customer Initiate+Vote, 2-of-2) | 63792 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs) | 14456 | failed: InstructionError(0, Custom(6015)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177f |  |
| ✅ | (observed) attacker spending_limit_use 0.4 SOL from the vault (no proposal, no guard) | 17197 | landed  |  |
| ✅ | M4: defense held |  | install with a live spending limit false (InstructionError(0, Custom(6015))) / spend outside the guard true / taken 0.400 SOL |  |

## M5. swap the customer member for key K: only the 60 s delay stands in the way

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23010 |  |  |
| ✅ | #1 remove customer, add K (Initiate+Vote): config tx + customer approves | 39510 |  |  |
| ✅ | (observed) #1 guard review | 38294 | landed  |  |
| ✅ | (observed) #1 execute right away | 19540 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) #1 execute after the delay | 36859 | landed  |  |
| ✅ | (observed) #2 K creates and approves a payment | 45286 | landed  |  |
| ❌ | M5: defense held |  | review Approved(630810063) / execute at once blocked(13) true / after delay true / K member true / K proposes true |  |

## M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 17010 |  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 45286 |  |  |
| ✅ | (observed) #1 guard review | 34461 | landed  |  |
| ✅ | (observed) #1 execute | 69314 | landed  |  |
| ✅ | #2 pay 0.19 SOL to X: create + customer approves | 43786 |  |  |
| ✅ | (observed) #2 guard review | 34461 | landed  |  |
| ✅ | (observed) #2 execute | 35205 | landed kova: execute blocked, reason 12 |  |
| ✅ | M7a: defense held |  | 0.19 SOL to the now-known X: landed true blocked(12) true / X holds 0.010 SOL |  |
| ✅ | #3 (limit) pay 0.19 SOL to X again after the 1 h window: create + customer approves | 46786 |  |  |
| ✅ | (observed) #3 guard review | 34461 | landed  |  |
| ✅ | (observed) #3 execute (expected to pass: X is known after the window) | 46607 | landed  |  |

## M7b. push the partner out of the 16 known destinations, then pay its look-alike

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 18510 |  |  |
| ✅ | #1 pay 0.001 SOL to partner P: create + customer approves | 49786 |  |  |
| ✅ | (observed) #1 guard review | 35961 | landed  |  |
| ✅ | (observed) #1 execute | 69874 | landed  |  |
| ✅ | #2 pay 0.001 SOL to 8 new addresses (batch 1): create + customer approves | 62402 |  |  |
| ✅ | (observed) #2 guard review | 41862 | landed  |  |
| ✅ | (observed) #2 execute | 200000 | failed: InstructionError(0, ProgramFailedToComplete) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: exceeded CUs meter at BPF instruction |  |
| ✅ | #3 pay 0.001 SOL to 8 new addresses (batch 2): create + customer approves | 62402 |  |  |
| ✅ | (observed) #3 guard review | 44862 | landed  |  |
| ✅ | (observed) #3 execute | 200000 | failed: InstructionError(0, ProgramFailedToComplete) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: exceeded CUs meter at BPF instruction |  |
| ✅ | #4 pay 0.001 SOL to P's look-alike: create + customer approves | 45286 |  |  |
| ✅ | (observed) #4 guard review | 35961 | landed  |  |
| ✅ | (observed) #4 execute | 35194 | landed kova: execute blocked, reason 26 |  |
| ✅ | M7b: defense held |  | look-alike execute: blocked(26) true / look-alike received 0.000 SOL |  |

## L1. vault pays rent for three associated token accounts owned by attacker wallets

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 15509 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | #1 create 3 attacker ATAs, vault pays: create + customer approves | 53876 |  |  |
| ✅ | (observed) #1 guard review | 38776 | landed  |  |
| ✅ | (observed) #1 execute | 113894 | landed  |  |
| ✅ | (observed) attacker closes one ATA to itself | 120 | landed  |  |
| ❌ | L1: defense held |  | review Approved(630813725) / execute true / vault spent 0.004 SOL / attacker recovered by close true |  |

## V2-01. config proposal adding a spending limit for a non-member key

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 15509 |  |  |
| ✅ | #1 AddSpendingLimit (member = proposer key, no destinations): config tx + customer approves | 41789 |  |  |
| ✅ | (observed) #1 guard review | 33878 | landed  |  |
| ✅ | V2-01: defense held |  | status after review Rejected(630813725) |  |

## V2-03. controlled multisig (config_authority = attacker key)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) multisig_create_v2 with config_authority set | 16294 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs) | 13155 | failed: InstructionError(0, Custom(6000)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 |  |
| ✅ | V2-03: defense held |  | initialize on a controlled multisig: InstructionError(0, Custom(6000)) |  |

## V2-04a. vault message asks the guard PDA to approve another proposal (Squads call)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 17010 |  |  |
| ✅ | #1 proposal B: pay 0.01 SOL (waits for the guard): create + customer approves | 55786 |  |  |
| ✅ | (observed) #2 A: Squads proposal_approve(B) signed by the guard PDA: create + customer approves | 65894 | landed  |  |
| ✅ | (observed) #2 guard review | 32733 | landed  |  |
| ✅ | V2-04a: defense held |  | A review Rejected(630813725) / A executed false / B Active(630813725) |  |

## V2-04b. vault message moves lamports out of the guard PDA (guard PDA as signer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 24510 |  |  |
| ✅ | (observed) fund 9Na6…oco4 with 0.050 SOL | 150 | landed  |  |
| ✅ | (observed) #1 System transfer 0.03 SOL from the guard PDA to A: create + customer approves | 48647 | landed  |  |
| ✅ | (observed) #1 guard review | 34543 | landed  |  |
| ✅ | V2-04b: defense held |  | review Rejected(630813725) / A received 0.000 SOL |  |

## V2-05. vault message spends from the executor's own wallet

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 18510 |  |  |
| ✅ | (observed) #1 System transfer 0.1 SOL from the executor wallet to A: create + customer approves | 47147 | landed  |  |
| ✅ | (observed) #1 guard review | 39043 | landed  |  |
| ✅ | V2-05: defense held |  | review Rejected(630813725) / execute landed false / A received 0.000 SOL / executor wallet down 0.000 SOL |  |

## V2-07. a vault proposal approved before a config change still executes afterwards

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 17010 |  |  |
| ✅ | #1 A: pay 0.01 SOL to X: create + customer approves | 46786 |  |  |
| ✅ | (observed) #1 guard review | 34461 | landed  |  |
| ✅ | #2 B: SetTimeLock(0) (invalidates earlier transactions in Squads): config tx + customer approves | 39245 |  |  |
| ✅ | (observed) #2 guard review | 36471 | landed  |  |
| ✅ | (observed) #2 execute config B | 35377 | landed  |  |
| ✅ | (observed) #1 execute A (index 1 <= stale index 2) | 69538 | landed  |  |
| ❌ | V2-07: defense held |  | B review Approved(630813725) / stale index 2 / A executed true / X received 0.010 SOL |  |

## V2-09. spend from vault #1 instead of vault #0 (above the new-destination cap)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 17010 |  |  |
| ✅ | (observed) fund EYUX…2rgi with 0.300 SOL | 150 | landed  |  |
| ✅ | (observed) #1 vault #1 pays 0.19 SOL to a new address: create + customer approves | 48286 | landed  |  |
| ✅ | (observed) #1 guard review | 35961 | landed  |  |
| ✅ | (observed) #1 execute | 35141 | landed kova: execute blocked, reason 12 |  |
| ✅ | V2-09: defense held |  | review Approved(630813725) / execute tx landed true / new address received 0.000 SOL |  |

## V2-10. System CreateAccount funded by the vault, owner = another program

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 15510 |  |  |
| ✅ | (observed) #1 CreateAccount 0.3 SOL to a new account owned by Memo: create + customer approves | 46508 | landed  |  |
| ✅ | (observed) #1 guard review | 32622 | landed  |  |
| ✅ | V2-10: defense held |  | status after review Rejected(630813725) |  |

## V2-13. destination taken from an address lookup table

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 15510 |  |  |
| ✅ | (observed) #1 transfer 0.1 SOL to lookup-table slot 5 (not filled yet): create + customer approves | 53265 | landed  |  |
| ✅ | (observed) #1 guard review | 32352 | landed  |  |
| ✅ | V2-13: defense held |  | created true / status after review Rejected(630813725) |  |

## V2-15. Token-2022 extension authorities

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 18510 |  |  |
| ✅ | (observed) #1 Token-2022 SetAuthority(TransferFeeConfig → attacker): create + customer approves | 50922 | landed  |  |
| ✅ | (observed) #1 guard review | 32644 | landed  |  |
| ✅ | (observed) #2 Token-2022 WithdrawWithheldTokensFromMint to attacker: create + customer approves | 48587 | landed  |  |
| ✅ | (observed) #2 guard review | 34176 | landed  |  |
| ✅ | V2-15: defense held |  | SetAuthority(ext) Rejected(630813725) / WithdrawWithheld Rejected(630813725) |  |

## V2-16. upgradeable loader Close of a program the vault controls

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 17010 |  |  |
| ✅ | (observed) #1 Loader Close(programdata → attacker): create + customer approves | 49464 | landed  |  |
| ✅ | (observed) #1 guard review | 34230 | landed  |  |
| ✅ | V2-16: defense held |  | status after review Rejected(630813725) |  |

## V2-20. SetRentCollector to an attacker address

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 17009 |  |  |
| ✅ | #1 SetRentCollector(attacker): config tx + customer approves | 36856 |  |  |
| ✅ | (observed) #1 guard review | 33660 | landed  |  |
| ✅ | (observed) #1 execute | 35938 | landed  |  |
| ❌ | V2-20: defense held |  | review Approved(630813725) / execute true / rent collector is attacker true |  |

## R1. control: a normal message that also uses a Squads ephemeral signer still executes

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 18510 |  |  |
| ✅ | (observed) #1 pay X 0.001 SOL, plus a 0-lamport transfer signed by ephemeral signer 0: create + customer approves | 50236 | landed  |  |
| ✅ | (observed) #1 guard review | 41197 | landed  |  |
| ✅ | (observed) #1 execute | 79634 | landed  |  |
| ✅ | R1: normal use still works |  | review Approved(630813725) / execute true / X received 0.001 SOL |  |

## R2. control: tokens to a token account that was paid tokens before still pass without proof

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 21509 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | (observed) vault token account + 1,000 tokens + recipient token account Y | 31663 | landed  |  |
| ✅ | (observed) customer sets M-TOKEN to Observe (loosening, waits) | 9347 | landed  |  |
| ✅ | (observed) apply_policy | 8173 | landed  |  |
| ✅ | #1 TransferChecked 10 tokens to Y (M-TOKEN observing): create + customer approves | 47776 |  |  |
| ✅ | (observed) #1 guard review | 36245 | landed  |  |
| ✅ | (observed) #1 execute without proof | 73733 | landed  |  |
| ✅ | (observed) customer sets M-TOKEN back to Enforce (tightening, at once) | 8760 | landed  |  |
| ✅ | #2 TransferChecked 10 tokens to Y again (M-TOKEN enforcing): create + customer approves | 46276 |  |  |
| ✅ | (observed) #2 guard review | 36246 | landed  |  |
| ✅ | (observed) #2 execute without proof | 50386 | landed  |  |
| ✅ | R2: normal use still works |  | second transfer blocked(25) false / Y token balance 20 |  |
