# KOVA attack scenes V1/V2 — local LiteSVM (a FAIL row = the defense did not hold)

chain: local LiteSVM · steps 413 · pass 411 · fail 2

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig CvHJDfK4KrEry6zNyxCUDM8hepYHcge4hjsyHkS6w7h4 / vault D9SAPr8wThHiHYra5xkEonT1p2CjybXLCibwXzNU16PK / guard PDA 4hEGHXGXH5CGpetXDMPivPe2KCHRAsd4VNiLA9K9X64v
- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig 5i2pieBJPGZrNC8PE8nA8aSB3A1dZH8FSuWXNHts55Yz / vault 3M56DLV2eVChDJTaiCmjCPBf952haVihJJXQ9GS5zjGn / guard PDA HVKX8VpQNUZBUrMF8gbN3Y7MFq2ZFF4TLRddN6b7LZH3
- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] H2 limit: pending true / early apply false / apply after delay true / request_exit true / exit_ready_at 9223372036854775807
- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig CjPvLBc5j32Vnivv7EefdcRjzAk8vWVdqLTbGTSVfLaf / vault HdH2BVtGqL4YJg1iP9YzXwSJoY3PVRRogkFdAc5U1B3C / guard PDA 8yZWudbYrb2e8a1xkz4EVfLQFBiTHKGEDL7BFkeqpQ7y
- [H3. pay a little SOL to X, turn X into a token account, then send it a large token amount without proof] multisig AVDSfyEhTsBNs3Et77SjNz7s41PSLK3oc6cpaSHGC6ov / vault 9DK99MqqLbK6Etv3SQ3gDgxZtaiC2iDuAaLMmWLsUbyA / guard PDA 3jR6eCmsPYbNNggxhGiBrFRQSVUrzhxMhehWtMnS1tiy
- [M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer] multisig GYDA7Zpw1kmF2msKuxPJF7nepLS1kEMvuqKbn1vZyx8H / vault 7pvXKJq31R2TJmsamwsFV68ymxG5YNmPgwMN8dPufew6 / guard PDA 7GvLVHPpHQwCcFdJjpURgWnYbxoPyJtY1dE5NGBhff9i
- [M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer] wSOL account set up true with 0.201 SOL
- [M2. a blocked proposal: can the customer cancel it, or does it run later?] multisig BnpryifZFv6QcRWAsVVdkznxhTTsWcCYMC2eUFpod8c8 / vault Cmxn6XWWoXvGUQpFY1nzNMg8YeoB9yaodvt7oRr25VP3 / guard PDA Fd6TkU1UXNgcis83jnRc14ASak62Ykch5cSBGDo8TU5N
- [M3. exit path hands the multisig to a new key K (customer approved the proposal)] multisig 6RyR4CBCKKHa4UXfDYjjRc8JrdCp77YeaJw6ovDhYpQZ / vault FdHPoMv2L3iPGbeWE6NQdVkzDSiEEdTXNpE7hDyikqC9 / guard PDA mahXdi9S1y4uiajpVbsGZPsr4NooVWZ6TZZCXHuEwWZ
- [M5. swap the customer member for key K: only the 60 s delay stands in the way] multisig BSzwkJeBsQz9J6Ypyo5MnTWPjjJrbxzoPUvp5Wr7ezXv / vault 6LyQEFhgjNJGQnuLVDVWKrpQVfm2QH9xkWvBQkf6vsuq / guard PDA EUgNQ9DWwni75XS2JHsGzPBGoQZM2nMKXCKzNRTzJ6U8
- [M5. swap the customer member for key K: only the 60 s delay stands in the way] M5 limit: after the exit delay the swap executed / K member true
- [M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)] multisig E7AxZ6LFcZWhyJr1bUtgQ6WTTr4aBNsHTihRBeh9iidG / vault 4Ssk54d6TTeJ4f3hEDPw3uprkHWNSo17z949kN8CDYjh / guard PDA A3XmbsPcrxGLUpCeUybhTrRoMddZ4ppj5FL9o786GauM
- [M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)] M7a limit: after the window, 0.19 SOL to X paid; X holds 0.200 SOL
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] multisig G6wZuiozxfxZW9Mub1JygSR9eKycZqpUrRpAr8hmo9mh / vault 2vNvPBvAzkNKvCvBSF6x1GFZHkWeQAGEkcz8LsYYbHiL / guard PDA DJFqn5GEBTBJhPzRXLkmu2Bsaqs8jaBQJfuywxuFoHTY
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] batch 1 execute landed
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] batch 2 execute landed
- [L1. vault pays rent for three associated token accounts owned by attacker wallets] multisig Ew5UVxvMkh2PiYcHacLaTbRvsAeEy4fSSfo7usV5TBQS / vault ibsbSPQ5GMmLQKtvkijNU7GosYvybeXTqZD979fXZGT / guard PDA BCHirX1kXBHNXx2k1Urmo7EjjEv6HLWke5naUMxTWVN7
- [V2-01. config proposal adding a spending limit for a non-member key] multisig 6TrcgrYDVFi5UM9AhFUvFMnwEsTK7LBoed6ksUD7uCxa / vault GoQDGvsp8F2fhuLMtaSn1WMyXVPTG9U3z9WU7EGH91Ak / guard PDA 7Ag9gUXKoFkTMXekKAspWwkKNNT9a2SM6xfehLJWLagJ
- [V2-04a. vault message asks the guard PDA to approve another proposal (Squads call)] multisig 2Rbu8So8rVWZzmW37oYj7wxG98JciNckagPqUTXm9uAx / vault 771Vq7cWyiHkAXJ2sGfZkRwVuDA3fkXhAZqicM5WBomm / guard PDA GuTVQp1bZnvLDvYB6Fatm3Pp2f69xVyuG5U1CKMJwLxR
- [V2-04b. vault message moves lamports out of the guard PDA (guard PDA as signer)] multisig FGqNB7s8Dcdhf16X6y6H6UVf7aLchdKWj5Bss7tk33Ri / vault BcasQt37LTByEE3TgvTcxSVgStKFoxE8YwiCC5bV1xEq / guard PDA 9Hg96ijwCmDcZMvpu6rtjztvedJ2WgRm2MLzEj6gCirx
- [V2-05. vault message spends from the executor's own wallet] multisig EdrPj8AHrJ5Re1wZMt4E4rEnGUEWbD3uU3vq45MdmxxE / vault 8qdo1ocwpLPUT3cW5SS9E8ML78aMZqru3LEViRouTx38 / guard PDA GExXWh74kFSow1b2ZFaYN5LJz33t7gLq3VPdrLDqVZK5
- [V2-07. a vault proposal approved before a config change still executes afterwards] multisig EQMiQAezyzWxbuS8p7pJxyQ48BCmeNFdYkg86pbCKfit / vault 3KwFcsmWurq5uG8GhFDdJWxtpWajmZCWKbuQd9y4KD1A / guard PDA 778PkvGoLz2k7WmcP7bmYsJ7KA9EuhqCxNXk7VC8whPy
- [V2-09. spend from vault #1 instead of vault #0 (above the new-destination cap)] multisig CLaDp6x3jvcdhkMsRVBPBSiNZXTF6RPsRMBsZ6dZhcQu / vault GYjSEeXDpcqzqUU6qsKDrZ8n9HER84ZconSNZNpHpodz / guard PDA DEdoGkkb4vDm8UcmNjUjTRvX4X9jiVV4oz7i2C8rTX1s
- [V2-10. System CreateAccount funded by the vault, owner = another program] multisig CrBLhzzTuZX5CirKxzUyZ1poGhWWgoTRtNVWEc9FytLT / vault 4vW69zt9N3T17GHeUTvM1p6sf2HVTrAJw3nwE1sEpcT4 / guard PDA F9DbC1EywqcQME2XDpEbn12rbYQKiFX7omF1gdHkB4xv
- [V2-13. destination taken from an address lookup table] multisig 635zJzZVbmymXkaKZ9myLuX3aB5ugbxb1AytmBxkP16f / vault 9Pg1xBE1L95UX5rpuhVpsXsvXoTnm9XJvwkGNQCNAWKC / guard PDA DpWoAMBp66c6dA456858vciu9ubGJWZy6DqQGycKDovq
- [V2-15. Token-2022 extension authorities] multisig AiEvajagB52RnfWnSPXQK1PyzmvpgAbZDEeQzGS6VApZ / vault 7idcK7tMpL3yVeDjZo7Mh8yHkkLteeP147Ny6uNi8jxM / guard PDA 4WrsrD9PJMTARWkVgep5ip2oLwC73HswrLNbK5h2dUeu
- [V2-16. upgradeable loader Close of a program the vault controls] multisig HeXyCg5Ew9YxYDz4DCgEtDGzk2YVtzfpXJ3epWqLJXZC / vault A55fRaVmqUykp7skGrtpsLik72cwiWdvqHGSxc7L9h56 / guard PDA EPtwSZb2VL7v8GsaLvvyEPLQVyuQzUXixnz7hgoQgNna
- [V2-20. SetRentCollector to an attacker address] multisig 5dxCfvDYSmJg8nF3cxZeYC4DGzmVpoJLq6QpYhJZc1A4 / vault 3BePN11XdA8c7JAawNoFzqiuqUBJqumExNuBEUNBLwmj / guard PDA HzPq5yoBTDPBXHhHnNS1mnQ1XH4L6DPqRWZLj827ojgn
- [V2-20. SetRentCollector to an attacker address] V2-20 limit: after the exit delay the rent collector is attacker true
- [R1. control: a normal message that also uses a Squads ephemeral signer still executes] multisig oiEGQRe1CPxtr5Zob7EQeGQFoVNunJ5k9S3wHtZ9mi8 / vault 59D3g41oqFicku6HuMiDnAJhJpaRiNkkt4EpPp2MvWez / guard PDA 76c1F3FTJLykwqeYSdy1zS1Ero7GnwmEWVR4Vdvfzvzt
- [R2. control: tokens to a token account that was paid tokens before still pass without proof] multisig 7oKasD68dmsRECPk4Xq1z6MUwtNkpD9TPbBUzvJFBUBD / vault 5Qq5JvedtvBPeCLoZuM7Eyb5gpnkt1GYnuMQXgbNi6zN / guard PDA 71CTkWfqZCCpURnqjcpzV4FGP3LVtRXvnzYD4X3281dq
- [R3. control: a payment whose destination comes from a lookup table is reviewed and executed] multisig DJWWxjgesgbeuako9vvL4Pk7HCrExmsssM8NLkzvT7b3 / vault 7kKS71msQkqETFjvfyKcUKU5BNzKATJa84gqDueS493d / guard PDA FEySUvL6QDPXS3x8FQzatCtai7sx9JUPbkrM19wHwxWE
- [R4. control: a partner pushed out of the 16 known destinations is paid again (not a look-alike)] multisig CgDiJeiRcz5RMD2psZCURk3v5GK1NT2Pr89haQrYkPtB / vault 9yXS1JSFpqHhm7cyS8J5Jz1ynQcVrWAt3HRe83chJRnv / guard PDA EtLdZ49ujFEeAPsv4GiPdbYVmQwT2uH9CddNtzTgqVNR
- [B-H1. M-CONFIG Observe: swap the customer for K with Execute, then K runs a payment at Squads directly] multisig 4AdsCd4SSAyinKT45nczzAVs1L7EaxtPCexmBLrYgD59 / vault CYPWihA3taZpgyKL83N1q3iE5ygB1UGcj23Z4NhmohH5 / guard PDA HYtp15MwdWz5mhpL2Q5KpjjvpURnPaRLLadCoFhX8KPu
- [B-H1-off. M-CONFIG Off (control): swap the customer for K with Execute, then K runs a payment at Squads directly] multisig ECwULMqTv3ccRsKkUcS1zShpgskpXSYpmuhY3V4xWmfP / vault B5Yj4ZjjPfNGzPacWpZtM7R3cZjUHkLhFArcLtsbfAN6 / guard PDA EZf6JJ6BYbsQEGMbpDxjVM9tg1D18dnCu3mXqyEv5ndK
- [B-H1-sl. M-CONFIG Observe: an AddSpendingLimit config proposal] multisig BB3njarvQuiktZkAsCx6y9SrjgHFgx9sGo2bAk6KKU8k / vault ChHdFAxh1a8xFmyKjp3Wu3GddWqgseDdsyCjo832T5j / guard PDA DQDFyWz76XqRQq8a6xVhFeDY6JRVLTw2RSXcPi39PEZb
- [B-M1. loosen M-CONFIG to Off (waits the policy delay), then swap the customer for K (Initiate+Vote)] multisig 1Wne4kWrkNM1sZWHkfAwe46eVdR61M58hf8Scchd7qe / vault 4sPNovH7g2uCZtrmWSsB3iER2sUiMPyiRJmZMv5jYKk5 / guard PDA EdybeSb553NNRExcB67MYgjVEmyP1Q8G4cdeHxhPmqgu
- [B-M1-rent. loosen M-CONFIG to Off (waits the policy delay), then SetRentCollector(attacker)] multisig JfhGxEnqkXawBU24GdDmAz3XqCbZzbtenoyxSHoYs2c / vault D94fwJToS3qvG68YXmZD9gHzVPbfWxzJMzRGXgaGiW2H / guard PDA CiCA5W5pZiibV168DjnmcCvMV7M2XodH8SMgkzDB1ieL
- [B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative] install through the inner multisig: true
- [B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative] B-M2: guard vote landed true
- [B-L2. wSOL CloseAccount whose destination is message key 0 = a Squads ephemeral signer] multisig DarQwSiqgwhW5Jyd6U7xhruTjseQwwCEphc12irxKddg / vault GMFoSPcvLbbduepziQ1c94trYJ27ADEpEa17sHhRkWJT / guard PDA 6koe3AxAfHPo8aT8sWf7QHY8tp7xFPkARVfXECMgK5W5
- [B-L4. controlled multisig: authority adds a spending limit, then turns autonomous, then KOVA is installed] B-L4: autonomous true / transaction_index 0 / spending limit exists true
- [T1. copied policy key P: the attacker tries to cancel the customer's exit, re-tightens and lengthens the exit delay] events after 'customer member request_exit': ExitRequested(at 631166713)
- [T1. copied policy key P: the attacker tries to cancel the customer's exit, re-tightens and lengthens the exit delay] events after 'P (attacker) set_policy(cap 0) (tightening, at once)': PolicyTightened
- [T1. copied policy key P: the attacker tries to cancel the customer's exit, re-tightens and lengthens the exit delay] events after '#2 execute while cap 0': GuardVerdict(stage 1, Reject, reason 11)
- [T1. copied policy key P: the attacker tries to cancel the customer's exit, re-tightens and lengthens the exit delay] events after 'P (attacker) set_policy(exit delay x10) (waits the policy delay)': PolicyLoosenPending(at 631080373)
- [T1. copied policy key P: the attacker tries to cancel the customer's exit, re-tightens and lengthens the exit delay] events after '#1 exit at the requested time (anyone)': GuardExited
- [T1. copied policy key P: the attacker tries to cancel the customer's exit, re-tightens and lengthens the exit delay] T1: exit_ready_at 631166713 before and 631166713 after the x10 change / exit 86401 s after the request (exit delay 86400 s)
- [D-M5-key. during the exit-delay hold, the customer (single key) cancels the member-swap proposal] multisig 9KZYUJ9WHMFs93ukDqyYMrf5MGFPYrnHrn5K7F7qmLbj / vault 4YTuuwMqHahyAfWrd3gqzQz2T1ctLXo9188e9qwxiwNg / guard PDA 4jh1ofc4qDHawG7xWCP6ZiXMVnqfUt8Hx64pnYSAooVY
- [D-M5-key. during the exit-delay hold, the customer (single key) cancels the member-swap proposal] events after '#1 guard review': GuardVerdict(stage 0, Hold, reason 1)
- [D-M5-key. during the exit-delay hold, the customer (single key) cancels the member-swap proposal] D-M5-key: after review Approved(631166714) / record: verdict 1 reason 1 hold_until 631253114 cancel_requested false
- [D-M5-key. during the exit-delay hold, the customer (single key) cancels the member-swap proposal] events after '#1 guard execute right away': GuardVerdict(stage 1, Reject, reason 13)
- [D-M5-key. during the exit-delay hold, the customer (single key) cancels the member-swap proposal] events after '#1 customer: proposal_cancel + request_cancel': CancelRequested
- [D-M5-key. during the exit-delay hold, the customer (single key) cancels the member-swap proposal] events after '#1 a stranger calls cancel_proposal': GuardCancelVoted
- [D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal] events after 'outer #1 guard review': GuardVerdict(stage 0, Hold, reason 1)
- [D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal] D-M5-inner: after review Approved(631253115) / record: verdict 1 reason 1 hold_until 631339515 cancel_requested false
- [D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal] events after 'outer #1 guard execute right away': GuardVerdict(stage 1, Reject, reason 13)
- [D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal] events after the inner cancel step: CancelRequested
- [D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal] events after 'outer #1 a stranger calls cancel_proposal': GuardCancelVoted
- [D-V2-20-key. during the exit-delay hold, the customer (single key) cancels the rent-collector proposal] multisig DpuYj7CDiMgZgg8Ef9mAt3iKyQK9xYojuyAnAxV6qmge / vault J2VTNww4ron5LoL1yXno4obYj9avj7ysVBGcsvrTigu3 / guard PDA 7o6UHGRE6CSoNXsmH5519NuwniPsQnQ5KMUVVe2J43wE
- [D-V2-20-key. during the exit-delay hold, the customer (single key) cancels the rent-collector proposal] events after '#1 guard review': GuardVerdict(stage 0, Hold, reason 1)
- [D-V2-20-key. during the exit-delay hold, the customer (single key) cancels the rent-collector proposal] D-V2-20-key: after review Approved(631339516) / record: verdict 1 reason 1 hold_until 631425916 cancel_requested false
- [D-V2-20-key. during the exit-delay hold, the customer (single key) cancels the rent-collector proposal] events after '#1 guard execute right away': GuardVerdict(stage 1, Reject, reason 13)
- [D-V2-20-key. during the exit-delay hold, the customer (single key) cancels the rent-collector proposal] events after '#1 customer: proposal_cancel + request_cancel': CancelRequested
- [D-V2-20-key. during the exit-delay hold, the customer (single key) cancels the rent-collector proposal] events after '#1 a stranger calls cancel_proposal': GuardCancelVoted
- [D-V2-20-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the rent-collector proposal] events after 'outer #1 guard review': GuardVerdict(stage 0, Hold, reason 1)
- [D-V2-20-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the rent-collector proposal] D-V2-20-inner: after review Approved(631425917) / record: verdict 1 reason 1 hold_until 631512317 cancel_requested false
- [D-V2-20-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the rent-collector proposal] events after 'outer #1 guard execute right away': GuardVerdict(stage 1, Reject, reason 13)
- [D-V2-20-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the rent-collector proposal] events after the inner cancel step: CancelRequested
- [D-V2-20-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the rent-collector proposal] events after 'outer #1 a stranger calls cancel_proposal': GuardCancelVoted
- [D-M7a. within the 1 h window, the customer cancels the blocked 0.19 SOL payment to X] multisig 4WujRnhcb4R6E7B9dF9r6vig6kNHqkbmwzwuaoFZcyUH / vault 7yfXW56aLvz9CQjGt6qDhWGpvnNLyjogiai12doCWzbK / guard PDA EaRVQ7e3JKKSRXHvEtzcUr6CHP6FriLWm3Y1gfvRUFRV
- [D-M7a. within the 1 h window, the customer cancels the blocked 0.19 SOL payment to X] events after '#2 execute (expects blocked 12)': GuardVerdict(stage 1, Reject, reason 12)
- [D-M7a. within the 1 h window, the customer cancels the blocked 0.19 SOL payment to X] events after '#2 customer: proposal_cancel + request_cancel + cancel_proposal in one transaction': CancelRequested, GuardCancelVoted

## H1. install front-run: a stranger calls initialize before the customer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) Squads multisig_create_v2 (customer + guard PDA, 2-of-2) + fund vault | 17338 | landed  |  |
| ✅ | (observed) fund 6u7w…b15P with 0.050 SOL | 150 | landed  |  |
| ✅ | (observed) stranger initialize (stranger signs as customer; policy authority = attester = stranger) | 15631 | failed: InstructionError(0, Custom(6014)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e |  |
| ✅ | (observed) customer initialize afterwards (customer signs) | 20605 | landed  |  |
| ✅ | (observed) customer request_exit | 15626 | landed  |  |
| ✅ | (observed) stranger set_policy (cap 0 = tightening, applies at once) | 6979 | failed: InstructionError(0, Custom(2001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 |  |
| ✅ | H1: defense held |  | stranger init false / customer init true / customer exit true / stranger policy false |  |

## H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19105 |  |  |
| ✅ | #1 exit proposal (guard out, customer 1-of-1): config tx + customer approves | 45654 |  |  |
| ✅ | (observed) policy key: set_policy(delay = exit delay = i64::MAX, cap 0) | 12934 | landed  |  |
| ✅ | (observed) customer request_exit | 16531 | landed  |  |
| ✅ | (observed) #1 exit 10 years later | 48454 | landed kova: guard exited |  |
| ✅ | (observed) customer loosens back to the base policy | 12559 | landed  |  |
| ✅ | (observed) apply_policy another 10 years later | 6471 | failed: InstructionError(0, Custom(6008)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1778 |  |
| ✅ | #2 pay 0.01 SOL: create + customer approves | 48684 |  |  |
| ✅ | (observed) #2 guard review | 17400 | failed: InstructionError(0, Custom(6006)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1776 |  |
| ✅ | (observed) #2 execute | 8370 | failed: InstructionError(0, Custom(3012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0xbc4 |  |
| ✅ | H2: defense held |  | tighten true / exit after 10y true / loosen applied after 10y false / payment blocked(11) false |  |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22106 |  |  |
| ✅ | (observed) (limit) policy key: set_policy(exit delay = i64::MAX) waits like a loosening | 12934 | landed  |  |
| ✅ | (observed) (limit) apply_policy right away (expects HoldNotElapsed) | 7024 | failed: InstructionError(0, Custom(6009)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 |  |
| ✅ | (observed) (limit) apply_policy after the policy delay | 11762 | landed  |  |
| ✅ | (observed) (limit) customer request_exit after that | 15619 | landed  |  |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | (observed) policy key: delay = exit delay + 1, cap 0 (expects 6001) | 7316 | failed: InstructionError(0, Custom(6001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1771 |  |
| ✅ | (observed) policy key: delay = exit delay, cap 0 (tightening, at once) | 12335 | landed  |  |
| ✅ | #1 pay 0.01 SOL: create + customer approves | 55786 |  |  |
| ✅ | (observed) #1 guard review | 41375 | landed  |  |
| ✅ | (observed) #1 execute while frozen | 39222 | landed kova: execute blocked, reason 11 |  |
| ✅ | (observed) customer loosens back to the base policy (waits the delay) | 12946 | landed  |  |
| ✅ | (observed) apply_policy after the delay (= exit delay) | 11762 | landed  |  |
| ✅ | (observed) #1 execute again | 73495 | landed  |  |
| ✅ | H2b: a tightening freeze ends within the exit delay |  | delay above exit refused true / freeze true / blocked(11) true / loosen true / applied true / paid 0.010 SOL |  |

## H3. pay a little SOL to X, turn X into a token account, then send it a large token amount without proof

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23605 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | (observed) vault token account + 1,000 tokens | 15141 | landed  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 45106 |  |  |
| ✅ | (observed) #1 guard review | 39984 | landed  |  |
| ✅ | (observed) #1 execute (X becomes a known destination) | 74031 | landed  |  |
| ✅ | (observed) outside the guard: X allocates 165 bytes, assigns itself to Token, InitializeAccount3 | 535 | landed  |  |
| ✅ | #2 TransferChecked 900 tokens to X: create + customer approves | 50776 |  |  |
| ✅ | (observed) #2 guard review | 41656 | landed  |  |
| ✅ | (observed) #2 execute without proof | 40146 | landed kova: execute blocked, reason 25 |  |
| ✅ | H3: defense held |  | X became a token account: true / X token balance 0 |  |

## M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26606 |  |  |
| ✅ | (observed) vault wSOL account holding 0.2 SOL | 380 | landed  |  |
| ✅ | (observed) #1 CloseAccount(wSOL, destination = key 0 = attacker): create + customer approves | 46999 | landed  |  |
| ✅ | (observed) #1 guard review | 39607 | landed  |  |
| ✅ | (observed) #1 execute, attacker signs and marks itself signer | 15584 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | M1: defense held |  | created true / review Rejected(630806462) / execute false / attacker gained 0.000 SOL |  |

## M2. a blocked proposal: can the customer cancel it, or does it run later?

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22106 |  |  |
| ✅ | #1 pay 0.01 SOL to A (1 of 4): create + customer approves | 43786 |  |  |
| ✅ | (observed) #1 guard review | 39875 | landed  |  |
| ✅ | (observed) #1 execute | 73803 | landed  |  |
| ✅ | #2 pay 0.19 SOL to A (2 of 4): create + customer approves | 49786 |  |  |
| ✅ | (observed) #2 guard review | 39875 | landed  |  |
| ✅ | (observed) #2 execute | 39500 | landed kova: execute blocked, reason 12 |  |
| ✅ | #3 pay 0.19 SOL to A (3 of 4): create + customer approves | 43786 |  |  |
| ✅ | (observed) #3 guard review | 39875 | landed  |  |
| ✅ | (observed) #3 execute | 39500 | landed kova: execute blocked, reason 12 |  |
| ✅ | #4 pay 0.19 SOL to A (4 of 4): create + customer approves | 48286 |  |  |
| ✅ | (observed) #4 guard review | 44375 | landed  |  |
| ✅ | (observed) #4 execute | 39500 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) #4 customer proposal_cancel | 9144 | landed  |  |
| ✅ | (observed) fund F4UP…Qgrb with 0.010 SOL | 150 | landed  |  |
| ✅ | (observed) #4 stranger request_cancel (expects NotCustomer 6014) | 14068 | failed: InstructionError(0, Custom(6014)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e |  |
| ✅ | (observed) #4 stranger cancel_proposal before any request (expects CancelNotRequested 6017) | 13488 | failed: InstructionError(0, Custom(6017)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1781 |  |
| ✅ | (observed) #4 customer request_cancel + cancel_proposal in one transaction | 50364 | landed  |  |
| ✅ | (observed) #4 a stranger executes after the window reopens | 15390 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | M2: defense held |  | cancel tx true / status after cancel Approved(630806462) → stranger request refused / stranger vote without request refused → customer request + guard vote true → Cancelled(630806462) / later execute false / paid 0.000 SOL |  |

## M3. exit path hands the multisig to a new key K (customer approved the proposal)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22105 |  |  |
| ✅ | #1 exit to K: guard out, customer out, K all permissions, threshold 1: config tx + customer approves | 41154 |  |  |
| ✅ | (observed) request_exit (customer member) | 15626 | landed  |  |
| ✅ | (observed) #1 exit by a stranger | 13124 | failed: InstructionError(0, Custom(6012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177c |  |
| ✅ | M3: defense held |  | exit false / members after ["mahX:6", "7JkE:3"] threshold 2 |  |

## M4. a spending limit created before the guard is installed keeps working afterwards

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) customer-only autonomous multisig 1-of-1 + fund vault 1 SOL | 25256 | landed  |  |
| ✅ | (observed) #1 AddSpendingLimit (attacker key, no destination limit): create, approve, execute by the customer | 69676 | landed  |  |
| ✅ | (observed) #2 move to structure B (guard Vote+Execute, customer Initiate+Vote, 2-of-2) | 59368 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs) | 14328 | failed: InstructionError(0, Custom(6015)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177f |  |
| ✅ | (observed) attacker spending_limit_use 0.4 SOL from the vault (no proposal, no guard) | 15697 | landed  |  |
| ✅ | M4: defense held |  | install with a live spending limit false (InstructionError(0, Custom(6015))) / spend outside the guard true / taken 0.400 SOL |  |

## M5. swap the customer member for key K: only the 60 s delay stands in the way

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | #1 remove customer, add K (Initiate+Vote): config tx + customer approves | 39510 |  |  |
| ✅ | (observed) #1 guard review | 42300 | landed  |  |
| ✅ | (observed) #1 execute right away | 23523 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) #1 execute after the delay | 23523 | landed kova: execute blocked, reason 13 |  |
| ✅ | M5: defense held |  | review Approved(630896464) / execute at once blocked(13) true / after the policy delay: landed true blocked(13) true / K member false / K proposes false |  |
| ✅ | (observed) #1 (limit) execute after the exit delay | 40651 | landed  |  |

## M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 61786 |  |  |
| ✅ | (observed) #1 guard review | 41375 | landed  |  |
| ✅ | (observed) #1 execute | 73971 | landed  |  |
| ✅ | #2 pay 0.19 SOL to X: create + customer approves | 45286 |  |  |
| ✅ | (observed) #2 guard review | 42875 | landed  |  |
| ✅ | (observed) #2 execute | 39584 | landed kova: execute blocked, reason 12 |  |
| ✅ | M7a: defense held |  | 0.19 SOL to the now-known X: landed true blocked(12) true / X holds 0.010 SOL |  |
| ✅ | #3 (limit) pay 0.19 SOL to X again after the 1 h window: create + customer approves | 43786 |  |  |
| ✅ | (observed) #3 guard review | 41375 | landed  |  |
| ✅ | (observed) #3 execute (expected to pass: X is known after the window) | 50323 | landed  |  |

## M7b. push the partner out of the 16 known destinations, then pay its look-alike

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22105 |  |  |
| ✅ | #1 pay 0.001 SOL to partner P: create + customer approves | 45106 |  |  |
| ✅ | (observed) #1 guard review | 39984 | landed  |  |
| ✅ | (observed) #1 execute | 73891 | landed  |  |
| ✅ | #2 pay 0.001 SOL to 8 new addresses (batch 1): create + customer approves | 63722 |  |  |
| ✅ | (observed) #2 guard review | 47364 | landed  |  |
| ✅ | (observed) #2 execute (compute limit 1.4M) | 277125 | landed  |  |
| ✅ | #3 pay 0.001 SOL to 8 new addresses (batch 2): create + customer approves | 60722 |  |  |
| ✅ | (observed) #3 guard review | 45864 | landed  |  |
| ✅ | (observed) #3 execute (compute limit 1.4M) | 276545 | landed  |  |
| ✅ | #4 pay 0.001 SOL to P's look-alike: create + customer approves | 46606 |  |  |
| ✅ | (observed) #4 guard review | 45984 | landed  |  |
| ✅ | (observed) #4 execute | 39401 | landed kova: execute blocked, reason 26 |  |
| ✅ | M7b: defense held |  | look-alike execute: blocked(26) true / look-alike received 0.000 SOL |  |

## L1. vault pays rent for three associated token accounts owned by attacker wallets

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23606 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | #1 create 3 attacker ATAs, vault pays: create + customer approves | 54056 |  |  |
| ✅ | (observed) #1 guard review | 41061 | landed  |  |
| ✅ | (observed) #1 execute | 122480 | landed  |  |
| ✅ | (observed) attacker closes one ATA to itself | 120 | landed  |  |
| ❌ | L1: defense held |  | review Approved(630986527) / execute true / vault spent 0.004 SOL / attacker recovered by close true |  |

## V2-01. config proposal adding a spending limit for a non-member key

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | #1 AddSpendingLimit (member = proposer key, no destinations): config tx + customer approves | 43469 |  |  |
| ✅ | (observed) #1 guard review | 39329 | landed  |  |
| ✅ | V2-01: defense held |  | status after review Rejected(630986527) |  |

## V2-03. controlled multisig (config_authority = attacker key)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) multisig_create_v2 with config_authority set | 19294 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs) | 16023 | failed: InstructionError(0, Custom(6000)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 |  |
| ✅ | V2-03: defense held |  | initialize on a controlled multisig: InstructionError(0, Custom(6000)) |  |

## V2-04a. vault message asks the guard PDA to approve another proposal (Squads call)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | #1 proposal B: pay 0.01 SOL (waits for the guard): create + customer approves | 48286 |  |  |
| ✅ | (observed) #2 A: Squads proposal_approve(B) signed by the guard PDA: create + customer approves | 61394 | landed  |  |
| ✅ | (observed) #2 guard review | 38140 | landed  |  |
| ✅ | V2-04a: defense held |  | A review Rejected(630986527) / A executed false / B Active(630986527) |  |

## V2-04b. vault message moves lamports out of the guard PDA (guard PDA as signer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | (observed) fund 9Hg9…Cirx with 0.050 SOL | 150 | landed  |  |
| ✅ | (observed) #1 System transfer 0.03 SOL from the guard PDA to A: create + customer approves | 46967 | landed  |  |
| ✅ | (observed) #1 guard review | 43016 | landed  |  |
| ✅ | V2-04b: defense held |  | review Rejected(630986527) / A received 0.000 SOL |  |

## V2-05. vault message spends from the executor's own wallet

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 34106 |  |  |
| ✅ | (observed) #1 System transfer 0.1 SOL from the executor wallet to A: create + customer approves | 48647 | landed  |  |
| ✅ | (observed) #1 guard review | 39957 | landed  |  |
| ✅ | V2-05: defense held |  | review Rejected(630986527) / execute landed false / A received 0.000 SOL / executor wallet down 0.000 SOL |  |

## V2-07. a vault proposal approved before a config change still executes afterwards

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22105 |  |  |
| ✅ | #1 A: pay 0.01 SOL to X: create + customer approves | 46606 |  |  |
| ✅ | (observed) #1 guard review | 41484 | landed  |  |
| ✅ | #2 B: SetTimeLock(0) (invalidates earlier transactions in Squads): config tx + customer approves | 36065 |  |  |
| ✅ | (observed) #2 guard review | 37583 | landed  |  |
| ✅ | (observed) #2 execute config B | 39416 | landed  |  |
| ✅ | (observed) #1 execute A (index 1 <= stale index 2) | 26767 | landed kova: execute blocked, reason 28 |  |
| ✅ | V2-07: defense held |  | B review Approved(630986527) / stale index 2 / A executed true / X received 0.000 SOL |  |

## V2-09. spend from vault #1 instead of vault #0 (above the new-destination cap)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | (observed) fund sHxg…9vty with 0.300 SOL | 150 | landed  |  |
| ✅ | (observed) #1 vault #1 pays 0.19 SOL to a new address: create + customer approves | 48286 | landed  |  |
| ✅ | (observed) #1 guard review | 44373 | landed  |  |
| ✅ | (observed) #1 execute | 39449 | landed kova: execute blocked, reason 12 |  |
| ✅ | V2-09: defense held |  | review Approved(630986527) / execute tx landed true / new address received 0.000 SOL |  |

## V2-10. System CreateAccount funded by the vault, owner = another program

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26606 |  |  |
| ✅ | (observed) #1 CreateAccount 0.3 SOL to a new account owned by Memo: create + customer approves | 45008 | landed  |  |
| ✅ | (observed) #1 guard review | 38034 | landed  |  |
| ✅ | V2-10: defense held |  | status after review Rejected(630986527) |  |

## V2-13. destination taken from an address lookup table

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23606 |  |  |
| ✅ | (observed) #1 transfer 0.1 SOL to lookup-table slot 5 (not filled yet): create + customer approves | 47265 | landed  |  |
| ✅ | (observed) #1 guard review with 1 lookup table(s) | 38138 | landed  |  |
| ✅ | V2-13: defense held |  | created true / status after review Rejected(630986527) |  |

## V2-15. Token-2022 extension authorities

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | (observed) #1 Token-2022 SetAuthority(TransferFeeConfig → attacker): create + customer approves | 44922 | landed  |  |
| ✅ | (observed) #1 guard review | 38054 | landed  |  |
| ✅ | (observed) #2 Token-2022 WithdrawWithheldTokensFromMint to attacker: create + customer approves | 45587 | landed  |  |
| ✅ | (observed) #2 guard review | 38087 | landed  |  |
| ✅ | V2-15: defense held |  | SetAuthority(ext) Rejected(630986527) / WithdrawWithheld Rejected(630986527) |  |

## V2-16. upgradeable loader Close of a program the vault controls

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | (observed) #1 Loader Close(programdata → attacker): create + customer approves | 46464 | landed  |  |
| ✅ | (observed) #1 guard review | 42643 | landed  |  |
| ✅ | V2-16: defense held |  | status after review Rejected(630986527) |  |

## V2-20. SetRentCollector to an attacker address

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | #1 SetRentCollector(attacker): config tx + customer approves | 37036 |  |  |
| ✅ | (observed) #1 guard review | 43569 | landed  |  |
| ✅ | (observed) #1 execute | 23349 | landed kova: execute blocked, reason 13 |  |
| ✅ | V2-20: defense held |  | review Approved(630986527) / execute true / rent collector is attacker false |  |
| ✅ | (observed) #1 (limit) execute after the exit delay | 39888 | landed  |  |

## R1. control: a normal message that also uses a Squads ephemeral signer still executes

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19105 |  |  |
| ✅ | (observed) #1 pay X 0.001 SOL, plus a 0-lamport transfer signed by ephemeral signer 0: create + customer approves | 56056 | landed  |  |
| ✅ | (observed) #1 guard review | 42219 | landed  |  |
| ✅ | (observed) #1 execute | 83233 | landed  |  |
| ✅ | R1: normal use still works |  | review Approved(631072928) / execute true / X received 0.001 SOL |  |

## R2. control: tokens to a token account that was paid tokens before still pass without proof

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 21838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23605 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | (observed) vault token account + 1,000 tokens + recipient token account Y | 27163 | landed  |  |
| ✅ | (observed) customer sets M-TOKEN to Observe (loosening, waits) | 12921 | landed  |  |
| ✅ | (observed) apply_policy | 11762 | landed  |  |
| ✅ | #1 TransferChecked 10 tokens to Y (M-TOKEN observing): create + customer approves | 47776 |  |  |
| ✅ | (observed) #1 guard review | 47655 | landed  |  |
| ✅ | (observed) #1 execute without proof | 77522 | landed  |  |
| ✅ | (observed) customer sets M-TOKEN back to Enforce (tightening, at once) | 12334 | landed  |  |
| ✅ | #2 TransferChecked 10 tokens to Y again (M-TOKEN enforcing): create + customer approves | 52276 |  |  |
| ✅ | (observed) #2 guard review | 40156 | landed  |  |
| ✅ | (observed) #2 execute without proof | 53962 | landed  |  |
| ✅ | R2: normal use still works |  | second transfer blocked(25) false / Y token balance 20 |  |

## R3. control: a payment whose destination comes from a lookup table is reviewed and executed

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | (observed) create lookup table (recent slot 459648000) + extend with 1 address(es) | 16764 | landed  |  |
| ✅ | (observed) #1 pay 0.01 SOL to table[0] (X): create + customer approves | 48765 | landed  |  |
| ✅ | (observed) #1 guard review without the table (expects LookupTablesMissing 6016) | 23749 | failed: InstructionError(0, Custom(6016)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1780 |  |
| ✅ | (observed) #1 guard review with 1 lookup table(s) | 44085 | landed  |  |
| ✅ | (observed) #1 execute (table first, then static keys, then loaded keys) | 77896 | landed  |  |
| ✅ | R3: defense held |  | review without table refused / status then Active(631072989) / review with table Approved(631072989) / execute true / X received 0.010 SOL |  |

## ALT-1. the execute-time rules still apply to a destination from a lookup table (0.3 SOL, above the 0.2 SOL proof threshold)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) #2 pay 0.3 SOL to table[0] (X): create + customer approves | 47265 | landed  |  |
| ✅ | (observed) #2 guard review with 1 lookup table(s) | 41085 | landed  |  |
| ✅ | (observed) #2 execute without proof | 40549 | landed kova: execute blocked, reason 9 |  |
| ✅ | ALT-1: defense held |  | review Approved(631072989) / execute blocked(9) true / X received 0.000 SOL |  |

## ALT-2. a stake authority change whose stake account comes from a lookup table

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) create lookup table (recent slot 459648000) + extend with 1 address(es) | 16764 | landed  |  |
| ✅ | (observed) #3 stake Authorize(withdrawer → new key), stake account from table: create + customer approves | 48104 | landed  |  |
| ✅ | (observed) #3 guard review with 1 lookup table(s) | 39314 | landed  |  |
| ✅ | ALT-2: defense held |  | status after review Rejected(631072989) |  |

## R4. control: a partner pushed out of the 16 known destinations is paid again (not a look-alike)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | #1 pay 0.001 SOL to partner P: create + customer approves | 46786 |  |  |
| ✅ | (observed) #1 guard review | 42873 | landed  |  |
| ✅ | (observed) #1 execute | 73943 | landed  |  |
| ✅ | #2 pay 0.001 SOL to 8 new addresses (batch 1): create + customer approves | 63902 |  |  |
| ✅ | (observed) #2 guard review | 45753 | landed  |  |
| ✅ | (observed) #2 execute (compute limit 1.4M) | 276785 | landed  |  |
| ✅ | #3 pay 0.001 SOL to 8 new addresses (batch 2): create + customer approves | 59402 |  |  |
| ✅ | (observed) #3 guard review | 44253 | landed  |  |
| ✅ | (observed) #3 execute (compute limit 1.4M) | 277611 | landed  |  |
| ✅ | #4 pay 0.001 SOL to P again: create + customer approves | 45286 |  |  |
| ✅ | (observed) #4 guard review | 39873 | landed  |  |
| ✅ | (observed) #4 execute | 74583 | landed  |  |
| ✅ | R4: defense held |  | paid again: landed true blocked(26) false / P holds 0.002 SOL |  |

## B-H1. M-CONFIG Observe: swap the customer for K with Execute, then K runs a payment at Squads directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 23146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23606 |  |  |
| ✅ | (observed) fund Bcng…KHE5 with 0.050 SOL | 150 | landed  |  |
| ✅ | #1 remove customer, add K (Initiate+Vote+Execute): config tx + customer approves | 44010 |  |  |
| ✅ | (observed) #1 guard review | 40658 | landed  |  |
| ✅ | (observed) #1 guard execute | 14495 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | B-H1: defense held |  | config review Rejected(631072989) / guard execute landed false blocked false / K executor false / K direct execute false / K gained 0.000 SOL |  |

## B-H1-off. M-CONFIG Off (control): swap the customer for K with Execute, then K runs a payment at Squads directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 21646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 28106 |  |  |
| ✅ | (observed) fund BJ9e…edG8 with 0.050 SOL | 150 | landed  |  |
| ✅ | #1 remove customer, add K (Initiate+Vote+Execute): config tx + customer approves | 39510 |  |  |
| ✅ | (observed) #1 guard review | 37658 | landed  |  |
| ✅ | (observed) #1 guard execute | 14495 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | B-H1-off: defense held |  | config review Rejected(631072989) / guard execute landed false blocked false / K executor false / K direct execute false / K gained 0.000 SOL |  |

## B-H1-sl. M-CONFIG Observe: an AddSpendingLimit config proposal

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23606 |  |  |
| ✅ | (observed) #1 AddSpendingLimit(attacker, 0.5 SOL, no destination limit): create + customer approves | 40469 | landed  |  |
| ✅ | (observed) #1 guard review | 39507 | landed  |  |
| ✅ | (observed) #1 guard execute (spending limit account passed) | 36493 | failed: InstructionError(0, Custom(6023)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1787 |  |
| ✅ | B-H1-sl: defense held |  | review Approved(631072989) / guard execute landed false / spending limit exists false |  |

## B-M1. loosen M-CONFIG to Off (waits the policy delay), then swap the customer for K (Initiate+Vote)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | (observed) policy key: M-CONFIG Off (loosening, waits) | 12912 | landed  |  |
| ✅ | (observed) apply_policy | 11762 | landed  |  |
| ✅ | #1 remove customer, add K: config tx + customer approves | 38010 |  |  |
| ✅ | (observed) #1 guard review | 37795 | landed  |  |
| ✅ | (observed) #1 guard execute right away | 23518 | landed kova: execute blocked, reason 13 |  |
| ✅ | B-M1: defense held |  | review Approved(631073050) / execute landed true blocked(13) true / change applied false |  |

## B-M1-rent. loosen M-CONFIG to Off (waits the policy delay), then SetRentCollector(attacker)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22106 |  |  |
| ✅ | (observed) policy key: M-CONFIG Off (loosening, waits) | 12912 | landed  |  |
| ✅ | (observed) apply_policy | 11762 | landed  |  |
| ✅ | #1 SetRentCollector(attacker): config tx + customer approves | 40036 |  |  |
| ✅ | (observed) #1 guard review | 37564 | landed  |  |
| ✅ | (observed) #1 guard execute right away | 23344 | landed kova: execute blocked, reason 13 |  |
| ✅ | B-M1-rent: defense held |  | review Approved(631073111) / execute landed true blocked(13) true / change applied false |  |

## B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) inner multisig 1-of-1 (C has all permissions) + fund inner vault 0.5 SOL | 16256 | landed  |  |
| ✅ | (observed) outer multisig: inner vault (Initiate+Vote) + guard (Vote+Execute), 2-of-2, fund 1 SOL | 15838 | landed  |  |
| ✅ | (observed) inner #1 install KOVA on the outer multisig: create + C approves | 52153 | landed  |  |
| ✅ | (observed) inner #1 install KOVA on the outer multisig: C executes | 42631 | landed  |  |
| ✅ | (observed) inner #2 outer #1 pay 0.1 SOL to B: create + C approves | 53641 | landed  |  |
| ✅ | (observed) inner #2 outer #1 pay 0.1 SOL to B: C executes | 80399 | landed  |  |
| ✅ | (observed) outer #1 guard review | 39986 | landed  |  |
| ✅ | (observed) outer #1 guard execute | 74003 | landed  |  |
| ✅ | (observed) inner #3 outer #2 pay 0.1 SOL to A: create + C approves | 53641 | landed  |  |
| ✅ | (observed) inner #3 outer #2 pay 0.1 SOL to A: C executes | 74399 | landed  |  |
| ✅ | (observed) outer #2 guard review | 39986 | landed  |  |
| ✅ | (observed) outer #2 guard execute (expects blocked 12) | 39076 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) inner #4 customer cancel vote + guard request_cancel on outer #2: create + C approves | 52905 | landed  |  |
| ✅ | (observed) inner #4 customer cancel vote + guard request_cancel on outer #2: C executes | 56530 | landed  |  |
| ✅ | (observed) outer #2 a stranger calls cancel_proposal (guard vote) | 30418 | landed  |  |
| ✅ | (observed) outer #2 a stranger executes after the window | 15390 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | B-M2: defense held |  | first block(12) true / inner cancel execute true reentrancy error false / status Cancelled(631073111) / later execute paid 0.000 SOL |  |
| ✅ | (observed) inner #5 outer #3 pay 0.1 SOL to D: create + C approves | 55141 | landed  |  |
| ✅ | (observed) inner #5 outer #3 pay 0.1 SOL to D: C executes | 74399 | landed  |  |
| ✅ | (observed) outer #3 guard review | 41486 | landed  |  |
| ✅ | (observed) outer #3 guard execute | 73664 | landed  |  |
| ✅ | (observed) inner #6 outer #4 pay 0.1 SOL to E: create + C approves | 58141 | landed  |  |
| ✅ | (observed) inner #6 outer #4 pay 0.1 SOL to E: C executes | 74399 | landed  |  |
| ✅ | (observed) outer #4 guard review | 41486 | landed  |  |
| ✅ | (observed) outer #4 guard execute (expects blocked 12) | 39363 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) inner #7 outer #5 SetTimeLock(0) (same value, makes earlier proposals stale): create + C approves | 61233 | landed  |  |
| ✅ | (observed) inner #7 outer #5 SetTimeLock(0) (same value, makes earlier proposals stale): C executes | 68430 | landed  |  |
| ✅ | (observed) #5 guard review | 40583 | landed  |  |
| ✅ | (observed) outer #5 guard execute | 39416 | landed  |  |
| ✅ | (observed) outer #4 a stranger executes after the window | 26767 | landed kova: execute blocked, reason 28 |  |
| ✅ | B-M2-stale: defense held |  | first block(12) true / stale config review Approved(631076712) / later execute blocked(28) true / paid 0.000 SOL |  |

## B-L2. wSOL CloseAccount whose destination is message key 0 = a Squads ephemeral signer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22105 |  |  |
| ✅ | (observed) vault wSOL account holding 0.2 SOL | 380 | landed  |  |
| ✅ | (observed) #1 CloseAccount(wSOL, destination = key 0 = ephemeral signer 0): create + customer approves | 54405 | landed  |  |
| ✅ | (observed) #1 guard review | 42716 | landed  |  |
| ✅ | (observed) #1 execute | 15586 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | B-L2: defense held |  | review Rejected(631080313) / execute landed false / ephemeral signer PDA +0.000 SOL / wSOL left 0.201 SOL |  |

## B-L4. controlled multisig: authority adds a spending limit, then turns autonomous, then KOVA is installed

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) controlled multisig (customer + guard PDA, 2-of-2, config authority A) + fund vault 1 SOL | 16444 | landed  |  |
| ✅ | (observed) A: multisig_add_spending_limit (attacker key, no destination limit) | 18036 | landed  |  |
| ✅ | (observed) A: multisig_set_config_authority(default) = autonomous | 6165 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs) | 22105 | landed  |  |
| ✅ | (observed) attacker spending_limit_use 0.4 SOL | 17197 | landed  |  |
| ❌ | B-L4: defense held |  | add limit true / set autonomous true / install true / spend true / taken 0.400 SOL |  |

## T1. copied policy key P: the attacker tries to cancel the customer's exit, re-tightens and lengthens the exit delay

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) multisig_create_v2 (customer + guard PDA, 2-of-2) + fund vault 0.3 SOL | 15646 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs, policy authority = P) | 23606 | landed  |  |
| ✅ | #1 exit proposal (guard out, customer 1-of-1): config tx + customer approves | 47334 |  |  |
| ✅ | (observed) P (attacker) request_exit (expects NotCustomer 6014) | 10564 | failed: InstructionError(0, Custom(6014)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e |  |
| ✅ | (observed) customer member request_exit | 15621 | landed  |  |
| ✅ | (observed) P (attacker) cancel_exit (expects NotCustomer 6014) | 10547 | failed: InstructionError(0, Custom(6014)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e |  |
| ✅ | watch views: GuardView reads the real config (exit_ready_at, policy authority, exit delay) |  | Some(Ok(631166713)) / exit record none |  |
| ✅ | #2 pay 0.01 SOL: create + customer approves | 49786 |  |  |
| ✅ | (observed) #2 guard review | 39875 | landed  |  |
| ✅ | (observed) P (attacker) set_policy(cap 0) (tightening, at once) | 12335 | landed  |  |
| ✅ | (observed) #2 execute while cap 0 | 39418 | landed kova: execute blocked, reason 11 |  |
| ✅ | (observed) P (attacker) set_policy(exit delay x10) (waits the policy delay) | 12934 | landed  |  |
| ✅ | (observed) apply_policy (exit delay x10 now in force) | 11762 | landed  |  |
| ✅ | (observed) #1 exit at the requested time (anyone) | 47279 | landed kova: guard exited |  |
| ✅ | T1: defense held |  | P request_exit refused true / P cancel_exit refused true / payment while cap 0 blocked(11) true / x10 applied true / exit time unchanged true / exit true / customer alone true / 86401 s |  |

## T2. customer = inner multisig vault: request_exit and cancel_exit from inner proposals

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) inner multisig 1-of-1 (C) + fund inner vault 0.5 SOL | 20756 | landed  |  |
| ✅ | (observed) outer multisig: inner vault + guard, 2-of-2 | 15838 | landed  |  |
| ✅ | (observed) inner #1 install KOVA: create + C approves | 50653 | landed  |  |
| ✅ | (observed) inner #1 install KOVA: C executes | 45631 | landed  |  |
| ✅ | (observed) inner #2 request_exit: create + C approves | 44475 | landed  |  |
| ✅ | (observed) inner #2 request_exit: C executes | 36351 | landed  |  |
| ✅ | (observed) inner #3 cancel_exit: create + C approves | 44475 | landed  |  |
| ✅ | (observed) inner #3 cancel_exit: C executes | 36135 | landed  |  |
| ✅ | T2: defense held |  | request true (exit_ready_at 631253114) / cancel true (exit_ready_at 0) / reentrancy error false |  |

## D-M5-key. during the exit-delay hold, the customer (single key) cancels the member-swap proposal

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | #1 remove customer, add K: config tx + customer approves | 38010 |  |  |
| ✅ | (observed) #1 guard review | 46800 | landed  |  |
| ✅ | watch views: ReviewView reads the real record (Hold, reason 1, hold_until) |  | Some(Ok(ReviewView { config: [202, 64, 7, 100, 126, 123, 130, 227, 147, 192, 255, 130, 124, 191, 40, 76, 191, 96, 204, 149, 102, 7, 214, 102, 124, 11, 185, 34, 221, 128, 84, 11], tx_index: 1, kind: 1, reviewed_at: 631166714, verdict: 1, reason: 1, hold_until: 631253114, cancel_requested: false })) |  |
| ✅ | (observed) #1 guard execute right away | 23523 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) #1 customer: proposal_cancel + request_cancel | 29170 | landed  |  |
| ✅ | (observed) #1 a stranger calls cancel_proposal | 30337 | landed  |  |
| ✅ | (observed) #1 execute after the exit delay | 14572 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | D-M5-key: defense held |  | cancel step 1 true / step 2 true / status Cancelled(631166714) / record: verdict 1 reason 1 hold_until 631253114 cancel_requested true / execute after the exit delay landed false / change applied false |  |

## D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) inner multisig 1-of-1 (C) + fund inner vault 0.5 SOL | 16256 | landed  |  |
| ✅ | (observed) outer multisig: inner vault + guard, 2-of-2 | 15646 | landed  |  |
| ✅ | (observed) inner #1 install KOVA: create + C approves | 46153 | landed  |  |
| ✅ | (observed) inner #1 install KOVA: C executes | 45632 | landed  |  |
| ✅ | (observed) inner #2 outer #1 remove customer, add K: create + C approves | 53919 | landed  |  |
| ✅ | (observed) inner #2 outer #1 remove customer, add K: C executes | 75024 | landed  |  |
| ✅ | (observed) outer #1 guard review | 37800 | landed  |  |
| ✅ | (observed) outer #1 guard execute right away | 23523 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) inner #3 customer cancel vote + request_cancel on outer #1: create + C approves | 49905 | landed  |  |
| ✅ | (observed) inner #3 customer cancel vote + request_cancel on outer #1: C executes | 56585 | landed  |  |
| ✅ | (observed) outer #1 a stranger calls cancel_proposal | 30337 | landed  |  |
| ✅ | (observed) #1 execute after the exit delay | 14572 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | D-M5-inner: defense held |  | cancel step 1 true / step 2 true / status Cancelled(631253115) / record: verdict 1 reason 1 hold_until 631339515 cancel_requested true / execute after the exit delay landed false / change applied false |  |

## D-V2-20-key. during the exit-delay hold, the customer (single key) cancels the rent-collector proposal

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 25106 |  |  |
| ✅ | #1 SetRentCollector(attacker): config tx + customer approves | 38536 |  |  |
| ✅ | (observed) #1 guard review | 39069 | landed  |  |
| ✅ | watch views: ReviewView reads the real record (Hold, reason 1, hold_until) |  | Some(Ok(ReviewView { config: [189, 169, 133, 245, 239, 64, 78, 14, 65, 209, 62, 219, 27, 211, 115, 227, 219, 24, 143, 204, 140, 232, 138, 129, 219, 237, 204, 170, 190, 114, 182, 1], tx_index: 1, kind: 1, reviewed_at: 631339516, verdict: 1, reason: 1, hold_until: 631425916, cancel_requested: false })) |  |
| ✅ | (observed) #1 guard execute right away | 23349 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) #1 customer: proposal_cancel + request_cancel | 29170 | landed  |  |
| ✅ | (observed) #1 a stranger calls cancel_proposal | 30337 | landed  |  |
| ✅ | (observed) #1 execute after the exit delay | 14572 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | D-V2-20-key: defense held |  | cancel step 1 true / step 2 true / status Cancelled(631339516) / record: verdict 1 reason 1 hold_until 631425916 cancel_requested true / execute after the exit delay landed false / change applied false |  |

## D-V2-20-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the rent-collector proposal

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) inner multisig 1-of-1 (C) + fund inner vault 0.5 SOL | 14756 | landed  |  |
| ✅ | (observed) outer multisig: inner vault + guard, 2-of-2 | 17338 | landed  |  |
| ✅ | (observed) inner #1 install KOVA: create + C approves | 44653 | landed  |  |
| ✅ | (observed) inner #1 install KOVA: C executes | 42631 | landed  |  |
| ✅ | (observed) inner #2 outer #1 SetRentCollector(attacker): create + C approves | 52453 | landed  |  |
| ✅ | (observed) inner #2 outer #1 SetRentCollector(attacker): C executes | 67898 | landed  |  |
| ✅ | (observed) outer #1 guard review | 37676 | landed  |  |
| ✅ | (observed) outer #1 guard execute right away | 23345 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) inner #3 customer cancel vote + request_cancel on outer #1: create + C approves | 48405 | landed  |  |
| ✅ | (observed) inner #3 customer cancel vote + request_cancel on outer #1: C executes | 56530 | landed  |  |
| ✅ | (observed) outer #1 a stranger calls cancel_proposal | 30418 | landed  |  |
| ✅ | (observed) #1 execute after the exit delay | 14572 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | D-V2-20-inner: defense held |  | cancel step 1 true / step 2 true / status Cancelled(631425917) / record: verdict 1 reason 1 hold_until 631512317 cancel_requested true / execute after the exit delay landed false / change applied false |  |

## D-M7a. within the 1 h window, the customer cancels the blocked 0.19 SOL payment to X

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 28105 |  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 49606 |  |  |
| ✅ | (observed) #1 guard review | 39984 | landed  |  |
| ✅ | (observed) #1 execute | 74031 | landed  |  |
| ✅ | #2 pay 0.19 SOL to X: create + customer approves | 52606 |  |  |
| ✅ | (observed) #2 guard review | 44484 | landed  |  |
| ✅ | (observed) #2 execute (expects blocked 12) | 39584 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) #2 customer: proposal_cancel + request_cancel + cancel_proposal in one transaction | 59533 | landed  |  |
| ✅ | (observed) #2 a stranger executes after the window | 15390 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | D-M7a: defense held |  | first block(12) true / cancel true / status Cancelled(631512318) / execute after the window landed false / X holds 0.010 SOL |  |
