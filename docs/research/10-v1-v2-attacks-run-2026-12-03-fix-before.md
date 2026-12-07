# KOVA attack scenes V1/V2 — local LiteSVM (a FAIL row = the defense did not hold)

chain: local LiteSVM · steps 198 · pass 184 · fail 14

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig 74TSjaXkvLC2Mii84DRzqKctjgcyPUbyJxfymoywFLkG / vault 13eUM2pDCu9zS2MrPCPb6C4zCg4FixgN2iVZS6qgXZ5J / guard PDA Hpxc28vo2PUaf1fzwAkSoUtdkiwUUYXMtU2nr2SJut4a
- [H3. pay a little SOL to X, turn X into a token account, then send it a large token amount without proof] multisig 2sf3Wa1Vv3gLWDpcq4eAczYzzNTdD4pw3sSje3SUSknr / vault Hd2iSBgTZKeML3a8g5Bp67y52GV8CWgsHuyX7MWVEN6K / guard PDA 5oP1npvSdDLWXsZ6bW3jJU2GLQ52pXZXTyujgrB2oCFp
- [M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer] multisig 5Q9vkiAnk31MyREx4vwt3DJrUmzBHqDwwyqu2dQF9hiV / vault 3PbyHHshKowerJwfABs6bxm2MbusS74yfcYUbAnBmmAV / guard PDA CVnpLnCiCXJVY7QbwnLkvTFwQcCw8rVPWKcWWWHkehPv
- [M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer] wSOL account set up true with 0.201 SOL
- [M2. a blocked proposal: can the customer cancel it, or does it run later?] multisig 7QP65ftsjsnBTky3AnN76WUYXTunxoDE2NmdPYoSZ4g1 / vault yCJ3mKFaTLiMtvKcNob7XCxVUpFUY4uPLeSmQR1rZhj / guard PDA EMRDqKRd3MCdbjENQ4gar5hn6SiPbhER8eZR6tzsYWQ2
- [M3. exit path hands the multisig to a new key K (customer approved the proposal)] multisig FYetLtMzeEe3SLpHe3UQmfEh31BKw8n5Fwab3exoFCKv / vault Ys4CXEMm6tx6NjFpfHtJjBRbgjSfy1LpE2tWq8ruAq1 / guard PDA EWXQ77BgKS85gAXzMA3G1LRYsUTH5zx1CeSWG5k9jeZS
- [M5. swap the customer member for key K: only the 60 s delay stands in the way] multisig 8nzwSFgae7DTZRuQ5Xovf2BhjDbrXoeUhgdp56kCWuXo / vault 2DuRFLqDyo3Fb9Gkhz6FATzPdF1SSF9S4MJJ5rXZZtuf / guard PDA 6jYE8GxUWefsrizUyjPXsH1uk91ogpHf4v5SYXmcCoS4
- [M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)] multisig Hdaq5cU7uoNmkkQra5wrUsuXK6UBq6VwXBT7JNDScBZY / vault 52aQGWUzaUrRVmGNhQuXMaBWeuFLipSo9RvHTojyEP8C / guard PDA B4rtJMFegnsUWyF5S27HzGcaPEQwmVjVs2wQKrBeYL4u
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] multisig 9cvLj89tyfTzzQXwJmuMimzR1ayF9Hd274W3CkLgzeYp / vault 9x6rAW45GnndNpmFkgxZiGpWhZn8eKFVb9vE69W6ZnDQ / guard PDA 4krdMFQ9afKLKhYPwM7UXsxe3ZKa2evh8WLdmPCo1sK4
- [L1. vault pays rent for three associated token accounts owned by attacker wallets] multisig 2YFf6re5EtWiac2zXnRhzfFXFGiJYfv7E9XuY7Dycqrg / vault Hmxv6tm1m8LpKWqtKzebRw2AGV88h1chAfpLHqxvFWVo / guard PDA 3gk6tCj7gahGrTV8LYrAoZ24ZpD67UnZ6yB7XPGWWQR7
- [V2-01. config proposal adding a spending limit for a non-member key] multisig 3pzgsM62hLzRj1wVPuf7Eygxk4PqsQ8Art2waufrNU8E / vault DHzpEZG3u9thi78TPfP8eWmbFwvXEVJnWo32b3pwRY2g / guard PDA EawpHngo7y5DQwYS786YrjtNVjHrqf4X6nAe8QSXxzc
- [V2-04a. vault message asks the guard PDA to approve another proposal (Squads call)] multisig AiuGPVMLpNEkUDbRjT7RmnWitQcXoX23YMXNgood2PFj / vault Hb8CXhyioRePUmXwQD73XoVGw8dijEBgyS3VBnK6z7B2 / guard PDA 9TvqBcGKoVDmNbeM4MUHbTgJEn2QGxLd3oKRRZHxo3FU
- [V2-04b. vault message moves lamports out of the guard PDA (guard PDA as signer)] multisig 7Pbjkm1Jih1HvvwCr6CYND1sPg4ccB8MDbjpGJcJWXy / vault 8hxM4jUDMpieC74ZieVLDjtphYQ3LbghnCnfR9TCywUp / guard PDA 9xyBNrs7UGz7chkhCqBWb9spV27esEF4WeBnzbYBdpih
- [V2-05. vault message spends from the executor's own wallet] multisig CDpoA274viHtz6eVGKEwHC5o9BQmRtaUWR8yMygtHMdM / vault 2uzAunk5fAsVTRBQgfZWUwjYoYn7TRJxM9FpQkv2v513 / guard PDA 6rFfJs1U1s4tBH2yaGSGJuNGLqr3Qxmg6YyXQEDcgkSB
- [V2-07. a vault proposal approved before a config change still executes afterwards] multisig 5S6r4Yn714ce3JE2tYYyDppzcNxwvvJ8BGZqWFrQfxuW / vault FYWjwGXm49EtM9rrAuYUnA9gAtidCtFVrKYWaBqzSimD / guard PDA 5MefvR1GHwGeimusqwxhb7TfLg2gTTaMNyNFUtrWRNES
- [V2-09. spend from vault #1 instead of vault #0 (above the new-destination cap)] multisig G5w2CViJ3jP82uv3qbWinsyFohv3H5KEKTbpujqT5mZt / vault 7gmt8naDR3Ts17esAZgKg1MWfGMCVP25ZBvqo4xEPS1R / guard PDA 3m9V1zLbkuCP9GskvbuR3yax4h4moGXbHq8mfU4rec2i
- [V2-10. System CreateAccount funded by the vault, owner = another program] multisig C9ksTrXs7vawqkueuC6xzf1KSnTtAoguMYp7DZ16SxWd / vault HsXP35aTV9KqbLuuqfriPRiMH2Qn5QsSrNRf54aXgSUD / guard PDA 47Ds4iwuP1UMArp8PbGyEiKE9T5MQieQHqSFPv9BvbFx
- [V2-13. destination taken from an address lookup table] multisig DhMzZr334iXjdE7NjUH7SZL4saQFMbiGXpWYZEEcHCbU / vault 9gnateKXcjeUWrQ7TB6gHtrx1tktPbxWQkVV6fxAaMQ7 / guard PDA GgHRvtkobyThUwccskeGdTbZXTGpiWbprmLinatcWtR
- [V2-15. Token-2022 extension authorities] multisig 9HUtSnB8WFoqrbsrhuJDKaDJuPXihf3rD6p6wZEGVTNx / vault E5sbpENsHTjxKLVibyGWv4qEvzZBUPMSQ2qhJN65ALTh / guard PDA 7Bx7RLooeNWZYub4HojNv4qzbuf421o1aaeGyfHmzu7g
- [V2-16. upgradeable loader Close of a program the vault controls] multisig 9DaZw5m9JgBhT29x2yJNDbg7u2AmfXjh5w3Mwxc6AJFt / vault BFqZZEEbiqpSPtiJYVZiFVNCHJaDWzPpwRrTbzDMihNP / guard PDA 9VagVaT6MDugEBRWVdQYUT36iyXLn457EKrPXZbUdgs9
- [V2-20. SetRentCollector to an attacker address] multisig 4iN8t3FhWQ9AdpmZaFeJEnpeSn8yrWqP5Gieo9FMT9Jg / vault GHxogFmgYhKnk8hQZNCMUVhn6U8zGCav81DeyX1xjBia / guard PDA 7rioFsAd4RvYdGe27pdegs6RCkYdv8a3wD1i4fTRezaS
- [R1. control: a normal message that also uses a Squads ephemeral signer still executes] multisig 4Z23vyMcL8YsCg1v7HraWAFSvYUT17UiuFq2j44SZGWL / vault CBVxt2v7sxjLz5Bwim7sduez6uBdFHj1Rg8AFLEDexK2 / guard PDA EuryNa8U1qKoZp2PrZ7LoH1R6WKihm4281Rbybcqd1uv
- [R2. control: tokens to a token account that was paid tokens before still pass without proof] multisig 4cVH9VThT5AAvpRPTXaq2UPWM1TQyAS23b9sNF97FwGv / vault 8QwUjbMhYAEttSjXJiTMNt172ZHJ21fk3vwCTEyM4uLm / guard PDA ELew7cjBgJFcLfXYggTtq1kugfAL9wCq3oKrnyQZtnnT

## H1. install front-run: a stranger calls initialize before the customer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) Squads multisig_create_v2 (customer + guard PDA, 2-of-2) + fund vault | 17338 | landed  |  |
| ✅ | (observed) fund Eo3P…vFSy with 0.050 SOL | 150 | landed  |  |
| ✅ | (observed) stranger initialize (policy authority = attester = stranger) | 18725 | landed  |  |
| ✅ | (observed) customer initialize afterwards | 7274 | failed: InstructionError(0, Custom(0)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x0 |  |
| ✅ | (observed) customer request_exit | 5190 | failed: InstructionError(0, Custom(2001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 |  |
| ✅ | (observed) stranger set_policy (cap 0 = tightening, applies at once) | 7475 | landed  |  |
| ❌ | H1: defense held |  | stranger init true / customer init false / customer exit false / stranger policy true |  |

## H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 23146 |  |  |
| ✅ | KOVA initialize (checks structure B) | 15731 |  |  |
| ✅ | #1 exit proposal (guard out, customer 1-of-1): config tx + customer approves | 39834 |  |  |
| ✅ | (observed) policy key: set_policy(delay = exit delay = i64::MAX, cap 0) | 7475 | landed  |  |
| ✅ | (observed) customer request_exit | 7330 | landed  |  |
| ✅ | (observed) #1 exit 10 years later | 9652 | failed: InstructionError(0, Custom(6011)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b |  |
| ✅ | (observed) customer loosens back to the base policy | 8448 | landed  |  |
| ✅ | (observed) apply_policy another 10 years later | 5470 | failed: InstructionError(0, Custom(6009)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 |  |
| ✅ | #2 pay 0.01 SOL: create + customer approves | 46786 |  |  |
| ✅ | (observed) #2 guard review | 32797 | landed  |  |
| ✅ | (observed) #2 execute | 33385 | landed kova: execute blocked, reason 11 |  |
| ❌ | H2: defense held |  | tighten true / exit after 10y false / loosen applied after 10y false / payment blocked(11) true |  |

## H3. pay a little SOL to X, turn X into a token account, then send it a large token amount without proof

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B) | 15725 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | (observed) vault token account + 1,000 tokens | 15141 | landed  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 46606 |  |  |
| ✅ | (observed) #1 guard review | 32006 | landed  |  |
| ✅ | (observed) #1 execute (X becomes a known destination) | 66864 | landed  |  |
| ✅ | (observed) outside the guard: X allocates 165 bytes, assigns itself to Token, InitializeAccount3 | 535 | landed  |  |
| ✅ | #2 TransferChecked 900 tokens to X: create + customer approves | 49276 |  |  |
| ✅ | (observed) #2 guard review | 42680 | landed  |  |
| ✅ | (observed) #2 execute without proof | 47675 | landed  |  |
| ❌ | H3: defense held |  | X became a token account: true / X token balance 900 |  |

## M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 21838 |  |  |
| ✅ | KOVA initialize (checks structure B) | 17225 |  |  |
| ✅ | (observed) vault wSOL account holding 0.2 SOL | 380 | landed  |  |
| ✅ | (observed) #1 CloseAccount(wSOL, destination = key 0 = attacker): create + customer approves | 52819 | landed  |  |
| ✅ | (observed) #1 guard review | 33403 | landed  |  |
| ✅ | (observed) #1 execute, attacker signs and marks itself signer | 44960 | landed  |  |
| ❌ | M1: defense held |  | created true / review Approved(630720000) / execute true / attacker gained 0.201 SOL |  |

## M2. a blocked proposal: can the customer cancel it, or does it run later?

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B) | 15731 |  |  |
| ✅ | #1 pay 0.01 SOL to A (1 of 4): create + customer approves | 48286 |  |  |
| ✅ | (observed) #1 guard review | 33395 | landed  |  |
| ✅ | (observed) #1 execute | 66860 | landed  |  |
| ✅ | #2 pay 0.19 SOL to A (2 of 4): create + customer approves | 43786 |  |  |
| ✅ | (observed) #2 guard review | 31895 | landed  |  |
| ✅ | (observed) #2 execute | 43831 | landed  |  |
| ✅ | #3 pay 0.19 SOL to A (3 of 4): create + customer approves | 45286 |  |  |
| ✅ | (observed) #3 guard review | 33395 | landed  |  |
| ✅ | (observed) #3 execute | 43831 | landed  |  |
| ✅ | #4 pay 0.19 SOL to A (4 of 4): create + customer approves | 45286 |  |  |
| ✅ | (observed) #4 guard review | 40895 | landed  |  |
| ✅ | (observed) #4 execute | 20979 | landed kova: execute blocked, reason 11 |  |
| ✅ | (observed) #4 customer proposal_cancel | 9144 | landed  |  |
| ✅ | (observed) #4 a stranger executes after the window reopens | 44360 | landed  |  |
| ❌ | M2: defense held |  | cancel tx true / status after cancel Approved(630720000) / later execute true / paid 0.190 SOL |  |

## M3. exit path hands the multisig to a new key K (customer approved the proposal)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B) | 17231 |  |  |
| ✅ | #1 exit to K: guard out, customer out, K all permissions, threshold 1: config tx + customer approves | 41334 |  |  |
| ✅ | (observed) request_exit (policy key) | 7331 | landed  |  |
| ✅ | (observed) #1 exit by a stranger | 42785 | landed kova: guard exited |  |
| ❌ | M3: defense held |  | exit true / members after ["BLDj:7"] threshold 1 |  |

## M4. a spending limit created before the guard is installed keeps working afterwards

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) customer-only autonomous multisig 1-of-1 + fund vault 1 SOL | 16256 | landed  |  |
| ✅ | (observed) #1 AddSpendingLimit (attacker key, no destination limit): create, approve, execute by the customer | 60676 | landed  |  |
| ✅ | (observed) #2 move to structure B (guard Vote+Execute, customer Initiate+Vote, 2-of-2) | 57792 | landed  |  |
| ✅ | (observed) KOVA initialize | 17225 | landed  |  |
| ✅ | (observed) attacker spending_limit_use 0.4 SOL from the vault (no proposal, no guard) | 15697 | landed  |  |
| ❌ | M4: defense held |  | install with a live spending limit true / spend true / taken 0.400 SOL |  |

## M5. swap the customer member for key K: only the 60 s delay stands in the way

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B) | 17225 |  |  |
| ✅ | #1 remove customer, add K (Initiate+Vote): config tx + customer approves | 37830 |  |  |
| ✅ | (observed) #1 guard review | 32991 | landed  |  |
| ✅ | (observed) #1 execute right away | 18587 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) #1 execute after the delay | 35699 | landed  |  |
| ✅ | (observed) #2 K creates and approves a payment | 49606 | landed  |  |
| ❌ | M5: defense held |  | review Approved(630810002) / execute at once blocked(13) true / after delay true / K member true / K proposes true |  |

## M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B) | 15725 |  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 51106 |  |  |
| ✅ | (observed) #1 guard review | 32006 | landed  |  |
| ✅ | (observed) #1 execute | 66948 | landed  |  |
| ✅ | #2 pay 0.19 SOL to X: create + customer approves | 43606 |  |  |
| ✅ | (observed) #2 guard review | 32006 | landed  |  |
| ✅ | (observed) #2 execute | 43891 | landed  |  |
| ❌ | M7a: defense held |  | 0.19 SOL to the now-known X: landed true blocked(12) false / X holds 0.200 SOL |  |

## M7b. push the partner out of the 16 known destinations, then pay its look-alike

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B) | 14225 |  |  |
| ✅ | #1 pay 0.001 SOL to partner P: create + customer approves | 45106 |  |  |
| ✅ | (observed) #1 guard review | 32006 | landed  |  |
| ✅ | (observed) #1 execute | 67004 | landed  |  |
| ✅ | #2 pay 0.001 SOL to 8 new addresses (batch 1): create + customer approves | 60722 |  |  |
| ✅ | (observed) #2 guard review | 37907 | landed  |  |
| ✅ | (observed) #2 execute | 200000 | failed: InstructionError(0, ProgramFailedToComplete) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: exceeded CUs meter at BPF instruction |  |
| ✅ | #3 pay 0.001 SOL to 8 new addresses (batch 2): create + customer approves | 59222 |  |  |
| ✅ | (observed) #3 guard review | 36407 | landed  |  |
| ✅ | (observed) #3 execute | 200000 | failed: InstructionError(0, ProgramFailedToComplete) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: exceeded CUs meter at BPF instruction |  |
| ✅ | #4 pay 0.001 SOL to P's look-alike: create + customer approves | 43606 |  |  |
| ✅ | (observed) #4 guard review | 33506 | landed  |  |
| ✅ | (observed) #4 execute | 32460 | landed kova: execute blocked, reason 26 |  |
| ✅ | M7b: defense held |  | look-alike execute: blocked(26) true / look-alike received 0.000 SOL |  |

## L1. vault pays rent for three associated token accounts owned by attacker wallets

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B) | 17225 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | #1 create 3 attacker ATAs, vault pays: create + customer approves | 56876 |  |  |
| ✅ | (observed) #1 guard review | 33210 | landed  |  |
| ✅ | (observed) #1 execute | 115730 | landed  |  |
| ✅ | (observed) attacker closes one ATA to itself | 120 | landed  |  |
| ❌ | L1: defense held |  | review Approved(630810063) / execute true / vault spent 0.004 SOL / attacker recovered by close true |  |

## V2-01. config proposal adding a spending limit for a non-member key

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B) | 18725 |  |  |
| ✅ | #1 AddSpendingLimit (member = proposer key, no destinations): config tx + customer approves | 38789 |  |  |
| ✅ | (observed) #1 guard review | 32981 | landed  |  |
| ✅ | V2-01: defense held |  | status after review Rejected(630810063) |  |

## V2-03. controlled multisig (config_authority = attacker key)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) multisig_create_v2 with config_authority set | 16102 | landed  |  |
| ✅ | (observed) KOVA initialize | 18693 | failed: InstructionError(0, Custom(6000)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 |  |
| ✅ | V2-03: defense held |  | initialize on a controlled multisig: InstructionError(0, Custom(6000)) |  |

## V2-04a. vault message asks the guard PDA to approve another proposal (Squads call)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  |  |
| ✅ | KOVA initialize (checks structure B) | 14231 |  |  |
| ✅ | #1 proposal B: pay 0.01 SOL (waits for the guard): create + customer approves | 43786 |  |  |
| ✅ | (observed) #2 A: Squads proposal_approve(B) signed by the guard PDA: create + customer approves | 47894 | landed  |  |
| ✅ | (observed) #2 guard review | 34841 | landed  |  |
| ✅ | V2-04a: defense held |  | A review Rejected(630810063) / A executed false / B Active(630810063) |  |

## V2-04b. vault message moves lamports out of the guard PDA (guard PDA as signer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 21838 |  |  |
| ✅ | KOVA initialize (checks structure B) | 21725 |  |  |
| ✅ | (observed) fund 9xyB…dpih with 0.050 SOL | 150 | landed  |  |
| ✅ | (observed) #1 System transfer 0.03 SOL from the guard PDA to A: create + customer approves | 46967 | landed  |  |
| ✅ | (observed) #1 guard review | 32061 | landed  |  |
| ✅ | (observed) #1 execute (guard PDA listed again as a plain remaining account) | 67775 | landed  |  |
| ❌ | V2-04b: defense held |  | review Approved(630810063) / A received 0.030 SOL |  |

## V2-05. vault message spends from the executor's own wallet

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B) | 14225 |  |  |
| ✅ | (observed) #1 System transfer 0.1 SOL from the executor wallet to A: create + customer approves | 43967 | landed  |  |
| ✅ | (observed) #1 guard review | 32061 | landed  |  |
| ✅ | (observed) #1 executor runs execute (its wallet listed without a signer flag) | 68328 | landed  |  |
| ❌ | V2-05: defense held |  | review Approved(630810063) / execute landed true / A received 0.100 SOL / executor wallet down 0.100 SOL |  |

## V2-07. a vault proposal approved before a config change still executes afterwards

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B) | 20231 |  |  |
| ✅ | #1 A: pay 0.01 SOL to X: create + customer approves | 48286 |  |  |
| ✅ | (observed) #1 guard review | 31895 | landed  |  |
| ✅ | #2 B: SetTimeLock(0) (invalidates earlier transactions in Squads): config tx + customer approves | 39245 |  |  |
| ✅ | (observed) #2 guard review | 32574 | landed  |  |
| ✅ | (observed) #2 execute config B | 34441 | landed  |  |
| ✅ | (observed) #1 execute A (index 1 <= stale index 2) | 66098 | landed  |  |
| ❌ | V2-07: defense held |  | B review Approved(630810063) / stale index 2 / A executed true / X received 0.010 SOL |  |

## V2-09. spend from vault #1 instead of vault #0 (above the new-destination cap)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B) | 14225 |  |  |
| ✅ | (observed) fund BsPB…UY5r with 0.300 SOL | 150 | landed  |  |
| ✅ | (observed) #1 vault #1 pays 0.19 SOL to a new address: create + customer approves | 46606 | landed  |  |
| ✅ | (observed) #1 guard review | 33506 | landed  |  |
| ✅ | (observed) #1 execute | 32472 | landed kova: execute blocked, reason 12 |  |
| ✅ | V2-09: defense held |  | review Approved(630810063) / execute tx landed true / new address received 0.000 SOL |  |

## V2-10. System CreateAccount funded by the vault, owner = another program

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B) | 14225 |  |  |
| ✅ | (observed) #1 CreateAccount 0.3 SOL to a new account owned by Memo: create + customer approves | 46328 | landed  |  |
| ✅ | (observed) #1 guard review | 31789 | landed  |  |
| ✅ | V2-10: defense held |  | status after review Rejected(630810063) |  |

## V2-13. destination taken from an address lookup table

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B) | 15725 |  |  |
| ✅ | (observed) #1 transfer 0.1 SOL to lookup-table slot 5 (not filled yet): create + customer approves | 51585 | landed  |  |
| ✅ | (observed) #1 guard review | 33019 | landed  |  |
| ✅ | V2-13: defense held |  | created true / status after review Rejected(630810063) |  |

## V2-15. Token-2022 extension authorities

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B) | 15731 |  |  |
| ✅ | (observed) #1 Token-2022 SetAuthority(TransferFeeConfig → attacker): create + customer approves | 46422 | landed  |  |
| ✅ | (observed) #1 guard review | 31752 | landed  |  |
| ✅ | (observed) #2 Token-2022 WithdrawWithheldTokensFromMint to attacker: create + customer approves | 45587 | landed  |  |
| ✅ | (observed) #2 guard review | 31784 | landed  |  |
| ✅ | V2-15: defense held |  | SetAuthority(ext) Rejected(630810063) / WithdrawWithheld Rejected(630810063) |  |

## V2-16. upgradeable loader Close of a program the vault controls

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B) | 14225 |  |  |
| ✅ | (observed) #1 Loader Close(programdata → attacker): create + customer approves | 49284 | landed  |  |
| ✅ | (observed) #1 guard review | 34897 | landed  |  |
| ✅ | V2-16: defense held |  | status after review Rejected(630810063) |  |

## V2-20. SetRentCollector to an attacker address

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B) | 15725 |  |  |
| ✅ | #1 SetRentCollector(attacker): config tx + customer approves | 36856 |  |  |
| ✅ | (observed) #1 guard review | 41763 | landed  |  |
| ✅ | (observed) #1 execute | 35002 | landed  |  |
| ❌ | V2-20: defense held |  | review Approved(630810063) / execute true / rent collector is attacker true |  |

## R1. control: a normal message that also uses a Squads ephemeral signer still executes

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B) | 15725 |  |  |
| ✅ | (observed) #1 pay X 0.001 SOL, plus a 0-lamport transfer signed by ephemeral signer 0: create + customer approves | 56056 | landed  |  |
| ✅ | (observed) #1 guard review | 37146 | landed  |  |
| ✅ | (observed) #1 execute | 75197 | landed  |  |
| ✅ | R1: normal use still works |  | review Approved(630810063) / execute true / X received 0.001 SOL |  |

## R2. control: tokens to a token account that was paid tokens before still pass without proof

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B) | 20225 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | (observed) vault token account + 1,000 tokens + recipient token account Y | 30163 | landed  |  |
| ✅ | (observed) customer sets M-TOKEN to Observe (loosening, waits) | 8436 | landed  |  |
| ✅ | (observed) apply_policy | 7264 | landed  |  |
| ✅ | #1 TransferChecked 10 tokens to Y (M-TOKEN observing): create + customer approves | 52276 |  |  |
| ✅ | (observed) #1 guard review | 32179 | landed  |  |
| ✅ | (observed) #1 execute without proof | 70857 | landed  |  |
| ✅ | (observed) customer sets M-TOKEN back to Enforce (tightening, at once) | 7474 | landed  |  |
| ✅ | #2 TransferChecked 10 tokens to Y again (M-TOKEN enforcing): create + customer approves | 47776 |  |  |
| ✅ | (observed) #2 guard review | 41180 | landed  |  |
| ✅ | (observed) #2 execute without proof | 47675 | landed  |  |
| ✅ | R2: normal use still works |  | second transfer blocked(25) false / Y token balance 20 |  |
