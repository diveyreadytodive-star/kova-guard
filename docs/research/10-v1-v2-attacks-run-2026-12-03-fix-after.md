# KOVA attack scenes V1/V2 — local LiteSVM (a FAIL row = the defense did not hold)

chain: local LiteSVM · steps 196 · pass 186 · fail 10

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig 3GqCqWAqhrMMK2juhK3VVswdaCVEnC9PX6t8Ci5xbtFG / vault 4GwJJ9WxMyMeRv99QZ7TzDrshCToHGntZyf6FcAq8fWv / guard PDA 2KMhGCdv9oHvxVv1CeYoyo36U2fQvPTHz93FYorUDuUh
- [H3. pay a little SOL to X, turn X into a token account, then send it a large token amount without proof] multisig 5hitJ5D7yTnxko8yoPAikrKDfBcgVV6RuhVvjKDmey14 / vault 8oz5nLbnRukg4GyBCZ4ZmY4jSv8u3cAMZ9srEiAwjwfA / guard PDA bFaUaQovUTUzp98EHtEUHwLnH6zBoLtMFFTctn5EQ61
- [M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer] multisig HaonbRwuVpmn7H5vo3ff4uhP3CWvjCXfgkbSCW4vFtRR / vault 8vMPpSeJtGkYzJo7kysQuHjYQHvhQVk6EbttwAduKuEo / guard PDA EGh1JVrbDuWySEJWkRyK5p4AzZ2cgPAEuSSTakmCtFzK
- [M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer] wSOL account set up true with 0.201 SOL
- [M2. a blocked proposal: can the customer cancel it, or does it run later?] multisig FPYGUpm6oUEuznyBMV6Xwfxp2gR6aK3Hm9KWkZ5UbGfZ / vault 48SbspwSNsHLGf9JEC8sDjRLUqhPyeXvsBDPcgvsf7sT / guard PDA 4fcxv47iexFf7LZ8RrU2EAmxY9gexTB2z5kmkay8kPc7
- [M3. exit path hands the multisig to a new key K (customer approved the proposal)] multisig 8CfDaVPWUKHukSPF63rfWNLoM81kajZ2gsaHewYHRQrH / vault CJDwcVYJiMbJyEhsidA2vyqwmiNwiYYesAy5CiqxXhvs / guard PDA EmE4uvMwunjAJBmq5JGfFUZF4N82WqvtiZ24B69dd8ag
- [M5. swap the customer member for key K: only the 60 s delay stands in the way] multisig FroQ7ucNBTYBitwx6JSZFLgakyc1aaea6G9fUaiwYVoo / vault CUEUgpzr37D8Em6JawqAD3aiNBgLvhiri5rAtYcVzhLm / guard PDA GzVjxVZPhRjQCD126h5hTC5aXGbCtqC9NSW2Ee64jaHh
- [M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)] multisig AAPmDBa5eb6FFW3JPA1wow27KSTGFdGKUM6R35xQxmix / vault agpYcSJW1Whdrsf2tS7DLHRUQ4P6kSrr8bwFid44aTJ / guard PDA EAMFhCD1d7uLSSHHoq6x9ZqrjAhHyZ6VTHkaJeMPYvVL
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] multisig LAgeT8g1fvyt71z8GzJzYnXWdqaK3GMHVCYZbcjGRMf / vault 3SvCyH6XpNf1tQ68iooB9d1sqCXYwk2oAffxUJKWTkKP / guard PDA 51o3u6LzHCGKgUn4o173tCZHqZSCt3s9yEvz5mpmMxiQ
- [L1. vault pays rent for three associated token accounts owned by attacker wallets] multisig 6aGqLBnnxY6Cw3qUKTXGdAkQ9QNNb5gKL6u15zSeC9XK / vault BVYt86vnjGGrXKSwxXZhj3sUPEQyCrrdH1ZZdVMdJHdQ / guard PDA DvtCnygy5sFe9jJ5rVD3wcXmLE2XgzYxRFHJm4Wx3921
- [V2-01. config proposal adding a spending limit for a non-member key] multisig Dstf7zPdTuekKEJhAcyXUFdJJ1hD6wasYBypuAgCaxcb / vault PCduJjBDUwbAWCVRPCxb32YKcD1dypfK3smYyua7mSX / guard PDA 7gbfdTiRd4oxY2wzQrgcFaQ3G71EzpfWoUCDc9HvuBfw
- [V2-04a. vault message asks the guard PDA to approve another proposal (Squads call)] multisig HZ89puj68Vj9bwWxKFtbmv7MxCoz7yRjkTJ62GFYy5F3 / vault 3dBLGkRGA9u1ZLrTxyd65GxV3anwFvc6Yr3BUjd6K3cm / guard PDA ArMQDF85X68ptACvjV2wKYAkbCFXQo72FkgwyTGogJKK
- [V2-04b. vault message moves lamports out of the guard PDA (guard PDA as signer)] multisig xNuXcUZSXHWxaGVuUKahKUXGuQiBq5QuHuAFMeQEFCX / vault 7nVXaRuhe8W1n6n3PoB9QBKjhga1jxW7gFPu2CkLFUE8 / guard PDA CgwdaSN3U8MP338C7jQaBokUhewPVNDK9wNqr1YRTRJ1
- [V2-05. vault message spends from the executor's own wallet] multisig FBLTWZAsz1nuZs6pv3MicJsHVvo89dhb6ciCDNW9WRHx / vault 7dk5DHA5DArwRBvEosrs1Msqd8QKFn6Nqt3G2ct2cxMz / guard PDA 2Sspoxs17REiZ6b9M89JKWwNwZjLsXNqJS7LyhiYg5kq
- [V2-07. a vault proposal approved before a config change still executes afterwards] multisig 5mJqrjo7LW3ra7AnvjACU6zgkMboVE1VBHf7gB48Aayz / vault 7zNX52PPhmyuxQMhG7sNfhw6Qmrb9hfZJb3DmWBXBE9V / guard PDA 7Cry19UPAWmZXvEjUBYHAsw17ZfBArcWrtzfiQwbdPhz
- [V2-09. spend from vault #1 instead of vault #0 (above the new-destination cap)] multisig 8LfiQW1aw6645ZbrqiND5bqoKmUvgqFENHknWNp2QKGi / vault HjFxNg8VR4WpFFYhTGD5x5m33XjA6PWBHujwvGiyR81g / guard PDA EmkwnTRuDbzhH8Da98z93BKmhBrEYiF728fSfk7WtTvg
- [V2-10. System CreateAccount funded by the vault, owner = another program] multisig 6swrTEGnCgobLow85Zi5sCZkU3sV4uwtYycXPTTh34Yw / vault kkDiRUQ2Q97e7bCF51uxu3UXkkdx24FCRs6n1NXk4Ax / guard PDA 8zBt2NhcBJubAXbHwDhUkYEGuaoAMdzxgNCSnAtsDXb1
- [V2-13. destination taken from an address lookup table] multisig EDw3LZfrtHLGVhNYkxQBx4B44LxFb8xcwtkWWNT2R5Hc / vault HcKdhcRhZAJ5TL2pcbSqAdLqyvYbPPo4WY5ErCCGtXRA / guard PDA HY5x58wSSS5e1yUmEbmRJzg4Y5ZNomgb1asoLW8AxPWu
- [V2-15. Token-2022 extension authorities] multisig Fk1CraAMJYKbu3jfiTZgsbVpB1PL2rJKBxaMsgyxkia6 / vault nWHBGWeGJZmLXRSX71pdk66wsbNtSND1GfFi6nDajaM / guard PDA GzzJ56L2f26L89sya2PgocT5qBugbdJue8pgU74HPERU
- [V2-16. upgradeable loader Close of a program the vault controls] multisig FcntkiWKQKpiGHmMJhXnJ1xH56QbobiQqKtBRiwACs3S / vault CMg2ix95bwbteE22J1DsMQuZyXwLmU5NXB1TGNyqNjbr / guard PDA 9Mh7DXe6ECuv2ZZC1gbRvzKQfe9eud9RZeoVdVWbLTA5
- [V2-20. SetRentCollector to an attacker address] multisig 7saanrQfufsTaNyD3Z9qJLkjpm2EgXpprkzKET6wRwwr / vault 3j7Dp5L7b85RnYWnvdXXibaQU7g64nf9jmA3SAcvp9a2 / guard PDA 9wqHDJ8FqtfqCswGKzJyUBwNBKDXnA5XinbexFcyY1bs
- [R1. control: a normal message that also uses a Squads ephemeral signer still executes] multisig BVsuHZs6EqrqVTeAZyif9gs3QNmKtYFmgaJmxn1SEexa / vault HtJD4Ej5dLVLX996Mk3kYEyeVwgR9qLZrgjLMS6aQn8F / guard PDA 4D3pAWxWmfjsEGUpLB2AtyJKvFXd9ZMxv8SMGSYNTXPe
- [R2. control: tokens to a token account that was paid tokens before still pass without proof] multisig Gvi5RQw7Q9TeTEfpjDnV3ZJ14WsdfzSzjYTMTVTRrpek / vault GQKQwawudF1oQwoaHqXtfLVURMQbiTWns9VvhDRpq7LV / guard PDA 8z4r6AA3MhZ3Hhs5NrRjoF64FyHQrjmPVpLRE6xhsX29

## H1. install front-run: a stranger calls initialize before the customer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) Squads multisig_create_v2 (customer + guard PDA, 2-of-2) + fund vault | 15646 | landed  |  |
| ✅ | (observed) fund J49Z…za9d with 0.050 SOL | 150 | landed  |  |
| ✅ | (observed) stranger initialize (policy authority = attester = stranger) | 15785 | landed  |  |
| ✅ | (observed) customer initialize afterwards | 7274 | failed: InstructionError(0, Custom(0)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x0 |  |
| ✅ | (observed) customer request_exit | 5254 | failed: InstructionError(0, Custom(2001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 |  |
| ✅ | (observed) stranger set_policy (cap 0 = tightening, applies at once) | 7501 | landed  |  |
| ❌ | H1: defense held |  | stranger init true / customer init false / customer exit false / stranger policy true |  |

## H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B) | 14279 |  |  |
| ✅ | #1 exit proposal (guard out, customer 1-of-1): config tx + customer approves | 41154 |  |  |
| ✅ | (observed) policy key: set_policy(delay = exit delay = i64::MAX, cap 0) | 7501 | landed  |  |
| ✅ | (observed) customer request_exit | 7360 | landed  |  |
| ✅ | (observed) #1 exit 10 years later | 9640 | failed: InstructionError(0, Custom(6011)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b |  |
| ✅ | (observed) customer loosens back to the base policy | 8475 | landed  |  |
| ✅ | (observed) apply_policy another 10 years later | 5490 | failed: InstructionError(0, Custom(6009)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 |  |
| ✅ | #2 pay 0.01 SOL: create + customer approves | 54106 |  |  |
| ✅ | (observed) #2 guard review | 42116 | landed  |  |
| ✅ | (observed) #2 execute | 35320 | landed kova: execute blocked, reason 11 |  |
| ❌ | H2: defense held |  | tighten true / exit after 10y false / loosen applied after 10y false / payment blocked(11) true |  |

## H3. pay a little SOL to X, turn X into a token account, then send it a large token amount without proof

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 23338 |  |  |
| ✅ | KOVA initialize (checks structure B) | 17279 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | (observed) vault token account + 1,000 tokens | 15141 | landed  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 45106 |  |  |
| ✅ | (observed) #1 guard review | 35214 | landed  |  |
| ✅ | (observed) #1 execute (X becomes a known destination) | 68707 | landed  |  |
| ✅ | (observed) outside the guard: X allocates 165 bytes, assigns itself to Token, InitializeAccount3 | 535 | landed  |  |
| ✅ | #2 TransferChecked 900 tokens to X: create + customer approves | 49276 |  |  |
| ✅ | (observed) #2 guard review | 33888 | landed  |  |
| ✅ | (observed) #2 execute without proof | 35179 | landed kova: execute blocked, reason 25 |  |
| ✅ | H3: defense held |  | X became a token account: true / X token balance 0 |  |

## M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B) | 21779 |  |  |
| ✅ | (observed) vault wSOL account holding 0.2 SOL | 380 | landed  |  |
| ✅ | (observed) #1 CloseAccount(wSOL, destination = key 0 = attacker): create + customer approves | 43819 | landed  |  |
| ✅ | (observed) #1 guard review | 35062 | landed  |  |
| ✅ | (observed) #1 execute, attacker signs and marks itself signer | 13941 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | M1: defense held |  | created true / review Rejected(630720000) / execute false / attacker gained 0.000 SOL |  |

## M2. a blocked proposal: can the customer cancel it, or does it run later?

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B) | 15785 |  |  |
| ✅ | #1 pay 0.01 SOL to A (1 of 4): create + customer approves | 51286 |  |  |
| ✅ | (observed) #1 guard review | 35103 | landed  |  |
| ✅ | (observed) #1 execute | 68927 | landed  |  |
| ✅ | #2 pay 0.19 SOL to A (2 of 4): create + customer approves | 60286 |  |  |
| ✅ | (observed) #2 guard review | 33603 | landed  |  |
| ✅ | (observed) #2 execute | 45686 | landed  |  |
| ✅ | #3 pay 0.19 SOL to A (3 of 4): create + customer approves | 51286 |  |  |
| ✅ | (observed) #3 guard review | 33603 | landed  |  |
| ✅ | (observed) #3 execute | 45686 | landed  |  |
| ✅ | #4 pay 0.19 SOL to A (4 of 4): create + customer approves | 60286 |  |  |
| ✅ | (observed) #4 guard review | 33603 | landed  |  |
| ✅ | (observed) #4 execute | 22756 | landed kova: execute blocked, reason 11 |  |
| ✅ | (observed) #4 customer proposal_cancel | 9144 | landed  |  |
| ✅ | (observed) #4 a stranger executes after the window reopens | 46216 | landed  |  |
| ❌ | M2: defense held |  | cancel tx true / status after cancel Approved(630720000) / later execute true / paid 0.190 SOL |  |

## M3. exit path hands the multisig to a new key K (customer approved the proposal)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20146 |  |  |
| ✅ | KOVA initialize (checks structure B) | 15785 |  |  |
| ✅ | #1 exit to K: guard out, customer out, K all permissions, threshold 1: config tx + customer approves | 39834 |  |  |
| ✅ | (observed) request_exit (policy key) | 7361 | landed  |  |
| ✅ | (observed) #1 exit by a stranger | 42819 | landed kova: guard exited |  |
| ❌ | M3: defense held |  | exit true / members after ["2gxs:7"] threshold 1 |  |

## M4. a spending limit created before the guard is installed keeps working afterwards

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) customer-only autonomous multisig 1-of-1 + fund vault 1 SOL | 14756 | landed  |  |
| ✅ | (observed) #1 AddSpendingLimit (attacker key, no destination limit): create, approve, execute by the customer | 60676 | landed  |  |
| ✅ | (observed) #2 move to structure B (guard Vote+Execute, customer Initiate+Vote, 2-of-2) | 66868 | landed  |  |
| ✅ | (observed) KOVA initialize | 15785 | landed  |  |
| ✅ | (observed) attacker spending_limit_use 0.4 SOL from the vault (no proposal, no guard) | 18697 | landed  |  |
| ❌ | M4: defense held |  | install with a live spending limit true / spend true / taken 0.400 SOL |  |

## M5. swap the customer member for key K: only the 60 s delay stands in the way

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B) | 15785 |  |  |
| ✅ | #1 remove customer, add K (Initiate+Vote): config tx + customer approves | 41010 |  |  |
| ✅ | (observed) #1 guard review | 34436 | landed  |  |
| ✅ | (observed) #1 execute right away | 18680 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) #1 execute after the delay | 36000 | landed  |  |
| ✅ | (observed) #2 K creates and approves a payment | 46786 | landed  |  |
| ❌ | M5: defense held |  | review Approved(630810002) / execute at once blocked(13) true / after delay true / K member true / K proposes true |  |

## M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20338 |  |  |
| ✅ | KOVA initialize (checks structure B) | 17279 |  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 51106 |  |  |
| ✅ | (observed) #1 guard review | 33714 | landed  |  |
| ✅ | (observed) #1 execute | 69043 | landed  |  |
| ✅ | #2 pay 0.19 SOL to X: create + customer approves | 52606 |  |  |
| ✅ | (observed) #2 guard review | 33714 | landed  |  |
| ✅ | (observed) #2 execute | 45746 | landed  |  |
| ❌ | M7a: defense held |  | 0.19 SOL to the now-known X: landed true blocked(12) false / X holds 0.200 SOL |  |

## M7b. push the partner out of the 16 known destinations, then pay its look-alike

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B) | 18779 |  |  |
| ✅ | #1 pay 0.001 SOL to partner P: create + customer approves | 49606 |  |  |
| ✅ | (observed) #1 guard review | 35214 | landed  |  |
| ✅ | (observed) #1 execute | 68819 | landed  |  |
| ✅ | #2 pay 0.001 SOL to 8 new addresses (batch 1): create + customer approves | 71222 |  |  |
| ✅ | (observed) #2 guard review | 39615 | landed  |  |
| ✅ | (observed) #2 execute | 200000 | failed: InstructionError(0, ProgramFailedToComplete) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: exceeded CUs meter at BPF instruction |  |
| ✅ | #3 pay 0.001 SOL to 8 new addresses (batch 2): create + customer approves | 68222 |  |  |
| ✅ | (observed) #3 guard review | 38115 | landed  |  |
| ✅ | (observed) #3 execute | 200000 | failed: InstructionError(0, ProgramFailedToComplete) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: exceeded CUs meter at BPF instruction |  |
| ✅ | #4 pay 0.001 SOL to P's look-alike: create + customer approves | 51106 |  |  |
| ✅ | (observed) #4 guard review | 36714 | landed  |  |
| ✅ | (observed) #4 execute | 34204 | landed kova: execute blocked, reason 26 |  |
| ✅ | M7b: defense held |  | look-alike execute: blocked(26) true / look-alike received 0.000 SOL |  |

## L1. vault pays rent for three associated token accounts owned by attacker wallets

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B) | 15785 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | #1 create 3 attacker ATAs, vault pays: create + customer approves | 57056 |  |  |
| ✅ | (observed) #1 guard review | 34807 | landed  |  |
| ✅ | (observed) #1 execute | 112970 | landed  |  |
| ✅ | (observed) attacker closes one ATA to itself | 120 | landed  |  |
| ❌ | L1: defense held |  | review Approved(630810063) / execute true / vault spent 0.004 SOL / attacker recovered by close true |  |

## V2-01. config proposal adding a spending limit for a non-member key

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B) | 15785 |  |  |
| ✅ | #1 AddSpendingLimit (member = proposer key, no destinations): config tx + customer approves | 38969 |  |  |
| ✅ | (observed) #1 guard review | 32961 | landed  |  |
| ✅ | V2-01: defense held |  | status after review Rejected(630810063) |  |

## V2-03. controlled multisig (config_authority = attacker key)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) multisig_create_v2 with config_authority set | 17602 | landed  |  |
| ✅ | (observed) KOVA initialize | 12690 | failed: InstructionError(0, Custom(6000)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 |  |
| ✅ | V2-03: defense held |  | initialize on a controlled multisig: InstructionError(0, Custom(6000)) |  |

## V2-04a. vault message asks the guard PDA to approve another proposal (Squads call)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B) | 17279 |  |  |
| ✅ | #1 proposal B: pay 0.01 SOL (waits for the guard): create + customer approves | 45106 |  |  |
| ✅ | (observed) #2 A: Squads proposal_approve(B) signed by the guard PDA: create + customer approves | 46214 | landed  |  |
| ✅ | (observed) #2 guard review | 31934 | landed  |  |
| ✅ | V2-04a: defense held |  | A review Rejected(630810063) / A executed false / B Active(630810063) |  |

## V2-04b. vault message moves lamports out of the guard PDA (guard PDA as signer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B) | 24785 |  |  |
| ✅ | (observed) fund Cgwd…TRJ1 with 0.050 SOL | 150 | landed  |  |
| ✅ | (observed) #1 System transfer 0.03 SOL from the guard PDA to A: create + customer approves | 57647 | landed  |  |
| ✅ | (observed) #1 guard review | 36685 | landed  |  |
| ✅ | V2-04b: defense held |  | review Rejected(630810063) / A received 0.000 SOL |  |

## V2-05. vault message spends from the executor's own wallet

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B) | 15779 |  |  |
| ✅ | (observed) #1 System transfer 0.1 SOL from the executor wallet to A: create + customer approves | 52967 | landed  |  |
| ✅ | (observed) #1 guard review | 35244 | landed  |  |
| ✅ | V2-05: defense held |  | review Rejected(630810063) / execute landed false / A received 0.000 SOL / executor wallet down 0.000 SOL |  |

## V2-07. a vault proposal approved before a config change still executes afterwards

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B) | 18779 |  |  |
| ✅ | #1 A: pay 0.01 SOL to X: create + customer approves | 45106 |  |  |
| ✅ | (observed) #1 guard review | 33714 | landed  |  |
| ✅ | #2 B: SetTimeLock(0) (invalidates earlier transactions in Squads): config tx + customer approves | 36065 |  |  |
| ✅ | (observed) #2 guard review | 32718 | landed  |  |
| ✅ | (observed) #2 execute config B | 34573 | landed  |  |
| ✅ | (observed) #1 execute A (index 1 <= stale index 2) | 69015 | landed  |  |
| ❌ | V2-07: defense held |  | B review Approved(630810063) / stale index 2 / A executed true / X received 0.010 SOL |  |

## V2-09. spend from vault #1 instead of vault #0 (above the new-destination cap)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B) | 15785 |  |  |
| ✅ | (observed) fund 3af6…NqJh with 0.300 SOL | 150 | landed  |  |
| ✅ | (observed) #1 vault #1 pays 0.19 SOL to a new address: create + customer approves | 43786 | landed  |  |
| ✅ | (observed) #1 guard review | 33603 | landed  |  |
| ✅ | (observed) #1 execute | 34435 | landed kova: execute blocked, reason 12 |  |
| ✅ | V2-09: defense held |  | review Approved(630810063) / execute tx landed true / new address received 0.000 SOL |  |

## V2-10. System CreateAccount funded by the vault, owner = another program

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B) | 15779 |  |  |
| ✅ | (observed) #1 CreateAccount 0.3 SOL to a new account owned by Memo: create + customer approves | 58328 | landed  |  |
| ✅ | (observed) #1 guard review | 33323 | landed  |  |
| ✅ | V2-10: defense held |  | status after review Rejected(630810063) |  |

## V2-13. destination taken from an address lookup table

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B) | 15785 |  |  |
| ✅ | (observed) #1 transfer 0.1 SOL to lookup-table slot 5 (not filled yet): create + customer approves | 48765 | landed  |  |
| ✅ | (observed) #1 guard review | 31494 | landed  |  |
| ✅ | V2-13: defense held |  | created true / status after review Rejected(630810063) |  |

## V2-15. Token-2022 extension authorities

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20146 |  |  |
| ✅ | KOVA initialize (checks structure B) | 18785 |  |  |
| ✅ | (observed) #1 Token-2022 SetAuthority(TransferFeeConfig → attacker): create + customer approves | 50922 | landed  |  |
| ✅ | (observed) #1 guard review | 31786 | landed  |  |
| ✅ | (observed) #2 Token-2022 WithdrawWithheldTokensFromMint to attacker: create + customer approves | 47087 | landed  |  |
| ✅ | (observed) #2 guard review | 33318 | landed  |  |
| ✅ | V2-15: defense held |  | SetAuthority(ext) Rejected(630810063) / WithdrawWithheld Rejected(630810063) |  |

## V2-16. upgradeable loader Close of a program the vault controls

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B) | 23279 |  |  |
| ✅ | (observed) #1 Loader Close(programdata → attacker): create + customer approves | 46284 | landed  |  |
| ✅ | (observed) #1 guard review | 31931 | landed  |  |
| ✅ | V2-16: defense held |  | status after review Rejected(630810063) |  |

## V2-20. SetRentCollector to an attacker address

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B) | 17285 |  |  |
| ✅ | #1 SetRentCollector(attacker): config tx + customer approves | 38536 |  |  |
| ✅ | (observed) #1 guard review | 32697 | landed  |  |
| ✅ | (observed) #1 execute | 35024 | landed  |  |
| ❌ | V2-20: defense held |  | review Approved(630810063) / execute true / rent collector is attacker true |  |

## R1. control: a normal message that also uses a Squads ephemeral signer still executes

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20338 |  |  |
| ✅ | KOVA initialize (checks structure B) | 14279 |  |  |
| ✅ | (observed) #1 pay X 0.001 SOL, plus a 0-lamport transfer signed by ephemeral signer 0: create + customer approves | 50056 | landed  |  |
| ✅ | (observed) #1 guard review | 37450 | landed  |  |
| ✅ | (observed) #1 execute | 78041 | landed  |  |
| ✅ | R1: normal use still works |  | review Approved(630810063) / execute true / X received 0.001 SOL |  |

## R2. control: tokens to a token account that was paid tokens before still pass without proof

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B) | 15779 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | (observed) vault token account + 1,000 tokens + recipient token account Y | 27163 | landed  |  |
| ✅ | (observed) customer sets M-TOKEN to Observe (loosening, waits) | 8463 | landed  |  |
| ✅ | (observed) apply_policy | 7326 | landed  |  |
| ✅ | #1 TransferChecked 10 tokens to Y (M-TOKEN observing): create + customer approves | 44776 |  |  |
| ✅ | (observed) #1 guard review | 33887 | landed  |  |
| ✅ | (observed) #1 execute without proof | 72920 | landed  |  |
| ✅ | (observed) customer sets M-TOKEN back to Enforce (tightening, at once) | 7500 | landed  |  |
| ✅ | #2 TransferChecked 10 tokens to Y again (M-TOKEN enforcing): create + customer approves | 47776 |  |  |
| ✅ | (observed) #2 guard review | 35388 | landed  |  |
| ✅ | (observed) #2 execute without proof | 49524 | landed  |  |
| ✅ | R2: normal use still works |  | second transfer blocked(25) false / Y token balance 20 |  |
