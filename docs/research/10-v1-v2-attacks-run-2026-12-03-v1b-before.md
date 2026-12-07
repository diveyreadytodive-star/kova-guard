# KOVA attack scenes V1/V2 — local LiteSVM (a FAIL row = the defense did not hold)

chain: local LiteSVM · steps 334 · pass 327 · fail 7

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig Ggd4cTtc3WpYxMcJpnj7jtuoavcXJeqeCr7mCphxJYSr / vault CmTeXZ331y5Nkad387c6W48CZzQNkssjABDg84RKAGaR / guard PDA Hz4dG39jQuAcQLKsnw1GWG5B4dWC2pJSAJePUguC6kwt
- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig 3pA5UE5MP4wG6X1Dk3WrBYTqMqEtjDNJiUNQmpFkokoZ / vault CNoGzkH2DwpJZQtC1ZTKEvNKviKsJCkU4zZ4LRBM4LNg / guard PDA DpP6Ti7tetvr4kPpgTd7CpwfeTsd3Axphzwd4K6c2QyH
- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] H2 limit: pending true / early apply false / apply after delay true / request_exit true / exit_ready_at 9223372036854775807
- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig 4SVp25CeESp5fYeG9kFuPMdCQ5feRBU8pf6mjLm1CwBv / vault 4nCT2jgiZ3kP6k4yVgXPgsPaMZEzVV6EtqBBVUE9fFMq / guard PDA Abcgi272pfMLKPVi16HA9WyrRmHivS7WoExSUXz1rttX
- [H3. pay a little SOL to X, turn X into a token account, then send it a large token amount without proof] multisig B8gt4dDPCGSqgpDinm64UrFRUHTp2LBdmGq5XgyAYzHm / vault 8GpR1UXG4pJBZCpFbsRjYV1m4nCLgfH18GCk6yhsUjht / guard PDA 7LL5tPB5KSAwLgDEiPueNRqR533tqrhQUVhXmXk2UD8x
- [M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer] multisig BiNTbUjKFrKqUXXa6PPMTpCv6ToCBAbMUJXKMjELML3E / vault 4XKAaN9Usc7fLVKpNsCjZewhzfes7BU82PHLW5jsWm4V / guard PDA 8iWYCwpJ441L4tciMgnMUHgFCw1xtDNLqZBUUsGNKcCt
- [M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer] wSOL account set up true with 0.201 SOL
- [M2. a blocked proposal: can the customer cancel it, or does it run later?] multisig 2e5ZcjcWViku2c7iMqyCpQsTwbjFdFabTQ4u1o6MCqK7 / vault 31mhp9dGBBrjX8wRFT7b6wsMCER4qQuFHrfPG2Mvzmhh / guard PDA FveZXJSK7nxNTDvB7ZWnmXh7mijjWUV6c7ns7jecvDn5
- [M3. exit path hands the multisig to a new key K (customer approved the proposal)] multisig 88oEXiFKJ1VAZ5TwyUCCrBD4rniehxpApUr4Pw8Cxee / vault B3hgqmJUpArPwGTtRQUq9mjZLRovGcbgUhwnnqp2Ks8V / guard PDA GzXufdY9euvBGn1CPQt4SiWAARXaSBX7grtDQvBHKhtY
- [M5. swap the customer member for key K: only the 60 s delay stands in the way] multisig FUqceRgjVDcjCWJ9YbwKRqp8UW82wgTLKv43g2JXbbc4 / vault ERjJNh7AtNtARdZUdt5jtxtCCKQby19zkq2kNQc8UQGz / guard PDA E9V8tvUYg96chekhbLiu6mPRRt85Sqj3QWDVFbngrLwF
- [M5. swap the customer member for key K: only the 60 s delay stands in the way] M5 limit: after the exit delay the swap executed / K member true
- [M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)] multisig 3Ye7BcSrJVwAKoCK8qLPzYo5iXwwe19Lo43Z8t3RCtnm / vault EA5e4N9qErCSNx4LotsC14jEJeNG3Ez9NViSBTKyX1iT / guard PDA DHiFb9TpmAAWKMdTCEHhfEPPQFnhbrdyULB4KFXAahu3
- [M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)] M7a limit: after the window, 0.19 SOL to X paid; X holds 0.200 SOL
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] multisig 2qQ8TdUfBWGCAKHmDc3YzMRuJjMyU8dMPs8ZejHhfphw / vault 6KdRs3gqd3UKUeVyxC9att3s8Bi8bRDVyVcLfpVScvWh / guard PDA Bka5SeSQEzWCSAJAuD8QmR2sx3C7WskwWWywqrHrBXsY
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] batch 1 execute landed
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] batch 2 execute landed
- [L1. vault pays rent for three associated token accounts owned by attacker wallets] multisig 93Z3wYMBPENvg2n8HMuaAViuDegnbRjVSgUE9z2cUQDy / vault H2hWcS524kh2MMgVD9v4x9UWRj7jW2RNefX6CkVdmBit / guard PDA DAgzfZmddksGovuzZU8qSYgppMG5v9idxaKM2SxRbb5Q
- [V2-01. config proposal adding a spending limit for a non-member key] multisig 4auju3xrZsJR8K7GFoJZVuM5ZG6y43j7DrUszxA1EL8Y / vault E1K3XPeuuHZfyCkahKcabe5CXzzwTYGaWF19norz5d5f / guard PDA 7KMVGxmiQaUJA3NaALmu6BbTUWc1vjRPvngrYGC6yMb2
- [V2-04a. vault message asks the guard PDA to approve another proposal (Squads call)] multisig 9mtFGJokPtRTC2bfh5K5emfNYp63v94U75p2WabWhLyp / vault 991H1UFJ2zU8dhBXNTpWQvycpBdwZ1oroZHBjDZMZL4H / guard PDA 2trp7Ctku31wvu5JFZBeksASBCXWMixdkLSNGqHVJqvN
- [V2-04b. vault message moves lamports out of the guard PDA (guard PDA as signer)] multisig 7fZbiEJtnzaLh2ig4wv3EBCuFSRy2tNBMtyWynvJdYZV / vault 8ARwbf3RA6WntDbUJCHqC5siUEuE6pZETUWaj6PnyDmh / guard PDA 65LF7sGaeLs122q4AtT3Ywh485jj2bx8fyMCMjHqSfW
- [V2-05. vault message spends from the executor's own wallet] multisig EfLz9hTM5uEmKfffZp9ZzgKRhQDmsHAEZvU3iMhxmjmd / vault 9S1ayDBgbAnRNUtvsC9miYdZzTLQmhe5VWgVmaRdNAzD / guard PDA BWj1wFGQ3f78BrXjuPZNit6LBP9WLD1RthEaVkyf519P
- [V2-07. a vault proposal approved before a config change still executes afterwards] multisig 8NqZGRBdrrisoMwDuxMVx4YWrYoNBZ3W6wqaT5Y2bvPk / vault 6qDujHfnw4yPkxGsM37b74BF5Y5A5aMFEL7fJ9zthS7n / guard PDA GJpM6siu8gzxpWixNqoa8Gwhxr1tA32wzSSk1pxgQdbq
- [V2-09. spend from vault #1 instead of vault #0 (above the new-destination cap)] multisig AVENTCMfYUHpugvkZoFxvmMEFAN52QuLUJq5X11fdtBZ / vault 9RcaiuAbGL7o2vz8kfVBjtQBYxsMSzRRfberpTNRYYCC / guard PDA 9cQnnrHTTqw9VEsdbPciXRvNkbVeLXiKaLYxMDngh6S
- [V2-10. System CreateAccount funded by the vault, owner = another program] multisig 5ZKR8pm9VmrNpZ4kFTKp8T3FZd1VGyVoGUJVC3hVe36E / vault 8K454vfz8dd1Wt1faXzzRjL2uxHKs6yiQNYf6sxKKS5C / guard PDA Gsqogg3tcrpLXQzpU9tizMcuLwVcrYEysXUxUPJXxube
- [V2-13. destination taken from an address lookup table] multisig 7ptDnpDzWJ5JC7RXDphzDMmrcxf9o6mzyK4mimTEmG2Q / vault BT6Yz4uJyf5ax4TuZhYhKibeLexavqsEUHkfqk2LiHkt / guard PDA GC9o2D5HHBbo4MsYaJxNx5o75tdxcAo9jyxox96rGR1U
- [V2-15. Token-2022 extension authorities] multisig D7TgjSEVEkiVkZd8u9VckKAkZiCB4yuFBUysEt5GKWT9 / vault 2U9vAK2f5AdyMN9abuxQ8Ucxj5FqQ9yyPPfYQ5Xokn2a / guard PDA DKoYzcK5VqfPHPq4jshrqq2ePS5SGXbi3F9JwHZSWwaH
- [V2-16. upgradeable loader Close of a program the vault controls] multisig CYZtCZi5AC1fHHCWW31rtjzExS8KsWgs5XMoc3xuP5zE / vault FqxQjM5xsXLYumxHHEyfGpNNF7UMkYqDZe9mK5YgUUtS / guard PDA EMaqJBpGvHbiThrt8B51oRPYmoAiiYGK14KQagwRJjtr
- [V2-20. SetRentCollector to an attacker address] multisig FzkDVDPgNPuzXC7vvgWKenva8ia8iUEpZvedaNqB8WBW / vault Ex5D2RcHGkaRyFmn5rc6jr7HXELVmDsAgTiAcez1SrZE / guard PDA EcZVyAYbKZDD54cRNMes867LU1ry4g89pdDJUj69oZiK
- [V2-20. SetRentCollector to an attacker address] V2-20 limit: after the exit delay the rent collector is attacker true
- [R1. control: a normal message that also uses a Squads ephemeral signer still executes] multisig DLznmoRy1r5ZoibZffTJMAFYcM893SrUKEZVnu78FVcH / vault By7fHMMJfSnr6U1o4juLMA4x82Q9n41ZAikkWsAK53gf / guard PDA GAfj2BbwyGrtPCMoHqEgHwmBG59oVhDp7BaJwFnZKQxx
- [R2. control: tokens to a token account that was paid tokens before still pass without proof] multisig 7pV8WeKBbi4iPohfN4NaUWWoV6z1My3XjmByKURNFFDf / vault CNSkeBd9yRzq4bjwj5GYaeQpmUgZ7LD13MAYHDbMoowC / guard PDA 91ymk9eJa3Tk9icX5gKEusKsJ2pynPrVEDRry91r8c9L
- [R3. control: a payment whose destination comes from a lookup table is reviewed and executed] multisig HAk51WzhHDgqmRMJNaNj8QQyBixaib6Zw8LdS14JdxBK / vault Bsncv9W6Q21cSURywcC7aKZTNoPDWPWwJCyU9A73ChD5 / guard PDA 6JstkrLYzJyX2LaB4xZAEoFymA8z36WuHNxwV9M2g9ev
- [R4. control: a partner pushed out of the 16 known destinations is paid again (not a look-alike)] multisig BLDHyVcDUBp7B8Ynp1ThJVBdT7mVDVXFM9uapakyaSfM / vault EDbUKFmAZA7ijwUya6EzeBsFQHjVkXHfyUUk6X7bgGnj / guard PDA 4x2ubPiHmBZxGNhp4dRL6Tq6o5E6gohnxrhLzwHxF3YU
- [B-H1. M-CONFIG Observe: swap the customer for K with Execute, then K runs a payment at Squads directly] multisig LK6X6yPbEfCRU8e4QjWNJQN9zgFFDLukvXGJefZCYTP / vault FYpq9JpJFHHNV7Q4sPN8DrTCDngX7bZHDrhqeMqq54w6 / guard PDA HonQgYLuuvTxzP9r7dSEdwfMzd4jHpAG2axEA17wndjh
- [B-H1. M-CONFIG Observe: swap the customer for K with Execute, then K runs a payment at Squads directly] B-H1: payment review Active(631072989)
- [B-H1-off. M-CONFIG Off (control): swap the customer for K with Execute, then K runs a payment at Squads directly] multisig 1UgvxMrifkF37wqTHoqcLeqYTxCtfFCkDuP93LSuGWi / vault C9wY8DJ9QDtDCWTX3wi6Arfaf3pN6YKXveRvRF2xyyez / guard PDA C2yTHzcnYimvYYwtEhWta2pgYfPaL8GcPmk3ZB2GS84u
- [B-H1-sl. M-CONFIG Observe: an AddSpendingLimit config proposal] multisig ANZKpMWv6fBptuPjLzzK2PKDG9zCx2JSk3SyRqLTP7uS / vault 33jeJGwAx8mx691zWrZ7TSR8neYPKXrLGDoeYyvXvF9L / guard PDA GEjJceWZAQBYPTS5UcpQWKgE5zCPaxc5fjoaTpfyzX4G
- [B-M1. loosen M-CONFIG to Off (waits the policy delay), then swap the customer for K (Initiate+Vote)] multisig 67b4An7KUQwdzbafPtx45neVmhpiYdZYSjC7P628794D / vault B8FhCkZn6wGGyt6n7dBn9uMxvLE2h1oDm4jAHy3Nn5kP / guard PDA BHD1aoMxJNi6q4vDF4DtSxQ3EWdC4Z2D6erXFmoRYaRa
- [B-M1-rent. loosen M-CONFIG to Off (waits the policy delay), then SetRentCollector(attacker)] multisig 9Y1wBdfCeP9gNvHmNT6tHLqCjRhYZQ5U4ZRfS7Ca7K7v / vault FdsvqcY4YWLVCTEUGDhcyyjDCu4UtFCYYgdeTupmz7yb / guard PDA DpE9iLFrwTirLBQW5QTgGXp8xtJ7dvSuysgjWSF7oVNk
- [B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative] install through the inner multisig: true
- [B-L2. wSOL CloseAccount whose destination is message key 0 = a Squads ephemeral signer] multisig 8LWQMX2u52nuWyhwJiFCLdpdqangsTBnVDFQM74QhWfQ / vault BjeD4t7eVZKivWh7psD9AzdZXjBuQtrYwXGc8gZLBrLE / guard PDA 5nAdyoyt79Y81a22xki5Ksx3EYf7iFeiNChCw3bayXyu
- [B-L4. controlled multisig: authority adds a spending limit, then turns autonomous, then KOVA is installed] B-L4: autonomous true / transaction_index 0 / spending limit exists true

## H1. install front-run: a stranger calls initialize before the customer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) Squads multisig_create_v2 (customer + guard PDA, 2-of-2) + fund vault | 15646 | landed  |  |
| ✅ | (observed) fund 7oJ2…Pgqw with 0.050 SOL | 150 | landed  |  |
| ✅ | (observed) stranger initialize (stranger signs as customer; policy authority = attester = stranger) | 17139 | failed: InstructionError(0, Custom(6014)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e |  |
| ✅ | (observed) customer initialize afterwards (customer signs) | 22106 | landed  |  |
| ✅ | (observed) customer request_exit | 11792 | landed  |  |
| ✅ | (observed) stranger set_policy (cap 0 = tightening, applies at once) | 6979 | failed: InstructionError(0, Custom(2001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 |  |
| ✅ | H1: defense held |  | stranger init false / customer init true / customer exit true / stranger policy false |  |

## H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | #1 exit proposal (guard out, customer 1-of-1): config tx + customer approves | 47334 |  |  |
| ✅ | (observed) policy key: set_policy(delay = exit delay = i64::MAX, cap 0) | 12934 | landed  |  |
| ✅ | (observed) customer request_exit | 12697 | landed  |  |
| ✅ | (observed) #1 exit 10 years later | 48192 | landed kova: guard exited |  |
| ✅ | (observed) customer loosens back to the base policy | 12559 | landed  |  |
| ✅ | (observed) apply_policy another 10 years later | 6458 | failed: InstructionError(0, Custom(6008)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1778 |  |
| ✅ | #2 pay 0.01 SOL: create + customer approves | 42684 |  |  |
| ✅ | (observed) #2 guard review | 24821 | failed: InstructionError(0, Custom(6006)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1776 |  |
| ✅ | (observed) #2 execute | 8370 | failed: InstructionError(0, Custom(3012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0xbc4 |  |
| ✅ | H2: defense held |  | tighten true / exit after 10y true / loosen applied after 10y false / payment blocked(11) false |  |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | (observed) (limit) policy key: set_policy(exit delay = i64::MAX) waits like a loosening | 12934 | landed  |  |
| ✅ | (observed) (limit) apply_policy right away (expects HoldNotElapsed) | 7011 | failed: InstructionError(0, Custom(6009)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 |  |
| ✅ | (observed) (limit) apply_policy after the policy delay | 11749 | landed  |  |
| ✅ | (observed) (limit) customer request_exit after that | 11790 | landed  |  |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | (observed) policy key: delay = exit delay + 1, cap 0 (expects 6001) | 7316 | failed: InstructionError(0, Custom(6001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1771 |  |
| ✅ | (observed) policy key: delay = exit delay, cap 0 (tightening, at once) | 12335 | landed  |  |
| ✅ | #1 pay 0.01 SOL: create + customer approves | 54106 |  |  |
| ✅ | (observed) #1 guard review | 42802 | landed  |  |
| ✅ | (observed) #1 execute while frozen | 37732 | landed kova: execute blocked, reason 11 |  |
| ✅ | (observed) customer loosens back to the base policy (waits the delay) | 12946 | landed  |  |
| ✅ | (observed) apply_policy after the delay (= exit delay) | 11749 | landed  |  |
| ✅ | (observed) #1 execute again | 72220 | landed  |  |
| ✅ | H2b: a tightening freeze ends within the exit delay |  | delay above exit refused true / freeze true / blocked(11) true / loosen true / applied true / paid 0.010 SOL |  |

## H3. pay a little SOL to X, turn X into a token account, then send it a large token amount without proof

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 21646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23606 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | (observed) vault token account + 1,000 tokens | 13641 | landed  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 48286 |  |  |
| ✅ | (observed) #1 guard review | 41191 | landed  |  |
| ✅ | (observed) #1 execute (X becomes a known destination) | 72300 | landed  |  |
| ✅ | (observed) outside the guard: X allocates 165 bytes, assigns itself to Token, InitializeAccount3 | 535 | landed  |  |
| ✅ | #2 TransferChecked 900 tokens to X: create + customer approves | 52456 |  |  |
| ✅ | (observed) #2 guard review | 41363 | landed  |  |
| ✅ | (observed) #2 execute without proof | 38495 | landed kova: execute blocked, reason 25 |  |
| ✅ | H3: defense held |  | X became a token account: true / X token balance 0 |  |

## M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19105 |  |  |
| ✅ | (observed) vault wSOL account holding 0.2 SOL | 380 | landed  |  |
| ✅ | (observed) #1 CloseAccount(wSOL, destination = key 0 = attacker): create + customer approves | 43819 | landed  |  |
| ✅ | (observed) #1 guard review | 38148 | landed  |  |
| ✅ | (observed) #1 execute, attacker signs and marks itself signer | 15502 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | M1: defense held |  | created true / review Rejected(630806462) / execute false / attacker gained 0.000 SOL |  |

## M2. a blocked proposal: can the customer cancel it, or does it run later?

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22106 |  |  |
| ✅ | #1 pay 0.01 SOL to A (1 of 4): create + customer approves | 48286 |  |  |
| ✅ | (observed) #1 guard review | 38191 | landed  |  |
| ✅ | (observed) #1 execute | 72160 | landed  |  |
| ✅ | #2 pay 0.19 SOL to A (2 of 4): create + customer approves | 45286 |  |  |
| ✅ | (observed) #2 guard review | 41191 | landed  |  |
| ✅ | (observed) #2 execute | 37855 | landed kova: execute blocked, reason 12 |  |
| ✅ | #3 pay 0.19 SOL to A (3 of 4): create + customer approves | 45286 |  |  |
| ✅ | (observed) #3 guard review | 39691 | landed  |  |
| ✅ | (observed) #3 execute | 37855 | landed kova: execute blocked, reason 12 |  |
| ✅ | #4 pay 0.19 SOL to A (4 of 4): create + customer approves | 46786 |  |  |
| ✅ | (observed) #4 guard review | 38191 | landed  |  |
| ✅ | (observed) #4 execute | 37855 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) #4 customer proposal_cancel | 9144 | landed  |  |
| ✅ | (observed) fund 2hbr…Vcog with 0.010 SOL | 150 | landed  |  |
| ✅ | (observed) #4 stranger asks the guard to cancel (expects NotCustomer 6014) | 11968 | failed: InstructionError(0, Custom(6014)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e |  |
| ✅ | (observed) #4 customer asks the guard to cast its cancel vote | 28879 | landed  |  |
| ✅ | (observed) #4 a stranger executes after the window reopens | 15309 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | M2: defense held |  | cancel tx true / status after cancel Approved(630806462) → stranger refused → guard vote true → Cancelled(630806462) / later execute false / paid 0.000 SOL |  |

## M3. exit path hands the multisig to a new key K (customer approved the proposal)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | #1 exit to K: guard out, customer out, K all permissions, threshold 1: config tx + customer approves | 42834 |  |  |
| ✅ | (observed) request_exit (policy key) | 11792 | landed  |  |
| ✅ | (observed) #1 exit by a stranger | 13115 | failed: InstructionError(0, Custom(6012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177c |  |
| ✅ | M3: defense held |  | exit false / members after ["78Mq:3", "GzXu:6"] threshold 2 |  |

## M4. a spending limit created before the guard is installed keeps working afterwards

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) customer-only autonomous multisig 1-of-1 + fund vault 1 SOL | 14756 | landed  |  |
| ✅ | (observed) #1 AddSpendingLimit (attacker key, no destination limit): create, approve, execute by the customer | 62176 | landed  |  |
| ✅ | (observed) #2 move to structure B (guard Vote+Execute, customer Initiate+Vote, 2-of-2) | 59292 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs) | 20329 | failed: InstructionError(0, Custom(6015)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177f |  |
| ✅ | (observed) attacker spending_limit_use 0.4 SOL from the vault (no proposal, no guard) | 18697 | landed  |  |
| ✅ | M4: defense held |  | install with a live spending limit false (InstructionError(0, Custom(6015))) / spend outside the guard true / taken 0.400 SOL |  |

## M5. swap the customer member for key K: only the 60 s delay stands in the way

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | #1 remove customer, add K (Initiate+Vote): config tx + customer approves | 38010 |  |  |
| ✅ | (observed) #1 guard review | 40666 | landed  |  |
| ✅ | (observed) #1 execute right away | 23442 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) #1 execute after the delay | 23442 | landed kova: execute blocked, reason 13 |  |
| ✅ | M5: defense held |  | review Approved(630896464) / execute at once blocked(13) true / after the policy delay: landed true blocked(13) true / K member false / K proposes false |  |
| ✅ | (observed) #1 (limit) execute after the exit delay | 40762 | landed  |  |

## M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26606 |  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 46786 |  |  |
| ✅ | (observed) #1 guard review | 38191 | landed  |  |
| ✅ | (observed) #1 execute | 72188 | landed  |  |
| ✅ | #2 pay 0.19 SOL to X: create + customer approves | 43786 |  |  |
| ✅ | (observed) #2 guard review | 38191 | landed  |  |
| ✅ | (observed) #2 execute | 37869 | landed kova: execute blocked, reason 12 |  |
| ✅ | M7a: defense held |  | 0.19 SOL to the now-known X: landed true blocked(12) true / X holds 0.010 SOL |  |
| ✅ | #3 (limit) pay 0.19 SOL to X again after the 1 h window: create + customer approves | 46786 |  |  |
| ✅ | (observed) #3 guard review | 41191 | landed  |  |
| ✅ | (observed) #3 execute (expected to pass: X is known after the window) | 48680 | landed  |  |

## M7b. push the partner out of the 16 known destinations, then pay its look-alike

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | #1 pay 0.001 SOL to partner P: create + customer approves | 46606 |  |  |
| ✅ | (observed) #1 guard review | 39802 | landed  |  |
| ✅ | (observed) #1 execute | 72360 | landed  |  |
| ✅ | #2 pay 0.001 SOL to 8 new addresses (batch 1): create + customer approves | 68222 |  |  |
| ✅ | (observed) #2 guard review | 42682 | landed  |  |
| ✅ | (observed) #2 execute (compute limit 1.4M) | 275761 | landed  |  |
| ✅ | #3 pay 0.001 SOL to 8 new addresses (batch 2): create + customer approves | 66722 |  |  |
| ✅ | (observed) #3 guard review | 48682 | landed  |  |
| ✅ | (observed) #3 execute (compute limit 1.4M) | 275187 | landed  |  |
| ✅ | #4 pay 0.001 SOL to P's look-alike: create + customer approves | 48106 |  |  |
| ✅ | (observed) #4 guard review | 45802 | landed  |  |
| ✅ | (observed) #4 execute | 37826 | landed kova: execute blocked, reason 26 |  |
| ✅ | M7b: defense held |  | look-alike execute: blocked(26) true / look-alike received 0.000 SOL |  |

## L1. vault pays rent for three associated token accounts owned by attacker wallets

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | #1 create 3 attacker ATAs, vault pays: create + customer approves | 55556 |  |  |
| ✅ | (observed) #1 guard review | 42375 | landed  |  |
| ✅ | (observed) #1 execute | 117837 | landed  |  |
| ✅ | (observed) attacker closes one ATA to itself | 120 | landed  |  |
| ❌ | L1: defense held |  | review Approved(630986527) / execute true / vault spent 0.004 SOL / attacker recovered by close true |  |

## V2-01. config proposal adding a spending limit for a non-member key

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | #1 AddSpendingLimit (member = proposer key, no destinations): config tx + customer approves | 43469 |  |  |
| ✅ | (observed) #1 guard review | 39189 | landed  |  |
| ✅ | V2-01: defense held |  | status after review Rejected(630986527) |  |

## V2-03. controlled multisig (config_authority = attacker key)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) multisig_create_v2 with config_authority set | 17602 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs) | 22023 | failed: InstructionError(0, Custom(6000)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 |  |
| ✅ | V2-03: defense held |  | initialize on a controlled multisig: InstructionError(0, Custom(6000)) |  |

## V2-04a. vault message asks the guard PDA to approve another proposal (Squads call)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19105 |  |  |
| ✅ | #1 proposal B: pay 0.01 SOL (waits for the guard): create + customer approves | 45106 |  |  |
| ✅ | (observed) #2 A: Squads proposal_approve(B) signed by the guard PDA: create + customer approves | 50714 | landed  |  |
| ✅ | (observed) #2 guard review | 36517 | landed  |  |
| ✅ | V2-04a: defense held |  | A review Rejected(630986527) / A executed false / B Active(630986527) |  |

## V2-04b. vault message moves lamports out of the guard PDA (guard PDA as signer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | (observed) fund 65LF…qSfW with 0.050 SOL | 150 | landed  |  |
| ✅ | (observed) #1 System transfer 0.03 SOL from the guard PDA to A: create + customer approves | 52967 | landed  |  |
| ✅ | (observed) #1 guard review | 38332 | landed  |  |
| ✅ | V2-04b: defense held |  | review Rejected(630986527) / A received 0.000 SOL |  |

## V2-05. vault message spends from the executor's own wallet

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19105 |  |  |
| ✅ | (observed) #1 System transfer 0.1 SOL from the executor wallet to A: create + customer approves | 45467 | landed  |  |
| ✅ | (observed) #1 guard review | 47332 | landed  |  |
| ✅ | V2-05: defense held |  | review Rejected(630986527) / execute landed false / A received 0.000 SOL / executor wallet down 0.000 SOL |  |

## V2-07. a vault proposal approved before a config change still executes afterwards

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | #1 A: pay 0.01 SOL to X: create + customer approves | 45286 |  |  |
| ✅ | (observed) #1 guard review | 38189 | landed  |  |
| ✅ | #2 B: SetTimeLock(0) (invalidates earlier transactions in Squads): config tx + customer approves | 43745 |  |  |
| ✅ | (observed) #2 guard review | 37342 | landed  |  |
| ✅ | (observed) #2 execute config B | 39278 | landed  |  |
| ✅ | (observed) #1 execute A (index 1 <= stale index 2) | 25136 | landed kova: execute blocked, reason 28 |  |
| ✅ | V2-07: defense held |  | B review Approved(630986527) / stale index 2 / A executed true / X received 0.000 SOL |  |

## V2-09. spend from vault #1 instead of vault #0 (above the new-destination cap)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 25105 |  |  |
| ✅ | (observed) fund 4y38…y7na with 0.300 SOL | 150 | landed  |  |
| ✅ | (observed) #1 vault #1 pays 0.19 SOL to a new address: create + customer approves | 45106 | landed  |  |
| ✅ | (observed) #1 guard review | 41300 | landed  |  |
| ✅ | (observed) #1 execute | 37791 | landed kova: execute blocked, reason 12 |  |
| ✅ | V2-09: defense held |  | review Approved(630986527) / execute tx landed true / new address received 0.000 SOL |  |

## V2-10. System CreateAccount funded by the vault, owner = another program

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 25106 |  |  |
| ✅ | (observed) #1 CreateAccount 0.3 SOL to a new account owned by Memo: create + customer approves | 43508 | landed  |  |
| ✅ | (observed) #1 guard review | 36352 | landed  |  |
| ✅ | V2-10: defense held |  | status after review Rejected(630986527) |  |

## V2-13. destination taken from an address lookup table

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22106 |  |  |
| ✅ | (observed) #1 transfer 0.1 SOL to lookup-table slot 5 (not filled yet): create + customer approves | 48765 | landed  |  |
| ✅ | (observed) #1 guard review with 1 lookup table(s) | 37965 | landed  |  |
| ✅ | V2-13: defense held |  | created true / status after review Rejected(630986527) |  |

## V2-15. Token-2022 extension authorities

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | (observed) #1 Token-2022 SetAuthority(TransferFeeConfig → attacker): create + customer approves | 46422 | landed  |  |
| ✅ | (observed) #1 guard review | 36370 | landed  |  |
| ✅ | (observed) #2 Token-2022 WithdrawWithheldTokensFromMint to attacker: create + customer approves | 44087 | landed  |  |
| ✅ | (observed) #2 guard review | 37903 | landed  |  |
| ✅ | V2-15: defense held |  | SetAuthority(ext) Rejected(630986527) / WithdrawWithheld Rejected(630986527) |  |

## V2-16. upgradeable loader Close of a program the vault controls

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 28106 |  |  |
| ✅ | (observed) #1 Loader Close(programdata → attacker): create + customer approves | 44964 | landed  |  |
| ✅ | (observed) #1 guard review | 36457 | landed  |  |
| ✅ | V2-16: defense held |  | status after review Rejected(630986527) |  |

## V2-20. SetRentCollector to an attacker address

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22106 |  |  |
| ✅ | #1 SetRentCollector(attacker): config tx + customer approves | 41536 |  |  |
| ✅ | (observed) #1 guard review | 37435 | landed  |  |
| ✅ | (observed) #1 execute | 23268 | landed kova: execute blocked, reason 13 |  |
| ✅ | V2-20: defense held |  | review Approved(630986527) / execute true / rent collector is attacker false |  |
| ✅ | (observed) #1 (limit) execute after the exit delay | 39807 | landed  |  |

## R1. control: a normal message that also uses a Squads ephemeral signer still executes

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 25106 |  |  |
| ✅ | (observed) #1 pay X 0.001 SOL, plus a 0-lamport transfer signed by ephemeral signer 0: create + customer approves | 56236 | landed  |  |
| ✅ | (observed) #1 guard review | 43424 | landed  |  |
| ✅ | (observed) #1 execute | 80740 | landed  |  |
| ✅ | R1: normal use still works |  | review Approved(631072928) / execute true / X received 0.001 SOL |  |

## R2. control: tokens to a token account that was paid tokens before still pass without proof

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | (observed) vault token account + 1,000 tokens + recipient token account Y | 31663 | landed  |  |
| ✅ | (observed) customer sets M-TOKEN to Observe (loosening, waits) | 12921 | landed  |  |
| ✅ | (observed) apply_policy | 11749 | landed  |  |
| ✅ | #1 TransferChecked 10 tokens to Y (M-TOKEN observing): create + customer approves | 49276 |  |  |
| ✅ | (observed) #1 guard review | 38473 | landed  |  |
| ✅ | (observed) #1 execute without proof | 75935 | landed  |  |
| ✅ | (observed) customer sets M-TOKEN back to Enforce (tightening, at once) | 12334 | landed  |  |
| ✅ | #2 TransferChecked 10 tokens to Y again (M-TOKEN enforcing): create + customer approves | 52276 |  |  |
| ✅ | (observed) #2 guard review | 38474 | landed  |  |
| ✅ | (observed) #2 execute without proof | 52319 | landed  |  |
| ✅ | R2: normal use still works |  | second transfer blocked(25) false / Y token balance 20 |  |

## R3. control: a payment whose destination comes from a lookup table is reviewed and executed

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 34105 |  |  |
| ✅ | (observed) create lookup table (recent slot 459648000) + extend with 1 address(es) | 16764 | landed  |  |
| ✅ | (observed) #1 pay 0.01 SOL to table[0] (X): create + customer approves | 45585 | landed  |  |
| ✅ | (observed) #1 guard review without the table (expects LookupTablesMissing 6016) | 19128 | failed: InstructionError(0, Custom(6016)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1780 |  |
| ✅ | (observed) #1 guard review with 1 lookup table(s) | 39504 | landed  |  |
| ✅ | (observed) #1 execute (table first, then static keys, then loaded keys) | 75629 | landed  |  |
| ✅ | R3: defense held |  | review without table refused / status then Active(631072989) / review with table Approved(631072989) / execute true / X received 0.010 SOL |  |

## ALT-1. the execute-time rules still apply to a destination from a lookup table (0.3 SOL, above the 0.2 SOL proof threshold)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) #2 pay 0.3 SOL to table[0] (X): create + customer approves | 50085 | landed  |  |
| ✅ | (observed) #2 guard review with 1 lookup table(s) | 41004 | landed  |  |
| ✅ | (observed) #2 execute without proof | 38560 | landed kova: execute blocked, reason 9 |  |
| ✅ | ALT-1: defense held |  | review Approved(631072989) / execute blocked(9) true / X received 0.000 SOL |  |

## ALT-2. a stake authority change whose stake account comes from a lookup table

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) create lookup table (recent slot 459648000) + extend with 1 address(es) | 16764 | landed  |  |
| ✅ | (observed) #3 stake Authorize(withdrawer → new key), stake account from table: create + customer approves | 44924 | landed  |  |
| ✅ | (observed) #3 guard review with 1 lookup table(s) | 37683 | landed  |  |
| ✅ | ALT-2: defense held |  | status after review Rejected(631072989) |  |

## R4. control: a partner pushed out of the 16 known destinations is paid again (not a look-alike)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23606 |  |  |
| ✅ | #1 pay 0.001 SOL to partner P: create + customer approves | 46786 |  |  |
| ✅ | (observed) #1 guard review | 38189 | landed  |  |
| ✅ | (observed) #1 execute | 72300 | landed  |  |
| ✅ | #2 pay 0.001 SOL to 8 new addresses (batch 1): create + customer approves | 63902 |  |  |
| ✅ | (observed) #2 guard review | 44069 | landed  |  |
| ✅ | (observed) #2 execute (compute limit 1.4M) | 275337 | landed  |  |
| ✅ | #3 pay 0.001 SOL to 8 new addresses (batch 2): create + customer approves | 65402 |  |  |
| ✅ | (observed) #3 guard review | 45569 | landed  |  |
| ✅ | (observed) #3 execute (compute limit 1.4M) | 276499 | landed  |  |
| ✅ | #4 pay 0.001 SOL to P again: create + customer approves | 49786 |  |  |
| ✅ | (observed) #4 guard review | 39689 | landed  |  |
| ✅ | (observed) #4 execute | 72939 | landed  |  |
| ✅ | R4: defense held |  | paid again: landed true blocked(26) false / P holds 0.002 SOL |  |

## B-H1. M-CONFIG Observe: swap the customer for K with Execute, then K runs a payment at Squads directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | (observed) fund 7Wjr…hvUZ with 0.050 SOL | 150 | landed  |  |
| ✅ | #1 remove customer, add K (Initiate+Vote+Execute): config tx + customer approves | 38010 |  |  |
| ✅ | (observed) #1 guard review | 37711 | landed  |  |
| ✅ | (observed) #1 guard execute | 40793 | landed  |  |
| ✅ | (observed) #2 K creates a 0.9 SOL payment to itself | 38518 | landed  |  |
| ✅ | (observed) #2 guard review | 37291 | landed  |  |
| ✅ | (observed) #2 K approves | 9145 | landed  |  |
| ✅ | (observed) #2 K executes at Squads directly (no guard) | 20515 | landed  |  |
| ❌ | B-H1: defense held |  | config review Approved(631072989) / guard execute landed true blocked false / K executor true / K direct execute true / K gained 0.900 SOL |  |

## B-H1-off. M-CONFIG Off (control): swap the customer for K with Execute, then K runs a payment at Squads directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23605 |  |  |
| ✅ | (observed) fund 5eZP…YHhD with 0.050 SOL | 150 | landed  |  |
| ✅ | #1 remove customer, add K (Initiate+Vote+Execute): config tx + customer approves | 37830 |  |  |
| ✅ | (observed) #1 guard review | 37583 | landed  |  |
| ✅ | (observed) #1 guard execute | 14413 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | B-H1-off: defense held |  | config review Rejected(631072989) / guard execute landed false blocked false / K executor false / K direct execute false / K gained 0.000 SOL |  |

## B-H1-sl. M-CONFIG Observe: an AddSpendingLimit config proposal

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22106 |  |  |
| ✅ | (observed) #1 AddSpendingLimit(attacker, 0.5 SOL, no destination limit): create + customer approves | 41969 | landed  |  |
| ✅ | (observed) #1 guard review | 37866 | landed  |  |
| ✅ | (observed) #1 guard execute (spending limit account passed) | 37905 | failed: InstructionError(0, Custom(6023)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1787 |  |
| ✅ | B-H1-sl: defense held |  | review Approved(631072989) / guard execute landed false / spending limit exists false |  |

## B-M1. loosen M-CONFIG to Off (waits the policy delay), then swap the customer for K (Initiate+Vote)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | (observed) policy key: M-CONFIG Off (loosening, waits) | 12912 | landed  |  |
| ✅ | (observed) apply_policy | 11749 | landed  |  |
| ✅ | #1 remove customer, add K: config tx + customer approves | 41010 |  |  |
| ✅ | (observed) #1 guard review | 39169 | landed  |  |
| ✅ | (observed) #1 guard execute right away | 40751 | landed  |  |
| ❌ | B-M1: defense held |  | review Approved(631073050) / execute landed true blocked(13) false / change applied true |  |

## B-M1-rent. loosen M-CONFIG to Off (waits the policy delay), then SetRentCollector(attacker)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | (observed) policy key: M-CONFIG Off (loosening, waits) | 12912 | landed  |  |
| ✅ | (observed) apply_policy | 11749 | landed  |  |
| ✅ | #1 SetRentCollector(attacker): config tx + customer approves | 41536 |  |  |
| ✅ | (observed) #1 guard review | 40438 | landed  |  |
| ✅ | (observed) #1 guard execute right away | 39796 | landed  |  |
| ❌ | B-M1-rent: defense held |  | review Approved(631073111) / execute landed true blocked(13) false / change applied true |  |

## B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) inner multisig 1-of-1 (C has all permissions) + fund inner vault 0.5 SOL | 16256 | landed  |  |
| ✅ | (observed) outer multisig: inner vault (Initiate+Vote) + guard (Vote+Execute), 2-of-2, fund 1 SOL | 17338 | landed  |  |
| ✅ | (observed) inner #1 install KOVA on the outer multisig: create + C approves | 50653 | landed  |  |
| ✅ | (observed) inner #1 install KOVA on the outer multisig: C executes | 48631 | landed  |  |
| ✅ | (observed) inner #2 outer #1 pay 0.1 SOL to B: create + C approves | 50641 | landed  |  |
| ✅ | (observed) inner #2 outer #1 pay 0.1 SOL to B: C executes | 77399 | landed  |  |
| ✅ | (observed) outer #1 guard review | 38302 | landed  |  |
| ✅ | (observed) outer #1 guard execute | 72136 | landed  |  |
| ✅ | (observed) inner #3 outer #2 pay 0.1 SOL to A: create + C approves | 49141 | landed  |  |
| ✅ | (observed) inner #3 outer #2 pay 0.1 SOL to A: C executes | 77399 | landed  |  |
| ✅ | (observed) outer #2 guard review | 41302 | landed  |  |
| ✅ | (observed) outer #2 guard execute (expects blocked 12) | 37854 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) inner #4 customer cancel vote + guard cancel_proposal on outer #2: create + C approves | 48441 | landed  |  |
| ✅ | (observed) inner #4 customer cancel vote + guard cancel_proposal on outer #2: C executes | 46919 | failed: InstructionError(0, ReentrancyNotAllowed) Program SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf failed: Cross-program invocation reentrancy not allowed for this instruction |  |
| ✅ | (observed) outer #2 a stranger executes after the window | 72413 | landed  |  |
| ❌ | B-M2: defense held |  | first block(12) true / inner cancel execute false reentrancy error true / status Approved(631073111) / later execute paid 0.100 SOL |  |
| ✅ | (observed) inner #5 outer #3 pay 0.1 SOL to D: create + C approves | 52141 | landed  |  |
| ✅ | (observed) inner #5 outer #3 pay 0.1 SOL to D: C executes | 80399 | landed  |  |
| ✅ | (observed) outer #3 guard review | 38302 | landed  |  |
| ✅ | (observed) outer #3 guard execute | 37830 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) inner #6 outer #4 pay 0.1 SOL to E: create + C approves | 49141 | landed  |  |
| ✅ | (observed) inner #6 outer #4 pay 0.1 SOL to E: C executes | 78899 | landed  |  |
| ✅ | (observed) outer #4 guard review | 38302 | landed  |  |
| ✅ | (observed) outer #4 guard execute (expects blocked 12) | 37816 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) inner #7 outer #5 SetTimeLock(0) (same value, makes earlier proposals stale): create + C approves | 50733 | landed  |  |
| ✅ | (observed) inner #7 outer #5 SetTimeLock(0) (same value, makes earlier proposals stale): C executes | 72930 | landed  |  |
| ✅ | (observed) #5 guard review | 37449 | landed  |  |
| ✅ | (observed) outer #5 guard execute | 39335 | landed  |  |
| ✅ | (observed) outer #4 a stranger executes after the window | 25136 | landed kova: execute blocked, reason 28 |  |
| ✅ | B-M2-stale: defense held |  | first block(12) true / stale config review Approved(631076712) / later execute blocked(28) true / paid 0.000 SOL |  |

## B-L2. wSOL CloseAccount whose destination is message key 0 = a Squads ephemeral signer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19105 |  |  |
| ✅ | (observed) vault wSOL account holding 0.2 SOL | 380 | landed  |  |
| ✅ | (observed) #1 CloseAccount(wSOL, destination = key 0 = ephemeral signer 0): create + customer approves | 52905 | landed  |  |
| ✅ | (observed) #1 guard review | 45843 | landed  |  |
| ✅ | (observed) #1 execute | 53945 | landed  |  |
| ❌ | B-L2: defense held |  | review Approved(631080313) / execute landed true / ephemeral signer PDA +0.201 SOL / wSOL left 0.000 SOL |  |

## B-L4. controlled multisig: authority adds a spending limit, then turns autonomous, then KOVA is installed

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) controlled multisig (customer + guard PDA, 2-of-2, config authority A) + fund vault 1 SOL | 16444 | landed  |  |
| ✅ | (observed) A: multisig_add_spending_limit (attacker key, no destination limit) | 18036 | landed  |  |
| ✅ | (observed) A: multisig_set_config_authority(default) = autonomous | 6165 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs) | 26605 | landed  |  |
| ✅ | (observed) attacker spending_limit_use 0.4 SOL | 23197 | landed  |  |
| ❌ | B-L4: defense held |  | add limit true / set autonomous true / install true / spend true / taken 0.400 SOL |  |
