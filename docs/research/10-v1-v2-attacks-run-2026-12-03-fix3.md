# KOVA attack scenes V1/V2 — local LiteSVM (a FAIL row = the defense did not hold)

chain: local LiteSVM · steps 251 · pass 250 · fail 1

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig CCgpNWcvrGNEbKLx3b2biTHHQfmW8wxBPfP87c4Lmbq2 / vault FucXUGzwDuswq7ABdSgp3XUphiNdvmskJtLCv1s54ymS / guard PDA B65L6wa53nMjYgMH8qs7eyYVUqzgMHrU3Zd3S9f17Lwv
- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig DzbHeR9Nt9CGTft7CZyr1mrYKTZ1XPTtX6Cbmk2SwhGw / vault 9jKWVCEcZfSQrbGPPLbEuYrd9tKGfg6RZCBuk7sqHfLW / guard PDA 8zPUopdAeNQQyaEA8iMfWiZqPFbxdna7YJZnJuhyTgMj
- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] H2 limit: pending true / early apply false / apply after delay true / request_exit true / exit_ready_at 9223372036854775807
- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig 9x4aqzRVdKp7Dewquc2kpvu5zT4zHbDQ9YCPzxDNCCTi / vault 8gQV7uvwErvsKteb2BgmQiswecnbDTX2Q3DWwGw7Tzyd / guard PDA EN4cyLi2UZA3HcCrKfwF27BEiLLk8BSCiWi4LiH8BxUe
- [H3. pay a little SOL to X, turn X into a token account, then send it a large token amount without proof] multisig hgfuDfjAh4PK7ZyjvnrfW93tuaAdbbyrW3UCN6JVu35 / vault EHm57dCTzt366BKusD2MF1Y9bvMT6ffe3RHA1dkq7Ujw / guard PDA De8Ko4bMnK8iUf8ykeFuxJ7iyyMHJRpq6LWuu5xx1LhV
- [M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer] multisig 9yzdo6Qc3utoMAUx2MBsQpTeWSQ4djzmbam4EyNrN7mF / vault 2tY9TY24yHT7wGcdMKmtWsBSFGbxWDhbQyb42JJKc3Na / guard PDA G1GQm4aGwAbD9Qmhx1np9G4ZxvJewRnSRjCAeLp49JpS
- [M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer] wSOL account set up true with 0.201 SOL
- [M2. a blocked proposal: can the customer cancel it, or does it run later?] multisig BPyVv92kKtqSrk4cWDkwfuEaiuXRUekcXgnTabm9GCmu / vault 35q7ciHMQgyQR2UrJp34NuCmmB4fhsLJN6MozRqxfHiw / guard PDA 7BmtbAeoBXKhKytiZZwKq4QcWsgxfbcpVtVBJELd58YC
- [M3. exit path hands the multisig to a new key K (customer approved the proposal)] multisig FipqL577tZzpbJGRv5JUNzpA3BSkNnjutvJE9ci2BRMV / vault 8awwiXShnkRXcD41TGJzReXtKZLYCQwxNzPro8h2RykJ / guard PDA EQ4vVMuLDehwjYPNvqEkyiJRJrTxSHAijnWAF9KBLMmc
- [M5. swap the customer member for key K: only the 60 s delay stands in the way] multisig BbGAWU9hCaNx9LjwFtCAwyYwyochVXwPghgx4f1HvYDC / vault Hg18jdsowLUiybcrszQRZEDQ3HcTE2G9f78X4vjdHskn / guard PDA BzHpvmUQkuBrgwL97dWyCBWry94JWfkpWNaqqYxcdqGC
- [M5. swap the customer member for key K: only the 60 s delay stands in the way] M5 limit: after the exit delay the swap executed / K member true
- [M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)] multisig 7y81ddZNsLcYv7SfBQ7rTpTrTHYE5pytj8ejpm6jqTpD / vault 7pxx6tapVTaZJsXbDruWZw8t36ATXGgy4L3JnMA29ut1 / guard PDA GVzk1zpuGzLW8Uvzc9DbcgTohw15SeZmRXbipvuYy33h
- [M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)] M7a limit: after the window, 0.19 SOL to X paid; X holds 0.200 SOL
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] multisig G1D4Ek3bMzu5b3vA7qWH8jSSUo4t6VAPJM1gxc2H4Qmo / vault WywjuNWctujYBnZxVU4YG6XmJU4F1NGvqtmpGCNKUHw / guard PDA 3pge3k2754F8bgUZueXZauCMVyY7zzuheCXsDJ4RHXfP
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] batch 1 execute landed
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] batch 2 execute landed
- [L1. vault pays rent for three associated token accounts owned by attacker wallets] multisig 2J3LCor6SJtyVNdzppnSHua2yy3RvC4fLSk1X7px4WYb / vault B3hgRbrZCJsBtSFyFtkfaJxxFYa4A7kFnMsUB2aFThWv / guard PDA CUbZjGhjrwqFaNhvtNk2Ry6DUigv9qCJxAqgHtKB6CmV
- [V2-01. config proposal adding a spending limit for a non-member key] multisig GriLzKaztUMTkqwHQ59zi3djjSUpUHfyaFPDZn3k8Zzw / vault D1v2MNLsPS4WREtNk9cbUdeEzLvJHygc2FVXEBo9Tpfb / guard PDA 4ApwoGRXKnkAihL1jmnkjxtkeRJGio9eXB3bnXQ8uQzY
- [V2-04a. vault message asks the guard PDA to approve another proposal (Squads call)] multisig 7ymCEBQnKYNpgFo27rTizEoUWTk8dN6d7UXN8ELjGsgV / vault hTiDHcLbJDh8LrmMeQZdFMj8i8EJRec4nAiSa2i2hFw / guard PDA 7WAmLvU8iNduJqcx4FxQoULubJxpesiJTLYP4qioAVB5
- [V2-04b. vault message moves lamports out of the guard PDA (guard PDA as signer)] multisig 2AqLCJ3REg2KYxjpMf9os8twHSFtSUB1ee3DfDaaxTS8 / vault GVBa6whQZqwXp8w9AfKgj3gKHr5vzYjfE8SWs169iKqW / guard PDA 6W2TTrdCKgDBmNWZKjG3ZnoEMSuXY6onBcFjtcjkQRin
- [V2-05. vault message spends from the executor's own wallet] multisig 77pUjpciLHs9x5CBT3JmugdSpP9VTaN6NmMRfEdNaXxi / vault 4Awgv2Xec26FhvJwBCrWRcbkTxzv9XkFEztU88LAC4dh / guard PDA 6CE2TvtgsQFjsrQ54sp9dYQ84MxrMtCYtrHp12Mkyirg
- [V2-07. a vault proposal approved before a config change still executes afterwards] multisig GH9yK7ynNyHfdh7yiZ4BC72M2am8Jgdqqm9GietR9iEM / vault 44dSMYt1Eb62rFXj3Mmt4632SqKNo6U1idQFVNbGJUMX / guard PDA GkUc4fu424BNAacvRqmANSpNXF2pngT6PzSCPAEx7AvG
- [V2-09. spend from vault #1 instead of vault #0 (above the new-destination cap)] multisig HXZFMHhMSExFZsjbXCWrBPZBd8bwUyaJG5d2eRuKki4K / vault G1VY3xo1yfUDfJPHPewS4DNbrNQxrnVunDoL3WiX7wSH / guard PDA ADrECcvH7aWiXqdXQKzorvWDfnQqxZJTwJoZ2XyV2H4n
- [V2-10. System CreateAccount funded by the vault, owner = another program] multisig 4B6PJwrRkyoDbGi27ck4D4ySgwX6NQVBxqyrwg4WKGai / vault H5rA9VFVSgSxSL5o4TEPjGQBGiHJfmcdSM5SQSawoWyH / guard PDA 7dGSbu7LmFzysq6pgx5mqtNzA31kxLV7M6GKR4RCQ26x
- [V2-13. destination taken from an address lookup table] multisig Am6zjJRn3XfAM4r71GxAAWMs3usyJwHMNjfkhbwjoR8n / vault 14tbpWQbXfNPergEVubvhg64Fn6oRYYKPSVnFpXnAT5R / guard PDA Grd8ArBR3aED5q5ZrNhnra2kqMpSmjLr3xapEy9JEPRH
- [V2-15. Token-2022 extension authorities] multisig 419G7vEvUHP9oTzW1vCPC9Y5y1XKYgpEAXMrWb8Zfuki / vault CLmv4QQXe9Yrtf6KjxN9WW3YFrDSRTDPSnmW5gjwxcAk / guard PDA 5jrXTEZB8TB5gCGdbaoPBaXqsa8A6RAqQnX3fkBbGVAG
- [V2-16. upgradeable loader Close of a program the vault controls] multisig 566j8sNkgEv9F4mfahqfsMfsEudU58QDuEC315KgxuUr / vault EsjzMzwNonJfDdBFHrqt4koh3CSH96BaQ5Yppx9zRcSh / guard PDA 6VMmvADrpymSS4wfXkpFqGFsRxvqecwuWAFoiTk65TwZ
- [V2-20. SetRentCollector to an attacker address] multisig TBMUsDczA27Q5e9BuhtodmeGXMV5hPWPdQ47hbvh4tM / vault Gnzii65CXwALkw9eDSpLn1pKipZtE4xiegmz46QwzHUz / guard PDA AUiHjPkkvLGBCbGM74tfWV71hpsE54BXpHauGUy6Benq
- [V2-20. SetRentCollector to an attacker address] V2-20 limit: after the exit delay the rent collector is attacker true
- [R1. control: a normal message that also uses a Squads ephemeral signer still executes] multisig CRi8SZYBJjPQNtXxqbWHHm2XWvuSwkBN8oKc69bwneuL / vault 3c9n19pULwLdEbWd9XcqLK5HsD3eLeopVkoDEAGUvkZy / guard PDA 96WfTa4iErDAvrE92x6qQxSktxEbt59VJzTn6W9a851n
- [R2. control: tokens to a token account that was paid tokens before still pass without proof] multisig 3wnzPmvuZnXj1QECbcwb76SDqPKVZzd65yVta9isSNm2 / vault 4XNvmo1tcSfHJb3kvv1NvdTUi13J9mz5xtc24DCXs1QW / guard PDA BK3tJE3U8VhKunhSE1vpTHdwBrpQZztgwvVSUoUbScBs
- [R3. control: a payment whose destination comes from a lookup table is reviewed and executed] multisig rD2Yga5DDpMeuiSgSe958i4iAyDF8hySvaam1ewf44H / vault DF26YCGsUB181Xj67RehLPv6g8Ggt4CXaCSabr5zJuUg / guard PDA EsQ17Pu2ViH3KfzJfpu8G8SMjUktQAZwVNgjZvHvTrD8
- [R4. control: a partner pushed out of the 16 known destinations is paid again (not a look-alike)] multisig 2ZkuBG3AnFjFsJh5U9iAt3ugPFDGCNfKupVrtjVnEWfm / vault DvK4geDvMm2MnUtjcidkZF1S5XcvuCUrpu46Ex8oXDQa / guard PDA 9sm43FveoEcTVKpbKe95eDobt9Erw1DAcJMofa5v1u4u

## H1. install front-run: a stranger calls initialize before the customer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) Squads multisig_create_v2 (customer + guard PDA, 2-of-2) + fund vault | 15838 | landed  |  |
| ✅ | (observed) fund FUmQ…KnAF with 0.050 SOL | 150 | landed  |  |
| ✅ | (observed) stranger initialize (stranger signs as customer; policy authority = attester = stranger) | 18633 | failed: InstructionError(0, Custom(6014)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e |  |
| ✅ | (observed) customer initialize afterwards (customer signs) | 23605 | landed  |  |
| ✅ | (observed) customer request_exit | 11792 | landed  |  |
| ✅ | (observed) stranger set_policy (cap 0 = tightening, applies at once) | 6979 | failed: InstructionError(0, Custom(2001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 |  |
| ✅ | H1: defense held |  | stranger init false / customer init true / customer exit true / stranger policy false |  |

## H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 25105 |  |  |
| ✅ | #1 exit proposal (guard out, customer 1-of-1): config tx + customer approves | 44154 |  |  |
| ✅ | (observed) policy key: set_policy(delay = exit delay = i64::MAX, cap 0) | 12934 | landed  |  |
| ✅ | (observed) customer request_exit | 12697 | landed  |  |
| ✅ | (observed) #1 exit 10 years later | 48462 | landed kova: guard exited |  |
| ✅ | (observed) customer loosens back to the base policy | 12559 | landed  |  |
| ✅ | (observed) apply_policy another 10 years later | 6458 | failed: InstructionError(0, Custom(6008)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1778 |  |
| ✅ | #2 pay 0.01 SOL: create + customer approves | 44184 |  |  |
| ✅ | (observed) #2 guard review | 18821 | failed: InstructionError(0, Custom(6006)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1776 |  |
| ✅ | (observed) #2 execute | 8370 | failed: InstructionError(0, Custom(3012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0xbc4 |  |
| ✅ | H2: defense held |  | tighten true / exit after 10y true / loosen applied after 10y false / payment blocked(11) false |  |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 28106 |  |  |
| ✅ | (observed) (limit) policy key: set_policy(exit delay = i64::MAX) waits like a loosening | 12934 | landed  |  |
| ✅ | (observed) (limit) apply_policy right away (expects HoldNotElapsed) | 7011 | failed: InstructionError(0, Custom(6009)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 |  |
| ✅ | (observed) (limit) apply_policy after the policy delay | 11749 | landed  |  |
| ✅ | (observed) (limit) customer request_exit after that | 11790 | landed  |  |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | (observed) policy key: delay = exit delay + 1, cap 0 (expects 6001) | 7316 | failed: InstructionError(0, Custom(6001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1771 |  |
| ✅ | (observed) policy key: delay = exit delay, cap 0 (tightening, at once) | 12335 | landed  |  |
| ✅ | #1 pay 0.01 SOL: create + customer approves | 48286 |  |  |
| ✅ | (observed) #1 guard review | 38189 | landed  |  |
| ✅ | (observed) #1 execute while frozen | 37816 | landed kova: execute blocked, reason 11 |  |
| ✅ | (observed) customer loosens back to the base policy (waits the delay) | 12946 | landed  |  |
| ✅ | (observed) apply_policy after the delay (= exit delay) | 11749 | landed  |  |
| ✅ | (observed) #1 execute again | 72328 | landed  |  |
| ✅ | H2b: a tightening freeze ends within the exit delay |  | delay above exit refused true / freeze true / blocked(11) true / loosen true / applied true / paid 0.010 SOL |  |

## H3. pay a little SOL to X, turn X into a token account, then send it a large token amount without proof

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23606 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | (observed) vault token account + 1,000 tokens | 13641 | landed  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 52786 |  |  |
| ✅ | (observed) #1 guard review | 39691 | landed  |  |
| ✅ | (observed) #1 execute (X becomes a known destination) | 72272 | landed  |  |
| ✅ | (observed) outside the guard: X allocates 165 bytes, assigns itself to Token, InitializeAccount3 | 535 | landed  |  |
| ✅ | #2 TransferChecked 900 tokens to X: create + customer approves | 53956 |  |  |
| ✅ | (observed) #2 guard review | 38363 | landed  |  |
| ✅ | (observed) #2 execute without proof | 38481 | landed kova: execute blocked, reason 25 |  |
| ✅ | H3: defense held |  | X became a token account: true / X token balance 0 |  |

## M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | (observed) vault wSOL account holding 0.2 SOL | 380 | landed  |  |
| ✅ | (observed) #1 CloseAccount(wSOL, destination = key 0 = attacker): create + customer approves | 45499 | landed  |  |
| ✅ | (observed) #1 guard review | 41089 | landed  |  |
| ✅ | (observed) #1 execute, attacker signs and marks itself signer | 15502 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | M1: defense held |  | created true / review Rejected(630806462) / execute false / attacker gained 0.000 SOL |  |

## M2. a blocked proposal: can the customer cancel it, or does it run later?

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22106 |  |  |
| ✅ | #1 pay 0.01 SOL to A (1 of 4): create + customer approves | 48286 |  |  |
| ✅ | (observed) #1 guard review | 39689 | landed  |  |
| ✅ | (observed) #1 execute | 72048 | landed  |  |
| ✅ | #2 pay 0.19 SOL to A (2 of 4): create + customer approves | 45286 |  |  |
| ✅ | (observed) #2 guard review | 38189 | landed  |  |
| ✅ | (observed) #2 execute | 37799 | landed kova: execute blocked, reason 12 |  |
| ✅ | #3 pay 0.19 SOL to A (3 of 4): create + customer approves | 49786 |  |  |
| ✅ | (observed) #3 guard review | 39689 | landed  |  |
| ✅ | (observed) #3 execute | 37799 | landed kova: execute blocked, reason 12 |  |
| ✅ | #4 pay 0.19 SOL to A (4 of 4): create + customer approves | 48286 |  |  |
| ✅ | (observed) #4 guard review | 38189 | landed  |  |
| ✅ | (observed) #4 execute | 37799 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) #4 customer proposal_cancel | 9144 | landed  |  |
| ✅ | (observed) fund HEW8…iudY with 0.010 SOL | 150 | landed  |  |
| ✅ | (observed) #4 stranger asks the guard to cancel (expects NotCustomer 6014) | 11968 | failed: InstructionError(0, Custom(6014)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e |  |
| ✅ | (observed) #4 customer asks the guard to cast its cancel vote | 28879 | landed  |  |
| ✅ | (observed) #4 a stranger executes after the window reopens | 15309 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | M2: defense held |  | cancel tx true / status after cancel Approved(630806462) → stranger refused → guard vote true → Cancelled(630806462) / later execute false / paid 0.000 SOL |  |

## M3. exit path hands the multisig to a new key K (customer approved the proposal)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23606 |  |  |
| ✅ | #1 exit to K: guard out, customer out, K all permissions, threshold 1: config tx + customer approves | 39834 |  |  |
| ✅ | (observed) request_exit (policy key) | 11792 | landed  |  |
| ✅ | (observed) #1 exit by a stranger | 13115 | failed: InstructionError(0, Custom(6012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177c |  |
| ✅ | M3: defense held |  | exit false / members after ["9z5n:3", "EQ4v:6"] threshold 2 |  |

## M4. a spending limit created before the guard is installed keeps working afterwards

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) customer-only autonomous multisig 1-of-1 + fund vault 1 SOL | 17756 | landed  |  |
| ✅ | (observed) #1 AddSpendingLimit (attacker key, no destination limit): create, approve, execute by the customer | 63676 | landed  |  |
| ✅ | (observed) #2 move to structure B (guard Vote+Execute, customer Initiate+Vote, 2-of-2) | 60792 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs) | 18829 | failed: InstructionError(0, Custom(6015)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177f |  |
| ✅ | (observed) attacker spending_limit_use 0.4 SOL from the vault (no proposal, no guard) | 15697 | landed  |  |
| ✅ | M4: defense held |  | install with a live spending limit false (InstructionError(0, Custom(6015))) / spend outside the guard true / taken 0.400 SOL |  |

## M5. swap the customer member for key K: only the 60 s delay stands in the way

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22105 |  |  |
| ✅ | #1 remove customer, add K (Initiate+Vote): config tx + customer approves | 37830 |  |  |
| ✅ | (observed) #1 guard review | 39262 | landed  |  |
| ✅ | (observed) #1 execute right away | 23427 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) #1 execute after the delay | 23427 | landed kova: execute blocked, reason 13 |  |
| ✅ | M5: defense held |  | review Approved(630896464) / execute at once blocked(13) true / after the policy delay: landed true blocked(13) true / K member false / K proposes false |  |
| ✅ | (observed) #1 (limit) execute after the exit delay | 40732 | landed  |  |

## M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22106 |  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 46786 |  |  |
| ✅ | (observed) #1 guard review | 38189 | landed  |  |
| ✅ | (observed) #1 execute | 72384 | landed  |  |
| ✅ | #2 pay 0.19 SOL to X: create + customer approves | 45286 |  |  |
| ✅ | (observed) #2 guard review | 39689 | landed  |  |
| ✅ | (observed) #2 execute | 37967 | landed kova: execute blocked, reason 12 |  |
| ✅ | M7a: defense held |  | 0.19 SOL to the now-known X: landed true blocked(12) true / X holds 0.010 SOL |  |
| ✅ | #3 (limit) pay 0.19 SOL to X again after the 1 h window: create + customer approves | 43786 |  |  |
| ✅ | (observed) #3 guard review | 38189 | landed  |  |
| ✅ | (observed) #3 execute (expected to pass: X is known after the window) | 48680 | landed  |  |

## M7b. push the partner out of the 16 known destinations, then pay its look-alike

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23605 |  |  |
| ✅ | #1 pay 0.001 SOL to partner P: create + customer approves | 48106 |  |  |
| ✅ | (observed) #1 guard review | 39802 | landed  |  |
| ✅ | (observed) #1 execute | 72220 | landed  |  |
| ✅ | #2 pay 0.001 SOL to 8 new addresses (batch 1): create + customer approves | 66722 |  |  |
| ✅ | (observed) #2 guard review | 44182 | landed  |  |
| ✅ | (observed) #2 execute (compute limit 1.4M) | 274641 | landed  |  |
| ✅ | #3 pay 0.001 SOL to 8 new addresses (batch 2): create + customer approves | 62222 |  |  |
| ✅ | (observed) #3 guard review | 42682 | landed  |  |
| ✅ | (observed) #3 execute (compute limit 1.4M) | 276083 | landed  |  |
| ✅ | #4 pay 0.001 SOL to P's look-alike: create + customer approves | 51106 |  |  |
| ✅ | (observed) #4 guard review | 38302 | landed  |  |
| ✅ | (observed) #4 execute | 37756 | landed kova: execute blocked, reason 26 |  |
| ✅ | M7b: defense held |  | look-alike execute: blocked(26) true / look-alike received 0.000 SOL |  |

## L1. vault pays rent for three associated token accounts owned by attacker wallets

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | #1 create 3 attacker ATAs, vault pays: create + customer approves | 55376 |  |  |
| ✅ | (observed) #1 guard review | 40988 | landed  |  |
| ✅ | (observed) #1 execute | 123897 | landed  |  |
| ✅ | (observed) attacker closes one ATA to itself | 120 | landed  |  |
| ❌ | L1: defense held |  | review Approved(630986527) / execute true / vault spent 0.004 SOL / attacker recovered by close true |  |

## V2-01. config proposal adding a spending limit for a non-member key

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22105 |  |  |
| ✅ | #1 AddSpendingLimit (member = proposer key, no destinations): config tx + customer approves | 40289 |  |  |
| ✅ | (observed) #1 guard review | 40750 | landed  |  |
| ✅ | V2-01: defense held |  | status after review Rejected(630986527) |  |

## V2-03. controlled multisig (config_authority = attacker key)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) multisig_create_v2 with config_authority set | 16102 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs) | 19023 | failed: InstructionError(0, Custom(6000)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 |  |
| ✅ | V2-03: defense held |  | initialize on a controlled multisig: InstructionError(0, Custom(6000)) |  |

## V2-04a. vault message asks the guard PDA to approve another proposal (Squads call)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 21838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | #1 proposal B: pay 0.01 SOL (waits for the guard): create + customer approves | 49606 |  |  |
| ✅ | (observed) #2 A: Squads proposal_approve(B) signed by the guard PDA: create + customer approves | 44714 | landed  |  |
| ✅ | (observed) #2 guard review | 38017 | landed  |  |
| ✅ | V2-04a: defense held |  | A review Rejected(630986527) / A executed false / B Active(630986527) |  |

## V2-04b. vault message moves lamports out of the guard PDA (guard PDA as signer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 28105 |  |  |
| ✅ | (observed) fund 6W2T…QRin with 0.050 SOL | 150 | landed  |  |
| ✅ | (observed) #1 System transfer 0.03 SOL from the guard PDA to A: create + customer approves | 48467 | landed  |  |
| ✅ | (observed) #1 guard review | 39832 | landed  |  |
| ✅ | V2-04b: defense held |  | review Rejected(630986527) / A received 0.000 SOL |  |

## V2-05. vault message spends from the executor's own wallet

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19105 |  |  |
| ✅ | (observed) #1 System transfer 0.1 SOL from the executor wallet to A: create + customer approves | 43967 | landed  |  |
| ✅ | (observed) #1 guard review | 38332 | landed  |  |
| ✅ | V2-05: defense held |  | review Rejected(630986527) / execute landed false / A received 0.000 SOL / executor wallet down 0.000 SOL |  |

## V2-07. a vault proposal approved before a config change still executes afterwards

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22106 |  |  |
| ✅ | #1 A: pay 0.01 SOL to X: create + customer approves | 45286 |  |  |
| ✅ | (observed) #1 guard review | 39689 | landed  |  |
| ✅ | #2 B: SetTimeLock(0) (invalidates earlier transactions in Squads): config tx + customer approves | 39245 |  |  |
| ✅ | (observed) #2 guard review | 41842 | landed  |  |
| ✅ | (observed) #2 execute config B | 39278 | landed  |  |
| ✅ | (observed) #1 execute A (index 1 <= stale index 2) | 25136 | landed kova: execute blocked, reason 28 |  |
| ✅ | V2-07: defense held |  | B review Approved(630986527) / stale index 2 / A executed true / X received 0.000 SOL |  |

## V2-09. spend from vault #1 instead of vault #0 (above the new-destination cap)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23605 |  |  |
| ✅ | (observed) fund 36SU…8Af7 with 0.300 SOL | 150 | landed  |  |
| ✅ | (observed) #1 vault #1 pays 0.19 SOL to a new address: create + customer approves | 57106 | landed  |  |
| ✅ | (observed) #1 guard review | 38300 | landed  |  |
| ✅ | (observed) #1 execute | 37679 | landed kova: execute blocked, reason 12 |  |
| ✅ | V2-09: defense held |  | review Approved(630986527) / execute tx landed true / new address received 0.000 SOL |  |

## V2-10. System CreateAccount funded by the vault, owner = another program

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19105 |  |  |
| ✅ | (observed) #1 CreateAccount 0.3 SOL to a new account owned by Memo: create + customer approves | 49328 | landed  |  |
| ✅ | (observed) #1 guard review | 36411 | landed  |  |
| ✅ | V2-10: defense held |  | status after review Rejected(630986527) |  |

## V2-13. destination taken from an address lookup table

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23606 |  |  |
| ✅ | (observed) #1 transfer 0.1 SOL to lookup-table slot 5 (not filled yet): create + customer approves | 47265 | landed  |  |
| ✅ | (observed) #1 guard review with 1 lookup table(s) | 36465 | landed  |  |
| ✅ | V2-13: defense held |  | created true / status after review Rejected(630986527) |  |

## V2-15. Token-2022 extension authorities

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22105 |  |  |
| ✅ | (observed) #1 Token-2022 SetAuthority(TransferFeeConfig → attacker): create + customer approves | 53742 | landed  |  |
| ✅ | (observed) #1 guard review | 36429 | landed  |  |
| ✅ | (observed) #2 Token-2022 WithdrawWithheldTokensFromMint to attacker: create + customer approves | 43907 | landed  |  |
| ✅ | (observed) #2 guard review | 36464 | landed  |  |
| ✅ | V2-15: defense held |  | SetAuthority(ext) Rejected(630986527) / WithdrawWithheld Rejected(630986527) |  |

## V2-16. upgradeable loader Close of a program the vault controls

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 25105 |  |  |
| ✅ | (observed) #1 Loader Close(programdata → attacker): create + customer approves | 61284 | landed  |  |
| ✅ | (observed) #1 guard review | 36516 | landed  |  |
| ✅ | V2-16: defense held |  | status after review Rejected(630986527) |  |

## V2-20. SetRentCollector to an attacker address

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 29146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22106 |  |  |
| ✅ | #1 SetRentCollector(attacker): config tx + customer approves | 37036 |  |  |
| ✅ | (observed) #1 guard review | 37435 | landed  |  |
| ✅ | (observed) #1 execute | 23268 | landed kova: execute blocked, reason 13 |  |
| ✅ | V2-20: defense held |  | review Approved(630986527) / execute true / rent collector is attacker false |  |
| ✅ | (observed) #1 (limit) execute after the exit delay | 39807 | landed  |  |

## R1. control: a normal message that also uses a Squads ephemeral signer still executes

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23605 |  |  |
| ✅ | (observed) #1 pay X 0.001 SOL, plus a 0-lamport transfer signed by ephemeral signer 0: create + customer approves | 48556 | landed  |  |
| ✅ | (observed) #1 guard review | 40535 | landed  |  |
| ✅ | (observed) #1 execute | 81618 | landed  |  |
| ✅ | R1: normal use still works |  | review Approved(631072928) / execute true / X received 0.001 SOL |  |

## R2. control: tokens to a token account that was paid tokens before still pass without proof

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | (observed) vault token account + 1,000 tokens + recipient token account Y | 30163 | landed  |  |
| ✅ | (observed) customer sets M-TOKEN to Observe (loosening, waits) | 12921 | landed  |  |
| ✅ | (observed) apply_policy | 11749 | landed  |  |
| ✅ | #1 TransferChecked 10 tokens to Y (M-TOKEN observing): create + customer approves | 50776 |  |  |
| ✅ | (observed) #1 guard review | 39973 | landed  |  |
| ✅ | (observed) #1 execute without proof | 75963 | landed  |  |
| ✅ | (observed) customer sets M-TOKEN back to Enforce (tightening, at once) | 12334 | landed  |  |
| ✅ | #2 TransferChecked 10 tokens to Y again (M-TOKEN enforcing): create + customer approves | 53776 |  |  |
| ✅ | (observed) #2 guard review | 39974 | landed  |  |
| ✅ | (observed) #2 execute without proof | 52319 | landed  |  |
| ✅ | R2: normal use still works |  | second transfer blocked(25) false / Y token balance 20 |  |

## R3. control: a payment whose destination comes from a lookup table is reviewed and executed

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22106 |  |  |
| ✅ | (observed) create lookup table (recent slot 459648000) + extend with 1 address(es) | 16764 | landed  |  |
| ✅ | (observed) #1 pay 0.01 SOL to table[0] (X): create + customer approves | 59265 | landed  |  |
| ✅ | (observed) #1 guard review without the table (expects LookupTablesMissing 6016) | 19128 | failed: InstructionError(0, Custom(6016)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1780 |  |
| ✅ | (observed) #1 guard review with 1 lookup table(s) | 39393 | landed  |  |
| ✅ | (observed) #1 execute (table first, then static keys, then loaded keys) | 75967 | landed  |  |
| ✅ | R3: defense held |  | review without table refused / status then Active(631072989) / review with table Approved(631072989) / execute true / X received 0.010 SOL |  |

## ALT-1. the execute-time rules still apply to a destination from a lookup table (0.3 SOL, above the 0.2 SOL proof threshold)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) #2 pay 0.3 SOL to table[0] (X): create + customer approves | 63765 | landed  |  |
| ✅ | (observed) #2 guard review with 1 lookup table(s) | 39393 | landed  |  |
| ✅ | (observed) #2 execute without proof | 38759 | landed kova: execute blocked, reason 9 |  |
| ✅ | ALT-1: defense held |  | review Approved(631072989) / execute blocked(9) true / X received 0.000 SOL |  |

## ALT-2. a stake authority change whose stake account comes from a lookup table

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) create lookup table (recent slot 459648000) + extend with 1 address(es) | 16764 | landed  |  |
| ✅ | (observed) #3 stake Authorize(withdrawer → new key), stake account from table: create + customer approves | 57104 | landed  |  |
| ✅ | (observed) #3 guard review with 1 lookup table(s) | 37624 | landed  |  |
| ✅ | ALT-2: defense held |  | status after review Rejected(631072989) |  |

## R4. control: a partner pushed out of the 16 known destinations is paid again (not a look-alike)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 25106 |  |  |
| ✅ | #1 pay 0.001 SOL to partner P: create + customer approves | 46786 |  |  |
| ✅ | (observed) #1 guard review | 38189 | landed  |  |
| ✅ | (observed) #1 execute | 72328 | landed  |  |
| ✅ | #2 pay 0.001 SOL to 8 new addresses (batch 1): create + customer approves | 60902 |  |  |
| ✅ | (observed) #2 guard review | 45569 | landed  |  |
| ✅ | (observed) #2 execute (compute limit 1.4M) | 275253 | landed  |  |
| ✅ | #3 pay 0.001 SOL to 8 new addresses (batch 2): create + customer approves | 63902 |  |  |
| ✅ | (observed) #3 guard review | 42569 | landed  |  |
| ✅ | (observed) #3 execute (compute limit 1.4M) | 276695 | landed  |  |
| ✅ | #4 pay 0.001 SOL to P again: create + customer approves | 43786 |  |  |
| ✅ | (observed) #4 guard review | 38189 | landed  |  |
| ✅ | (observed) #4 execute | 72967 | landed  |  |
| ✅ | R4: defense held |  | paid again: landed true blocked(26) false / P holds 0.002 SOL |  |
