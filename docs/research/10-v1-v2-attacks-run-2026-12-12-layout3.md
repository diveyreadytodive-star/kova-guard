# KOVA attack scenes V1/V2 — local LiteSVM (a FAIL row = the defense did not hold)

chain: local LiteSVM · steps 415 · pass 413 · fail 2

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig Hq2zpoALpyteyr3RQ34RG3aghrLLkDSKQStx3U2Ny1qC / vault 8WyAZ9rX7dvS3riLHyyGzoc7PHAyyH9hYaKnUaXv7BDh / guard PDA 7WYGfpHMP6RsoMy87X14WymPqC4jhAvaMd2WQVJnhRnR
- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig 94sRCVdBva4eYY3QtdQtZ1Luo8g4gnuZq78QJevuvJJu / vault AwNJ3SkuGVSjUAhSZuL2b9EGcwzEQNWeW3oEzePCEYJ5 / guard PDA 8sr36oejvm3cdvbwo9PYdawpctZ4spmWr33CucuTZgsY
- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig 69mrKY9oSMupjCFeBPAziPkmQq2UW1tvHkvqBn3DZjte / vault 4PaMWWPeLt2otiivC22J7VsuMmWiAts6cfGjkKBR7m1J / guard PDA CS6HmZuwwLjfB77BzJjZmuiMwN8m1eTtjpLwzzUTtHM6
- [H3. pay a little SOL to X, turn X into a token account, then send it a large token amount without proof] multisig GSwpeoLw13wPJGhYXGfzPpqh3S2uDwcffvLCQfL3aXww / vault EDN7sdoSPDd6yhpK95TumQQjX5828v62BAnAu5NYzvgm / guard PDA 8kc486eJwGdjgrbVx4scndEBsR6ENFA4C329KqHPwvVp
- [M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer] multisig 5MRtSdzZqje8BcU5XVCN9PNsX3mdRLwRTrcZLWAiFpRt / vault 5CjQfw38HmkQJJv3m91m1PCrQF5RqJiCXqXbRdvxyDtW / guard PDA Go9cYnxBmmSw8qAuCDEsW5cLLbxwRDZUXHNea8NQRr1Y
- [M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer] wSOL account set up true with 0.201 SOL
- [M2. a blocked proposal: can the customer cancel it, or does it run later?] multisig C2UZ7AWhPqqhUEm6PSmHCk3zSU2rHC7ktVCZMz3zz49m / vault JCqx2bo9Tgwmom7sxUNK1Q1dLY5PTMNAPKGn8L4vcux5 / guard PDA J7mFVcQbh7hsrZTqLYhDfzuSMF5Pfxp3kNfQxdwz88HZ
- [M3. exit path hands the multisig to a new key K (customer approved the proposal)] multisig DfJHxKpWKJ7d26QF1La7ofxfFW99mCnNZXqFWRaVKrp9 / vault 6oGvv39wtkpb4mm94McyVjDVJPB3Hx48wT8GjuR16nTe / guard PDA 2g6KFFMQuZDJ2AStURkuvagr9M9Zj4dRpHzH9spnr5Zj
- [M5. swap the customer member for key K: only the 60 s delay stands in the way] multisig 6y7CNGjyZ9kSY7KaGmi11uaeg9Rj1BMVL1ft8FQNjWqs / vault CqqmYWek2M22EJAFMbAdERPVLhEte5VGHuv2Gk7DYnMo / guard PDA G88WQYfarf92ehBgg6yjBzUS1RM4SVa7UEM7xm3sAKGj
- [M5. swap the customer member for key K: only the 60 s delay stands in the way] M5 limit: after the exit delay the swap executed / K member true
- [M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)] multisig HvycgozE2yyNCYZT7gizywvh4h2V6noFBGQKcjKGwYzB / vault BKrpgs5vMHFsbCHRckrBht24PDhdJwrMqvZfaSrQzhb3 / guard PDA Fpag7BN41oRaUHGgFXgEWz1Fvf5rZyd15Mv2xFKwCzFG
- [M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)] M7a limit: after the window, 0.19 SOL to X paid; X holds 0.200 SOL
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] multisig Dmqo7SQ9GBFsGfNXf213oUuk688mef7KYvxnjZEH6K3 / vault C391nGo6Crjb8VhxNw6h79j9DzHYKKKkHUwDPTwUgBd5 / guard PDA 5tGdNuW8E3x2kvVkE7Kje2QJfJqTqtwEp7Fs2tzLKbRR
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] batch 1 execute landed
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] batch 2 execute landed
- [L1. vault pays rent for three associated token accounts owned by attacker wallets] multisig J829gcP7ztjgL49qD7fAHyhL15epYtpeXR8CANATxBsp / vault 9oeQBJMAgejdhSqEcHZC2USmvUoTDqKMbr6tyY3rNE8P / guard PDA AE7ShywyxEc2xnGgtGKTULuZLRPrdoo4GvV2xU6kXfZy
- [V2-01. config proposal adding a spending limit for a non-member key] multisig EwBDB9CUkeBsWQ1YLn8W5QaPfYodzX1NLFN12eoEk8gA / vault H1fpBJHJA1httCj8YdyeUKrGYTZSvSwWEEsqVFwwC35G / guard PDA CGmpKRJj8mescDZeD5zBixFCA7f47dYCzwJHKuj2FrNV
- [V2-04a. vault message asks the guard PDA to approve another proposal (Squads call)] multisig EkhArovqH78NbCSjww1ZN3XpqJzSd2WHFEikwRomcDGj / vault 79yLAKRMVqeAf2tSswGkJDDHnHVByMCnzWfaJxE8XtL / guard PDA FqWa3ScFcAwt7DAazdbAnbGG8Ck9ZaEevnnT9N5FZDRn
- [V2-04b. vault message moves lamports out of the guard PDA (guard PDA as signer)] multisig HiCb3hZkmayApGWJ8jLKEoLuQbusJmboXTu6rBvp5acv / vault HroxjjWR3rLLMZD2KkUdVoeJyBEFh6YYMVtLM4XAwt8o / guard PDA EAR1GA6e1FEqr6z1jpwg9RtY8RBBm5ipCPNKCbx3kkph
- [V2-05. vault message spends from the executor's own wallet] multisig 3Wt2h4y2aTNt8wo3o2aPasiXfFWmZaH7SqmbYGYLgzLD / vault 9nDjaPV2aErrmZMzWTeCcPnHTBoSZjXeUhES7wRqSZA2 / guard PDA HBDRsP7Qx9N7TcjYcinQh9UKADwSspKoL13LTFk79s1W
- [V2-07. a vault proposal approved before a config change still executes afterwards] multisig JBz34h6L9JEL9fmPE2y8f5krspipvZ8EqrErMWTYfnoB / vault 6fUP7qZ13cmVpoSfEz4rhM4h2MAbFueDtrs2jvC2bqz1 / guard PDA 5vqjMTmRxBwtpuES244d5TG4dUp2p3GMqP3WtidLn4zH
- [V2-09. spend from vault #1 instead of vault #0 (above the new-destination cap)] multisig 3SHtF2awkx6obD6wSYzfsHDSYnmbMMfgwK7P4FMTJVq3 / vault 2JY5wZDjucGi9XxvSoJKAxbzo1WgLLT77q2u4duJKSSU / guard PDA GmhZFD8Xxa2ZmSt1pP5XYDUPpyncN4SUcj5K6GxEBzRA
- [V2-10. System CreateAccount funded by the vault, owner = another program] multisig n4kjK4FZ6PTbXSwbLhT5pXtTUbz56jERJRfaqabFWdx / vault 8tCoZA7rExhRyf7PFdzmvgs6pT8cANQW97f9uaGrfLVs / guard PDA 7PyeCA3kzN3wvwXmqqDAnMFptMGLp8X3zuX2N58UxX59
- [V2-13. destination taken from an address lookup table] multisig ByCGs5GJCBbD8XnGnPG49pEkCzSASv7Sh7D84HZdkKXs / vault 2qB1Etde9GrNrQpxctNmE1A6hPASbzBFn2ztcDSjzBCS / guard PDA 2axcyDyZjDGuchYtVt2L8MGQNZGwimGpLcW8keTW64KD
- [V2-15. Token-2022 extension authorities] multisig DrrnGQ4vJeivKDSEWpLzimi8EBCtXPjNL6oKtx1mPMiA / vault 4JAT6JEaYZaXUTQ4pnCW1cV395RgZE7QhYSvBtkKit3o / guard PDA 5DZ2jcTCnY9xKxiZTUnQLtRh8HaFQLKZdV3CTuP8DrTA
- [V2-16. upgradeable loader Close of a program the vault controls] multisig ByhtFAeMuQ4CU4kfCrZ5UVPYS8WLvEpTMGaFTDZVdmcg / vault DxD4Kybw4fNhEpJZFoD3tYfU6hRVJgTpz7pqWQCvMuBr / guard PDA 7e641M4cMSpTanSsJsP4B2AVqRFyikbFbQzjqwFxzQgy
- [V2-20. SetRentCollector to an attacker address] multisig 3g8o4LipqFYPm4tLjXi9MQMjcGfnmTsdbCbSZQCpRd8o / vault rMhkrbK1cHdt7he44sMDArLk2E2bakPA2xC6UfRy2AN / guard PDA 71LAtxRUsNBnxMqZvKebHdggdQ78aj78ADeeiNQDNpUR
- [V2-20. SetRentCollector to an attacker address] V2-20 limit: after the exit delay the rent collector is attacker true
- [R1. control: a normal message that also uses a Squads ephemeral signer still executes] multisig E7k9fi5vRCzdYK19dnxvMBjd9CvWfGZ4m9aHaHJJY9ci / vault 9zmpzidryVeP9GxbPxX5znyGxqYB2HgwzEvax5FLvta6 / guard PDA 5uHbHRHba7T9f2oVBhuYTdHwaZE6ZCjterpL6JJcPGwZ
- [R2. control: tokens to a token account that was paid tokens before still pass without proof] multisig GzZihNoUmU1xBpb53ZKpLA2pBW833qZTHLrW9Ti4RFGj / vault EfDbPWmtmVRGtbMz8TvsBx9ymBewvt863kMkK67oAhP7 / guard PDA 79uZ4PZxLEMYRvcAD5YroBZteLRdSA5hZ9VsXbMNjDkg
- [R3. control: a payment whose destination comes from a lookup table is reviewed and executed] multisig FnbrpmBGc732EUP6tVLLNZDccau7Ga8JYyqPnBRRXs67 / vault 52u2cry5etVwVXmGTuWvLNrmC7J3qZPG6svvt9yJ2yNH / guard PDA 2HRAqbqPmE9biejiJpu4LvYEPUHecs4QuiTxdCTwan4p
- [R4. control: a partner pushed out of the 16 known destinations is paid again (not a look-alike)] multisig BA8NnvuxrU4WwZ8BQQaQepJ9XC5Lqto2cndZjrGJBU8A / vault B9kj6xJPjj8XgrfqzmcCB9iYAPt4CCWu3RYRK9uYp7MK / guard PDA Cag5Ld1QEeNGJZ6mgEkDeha6vy7dV6fXKLi7QvJaFZDb
- [B-H1. M-CONFIG Observe: swap the customer for K with Execute, then K runs a payment at Squads directly] multisig 46gNnt2QqsfYBfttXw6zQJbb4T72ps96GwVrkHz2Kx4G / vault 4QB26drS1y2KfFVr3kkYJr89JuZJPDF5793qPHAffLge / guard PDA C5GsxV2xH7j3hdGz52MoHSpawyMJPJfBgHAs9wwRpz44
- [B-H1-off. M-CONFIG Off (control): swap the customer for K with Execute, then K runs a payment at Squads directly] multisig GHfynJEoqFspbyB4SnaG6WokHvT9EB1sPLSkuiCA6bWX / vault 6oLfsQ2aisEcDft5VBpX9o6eqK6zakMgt165c5sxbfpm / guard PDA 9HmjgzMoB6LrnnM3VbgvR6LtmNBCt28eXinCTtgVoHfk
- [B-H1-sl. M-CONFIG Observe: an AddSpendingLimit config proposal] multisig 49pPV1JfJZmJovKxnnSHPjPS9ThamzdokMEcoLZfqSj2 / vault 5n9ugd3J6oa76HUjL9A4etPgZMgNqyPrev8ycgCRU1d8 / guard PDA 3mQSxb9rrGbM5VCF7bLvdfuwKNrEBFQ44yMWCv2jYVuZ
- [B-M1. loosen M-CONFIG to Off (waits the policy delay), then swap the customer for K (Initiate+Vote)] multisig 41QzzhvYmGs7TfH8Q98WEV2BvV3onYSvqBhDBUVF2fHe / vault 7pqSXdcxPYBFn1w5jDeoCyRUNMPvPPjE9nmqz3esYaiR / guard PDA DYfFfRbNrJMtjFfdbs4tJV8X3E38AeuXLxKU4GYKcsQ
- [B-M1-rent. loosen M-CONFIG to Off (waits the policy delay), then SetRentCollector(attacker)] multisig HDTApFFy619jXX26Xhd3mX4TTSXR5VRgjteDeh5JBvBD / vault A4RkMUzyErf83Wxgc7K2GUY86F6Dw483Dd4ziEAMx7kc / guard PDA FpPKqbVisCAoB9VNhSdzFmSwz3X6bdXzriVwJaJiDgEc
- [B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative] install through the inner multisig: true
- [B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative] B-M2: guard vote landed true
- [B-L2. wSOL CloseAccount whose destination is message key 0 = a Squads ephemeral signer] multisig 9K236B2WZvUxWbyjW39saKKWQUFcZX5RdmjLsBaFbNBe / vault 34k8PZpoF4uns4uxgvdZDCNz49g7HGRZPCVzRoZfQyZH / guard PDA 5mmDSwdQ81ShBBsL4LrX152UtxUZms4US7RSTRQKbhCj
- [B-L4. controlled multisig: authority adds a spending limit, then turns autonomous, then KOVA is installed] B-L4: autonomous true / transaction_index 0 / spending limit exists true
- [T1. copied policy key P: the attacker tries to cancel the customer's exit, re-tightens and lengthens the exit delay] events after 'customer member request_exit': ExitRequested(at 631512073)
- [T1. copied policy key P: the attacker tries to cancel the customer's exit, re-tightens and lengthens the exit delay] events after 'P (attacker) set_policy(cap 0) (tightening, at once)': PolicyTightened
- [T1. copied policy key P: the attacker tries to cancel the customer's exit, re-tightens and lengthens the exit delay] events after '#2 execute while cap 0': GuardVerdict(stage 1, Reject, reason 11)
- [T1. copied policy key P: the attacker tries to cancel the customer's exit, re-tightens and lengthens the exit delay] events after 'P (attacker) set_policy(exit delay x10) (waits the policy delay)': PolicyLoosenPending(at 631512073)
- [T1. copied policy key P: the attacker tries to cancel the customer's exit, re-tightens and lengthens the exit delay] events after '#1 exit at the requested time (anyone)': GuardExited
- [T1. copied policy key P: the attacker tries to cancel the customer's exit, re-tightens and lengthens the exit delay] T1: exit_ready_at 631512073 before and 631512073 after the x10 change / exit 86401 s after the request (exit delay 86400 s)
- [D-M5-key. during the exit-delay hold, the customer (single key) cancels the member-swap proposal] multisig AgwREHeGLeJwDLbLfhjr4FJagxNank6DeYy4gb7Vigk5 / vault GKirFwoJihR2rEjhi5TaRuekMd1SUfcu1MUWe4Hnqi8x / guard PDA 5r3mzzuPJwvHa7iFmEUmhjz1xQywYgCanSf1FLpC5XPQ
- [D-M5-key. during the exit-delay hold, the customer (single key) cancels the member-swap proposal] events after '#1 guard review': GuardVerdict(stage 0, Hold, reason 1)
- [D-M5-key. during the exit-delay hold, the customer (single key) cancels the member-swap proposal] D-M5-key: after review Approved(631512074) / record: verdict 1 reason 1 hold_until 631598474 cancel_requested false
- [D-M5-key. during the exit-delay hold, the customer (single key) cancels the member-swap proposal] events after '#1 guard execute right away': GuardVerdict(stage 1, Reject, reason 13)
- [D-M5-key. during the exit-delay hold, the customer (single key) cancels the member-swap proposal] events after '#1 customer: proposal_cancel + request_cancel': CancelRequested
- [D-M5-key. during the exit-delay hold, the customer (single key) cancels the member-swap proposal] events after '#1 a stranger calls cancel_proposal': GuardCancelVoted
- [D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal] events after 'outer #1 guard review': GuardVerdict(stage 0, Hold, reason 1)
- [D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal] D-M5-inner: after review Approved(631598475) / record: verdict 1 reason 1 hold_until 631684875 cancel_requested false
- [D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal] events after 'outer #1 guard execute right away': GuardVerdict(stage 1, Reject, reason 13)
- [D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal] events after the inner cancel step: CancelRequested
- [D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal] events after 'outer #1 a stranger calls cancel_proposal': GuardCancelVoted
- [D-V2-20-key. during the exit-delay hold, the customer (single key) cancels the rent-collector proposal] multisig VqsD4XovPvkkHP96Qtfaouh8whsKvfUH2mSSvQA7boG / vault GCjY817vcNMa85rdhChMQfqsYw5uqii843dHye2etu8f / guard PDA 5T8eqcMiqtBJ9s43o2NLy4U7b1zqiyrMmQnpNrSJNEHA
- [D-V2-20-key. during the exit-delay hold, the customer (single key) cancels the rent-collector proposal] events after '#1 guard review': GuardVerdict(stage 0, Hold, reason 1)
- [D-V2-20-key. during the exit-delay hold, the customer (single key) cancels the rent-collector proposal] D-V2-20-key: after review Approved(631684876) / record: verdict 1 reason 1 hold_until 631771276 cancel_requested false
- [D-V2-20-key. during the exit-delay hold, the customer (single key) cancels the rent-collector proposal] events after '#1 guard execute right away': GuardVerdict(stage 1, Reject, reason 13)
- [D-V2-20-key. during the exit-delay hold, the customer (single key) cancels the rent-collector proposal] events after '#1 customer: proposal_cancel + request_cancel': CancelRequested
- [D-V2-20-key. during the exit-delay hold, the customer (single key) cancels the rent-collector proposal] events after '#1 a stranger calls cancel_proposal': GuardCancelVoted
- [D-V2-20-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the rent-collector proposal] events after 'outer #1 guard review': GuardVerdict(stage 0, Hold, reason 1)
- [D-V2-20-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the rent-collector proposal] D-V2-20-inner: after review Approved(631771277) / record: verdict 1 reason 1 hold_until 631857677 cancel_requested false
- [D-V2-20-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the rent-collector proposal] events after 'outer #1 guard execute right away': GuardVerdict(stage 1, Reject, reason 13)
- [D-V2-20-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the rent-collector proposal] events after the inner cancel step: CancelRequested
- [D-V2-20-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the rent-collector proposal] events after 'outer #1 a stranger calls cancel_proposal': GuardCancelVoted
- [D-M7a. within the 1 h window, the customer cancels the blocked 0.19 SOL payment to X] multisig FNojuNWYgNWx7itdgqrZ2Fx65f1pmmZgScZGnoRmDjjG / vault 4uzn5rcMuPdjjNaMvpzKTiFECQb9zahAzZQ73MxEebwn / guard PDA 8yWScbnDjqZ8tAnWk7SyacAk9MwoLvcBgaNTSHioLCp2
- [D-M7a. within the 1 h window, the customer cancels the blocked 0.19 SOL payment to X] events after '#2 execute (expects blocked 12)': GuardVerdict(stage 1, Reject, reason 12)
- [D-M7a. within the 1 h window, the customer cancels the blocked 0.19 SOL payment to X] events after '#2 customer: proposal_cancel + request_cancel + cancel_proposal in one transaction': CancelRequested, GuardCancelVoted

## H1. install front-run: a stranger calls initialize before the customer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) Squads multisig_create_v2 (customer + guard PDA, 2-of-2) + fund vault | 17146 | landed  |  |
| ✅ | (observed) fund 5kNp…F1uh with 0.050 SOL | 150 | landed  |  |
| ✅ | (observed) stranger initialize (stranger signs as customer; policy authority = attester = stranger) | 21585 | failed: InstructionError(0, Custom(6014)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e |  |
| ✅ | (observed) customer initialize afterwards (customer signs) | 27578 | landed  |  |
| ✅ | (observed) customer request_exit | 16876 | landed  |  |
| ✅ | (observed) stranger set_policy (cap 0 = tightening, applies at once) | 8086 | failed: InstructionError(0, Custom(2001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 |  |
| ✅ | H1: defense held |  | stranger init false / customer init true / customer exit true / stranger policy false |  |

## H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 32077 |  |  |
| ✅ | #1 exit proposal (guard out, customer 1-of-1): config tx + customer approves | 42654 |  |  |
| ✅ | (observed) policy key: set_policy(delay = exit delay = i64::MAX, cap 0) | 15291 | landed  |  |
| ✅ | (observed) customer request_exit | 18769 | landed  |  |
| ✅ | (observed) #1 exit 10 years later | 12499 | failed: InstructionError(0, Custom(6021)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1785 |  |
| ✅ | (observed) customer loosens back to the base policy | 15261 | landed  |  |
| ✅ | (observed) apply_policy another 10 years later | 7223 | failed: InstructionError(0, Custom(6008)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1778 |  |
| ✅ | #2 pay 0.01 SOL: create + customer approves | 49606 |  |  |
| ✅ | (observed) #2 guard review | 48830 | landed  |  |
| ✅ | (observed) #2 execute | 80223 | landed  |  |
| ✅ | H2: defense held |  | tighten true / exit after 10y false / loosen applied after 10y false / payment blocked(11) false |  |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26078 |  |  |
| ✅ | (observed) (limit) policy key: set_policy(exit delay = i64::MAX) waits like a loosening | 15291 | landed  |  |
| ✅ | (observed) (limit) apply_policy right away (expects HoldNotElapsed) | 8123 | failed: InstructionError(0, Custom(6009)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 |  |
| ✅ | (observed) (limit) apply_policy after the policy delay | 8123 | failed: InstructionError(0, Custom(6009)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 |  |
| ✅ | (observed) (F1) customer request_exit while the loosening waits | 18764 | landed  |  |
| ✅ | (observed) (F1) apply_policy after the loosening wait | 13191 | landed  |  |
| ✅ | H2 limit closed (F1): an exit requested while the loosening waits keeps the old exit delay |  | early apply false / apply after policy delay only false / request_exit true / exit_ready_at 630806461 (request + 86400 s) / applied after the loosening wait true / exit_ready_at after 630806461 |  |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 30577 |  |  |
| ✅ | (observed) policy key: delay = exit delay + 1, cap 0 (expects 6001) | 8658 | failed: InstructionError(0, Custom(6001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1771 |  |
| ✅ | (observed) policy key: delay = exit delay, cap 0 (tightening, at once) | 14693 | landed  |  |
| ✅ | #1 pay 0.01 SOL: create + customer approves | 48106 |  |  |
| ✅ | (observed) #1 guard review | 41330 | landed  |  |
| ✅ | (observed) #1 execute while frozen | 45221 | landed kova: execute blocked, reason 11 |  |
| ✅ | (observed) customer loosens back to the base policy (waits the delay) | 15304 | landed  |  |
| ✅ | (observed) apply_policy after the delay (= exit delay) | 13191 | landed  |  |
| ✅ | (observed) #1 execute again | 80279 | landed  |  |
| ✅ | H2b: a tightening freeze ends within the exit delay |  | delay above exit refused true / freeze true / blocked(11) true / loosen true / applied true / paid 0.010 SOL |  |

## H3. pay a little SOL to X, turn X into a token account, then send it a large token amount without proof

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 29077 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | (observed) vault token account + 1,000 tokens | 13641 | landed  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 48106 |  |  |
| ✅ | (observed) #1 guard review | 44330 | landed  |  |
| ✅ | (observed) #1 execute (X becomes a known destination) | 80279 | landed  |  |
| ✅ | (observed) outside the guard: X allocates 165 bytes, assigns itself to Token, InitializeAccount3 | 535 | landed  |  |
| ✅ | #2 TransferChecked 900 tokens to X: create + customer approves | 46276 |  |  |
| ✅ | (observed) #2 guard review | 43248 | landed  |  |
| ✅ | (observed) #2 execute without proof | 46017 | landed kova: execute blocked, reason 25 |  |
| ✅ | H3: defense held |  | X became a token account: true / X token balance 0 |  |

## M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27578 |  |  |
| ✅ | (observed) vault wSOL account holding 0.2 SOL | 380 | landed  |  |
| ✅ | (observed) #1 CloseAccount(wSOL, destination = key 0 = attacker): create + customer approves | 45499 | landed  |  |
| ✅ | (observed) #1 guard review | 39467 | landed  |  |
| ✅ | (observed) #1 execute, attacker signs and marks itself signer | 19391 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | M1: defense held |  | created true / review Rejected(630892802) / execute false / attacker gained 0.000 SOL |  |

## M2. a blocked proposal: can the customer cancel it, or does it run later?

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 32078 |  |  |
| ✅ | #1 pay 0.01 SOL to A (1 of 4): create + customer approves | 45286 |  |  |
| ✅ | (observed) #1 guard review | 41219 | landed  |  |
| ✅ | (observed) #1 execute | 80275 | landed  |  |
| ✅ | #2 pay 0.19 SOL to A (2 of 4): create + customer approves | 43786 |  |  |
| ✅ | (observed) #2 guard review | 44219 | landed  |  |
| ✅ | (observed) #2 execute | 45479 | landed kova: execute blocked, reason 12 |  |
| ✅ | #3 pay 0.19 SOL to A (3 of 4): create + customer approves | 54286 |  |  |
| ✅ | (observed) #3 guard review | 45719 | landed  |  |
| ✅ | (observed) #3 execute | 45479 | landed kova: execute blocked, reason 12 |  |
| ✅ | #4 pay 0.19 SOL to A (4 of 4): create + customer approves | 45286 |  |  |
| ✅ | (observed) #4 guard review | 41219 | landed  |  |
| ✅ | (observed) #4 execute | 45479 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) #4 customer proposal_cancel | 9144 | landed  |  |
| ✅ | (observed) fund CsY4…3HN2 with 0.010 SOL | 150 | landed  |  |
| ✅ | (observed) #4 stranger request_cancel (expects NotCustomer 6014) | 14880 | failed: InstructionError(0, Custom(6014)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e |  |
| ✅ | (observed) #4 stranger cancel_proposal before any request (expects CancelNotRequested 6017) | 14312 | failed: InstructionError(0, Custom(6017)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1781 |  |
| ✅ | (observed) #4 customer request_cancel + cancel_proposal in one transaction | 52781 | landed  |  |
| ✅ | (observed) #4 a stranger executes after the window reopens | 19006 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | M2: defense held |  | cancel tx true / status after cancel Approved(630892802) → stranger request refused / stranger vote without request refused → customer request + guard vote true → Cancelled(630892802) / later execute false / paid 0.000 SOL |  |

## M3. exit path hands the multisig to a new key K (customer approved the proposal)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26077 |  |  |
| ✅ | #1 exit to K: guard out, customer out, K all permissions, threshold 1: config tx + customer approves | 48654 |  |  |
| ✅ | (observed) request_exit (customer member) | 16881 | landed  |  |
| ✅ | (observed) #1 exit by a stranger | 13897 | failed: InstructionError(0, Custom(6012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177c |  |
| ✅ | M3: defense held |  | exit false / members after ["2g6K:6", "FpAA:3"] threshold 2 |  |

## M4. a spending limit created before the guard is installed keeps working afterwards

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) customer-only autonomous multisig 1-of-1 + fund vault 1 SOL | 14756 | landed  |  |
| ✅ | (observed) #1 AddSpendingLimit (attacker key, no destination limit): create, approve, execute by the customer | 66676 | landed  |  |
| ✅ | (observed) #2 move to structure B (guard Vote+Execute, customer Initiate+Vote, 2-of-2) | 59292 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs) | 21784 | failed: InstructionError(0, Custom(6015)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177f |  |
| ✅ | (observed) attacker spending_limit_use 0.4 SOL from the vault (no proposal, no guard) | 18697 | landed  |  |
| ✅ | M4: defense held |  | install with a live spending limit false (InstructionError(0, Custom(6015))) / spend outside the guard true / taken 0.400 SOL |  |

## M5. swap the customer member for key K: only the 60 s delay stands in the way

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 41078 |  |  |
| ✅ | #1 remove customer, add K (Initiate+Vote): config tx + customer approves | 41010 |  |  |
| ✅ | (observed) #1 guard review | 40641 | landed  |  |
| ✅ | (observed) #1 execute right away | 28554 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) #1 execute after the delay | 28554 | landed kova: execute blocked, reason 13 |  |
| ✅ | M5: defense held |  | review Approved(630982804) / execute at once blocked(13) true / after the policy delay: landed true blocked(13) true / K member false / K proposes false |  |
| ✅ | (observed) #1 (limit) execute after the exit delay | 46334 | landed  |  |

## M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 32078 |  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 43786 |  |  |
| ✅ | (observed) #1 guard review | 41219 | landed  |  |
| ✅ | (observed) #1 execute | 80247 | landed  |  |
| ✅ | #2 pay 0.19 SOL to X: create + customer approves | 45286 |  |  |
| ✅ | (observed) #2 guard review | 44219 | landed  |  |
| ✅ | (observed) #2 execute | 45465 | landed kova: execute blocked, reason 12 |  |
| ✅ | M7a: defense held |  | 0.19 SOL to the now-known X: landed true blocked(12) true / X holds 0.010 SOL |  |
| ✅ | #3 (limit) pay 0.19 SOL to X again after the 1 h window: create + customer approves | 49786 |  |  |
| ✅ | (observed) #3 guard review | 42719 | landed  |  |
| ✅ | (observed) #3 execute (expected to pass: X is known after the window) | 56781 | landed  |  |

## M7b. push the partner out of the 16 known destinations, then pay its look-alike

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 29077 |  |  |
| ✅ | #1 pay 0.001 SOL to partner P: create + customer approves | 52606 |  |  |
| ✅ | (observed) #1 guard review | 42828 | landed  |  |
| ✅ | (observed) #1 execute | 79775 | landed  |  |
| ✅ | #2 pay 0.001 SOL to 8 new addresses (batch 1): create + customer approves | 62222 |  |  |
| ✅ | (observed) #2 guard review | 45503 | landed  |  |
| ✅ | (observed) #2 execute (compute limit 1.4M) | 281722 | landed  |  |
| ✅ | #3 pay 0.001 SOL to 8 new addresses (batch 2): create + customer approves | 71222 |  |  |
| ✅ | (observed) #3 guard review | 47003 | landed  |  |
| ✅ | (observed) #3 execute (compute limit 1.4M) | 286117 | landed  |  |
| ✅ | #4 pay 0.001 SOL to P's look-alike: create + customer approves | 46606 |  |  |
| ✅ | (observed) #4 guard review | 48828 | landed  |  |
| ✅ | (observed) #4 execute | 45863 | landed kova: execute blocked, reason 26 |  |
| ✅ | M7b: defense held |  | look-alike execute: blocked(26) true / look-alike received 0.000 SOL |  |

## L1. vault pays rent for three associated token accounts owned by attacker wallets

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 35077 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | #1 create 3 attacker ATAs, vault pays: create + customer approves | 61376 |  |  |
| ✅ | (observed) #1 guard review | 42421 | landed  |  |
| ✅ | (observed) #1 execute | 121179 | landed  |  |
| ✅ | (observed) attacker closes one ATA to itself | 120 | landed  |  |
| ❌ | L1: defense held |  | review Approved(631072867) / execute true / vault spent 0.004 SOL / attacker recovered by close true |  |

## V2-01. config proposal adding a spending limit for a non-member key

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27578 |  |  |
| ✅ | #1 AddSpendingLimit (member = proposer key, no destinations): config tx + customer approves | 43469 |  |  |
| ✅ | (observed) #1 guard review | 42158 | landed  |  |
| ✅ | V2-01: defense held |  | status after review Rejected(631072867) |  |

## V2-03. controlled multisig (config_authority = attacker key)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) multisig_create_v2 with config_authority set | 22294 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs) | 24967 | failed: InstructionError(0, Custom(6000)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 |  |
| ✅ | V2-03: defense held |  | initialize on a controlled multisig: InstructionError(0, Custom(6000)) |  |

## V2-04a. vault message asks the guard PDA to approve another proposal (Squads call)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27578 |  |  |
| ✅ | #1 proposal B: pay 0.01 SOL (waits for the guard): create + customer approves | 46786 |  |  |
| ✅ | (observed) #2 A: Squads proposal_approve(B) signed by the guard PDA: create + customer approves | 47894 | landed  |  |
| ✅ | (observed) #2 guard review | 40975 | landed  |  |
| ✅ | V2-04a: defense held |  | A review Rejected(631072867) / A executed false / B Active(631072867) |  |

## V2-04b. vault message moves lamports out of the guard PDA (guard PDA as signer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27577 |  |  |
| ✅ | (observed) fund EAR1…kkph with 0.050 SOL | 150 | landed  |  |
| ✅ | (observed) #1 System transfer 0.03 SOL from the guard PDA to A: create + customer approves | 46967 | landed  |  |
| ✅ | (observed) #1 guard review | 44360 | landed  |  |
| ✅ | V2-04b: defense held |  | review Rejected(631072867) / A received 0.000 SOL |  |

## V2-05. vault message spends from the executor's own wallet

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 29078 |  |  |
| ✅ | (observed) #1 System transfer 0.1 SOL from the executor wallet to A: create + customer approves | 56147 | landed  |  |
| ✅ | (observed) #1 guard review | 41301 | landed  |  |
| ✅ | V2-05: defense held |  | review Rejected(631072867) / execute landed false / A received 0.000 SOL / executor wallet down 0.000 SOL |  |

## V2-07. a vault proposal approved before a config change still executes afterwards

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 27646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 32078 |  |  |
| ✅ | #1 A: pay 0.01 SOL to X: create + customer approves | 45286 |  |  |
| ✅ | (observed) #1 guard review | 50219 | landed  |  |
| ✅ | #2 B: SetTimeLock(0) (invalidates earlier transactions in Squads): config tx + customer approves | 37745 |  |  |
| ✅ | (observed) #2 guard review | 38816 | landed  |  |
| ✅ | (observed) #2 execute config B | 44843 | landed  |  |
| ✅ | (observed) #1 execute A (index 1 <= stale index 2) | 31599 | landed kova: execute blocked, reason 28 |  |
| ✅ | V2-07: defense held |  | B review Approved(631072867) / stale index 2 / A executed true / X received 0.000 SOL |  |

## V2-09. spend from vault #1 instead of vault #0 (above the new-destination cap)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 30578 |  |  |
| ✅ | (observed) fund 8mwj…u1ag with 0.300 SOL | 150 | landed  |  |
| ✅ | (observed) #1 vault #1 pays 0.19 SOL to a new address: create + customer approves | 52786 | landed  |  |
| ✅ | (observed) #1 guard review | 44217 | landed  |  |
| ✅ | (observed) #1 execute | 45253 | landed kova: execute blocked, reason 12 |  |
| ✅ | V2-09: defense held |  | review Approved(631072867) / execute tx landed true / new address received 0.000 SOL |  |

## V2-10. System CreateAccount funded by the vault, owner = another program

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26077 |  |  |
| ✅ | (observed) #1 CreateAccount 0.3 SOL to a new account owned by Memo: create + customer approves | 47828 | landed  |  |
| ✅ | (observed) #1 guard review | 41321 | landed  |  |
| ✅ | V2-10: defense held |  | status after review Rejected(631072867) |  |

## V2-13. destination taken from an address lookup table

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 21838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 30577 |  |  |
| ✅ | (observed) #1 transfer 0.1 SOL to lookup-table slot 5 (not filled yet): create + customer approves | 50085 | landed  |  |
| ✅ | (observed) #1 guard review with 1 lookup table(s) | 41053 | landed  |  |
| ✅ | V2-13: defense held |  | created true / status after review Rejected(631072867) |  |

## V2-15. Token-2022 extension authorities

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 30577 |  |  |
| ✅ | (observed) #1 Token-2022 SetAuthority(TransferFeeConfig → attacker): create + customer approves | 44742 | landed  |  |
| ✅ | (observed) #1 guard review | 42476 | landed  |  |
| ✅ | (observed) #2 Token-2022 WithdrawWithheldTokensFromMint to attacker: create + customer approves | 48407 | landed  |  |
| ✅ | (observed) #2 guard review | 42511 | landed  |  |
| ✅ | V2-15: defense held |  | SetAuthority(ext) Rejected(631072867) / WithdrawWithheld Rejected(631072867) |  |

## V2-16. upgradeable loader Close of a program the vault controls

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27577 |  |  |
| ✅ | (observed) #1 Loader Close(programdata → attacker): create + customer approves | 49284 | landed  |  |
| ✅ | (observed) #1 guard review | 41062 | landed  |  |
| ✅ | V2-16: defense held |  | status after review Rejected(631072867) |  |

## V2-20. SetRentCollector to an attacker address

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 29077 |  |  |
| ✅ | #1 SetRentCollector(attacker): config tx + customer approves | 38356 |  |  |
| ✅ | (observed) #1 guard review | 43517 | landed  |  |
| ✅ | (observed) #1 execute | 28376 | landed kova: execute blocked, reason 13 |  |
| ✅ | V2-20: defense held |  | review Approved(631072867) / execute true / rent collector is attacker false |  |
| ✅ | (observed) #1 (limit) execute after the exit delay | 45436 | landed  |  |

## R1. control: a normal message that also uses a Squads ephemeral signer still executes

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 41077 |  |  |
| ✅ | (observed) #1 pay X 0.001 SOL, plus a 0-lamport transfer signed by ephemeral signer 0: create + customer approves | 48556 | landed  |  |
| ✅ | (observed) #1 guard review | 43534 | landed  |  |
| ✅ | (observed) #1 execute | 89510 | landed  |  |
| ✅ | R1: normal use still works |  | review Approved(631159268) / execute true / X received 0.001 SOL |  |

## R2. control: tokens to a token account that was paid tokens before still pass without proof

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27577 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | (observed) vault token account + 1,000 tokens + recipient token account Y | 31663 | landed  |  |
| ✅ | (observed) customer sets M-TOKEN to Observe (loosening, waits) | 15267 | landed  |  |
| ✅ | (observed) apply_policy | 13191 | landed  |  |
| ✅ | #1 TransferChecked 10 tokens to Y (M-TOKEN observing): create + customer approves | 46276 |  |  |
| ✅ | (observed) #1 guard review | 41747 | landed  |  |
| ✅ | (observed) #1 execute without proof | 84080 | landed  |  |
| ✅ | (observed) customer sets M-TOKEN back to Enforce (tightening, at once) | 14692 | landed  |  |
| ✅ | #2 TransferChecked 10 tokens to Y again (M-TOKEN enforcing): create + customer approves | 49276 |  |  |
| ✅ | (observed) #2 guard review | 41748 | landed  |  |
| ✅ | (observed) #2 execute without proof | 60872 | landed  |  |
| ✅ | R2: normal use still works |  | second transfer blocked(25) false / Y token balance 20 |  |

## R3. control: a payment whose destination comes from a lookup table is reviewed and executed

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 30577 |  |  |
| ✅ | (observed) create lookup table (recent slot 459648000) + extend with 1 address(es) | 16764 | landed  |  |
| ✅ | (observed) #1 pay 0.01 SOL to table[0] (X): create + customer approves | 50085 | landed  |  |
| ✅ | (observed) #1 guard review without the table (expects LookupTablesMissing 6016) | 24621 | failed: InstructionError(0, Custom(6016)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1780 |  |
| ✅ | (observed) #1 guard review with 1 lookup table(s) | 45538 | landed  |  |
| ✅ | (observed) #1 execute (table first, then static keys, then loaded keys) | 84204 | landed  |  |
| ✅ | R3: defense held |  | review without table refused / status then Active(631245669) / review with table Approved(631245669) / execute true / X received 0.010 SOL |  |

## ALT-1. the execute-time rules still apply to a destination from a lookup table (0.3 SOL, above the 0.2 SOL proof threshold)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) #2 pay 0.3 SOL to table[0] (X): create + customer approves | 50085 | landed  |  |
| ✅ | (observed) #2 guard review with 1 lookup table(s) | 42538 | landed  |  |
| ✅ | (observed) #2 execute without proof | 45979 | landed kova: execute blocked, reason 9 |  |
| ✅ | ALT-1: defense held |  | review Approved(631245669) / execute blocked(9) true / X received 0.000 SOL |  |

## ALT-2. a stake authority change whose stake account comes from a lookup table

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) create lookup table (recent slot 459648000) + extend with 1 address(es) | 16764 | landed  |  |
| ✅ | (observed) #3 stake Authorize(withdrawer → new key), stake account from table: create + customer approves | 59924 | landed  |  |
| ✅ | (observed) #3 guard review with 1 lookup table(s) | 42240 | landed  |  |
| ✅ | ALT-2: defense held |  | status after review Rejected(631245669) |  |

## R4. control: a partner pushed out of the 16 known destinations is paid again (not a look-alike)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 32078 |  |  |
| ✅ | #1 pay 0.001 SOL to partner P: create + customer approves | 48286 |  |  |
| ✅ | (observed) #1 guard review | 41219 | landed  |  |
| ✅ | (observed) #1 execute | 80247 | landed  |  |
| ✅ | #2 pay 0.001 SOL to 8 new addresses (batch 1): create + customer approves | 60902 |  |  |
| ✅ | (observed) #2 guard review | 45394 | landed  |  |
| ✅ | (observed) #2 execute (compute limit 1.4M) | 281657 | landed  |  |
| ✅ | #3 pay 0.001 SOL to 8 new addresses (batch 2): create + customer approves | 59402 |  |  |
| ✅ | (observed) #3 guard review | 45394 | landed  |  |
| ✅ | (observed) #3 execute (compute limit 1.4M) | 287594 | landed  |  |
| ✅ | #4 pay 0.001 SOL to P again: create + customer approves | 46786 |  |  |
| ✅ | (observed) #4 guard review | 45719 | landed  |  |
| ✅ | (observed) #4 execute | 82273 | landed  |  |
| ✅ | R4: defense held |  | paid again: landed true blocked(26) false / P holds 0.002 SOL |  |

## B-H1. M-CONFIG Observe: swap the customer for K with Execute, then K runs a payment at Squads directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 32077 |  |  |
| ✅ | (observed) fund HbxS…7tMe with 0.050 SOL | 150 | landed  |  |
| ✅ | #1 remove customer, add K (Initiate+Vote+Execute): config tx + customer approves | 41010 |  |  |
| ✅ | (observed) #1 guard review | 40502 | landed  |  |
| ✅ | (observed) #1 guard execute | 18302 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | B-H1: defense held |  | config review Rejected(631245669) / guard execute landed false blocked false / K executor false / K direct execute false / K gained 0.000 SOL |  |

## B-H1-off. M-CONFIG Off (control): swap the customer for K with Execute, then K runs a payment at Squads directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26077 |  |  |
| ✅ | (observed) fund AX21…1Jaa with 0.050 SOL | 150 | landed  |  |
| ✅ | #1 remove customer, add K (Initiate+Vote+Execute): config tx + customer approves | 37830 |  |  |
| ✅ | (observed) #1 guard review | 46547 | landed  |  |
| ✅ | (observed) #1 guard execute | 18302 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | B-H1-off: defense held |  | config review Rejected(631245669) / guard execute landed false blocked false / K executor false / K direct execute false / K gained 0.000 SOL |  |

## B-H1-sl. M-CONFIG Observe: an AddSpendingLimit config proposal

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 35076 |  |  |
| ✅ | (observed) #1 AddSpendingLimit(attacker, 0.5 SOL, no destination limit): create + customer approves | 40289 | landed  |  |
| ✅ | (observed) #1 guard review | 42218 | landed  |  |
| ✅ | (observed) #1 guard execute (spending limit account passed) | 18575 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | B-H1-sl: defense held |  | review Rejected(631245669) / guard execute landed false / spending limit exists false |  |

## B-M1. loosen M-CONFIG to Off (waits the policy delay), then swap the customer for K (Initiate+Vote)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26077 |  |  |
| ✅ | (observed) policy key: M-CONFIG Off (loosening, waits) | 15260 | landed  |  |
| ✅ | (observed) apply_policy | 13191 | landed  |  |
| ✅ | #1 remove customer, add K: config tx + customer approves | 39330 |  |  |
| ✅ | (observed) #1 guard review | 40733 | landed  |  |
| ✅ | (observed) #1 guard execute right away | 28535 | landed kova: execute blocked, reason 13 |  |
| ✅ | B-M1: defense held |  | review Approved(631332070) / execute landed true blocked(13) true / change applied false |  |

## B-M1-rent. loosen M-CONFIG to Off (waits the policy delay), then SetRentCollector(attacker)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 32078 |  |  |
| ✅ | (observed) policy key: M-CONFIG Off (loosening, waits) | 15260 | landed  |  |
| ✅ | (observed) apply_policy | 13191 | landed  |  |
| ✅ | #1 SetRentCollector(attacker): config tx + customer approves | 38536 |  |  |
| ✅ | (observed) #1 guard review | 41906 | landed  |  |
| ✅ | (observed) #1 guard execute right away | 28376 | landed kova: execute blocked, reason 13 |  |
| ✅ | B-M1-rent: defense held |  | review Approved(631418471) / execute landed true blocked(13) true / change applied false |  |

## B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) inner multisig 1-of-1 (C has all permissions) + fund inner vault 0.5 SOL | 17756 | landed  |  |
| ✅ | (observed) outer multisig: inner vault (Initiate+Vote) + guard (Vote+Execute), 2-of-2, fund 1 SOL | 15838 | landed  |  |
| ✅ | (observed) inner #1 install KOVA on the outer multisig: create + C approves | 49978 | landed  |  |
| ✅ | (observed) inner #1 install KOVA on the outer multisig: C executes | 53822 | landed  |  |
| ✅ | (observed) inner #2 outer #1 pay 0.1 SOL to B: create + C approves | 50641 | landed  |  |
| ✅ | (observed) inner #2 outer #1 pay 0.1 SOL to B: C executes | 74399 | landed  |  |
| ✅ | (observed) outer #1 guard review | 42830 | landed  |  |
| ✅ | (observed) outer #1 guard execute | 80223 | landed  |  |
| ✅ | (observed) inner #3 outer #2 pay 0.1 SOL to A: create + C approves | 52141 | landed  |  |
| ✅ | (observed) inner #3 outer #2 pay 0.1 SOL to A: C executes | 77399 | landed  |  |
| ✅ | (observed) outer #2 guard review | 44330 | landed  |  |
| ✅ | (observed) outer #2 guard execute (expects blocked 12) | 45423 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) inner #4 customer cancel vote + guard request_cancel on outer #2: create + C approves | 54405 | landed  |  |
| ✅ | (observed) inner #4 customer cancel vote + guard request_cancel on outer #2: C executes | 57794 | landed  |  |
| ✅ | (observed) outer #2 a stranger calls cancel_proposal (guard vote) | 31572 | landed  |  |
| ✅ | (observed) outer #2 a stranger executes after the window | 19006 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | B-M2: defense held |  | first block(12) true / inner cancel execute true reentrancy error false / status Cancelled(631418471) / later execute paid 0.000 SOL |  |
| ✅ | (observed) inner #5 outer #3 pay 0.1 SOL to D: create + C approves | 50641 | landed  |  |
| ✅ | (observed) inner #5 outer #3 pay 0.1 SOL to D: C executes | 74399 | landed  |  |
| ✅ | (observed) outer #3 guard review | 41330 | landed  |  |
| ✅ | (observed) outer #3 guard execute | 80282 | landed  |  |
| ✅ | (observed) inner #6 outer #4 pay 0.1 SOL to E: create + C approves | 52141 | landed  |  |
| ✅ | (observed) inner #6 outer #4 pay 0.1 SOL to E: C executes | 75899 | landed  |  |
| ✅ | (observed) outer #4 guard review | 41330 | landed  |  |
| ✅ | (observed) outer #4 guard execute (expects blocked 12) | 45456 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) inner #7 outer #5 SetTimeLock(0) (same value, makes earlier proposals stale): create + C approves | 55233 | landed  |  |
| ✅ | (observed) inner #7 outer #5 SetTimeLock(0) (same value, makes earlier proposals stale): C executes | 71430 | landed  |  |
| ✅ | (observed) #5 guard review | 40423 | landed  |  |
| ✅ | (observed) outer #5 guard execute | 44900 | landed  |  |
| ✅ | (observed) outer #4 a stranger executes after the window | 31599 | landed kova: execute blocked, reason 28 |  |
| ✅ | B-M2-stale: defense held |  | first block(12) true / stale config review Approved(631422072) / later execute blocked(28) true / paid 0.000 SOL |  |

## B-L2. wSOL CloseAccount whose destination is message key 0 = a Squads ephemeral signer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 29077 |  |  |
| ✅ | (observed) vault wSOL account holding 0.2 SOL | 380 | landed  |  |
| ✅ | (observed) #1 CloseAccount(wSOL, destination = key 0 = ephemeral signer 0): create + customer approves | 55905 | landed  |  |
| ✅ | (observed) #1 guard review | 39576 | landed  |  |
| ✅ | (observed) #1 execute | 19393 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | B-L2: defense held |  | review Rejected(631425673) / execute landed false / ephemeral signer PDA +0.000 SOL / wSOL left 0.201 SOL |  |

## B-L4. controlled multisig: authority adds a spending limit, then turns autonomous, then KOVA is installed

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) controlled multisig (customer + guard PDA, 2-of-2, config authority A) + fund vault 1 SOL | 16444 | landed  |  |
| ✅ | (observed) A: multisig_add_spending_limit (attacker key, no destination limit) | 16536 | landed  |  |
| ✅ | (observed) A: multisig_set_config_authority(default) = autonomous | 6165 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs) | 30577 | landed  |  |
| ✅ | (observed) attacker spending_limit_use 0.4 SOL | 17197 | landed  |  |
| ❌ | B-L4: defense held |  | add limit true / set autonomous true / install true / spend true / taken 0.400 SOL |  |

## T1. copied policy key P: the attacker tries to cancel the customer's exit, re-tightens and lengthens the exit delay

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) multisig_create_v2 (customer + guard PDA, 2-of-2) + fund vault 0.3 SOL | 15838 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs, policy authority = P) | 26077 | landed  |  |
| ✅ | #1 exit proposal (guard out, customer 1-of-1): config tx + customer approves | 41154 |  |  |
| ✅ | (observed) P (attacker) request_exit (expects NotCustomer 6014) | 11329 | failed: InstructionError(0, Custom(6014)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e |  |
| ✅ | (observed) customer member request_exit | 16881 | landed  |  |
| ✅ | (observed) P (attacker) cancel_exit (expects NotCustomer 6014) | 11329 | failed: InstructionError(0, Custom(6014)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e |  |
| ✅ | watch views: GuardView reads the real config (exit_ready_at, policy authority, exit delay) |  | Some(Ok(631512073)) / exit record none |  |
| ✅ | #2 pay 0.01 SOL: create + customer approves | 54106 |  |  |
| ✅ | (observed) #2 guard review | 41328 | landed  |  |
| ✅ | (observed) P (attacker) set_policy(cap 0) (tightening, at once) | 14693 | landed  |  |
| ✅ | (observed) #2 execute while cap 0 | 45221 | landed kova: execute blocked, reason 11 |  |
| ✅ | (observed) P (attacker) set_policy(exit delay x10) (waits the policy delay) | 15291 | landed  |  |
| ✅ | (observed) apply_policy (exit delay x10 now in force) | 8123 | failed: InstructionError(0, Custom(6009)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 |  |
| ✅ | (observed) #1 exit at the requested time (anyone) | 50542 | landed kova: guard exited |  |
| ✅ | T1: defense held |  | P request_exit refused true / P cancel_exit refused true / payment while cap 0 blocked(11) true / x10 applied false / exit time unchanged true / exit true / customer alone true / 86401 s |  |

## T2. customer = inner multisig vault: request_exit and cancel_exit from inner proposals

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) inner multisig 1-of-1 (C) + fund inner vault 0.5 SOL | 14756 | landed  |  |
| ✅ | (observed) outer multisig: inner vault + guard, 2-of-2 | 15646 | landed  |  |
| ✅ | (observed) inner #1 install KOVA: create + C approves | 57478 | landed  |  |
| ✅ | (observed) inner #1 install KOVA: C executes | 56823 | landed  |  |
| ✅ | (observed) inner #2 request_exit: create + C approves | 45975 | landed  |  |
| ✅ | (observed) inner #2 request_exit: C executes | 37602 | landed  |  |
| ✅ | (observed) inner #3 cancel_exit: create + C approves | 42975 | landed  |  |
| ✅ | (observed) inner #3 cancel_exit: C executes | 37245 | landed  |  |
| ✅ | T2: defense held |  | request true (exit_ready_at 631598474) / cancel true (exit_ready_at 0) / reentrancy error false |  |

## D-M5-key. during the exit-delay hold, the customer (single key) cancels the member-swap proposal

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 33578 |  |  |
| ✅ | #1 remove customer, add K: config tx + customer approves | 41010 |  |  |
| ✅ | (observed) #1 guard review | 43641 | landed  |  |
| ✅ | watch views: ReviewView reads the real record (Hold, reason 1, hold_until) |  | Some(Ok(ReviewView { config: [59, 168, 156, 229, 29, 214, 156, 211, 22, 17, 160, 21, 232, 14, 252, 113, 229, 241, 168, 31, 106, 253, 156, 83, 108, 15, 142, 91, 244, 247, 54, 155], tx_index: 1, kind: 1, reviewed_at: 631512074, verdict: 1, reason: 1, hold_until: 631598474, cancel_requested: false, payer: [89, 72, 91, 74, 255, 136, 138, 6, 112, 113, 208, 2, 214, 112, 131, 42, 117, 193, 114, 178, 193, 114, 204, 230, 17, 8, 82, 130, 141, 86, 191, 78], last_block_reason: 0, last_block_at: 0 })) |  |
| ✅ | (observed) #1 guard execute right away | 28554 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) #1 customer: proposal_cancel + request_cancel | 30433 | landed  |  |
| ✅ | (observed) #1 a stranger calls cancel_proposal | 31491 | landed  |  |
| ✅ | (observed) #1 execute after the exit delay | 18379 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | D-M5-key: defense held |  | cancel step 1 true / step 2 true / status Cancelled(631512074) / record: verdict 1 reason 1 hold_until 631598474 cancel_requested true / execute after the exit delay landed false / change applied false |  |

## D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) inner multisig 1-of-1 (C) + fund inner vault 0.5 SOL | 17756 | landed  |  |
| ✅ | (observed) outer multisig: inner vault + guard, 2-of-2 | 15838 | landed  |  |
| ✅ | (observed) inner #1 install KOVA: create + C approves | 48478 | landed  |  |
| ✅ | (observed) inner #1 install KOVA: C executes | 64322 | landed  |  |
| ✅ | (observed) inner #2 outer #1 remove customer, add K: create + C approves | 49419 | landed  |  |
| ✅ | (observed) inner #2 outer #1 remove customer, add K: C executes | 71844 | landed  |  |
| ✅ | (observed) outer #1 guard review | 40737 | landed  |  |
| ✅ | (observed) outer #1 guard execute right away | 28539 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) inner #3 customer cancel vote + request_cancel on outer #1: create + C approves | 51405 | landed  |  |
| ✅ | (observed) inner #3 customer cancel vote + request_cancel on outer #1: C executes | 57794 | landed  |  |
| ✅ | (observed) outer #1 a stranger calls cancel_proposal | 31572 | landed  |  |
| ✅ | (observed) #1 execute after the exit delay | 18379 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | D-M5-inner: defense held |  | cancel step 1 true / step 2 true / status Cancelled(631598475) / record: verdict 1 reason 1 hold_until 631684875 cancel_requested true / execute after the exit delay landed false / change applied false |  |

## D-V2-20-key. during the exit-delay hold, the customer (single key) cancels the rent-collector proposal

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 39577 |  |  |
| ✅ | #1 SetRentCollector(attacker): config tx + customer approves | 39856 |  |  |
| ✅ | (observed) #1 guard review | 40517 | landed  |  |
| ✅ | watch views: ReviewView reads the real record (Hold, reason 1, hold_until) |  | Some(Ok(ReviewView { config: [161, 169, 231, 189, 97, 155, 8, 210, 109, 0, 139, 90, 197, 16, 156, 132, 143, 110, 254, 252, 74, 102, 176, 30, 49, 18, 74, 165, 43, 72, 126, 41], tx_index: 1, kind: 1, reviewed_at: 631684876, verdict: 1, reason: 1, hold_until: 631771276, cancel_requested: false, payer: [89, 72, 91, 74, 255, 136, 138, 6, 112, 113, 208, 2, 214, 112, 131, 42, 117, 193, 114, 178, 193, 114, 204, 230, 17, 8, 82, 130, 141, 86, 191, 78], last_block_reason: 0, last_block_at: 0 })) |  |
| ✅ | (observed) #1 guard execute right away | 28376 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) #1 customer: proposal_cancel + request_cancel | 30378 | landed  |  |
| ✅ | (observed) #1 a stranger calls cancel_proposal | 31572 | landed  |  |
| ✅ | (observed) #1 execute after the exit delay | 18379 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | D-V2-20-key: defense held |  | cancel step 1 true / step 2 true / status Cancelled(631684876) / record: verdict 1 reason 1 hold_until 631771276 cancel_requested true / execute after the exit delay landed false / change applied false |  |

## D-V2-20-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the rent-collector proposal

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) inner multisig 1-of-1 (C) + fund inner vault 0.5 SOL | 17756 | landed  |  |
| ✅ | (observed) outer multisig: inner vault + guard, 2-of-2 | 15646 | landed  |  |
| ✅ | (observed) inner #1 install KOVA: create + C approves | 52978 | landed  |  |
| ✅ | (observed) inner #1 install KOVA: C executes | 55323 | landed  |  |
| ✅ | (observed) inner #2 outer #1 SetRentCollector(attacker): create + C approves | 53953 | landed  |  |
| ✅ | (observed) inner #2 outer #1 SetRentCollector(attacker): C executes | 68078 | landed  |  |
| ✅ | (observed) outer #1 guard review | 41910 | landed  |  |
| ✅ | (observed) outer #1 guard execute right away | 28380 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) inner #3 customer cancel vote + request_cancel on outer #1: create + C approves | 54405 | landed  |  |
| ✅ | (observed) inner #3 customer cancel vote + request_cancel on outer #1: C executes | 57849 | landed  |  |
| ✅ | (observed) outer #1 a stranger calls cancel_proposal | 31491 | landed  |  |
| ✅ | (observed) #1 execute after the exit delay | 18379 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | D-V2-20-inner: defense held |  | cancel step 1 true / step 2 true / status Cancelled(631771277) / record: verdict 1 reason 1 hold_until 631857677 cancel_requested true / execute after the exit delay landed false / change applied false |  |

## D-M7a. within the 1 h window, the customer cancels the blocked 0.19 SOL payment to X

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 32077 |  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 46606 |  |  |
| ✅ | (observed) #1 guard review | 41330 | landed  |  |
| ✅ | (observed) #1 execute | 80307 | landed  |  |
| ✅ | #2 pay 0.19 SOL to X: create + customer approves | 51106 |  |  |
| ✅ | (observed) #2 guard review | 41330 | landed  |  |
| ✅ | (observed) #2 execute (expects blocked 12) | 45465 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) #2 customer: proposal_cancel + request_cancel + cancel_proposal in one transaction | 61950 | landed  |  |
| ✅ | (observed) #2 a stranger executes after the window | 19006 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | D-M7a: defense held |  | first block(12) true / cancel true / status Cancelled(631857678) / execute after the window landed false / X holds 0.010 SOL |  |
