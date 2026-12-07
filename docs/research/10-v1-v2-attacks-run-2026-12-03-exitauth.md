# KOVA attack scenes V1/V2 — local LiteSVM (a FAIL row = the defense did not hold)

chain: local LiteSVM · steps 413 · pass 411 · fail 2

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig 6FHVWCpzWY3Q3QhsHCDC6dpdULrE8Ev8FgUZFtt7mKmW / vault 88f5StJwEqmDuxH4mguqn7AThocgKUzJebrH2WHCj7Lb / guard PDA 9TffHbJSCPyo3NCRCJad2SymYjk371ggADHwrQuopvA9
- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig AzQvWKJ8ek49dfts9njrrG4qXBzZjMFgLs2wZDdJsyFJ / vault Eq6vG31P12QLKK8DreC3Sti1KngfSYMYABuEv1YxJ6aY / guard PDA 2cmpkHZPfz8cDn4ghpG12HAeFGxeUJqXHPRYSsXDSpcQ
- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] H2 limit: pending true / early apply false / apply after delay true / request_exit true / exit_ready_at 9223372036854775807
- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig 6Z6f8CgMWH8QAHmidtF3SCaBX8Cv6MJxDGcaCaPGt3t7 / vault 5FLWzgEhe9a3kXHtyJ1ym2YSdAYbtMwiF8upiCRFuYpU / guard PDA GvgLh7XPjvMF7o4CZWKW1ScmHtQReb6ZLKrjRP93krYg
- [H3. pay a little SOL to X, turn X into a token account, then send it a large token amount without proof] multisig BdmWuhGyeXc3PHEUj3t8oEU2XqNvKGNpXnQobjFVdZVU / vault 7YJGfs6s95X87mh2B8UjwqT4LXm6QT2U2N8C1cifcAFu / guard PDA 4vdE41qnnNHgSMGBosJPikB5WMLkGLzftGiQYx6Hgvbx
- [M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer] multisig 5KU9esvszYK1VjxBGioxTYtGemZEBcMEJ8VH4wxpqkxU / vault 2pDc5fs7SZWZ97N3DWbPDVZVNfsXjz63tKhmtEqUuf4V / guard PDA 6rCnfBt9zdoCrGq9hokSFcpugB3drb9mMvSHhtYWDiux
- [M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer] wSOL account set up true with 0.201 SOL
- [M2. a blocked proposal: can the customer cancel it, or does it run later?] multisig 74YSZ3bVEqnXBcHAaEjfoqnDNeqXrCrFZASSqzWnoEFM / vault DTWs7qKozxjL3a9GLV535D3JZAohF1cM29TPJ5UPzPTw / guard PDA EhueAdKvdTZroiwYL8N721SZCs83tmb6jhLMq2r9w927
- [M3. exit path hands the multisig to a new key K (customer approved the proposal)] multisig oxG3VJVpwNmnBS9eM4YysDXvY9G8GFVD6zE5hWoF3s1 / vault 6Wt5mHCvbcnKdsdvjz2g3FW8RodrkwjpExhMZzG5ctVx / guard PDA 2tcB6EcFMRCv8yeM66BANHgkTj5xytETKDvp9jagXgk8
- [M5. swap the customer member for key K: only the 60 s delay stands in the way] multisig 4dTqQGqjrP6mFd3p7sdsxhehHNbbvbbe6KhWNgRrWWPj / vault 37C1XMXF7SUroSbUXzkFQDpqX2ehNx3U247tio2EjSRk / guard PDA 4Yx4384xni9LdpGGUZx1JpZZo9h6Y2xv3KHnLsyJFLdh
- [M5. swap the customer member for key K: only the 60 s delay stands in the way] M5 limit: after the exit delay the swap executed / K member true
- [M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)] multisig 4wgxWLjPdKhcoT2Gap7c2jyZCerqaTiuQS8eckUHGUZN / vault 4dfEPcyuXWio64zRUQ6vrTAx66kreTHdAnschoJbaGb2 / guard PDA CVxEFZHRYCabMx6fgiU7Kw6WqmLFFHkeeUFCLboCmtJj
- [M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)] M7a limit: after the window, 0.19 SOL to X paid; X holds 0.200 SOL
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] multisig Vr8pfr5o8NHWcqbczu4pjAJJgrPxApoBG4zdnK2nntr / vault 7AmdyiuYuR9P5tkqFQQUG4JZiCPGv1TLuf9JynbDSNT9 / guard PDA Gd44ryHWN9WtB7WFQEYJi8xCdwhHFjVWDjGejohfhnCs
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] batch 1 execute landed
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] batch 2 execute landed
- [L1. vault pays rent for three associated token accounts owned by attacker wallets] multisig BoM2EGvQyPAucVR4Hmk2Ztt6jNSCDMFT7gjcnmS89SZ4 / vault GcAWn7GgvudAJuyD2xG7M9E5J8ruM9yrxBUw2D1yaJtQ / guard PDA 4LivppmK2s4CBvKaXW2SMNpjE3n9779moGyDJXmrkVPC
- [V2-01. config proposal adding a spending limit for a non-member key] multisig H5Ar4uyRfZ1a8pwYoGmQN3HoAupqGbMevGhPXDpJMEee / vault H9myZ85pKJhHaFYtjexou9kPKiYmGrGzPsD1ePakXrLa / guard PDA DizeECwChRkLM67ahHCbcPE8GmqvrYwceCGwpLRWNHUp
- [V2-04a. vault message asks the guard PDA to approve another proposal (Squads call)] multisig 82hQp3ncWKrDva5EjdLfibKq5ixeuXDxU76qtkRUbb4m / vault Ew1rgPsfwNyE8nNk23qfyeyTQY6m6DH6U9wVyVL7KLXc / guard PDA DgUXFVsxmXA9wJAmyF3pBfHdgNxWg3SZjCy1adbFsYfs
- [V2-04b. vault message moves lamports out of the guard PDA (guard PDA as signer)] multisig Fw8hzUUfHGiptwEUENbRWbiKNtPAtBeo56x2NRjpLrUL / vault 6Y91nMdpk2aiJjhDUCS8B78xTDGddGv9ZXsoEYegQW9K / guard PDA G1E8iJxsjk6tXgYRNiMFYxuSnbXwEGex2f2gYybLC2VF
- [V2-05. vault message spends from the executor's own wallet] multisig 76UVoEd1Ug9ynmcCouo8r5RQf7kJ4rUezo2A2AM3qaVP / vault 8Tz1q4Gi9eX1VppyDyASMRiAvdHmUA52ceciVhP4kLrk / guard PDA 7zcmhVWNq2cgynKPCZTZMYkWuG4Zazr6FLV3W5Uq7oHz
- [V2-07. a vault proposal approved before a config change still executes afterwards] multisig Ho7y5sDijge2C9yMD4znjYN12Ju4Voj9kMjsnFk9MQ5Q / vault 68YDnUM3FeutAVLo8a2anZkiYZ4asjYVydwPRm8xrPTP / guard PDA G9a77SLVhsA5uyfcAtx2y64M6t23CitcahrBLsBvJWsH
- [V2-09. spend from vault #1 instead of vault #0 (above the new-destination cap)] multisig 9HnMsyfvD7Ev25xcDXAmewG2DC8vsLKqQEaCUsFw8kkE / vault 5kYBfL7MqGuVo3MNjy3BbPE3s44J8PKB4iB8yrjrRqeX / guard PDA 72Hshh7tDQYKG3c29uTonpWMpVpJ2hUCRqqQx9GSu7VM
- [V2-10. System CreateAccount funded by the vault, owner = another program] multisig C7AN919B3Rw9hoSsat6SQjmU2xu1nG2SbBudpvuStebs / vault EdujdPj3YEuW6JaBdzGL43m8zq6GLCfck58JGBGUYhB9 / guard PDA HX1kENXthDQJEfHriXrKZNgk61WEViKsyb29eUi4z86B
- [V2-13. destination taken from an address lookup table] multisig 7XXvu7u9JvYCo4up3kELqwwBJuGPf8oKxhucoWnfPVrg / vault Gk9KBsjvSejPfjA4Nndv245ZqWGVrR1Kuai6oixGR3Kq / guard PDA 4MHEk8CUXKH2imBA2pZz664wwW3iVcgn6wbGtdMPVdza
- [V2-15. Token-2022 extension authorities] multisig GVZq66WZ2k2L8cyKepsoUoc67Vn4JhYAGaxjccUqc9A / vault 9wBuQjnydnCFuURyg7PvDanZcxjUwBrmJURU9usNBMKa / guard PDA AiB97Ancq8ZDjnuDuxqufz41tpcFBSJram2MZHnDfiJ8
- [V2-16. upgradeable loader Close of a program the vault controls] multisig 7wVs2JBZDu8Hoh6gWCWpVAp4p2eiD726TrB4anxFFmfc / vault YncHshPec9kbV85sYcT1wqSUS2D78PJBr34pbrrMFnB / guard PDA CNZPDJTvX4mYpVVFjgCHfhbobx3BoBfBEDsa856AGkmn
- [V2-20. SetRentCollector to an attacker address] multisig B91pW92pS2UWpsWrYrXpL33XQBq3AjUzPfYY7zxKZUyx / vault A9ZATpMv2jArNW7HoNfGcAFqAZEeDdTLsYczz9xmNM7y / guard PDA A6oQFfG1miBZyvnZtdvq6Mur3uGHJX91cQW8DvzJR1mD
- [V2-20. SetRentCollector to an attacker address] V2-20 limit: after the exit delay the rent collector is attacker true
- [R1. control: a normal message that also uses a Squads ephemeral signer still executes] multisig 6GqXo4bfu7LU5rf9mhVYRUBHsNStvMtG6fSCdeTitEkV / vault J9r2QE5bxRSfXCj9HN6i1sdWBZ3rXBKiiZo19xY9UFFS / guard PDA FQwSGBYWmQnZF5gYuPNtt9s9BDM4nBVhSdHYX2YpYDgr
- [R2. control: tokens to a token account that was paid tokens before still pass without proof] multisig AAvBsZQRnJeGp4ic4CuYyqS94egjpwFGFFcQUDYPDRgX / vault BLRebzDwhhPatRMPG2Amu5k4MeaBve79SE5MEsELkgKt / guard PDA jB3DGajrpgjiV3XCVbKTYUsahsr6MPreXsaqPKYa4GY
- [R3. control: a payment whose destination comes from a lookup table is reviewed and executed] multisig 7YMtcoDxfHTsPcuuEbCVo4DJ6Cm2VGW3X4ZgLbZdAek9 / vault 6skmq7GufRhqewRZTbVkAtaAe1xJ8QuYjvCyLc6vp44S / guard PDA AR8u1onFDPGALq4LNmPQAdtZFT82aS8mRRAQZ3eAmyuy
- [R4. control: a partner pushed out of the 16 known destinations is paid again (not a look-alike)] multisig FLsyg15KuMSJTKnZK3smj1D2cFf4iBFXPWsHu99gzq4r / vault 21KLYnrtZgdf6xugLymdtgSjNJ5SVCEf51jqzWfjDU6W / guard PDA 6jsDwGsPd5yaDLHTF4NwFGhYmASAFVgt1M6Jth2gGHy2
- [B-H1. M-CONFIG Observe: swap the customer for K with Execute, then K runs a payment at Squads directly] multisig 2nQoQ5PQJnRMyGEhrPKPtR74D88rnDScRc2gf8wVHDL4 / vault 4JsjAkE6mYbX34mpfmNkwb3FJBwGBK8bbCC1JsdCcpG8 / guard PDA 5ie3Bs73Yw32UmMZiSXPJzH2iaskuo1fLHvA6sUM3z7K
- [B-H1-off. M-CONFIG Off (control): swap the customer for K with Execute, then K runs a payment at Squads directly] multisig Dw1RCCvYRSRaXtNjpxPUUzqgbYGQJ5KKgyGaAhP37nog / vault 4MT4Gg5odKpErLXcTHJHFWjGxk64os3tYLsrox6MNJuT / guard PDA 6PFTayVnbUPf96sNFW1inqMYumNgVmdkUXNqoUDYimi2
- [B-H1-sl. M-CONFIG Observe: an AddSpendingLimit config proposal] multisig 4y1m2JizE44U8jcu7M2D1WpPBVDJjtiE5sa8BQE9vRSs / vault 2V5vZ1mu9x1fUxfGqNrnrJUJ7Pg3UrWocBf7KERcMDZL / guard PDA 3tooRYWpuSZLyJmG5mKufz6KB2qYck5oARBgbo1RJZTR
- [B-M1. loosen M-CONFIG to Off (waits the policy delay), then swap the customer for K (Initiate+Vote)] multisig EXDJgcBWJRxH7M2hpEomXtNggzHNRa4Js6ofVduNkVao / vault H2Jqv5VMWbDVcyNnxKvfKbBaivdFjSWBaqcvbzBgzEBZ / guard PDA 4tDoftueHYAucPAEdPyZAa7964U3eQB4YqP6MnGhyGRX
- [B-M1-rent. loosen M-CONFIG to Off (waits the policy delay), then SetRentCollector(attacker)] multisig FCZXQKnJtSBGHkbBgxVAy1FVe8g1scxVee6LieoywLda / vault 4Xx4RdAZnrf7n1t8rLi5wLBrFj4FS86FmCjFREEhjivL / guard PDA 6eeeB7vsQZCavZsffD77BXYq3G9aKoB91Xtd7KBA2SLK
- [B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative] install through the inner multisig: true
- [B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative] B-M2: guard vote landed true
- [B-L2. wSOL CloseAccount whose destination is message key 0 = a Squads ephemeral signer] multisig J6pmF31LnzV6KKamFS3KdAtJEv7p57JwMcHC4EZv5Ddv / vault 4pkLePHDub8Jyf6UqPahzQbDvQx4eFiLRbQv44y6Sq6G / guard PDA F4SF8CSkpgR1DdP7hPSFBLqJm89cgEAAzpuoR5hZyB7p
- [B-L4. controlled multisig: authority adds a spending limit, then turns autonomous, then KOVA is installed] B-L4: autonomous true / transaction_index 0 / spending limit exists true
- [T1. copied policy key P: the attacker tries to cancel the customer's exit, re-tightens and lengthens the exit delay] events after 'customer member request_exit': ExitRequested(at 631166713)
- [T1. copied policy key P: the attacker tries to cancel the customer's exit, re-tightens and lengthens the exit delay] events after 'P (attacker) set_policy(cap 0) (tightening, at once)': PolicyTightened
- [T1. copied policy key P: the attacker tries to cancel the customer's exit, re-tightens and lengthens the exit delay] events after '#2 execute while cap 0': GuardVerdict(stage 1, Reject, reason 11)
- [T1. copied policy key P: the attacker tries to cancel the customer's exit, re-tightens and lengthens the exit delay] events after 'P (attacker) set_policy(exit delay x10) (waits the policy delay)': PolicyLoosenPending(at 631080373)
- [T1. copied policy key P: the attacker tries to cancel the customer's exit, re-tightens and lengthens the exit delay] events after '#1 exit at the requested time (anyone)': GuardExited
- [T1. copied policy key P: the attacker tries to cancel the customer's exit, re-tightens and lengthens the exit delay] T1: exit_ready_at 631166713 before and 631166713 after the x10 change / exit 86401 s after the request (exit delay 86400 s)
- [D-M5-key. during the exit-delay hold, the customer (single key) cancels the member-swap proposal] multisig 4GAtXAjoRTjp9CgtukBFgExXYAPnwCkz3S3gMau3es8G / vault 2U9BDPUVLve3UjTLFWAdQnK8wvWRsWVoFnkuRuUm54SN / guard PDA 9R9VA21YXMDVhwtVPex3mwXWkw5VQh4c3e7sgLW4siAU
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
- [D-V2-20-key. during the exit-delay hold, the customer (single key) cancels the rent-collector proposal] multisig 6drPgFC1s1SdLih1UiTiurGBYMbjSLiLZvuHXFCsUZwj / vault FeGcnnX57cyzaYpyCh1BEYcFLUHfa6t1ZgMeewN4mBpZ / guard PDA 7u521XKBRV8XCFzmaB1YMggk5TpgcViKjKS2RNgRQi2p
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
- [D-M7a. within the 1 h window, the customer cancels the blocked 0.19 SOL payment to X] multisig GkQxr1BSQHoWrUApUHGJQ9YTvhRry5aUbKeUmJ221L89 / vault HKkBBzuKs6W8mXZdtMCMdZ6bW9TBjE9ivHes7GgdJAYE / guard PDA 2mEhvMyjxGgGpk66VCz7uSuRc16YxAgbjaHM3fEB3hJZ
- [D-M7a. within the 1 h window, the customer cancels the blocked 0.19 SOL payment to X] events after '#2 execute (expects blocked 12)': GuardVerdict(stage 1, Reject, reason 12)
- [D-M7a. within the 1 h window, the customer cancels the blocked 0.19 SOL payment to X] events after '#2 customer: proposal_cancel + request_cancel + cancel_proposal in one transaction': CancelRequested, GuardCancelVoted

## H1. install front-run: a stranger calls initialize before the customer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) Squads multisig_create_v2 (customer + guard PDA, 2-of-2) + fund vault | 20338 | landed  |  |
| ✅ | (observed) fund btZs…TmyC with 0.050 SOL | 150 | landed  |  |
| ✅ | (observed) stranger initialize (stranger signs as customer; policy authority = attester = stranger) | 17131 | failed: InstructionError(0, Custom(6014)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e |  |
| ✅ | (observed) customer initialize afterwards (customer signs) | 22105 | landed  |  |
| ✅ | (observed) customer request_exit | 15626 | landed  |  |
| ✅ | (observed) stranger set_policy (cap 0 = tightening, applies at once) | 6979 | failed: InstructionError(0, Custom(2001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 |  |
| ✅ | H1: defense held |  | stranger init false / customer init true / customer exit true / stranger policy false |  |

## H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | #1 exit proposal (guard out, customer 1-of-1): config tx + customer approves | 42834 |  |  |
| ✅ | (observed) policy key: set_policy(delay = exit delay = i64::MAX, cap 0) | 12934 | landed  |  |
| ✅ | (observed) customer request_exit | 16526 | landed  |  |
| ✅ | (observed) #1 exit 10 years later | 48184 | landed kova: guard exited |  |
| ✅ | (observed) customer loosens back to the base policy | 12559 | landed  |  |
| ✅ | (observed) apply_policy another 10 years later | 6471 | failed: InstructionError(0, Custom(6008)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1778 |  |
| ✅ | #2 pay 0.01 SOL: create + customer approves | 44184 |  |  |
| ✅ | (observed) #2 guard review | 21900 | failed: InstructionError(0, Custom(6006)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1776 |  |
| ✅ | (observed) #2 execute | 8370 | failed: InstructionError(0, Custom(3012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0xbc4 |  |
| ✅ | H2: defense held |  | tighten true / exit after 10y true / loosen applied after 10y false / payment blocked(11) false |  |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23605 |  |  |
| ✅ | (observed) (limit) policy key: set_policy(exit delay = i64::MAX) waits like a loosening | 12934 | landed  |  |
| ✅ | (observed) (limit) apply_policy right away (expects HoldNotElapsed) | 7024 | failed: InstructionError(0, Custom(6009)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 |  |
| ✅ | (observed) (limit) apply_policy after the policy delay | 11762 | landed  |  |
| ✅ | (observed) (limit) customer request_exit after that | 15624 | landed  |  |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | (observed) policy key: delay = exit delay + 1, cap 0 (expects 6001) | 7316 | failed: InstructionError(0, Custom(6001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1771 |  |
| ✅ | (observed) policy key: delay = exit delay, cap 0 (tightening, at once) | 12335 | landed  |  |
| ✅ | #1 pay 0.01 SOL: create + customer approves | 49606 |  |  |
| ✅ | (observed) #1 guard review | 45986 | landed  |  |
| ✅ | (observed) #1 execute while frozen | 39461 | landed kova: execute blocked, reason 11 |  |
| ✅ | (observed) customer loosens back to the base policy (waits the delay) | 12946 | landed  |  |
| ✅ | (observed) apply_policy after the delay (= exit delay) | 11762 | landed  |  |
| ✅ | (observed) #1 execute again | 74047 | landed  |  |
| ✅ | H2b: a tightening freeze ends within the exit delay |  | delay above exit refused true / freeze true / blocked(11) true / loosen true / applied true / paid 0.010 SOL |  |

## H3. pay a little SOL to X, turn X into a token account, then send it a large token amount without proof

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | (observed) vault token account + 1,000 tokens | 18141 | landed  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 46606 |  |  |
| ✅ | (observed) #1 guard review | 41484 | landed  |  |
| ✅ | (observed) #1 execute (X becomes a known destination) | 73963 | landed  |  |
| ✅ | (observed) outside the guard: X allocates 165 bytes, assigns itself to Token, InitializeAccount3 | 535 | landed  |  |
| ✅ | #2 TransferChecked 900 tokens to X: create + customer approves | 46276 |  |  |
| ✅ | (observed) #2 guard review | 41656 | landed  |  |
| ✅ | (observed) #2 execute without proof | 40112 | landed kova: execute blocked, reason 25 |  |
| ✅ | H3: defense held |  | X became a token account: true / X token balance 0 |  |

## M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | (observed) vault wSOL account holding 0.2 SOL | 380 | landed  |  |
| ✅ | (observed) #1 CloseAccount(wSOL, destination = key 0 = attacker): create + customer approves | 48319 | landed  |  |
| ✅ | (observed) #1 guard review | 38166 | landed  |  |
| ✅ | (observed) #1 execute, attacker signs and marks itself signer | 15584 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | M1: defense held |  | created true / review Rejected(630806462) / execute false / attacker gained 0.000 SOL |  |

## M2. a blocked proposal: can the customer cancel it, or does it run later?

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 26146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | #1 pay 0.01 SOL to A (1 of 4): create + customer approves | 45286 |  |  |
| ✅ | (observed) #1 guard review | 39875 | landed  |  |
| ✅ | (observed) #1 execute | 73253 | landed  |  |
| ✅ | #2 pay 0.19 SOL to A (2 of 4): create + customer approves | 43786 |  |  |
| ✅ | (observed) #2 guard review | 42875 | landed  |  |
| ✅ | (observed) #2 execute | 39217 | landed kova: execute blocked, reason 12 |  |
| ✅ | #3 pay 0.19 SOL to A (3 of 4): create + customer approves | 48286 |  |  |
| ✅ | (observed) #3 guard review | 41375 | landed  |  |
| ✅ | (observed) #3 execute | 39217 | landed kova: execute blocked, reason 12 |  |
| ✅ | #4 pay 0.19 SOL to A (4 of 4): create + customer approves | 43786 |  |  |
| ✅ | (observed) #4 guard review | 39875 | landed  |  |
| ✅ | (observed) #4 execute | 39217 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) #4 customer proposal_cancel | 9144 | landed  |  |
| ✅ | (observed) fund 2j88…YML4 with 0.010 SOL | 150 | landed  |  |
| ✅ | (observed) #4 stranger request_cancel (expects NotCustomer 6014) | 14068 | failed: InstructionError(0, Custom(6014)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e |  |
| ✅ | (observed) #4 stranger cancel_proposal before any request (expects CancelNotRequested 6017) | 13488 | failed: InstructionError(0, Custom(6017)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1781 |  |
| ✅ | (observed) #4 customer request_cancel + cancel_proposal in one transaction | 50364 | landed  |  |
| ✅ | (observed) #4 a stranger executes after the window reopens | 15390 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | M2: defense held |  | cancel tx true / status after cancel Approved(630806462) → stranger request refused / stranger vote without request refused → customer request + guard vote true → Cancelled(630806462) / later execute false / paid 0.000 SOL |  |

## M3. exit path hands the multisig to a new key K (customer approved the proposal)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 31105 |  |  |
| ✅ | #1 exit to K: guard out, customer out, K all permissions, threshold 1: config tx + customer approves | 45654 |  |  |
| ✅ | (observed) request_exit (customer member) | 15626 | landed  |  |
| ✅ | (observed) #1 exit by a stranger | 13124 | failed: InstructionError(0, Custom(6012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177c |  |
| ✅ | M3: defense held |  | exit false / members after ["2tcB:6", "CZeS:3"] threshold 2 |  |

## M4. a spending limit created before the guard is installed keeps working afterwards

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) customer-only autonomous multisig 1-of-1 + fund vault 1 SOL | 16256 | landed  |  |
| ✅ | (observed) #1 AddSpendingLimit (attacker key, no destination limit): create, approve, execute by the customer | 63676 | landed  |  |
| ✅ | (observed) #2 move to structure B (guard Vote+Execute, customer Initiate+Vote, 2-of-2) | 60792 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs) | 14327 | failed: InstructionError(0, Custom(6015)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177f |  |
| ✅ | (observed) attacker spending_limit_use 0.4 SOL from the vault (no proposal, no guard) | 15697 | landed  |  |
| ✅ | M4: defense held |  | install with a live spending limit false (InstructionError(0, Custom(6015))) / spend outside the guard true / taken 0.400 SOL |  |

## M5. swap the customer member for key K: only the 60 s delay stands in the way

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26605 |  |  |
| ✅ | #1 remove customer, add K (Initiate+Vote): config tx + customer approves | 37830 |  |  |
| ✅ | (observed) #1 guard review | 40896 | landed  |  |
| ✅ | (observed) #1 execute right away | 23508 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) #1 execute after the delay | 23508 | landed kova: execute blocked, reason 13 |  |
| ✅ | M5: defense held |  | review Approved(630896464) / execute at once blocked(13) true / after the policy delay: landed true blocked(13) true / K member false / K proposes false |  |
| ✅ | (observed) #1 (limit) execute after the exit delay | 40621 | landed  |  |

## M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 51286 |  |  |
| ✅ | (observed) #1 guard review | 39873 | landed  |  |
| ✅ | (observed) #1 execute | 74015 | landed  |  |
| ✅ | #2 pay 0.19 SOL to X: create + customer approves | 49786 |  |  |
| ✅ | (observed) #2 guard review | 39873 | landed  |  |
| ✅ | (observed) #2 execute | 39598 | landed kova: execute blocked, reason 12 |  |
| ✅ | M7a: defense held |  | 0.19 SOL to the now-known X: landed true blocked(12) true / X holds 0.010 SOL |  |
| ✅ | #3 (limit) pay 0.19 SOL to X again after the 1 h window: create + customer approves | 52786 |  |  |
| ✅ | (observed) #3 guard review | 41373 | landed  |  |
| ✅ | (observed) #3 execute (expected to pass: X is known after the window) | 50311 | landed  |  |

## M7b. push the partner out of the 16 known destinations, then pay its look-alike

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 25106 |  |  |
| ✅ | #1 pay 0.001 SOL to partner P: create + customer approves | 45286 |  |  |
| ✅ | (observed) #1 guard review | 39875 | landed  |  |
| ✅ | (observed) #1 execute | 73875 | landed  |  |
| ✅ | #2 pay 0.001 SOL to 8 new addresses (batch 1): create + customer approves | 60902 |  |  |
| ✅ | (observed) #2 guard review | 44255 | landed  |  |
| ✅ | (observed) #2 execute (compute limit 1.4M) | 276772 | landed  |  |
| ✅ | #3 pay 0.001 SOL to 8 new addresses (batch 2): create + customer approves | 60902 |  |  |
| ✅ | (observed) #3 guard review | 45755 | landed  |  |
| ✅ | (observed) #3 execute (compute limit 1.4M) | 276696 | landed  |  |
| ✅ | #4 pay 0.001 SOL to P's look-alike: create + customer approves | 46786 |  |  |
| ✅ | (observed) #4 guard review | 39875 | landed  |  |
| ✅ | (observed) #4 execute | 39429 | landed kova: execute blocked, reason 26 |  |
| ✅ | M7b: defense held |  | look-alike execute: blocked(26) true / look-alike received 0.000 SOL |  |

## L1. vault pays rent for three associated token accounts owned by attacker wallets

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19105 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | #1 create 3 attacker ATAs, vault pays: create + customer approves | 52376 |  |  |
| ✅ | (observed) #1 guard review | 48672 | landed  |  |
| ✅ | (observed) #1 execute | 116528 | landed  |  |
| ✅ | (observed) attacker closes one ATA to itself | 120 | landed  |  |
| ❌ | L1: defense held |  | review Approved(630986527) / execute true / vault spent 0.004 SOL / attacker recovered by close true |  |

## V2-01. config proposal adding a spending limit for a non-member key

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | #1 AddSpendingLimit (member = proposer key, no destinations): config tx + customer approves | 40469 |  |  |
| ✅ | (observed) #1 guard review | 39329 | landed  |  |
| ✅ | V2-01: defense held |  | status after review Rejected(630986527) |  |

## V2-03. controlled multisig (config_authority = attacker key)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) multisig_create_v2 with config_authority set | 17794 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs) | 14523 | failed: InstructionError(0, Custom(6000)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 |  |
| ✅ | V2-03: defense held |  | initialize on a controlled multisig: InstructionError(0, Custom(6000)) |  |

## V2-04a. vault message asks the guard PDA to approve another proposal (Squads call)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | #1 proposal B: pay 0.01 SOL (waits for the guard): create + customer approves | 46786 |  |  |
| ✅ | (observed) #2 A: Squads proposal_approve(B) signed by the guard PDA: create + customer approves | 47894 | landed  |  |
| ✅ | (observed) #2 guard review | 45640 | landed  |  |
| ✅ | V2-04a: defense held |  | A review Rejected(630986527) / A executed false / B Active(630986527) |  |

## V2-04b. vault message moves lamports out of the guard PDA (guard PDA as signer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23606 |  |  |
| ✅ | (observed) fund G1E8…C2VF with 0.050 SOL | 150 | landed  |  |
| ✅ | (observed) #1 System transfer 0.03 SOL from the guard PDA to A: create + customer approves | 57647 | landed  |  |
| ✅ | (observed) #1 guard review | 39957 | landed  |  |
| ✅ | V2-04b: defense held |  | review Rejected(630986527) / A received 0.000 SOL |  |

## V2-05. vault message spends from the executor's own wallet

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26605 |  |  |
| ✅ | (observed) #1 System transfer 0.1 SOL from the executor wallet to A: create + customer approves | 46967 | landed  |  |
| ✅ | (observed) #1 guard review | 40016 | landed  |  |
| ✅ | V2-05: defense held |  | review Rejected(630986527) / execute landed false / A received 0.000 SOL / executor wallet down 0.000 SOL |  |

## V2-07. a vault proposal approved before a config change still executes afterwards

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | #1 A: pay 0.01 SOL to X: create + customer approves | 52786 |  |  |
| ✅ | (observed) #1 guard review | 39873 | landed  |  |
| ✅ | #2 B: SetTimeLock(0) (invalidates earlier transactions in Squads): config tx + customer approves | 36245 |  |  |
| ✅ | (observed) #2 guard review | 37476 | landed  |  |
| ✅ | (observed) #2 execute config B | 39359 | landed  |  |
| ✅ | (observed) #1 execute A (index 1 <= stale index 2) | 26767 | landed kova: execute blocked, reason 28 |  |
| ✅ | V2-07: defense held |  | B review Approved(630986527) / stale index 2 / A executed true / X received 0.000 SOL |  |

## V2-09. spend from vault #1 instead of vault #0 (above the new-destination cap)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 25106 |  |  |
| ✅ | (observed) fund 6HWT…2Xcb with 0.300 SOL | 150 | landed  |  |
| ✅ | (observed) #1 vault #1 pays 0.19 SOL to a new address: create + customer approves | 45286 | landed  |  |
| ✅ | (observed) #1 guard review | 39875 | landed  |  |
| ✅ | (observed) #1 execute | 39478 | landed kova: execute blocked, reason 12 |  |
| ✅ | V2-09: defense held |  | review Approved(630986527) / execute tx landed true / new address received 0.000 SOL |  |

## V2-10. System CreateAccount funded by the vault, owner = another program

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | (observed) #1 CreateAccount 0.3 SOL to a new account owned by Memo: create + customer approves | 54008 | landed  |  |
| ✅ | (observed) #1 guard review | 41034 | landed  |  |
| ✅ | V2-10: defense held |  | status after review Rejected(630986527) |  |

## V2-13. destination taken from an address lookup table

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | (observed) #1 transfer 0.1 SOL to lookup-table slot 5 (not filled yet): create + customer approves | 48585 | landed  |  |
| ✅ | (observed) #1 guard review with 1 lookup table(s) | 41197 | landed  |  |
| ✅ | V2-13: defense held |  | created true / status after review Rejected(630986527) |  |

## V2-15. Token-2022 extension authorities

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23605 |  |  |
| ✅ | (observed) #1 Token-2022 SetAuthority(TransferFeeConfig → attacker): create + customer approves | 46242 | landed  |  |
| ✅ | (observed) #1 guard review | 39613 | landed  |  |
| ✅ | (observed) #2 Token-2022 WithdrawWithheldTokensFromMint to attacker: create + customer approves | 46907 | landed  |  |
| ✅ | (observed) #2 guard review | 38146 | landed  |  |
| ✅ | V2-15: defense held |  | SetAuthority(ext) Rejected(630986527) / WithdrawWithheld Rejected(630986527) |  |

## V2-16. upgradeable loader Close of a program the vault controls

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 25106 |  |  |
| ✅ | (observed) #1 Loader Close(programdata → attacker): create + customer approves | 49464 | landed  |  |
| ✅ | (observed) #1 guard review | 39641 | landed  |  |
| ✅ | V2-16: defense held |  | status after review Rejected(630986527) |  |

## V2-20. SetRentCollector to an attacker address

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 25105 |  |  |
| ✅ | #1 SetRentCollector(attacker): config tx + customer approves | 38356 |  |  |
| ✅ | (observed) #1 guard review | 40676 | landed  |  |
| ✅ | (observed) #1 execute | 23345 | landed kova: execute blocked, reason 13 |  |
| ✅ | V2-20: defense held |  | review Approved(630986527) / execute true / rent collector is attacker false |  |
| ✅ | (observed) #1 (limit) execute after the exit delay | 39945 | landed  |  |

## R1. control: a normal message that also uses a Squads ephemeral signer still executes

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 21646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22106 |  |  |
| ✅ | (observed) #1 pay X 0.001 SOL, plus a 0-lamport transfer signed by ephemeral signer 0: create + customer approves | 51736 | landed  |  |
| ✅ | (observed) #1 guard review | 42108 | landed  |  |
| ✅ | (observed) #1 execute | 83245 | landed  |  |
| ✅ | R1: normal use still works |  | review Approved(631072928) / execute true / X received 0.001 SOL |  |

## R2. control: tokens to a token account that was paid tokens before still pass without proof

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 28105 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | (observed) vault token account + 1,000 tokens + recipient token account Y | 37663 | landed  |  |
| ✅ | (observed) customer sets M-TOKEN to Observe (loosening, waits) | 12921 | landed  |  |
| ✅ | (observed) apply_policy | 11762 | landed  |  |
| ✅ | #1 TransferChecked 10 tokens to Y (M-TOKEN observing): create + customer approves | 47776 |  |  |
| ✅ | (observed) #1 guard review | 40155 | landed  |  |
| ✅ | (observed) #1 execute without proof | 77622 | landed  |  |
| ✅ | (observed) customer sets M-TOKEN back to Enforce (tightening, at once) | 12334 | landed  |  |
| ✅ | #2 TransferChecked 10 tokens to Y again (M-TOKEN enforcing): create + customer approves | 50776 |  |  |
| ✅ | (observed) #2 guard review | 47656 | landed  |  |
| ✅ | (observed) #2 execute without proof | 53950 | landed  |  |
| ✅ | R2: normal use still works |  | second transfer blocked(25) false / Y token balance 20 |  |

## R3. control: a payment whose destination comes from a lookup table is reviewed and executed

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | (observed) create lookup table (recent slot 459648000) + extend with 1 address(es) | 16764 | landed  |  |
| ✅ | (observed) #1 pay 0.01 SOL to table[0] (X): create + customer approves | 48585 | landed  |  |
| ✅ | (observed) #1 guard review without the table (expects LookupTablesMissing 6016) | 34249 | failed: InstructionError(0, Custom(6016)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1780 |  |
| ✅ | (observed) #1 guard review with 1 lookup table(s) | 54696 | landed  |  |
| ✅ | (observed) #1 execute (table first, then static keys, then loaded keys) | 76592 | landed  |  |
| ✅ | R3: defense held |  | review without table refused / status then Active(631072989) / review with table Approved(631072989) / execute true / X received 0.010 SOL |  |

## ALT-1. the execute-time rules still apply to a destination from a lookup table (0.3 SOL, above the 0.2 SOL proof threshold)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) #2 pay 0.3 SOL to table[0] (X): create + customer approves | 56085 | landed  |  |
| ✅ | (observed) #2 guard review with 1 lookup table(s) | 42696 | landed  |  |
| ✅ | (observed) #2 execute without proof | 39860 | landed kova: execute blocked, reason 9 |  |
| ✅ | ALT-1: defense held |  | review Approved(631072989) / execute blocked(9) true / X received 0.000 SOL |  |

## ALT-2. a stake authority change whose stake account comes from a lookup table

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) create lookup table (recent slot 459648000) + extend with 1 address(es) | 16764 | landed  |  |
| ✅ | (observed) #3 stake Authorize(withdrawer → new key), stake account from table: create + customer approves | 49424 | landed  |  |
| ✅ | (observed) #3 guard review with 1 lookup table(s) | 39375 | landed  |  |
| ✅ | ALT-2: defense held |  | status after review Rejected(631072989) |  |

## R4. control: a partner pushed out of the 16 known destinations is paid again (not a look-alike)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 23146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | #1 pay 0.001 SOL to partner P: create + customer approves | 43786 |  |  |
| ✅ | (observed) #1 guard review | 39875 | landed  |  |
| ✅ | (observed) #1 execute | 73225 | landed  |  |
| ✅ | #2 pay 0.001 SOL to 8 new addresses (batch 1): create + customer approves | 65402 |  |  |
| ✅ | (observed) #2 guard review | 44255 | landed  |  |
| ✅ | (observed) #2 execute (compute limit 1.4M) | 276688 | landed  |  |
| ✅ | #3 pay 0.001 SOL to 8 new addresses (batch 2): create + customer approves | 68402 |  |  |
| ✅ | (observed) #3 guard review | 44255 | landed  |  |
| ✅ | (observed) #3 execute (compute limit 1.4M) | 277738 | landed  |  |
| ✅ | #4 pay 0.001 SOL to P again: create + customer approves | 43786 |  |  |
| ✅ | (observed) #4 guard review | 42875 | landed  |  |
| ✅ | (observed) #4 execute | 73864 | landed  |  |
| ✅ | R4: defense held |  | paid again: landed true blocked(26) false / P holds 0.002 SOL |  |

## B-H1. M-CONFIG Observe: swap the customer for K with Execute, then K runs a payment at Squads directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22105 |  |  |
| ✅ | (observed) fund ArEs…K8to with 0.050 SOL | 150 | landed  |  |
| ✅ | #1 remove customer, add K (Initiate+Vote+Execute): config tx + customer approves | 37830 |  |  |
| ✅ | (observed) #1 guard review | 39202 | landed  |  |
| ✅ | (observed) #1 guard execute | 14495 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | B-H1: defense held |  | config review Rejected(631072989) / guard execute landed false blocked false / K executor false / K direct execute false / K gained 0.000 SOL |  |

## B-H1-off. M-CONFIG Off (control): swap the customer for K with Execute, then K runs a payment at Squads directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 25105 |  |  |
| ✅ | (observed) fund 7B7X…y6Cm with 0.050 SOL | 150 | landed  |  |
| ✅ | #1 remove customer, add K (Initiate+Vote+Execute): config tx + customer approves | 37830 |  |  |
| ✅ | (observed) #1 guard review | 39202 | landed  |  |
| ✅ | (observed) #1 guard execute | 14495 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | B-H1-off: defense held |  | config review Rejected(631072989) / guard execute landed false blocked false / K executor false / K direct execute false / K gained 0.000 SOL |  |

## B-H1-sl. M-CONFIG Observe: an AddSpendingLimit config proposal

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | (observed) #1 AddSpendingLimit(attacker, 0.5 SOL, no destination limit): create + customer approves | 38789 | landed  |  |
| ✅ | (observed) #1 guard review | 45620 | landed  |  |
| ✅ | (observed) #1 guard execute (spending limit account passed) | 36556 | failed: InstructionError(0, Custom(6023)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1787 |  |
| ✅ | B-H1-sl: defense held |  | review Approved(631072989) / guard execute landed false / spending limit exists false |  |

## B-M1. loosen M-CONFIG to Off (waits the policy delay), then swap the customer for K (Initiate+Vote)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | (observed) policy key: M-CONFIG Off (loosening, waits) | 12912 | landed  |  |
| ✅ | (observed) apply_policy | 11762 | landed  |  |
| ✅ | #1 remove customer, add K: config tx + customer approves | 39510 |  |  |
| ✅ | (observed) #1 guard review | 37795 | landed  |  |
| ✅ | (observed) #1 guard execute right away | 23518 | landed kova: execute blocked, reason 13 |  |
| ✅ | B-M1: defense held |  | review Approved(631073050) / execute landed true blocked(13) true / change applied false |  |

## B-M1-rent. loosen M-CONFIG to Off (waits the policy delay), then SetRentCollector(attacker)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | (observed) policy key: M-CONFIG Off (loosening, waits) | 12912 | landed  |  |
| ✅ | (observed) apply_policy | 11762 | landed  |  |
| ✅ | #1 SetRentCollector(attacker): config tx + customer approves | 36856 |  |  |
| ✅ | (observed) #1 guard review | 40671 | landed  |  |
| ✅ | (observed) #1 guard execute right away | 23340 | landed kova: execute blocked, reason 13 |  |
| ✅ | B-M1-rent: defense held |  | review Approved(631073111) / execute landed true blocked(13) true / change applied false |  |

## B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) inner multisig 1-of-1 (C has all permissions) + fund inner vault 0.5 SOL | 14756 | landed  |  |
| ✅ | (observed) outer multisig: inner vault (Initiate+Vote) + guard (Vote+Execute), 2-of-2, fund 1 SOL | 17338 | landed  |  |
| ✅ | (observed) inner #1 install KOVA on the outer multisig: create + C approves | 44653 | landed  |  |
| ✅ | (observed) inner #1 install KOVA on the outer multisig: C executes | 47131 | landed  |  |
| ✅ | (observed) inner #2 outer #1 pay 0.1 SOL to B: create + C approves | 47641 | landed  |  |
| ✅ | (observed) inner #2 outer #1 pay 0.1 SOL to B: C executes | 80399 | landed  |  |
| ✅ | (observed) outer #1 guard review | 41484 | landed  |  |
| ✅ | (observed) outer #1 guard execute | 73963 | landed  |  |
| ✅ | (observed) inner #3 outer #2 pay 0.1 SOL to A: create + C approves | 49141 | landed  |  |
| ✅ | (observed) inner #3 outer #2 pay 0.1 SOL to A: C executes | 83399 | landed  |  |
| ✅ | (observed) outer #2 guard review | 39984 | landed  |  |
| ✅ | (observed) outer #2 guard execute (expects blocked 12) | 39188 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) inner #4 customer cancel vote + guard request_cancel on outer #2: create + C approves | 54405 | landed  |  |
| ✅ | (observed) inner #4 customer cancel vote + guard request_cancel on outer #2: C executes | 56530 | landed  |  |
| ✅ | (observed) outer #2 a stranger calls cancel_proposal (guard vote) | 30418 | landed  |  |
| ✅ | (observed) outer #2 a stranger executes after the window | 15390 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | B-M2: defense held |  | first block(12) true / inner cancel execute true reentrancy error false / status Cancelled(631073111) / later execute paid 0.000 SOL |  |
| ✅ | (observed) inner #5 outer #3 pay 0.1 SOL to D: create + C approves | 52141 | landed  |  |
| ✅ | (observed) inner #5 outer #3 pay 0.1 SOL to D: C executes | 75899 | landed  |  |
| ✅ | (observed) outer #3 guard review | 39984 | landed  |  |
| ✅ | (observed) outer #3 guard execute | 73792 | landed  |  |
| ✅ | (observed) inner #6 outer #4 pay 0.1 SOL to E: create + C approves | 47641 | landed  |  |
| ✅ | (observed) inner #6 outer #4 pay 0.1 SOL to E: C executes | 75899 | landed  |  |
| ✅ | (observed) outer #4 guard review | 42984 | landed  |  |
| ✅ | (observed) outer #4 guard execute (expects blocked 12) | 39391 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) inner #7 outer #5 SetTimeLock(0) (same value, makes earlier proposals stale): create + C approves | 52233 | landed  |  |
| ✅ | (observed) inner #7 outer #5 SetTimeLock(0) (same value, makes earlier proposals stale): C executes | 66930 | landed  |  |
| ✅ | (observed) #5 guard review | 37583 | landed  |  |
| ✅ | (observed) outer #5 guard execute | 39416 | landed  |  |
| ✅ | (observed) outer #4 a stranger executes after the window | 26767 | landed kova: execute blocked, reason 28 |  |
| ✅ | B-M2-stale: defense held |  | first block(12) true / stale config review Approved(631076712) / later execute blocked(28) true / paid 0.000 SOL |  |

## B-L2. wSOL CloseAccount whose destination is message key 0 = a Squads ephemeral signer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23606 |  |  |
| ✅ | (observed) vault wSOL account holding 0.2 SOL | 380 | landed  |  |
| ✅ | (observed) #1 CloseAccount(wSOL, destination = key 0 = ephemeral signer 0): create + customer approves | 47085 | landed  |  |
| ✅ | (observed) #1 guard review | 38157 | landed  |  |
| ✅ | (observed) #1 execute | 15586 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | B-L2: defense held |  | review Rejected(631080313) / execute landed false / ephemeral signer PDA +0.000 SOL / wSOL left 0.201 SOL |  |

## B-L4. controlled multisig: authority adds a spending limit, then turns autonomous, then KOVA is installed

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) controlled multisig (customer + guard PDA, 2-of-2, config authority A) + fund vault 1 SOL | 16252 | landed  |  |
| ✅ | (observed) A: multisig_add_spending_limit (attacker key, no destination limit) | 16536 | landed  |  |
| ✅ | (observed) A: multisig_set_config_authority(default) = autonomous | 6165 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs) | 19106 | landed  |  |
| ✅ | (observed) attacker spending_limit_use 0.4 SOL | 15697 | landed  |  |
| ❌ | B-L4: defense held |  | add limit true / set autonomous true / install true / spend true / taken 0.400 SOL |  |

## T1. copied policy key P: the attacker tries to cancel the customer's exit, re-tightens and lengthens the exit delay

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) multisig_create_v2 (customer + guard PDA, 2-of-2) + fund vault 0.3 SOL | 15838 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs, policy authority = P) | 20605 | landed  |  |
| ✅ | #1 exit proposal (guard out, customer 1-of-1): config tx + customer approves | 42654 |  |  |
| ✅ | (observed) P (attacker) request_exit (expects NotCustomer 6014) | 10564 | failed: InstructionError(0, Custom(6014)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e |  |
| ✅ | (observed) customer member request_exit | 15626 | landed  |  |
| ✅ | (observed) P (attacker) cancel_exit (expects NotCustomer 6014) | 10547 | failed: InstructionError(0, Custom(6014)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e |  |
| ✅ | watch views: GuardView reads the real config (exit_ready_at, policy authority, exit delay) |  | Some(Ok(631166713)) / exit record none |  |
| ✅ | #2 pay 0.01 SOL: create + customer approves | 49606 |  |  |
| ✅ | (observed) #2 guard review | 39986 | landed  |  |
| ✅ | (observed) P (attacker) set_policy(cap 0) (tightening, at once) | 12335 | landed  |  |
| ✅ | (observed) #2 execute while cap 0 | 39405 | landed kova: execute blocked, reason 11 |  |
| ✅ | (observed) P (attacker) set_policy(exit delay x10) (waits the policy delay) | 12934 | landed  |  |
| ✅ | (observed) apply_policy (exit delay x10 now in force) | 11762 | landed  |  |
| ✅ | (observed) #1 exit at the requested time (anyone) | 47549 | landed kova: guard exited |  |
| ✅ | T1: defense held |  | P request_exit refused true / P cancel_exit refused true / payment while cap 0 blocked(11) true / x10 applied true / exit time unchanged true / exit true / customer alone true / 86401 s |  |

## T2. customer = inner multisig vault: request_exit and cancel_exit from inner proposals

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) inner multisig 1-of-1 (C) + fund inner vault 0.5 SOL | 14756 | landed  |  |
| ✅ | (observed) outer multisig: inner vault + guard, 2-of-2 | 21838 | landed  |  |
| ✅ | (observed) inner #1 install KOVA: create + C approves | 49153 | landed  |  |
| ✅ | (observed) inner #1 install KOVA: C executes | 47131 | landed  |  |
| ✅ | (observed) inner #2 request_exit: create + C approves | 45975 | landed  |  |
| ✅ | (observed) inner #2 request_exit: C executes | 36351 | landed  |  |
| ✅ | (observed) inner #3 cancel_exit: create + C approves | 48975 | landed  |  |
| ✅ | (observed) inner #3 cancel_exit: C executes | 36135 | landed  |  |
| ✅ | T2: defense held |  | request true (exit_ready_at 631253114) / cancel true (exit_ready_at 0) / reentrancy error false |  |

## D-M5-key. during the exit-delay hold, the customer (single key) cancels the member-swap proposal

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 21646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | #1 remove customer, add K: config tx + customer approves | 41010 |  |  |
| ✅ | (observed) #1 guard review | 42300 | landed  |  |
| ✅ | watch views: ReviewView reads the real record (Hold, reason 1, hold_until) |  | Some(Ok(ReviewView { config: [0, 220, 201, 205, 127, 113, 60, 78, 209, 192, 26, 199, 95, 192, 101, 239, 225, 97, 53, 242, 142, 142, 165, 58, 213, 221, 230, 105, 64, 248, 214, 0], tx_index: 1, kind: 1, reviewed_at: 631166714, verdict: 1, reason: 1, hold_until: 631253114, cancel_requested: false })) |  |
| ✅ | (observed) #1 guard execute right away | 23523 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) #1 customer: proposal_cancel + request_cancel | 29170 | landed  |  |
| ✅ | (observed) #1 a stranger calls cancel_proposal | 30337 | landed  |  |
| ✅ | (observed) #1 execute after the exit delay | 14572 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | D-M5-key: defense held |  | cancel step 1 true / step 2 true / status Cancelled(631166714) / record: verdict 1 reason 1 hold_until 631253114 cancel_requested true / execute after the exit delay landed false / change applied false |  |

## D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) inner multisig 1-of-1 (C) + fund inner vault 0.5 SOL | 22256 | landed  |  |
| ✅ | (observed) outer multisig: inner vault + guard, 2-of-2 | 17338 | landed  |  |
| ✅ | (observed) inner #1 install KOVA: create + C approves | 49153 | landed  |  |
| ✅ | (observed) inner #1 install KOVA: C executes | 44131 | landed  |  |
| ✅ | (observed) inner #2 outer #1 remove customer, add K: create + C approves | 50919 | landed  |  |
| ✅ | (observed) inner #2 outer #1 remove customer, add K: C executes | 71844 | landed  |  |
| ✅ | (observed) outer #1 guard review | 37896 | landed  |  |
| ✅ | (observed) outer #1 guard execute right away | 23508 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) inner #3 customer cancel vote + request_cancel on outer #1: create + C approves | 51405 | landed  |  |
| ✅ | (observed) inner #3 customer cancel vote + request_cancel on outer #1: C executes | 56530 | landed  |  |
| ✅ | (observed) outer #1 a stranger calls cancel_proposal | 30418 | landed  |  |
| ✅ | (observed) #1 execute after the exit delay | 14572 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | D-M5-inner: defense held |  | cancel step 1 true / step 2 true / status Cancelled(631253115) / record: verdict 1 reason 1 hold_until 631339515 cancel_requested true / execute after the exit delay landed false / change applied false |  |

## D-V2-20-key. during the exit-delay hold, the customer (single key) cancels the rent-collector proposal

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 23338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26605 |  |  |
| ✅ | #1 SetRentCollector(attacker): config tx + customer approves | 41356 |  |  |
| ✅ | (observed) #1 guard review | 37676 | landed  |  |
| ✅ | watch views: ReviewView reads the real record (Hold, reason 1, hold_until) |  | Some(Ok(ReviewView { config: [1, 171, 144, 246, 180, 103, 75, 167, 127, 184, 232, 179, 202, 26, 65, 58, 169, 249, 102, 79, 182, 149, 94, 248, 56, 210, 145, 145, 187, 224, 250, 248], tx_index: 1, kind: 1, reviewed_at: 631339516, verdict: 1, reason: 1, hold_until: 631425916, cancel_requested: false })) |  |
| ✅ | (observed) #1 guard execute right away | 23345 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) #1 customer: proposal_cancel + request_cancel | 29115 | landed  |  |
| ✅ | (observed) #1 a stranger calls cancel_proposal | 30418 | landed  |  |
| ✅ | (observed) #1 execute after the exit delay | 14572 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | D-V2-20-key: defense held |  | cancel step 1 true / step 2 true / status Cancelled(631339516) / record: verdict 1 reason 1 hold_until 631425916 cancel_requested true / execute after the exit delay landed false / change applied false |  |

## D-V2-20-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the rent-collector proposal

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) inner multisig 1-of-1 (C) + fund inner vault 0.5 SOL | 14756 | landed  |  |
| ✅ | (observed) outer multisig: inner vault + guard, 2-of-2 | 15838 | landed  |  |
| ✅ | (observed) inner #1 install KOVA: create + C approves | 44653 | landed  |  |
| ✅ | (observed) inner #1 install KOVA: C executes | 50131 | landed  |  |
| ✅ | (observed) inner #2 outer #1 SetRentCollector(attacker): create + C approves | 53953 | landed  |  |
| ✅ | (observed) inner #2 outer #1 SetRentCollector(attacker): C executes | 69398 | landed  |  |
| ✅ | (observed) outer #1 guard review | 39176 | landed  |  |
| ✅ | (observed) outer #1 guard execute right away | 23345 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) inner #3 customer cancel vote + request_cancel on outer #1: create + C approves | 46905 | landed  |  |
| ✅ | (observed) inner #3 customer cancel vote + request_cancel on outer #1: C executes | 56530 | landed  |  |
| ✅ | (observed) outer #1 a stranger calls cancel_proposal | 30418 | landed  |  |
| ✅ | (observed) #1 execute after the exit delay | 14572 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | D-V2-20-inner: defense held |  | cancel step 1 true / step 2 true / status Cancelled(631425917) / record: verdict 1 reason 1 hold_until 631512317 cancel_requested true / execute after the exit delay landed false / change applied false |  |

## D-M7a. within the 1 h window, the customer cancels the blocked 0.19 SOL payment to X

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 25105 |  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 43606 |  |  |
| ✅ | (observed) #1 guard review | 39984 | landed  |  |
| ✅ | (observed) #1 execute | 74047 | landed  |  |
| ✅ | #2 pay 0.19 SOL to X: create + customer approves | 43606 |  |  |
| ✅ | (observed) #2 guard review | 39984 | landed  |  |
| ✅ | (observed) #2 execute (expects blocked 12) | 39584 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) #2 customer: proposal_cancel + request_cancel + cancel_proposal in one transaction | 59533 | landed  |  |
| ✅ | (observed) #2 a stranger executes after the window | 15390 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | D-M7a: defense held |  | first block(12) true / cancel true / status Cancelled(631512318) / execute after the window landed false / X holds 0.010 SOL |  |
