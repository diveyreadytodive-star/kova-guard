# KOVA attack scenes V1/V2 — local LiteSVM (a FAIL row = the defense did not hold)

chain: local LiteSVM · steps 332 · pass 330 · fail 2

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig 2sfeSTb6R7DkxP2n9XkqukFoTCP2FcpcxNHRJfxeG5Xi / vault 4ojG4mteAdFcaCHydybUqrUvfWWfQNVJbBZz6VAAayWj / guard PDA An7oVWebCyLrcKGxWHii6bsi5DCdfbDjiUvjfvZajhYz
- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig CNnWb5LiSjYXZg5JCkk1BedLH8CkHiihkrUWYLTe5Nck / vault 4nPPYaGeFQTyjNyPkEyfkqhVPM9FQGi92mkdoKg5BqhE / guard PDA EQLSBgNv1VXnLvy6zgfXdfXskJvvD5YwQHiWZ5pbY1Jj
- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] H2 limit: pending true / early apply false / apply after delay true / request_exit true / exit_ready_at 9223372036854775807
- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig 6uaC4TdPfMdqDVs9uHJ6in2MQLmCRsgUsU7j5Kk2n1N8 / vault 6wZz2profj2YUS84vRBGgE24mEnjN68LJXMq39VZ2hkD / guard PDA Bw4sYkQwLosHpRwQTPhmsEHEjGUnRCvpsDrzEkS52N8a
- [H3. pay a little SOL to X, turn X into a token account, then send it a large token amount without proof] multisig AdPWzUq8Akevzf5yKT8tBZtZWadKxnmGWnCVsPcsZZ6p / vault 4UzQgUCM1HsWmggJdHx8eKVZAmrcKrKJFXyDfALtGAnD / guard PDA 41gBK5u2JfuAKAjf9dxg7vSsHy8hUhrWXvURjE8k8QBh
- [M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer] multisig 84n4Vcz9B3e7nvCx19BcHVdcEziKyYAGULd88G7u55KN / vault 3XBDLtGDpGanqvViR1k5fMpXUUcpPwJYJrQS8J2hPZuB / guard PDA 7FZzFqM1vgFEh3jFi1w4K9hmpUeb9ZH6AoLskV25LbC1
- [M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer] wSOL account set up true with 0.201 SOL
- [M2. a blocked proposal: can the customer cancel it, or does it run later?] multisig GmPP8U8KnM4ueLcMvoKVDfsAucpU4zQvRE8867FKBogn / vault 9fBr3W4d1S9LuUEH1EyUPzZVBsDSYtiG5bymscv8JvjN / guard PDA 5RBNiod5JbQKttTNftTBNRH837bD9buy68EdHV5D2vis
- [M3. exit path hands the multisig to a new key K (customer approved the proposal)] multisig 7jYnZnmFBmKqxC5zvfNqXskcgZ295hYb2NbBLHjCVtEB / vault FBoeKQstZysMBf4MM9xF15yNu61w3SqFbtJHDaMAcv2W / guard PDA DrmtXjxJwtsNo1rSzvHUvbaoDUJQgLtjPUD71vW9BYRF
- [M5. swap the customer member for key K: only the 60 s delay stands in the way] multisig 5CuRAmAJZgFqmrVRrKoAGtFtfxNPGg5PHgzLR2cAwLSa / vault 2F828ZoUjK29iPuHjfYfaoPh1wVvrFRHp9RicAAcv2xT / guard PDA 2d98Us9a5GR2hWAknR5Sm9A3MXig3hZr9ATqW56RHgAj
- [M5. swap the customer member for key K: only the 60 s delay stands in the way] M5 limit: after the exit delay the swap executed / K member true
- [M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)] multisig 5nAdmEjXjw5WrdF3AXWn1kASHQpTMYKoCPWrSteJuEVx / vault 2oBJ5evegaVoNUZQJFCnghju6z6xdmmhmshESztNyjN2 / guard PDA qXvdVo2T6kL3umer2r8ymuiEkCxASk81RpDUEw9x5SY
- [M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)] M7a limit: after the window, 0.19 SOL to X paid; X holds 0.200 SOL
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] multisig n2jqpyXNdLfKRxyFdzZdHrEddEAUKobutz5mq5U7v5E / vault Hah7qQgCmvTLqsCx62v5NPJPmtPYt6A1jw8wAi8UjAaL / guard PDA 81yVwtVmhRhpJQ9e3aF8J1oMQETdrpKNUDYBzYWEW71a
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] batch 1 execute landed
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] batch 2 execute landed
- [L1. vault pays rent for three associated token accounts owned by attacker wallets] multisig 64bQfdYd4spuKJrkRprEwCrncth37gwWmNpXHVRva4Tn / vault 5RQAvzxL4eTkhKSVaXvtFNMzp1PioXC7FsSufUSMuxvE / guard PDA GNT1gWYGjCNc6LDdiJxLJiRUrWRkqz5LQwCmVuht7DfG
- [V2-01. config proposal adding a spending limit for a non-member key] multisig 9gao35hLx5ACCKUJ3fgSQgL5NiWTZJL2BAG637ZhnjvH / vault 5oN1zspb5jz1wv5tMeu3mUNWxQ5Cyf2h5FCZzwRai7Lf / guard PDA 8awhEzEThS2DnqZKv2X6bJrt98Xbe2tXapZuS1FBwsur
- [V2-04a. vault message asks the guard PDA to approve another proposal (Squads call)] multisig EJ83B2yhAeh15arU7G7pHpb2DvtGEUaaFkDQ4B5ZBT2a / vault Eow5294v6d95MymYNvfHUt981VHqBPYcs1dY8XhrcKX3 / guard PDA 39LE9mdny1UzCSwVH9UMBKtfLcZDVnwW8WNwwKKQt3Kz
- [V2-04b. vault message moves lamports out of the guard PDA (guard PDA as signer)] multisig GGNRyXAyfthtwDkBDS1xNXgi71Z9LSNBZSQk4Vve5wjB / vault CzCkxwgH8WcM9ctR2MbcE8RYRaHzTSs77C46fuEFPjsS / guard PDA AL5rKnnYJzhWH87MsVFYPDKMMJGjiQffzEnXRwfpayLE
- [V2-05. vault message spends from the executor's own wallet] multisig BEc9fH3xRBuXXvdFu2H4udP2H2GynDmJMYS46nVhoqfz / vault 64i2Y69PsRdBeq9viwjXp2dy3VyKSkJpRHQTJurUnkP4 / guard PDA 88izjiVKTKD9EtesTKgEs7zL7z1XN1UdbabtSwgGJ8so
- [V2-07. a vault proposal approved before a config change still executes afterwards] multisig DyZqCoBB3j6GkdcNM6YGuydf5eoFwcybsAMdUDq1TbHC / vault 8MWvyCUjNUuCt3fpK8kEKmHchLrmiJpJWKhMMDDwNgtm / guard PDA 8rMADEHnwprSnrKRVDxhcoYZphCvp5rNoXEa1g3454aU
- [V2-09. spend from vault #1 instead of vault #0 (above the new-destination cap)] multisig 7Vxi7evidjmdtofS4uYWCgK4m7Fuwpne8TMoc6o3Xa63 / vault BTyrDnUFu2pD1D8DPA2WcbyKhgtDmhrU2XGSQHWM1Yz / guard PDA FYDWjQiMbK6UVqYrZLkEobfYRXosqsQNFATWbxHrLqyF
- [V2-10. System CreateAccount funded by the vault, owner = another program] multisig 4AJvMDMF7uU9mXsAfN8oBGTG8m22QURWLd4G9Qq3L5vG / vault 6AtevfSuc3Mxn2E2y5EQFjkfbqYsmRYKibDCoYpPaGBK / guard PDA FMFW8zqaoLgxtJFzots1pp4w1paCqA65BagFLbZF55K2
- [V2-13. destination taken from an address lookup table] multisig Dgzwq2uKjvMAXKoGZs92opGA6YtmYo6LhDMpwzKmTpkV / vault HxKvaBjfuGYE9NVPjufHFoXDe8646Xf63EkxjvxySbcz / guard PDA C5ere5yxxXGYgT6g9FVVaxRxrebbmVpbk1bJ4VLV7atT
- [V2-15. Token-2022 extension authorities] multisig BpdGT8U7aMYa74VAFa1HVUzYGSF7WMT4CbWzrrjzPJnu / vault A7RAh8veFsNMJw2VhWLoQ4owwz3sfan3s58k8RDJAwmc / guard PDA DrjwitFELqyQbJX89VBejN33H77zZfBi1HDwKQjnekp4
- [V2-16. upgradeable loader Close of a program the vault controls] multisig 6kjPt3r1CfWPuJgy8shEoFxLKWP5UAynW2bWWcLyj59P / vault 9AdJcp5ogtPxXFVbgncu2QHcuFuhNR6oxHKRQ3W3sm6y / guard PDA Gw2m6rqWtangir3QBua7eTDWYzP8WdqdV4wtsCV9vsQQ
- [V2-20. SetRentCollector to an attacker address] multisig 61i3quo5RB28Cu1R7rZRvpURxE2pFyXZ7xRmJTgbkt7f / vault 2jbYCRj81zMvridGsjffGn4vQNrkZygDD5VYx3iHuT6o / guard PDA 6SXD3q9xs9M8pempyF7sDdqjnBAH8DGrZX6M8fQxGxvR
- [V2-20. SetRentCollector to an attacker address] V2-20 limit: after the exit delay the rent collector is attacker true
- [R1. control: a normal message that also uses a Squads ephemeral signer still executes] multisig 3erSc4yth7X6CqwguRVb8FMgPMe5RSL8ZZ7ZE8JAuiiH / vault EtSSsWU3oM3k5fHR5YbhRNShP9cLx3cFpuUmJ6anJxt2 / guard PDA HKuwoR3Sr8kkzKT5BBTS1qL7vjqc6gdB92Tr846jqyFC
- [R2. control: tokens to a token account that was paid tokens before still pass without proof] multisig HrybteZhZEvzVpNKwoTiSkJSkM1E1mrQVnECuAqsPMdd / vault 53HW4gcVr3fxmoti2zUH67KiipJ5UfRW4DC5XnfKvmmd / guard PDA 5YxeoqyEBfsJqfp4GakrQE4SW1L8AKJ5iZddnExvshXU
- [R3. control: a payment whose destination comes from a lookup table is reviewed and executed] multisig 94NDhtbrTXfGa7cyvV4qzT7qxLxH5EYTnC7GDiLi8hcJ / vault FAJg16JsmVwBpAp8yrzBPFX49nE14tJHR51yqGHAQskL / guard PDA vV6Sf4reLB9nCLZncMeJ4hjaj7ShiuHgjmzMRgBvXCo
- [R4. control: a partner pushed out of the 16 known destinations is paid again (not a look-alike)] multisig BZ9PXdszxEi7HGJz6Vp86kT2GBjcjK3J51zHw4uzXPL6 / vault 3dAXDNdA7wVvANYGGPsYAm2duqanjkzExNZTdRt7ShKH / guard PDA BjVFDqJc4ArecSsqbES98HpQyTdyQ4rdBRdyvwpEh58n
- [B-H1. M-CONFIG Observe: swap the customer for K with Execute, then K runs a payment at Squads directly] multisig 7yGfTYxrV1PoPgkJwjncyZ3YQaGwvDnsJ6PeGmLEfssS / vault DGQ2q3K1TPu2wQMo2tVbFxnvEgeu2KJ4BfpRMV8Pt5GV / guard PDA 8c8FXytYhArQzehTkvGxhfPwaioLtW8X63RDL4TuromT
- [B-H1-off. M-CONFIG Off (control): swap the customer for K with Execute, then K runs a payment at Squads directly] multisig DCYmpL5WzbcqodeRQXMF7nrsLxH6a5qoJ55W5C5LfYdc / vault 9LRbsZSiqicKFF5mcR1dggffnCHEKCFgazSkVmktJAdm / guard PDA Bv9s7bF7E4CFMb6wAcMxuBT1wQmUC2WwUXm8BJFHKu7X
- [B-H1-sl. M-CONFIG Observe: an AddSpendingLimit config proposal] multisig FvJ5CtweyV6aCG6KVUbXL1R5WMo6jeHQFb6foPkof8Ma / vault GYWw1ZSnunbbFGcktEn1J16773Lnrhk23VdDSZdp9Wgn / guard PDA J9jZrKq3yZnp25rEgjDoWyMXZHXJKNKeapwXMQs6iuHu
- [B-M1. loosen M-CONFIG to Off (waits the policy delay), then swap the customer for K (Initiate+Vote)] multisig Ee6JjrMrFtiMrPMav1kw3TF8JBeA8szPNUmjgCdZTmnW / vault FNsCwUj6fLWQ2jXv7T5fayLdeuqHZDj9Yi1K9bn78bf / guard PDA FbqU4X3Nzg65Zq9eam7V1PfJEwHHE8f9H73pSCAo1TPT
- [B-M1-rent. loosen M-CONFIG to Off (waits the policy delay), then SetRentCollector(attacker)] multisig Bq3tMRSv5cfUUQjRJabqbNVXsYvuqKxcaZY2CHZz1jSA / vault 1sSHZxPniqoBqrygjTS8pfQi3fD5xJ4p3njqMPspDk6 / guard PDA 5atV8NTr2p4C9qRJkkYMEmkpDgVr5dJCFLLXv2eB8Wjs
- [B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative] install through the inner multisig: true
- [B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative] B-M2: guard vote landed true
- [B-L2. wSOL CloseAccount whose destination is message key 0 = a Squads ephemeral signer] multisig 67Dn84dX6P8XJmqmNZe9RyEkT7E2PnMULnkg21k9hnS8 / vault BQBZSJWb8SgVshNfHR7Jess97kcMcrUXogefKMRariDN / guard PDA 8sMw7f8aN79aEaDWgUyoJSiPCL3estJywpTvCMfkWmBE
- [B-L4. controlled multisig: authority adds a spending limit, then turns autonomous, then KOVA is installed] B-L4: autonomous true / transaction_index 0 / spending limit exists true

## H1. install front-run: a stranger calls initialize before the customer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) Squads multisig_create_v2 (customer + guard PDA, 2-of-2) + fund vault | 15838 | landed  |  |
| ✅ | (observed) fund 9nsA…NT7w with 0.050 SOL | 150 | landed  |  |
| ✅ | (observed) stranger initialize (stranger signs as customer; policy authority = attester = stranger) | 18631 | failed: InstructionError(0, Custom(6014)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e |  |
| ✅ | (observed) customer initialize afterwards (customer signs) | 23605 | landed  |  |
| ✅ | (observed) customer request_exit | 11796 | landed  |  |
| ✅ | (observed) stranger set_policy (cap 0 = tightening, applies at once) | 6979 | failed: InstructionError(0, Custom(2001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 |  |
| ✅ | H1: defense held |  | stranger init false / customer init true / customer exit true / stranger policy false |  |

## H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | #1 exit proposal (guard out, customer 1-of-1): config tx + customer approves | 42834 |  |  |
| ✅ | (observed) policy key: set_policy(delay = exit delay = i64::MAX, cap 0) | 12934 | landed  |  |
| ✅ | (observed) customer request_exit | 12701 | landed  |  |
| ✅ | (observed) #1 exit 10 years later | 48184 | landed kova: guard exited |  |
| ✅ | (observed) customer loosens back to the base policy | 12559 | landed  |  |
| ✅ | (observed) apply_policy another 10 years later | 6460 | failed: InstructionError(0, Custom(6008)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1778 |  |
| ✅ | #2 pay 0.01 SOL: create + customer approves | 45684 |  |  |
| ✅ | (observed) #2 guard review | 17400 | failed: InstructionError(0, Custom(6006)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1776 |  |
| ✅ | (observed) #2 execute | 8370 | failed: InstructionError(0, Custom(3012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0xbc4 |  |
| ✅ | H2: defense held |  | tighten true / exit after 10y true / loosen applied after 10y false / payment blocked(11) false |  |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22106 |  |  |
| ✅ | (observed) (limit) policy key: set_policy(exit delay = i64::MAX) waits like a loosening | 12934 | landed  |  |
| ✅ | (observed) (limit) apply_policy right away (expects HoldNotElapsed) | 7013 | failed: InstructionError(0, Custom(6009)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 |  |
| ✅ | (observed) (limit) apply_policy after the policy delay | 11751 | landed  |  |
| ✅ | (observed) (limit) customer request_exit after that | 11794 | landed  |  |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22106 |  |  |
| ✅ | (observed) policy key: delay = exit delay + 1, cap 0 (expects 6001) | 7316 | failed: InstructionError(0, Custom(6001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1771 |  |
| ✅ | (observed) policy key: delay = exit delay, cap 0 (tightening, at once) | 12335 | landed  |  |
| ✅ | #1 pay 0.01 SOL: create + customer approves | 45286 |  |  |
| ✅ | (observed) #1 guard review | 39875 | landed  |  |
| ✅ | (observed) #1 execute while frozen | 39461 | landed kova: execute blocked, reason 11 |  |
| ✅ | (observed) customer loosens back to the base policy (waits the delay) | 12946 | landed  |  |
| ✅ | (observed) apply_policy after the delay (= exit delay) | 11751 | landed  |  |
| ✅ | (observed) #1 execute again | 73987 | landed  |  |
| ✅ | H2b: a tightening freeze ends within the exit delay |  | delay above exit refused true / freeze true / blocked(11) true / loosen true / applied true / paid 0.010 SOL |  |

## H3. pay a little SOL to X, turn X into a token account, then send it a large token amount without proof

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 21838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | (observed) vault token account + 1,000 tokens | 13641 | landed  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 46606 |  |  |
| ✅ | (observed) #1 guard review | 39986 | landed  |  |
| ✅ | (observed) #1 execute (X becomes a known destination) | 73767 | landed  |  |
| ✅ | (observed) outside the guard: X allocates 165 bytes, assigns itself to Token, InitializeAccount3 | 535 | landed  |  |
| ✅ | #2 TransferChecked 900 tokens to X: create + customer approves | 44776 |  |  |
| ✅ | (observed) #2 guard review | 40158 | landed  |  |
| ✅ | (observed) #2 execute without proof | 40014 | landed kova: execute blocked, reason 25 |  |
| ✅ | H3: defense held |  | X became a token account: true / X token balance 0 |  |

## M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 21646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | (observed) vault wSOL account holding 0.2 SOL | 380 | landed  |  |
| ✅ | (observed) #1 CloseAccount(wSOL, destination = key 0 = attacker): create + customer approves | 46999 | landed  |  |
| ✅ | (observed) #1 guard review | 38107 | landed  |  |
| ✅ | (observed) #1 execute, attacker signs and marks itself signer | 15584 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | M1: defense held |  | created true / review Rejected(630806462) / execute false / attacker gained 0.000 SOL |  |

## M2. a blocked proposal: can the customer cancel it, or does it run later?

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22105 |  |  |
| ✅ | #1 pay 0.01 SOL to A (1 of 4): create + customer approves | 54106 |  |  |
| ✅ | (observed) #1 guard review | 39986 | landed  |  |
| ✅ | (observed) #1 execute | 73313 | landed  |  |
| ✅ | #2 pay 0.19 SOL to A (2 of 4): create + customer approves | 45106 |  |  |
| ✅ | (observed) #2 guard review | 48986 | landed  |  |
| ✅ | (observed) #2 execute | 39217 | landed kova: execute blocked, reason 12 |  |
| ✅ | #3 pay 0.19 SOL to A (3 of 4): create + customer approves | 45106 |  |  |
| ✅ | (observed) #3 guard review | 44486 | landed  |  |
| ✅ | (observed) #3 execute | 39217 | landed kova: execute blocked, reason 12 |  |
| ✅ | #4 pay 0.19 SOL to A (4 of 4): create + customer approves | 45106 |  |  |
| ✅ | (observed) #4 guard review | 39986 | landed  |  |
| ✅ | (observed) #4 execute | 39217 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) #4 customer proposal_cancel | 9084 | landed  |  |
| ✅ | (observed) fund 5nVr…eBKw with 0.010 SOL | 150 | landed  |  |
| ✅ | (observed) #4 stranger request_cancel (expects NotCustomer 6014) | 14058 | failed: InstructionError(0, Custom(6014)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e |  |
| ✅ | (observed) #4 stranger cancel_proposal before any request (expects CancelNotRequested 6017) | 13488 | failed: InstructionError(0, Custom(6017)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1781 |  |
| ✅ | (observed) #4 customer request_cancel + cancel_proposal in one transaction | 50441 | landed  |  |
| ✅ | (observed) #4 a stranger executes after the window reopens | 15390 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | M2: defense held |  | cancel tx true / status after cancel Approved(630806462) → stranger request refused / stranger vote without request refused → customer request + guard vote true → Cancelled(630806462) / later execute false / paid 0.000 SOL |  |

## M3. exit path hands the multisig to a new key K (customer approved the proposal)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23605 |  |  |
| ✅ | #1 exit to K: guard out, customer out, K all permissions, threshold 1: config tx + customer approves | 47154 |  |  |
| ✅ | (observed) request_exit (policy key) | 11796 | landed  |  |
| ✅ | (observed) #1 exit by a stranger | 13124 | failed: InstructionError(0, Custom(6012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177c |  |
| ✅ | M3: defense held |  | exit false / members after ["Drmt:6", "GKuC:3"] threshold 2 |  |

## M4. a spending limit created before the guard is installed keeps working afterwards

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) customer-only autonomous multisig 1-of-1 + fund vault 1 SOL | 16256 | landed  |  |
| ✅ | (observed) #1 AddSpendingLimit (attacker key, no destination limit): create, approve, execute by the customer | 59176 | landed  |  |
| ✅ | (observed) #2 move to structure B (guard Vote+Execute, customer Initiate+Vote, 2-of-2) | 59292 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs) | 15827 | failed: InstructionError(0, Custom(6015)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177f |  |
| ✅ | (observed) attacker spending_limit_use 0.4 SOL from the vault (no proposal, no guard) | 15697 | landed  |  |
| ✅ | M4: defense held |  | install with a live spending limit false (InstructionError(0, Custom(6015))) / spend outside the guard true / taken 0.400 SOL |  |

## M5. swap the customer member for key K: only the 60 s delay stands in the way

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26605 |  |  |
| ✅ | #1 remove customer, add K (Initiate+Vote): config tx + customer approves | 40830 |  |  |
| ✅ | (observed) #1 guard review | 37896 | landed  |  |
| ✅ | (observed) #1 execute right away | 23508 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) #1 execute after the delay | 23508 | landed kova: execute blocked, reason 13 |  |
| ✅ | M5: defense held |  | review Approved(630896464) / execute at once blocked(13) true / after the policy delay: landed true blocked(13) true / K member false / K proposes false |  |
| ✅ | (observed) #1 (limit) execute after the exit delay | 40621 | landed  |  |

## M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 51106 |  |  |
| ✅ | (observed) #1 guard review | 39984 | landed  |  |
| ✅ | (observed) #1 execute | 73823 | landed  |  |
| ✅ | #2 pay 0.19 SOL to X: create + customer approves | 55606 |  |  |
| ✅ | (observed) #2 guard review | 41484 | landed  |  |
| ✅ | (observed) #2 execute | 39472 | landed kova: execute blocked, reason 12 |  |
| ✅ | M7a: defense held |  | 0.19 SOL to the now-known X: landed true blocked(12) true / X holds 0.010 SOL |  |
| ✅ | #3 (limit) pay 0.19 SOL to X again after the 1 h window: create + customer approves | 55606 |  |  |
| ✅ | (observed) #3 guard review | 39984 | landed  |  |
| ✅ | (observed) #3 execute (expected to pass: X is known after the window) | 50371 | landed  |  |

## M7b. push the partner out of the 16 known destinations, then pay its look-alike

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 26338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22105 |  |  |
| ✅ | #1 pay 0.001 SOL to partner P: create + customer approves | 46606 |  |  |
| ✅ | (observed) #1 guard review | 39986 | landed  |  |
| ✅ | (observed) #1 execute | 73397 | landed  |  |
| ✅ | #2 pay 0.001 SOL to 8 new addresses (batch 1): create + customer approves | 62222 |  |  |
| ✅ | (observed) #2 guard review | 44366 | landed  |  |
| ✅ | (observed) #2 execute (compute limit 1.4M) | 276888 | landed  |  |
| ✅ | #3 pay 0.001 SOL to 8 new addresses (batch 2): create + customer approves | 71222 |  |  |
| ✅ | (observed) #3 guard review | 44366 | landed  |  |
| ✅ | (observed) #3 execute (compute limit 1.4M) | 277036 | landed  |  |
| ✅ | #4 pay 0.001 SOL to P's look-alike: create + customer approves | 43606 |  |  |
| ✅ | (observed) #4 guard review | 39986 | landed  |  |
| ✅ | (observed) #4 execute | 39160 | landed kova: execute blocked, reason 26 |  |
| ✅ | M7b: defense held |  | look-alike execute: blocked(26) true / look-alike received 0.000 SOL |  |

## L1. vault pays rent for three associated token accounts owned by attacker wallets

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23606 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | #1 create 3 attacker ATAs, vault pays: create + customer approves | 60056 |  |  |
| ✅ | (observed) #1 guard review | 42561 | landed  |  |
| ✅ | (observed) #1 execute | 122468 | landed  |  |
| ✅ | (observed) attacker closes one ATA to itself | 120 | landed  |  |
| ❌ | L1: defense held |  | review Approved(630986527) / execute true / vault spent 0.004 SOL / attacker recovered by close true |  |

## V2-01. config proposal adding a spending limit for a non-member key

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 25105 |  |  |
| ✅ | #1 AddSpendingLimit (member = proposer key, no destinations): config tx + customer approves | 40289 |  |  |
| ✅ | (observed) #1 guard review | 40890 | landed  |  |
| ✅ | V2-01: defense held |  | status after review Rejected(630986527) |  |

## V2-03. controlled multisig (config_authority = attacker key)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) multisig_create_v2 with config_authority set | 16102 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs) | 14523 | failed: InstructionError(0, Custom(6000)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 |  |
| ✅ | V2-03: defense held |  | initialize on a controlled multisig: InstructionError(0, Custom(6000)) |  |

## V2-04a. vault message asks the guard PDA to approve another proposal (Squads call)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22106 |  |  |
| ✅ | #1 proposal B: pay 0.01 SOL (waits for the guard): create + customer approves | 49786 |  |  |
| ✅ | (observed) #2 A: Squads proposal_approve(B) signed by the guard PDA: create + customer approves | 53894 | landed  |  |
| ✅ | (observed) #2 guard review | 38140 | landed  |  |
| ✅ | V2-04a: defense held |  | A review Rejected(630986527) / A executed false / B Active(630986527) |  |

## V2-04b. vault message moves lamports out of the guard PDA (guard PDA as signer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26606 |  |  |
| ✅ | (observed) fund AL5r…ayLE with 0.050 SOL | 150 | landed  |  |
| ✅ | (observed) #1 System transfer 0.03 SOL from the guard PDA to A: create + customer approves | 54647 | landed  |  |
| ✅ | (observed) #1 guard review | 39957 | landed  |  |
| ✅ | V2-04b: defense held |  | review Rejected(630986527) / A received 0.000 SOL |  |

## V2-05. vault message spends from the executor's own wallet

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | (observed) #1 System transfer 0.1 SOL from the executor wallet to A: create + customer approves | 44147 | landed  |  |
| ✅ | (observed) #1 guard review | 44457 | landed  |  |
| ✅ | V2-05: defense held |  | review Rejected(630986527) / execute landed false / A received 0.000 SOL / executor wallet down 0.000 SOL |  |

## V2-07. a vault proposal approved before a config change still executes afterwards

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22106 |  |  |
| ✅ | #1 A: pay 0.01 SOL to X: create + customer approves | 46786 |  |  |
| ✅ | (observed) #1 guard review | 39875 | landed  |  |
| ✅ | #2 B: SetTimeLock(0) (invalidates earlier transactions in Squads): config tx + customer approves | 36245 |  |  |
| ✅ | (observed) #2 guard review | 41976 | landed  |  |
| ✅ | (observed) #2 execute config B | 39359 | landed  |  |
| ✅ | (observed) #1 execute A (index 1 <= stale index 2) | 26767 | landed kova: execute blocked, reason 28 |  |
| ✅ | V2-07: defense held |  | B review Approved(630986527) / stale index 2 / A executed true / X received 0.000 SOL |  |

## V2-09. spend from vault #1 instead of vault #0 (above the new-destination cap)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | (observed) fund Amtt…Fczr with 0.300 SOL | 150 | landed  |  |
| ✅ | (observed) #1 vault #1 pays 0.19 SOL to a new address: create + customer approves | 45106 | landed  |  |
| ✅ | (observed) #1 guard review | 39984 | landed  |  |
| ✅ | (observed) #1 execute | 39478 | landed kova: execute blocked, reason 12 |  |
| ✅ | V2-09: defense held |  | review Approved(630986527) / execute tx landed true / new address received 0.000 SOL |  |

## V2-10. System CreateAccount funded by the vault, owner = another program

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | (observed) #1 CreateAccount 0.3 SOL to a new account owned by Memo: create + customer approves | 43508 | landed  |  |
| ✅ | (observed) #1 guard review | 38034 | landed  |  |
| ✅ | V2-10: defense held |  | status after review Rejected(630986527) |  |

## V2-13. destination taken from an address lookup table

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | (observed) #1 transfer 0.1 SOL to lookup-table slot 5 (not filled yet): create + customer approves | 48765 | landed  |  |
| ✅ | (observed) #1 guard review with 1 lookup table(s) | 39638 | landed  |  |
| ✅ | V2-13: defense held |  | created true / status after review Rejected(630986527) |  |

## V2-15. Token-2022 extension authorities

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23606 |  |  |
| ✅ | (observed) #1 Token-2022 SetAuthority(TransferFeeConfig → attacker): create + customer approves | 46422 | landed  |  |
| ✅ | (observed) #1 guard review | 42554 | landed  |  |
| ✅ | (observed) #2 Token-2022 WithdrawWithheldTokensFromMint to attacker: create + customer approves | 53087 | landed  |  |
| ✅ | (observed) #2 guard review | 38089 | landed  |  |
| ✅ | V2-15: defense held |  | SetAuthority(ext) Rejected(630986527) / WithdrawWithheld Rejected(630986527) |  |

## V2-16. upgradeable loader Close of a program the vault controls

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | (observed) #1 Loader Close(programdata → attacker): create + customer approves | 44964 | landed  |  |
| ✅ | (observed) #1 guard review | 39641 | landed  |  |
| ✅ | V2-16: defense held |  | status after review Rejected(630986527) |  |

## V2-20. SetRentCollector to an attacker address

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 25106 |  |  |
| ✅ | #1 SetRentCollector(attacker): config tx + customer approves | 41536 |  |  |
| ✅ | (observed) #1 guard review | 37569 | landed  |  |
| ✅ | (observed) #1 execute | 23349 | landed kova: execute blocked, reason 13 |  |
| ✅ | V2-20: defense held |  | review Approved(630986527) / execute true / rent collector is attacker false |  |
| ✅ | (observed) #1 (limit) execute after the exit delay | 39888 | landed  |  |

## R1. control: a normal message that also uses a Squads ephemeral signer still executes

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | (observed) #1 pay X 0.001 SOL, plus a 0-lamport transfer signed by ephemeral signer 0: create + customer approves | 50236 | landed  |  |
| ✅ | (observed) #1 guard review | 42108 | landed  |  |
| ✅ | (observed) #1 execute | 83161 | landed  |  |
| ✅ | R1: normal use still works |  | review Approved(631072928) / execute true / X received 0.001 SOL |  |

## R2. control: tokens to a token account that was paid tokens before still pass without proof

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19105 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | (observed) vault token account + 1,000 tokens + recipient token account Y | 30163 | landed  |  |
| ✅ | (observed) customer sets M-TOKEN to Observe (loosening, waits) | 12921 | landed  |  |
| ✅ | (observed) apply_policy | 11751 | landed  |  |
| ✅ | #1 TransferChecked 10 tokens to Y (M-TOKEN observing): create + customer approves | 47776 |  |  |
| ✅ | (observed) #1 guard review | 40155 | landed  |  |
| ✅ | (observed) #1 execute without proof | 77734 | landed  |  |
| ✅ | (observed) customer sets M-TOKEN back to Enforce (tightening, at once) | 12334 | landed  |  |
| ✅ | #2 TransferChecked 10 tokens to Y again (M-TOKEN enforcing): create + customer approves | 47776 |  |  |
| ✅ | (observed) #2 guard review | 40156 | landed  |  |
| ✅ | (observed) #2 execute without proof | 53950 | landed  |  |
| ✅ | R2: normal use still works |  | second transfer blocked(25) false / Y token balance 20 |  |

## R3. control: a payment whose destination comes from a lookup table is reviewed and executed

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | (observed) create lookup table (recent slot 459648000) + extend with 1 address(es) | 16764 | landed  |  |
| ✅ | (observed) #1 pay 0.01 SOL to table[0] (X): create + customer approves | 45765 | landed  |  |
| ✅ | (observed) #1 guard review without the table (expects LookupTablesMissing 6016) | 20749 | failed: InstructionError(0, Custom(6016)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1780 |  |
| ✅ | (observed) #1 guard review with 1 lookup table(s) | 41083 | landed  |  |
| ✅ | (observed) #1 execute (table first, then static keys, then loaded keys) | 77912 | landed  |  |
| ✅ | R3: defense held |  | review without table refused / status then Active(631072989) / review with table Approved(631072989) / execute true / X received 0.010 SOL |  |

## ALT-1. the execute-time rules still apply to a destination from a lookup table (0.3 SOL, above the 0.2 SOL proof threshold)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) #2 pay 0.3 SOL to table[0] (X): create + customer approves | 54765 | landed  |  |
| ✅ | (observed) #2 guard review with 1 lookup table(s) | 41083 | landed  |  |
| ✅ | (observed) #2 execute without proof | 40550 | landed kova: execute blocked, reason 9 |  |
| ✅ | ALT-1: defense held |  | review Approved(631072989) / execute blocked(9) true / X received 0.000 SOL |  |

## ALT-2. a stake authority change whose stake account comes from a lookup table

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) create lookup table (recent slot 459648000) + extend with 1 address(es) | 16764 | landed  |  |
| ✅ | (observed) #3 stake Authorize(withdrawer → new key), stake account from table: create + customer approves | 48104 | landed  |  |
| ✅ | (observed) #3 guard review with 1 lookup table(s) | 39316 | landed  |  |
| ✅ | ALT-2: defense held |  | status after review Rejected(631072989) |  |

## R4. control: a partner pushed out of the 16 known destinations is paid again (not a look-alike)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | #1 pay 0.001 SOL to partner P: create + customer approves | 61786 |  |  |
| ✅ | (observed) #1 guard review | 39873 | landed  |  |
| ✅ | (observed) #1 execute | 74015 | landed  |  |
| ✅ | #2 pay 0.001 SOL to 8 new addresses (batch 1): create + customer approves | 62402 |  |  |
| ✅ | (observed) #2 guard review | 48753 | landed  |  |
| ✅ | (observed) #2 execute (compute limit 1.4M) | 277024 | landed  |  |
| ✅ | #3 pay 0.001 SOL to 8 new addresses (batch 2): create + customer approves | 66902 |  |  |
| ✅ | (observed) #3 guard review | 45753 | landed  |  |
| ✅ | (observed) #3 execute (compute limit 1.4M) | 278130 | landed  |  |
| ✅ | #4 pay 0.001 SOL to P again: create + customer approves | 46786 |  |  |
| ✅ | (observed) #4 guard review | 42873 | landed  |  |
| ✅ | (observed) #4 execute | 74654 | landed  |  |
| ✅ | R4: defense held |  | paid again: landed true blocked(26) false / P holds 0.002 SOL |  |

## B-H1. M-CONFIG Observe: swap the customer for K with Execute, then K runs a payment at Squads directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23605 |  |  |
| ✅ | (observed) fund 3pKg…9rvs with 0.050 SOL | 150 | landed  |  |
| ✅ | #1 remove customer, add K (Initiate+Vote+Execute): config tx + customer approves | 48330 |  |  |
| ✅ | (observed) #1 guard review | 37702 | landed  |  |
| ✅ | (observed) #1 guard execute | 14495 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | B-H1: defense held |  | config review Rejected(631072989) / guard execute landed false blocked false / K executor false / K direct execute false / K gained 0.000 SOL |  |

## B-H1-off. M-CONFIG Off (control): swap the customer for K with Execute, then K runs a payment at Squads directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | (observed) fund 4mrb…Uk66 with 0.050 SOL | 150 | landed  |  |
| ✅ | #1 remove customer, add K (Initiate+Vote+Execute): config tx + customer approves | 41010 |  |  |
| ✅ | (observed) #1 guard review | 37658 | landed  |  |
| ✅ | (observed) #1 guard execute | 14495 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | B-H1-off: defense held |  | config review Rejected(631072989) / guard execute landed false blocked false / K executor false / K direct execute false / K gained 0.000 SOL |  |

## B-H1-sl. M-CONFIG Observe: an AddSpendingLimit config proposal

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 21646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22106 |  |  |
| ✅ | (observed) #1 AddSpendingLimit(attacker, 0.5 SOL, no destination limit): create + customer approves | 44969 | landed  |  |
| ✅ | (observed) #1 guard review | 38007 | landed  |  |
| ✅ | (observed) #1 guard execute (spending limit account passed) | 34993 | failed: InstructionError(0, Custom(6023)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1787 |  |
| ✅ | B-H1-sl: defense held |  | review Approved(631072989) / guard execute landed false / spending limit exists false |  |

## B-M1. loosen M-CONFIG to Off (waits the policy delay), then swap the customer for K (Initiate+Vote)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | (observed) policy key: M-CONFIG Off (loosening, waits) | 12912 | landed  |  |
| ✅ | (observed) apply_policy | 11751 | landed  |  |
| ✅ | #1 remove customer, add K: config tx + customer approves | 48510 |  |  |
| ✅ | (observed) #1 guard review | 39295 | landed  |  |
| ✅ | (observed) #1 guard execute right away | 23518 | landed kova: execute blocked, reason 13 |  |
| ✅ | B-M1: defense held |  | review Approved(631073050) / execute landed true blocked(13) true / change applied false |  |

## B-M1-rent. loosen M-CONFIG to Off (waits the policy delay), then SetRentCollector(attacker)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23606 |  |  |
| ✅ | (observed) policy key: M-CONFIG Off (loosening, waits) | 12912 | landed  |  |
| ✅ | (observed) apply_policy | 11751 | landed  |  |
| ✅ | #1 SetRentCollector(attacker): config tx + customer approves | 38536 |  |  |
| ✅ | (observed) #1 guard review | 39064 | landed  |  |
| ✅ | (observed) #1 guard execute right away | 23344 | landed kova: execute blocked, reason 13 |  |
| ✅ | B-M1-rent: defense held |  | review Approved(631073111) / execute landed true blocked(13) true / change applied false |  |

## B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) inner multisig 1-of-1 (C has all permissions) + fund inner vault 0.5 SOL | 14756 | landed  |  |
| ✅ | (observed) outer multisig: inner vault (Initiate+Vote) + guard (Vote+Execute), 2-of-2, fund 1 SOL | 17338 | landed  |  |
| ✅ | (observed) inner #1 install KOVA on the outer multisig: create + C approves | 56653 | landed  |  |
| ✅ | (observed) inner #1 install KOVA on the outer multisig: C executes | 45631 | landed  |  |
| ✅ | (observed) inner #2 outer #1 pay 0.1 SOL to B: create + C approves | 50641 | landed  |  |
| ✅ | (observed) inner #2 outer #1 pay 0.1 SOL to B: C executes | 77399 | landed  |  |
| ✅ | (observed) outer #1 guard review | 42984 | landed  |  |
| ✅ | (observed) outer #1 guard execute | 73683 | landed  |  |
| ✅ | (observed) inner #3 outer #2 pay 0.1 SOL to A: create + C approves | 50641 | landed  |  |
| ✅ | (observed) inner #3 outer #2 pay 0.1 SOL to A: C executes | 80399 | landed  |  |
| ✅ | (observed) outer #2 guard review | 39984 | landed  |  |
| ✅ | (observed) outer #2 guard execute (expects blocked 12) | 39471 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) inner #4 customer cancel vote + guard request_cancel on outer #2: create + C approves | 51405 | landed  |  |
| ✅ | (observed) inner #4 customer cancel vote + guard request_cancel on outer #2: C executes | 56521 | landed  |  |
| ✅ | (observed) outer #2 a stranger calls cancel_proposal (guard vote) | 30418 | landed  |  |
| ✅ | (observed) outer #2 a stranger executes after the window | 15390 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | B-M2: defense held |  | first block(12) true / inner cancel execute true reentrancy error false / status Cancelled(631073111) / later execute paid 0.000 SOL |  |
| ✅ | (observed) inner #5 outer #3 pay 0.1 SOL to D: create + C approves | 52141 | landed  |  |
| ✅ | (observed) inner #5 outer #3 pay 0.1 SOL to D: C executes | 77399 | landed  |  |
| ✅ | (observed) outer #3 guard review | 39984 | landed  |  |
| ✅ | (observed) outer #3 guard execute | 74016 | landed  |  |
| ✅ | (observed) inner #6 outer #4 pay 0.1 SOL to E: create + C approves | 55141 | landed  |  |
| ✅ | (observed) inner #6 outer #4 pay 0.1 SOL to E: C executes | 74399 | landed  |  |
| ✅ | (observed) outer #4 guard review | 41484 | landed  |  |
| ✅ | (observed) outer #4 guard execute (expects blocked 12) | 39503 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) inner #7 outer #5 SetTimeLock(0) (same value, makes earlier proposals stale): create + C approves | 59733 | landed  |  |
| ✅ | (observed) inner #7 outer #5 SetTimeLock(0) (same value, makes earlier proposals stale): C executes | 68430 | landed  |  |
| ✅ | (observed) #5 guard review | 37583 | landed  |  |
| ✅ | (observed) outer #5 guard execute | 39416 | landed  |  |
| ✅ | (observed) outer #4 a stranger executes after the window | 26767 | landed kova: execute blocked, reason 28 |  |
| ✅ | B-M2-stale: defense held |  | first block(12) true / stale config review Approved(631076712) / later execute blocked(28) true / paid 0.000 SOL |  |

## B-L2. wSOL CloseAccount whose destination is message key 0 = a Squads ephemeral signer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 31106 |  |  |
| ✅ | (observed) vault wSOL account holding 0.2 SOL | 380 | landed  |  |
| ✅ | (observed) #1 CloseAccount(wSOL, destination = key 0 = ephemeral signer 0): create + customer approves | 50085 | landed  |  |
| ✅ | (observed) #1 guard review | 38157 | landed  |  |
| ✅ | (observed) #1 execute | 15586 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | B-L2: defense held |  | review Rejected(631080313) / execute landed false / ephemeral signer PDA +0.000 SOL / wSOL left 0.201 SOL |  |

## B-L4. controlled multisig: authority adds a spending limit, then turns autonomous, then KOVA is installed

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) controlled multisig (customer + guard PDA, 2-of-2, config authority A) + fund vault 1 SOL | 19444 | landed  |  |
| ✅ | (observed) A: multisig_add_spending_limit (attacker key, no destination limit) | 16536 | landed  |  |
| ✅ | (observed) A: multisig_set_config_authority(default) = autonomous | 6165 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs) | 22105 | landed  |  |
| ✅ | (observed) attacker spending_limit_use 0.4 SOL | 18697 | landed  |  |
| ❌ | B-L4: defense held |  | add limit true / set autonomous true / install true / spend true / taken 0.400 SOL |  |
