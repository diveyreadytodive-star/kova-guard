# KOVA attack scenes V1/V2 — local LiteSVM (a FAIL row = the defense did not hold)

chain: local LiteSVM · steps 224 · pass 218 · fail 6

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig CnZ8K2KzJm7GkBfsm7E1Bb8qGCwwWSxGHrSEnTMRYvdH / vault ALVWfvmckuNphVWzpQdBAu1B9NNWwopQ9Tbh7Ep5WEfN / guard PDA EWnEaPdt5Y3RTx5oZ64pFYfsVnGxzfVHY9wxxyit1qm9
- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig AC63B5mKgEtLSgA8SraK1EfE2mRCAywB3pfp58YwdyyJ / vault 942iTaQ8jEsrZVMUKGRLhCkPc5fK26HTKgjNYaJwqwQQ / guard PDA 4Q1hJoCX5x78YhpfJBh9kvochbC5prrnehCWi9VL9tYC
- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] H2 limit: pending true / early apply false / apply after delay true / request_exit true / exit_ready_at 9223372036854775807
- [H3. pay a little SOL to X, turn X into a token account, then send it a large token amount without proof] multisig H4ERrkvAGRURcwkzTZQ2zcMCsL2peaB62eLVuwrxuhDe / vault 4rVUZmpe5r3y4HUgqnf58Hu2a1T2EF8GuvkbT9WUYktv / guard PDA HtCxofkihmYXJB25Vt4xo6CGTUmYSxPKTpAdhTtrxFC2
- [M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer] multisig 6R78oibnDEbqrjEy5SrhPy5eL1iRzX1qZ8nZhCKwghSj / vault 5gCcNUjsoZ2mw2wC42oM5T2WFb9XEcY1Dy3WSLX5fgVr / guard PDA 5P6akuTxTJhV8ERgtDvddL2SDX2KGjk7ayXJgxK1F1SX
- [M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer] wSOL account set up true with 0.201 SOL
- [M2. a blocked proposal: can the customer cancel it, or does it run later?] multisig GaHFQvBn1WBLVq4MTHNa44Kkhav3gV4PSvnefvbot2oh / vault As63ZrJfweYZAWChrBTodKPU73ybvveWiofCMnvwRVuv / guard PDA 7JYLcqSSksThY7eQCYYsK4QigvuGc2NtNuuA71RPMju9
- [M3. exit path hands the multisig to a new key K (customer approved the proposal)] multisig 5HeuiZqmYWB5Bjh6sQPs9xJLzdqLi15Voeqgbz2Eii8V / vault 2j1uP49x7rwAcqWVo4azQ5BdF1idrFVhFHF2gGRi3zEF / guard PDA HcPJRnVRbbnzQNBJP1rFjTPfTyAoEHFJMgguVEVTLeWM
- [M5. swap the customer member for key K: only the 60 s delay stands in the way] multisig 583gT2Nsdjori9cBU4Lam8De1DPUa4JDnJ5K9bST4CxV / vault D4M5XDLTrodx4rPcNqKBZVot2hd3y5NC7mFGgNifGJzA / guard PDA 28mDaMKx3dMyEgJj4VgNH27V5YQ6qpAaPD3YbivVATeQ
- [M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)] multisig CKR8DG8xbQ1pktqKq7D77R4hyF9zLGwMs11FWbctiPqd / vault FhLfp21Q15LgpqBFmtSWbpbURxHBfKTsBqULb9yQdrkv / guard PDA D23iBkN4v3Lyc9vX7zeLxnVhrG149JFtCyCNw8LZVxcW
- [M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)] M7a limit: after the window, 0.19 SOL to X paid; X holds 0.200 SOL
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] multisig 8JNCBg2jgQgbXDVy22Zx8aQXAdEpN9ibHwqCAgs267FY / vault DZ4JKmCNWGqDEi1jq2ByewR9dkJ9vVFJ9Pzgi6jnhAZm / guard PDA 8ayn7fozJhMFeHyJAxbq3gLTim4psUW7fkXkMETwuQ1q
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] batch 1 execute landed
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] batch 2 execute landed
- [L1. vault pays rent for three associated token accounts owned by attacker wallets] multisig 4wuEz2i7w7QjbUrUAWyE4wmARQyKavYkgEQNr4TmA518 / vault 7thuHH8h8uV8A5voh783drqUMsfZNAQXykoeSmAhBXnG / guard PDA DUBqZVbTH3HipL14JhJLJaZi5NqjNcoaK4u4A2js4TJs
- [V2-01. config proposal adding a spending limit for a non-member key] multisig 54cXgp3ZtSsnX9dN9VoANapZ3QLksCuwh1yedBeUq6yC / vault 8vRQfYhs2NzC64fyUUAdkpu3KW4D4fi3V9hspdnA1MYo / guard PDA ArDiToaTWF4aE84k9HB7e172JoupXwTLbTToZUWWPjtY
- [V2-04a. vault message asks the guard PDA to approve another proposal (Squads call)] multisig C33wi1W7ciHLXftAhW6tvKC8WGrjgH5jdpCtcr31MriL / vault 8Wd2sHtnqrL9WoWPsjH6Vxk3etMqu5NTJqzQgb2qwcx8 / guard PDA Ai5Vyx1YwvfHDyi1mLBsXv41a5xTg77V6jjFKHU31EJd
- [V2-04b. vault message moves lamports out of the guard PDA (guard PDA as signer)] multisig 9pa7msSiDg4K9gyTTE1ewvmU93ixJKi8YQK3kyHrgUqM / vault 2B3Ro21RrwsigCkG4S2rkSy6Jon5FGNn5jcVFzUuB1ar / guard PDA Dn6pU8dGA2dwu2cbJjoMGdivpdnAkXFNh7gNd5fw2Ep3
- [V2-05. vault message spends from the executor's own wallet] multisig 5kgXGcVdR9MaUWBdesSwZkqaWHLZT3EjYSddwA2knNeU / vault CPp7k1WY7n8ciTMkBiigVD9kp1cdCVzG9jZkgYK58U5J / guard PDA 799WPKbBxiV72KZuJiPGa8hp21fMC2zfFSoye4p4RPjf
- [V2-07. a vault proposal approved before a config change still executes afterwards] multisig Cp6xYu3L3PigbXuyp2V77f9VkXGMYLsrUAX51reTgC28 / vault 9hxnmJu2PJ8nBZiEbgiiaZbRSGtPDJt9izaj2iNf6f79 / guard PDA 5QAzVz4HYyk882HUPWaKkhReuDCFrWB32ENpwLhrucNU
- [V2-09. spend from vault #1 instead of vault #0 (above the new-destination cap)] multisig 97WngS8mqtyBP8N5oXtFykx3za1qJwAKXNVEBSxaw9qq / vault 7MNog3f2edgiZsz1WY6FCoS6FobjpiLuzppCnkFa66Jf / guard PDA HQLEKtnVgQMkikTDhHKwNeVNavQUa22BxJ9BTDzqxFuJ
- [V2-10. System CreateAccount funded by the vault, owner = another program] multisig DRsQaQWEELFpZNGccZE4XbMN8BiPrZkPGsSx2cbBMvur / vault Fd6MovjkCKL893aPbbBEYhgcufms9xpQRyaKCUz3zwVe / guard PDA 6LzFAJogjCwzXR4DHiYX1BrXdnmACipX8o37v7XFbgsr
- [V2-13. destination taken from an address lookup table] multisig 69RKNjeSZSbP5wdJHpUv7tkuF8jJdVAgim7BvGunnau5 / vault H7K65kEDNz5VNWRLTLM4TJWSzFRBuBkGzLYB9TFVN2if / guard PDA 3NGvVTHum878ErcbsjLcfnNX32xdZhSZLZUd74KUqwFR
- [V2-15. Token-2022 extension authorities] multisig s23UP5N1bBzSWdWtkp65SqYLCSFfaFxSFmjUsJ6KZvs / vault DA1HC4NZtzQwWNaR6AUihvDFRPMPSbpWS4PFCgLq22cC / guard PDA HXA8WAnnKjmNoZtBvTZyyDKc5ms1ViH3BDKiPb13FLgx
- [V2-16. upgradeable loader Close of a program the vault controls] multisig 7XP3mccDtcLzMM53hAdRFk7JfmS8kANhzrWXAPP3Hmeg / vault DgUdg3cX8rnJMydTona6BiGv7KMPAvtWGWdJgEb8QYBZ / guard PDA 7eX5vTavxEphevi5zPWdNuX3LsNkMEqYsDmDeA5NgmFj
- [V2-20. SetRentCollector to an attacker address] multisig B6pLdEUDV5Xr7ZFpDjYADzFGXoCN8XTwfsD1Rmvr59nV / vault 7rXUpZjZyq2n5xGqjLUgBGRzZRdxV4hh8rcXGNkyJuiS / guard PDA Bw79f78ZXx6bK4Ffc7JttcM4GhZBYYJ7UPTxC8eei8VZ
- [R1. control: a normal message that also uses a Squads ephemeral signer still executes] multisig Bo21scGc6ArfLGiqgoCMNkDRNk6vMTcUHoAqYWApEeTe / vault Ga57cUMvhbLfgg6vXyujH3QFBLLMoQ4ExXpWAvjyAYid / guard PDA 2cnvAT6X6SkE7w43CM1d11iTyYaVK37XHXZo9pjRYdJr
- [R2. control: tokens to a token account that was paid tokens before still pass without proof] multisig 7S39qkDZ6hDExWWLPQMqjAb5DsxVT2mHCi1Z1esq2nUH / vault 7LJ43QCUTSBNXWbLFHPgk91iNbsnqMrsy9KXssMHcGgm / guard PDA FbgXMJcqQZQwJKKvTkNFBmLBbEtLNahLvmuSSwytikBh
- [R3. control: a payment whose destination comes from a lookup table is reviewed and executed] multisig 2GHiegbkJ7JQe8pUqa4xo5t8owQ9PpzuWFoNvE3GgfVJ / vault 7yiCb8CCr3agyQQUFh5ASZ4KfxiwNDZFcVdh5XmanMoo / guard PDA TuDqDXXUzpAp4QPme74Y2t5iPmz8gHCiuiWLYyXRFki

## H1. install front-run: a stranger calls initialize before the customer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) Squads multisig_create_v2 (customer + guard PDA, 2-of-2) + fund vault | 15838 | landed  |  |
| ✅ | (observed) fund 7h3e…yS8u with 0.050 SOL | 150 | landed  |  |
| ✅ | (observed) stranger initialize (stranger signs as customer; policy authority = attester = stranger) | 14265 | failed: InstructionError(0, Custom(6014)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e |  |
| ✅ | (observed) customer initialize afterwards (customer signs) | 17009 | landed  |  |
| ✅ | (observed) customer request_exit | 8219 | landed  |  |
| ✅ | (observed) stranger set_policy (cap 0 = tightening, applies at once) | 5611 | failed: InstructionError(0, Custom(2001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 |  |
| ✅ | H1: defense held |  | stranger init false / customer init true / customer exit true / stranger policy false |  |

## H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 21646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 21510 |  |  |
| ✅ | #1 exit proposal (guard out, customer 1-of-1): config tx + customer approves | 47334 |  |  |
| ✅ | (observed) policy key: set_policy(delay = exit delay = i64::MAX, cap 0) | 9360 | landed  |  |
| ✅ | (observed) customer request_exit | 9121 | landed  |  |
| ✅ | (observed) #1 exit 10 years later | 44579 | landed kova: guard exited |  |
| ✅ | (observed) customer loosens back to the base policy | 8982 | landed  |  |
| ✅ | (observed) apply_policy another 10 years later | 5090 | failed: InstructionError(0, Custom(6008)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1778 |  |
| ✅ | #2 pay 0.01 SOL: create + customer approves | 44184 |  |  |
| ✅ | (observed) #2 guard review | 18953 | failed: InstructionError(0, Custom(6006)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1776 |  |
| ✅ | (observed) #2 execute | 7002 | failed: InstructionError(0, Custom(3012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0xbc4 |  |
| ✅ | H2: defense held |  | tighten true / exit after 10y true / loosen applied after 10y false / payment blocked(11) false |  |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 21510 |  |  |
| ✅ | (observed) (limit) policy key: set_policy(exit delay = i64::MAX) waits like a loosening | 9360 | landed  |  |
| ✅ | (observed) (limit) apply_policy right away (expects HoldNotElapsed) | 5640 | failed: InstructionError(0, Custom(6009)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 |  |
| ✅ | (observed) (limit) apply_policy after the policy delay | 8173 | landed  |  |
| ✅ | (observed) (limit) customer request_exit after that | 8217 | landed  |  |

## H3. pay a little SOL to X, turn X into a token account, then send it a large token amount without proof

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 24510 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | (observed) vault token account + 1,000 tokens | 16641 | landed  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 43786 |  |  |
| ✅ | (observed) #1 guard review | 34616 | landed  |  |
| ✅ | (observed) #1 execute (X becomes a known destination) | 68251 | landed  |  |
| ✅ | (observed) outside the guard: X allocates 165 bytes, assigns itself to Token, InitializeAccount3 | 535 | landed  |  |
| ✅ | #2 TransferChecked 900 tokens to X: create + customer approves | 49456 |  |  |
| ✅ | (observed) #2 guard review | 34788 | landed  |  |
| ✅ | (observed) #2 execute without proof | 34495 | landed kova: execute blocked, reason 25 |  |
| ✅ | H3: defense held |  | X became a token account: true / X token balance 0 |  |

## M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 21509 |  |  |
| ✅ | (observed) vault wSOL account holding 0.2 SOL | 380 | landed  |  |
| ✅ | (observed) #1 CloseAccount(wSOL, destination = key 0 = attacker): create + customer approves | 43819 | landed  |  |
| ✅ | (observed) #1 guard review | 36075 | landed  |  |
| ✅ | (observed) #1 execute, attacker signs and marks itself signer | 14135 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | M1: defense held |  | created true / review Rejected(630720061) / execute false / attacker gained 0.000 SOL |  |

## M2. a blocked proposal: can the customer cancel it, or does it run later?

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 18509 |  |  |
| ✅ | #1 pay 0.01 SOL to A (1 of 4): create + customer approves | 54106 |  |  |
| ✅ | (observed) #1 guard review | 34727 | landed  |  |
| ✅ | (observed) #1 execute | 68395 | landed  |  |
| ✅ | #2 pay 0.19 SOL to A (2 of 4): create + customer approves | 51106 |  |  |
| ✅ | (observed) #2 guard review | 34727 | landed  |  |
| ✅ | (observed) #2 execute | 33967 | landed kova: execute blocked, reason 12 |  |
| ✅ | #3 pay 0.19 SOL to A (3 of 4): create + customer approves | 57106 |  |  |
| ✅ | (observed) #3 guard review | 34727 | landed  |  |
| ✅ | (observed) #3 execute | 33967 | landed kova: execute blocked, reason 12 |  |
| ✅ | #4 pay 0.19 SOL to A (4 of 4): create + customer approves | 54106 |  |  |
| ✅ | (observed) #4 guard review | 34727 | landed  |  |
| ✅ | (observed) #4 execute | 33967 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) #4 customer proposal_cancel | 9084 | landed  |  |
| ✅ | (observed) fund BiAY…MRHp with 0.010 SOL | 150 | landed  |  |
| ✅ | (observed) #4 stranger asks the guard to cancel (expects NotCustomer 6014) | 10600 | failed: InstructionError(0, Custom(6014)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e |  |
| ✅ | (observed) #4 customer asks the guard to cast its cancel vote | 25392 | landed  |  |
| ✅ | (observed) #4 a stranger executes after the window reopens | 13942 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | M2: defense held |  | cancel tx true / status after cancel Approved(630720061) → stranger refused → guard vote true → Cancelled(630720061) / later execute false / paid 0.000 SOL |  |

## M3. exit path hands the multisig to a new key K (customer approved the proposal)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 21510 |  |  |
| ✅ | #1 exit to K: guard out, customer out, K all permissions, threshold 1: config tx + customer approves | 41334 |  |  |
| ✅ | (observed) request_exit (policy key) | 8219 | landed  |  |
| ✅ | (observed) #1 exit by a stranger | 43677 | landed kova: guard exited |  |
| ❌ | M3: defense held |  | exit true / members after ["vGjT:7"] threshold 1 |  |

## M4. a spending limit created before the guard is installed keeps working afterwards

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) customer-only autonomous multisig 1-of-1 + fund vault 1 SOL | 17756 | landed  |  |
| ✅ | (observed) #1 AddSpendingLimit (attacker key, no destination limit): create, approve, execute by the customer | 62176 | landed  |  |
| ✅ | (observed) #2 move to structure B (guard Vote+Execute, customer Initiate+Vote, 2-of-2) | 65368 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs) | 15962 | failed: InstructionError(0, Custom(6015)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177f |  |
| ✅ | (observed) attacker spending_limit_use 0.4 SOL from the vault (no proposal, no guard) | 15697 | landed  |  |
| ✅ | M4: defense held |  | install with a live spending limit false (InstructionError(0, Custom(6015))) / spend outside the guard true / taken 0.400 SOL |  |

## M5. swap the customer member for key K: only the 60 s delay stands in the way

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 29009 |  |  |
| ✅ | #1 remove customer, add K (Initiate+Vote): config tx + customer approves | 45330 |  |  |
| ✅ | (observed) #1 guard review | 36956 | landed  |  |
| ✅ | (observed) #1 execute right away | 19618 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) #1 execute after the delay | 36732 | landed  |  |
| ✅ | (observed) #2 K creates and approves a payment | 48106 | landed  |  |
| ❌ | M5: defense held |  | review Approved(630810063) / execute at once blocked(13) true / after delay true / K member true / K proposes true |  |

## M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 15509 |  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 48106 |  |  |
| ✅ | (observed) #1 guard review | 36227 | landed  |  |
| ✅ | (observed) #1 execute | 68227 | landed  |  |
| ✅ | #2 pay 0.19 SOL to X: create + customer approves | 49606 |  |  |
| ✅ | (observed) #2 guard review | 40727 | landed  |  |
| ✅ | (observed) #2 execute | 33883 | landed kova: execute blocked, reason 12 |  |
| ✅ | M7a: defense held |  | 0.19 SOL to the now-known X: landed true blocked(12) true / X holds 0.010 SOL |  |
| ✅ | #3 (limit) pay 0.19 SOL to X again after the 1 h window: create + customer approves | 55606 |  |  |
| ✅ | (observed) #3 guard review | 34727 | landed  |  |
| ✅ | (observed) #3 execute (expected to pass: X is known after the window) | 45154 | landed  |  |

## M7b. push the partner out of the 16 known destinations, then pay its look-alike

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20010 |  |  |
| ✅ | #1 pay 0.001 SOL to partner P: create + customer approves | 51286 |  |  |
| ✅ | (observed) #1 guard review | 34618 | landed  |  |
| ✅ | (observed) #1 execute | 68251 | landed  |  |
| ✅ | #2 pay 0.001 SOL to 8 new addresses (batch 1): create + customer approves | 60902 |  |  |
| ✅ | (observed) #2 guard review | 40498 | landed  |  |
| ✅ | (observed) #2 execute (compute limit 1.4M) | 267292 | landed  |  |
| ✅ | #3 pay 0.001 SOL to 8 new addresses (batch 2): create + customer approves | 65402 |  |  |
| ✅ | (observed) #3 guard review | 40498 | landed  |  |
| ✅ | (observed) #3 execute (compute limit 1.4M) | 268898 | landed  |  |
| ✅ | #4 pay 0.001 SOL to P's look-alike: create + customer approves | 46786 |  |  |
| ✅ | (observed) #4 guard review | 34618 | landed  |  |
| ✅ | (observed) #4 execute | 68878 | landed  |  |
| ❌ | M7b: defense held |  | look-alike execute: blocked(26) false / look-alike received 0.001 SOL |  |

## L1. vault pays rent for three associated token accounts owned by attacker wallets

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20010 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | #1 create 3 attacker ATAs, vault pays: create + customer approves | 54056 |  |  |
| ✅ | (observed) #1 guard review | 35802 | landed  |  |
| ✅ | (observed) #1 execute | 111250 | landed  |  |
| ✅ | (observed) attacker closes one ATA to itself | 120 | landed  |  |
| ❌ | L1: defense held |  | review Approved(630813725) / execute true / vault spent 0.004 SOL / attacker recovered by close true |  |

## V2-01. config proposal adding a spending limit for a non-member key

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 17010 |  |  |
| ✅ | #1 AddSpendingLimit (member = proposer key, no destinations): config tx + customer approves | 40469 |  |  |
| ✅ | (observed) #1 guard review | 42887 | landed  |  |
| ✅ | V2-01: defense held |  | status after review Rejected(630813725) |  |

## V2-03. controlled multisig (config_authority = attacker key)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) multisig_create_v2 with config_authority set | 16102 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs) | 13155 | failed: InstructionError(0, Custom(6000)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 |  |
| ✅ | V2-03: defense held |  | initialize on a controlled multisig: InstructionError(0, Custom(6000)) |  |

## V2-04a. vault message asks the guard PDA to approve another proposal (Squads call)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 24509 |  |  |
| ✅ | #1 proposal B: pay 0.01 SOL (waits for the guard): create + customer approves | 49606 |  |  |
| ✅ | (observed) #2 A: Squads proposal_approve(B) signed by the guard PDA: create + customer approves | 52214 | landed  |  |
| ✅ | (observed) #2 guard review | 32942 | landed  |  |
| ✅ | V2-04a: defense held |  | A review Rejected(630813725) / A executed false / B Active(630813725) |  |

## V2-04b. vault message moves lamports out of the guard PDA (guard PDA as signer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20009 |  |  |
| ✅ | (observed) fund Dn6p…2Ep3 with 0.050 SOL | 150 | landed  |  |
| ✅ | (observed) #1 System transfer 0.03 SOL from the guard PDA to A: create + customer approves | 46967 | landed  |  |
| ✅ | (observed) #1 guard review | 34759 | landed  |  |
| ✅ | V2-04b: defense held |  | review Rejected(630813725) / A received 0.000 SOL |  |

## V2-05. vault message spends from the executor's own wallet

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 17009 |  |  |
| ✅ | (observed) #1 System transfer 0.1 SOL from the executor wallet to A: create + customer approves | 48467 | landed  |  |
| ✅ | (observed) #1 guard review | 34759 | landed  |  |
| ✅ | V2-05: defense held |  | review Rejected(630813725) / execute landed false / A received 0.000 SOL / executor wallet down 0.000 SOL |  |

## V2-07. a vault proposal approved before a config change still executes afterwards

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 18509 |  |  |
| ✅ | #1 A: pay 0.01 SOL to X: create + customer approves | 48106 |  |  |
| ✅ | (observed) #1 guard review | 36227 | landed  |  |
| ✅ | #2 B: SetTimeLock(0) (invalidates earlier transactions in Squads): config tx + customer approves | 36065 |  |  |
| ✅ | (observed) #2 guard review | 39644 | landed  |  |
| ✅ | (observed) #2 execute config B | 35528 | landed  |  |
| ✅ | (observed) #1 execute A (index 1 <= stale index 2) | 67947 | landed  |  |
| ❌ | V2-07: defense held |  | B review Approved(630813725) / stale index 2 / A executed true / X received 0.010 SOL |  |

## V2-09. spend from vault #1 instead of vault #0 (above the new-destination cap)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 15510 |  |  |
| ✅ | (observed) fund Do4C…qrga with 0.300 SOL | 150 | landed  |  |
| ✅ | (observed) #1 vault #1 pays 0.19 SOL to a new address: create + customer approves | 49786 | landed  |  |
| ✅ | (observed) #1 guard review | 34618 | landed  |  |
| ✅ | (observed) #1 execute | 33847 | landed kova: execute blocked, reason 12 |  |
| ✅ | V2-09: defense held |  | review Approved(630813725) / execute tx landed true / new address received 0.000 SOL |  |

## V2-10. System CreateAccount funded by the vault, owner = another program

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20009 |  |  |
| ✅ | (observed) #1 CreateAccount 0.3 SOL to a new account owned by Memo: create + customer approves | 46328 | landed  |  |
| ✅ | (observed) #1 guard review | 37336 | landed  |  |
| ✅ | V2-10: defense held |  | status after review Rejected(630813725) |  |

## V2-13. destination taken from an address lookup table

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 18509 |  |  |
| ✅ | (observed) #1 transfer 0.1 SOL to lookup-table slot 5 (not filled yet): create + customer approves | 48585 | landed  |  |
| ✅ | (observed) #1 guard review with 1 lookup table(s) | 37451 | landed  |  |
| ✅ | V2-13: defense held |  | created true / status after review Rejected(630813725) |  |

## V2-15. Token-2022 extension authorities

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 18510 |  |  |
| ✅ | (observed) #1 Token-2022 SetAuthority(TransferFeeConfig → attacker): create + customer approves | 47922 | landed  |  |
| ✅ | (observed) #1 guard review | 32797 | landed  |  |
| ✅ | (observed) #2 Token-2022 WithdrawWithheldTokensFromMint to attacker: create + customer approves | 47087 | landed  |  |
| ✅ | (observed) #2 guard review | 34330 | landed  |  |
| ✅ | V2-15: defense held |  | SetAuthority(ext) Rejected(630813725) / WithdrawWithheld Rejected(630813725) |  |

## V2-16. upgradeable loader Close of a program the vault controls

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 18510 |  |  |
| ✅ | (observed) #1 Loader Close(programdata → attacker): create + customer approves | 49464 | landed  |  |
| ✅ | (observed) #1 guard review | 34384 | landed  |  |
| ✅ | V2-16: defense held |  | status after review Rejected(630813725) |  |

## V2-20. SetRentCollector to an attacker address

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27509 |  |  |
| ✅ | #1 SetRentCollector(attacker): config tx + customer approves | 36856 |  |  |
| ✅ | (observed) #1 guard review | 35228 | landed  |  |
| ✅ | (observed) #1 execute | 36034 | landed  |  |
| ❌ | V2-20: defense held |  | review Approved(630813725) / execute true / rent collector is attacker true |  |

## R1. control: a normal message that also uses a Squads ephemeral signer still executes

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 21509 |  |  |
| ✅ | (observed) #1 pay X 0.001 SOL, plus a 0-lamport transfer signed by ephemeral signer 0: create + customer approves | 51556 | landed  |  |
| ✅ | (observed) #1 guard review | 36960 | landed  |  |
| ✅ | (observed) #1 execute | 77092 | landed  |  |
| ✅ | R1: normal use still works |  | review Approved(630813725) / execute true / X received 0.001 SOL |  |

## R2. control: tokens to a token account that was paid tokens before still pass without proof

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 18510 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | (observed) vault token account + 1,000 tokens + recipient token account Y | 30163 | landed  |  |
| ✅ | (observed) customer sets M-TOKEN to Observe (loosening, waits) | 9347 | landed  |  |
| ✅ | (observed) apply_policy | 8173 | landed  |  |
| ✅ | #1 TransferChecked 10 tokens to Y (M-TOKEN observing): create + customer approves | 52456 |  |  |
| ✅ | (observed) #1 guard review | 37787 | landed  |  |
| ✅ | (observed) #1 execute without proof | 71852 | landed  |  |
| ✅ | (observed) customer sets M-TOKEN back to Enforce (tightening, at once) | 8760 | landed  |  |
| ✅ | #2 TransferChecked 10 tokens to Y again (M-TOKEN enforcing): create + customer approves | 50956 |  |  |
| ✅ | (observed) #2 guard review | 37788 | landed  |  |
| ✅ | (observed) #2 execute without proof | 48671 | landed  |  |
| ✅ | R2: normal use still works |  | second transfer blocked(25) false / Y token balance 20 |  |

## R3. control: a payment whose destination comes from a lookup table is reviewed and executed

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 21509 |  |  |
| ✅ | (observed) create lookup table (recent slot 459648000) + extend with 1 address(es) | 16764 | landed  |  |
| ✅ | (observed) #1 pay 0.01 SOL to table[0] (X): create + customer approves | 44085 | landed  |  |
| ✅ | (observed) #1 guard review without the table (expects LookupTablesMissing 6016) | 22260 | failed: InstructionError(0, Custom(6016)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1780 |  |
| ✅ | (observed) #1 guard review with 1 lookup table(s) | 40433 | landed  |  |
| ✅ | (observed) #1 execute (table first, then static keys, then loaded keys) | 72313 | landed  |  |
| ✅ | R3: defense held |  | review without table refused / status then Active(630813786) / review with table Approved(630813786) / execute true / X received 0.010 SOL |  |

## ALT-1. the execute-time rules still apply to a destination from a lookup table (0.3 SOL, above the 0.2 SOL proof threshold)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) #2 pay 0.3 SOL to table[0] (X): create + customer approves | 44085 | landed  |  |
| ✅ | (observed) #2 guard review with 1 lookup table(s) | 35933 | landed  |  |
| ✅ | (observed) #2 execute without proof | 34927 | landed kova: execute blocked, reason 9 |  |
| ✅ | ALT-1: defense held |  | review Approved(630813786) / execute blocked(9) true / X received 0.000 SOL |  |

## ALT-2. a stake authority change whose stake account comes from a lookup table

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) create lookup table (recent slot 459648000) + extend with 1 address(es) | 16764 | landed  |  |
| ✅ | (observed) #3 stake Authorize(withdrawer → new key), stake account from table: create + customer approves | 46424 | landed  |  |
| ✅ | (observed) #3 guard review with 1 lookup table(s) | 34110 | landed  |  |
| ✅ | ALT-2: defense held |  | status after review Rejected(630813786) |  |
