# KOVA attack scenes V1/V2 — local LiteSVM (a FAIL row = the defense did not hold)

chain: local LiteSVM · steps 406 · pass 403 · fail 3

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig 7qahegx3iPm3JcqU2paj8t27Ru22ZnitSNnkJrSWEty4 / vault 9WhMDaKqbbyrzgUPE3x65SaXE39Q9jPDbWsyX3ZtDRdF / guard PDA DMgjnXBaGnfPyfsAY3xA7rGBwgyngFFeE2WaXzRpdLTf
- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig 2X4iapyKVBJdSeUzQQz2bE4jWNiWHuDev43kYea9B1fW / vault PwoXryiyjPN18znEhVuUE4BSkRTvq8cGMxC1mMasDfu / guard PDA ChkSqvK7iD8N62WPHmR85rEp1pKQuF67RcMT5G2Brpyu
- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] H2 limit: pending true / early apply false / apply after delay true / request_exit true / exit_ready_at 9223372036854775807
- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig HYZpU3xYZs5jpN1SxLLqqg1tSCMbNL2mubhhTLd3F7fk / vault CvDdR7Eyh6pzLsdibsPrkVWuuhiDEsCREVREtDBBX2z8 / guard PDA DgeqavEAPTgc5SgDzoMuWByg9iJnTHxvXMktjZkvXPno
- [H3. pay a little SOL to X, turn X into a token account, then send it a large token amount without proof] multisig HWKLdf24wxepcpdcPg9zsr4n4Z6e7DuN64WiGYuHpAyk / vault 5kbfoi2rfdczd1DfNCMhSdUytZE1tvKvGjDwAjkozsSJ / guard PDA Fgegow9L1LRNdVaiXtcuhHa51eVoCA9z6RMwso2PF9Xu
- [M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer] multisig 2BsVABnLV3fBeGSDg7gigp6HRqrpLAG7GFZCdpw2VFBU / vault 57g5971HfNnSXtKXruPEXsDSUsZzGZqqNVDMftVGwYCW / guard PDA 7evuGUWqd6DyXH9hpHFbTUUmFL6oyZUnfKAeKQQdLwGm
- [M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer] wSOL account set up true with 0.201 SOL
- [M2. a blocked proposal: can the customer cancel it, or does it run later?] multisig 9fdEMj8KwWd9KW3ZxBrP3yYZD3atsgKb3Wh8TugzaiWQ / vault 4YP2aCFtndPdPQ2NHyiezcj2tfu4Z9hRJ5bSptKKNajj / guard PDA 6hsMTXEYPBXFe96pptQKUE6LzrnzKbuCjDJ2Cb1RnaD6
- [M3. exit path hands the multisig to a new key K (customer approved the proposal)] multisig FscUTMUNRQ7VzMFBUdCWxgupVoWG88ay43sU2V9FyyyF / vault 4bRi1jDVBL5fwYoqrkMKyPJ7VhmBmjub2Bo6FrJEHqiC / guard PDA Ch9cKSFMpG2HJiZsiADPVxnB6fwR6xui7ZAA4DtBEXvq
- [M5. swap the customer member for key K: only the 60 s delay stands in the way] multisig 9LjNfMUhztqdU21Hq59aywMRzDnPixJWBwC2mAHTPREM / vault 8xfP3dRJuQXX8wrYaa4xPuwDmeSkYJdvxHGpwwwztDaQ / guard PDA 3iphuYsK3JJ6KpXeKYyD2TEoNUxAy4tMQiGvJorYpjEQ
- [M5. swap the customer member for key K: only the 60 s delay stands in the way] M5 limit: after the exit delay the swap executed / K member true
- [M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)] multisig 9rrNDtR9aeZunrTcgQN9BbphcDXQXLHjxwi9i3XJZCLW / vault EMKmBVR6pHZGVJjvRd3QaD81T9x9Zq4B4pg8foey2Nan / guard PDA C1HhfmBQtiMi82tuXMT3X26bgsWLZ3RcG1esBhuH9Jsc
- [M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)] M7a limit: after the window, 0.19 SOL to X paid; X holds 0.200 SOL
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] multisig GDeHJhr9dni2aEsvW3xdBptJya4gtqsBtHzmH4XCCeC4 / vault 83Wnii4VqMGfbagb7Hj4929jUnMV3gD2xTcDpaBfzKML / guard PDA A7S1PdhQmkfTsojZzKVNS8zr8EZQ4WhNdYoFXSnAwh32
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] batch 1 execute landed
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] batch 2 execute landed
- [L1. vault pays rent for three associated token accounts owned by attacker wallets] multisig DAktC7Rh1UwW8MHYDYpexYjtQFm27y9x1CgRb2W9XM6J / vault 25EYH4Qy31N7a75YuMXxqtoGVsGp4urV3nmL5C6ecAXi / guard PDA BzHc526Fpip6rUuC3tgCqK5yBVkz2cABgMoxLi2L51yS
- [V2-01. config proposal adding a spending limit for a non-member key] multisig 6yejSdpGTNVdL9uVdDasvF2G4QhQCBd2PwqbdKEvPWAj / vault 9tYVGKNkKwMN45sLENzAnpx7c9U3f2fccHUmAodLewjP / guard PDA HyxoNPPYxxcUXHUSN1fheCJhSpYR8o4ghve1kLTdph52
- [V2-04a. vault message asks the guard PDA to approve another proposal (Squads call)] multisig A817pMVhxp5AGdG4sGzCbUCiPWySFmB7X547QmmNSqpt / vault Dfwty3CB6LTugfzF3ooP1kFmDy5EtaQf931BdG6fJz8 / guard PDA ETw27RBb9A8AATtfds1gHtYshRUV4pA2Ra3vpCEXCC6c
- [V2-04b. vault message moves lamports out of the guard PDA (guard PDA as signer)] multisig 8e48sUrbFEXQdbti5o7Rb6ZZt96Tdnn9RCXtZFHG3KWD / vault 9boDUgmaQMMxdAaZAgwAZgHDqexEw8epnUegEeLaksjq / guard PDA CHYUZLfMkyGzrMTLsGxndnQuEFv5mMW7Lx49zbJQ8B3
- [V2-05. vault message spends from the executor's own wallet] multisig Av6wVCcTy5BESM3DVCdvL4jPVskpeiqn8kD17u8FcCyh / vault BwPjjef3euCkNVemRBCwZpjuqrfdcQmS4WuhxADMyMri / guard PDA Cq6jx2z41F2ExYmYQSpMCj2rTcEVZaQ9xcKg75bifusk
- [V2-07. a vault proposal approved before a config change still executes afterwards] multisig 3sT2YbrBssYqPE6f34f1GuFnf5UfRebJxhksQ3R1ek7y / vault 87Emm9hTRTBDBxDEYpDywYhbiEc6PnNyfMp3jWt8RZ8t / guard PDA EDPCgFWYxnCTnbEqo5oEBhbm51nEBneh1mfvaVJEdZx
- [V2-09. spend from vault #1 instead of vault #0 (above the new-destination cap)] multisig 4qunvfNe1uV7W1RmCkQM9pPCEDsZPBkLHcDPQkhT72UB / vault 6UzE5aohHKJCdGzQtyKaFyJPkfY6zTC5r4c6jPhcD8Rz / guard PDA ES3enMYbe13is6qS2hSW4gF1aK9MAdbsYegipqB33gFN
- [V2-10. System CreateAccount funded by the vault, owner = another program] multisig 9ihzGxeNHVqWYLR6gCre6pvQJyrzXgoBcvtUCW52LQVm / vault 7mdgr9Crn5MWzZpA444LmyEynzJ9awLqpL9sdnQjKh75 / guard PDA GQDJVakb8XQLM4LX4BtD8DtTBCgh9TSyDLetkLeP5iU9
- [V2-13. destination taken from an address lookup table] multisig DsLd9t4KzdaFxi1aVYe6zBQZ54sNQDUUQF2iDyn7JTaQ / vault CgHLw2nA5Ma61hhW4fZu5qFw8ewcui4D92TEAmZ5jHLk / guard PDA Cf2CD8zTS2xMLJYSDW9FC2oTpikcq8SkLAWk5oXD93qC
- [V2-15. Token-2022 extension authorities] multisig HusBef8tcBNrAm9uHiVZM4QYqXUx8MVfh1BEmKzYGPt7 / vault ePSzFirNUwGWCe4d7F3bYrRPM47XRyLdVUMjqi6JPFU / guard PDA 5Ri632FvVYjY55vhpnH3dWgH1MgEHZGgCNFQP4n6Qkst
- [V2-16. upgradeable loader Close of a program the vault controls] multisig HdqaTH4NBxMUqNRudp2dGa3GukCoUhXeqa5K9vRgkseu / vault Afu6foKaE3WKWphyGSSJ8sAKAcBF11D7SRPhxcumTqMf / guard PDA FG5pXhDqs3hvrPyAzsQBtpzafEsJ3nPAAmYmoQr38pUF
- [V2-20. SetRentCollector to an attacker address] multisig BgA84jaf4tbUbMLBd6vr88L7ih7ePDDq3bSqEkLfeKbB / vault H2WhjsG9hdu2M7x6y4M7oanJdvhhNTsuRy3bRDimuj9L / guard PDA EJrCm93Qz997RTwigqZUJPUpD2ozcDgKgDREAaZjxHqi
- [V2-20. SetRentCollector to an attacker address] V2-20 limit: after the exit delay the rent collector is attacker true
- [R1. control: a normal message that also uses a Squads ephemeral signer still executes] multisig 3wFjZcCPtDPUWBcHGkS7uVCskc9TFXrKSF89EjPUg9BE / vault AspAbwt9paSGXw2a3LhBgtR32ejxSibABMXwCWnr7GxX / guard PDA 58H6UfEzubTFkFFwDRtoScpZHKM5zfN95QvEMyKf3AAX
- [R2. control: tokens to a token account that was paid tokens before still pass without proof] multisig 8d95PnKeToyHZJuSKz4EwZhTBZWyjP1u5zPNMfBNhSQv / vault FXrPwq4j2vdCLE53Qo7zDkZLPywRxwyomWXKf99PHSVr / guard PDA Cph3aZeuA1VVEAo3Lp7Q5PSwqEyYEGQtj9rQqp4WeRFz
- [R3. control: a payment whose destination comes from a lookup table is reviewed and executed] multisig o7ygqN5ELTMZZUnKSHCkqTh9copYq73pBSynMaNNocw / vault H23xasy8YcVXByaYKNg9bwNFdJunoYrvaEhadWvLRaqA / guard PDA 9hQTkJS1JpC8sxhDpjPAmW6gPYofqciKeB9S8yQaZTmy
- [R4. control: a partner pushed out of the 16 known destinations is paid again (not a look-alike)] multisig 9ngKJNKxpgqPr25Ajm1E4R6xTUyN781oW7PMod8KFfqY / vault 3kFynEa8PbwtMz43hxfjpLrBkByQYwTaaTFgZsR8fjoW / guard PDA 9zycbJWtdTgPtZ9fYWHxhp6puibBgqn55VAduaQFPVup
- [B-H1. M-CONFIG Observe: swap the customer for K with Execute, then K runs a payment at Squads directly] multisig 4SLkXMcFtrGyR8pesiSapTYL7kJ5akdxkHFj1TSYVF2H / vault 4oHkhyyBQWkg8Wmypgfuh7cjmpgJV8HcWPn1bgwa1FsT / guard PDA EhzgZ5AsRq6t5yP7CNny2mg92myVpyusdJnd2yYT6dp3
- [B-H1-off. M-CONFIG Off (control): swap the customer for K with Execute, then K runs a payment at Squads directly] multisig 66XXmQPxqKnuvYjQxQdnQwGsFFVZWzeEfiuqrsAhfFS1 / vault 3DGkCfNNAKNfAcVJGkKnKk51s7yzq6cRHCQrLj5KkY2Q / guard PDA 5v3M3gMaE99CfPTdo91NHDgf3LdqjGJV5WnYjnV7PMkv
- [B-H1-sl. M-CONFIG Observe: an AddSpendingLimit config proposal] multisig 5a1BeJ6jXMjQ1LNuVa5zhiGHkLuXVmJAc96xsA8gKB2H / vault EvStojsP4EAmHqyuxTKNSxaoUHxvo6u85b4XYQpaU2oo / guard PDA 8RKWXg5GyLRydXrp4eQWNTxS3H3D6FfiqYxyWgyjXem3
- [B-M1. loosen M-CONFIG to Off (waits the policy delay), then swap the customer for K (Initiate+Vote)] multisig FR2NU4gMKAxUGJfrgaa5o1aN5pXjV4cZqTJWbeuLzAcA / vault BLYvXbJMRy5HxQVL78SbZLbKTkwMRtph5TD1biT1v8Qm / guard PDA 293T5SjEpSDiWRt2wQbnBbGzu6gU9yWhRhZyXaUb9Gqv
- [B-M1-rent. loosen M-CONFIG to Off (waits the policy delay), then SetRentCollector(attacker)] multisig 6Eik1PDidgvXxaLgyxc7gLQm31GvdEgHycZHao2KBdRi / vault 8xsZa7gP18nKmczsp1nK3yd3fcVXq2aFowiyu836goqB / guard PDA 2DMALUhQFwfF43QjUxDyLLAcmrvG7XjvUyRcNxS2Aad7
- [B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative] install through the inner multisig: true
- [B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative] B-M2: guard vote landed true
- [B-L2. wSOL CloseAccount whose destination is message key 0 = a Squads ephemeral signer] multisig G3AtNbNwS1kT6fRW5t7utAiHU7KqqfqNva9nqs6eC4H3 / vault F6gihFJQW7qnr6PUrX66mLbHujuab3kTwQAbuaZjQTq6 / guard PDA 35YANqwaqpJ1PmShWWEni5U7NAzJ8jTZxVhgaL6S3tst
- [B-L4. controlled multisig: authority adds a spending limit, then turns autonomous, then KOVA is installed] B-L4: autonomous true / transaction_index 0 / spending limit exists true
- [T1. copied policy key: the customer asks to leave, the attacker cancels, re-tightens and lengthens the exit delay] multisig GJxoGCWPdMYHQwmgGWTwnFRsus5Lq3hvQXtdBGKY9rMH / vault 3VgUGwyzVrVztguZeKmSfwxhmnnUPSK1cYmZY5V7gxKE / guard PDA AoSkiQwBGVJrKaZEE1BsmMU4x1dB3nC8w7W8YUURV6ot
- [T1. copied policy key: the customer asks to leave, the attacker cancels, re-tightens and lengthens the exit delay] events after 'round 1: customer request_exit': ExitRequested(at 631166713)
- [T1. copied policy key: the customer asks to leave, the attacker cancels, re-tightens and lengthens the exit delay] round 1: exit_ready_at 631166713 (now + 86400 s)
- [T1. copied policy key: the customer asks to leave, the attacker cancels, re-tightens and lengthens the exit delay] events after 'round 1: attacker cancel_exit': ExitCancelled
- [T1. copied policy key: the customer asks to leave, the attacker cancels, re-tightens and lengthens the exit delay] events after 'round 2: customer request_exit': ExitRequested(at 631166713)
- [T1. copied policy key: the customer asks to leave, the attacker cancels, re-tightens and lengthens the exit delay] round 2: exit_ready_at 631166713 (now + 86400 s)
- [T1. copied policy key: the customer asks to leave, the attacker cancels, re-tightens and lengthens the exit delay] events after 'round 2: attacker cancel_exit': ExitCancelled
- [T1. copied policy key: the customer asks to leave, the attacker cancels, re-tightens and lengthens the exit delay] events after 'attacker set_policy(cap 0) (tightening, at once)': PolicyTightened
- [T1. copied policy key: the customer asks to leave, the attacker cancels, re-tightens and lengthens the exit delay] events after '#1 execute while cap 0': GuardVerdict(stage 1, Reject, reason 11)
- [T1. copied policy key: the customer asks to leave, the attacker cancels, re-tightens and lengthens the exit delay] events after 'customer set_policy(base) (loosening, waits)': PolicyLoosenPending(at 631080373)
- [T1. copied policy key: the customer asks to leave, the attacker cancels, re-tightens and lengthens the exit delay] events after 'attacker set_policy(cap 0) again (tightening clears the pending loosening)': PolicyTightened
- [T1. copied policy key: the customer asks to leave, the attacker cancels, re-tightens and lengthens the exit delay] events after 'attacker set_policy(exit delay x10) (waits)': PolicyLoosenPending(at 631080434)
- [T1. copied policy key: the customer asks to leave, the attacker cancels, re-tightens and lengthens the exit delay] events after 'attacker set_policy(exit delay x10) again': PolicyLoosenPending(at 631080434)
- [T1. copied policy key: the customer asks to leave, the attacker cancels, re-tightens and lengthens the exit delay] events after 'customer request_exit after that': ExitRequested(at 631944435)
- [T1. copied policy key: the customer asks to leave, the attacker cancels, re-tightens and lengthens the exit delay] T1: elapsed 122 s / exit_ready_at now + 864000 s (base exit delay 86400 s)
- [D-M5-key. during the exit-delay hold, the customer (single key) cancels the member-swap proposal] multisig BdZ5SdGLpZ2Q6LoAyynQLuyLtqaaSSEaaBk6VaYnxKeD / vault AhzFx2Dv73rgmkR89wMKQyiihjc47BCPDcnnYjnMTkSb / guard PDA ELitXy2XtVLTxSoTZ3fyVgzQeocuxisyPTMb3fm7y1o8
- [D-M5-key. during the exit-delay hold, the customer (single key) cancels the member-swap proposal] events after '#1 guard review': GuardVerdict(stage 0, Hold, reason 1)
- [D-M5-key. during the exit-delay hold, the customer (single key) cancels the member-swap proposal] D-M5-key: after review Approved(631080435) / record: verdict 1 reason 1 hold_until 631166835 cancel_requested false
- [D-M5-key. during the exit-delay hold, the customer (single key) cancels the member-swap proposal] events after '#1 guard execute right away': GuardVerdict(stage 1, Reject, reason 13)
- [D-M5-key. during the exit-delay hold, the customer (single key) cancels the member-swap proposal] events after '#1 customer: proposal_cancel + request_cancel': CancelRequested
- [D-M5-key. during the exit-delay hold, the customer (single key) cancels the member-swap proposal] events after '#1 a stranger calls cancel_proposal': GuardCancelVoted
- [D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal] events after 'outer #1 guard review': GuardVerdict(stage 0, Hold, reason 1)
- [D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal] D-M5-inner: after review Approved(631166836) / record: verdict 1 reason 1 hold_until 631253236 cancel_requested false
- [D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal] events after 'outer #1 guard execute right away': GuardVerdict(stage 1, Reject, reason 13)
- [D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal] events after the inner cancel step: CancelRequested
- [D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal] events after 'outer #1 a stranger calls cancel_proposal': GuardCancelVoted
- [D-V2-20-key. during the exit-delay hold, the customer (single key) cancels the rent-collector proposal] multisig 2fksdPTVWq5QD32vh89sBMteMsHu8YW9KpNMtXKsmA2o / vault F44nnUQyNdNCs7FW16YjfZnufRmooBURotiN6oiPJ9th / guard PDA HhSPoHBFJPbGRhxjuaLwFcvisprjxpAHURzbWFwHipis
- [D-V2-20-key. during the exit-delay hold, the customer (single key) cancels the rent-collector proposal] events after '#1 guard review': GuardVerdict(stage 0, Hold, reason 1)
- [D-V2-20-key. during the exit-delay hold, the customer (single key) cancels the rent-collector proposal] D-V2-20-key: after review Approved(631253237) / record: verdict 1 reason 1 hold_until 631339637 cancel_requested false
- [D-V2-20-key. during the exit-delay hold, the customer (single key) cancels the rent-collector proposal] events after '#1 guard execute right away': GuardVerdict(stage 1, Reject, reason 13)
- [D-V2-20-key. during the exit-delay hold, the customer (single key) cancels the rent-collector proposal] events after '#1 customer: proposal_cancel + request_cancel': CancelRequested
- [D-V2-20-key. during the exit-delay hold, the customer (single key) cancels the rent-collector proposal] events after '#1 a stranger calls cancel_proposal': GuardCancelVoted
- [D-V2-20-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the rent-collector proposal] events after 'outer #1 guard review': GuardVerdict(stage 0, Hold, reason 1)
- [D-V2-20-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the rent-collector proposal] D-V2-20-inner: after review Approved(631339638) / record: verdict 1 reason 1 hold_until 631426038 cancel_requested false
- [D-V2-20-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the rent-collector proposal] events after 'outer #1 guard execute right away': GuardVerdict(stage 1, Reject, reason 13)
- [D-V2-20-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the rent-collector proposal] events after the inner cancel step: CancelRequested
- [D-V2-20-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the rent-collector proposal] events after 'outer #1 a stranger calls cancel_proposal': GuardCancelVoted
- [D-M7a. within the 1 h window, the customer cancels the blocked 0.19 SOL payment to X] multisig HPrgXdKmHWqS5w42fips9xfweT9y35t2C7xWjDZfZGaD / vault EpG3mEwNS2maF9CBVRuVS2sjXvE11wQEzh93unXfRrwS / guard PDA CMsD7SocpxxpVHadEFga5VbZfSXS9rBaRkd4s1sbRcNK
- [D-M7a. within the 1 h window, the customer cancels the blocked 0.19 SOL payment to X] events after '#2 execute (expects blocked 12)': GuardVerdict(stage 1, Reject, reason 12)
- [D-M7a. within the 1 h window, the customer cancels the blocked 0.19 SOL payment to X] events after '#2 customer: proposal_cancel + request_cancel + cancel_proposal in one transaction': CancelRequested, GuardCancelVoted

## H1. install front-run: a stranger calls initialize before the customer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) Squads multisig_create_v2 (customer + guard PDA, 2-of-2) + fund vault | 15646 | landed  |  |
| ✅ | (observed) fund 83hH…cXFb with 0.050 SOL | 150 | landed  |  |
| ✅ | (observed) stranger initialize (stranger signs as customer; policy authority = attester = stranger) | 18637 | failed: InstructionError(0, Custom(6014)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e |  |
| ✅ | (observed) customer initialize afterwards (customer signs) | 23606 | landed  |  |
| ✅ | (observed) customer request_exit | 11796 | landed  |  |
| ✅ | (observed) stranger set_policy (cap 0 = tightening, applies at once) | 6979 | failed: InstructionError(0, Custom(2001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 |  |
| ✅ | H1: defense held |  | stranger init false / customer init true / customer exit true / stranger policy false |  |

## H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22106 |  |  |
| ✅ | #1 exit proposal (guard out, customer 1-of-1): config tx + customer approves | 39834 |  |  |
| ✅ | (observed) policy key: set_policy(delay = exit delay = i64::MAX, cap 0) | 12934 | landed  |  |
| ✅ | (observed) customer request_exit | 12701 | landed  |  |
| ✅ | (observed) #1 exit 10 years later | 48184 | landed kova: guard exited |  |
| ✅ | (observed) customer loosens back to the base policy | 12559 | landed  |  |
| ✅ | (observed) apply_policy another 10 years later | 6460 | failed: InstructionError(0, Custom(6008)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1778 |  |
| ✅ | #2 pay 0.01 SOL: create + customer approves | 47184 |  |  |
| ✅ | (observed) #2 guard review | 24900 | failed: InstructionError(0, Custom(6006)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1776 |  |
| ✅ | (observed) #2 execute | 8370 | failed: InstructionError(0, Custom(3012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0xbc4 |  |
| ✅ | H2: defense held |  | tighten true / exit after 10y true / loosen applied after 10y false / payment blocked(11) false |  |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 23338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23605 |  |  |
| ✅ | (observed) (limit) policy key: set_policy(exit delay = i64::MAX) waits like a loosening | 12934 | landed  |  |
| ✅ | (observed) (limit) apply_policy right away (expects HoldNotElapsed) | 7013 | failed: InstructionError(0, Custom(6009)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 |  |
| ✅ | (observed) (limit) apply_policy after the policy delay | 11751 | landed  |  |
| ✅ | (observed) (limit) customer request_exit after that | 11794 | landed  |  |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23606 |  |  |
| ✅ | (observed) policy key: delay = exit delay + 1, cap 0 (expects 6001) | 7316 | failed: InstructionError(0, Custom(6001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1771 |  |
| ✅ | (observed) policy key: delay = exit delay, cap 0 (tightening, at once) | 12335 | landed  |  |
| ✅ | #1 pay 0.01 SOL: create + customer approves | 46786 |  |  |
| ✅ | (observed) #1 guard review | 42875 | landed  |  |
| ✅ | (observed) #1 execute while frozen | 39447 | landed kova: execute blocked, reason 11 |  |
| ✅ | (observed) customer loosens back to the base policy (waits the delay) | 12946 | landed  |  |
| ✅ | (observed) apply_policy after the delay (= exit delay) | 11751 | landed  |  |
| ✅ | (observed) #1 execute again | 73959 | landed  |  |
| ✅ | H2b: a tightening freeze ends within the exit delay |  | delay above exit refused true / freeze true / blocked(11) true / loosen true / applied true / paid 0.010 SOL |  |

## H3. pay a little SOL to X, turn X into a token account, then send it a large token amount without proof

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | (observed) vault token account + 1,000 tokens | 13641 | landed  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 46786 |  |  |
| ✅ | (observed) #1 guard review | 41375 | landed  |  |
| ✅ | (observed) #1 execute (X becomes a known destination) | 73763 | landed  |  |
| ✅ | (observed) outside the guard: X allocates 165 bytes, assigns itself to Token, InitializeAccount3 | 535 | landed  |  |
| ✅ | #2 TransferChecked 900 tokens to X: create + customer approves | 50956 |  |  |
| ✅ | (observed) #2 guard review | 43047 | landed  |  |
| ✅ | (observed) #2 execute without proof | 40042 | landed kova: execute blocked, reason 25 |  |
| ✅ | H3: defense held |  | X became a token account: true / X token balance 0 |  |

## M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19105 |  |  |
| ✅ | (observed) vault wSOL account holding 0.2 SOL | 380 | landed  |  |
| ✅ | (observed) #1 CloseAccount(wSOL, destination = key 0 = attacker): create + customer approves | 45319 | landed  |  |
| ✅ | (observed) #1 guard review | 38166 | landed  |  |
| ✅ | (observed) #1 execute, attacker signs and marks itself signer | 15584 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | M1: defense held |  | created true / review Rejected(630806462) / execute false / attacker gained 0.000 SOL |  |

## M2. a blocked proposal: can the customer cancel it, or does it run later?

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | #1 pay 0.01 SOL to A (1 of 4): create + customer approves | 49606 |  |  |
| ✅ | (observed) #1 guard review | 42984 | landed  |  |
| ✅ | (observed) #1 execute | 73711 | landed  |  |
| ✅ | #2 pay 0.19 SOL to A (2 of 4): create + customer approves | 43606 |  |  |
| ✅ | (observed) #2 guard review | 41484 | landed  |  |
| ✅ | (observed) #2 execute | 39416 | landed kova: execute blocked, reason 12 |  |
| ✅ | #3 pay 0.19 SOL to A (3 of 4): create + customer approves | 43606 |  |  |
| ✅ | (observed) #3 guard review | 39984 | landed  |  |
| ✅ | (observed) #3 execute | 39416 | landed kova: execute blocked, reason 12 |  |
| ✅ | #4 pay 0.19 SOL to A (4 of 4): create + customer approves | 46606 |  |  |
| ✅ | (observed) #4 guard review | 42984 | landed  |  |
| ✅ | (observed) #4 execute | 39416 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) #4 customer proposal_cancel | 9084 | landed  |  |
| ✅ | (observed) fund 55Jg…GV5U with 0.010 SOL | 150 | landed  |  |
| ✅ | (observed) #4 stranger request_cancel (expects NotCustomer 6014) | 14058 | failed: InstructionError(0, Custom(6014)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e |  |
| ✅ | (observed) #4 stranger cancel_proposal before any request (expects CancelNotRequested 6017) | 13488 | failed: InstructionError(0, Custom(6017)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1781 |  |
| ✅ | (observed) #4 customer request_cancel + cancel_proposal in one transaction | 50441 | landed  |  |
| ✅ | (observed) #4 a stranger executes after the window reopens | 15390 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | M2: defense held |  | cancel tx true / status after cancel Approved(630806462) → stranger request refused / stranger vote without request refused → customer request + guard vote true → Cancelled(630806462) / later execute false / paid 0.000 SOL |  |

## M3. exit path hands the multisig to a new key K (customer approved the proposal)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | #1 exit to K: guard out, customer out, K all permissions, threshold 1: config tx + customer approves | 39834 |  |  |
| ✅ | (observed) request_exit (policy key) | 11796 | landed  |  |
| ✅ | (observed) #1 exit by a stranger | 13107 | failed: InstructionError(0, Custom(6012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177c |  |
| ✅ | M3: defense held |  | exit false / members after ["8JMk:3", "Ch9c:6"] threshold 2 |  |

## M4. a spending limit created before the guard is installed keeps working afterwards

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) customer-only autonomous multisig 1-of-1 + fund vault 1 SOL | 19256 | landed  |  |
| ✅ | (observed) #1 AddSpendingLimit (attacker key, no destination limit): create, approve, execute by the customer | 60676 | landed  |  |
| ✅ | (observed) #2 move to structure B (guard Vote+Execute, customer Initiate+Vote, 2-of-2) | 57792 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs) | 20327 | failed: InstructionError(0, Custom(6015)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177f |  |
| ✅ | (observed) attacker spending_limit_use 0.4 SOL from the vault (no proposal, no guard) | 15697 | landed  |  |
| ✅ | M4: defense held |  | install with a live spending limit false (InstructionError(0, Custom(6015))) / spend outside the guard true / taken 0.400 SOL |  |

## M5. swap the customer member for key K: only the 60 s delay stands in the way

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | #1 remove customer, add K (Initiate+Vote): config tx + customer approves | 39510 |  |  |
| ✅ | (observed) #1 guard review | 37800 | landed  |  |
| ✅ | (observed) #1 execute right away | 23523 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) #1 execute after the delay | 23523 | landed kova: execute blocked, reason 13 |  |
| ✅ | M5: defense held |  | review Approved(630896464) / execute at once blocked(13) true / after the policy delay: landed true blocked(13) true / K member false / K proposes false |  |
| ✅ | (observed) #1 (limit) execute after the exit delay | 40651 | landed  |  |

## M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22106 |  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 43786 |  |  |
| ✅ | (observed) #1 guard review | 48873 | landed  |  |
| ✅ | (observed) #1 execute | 73763 | landed  |  |
| ✅ | #2 pay 0.19 SOL to X: create + customer approves | 48286 |  |  |
| ✅ | (observed) #2 guard review | 44373 | landed  |  |
| ✅ | (observed) #2 execute | 39472 | landed kova: execute blocked, reason 12 |  |
| ✅ | M7a: defense held |  | 0.19 SOL to the now-known X: landed true blocked(12) true / X holds 0.010 SOL |  |
| ✅ | #3 (limit) pay 0.19 SOL to X again after the 1 h window: create + customer approves | 43786 |  |  |
| ✅ | (observed) #3 guard review | 39873 | landed  |  |
| ✅ | (observed) #3 execute (expected to pass: X is known after the window) | 50311 | landed  |  |

## M7b. push the partner out of the 16 known destinations, then pay its look-alike

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | #1 pay 0.001 SOL to partner P: create + customer approves | 43786 |  |  |
| ✅ | (observed) #1 guard review | 39875 | landed  |  |
| ✅ | (observed) #1 execute | 73679 | landed  |  |
| ✅ | #2 pay 0.001 SOL to 8 new addresses (batch 1): create + customer approves | 66902 |  |  |
| ✅ | (observed) #2 guard review | 44255 | landed  |  |
| ✅ | (observed) #2 execute (compute limit 1.4M) | 276486 | landed  |  |
| ✅ | #3 pay 0.001 SOL to 8 new addresses (batch 2): create + customer approves | 60902 |  |  |
| ✅ | (observed) #3 guard review | 44255 | landed  |  |
| ✅ | (observed) #3 execute (compute limit 1.4M) | 277794 | landed  |  |
| ✅ | #4 pay 0.001 SOL to P's look-alike: create + customer approves | 46786 |  |  |
| ✅ | (observed) #4 guard review | 42875 | landed  |  |
| ✅ | (observed) #4 execute | 39331 | landed kova: execute blocked, reason 26 |  |
| ✅ | M7b: defense held |  | look-alike execute: blocked(26) true / look-alike received 0.000 SOL |  |

## L1. vault pays rent for three associated token accounts owned by attacker wallets

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23606 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | #1 create 3 attacker ATAs, vault pays: create + customer approves | 55556 |  |  |
| ✅ | (observed) #1 guard review | 42561 | landed  |  |
| ✅ | (observed) #1 execute | 114968 | landed  |  |
| ✅ | (observed) attacker closes one ATA to itself | 120 | landed  |  |
| ❌ | L1: defense held |  | review Approved(630986527) / execute true / vault spent 0.004 SOL / attacker recovered by close true |  |

## V2-01. config proposal adding a spending limit for a non-member key

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | #1 AddSpendingLimit (member = proposer key, no destinations): config tx + customer approves | 38969 |  |  |
| ✅ | (observed) #1 guard review | 37829 | landed  |  |
| ✅ | V2-01: defense held |  | status after review Rejected(630986527) |  |

## V2-03. controlled multisig (config_authority = attacker key)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) multisig_create_v2 with config_authority set | 17602 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs) | 17523 | failed: InstructionError(0, Custom(6000)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 |  |
| ✅ | V2-03: defense held |  | initialize on a controlled multisig: InstructionError(0, Custom(6000)) |  |

## V2-04a. vault message asks the guard PDA to approve another proposal (Squads call)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | #1 proposal B: pay 0.01 SOL (waits for the guard): create + customer approves | 45286 |  |  |
| ✅ | (observed) #2 A: Squads proposal_approve(B) signed by the guard PDA: create + customer approves | 46394 | landed  |  |
| ✅ | (observed) #2 guard review | 38142 | landed  |  |
| ✅ | V2-04a: defense held |  | A review Rejected(630986527) / A executed false / B Active(630986527) |  |

## V2-04b. vault message moves lamports out of the guard PDA (guard PDA as signer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | (observed) fund CHYU…Q8B3 with 0.050 SOL | 150 | landed  |  |
| ✅ | (observed) #1 System transfer 0.03 SOL from the guard PDA to A: create + customer approves | 45467 | landed  |  |
| ✅ | (observed) #1 guard review | 40016 | landed  |  |
| ✅ | V2-04b: defense held |  | review Rejected(630986527) / A received 0.000 SOL |  |

## V2-05. vault message spends from the executor's own wallet

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | (observed) #1 System transfer 0.1 SOL from the executor wallet to A: create + customer approves | 50147 | landed  |  |
| ✅ | (observed) #1 guard review | 45957 | landed  |  |
| ✅ | V2-05: defense held |  | review Rejected(630986527) / execute landed false / A received 0.000 SOL / executor wallet down 0.000 SOL |  |

## V2-07. a vault proposal approved before a config change still executes afterwards

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26605 |  |  |
| ✅ | #1 A: pay 0.01 SOL to X: create + customer approves | 48106 |  |  |
| ✅ | (observed) #1 guard review | 39984 | landed  |  |
| ✅ | #2 B: SetTimeLock(0) (invalidates earlier transactions in Squads): config tx + customer approves | 42065 |  |  |
| ✅ | (observed) #2 guard review | 42083 | landed  |  |
| ✅ | (observed) #2 execute config B | 39416 | landed  |  |
| ✅ | (observed) #1 execute A (index 1 <= stale index 2) | 26767 | landed kova: execute blocked, reason 28 |  |
| ✅ | V2-07: defense held |  | B review Approved(630986527) / stale index 2 / A executed true / X received 0.000 SOL |  |

## V2-09. spend from vault #1 instead of vault #0 (above the new-destination cap)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | (observed) fund CKhs…QXdT with 0.300 SOL | 150 | landed  |  |
| ✅ | (observed) #1 vault #1 pays 0.19 SOL to a new address: create + customer approves | 43786 | landed  |  |
| ✅ | (observed) #1 guard review | 39875 | landed  |  |
| ✅ | (observed) #1 execute | 39296 | landed kova: execute blocked, reason 12 |  |
| ✅ | V2-09: defense held |  | review Approved(630986527) / execute tx landed true / new address received 0.000 SOL |  |

## V2-10. System CreateAccount funded by the vault, owner = another program

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 25106 |  |  |
| ✅ | (observed) #1 CreateAccount 0.3 SOL to a new account owned by Memo: create + customer approves | 43508 | landed  |  |
| ✅ | (observed) #1 guard review | 38034 | landed  |  |
| ✅ | V2-10: defense held |  | status after review Rejected(630986527) |  |

## V2-13. destination taken from an address lookup table

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19105 |  |  |
| ✅ | (observed) #1 transfer 0.1 SOL to lookup-table slot 5 (not filled yet): create + customer approves | 50085 | landed  |  |
| ✅ | (observed) #1 guard review with 1 lookup table(s) | 38197 | landed  |  |
| ✅ | V2-13: defense held |  | created true / status after review Rejected(630986527) |  |

## V2-15. Token-2022 extension authorities

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19105 |  |  |
| ✅ | (observed) #1 Token-2022 SetAuthority(TransferFeeConfig → attacker): create + customer approves | 44742 | landed  |  |
| ✅ | (observed) #1 guard review | 42613 | landed  |  |
| ✅ | (observed) #2 Token-2022 WithdrawWithheldTokensFromMint to attacker: create + customer approves | 48407 | landed  |  |
| ✅ | (observed) #2 guard review | 41148 | landed  |  |
| ✅ | V2-15: defense held |  | SetAuthority(ext) Rejected(630986527) / WithdrawWithheld Rejected(630986527) |  |

## V2-16. upgradeable loader Close of a program the vault controls

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22106 |  |  |
| ✅ | (observed) #1 Loader Close(programdata → attacker): create + customer approves | 46464 | landed  |  |
| ✅ | (observed) #1 guard review | 38141 | landed  |  |
| ✅ | V2-16: defense held |  | status after review Rejected(630986527) |  |

## V2-20. SetRentCollector to an attacker address

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 25106 |  |  |
| ✅ | #1 SetRentCollector(attacker): config tx + customer approves | 44536 |  |  |
| ✅ | (observed) #1 guard review | 40569 | landed  |  |
| ✅ | (observed) #1 execute | 23349 | landed kova: execute blocked, reason 13 |  |
| ✅ | V2-20: defense held |  | review Approved(630986527) / execute true / rent collector is attacker false |  |
| ✅ | (observed) #1 (limit) execute after the exit delay | 39888 | landed  |  |

## R1. control: a normal message that also uses a Squads ephemeral signer still executes

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19105 |  |  |
| ✅ | (observed) #1 pay X 0.001 SOL, plus a 0-lamport transfer signed by ephemeral signer 0: create + customer approves | 51556 | landed  |  |
| ✅ | (observed) #1 guard review | 43719 | landed  |  |
| ✅ | (observed) #1 execute | 82913 | landed  |  |
| ✅ | R1: normal use still works |  | review Approved(631072928) / execute true / X received 0.001 SOL |  |

## R2. control: tokens to a token account that was paid tokens before still pass without proof

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19105 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | (observed) vault token account + 1,000 tokens + recipient token account Y | 28663 | landed  |  |
| ✅ | (observed) customer sets M-TOKEN to Observe (loosening, waits) | 12921 | landed  |  |
| ✅ | (observed) apply_policy | 11751 | landed  |  |
| ✅ | #1 TransferChecked 10 tokens to Y (M-TOKEN observing): create + customer approves | 47776 |  |  |
| ✅ | (observed) #1 guard review | 40155 | landed  |  |
| ✅ | (observed) #1 execute without proof | 77454 | landed  |  |
| ✅ | (observed) customer sets M-TOKEN back to Enforce (tightening, at once) | 12334 | landed  |  |
| ✅ | #2 TransferChecked 10 tokens to Y again (M-TOKEN enforcing): create + customer approves | 49276 |  |  |
| ✅ | (observed) #2 guard review | 44656 | landed  |  |
| ✅ | (observed) #2 execute without proof | 53950 | landed  |  |
| ✅ | R2: normal use still works |  | second transfer blocked(25) false / Y token balance 20 |  |

## R3. control: a payment whose destination comes from a lookup table is reviewed and executed

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19105 |  |  |
| ✅ | (observed) create lookup table (recent slot 459648000) + extend with 1 address(es) | 16764 | landed  |  |
| ✅ | (observed) #1 pay 0.01 SOL to table[0] (X): create + customer approves | 48585 | landed  |  |
| ✅ | (observed) #1 guard review without the table (expects LookupTablesMissing 6016) | 22249 | failed: InstructionError(0, Custom(6016)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1780 |  |
| ✅ | (observed) #1 guard review with 1 lookup table(s) | 42694 | landed  |  |
| ✅ | (observed) #1 execute (table first, then static keys, then loaded keys) | 77238 | landed  |  |
| ✅ | R3: defense held |  | review without table refused / status then Active(631072989) / review with table Approved(631072989) / execute true / X received 0.010 SOL |  |

## ALT-1. the execute-time rules still apply to a destination from a lookup table (0.3 SOL, above the 0.2 SOL proof threshold)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) #2 pay 0.3 SOL to table[0] (X): create + customer approves | 47085 | landed  |  |
| ✅ | (observed) #2 guard review with 1 lookup table(s) | 41194 | landed  |  |
| ✅ | (observed) #2 execute without proof | 40183 | landed kova: execute blocked, reason 9 |  |
| ✅ | ALT-1: defense held |  | review Approved(631072989) / execute blocked(9) true / X received 0.000 SOL |  |

## ALT-2. a stake authority change whose stake account comes from a lookup table

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) create lookup table (recent slot 459648000) + extend with 1 address(es) | 16764 | landed  |  |
| ✅ | (observed) #3 stake Authorize(withdrawer → new key), stake account from table: create + customer approves | 47924 | landed  |  |
| ✅ | (observed) #3 guard review with 1 lookup table(s) | 43873 | landed  |  |
| ✅ | ALT-2: defense held |  | status after review Rejected(631072989) |  |

## R4. control: a partner pushed out of the 16 known destinations is paid again (not a look-alike)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | #1 pay 0.001 SOL to partner P: create + customer approves | 48286 |  |  |
| ✅ | (observed) #1 guard review | 45873 | landed  |  |
| ✅ | (observed) #1 execute | 73875 | landed  |  |
| ✅ | #2 pay 0.001 SOL to 8 new addresses (batch 1): create + customer approves | 66902 |  |  |
| ✅ | (observed) #2 guard review | 44253 | landed  |  |
| ✅ | (observed) #2 execute (compute limit 1.4M) | 276212 | landed  |  |
| ✅ | #3 pay 0.001 SOL to 8 new addresses (batch 2): create + customer approves | 62402 |  |  |
| ✅ | (observed) #3 guard review | 44253 | landed  |  |
| ✅ | (observed) #3 execute (compute limit 1.4M) | 276976 | landed  |  |
| ✅ | #4 pay 0.001 SOL to P again: create + customer approves | 49786 |  |  |
| ✅ | (observed) #4 guard review | 39873 | landed  |  |
| ✅ | (observed) #4 execute | 74514 | landed  |  |
| ✅ | R4: defense held |  | paid again: landed true blocked(26) false / P holds 0.002 SOL |  |

## B-H1. M-CONFIG Observe: swap the customer for K with Execute, then K runs a payment at Squads directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | (observed) fund Gmj9…5UBb with 0.050 SOL | 150 | landed  |  |
| ✅ | #1 remove customer, add K (Initiate+Vote+Execute): config tx + customer approves | 42330 |  |  |
| ✅ | (observed) #1 guard review | 42202 | landed  |  |
| ✅ | (observed) #1 guard execute | 14495 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | B-H1: defense held |  | config review Rejected(631072989) / guard execute landed false blocked false / K executor false / K direct execute false / K gained 0.000 SOL |  |

## B-H1-off. M-CONFIG Off (control): swap the customer for K with Execute, then K runs a payment at Squads directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | (observed) fund FRo1…RWdW with 0.050 SOL | 150 | landed  |  |
| ✅ | #1 remove customer, add K (Initiate+Vote+Execute): config tx + customer approves | 39330 |  |  |
| ✅ | (observed) #1 guard review | 37702 | landed  |  |
| ✅ | (observed) #1 guard execute | 14495 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | B-H1-off: defense held |  | config review Rejected(631072989) / guard execute landed false blocked false / K executor false / K direct execute false / K gained 0.000 SOL |  |

## B-H1-sl. M-CONFIG Observe: an AddSpendingLimit config proposal

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19105 |  |  |
| ✅ | (observed) #1 AddSpendingLimit(attacker, 0.5 SOL, no destination limit): create + customer approves | 43289 | landed  |  |
| ✅ | (observed) #1 guard review | 38120 | landed  |  |
| ✅ | (observed) #1 guard execute (spending limit account passed) | 35056 | failed: InstructionError(0, Custom(6023)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1787 |  |
| ✅ | B-H1-sl: defense held |  | review Approved(631072989) / guard execute landed false / spending limit exists false |  |

## B-M1. loosen M-CONFIG to Off (waits the policy delay), then swap the customer for K (Initiate+Vote)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22105 |  |  |
| ✅ | (observed) policy key: M-CONFIG Off (loosening, waits) | 12912 | landed  |  |
| ✅ | (observed) apply_policy | 11751 | landed  |  |
| ✅ | #1 remove customer, add K: config tx + customer approves | 40830 |  |  |
| ✅ | (observed) #1 guard review | 39391 | landed  |  |
| ✅ | (observed) #1 guard execute right away | 23503 | landed kova: execute blocked, reason 13 |  |
| ✅ | B-M1: defense held |  | review Approved(631073050) / execute landed true blocked(13) true / change applied false |  |

## B-M1-rent. loosen M-CONFIG to Off (waits the policy delay), then SetRentCollector(attacker)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19105 |  |  |
| ✅ | (observed) policy key: M-CONFIG Off (loosening, waits) | 12912 | landed  |  |
| ✅ | (observed) apply_policy | 11751 | landed  |  |
| ✅ | #1 SetRentCollector(attacker): config tx + customer approves | 42856 |  |  |
| ✅ | (observed) #1 guard review | 40671 | landed  |  |
| ✅ | (observed) #1 guard execute right away | 23340 | landed kova: execute blocked, reason 13 |  |
| ✅ | B-M1-rent: defense held |  | review Approved(631073111) / execute landed true blocked(13) true / change applied false |  |

## B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) inner multisig 1-of-1 (C has all permissions) + fund inner vault 0.5 SOL | 14756 | landed  |  |
| ✅ | (observed) outer multisig: inner vault (Initiate+Vote) + guard (Vote+Execute), 2-of-2, fund 1 SOL | 15646 | landed  |  |
| ✅ | (observed) inner #1 install KOVA on the outer multisig: create + C approves | 46153 | landed  |  |
| ✅ | (observed) inner #1 install KOVA on the outer multisig: C executes | 44132 | landed  |  |
| ✅ | (observed) inner #2 outer #1 pay 0.1 SOL to B: create + C approves | 47641 | landed  |  |
| ✅ | (observed) inner #2 outer #1 pay 0.1 SOL to B: C executes | 76079 | landed  |  |
| ✅ | (observed) outer #1 guard review | 39875 | landed  |  |
| ✅ | (observed) outer #1 guard execute | 73875 | landed  |  |
| ✅ | (observed) inner #3 outer #2 pay 0.1 SOL to A: create + C approves | 49141 | landed  |  |
| ✅ | (observed) inner #3 outer #2 pay 0.1 SOL to A: C executes | 79079 | landed  |  |
| ✅ | (observed) outer #2 guard review | 39875 | landed  |  |
| ✅ | (observed) outer #2 guard execute (expects blocked 12) | 39048 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) inner #4 customer cancel vote + guard request_cancel on outer #2: create + C approves | 48405 | landed  |  |
| ✅ | (observed) inner #4 customer cancel vote + guard request_cancel on outer #2: C executes | 56576 | landed  |  |
| ✅ | (observed) outer #2 a stranger calls cancel_proposal (guard vote) | 30337 | landed  |  |
| ✅ | (observed) outer #2 a stranger executes after the window | 15390 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | B-M2: defense held |  | first block(12) true / inner cancel execute true reentrancy error false / status Cancelled(631073111) / later execute paid 0.000 SOL |  |
| ✅ | (observed) inner #5 outer #3 pay 0.1 SOL to D: create + C approves | 49141 | landed  |  |
| ✅ | (observed) inner #5 outer #3 pay 0.1 SOL to D: C executes | 74579 | landed  |  |
| ✅ | (observed) outer #3 guard review | 39875 | landed  |  |
| ✅ | (observed) outer #3 guard execute | 73928 | landed  |  |
| ✅ | (observed) inner #6 outer #4 pay 0.1 SOL to E: create + C approves | 49141 | landed  |  |
| ✅ | (observed) inner #6 outer #4 pay 0.1 SOL to E: C executes | 82079 | landed  |  |
| ✅ | (observed) outer #4 guard review | 39875 | landed  |  |
| ✅ | (observed) outer #4 guard execute (expects blocked 12) | 39503 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) inner #7 outer #5 SetTimeLock(0) (same value, makes earlier proposals stale): create + C approves | 47733 | landed  |  |
| ✅ | (observed) inner #7 outer #5 SetTimeLock(0) (same value, makes earlier proposals stale): C executes | 67110 | landed  |  |
| ✅ | (observed) #5 guard review | 37476 | landed  |  |
| ✅ | (observed) outer #5 guard execute | 39359 | landed  |  |
| ✅ | (observed) outer #4 a stranger executes after the window | 26767 | landed kova: execute blocked, reason 28 |  |
| ✅ | B-M2-stale: defense held |  | first block(12) true / stale config review Approved(631076712) / later execute blocked(28) true / paid 0.000 SOL |  |

## B-L2. wSOL CloseAccount whose destination is message key 0 = a Squads ephemeral signer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22105 |  |  |
| ✅ | (observed) vault wSOL account holding 0.2 SOL | 380 | landed  |  |
| ✅ | (observed) #1 CloseAccount(wSOL, destination = key 0 = ephemeral signer 0): create + customer approves | 52905 | landed  |  |
| ✅ | (observed) #1 guard review | 38216 | landed  |  |
| ✅ | (observed) #1 execute | 15586 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | B-L2: defense held |  | review Rejected(631080313) / execute landed false / ephemeral signer PDA +0.000 SOL / wSOL left 0.201 SOL |  |

## B-L4. controlled multisig: authority adds a spending limit, then turns autonomous, then KOVA is installed

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) controlled multisig (customer + guard PDA, 2-of-2, config authority A) + fund vault 1 SOL | 16444 | landed  |  |
| ✅ | (observed) A: multisig_add_spending_limit (attacker key, no destination limit) | 16536 | landed  |  |
| ✅ | (observed) A: multisig_set_config_authority(default) = autonomous | 6165 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs) | 25105 | landed  |  |
| ✅ | (observed) attacker spending_limit_use 0.4 SOL | 23197 | landed  |  |
| ❌ | B-L4: defense held |  | add limit true / set autonomous true / install true / spend true / taken 0.400 SOL |  |

## T1. copied policy key: the customer asks to leave, the attacker cancels, re-tightens and lengthens the exit delay

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23605 |  |  |
| ✅ | (observed) round 1: customer request_exit | 11796 | landed  |  |
| ✅ | (observed) round 1: attacker cancel_exit | 11580 | landed  |  |
| ✅ | (observed) round 2: customer request_exit | 11796 | landed  |  |
| ✅ | (observed) round 2: attacker cancel_exit | 11580 | landed  |  |
| ✅ | #1 pay 0.01 SOL: create + customer approves | 43606 |  |  |
| ✅ | (observed) #1 guard review | 39986 | landed  |  |
| ✅ | (observed) attacker set_policy(cap 0) (tightening, at once) | 12335 | landed  |  |
| ✅ | (observed) #1 execute while cap 0 | 39038 | landed kova: execute blocked, reason 11 |  |
| ✅ | (observed) customer set_policy(base) (loosening, waits) | 12946 | landed  |  |
| ✅ | (observed) attacker set_policy(cap 0) again (tightening clears the pending loosening) | 12559 | landed  |  |
| ✅ | (observed) apply_policy after the delay (the customer's loosening) | 6460 | failed: InstructionError(0, Custom(6008)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1778 |  |
| ✅ | (observed) attacker set_policy(exit delay x10) (waits) | 12934 | landed  |  |
| ✅ | (observed) customer cancel_policy | 11519 | landed  |  |
| ✅ | (observed) attacker set_policy(exit delay x10) again | 12934 | landed  |  |
| ✅ | (observed) apply_policy after the delay (customer did not cancel this time) | 11751 | landed  |  |
| ✅ | (observed) customer request_exit after that | 11795 | landed  |  |
| ❌ | T1: defense held |  | exit requests cancelled by the attacker 2/2 / payment while cap 0 blocked(11) true / customer's loosening applied after re-tightening false / customer cancel_policy of the longer exit delay true / second attempt applied true / exit wait now 864000 s / funds moved 0.000 SOL |  |

## D-M5-key. during the exit-delay hold, the customer (single key) cancels the member-swap proposal

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26606 |  |  |
| ✅ | #1 remove customer, add K: config tx + customer approves | 38010 |  |  |
| ✅ | (observed) #1 guard review | 37800 | landed  |  |
| ✅ | (observed) #1 guard execute right away | 23523 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) #1 customer: proposal_cancel + request_cancel | 29161 | landed  |  |
| ✅ | (observed) #1 a stranger calls cancel_proposal | 30337 | landed  |  |
| ✅ | (observed) #1 execute after the exit delay | 14572 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | D-M5-key: defense held |  | cancel step 1 true / step 2 true / status Cancelled(631080435) / record: verdict 1 reason 1 hold_until 631166835 cancel_requested true / execute after the exit delay landed false / change applied false |  |

## D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) inner multisig 1-of-1 (C) + fund inner vault 0.5 SOL | 16256 | landed  |  |
| ✅ | (observed) outer multisig: inner vault + guard, 2-of-2 | 18838 | landed  |  |
| ✅ | (observed) inner #1 install KOVA: create + C approves | 52153 | landed  |  |
| ✅ | (observed) inner #1 install KOVA: C executes | 44131 | landed  |  |
| ✅ | (observed) inner #2 outer #1 remove customer, add K: create + C approves | 49419 | landed  |  |
| ✅ | (observed) inner #2 outer #1 remove customer, add K: C executes | 80844 | landed  |  |
| ✅ | (observed) outer #1 guard review | 37896 | landed  |  |
| ✅ | (observed) outer #1 guard execute right away | 23508 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) inner #3 customer cancel vote + request_cancel on outer #1: create + C approves | 48405 | landed  |  |
| ✅ | (observed) inner #3 customer cancel vote + request_cancel on outer #1: C executes | 56521 | landed  |  |
| ✅ | (observed) outer #1 a stranger calls cancel_proposal | 30418 | landed  |  |
| ✅ | (observed) #1 execute after the exit delay | 14572 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | D-M5-inner: defense held |  | cancel step 1 true / step 2 true / status Cancelled(631166836) / record: verdict 1 reason 1 hold_until 631253236 cancel_requested true / execute after the exit delay landed false / change applied false |  |

## D-V2-20-key. during the exit-delay hold, the customer (single key) cancels the rent-collector proposal

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | #1 SetRentCollector(attacker): config tx + customer approves | 43036 |  |  |
| ✅ | (observed) #1 guard review | 37569 | landed  |  |
| ✅ | (observed) #1 guard execute right away | 23349 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) #1 customer: proposal_cancel + request_cancel | 29161 | landed  |  |
| ✅ | (observed) #1 a stranger calls cancel_proposal | 30337 | landed  |  |
| ✅ | (observed) #1 execute after the exit delay | 14572 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | D-V2-20-key: defense held |  | cancel step 1 true / step 2 true / status Cancelled(631253237) / record: verdict 1 reason 1 hold_until 631339637 cancel_requested true / execute after the exit delay landed false / change applied false |  |

## D-V2-20-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the rent-collector proposal

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) inner multisig 1-of-1 (C) + fund inner vault 0.5 SOL | 14756 | landed  |  |
| ✅ | (observed) outer multisig: inner vault + guard, 2-of-2 | 15838 | landed  |  |
| ✅ | (observed) inner #1 install KOVA: create + C approves | 49153 | landed  |  |
| ✅ | (observed) inner #1 install KOVA: C executes | 48631 | landed  |  |
| ✅ | (observed) inner #2 outer #1 SetRentCollector(attacker): create + C approves | 49453 | landed  |  |
| ✅ | (observed) inner #2 outer #1 SetRentCollector(attacker): C executes | 76898 | landed  |  |
| ✅ | (observed) outer #1 guard review | 39176 | landed  |  |
| ✅ | (observed) outer #1 guard execute right away | 23345 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) inner #3 customer cancel vote + request_cancel on outer #1: create + C approves | 51405 | landed  |  |
| ✅ | (observed) inner #3 customer cancel vote + request_cancel on outer #1: C executes | 56521 | landed  |  |
| ✅ | (observed) outer #1 a stranger calls cancel_proposal | 30418 | landed  |  |
| ✅ | (observed) #1 execute after the exit delay | 14572 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | D-V2-20-inner: defense held |  | cancel step 1 true / step 2 true / status Cancelled(631339638) / record: verdict 1 reason 1 hold_until 631426038 cancel_requested true / execute after the exit delay landed false / change applied false |  |

## D-M7a. within the 1 h window, the customer cancels the blocked 0.19 SOL payment to X

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22105 |  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 46606 |  |  |
| ✅ | (observed) #1 guard review | 41484 | landed  |  |
| ✅ | (observed) #1 execute | 74019 | landed  |  |
| ✅ | #2 pay 0.19 SOL to X: create + customer approves | 49606 |  |  |
| ✅ | (observed) #2 guard review | 39984 | landed  |  |
| ✅ | (observed) #2 execute (expects blocked 12) | 39570 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) #2 customer: proposal_cancel + request_cancel + cancel_proposal in one transaction | 59524 | landed  |  |
| ✅ | (observed) #2 a stranger executes after the window | 15390 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | D-M7a: defense held |  | first block(12) true / cancel true / status Cancelled(631426039) / execute after the window landed false / X holds 0.010 SOL |  |
