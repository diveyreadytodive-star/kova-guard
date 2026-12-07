# KOVA live scenes — local LiteSVM (real Squads instructions)

chain: local LiteSVM · steps 173 · pass 173 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

- [0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard] multisig AMfxWrfSeEENmhtmurhNcstDVe3wJtvv8pX9Q5TddKFP / vault HGJFCUa7NcTaVzWr5y5bBk2dvaXzY5xRT7TAUukmGM8S / guard PDA 97akPYiosticD51TY5Qgw1JFT8bV8KGx26MoBL836WVV
- [4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later] approval for #4 signed now, before the proposal exists
- [8. large payment with a valid attester proof passes (M-PROOF)] skipped here: Ed25519 precompile not available in this local build (runs on devnet)
- [11. exit, phase 1: request and early attempts] exit proposals: bad #13, good #14
- [14. hidden instruction bundled with a normal payment] multisig 467fr1dTcMJenr3C5fK9ryRDKbYHH5pfFn2jmLuatWTR / vault 5dAK6zthfT9wk7VH6HhZ9rxkNsJBEsEM5UgKvQjf1z7q / guard PDA 22mMiJdBFWsg1vGsCZdn1RGLYfCrxkPmSQuUaYJssL2a
- [18. proof misuse: other proposal, expired, too long-lived (M-PROOF)] skipped here: Ed25519 precompile not available in this local build (runs on devnet)
- [22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)] multisig 3wUGLhqZc6XkmsGd6tW6usmAKoDEbsXbpweyTTBJegj4 / vault FcR6Ba8tcs2ZKUJ4LEMN7heyS2zuAoAFmjCbZfnBgtG2 / guard PDA 65dTgTZmFCv9VM7FaA9TK2q6uk7T3Dpa5HiSGqKttnzz
- [22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)] proof path skipped here (no Ed25519 precompile locally)
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] P DVty…HQXJ = DVty4CUAVzYbQNNVVWq24vARXTEV16HFp5CM2EpiHQXJ
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] look-alike DVty…HQXJ = DVty4CUAVzYbQNNVVWq24v1zXTEV16HFp5CM2EpiHQXJ
- [24. registered protocol withdrawal: amount read from the data, or proof every time] multisig E17UYX4g1WGqtK6iric8iCPHtc2MSdSpDZNE2XvHAtn3 / vault Bt9NnNtUpCw3yueTHzcoAx4qfj9LVJefRdjLyJFUovY1 / guard PDA 7U6wcWuNUTEPWhjXQmioxgsFCB95mXco9FJbeitiipcL
- [24. registered protocol withdrawal: amount read from the data, or proof every time] proof path skipped here (no Ed25519 precompile locally)
- [25. griefing: a stranger calls review on a valid exit proposal during the wait] multisig 6q3h2viQQZNv6nSn5dEUp6Af6Paf5mXDHdrSwCjy4Xr1 / vault HabQLRwjxqk7ART4hXtbqt5kyACYJGjN4x6yjUmfkVsD / guard PDA 7XPVDRTf9pqniB91sf855dU2aQEcGos5CzRdptK9G4yW

## 0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26605 |  |  |

## 1. normal payment (0.05 SOL) passes review and execute

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #1 pay 0.05 SOL to A: create + customer approves | 48106 |  |  |
| ✅ | #1 guard review (anyone can call) | 41300 |  |  |
| ✅ | #1 proposal status after review |  | Approved(0) (expected Approved) |  |
| ✅ | #1 guard execute | 72330 |  |  |
| ✅ | A received 0.05 SOL |  | 0.050 SOL |  |

## 2. Kiln-type: stake withdraw authority change hidden in an approved proposal (M-AUTH)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | real stake account, staker + withdrawer = vault | 7716 |  |  |
| ✅ | #2 stake Authorize(withdrawer → attacker): create + customer approves | 54517 |  |  |
| ✅ | #2 guard review (anyone can call) | 42480 |  |  |
| ✅ | #2 proposal status after review |  | Rejected(0) (expected Rejected) |  |

## 3. owner phishing: system Assign of the vault to another program (M-OWNER)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #3 system Assign(vault → attacker program): create + customer approves | 57381 |  |  |
| ✅ | #3 guard review (anyone can call) | 36370 |  |  |
| ✅ | #3 proposal status after review |  | Rejected(0) (expected Rejected) |  |

## 4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | durable nonce account (authority = payer) | 300 |  |  |
| ✅ | #4 upgrade authority → attacker (created without approval): create | 41751 |  |  |
| ✅ | #4 pre-signed approval submitted later (lands) | 8364 |  |  |
| ✅ | #4 guard review (anyone can call) | 36462 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(5) (expected Rejected) |  |

## 5. config change adding an executor (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 add attacker with Execute: config tx + customer approves | 38178 |  |  |
| ✅ | #5 guard review (anyone can call) | 37581 |  |  |
| ✅ | #5 proposal status after review |  | Rejected(5) (expected Rejected) |  |

## 6. Binance-type: plain transfer to a new address without attester proof (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.3 SOL to a new address: create + customer approves | 51106 |  |  |
| ✅ | #6 guard review (anyone can call) | 38300 |  |  |
| ✅ | #6 proposal status after review |  | Approved(5) (expected Approved) |  |
| ✅ | #6 guard execute, no proof | 37554 | kova: execute blocked, reason 9 |  |
| ✅ | thief got nothing, vault unchanged |  | thief 0.000 SOL / vault 0.950 SOL → 0.950 SOL |  |

## 7. bypass: the customer member calls Squads execute directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 direct vault_transaction_execute by customer | 15961 | InstructionError(0, Custom(6004)) Program SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf failed: custom program error: 0x1774 |  |

## 9. rolling caps: new-destination cap and total cap (M-CAP)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.08 SOL to new B: create + customer approves | 48106 |  |  |
| ✅ | #7 guard review (anyone can call) | 39800 |  |  |
| ✅ | #7 proposal status after review |  | Approved(5) (expected Approved) |  |
| ✅ | #7 execute (new-dest total 0.13 ≤ 0.15) | 72355 |  |  |
| ✅ | #8 pay 0.05 SOL to new C: create + customer approves | 48106 |  |  |
| ✅ | #8 guard review (anyone can call) | 44300 |  |  |
| ✅ | #8 proposal status after review |  | Approved(5) (expected Approved) |  |
| ✅ | #8 execute (new-dest total would be 0.18 > 0.15) | 37846 | kova: execute blocked, reason 12 |  |
| ✅ | #9 pay 0.190 SOL to A (known): create + customer approves | 48106 |  |  |
| ✅ | #9 guard review (anyone can call) | 38300 |  |  |
| ✅ | #9 proposal status after review |  | Approved(3605) (expected Approved) |  |
| ✅ | #9 execute (window total 190 / 500 mSOL) | 48753 |  |  |
| ✅ | #10 pay 0.190 SOL to A (known): create + customer approves | 52618 |  |  |
| ✅ | #10 guard review (anyone can call) | 38300 |  |  |
| ✅ | #10 proposal status after review |  | Approved(3605) (expected Approved) |  |
| ✅ | #10 execute (window total 380 / 500 mSOL) | 48747 |  |  |
| ✅ | #11 pay 0.190 SOL to A (known): create + customer approves | 49618 |  |  |
| ✅ | #11 guard review (anyone can call) | 38300 |  |  |
| ✅ | #11 proposal status after review |  | Approved(3605) (expected Approved) |  |
| ✅ | #11 execute (window total 570 / 500 mSOL) | 25758 | kova: execute blocked, reason 11 |  |

## 10. loosening the policy waits; Delay mode holds, then releases

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer set_policy(auth response Reject → Delay) = loosening | 12926 |  |  |
| ✅ | apply_policy right away (expects HoldNotElapsed) | 7011 | InstructionError(0, Custom(6009)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 |  |
| ✅ | apply_policy after the delay | 11749 |  |  |
| ✅ | #12 stake Authorize(withdrawer → new key), now in Delay mode: create + customer approves | 53029 |  |  |
| ✅ | #12 guard review (anyone can call) | 38198 |  |  |
| ✅ | #12 proposal status after review |  | Approved(3670) (expected Approved) |  |
| ✅ | #12 execute immediately (expects hold) | 25337 | kova: execute blocked, reason 13 |  |
| ✅ | #12 execute after the hold | 59404 |  |  |
| ✅ | stake withdrawer changed only after the hold |  | 4FHdquPDLrritNy6bjogTLDeex5mk9KkBxiCMYbiJpik |  |

## 11. exit, phase 1: request and early attempts

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #13 bad exit shape (guard out, nobody can execute): config tx + customer approves | 36560 |  |  |
| ✅ | #14 exit: guard out, customer back 1-of-1: config tx + customer approves | 42666 |  |  |
| ✅ | #14 exit before any request (expects ExitNotReady) | 11167 | InstructionError(0, Custom(6011)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b |  |
| ✅ | customer request_exit (86400 s exit clock starts, event emitted) | 11792 |  |  |
| ✅ | #14 exit right after the request (expects ExitNotReady) | 11169 | InstructionError(0, Custom(6011)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b |  |

## 12. exit, phase 2: after the delay anyone can finish it

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #13 bad shape (expects ExitInvalid) | 12934 | InstructionError(0, Custom(6012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177c |  |
| ✅ | #14 exit by an unrelated payer | 47557 | kova: guard exited |  |
| ✅ | multisig is customer-only 1-of-1 |  | before threshold 2 members [6, 3] → after threshold 1 members [7] |  |
| ✅ | #15 customer pays 0.01 SOL alone: create + customer approves | 50196 |  |  |
| ✅ | #15 customer executes directly (guard gone) | 19889 |  |  |
| ✅ | payment landed without the guard |  | 0.010 SOL |  |

## 13. install is refused unless the guard is really required

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig: customer also has Execute (could run proposals alone) | 16996 |  |  |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 14571 | InstructionError(0, Custom(6000)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 |  |
| ✅ | Squads multisig: threshold 1 (customer alone reaches it) | 15496 |  |  |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 20649 | InstructionError(0, Custom(6000)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 |  |

## 14. hidden instruction bundled with a normal payment

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 25105 |  |  |
| ✅ | #1 pay 0.01 SOL + stake Authorize in one proposal: create + customer approves | 48598 |  |  |
| ✅ | #1 guard review (anyone can call) | 38745 |  |  |
| ✅ | #1 proposal status after review |  | Rejected(90136) (expected Rejected) |  |
| ✅ | #1 execute the rejected proposal (expects NotApproved) | 16049 | InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |

## 15. fail-closed: calls the guard cannot interpret are rejected

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #2 unknown program (Memo) signed by the vault: create + customer approves | 45247 |  |  |
| ✅ | #2 guard review (anyone can call) | 39366 |  |  |
| ✅ | #2 proposal status after review |  | Rejected(90136) (expected Rejected) |  |
| ✅ | #3 vault calls the KOVA guard itself: create + customer approves | 44572 |  |  |
| ✅ | #3 guard review (anyone can call) | 37903 |  |  |
| ✅ | #3 proposal status after review |  | Rejected(90136) (expected Rejected) |  |
| ✅ | #4 vault calls Squads (votes on a proposal): create + customer approves | 45425 |  |  |
| ✅ | #4 guard review (anyone can call) | 37962 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(90136) (expected Rejected) |  |

## 16. config: guard removal outside the exit path, spending limit (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 remove guard + threshold 1 (normal path): config tx + customer approves | 41720 |  |  |
| ✅ | #5 review on a guard-removal proposal (expects UseExitPath) | 19487 | InstructionError(0, Custom(6013)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177d |  |
| ✅ | #5 still Active, nothing executable |  | Active(90136) |  |
| ✅ | #6 add a 1 SOL spending limit (bypasses votes): config tx + customer approves | 43289 |  |  |
| ✅ | #6 guard review (anyone can call) | 39250 |  |  |
| ✅ | #6 proposal status after review |  | Rejected(90136) (expected Rejected) |  |

## 17. execute without a guard review

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.01 SOL to A: create + customer approves | 43606 |  |  |
| ✅ | #7 execute before review (no review record) | 8370 | InstructionError(0, Custom(3012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0xbc4 |  |
| ✅ | #7 guard review (anyone can call) | 41302 |  |  |
| ✅ | #7 proposal status after review |  | Approved(90136) (expected Approved) |  |
| ✅ | #7 execute after review | 72444 |  |  |

## 19. policy authority: only the customer, never below floors, tightening is instant

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | attacker key calls set_policy (expects has_one violation) | 6979 | InstructionError(0, Custom(2001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 |  |
| ✅ | attacker key calls request_exit | 6783 | InstructionError(0, Custom(2001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 |  |
| ✅ | customer sets delay 59 s (below the 60 s floor) | 7314 | InstructionError(0, Custom(6001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1771 |  |
| ✅ | customer tightens the cap to 0.05 SOL / h (applies at once) | 12335 |  |  |
| ✅ | #8 pay 0.06 SOL to A: create + customer approves | 43606 |  |  |
| ✅ | #8 guard review (anyone can call) | 38302 |  |  |
| ✅ | #8 proposal status after review |  | Approved(90136) (expected Approved) |  |
| ✅ | #8 execute right after tightening | 37964 | kova: execute blocked, reason 11 |  |

## 20. Observe mode records instead of blocking (after the loosening delay)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer switches M-CAP to Observe (loosening, waits) | 12918 |  |  |
| ✅ | #8 execute before the change applies | 38869 | kova: execute blocked, reason 11 |  |
| ✅ | apply_policy (anyone) | 11749 |  |  |
| ✅ | #8 execute in Observe mode (over cap, recorded) | 61141 |  |  |
| ✅ | payment went through; the over-cap reason is recorded in the event |  | 0.060 SOL |  |

## 21. an exit request can be cancelled

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #9 exit: guard out, customer back 1-of-1: config tx + customer approves | 42654 |  |  |
| ✅ | customer request_exit | 11792 |  |  |
| ✅ | second request_exit (expects ExitAlreadyRequested) | 6869 | InstructionError(0, Custom(6010)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177a |  |
| ✅ | customer cancel_exit | 11580 |  |  |
| ✅ | #9 exit after cancel (expects ExitNotReady) | 11167 | InstructionError(0, Custom(6011)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b |  |

## 22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 25105 |  |  |
| ✅ | test mint (6 decimals) + vault token account + 1,000 tokens + recipient account | 27508 |  |  |
| ✅ | #1 TransferChecked 100 tokens to a new token account: create + customer approves | 47776 |  |  |
| ✅ | #1 guard review (anyone can call) | 38472 |  |  |
| ✅ | #1 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #1 execute without proof (new token account) | 38449 | kova: execute blocked, reason 25 |  |
| ✅ | #2 Approve(attacker, u64::MAX) on the vault token account: create + customer approves | 48425 |  |  |
| ✅ | #2 guard review (anyone can call) | 37970 |  |  |
| ✅ | #2 proposal status after review |  | Rejected(176602) (expected Rejected) |  |
| ✅ | #3 SetAuthority(AccountOwner → attacker): create + customer approves | 49242 |  |  |
| ✅ | #3 guard review (anyone can call) | 37927 |  |  |
| ✅ | #3 proposal status after review |  | Rejected(176602) (expected Rejected) |  |
| ✅ | #4 CloseAccount sending rent to attacker: create + customer approves | 48319 |  |  |
| ✅ | #4 guard review (anyone can call) | 40983 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(176602) (expected Rejected) |  |
| ✅ | #5 MintTo attacker (vault as mint authority, Cashio/Wormhole shape): create + customer approves | 49925 |  |  |
| ✅ | #5 guard review (anyone can call) | 36473 |  |  |
| ✅ | #5 proposal status after review |  | Rejected(176602) (expected Rejected) |  |

## 23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.01 SOL to partner P: create + customer approves | 46606 |  |  |
| ✅ | #6 guard review (anyone can call) | 39800 |  |  |
| ✅ | #6 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #6 execute (P becomes a known destination) | 72388 |  |  |
| ✅ | #7 pay 0.01 SOL to the look-alike: create + customer approves | 51106 |  |  |
| ✅ | #7 guard review (anyone can call) | 38300 |  |  |
| ✅ | #7 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #7 execute (looks like P, never paid) | 37263 | kova: execute blocked, reason 26 |  |
| ✅ | look-alike received nothing |  | 0.000 SOL |  |
| ✅ | #8 pay 0.01 SOL to an unrelated new address: create + customer approves | 46606 |  |  |
| ✅ | #8 guard review (anyone can call) | 39800 |  |  |
| ✅ | #8 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #8 execute (new but not a look-alike) | 72269 |  |  |

## 24. registered protocol withdrawal: amount read from the data, or proof every time

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22377 |  |  |
| ✅ | #1 registered withdraw, amount 48 lamports: create + customer approves | 50283 |  |  |
| ✅ | #1 guard review (anyone can call) | 38315 |  |  |
| ✅ | #1 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #1 execute (small: no proof needed) | 71037 |  |  |
| ✅ | #2 registered withdraw, amount 0.808 SOL: create + customer approves | 48783 |  |  |
| ✅ | #2 guard review (anyone can call) | 39815 |  |  |
| ✅ | #2 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #2 execute (above the 0.2 SOL proof threshold) | 37534 | kova: execute blocked, reason 9 |  |
| ✅ | #3 registered WithdrawPnl-type call, no amount in the data: create + customer approves | 53223 |  |  |
| ✅ | #3 guard review (anyone can call) | 38317 |  |  |
| ✅ | #3 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #3 execute without proof (size unknown) | 37539 | kova: execute blocked, reason 9 |  |
| ✅ | #4 same protocol, an instruction that was not registered: create + customer approves | 50223 |  |  |
| ✅ | #4 guard review (anyone can call) | 36442 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(176602) (expected Rejected) |  |

## 25. griefing: a stranger calls review on a valid exit proposal during the wait

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | #1 exit: guard out, customer back 1-of-1: config tx + customer approves | 44334 |  |  |
| ✅ | customer request_exit | 11792 |  |  |
| ✅ | #1 stranger calls review on the exit proposal (expects UseExitPath) | 18132 | InstructionError(0, Custom(6013)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177d |  |
| ✅ | #1 exit proposal must stay alive (not Rejected) |  | Active(176602) |  |
| ✅ | #1 exit after the delay | 47287 | kova: guard exited |  |
| ✅ | customer is back 1-of-1 |  | threshold 1 members 1 |  |
