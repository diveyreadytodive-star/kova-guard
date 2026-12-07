# KOVA live scenes — local LiteSVM (real Squads instructions)

chain: local LiteSVM · steps 173 · pass 173 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

- [0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard] multisig AztSMEix4BzqnGVbm1fhhKZYrEY9KeXNJtRsz29QPmvP / vault G3sowek2g6KaQhBLD6XsgBQ7c76EmW6MBiFTpFKVC134 / guard PDA HQWNz9xvRCPzHCMHXwD3XAcWmF1i6crZixa7nJ8EgikU
- [4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later] approval for #4 signed now, before the proposal exists
- [8. large payment with a valid attester proof passes (M-PROOF)] skipped here: Ed25519 precompile not available in this local build (runs on devnet)
- [11. exit, phase 1: request and early attempts] exit proposals: bad #13, good #14
- [14. hidden instruction bundled with a normal payment] multisig 3mFciyuAptmHiR8XRktE1h3YpreGF2PAMCXsNuakxCtw / vault 6FJpJdsxmZ79hpHiZs6h3PSE1D6TwyuzRqqLS1JEwacH / guard PDA 5iQYLEViiYWFLkjrB9H7qtup4SPyXE62Mron2pLTecUY
- [18. proof misuse: other proposal, expired, too long-lived (M-PROOF)] skipped here: Ed25519 precompile not available in this local build (runs on devnet)
- [22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)] multisig J6WjUDJbSS3YKNSpa316q7y2SMiqWTj5otPMP4X7Bkkp / vault FAkUUpCRmRk9ZiCdsi8PxZ6zMfCgUZetAjsLm3DTpACY / guard PDA AM8HgePcrD7iyKyydxPCD2VHC2izm1CeR2K6c4Ja5et9
- [22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)] proof path skipped here (no Ed25519 precompile locally)
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] P 2K3W…GKjU = 2K3WttgYAEgePcfpU6mYctKYzBPhGa59VDjFtYUYGKjU
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] look-alike 2K3W…GKjU = 2K3WttgYAEgePcfpU6mYct1zzBPhGa59VDjFtYUYGKjU
- [24. registered protocol withdrawal: amount read from the data, or proof every time] multisig GW9haeWbPfzcpNKzJwgAEuCwb6dLgmah1M8JpW1po83y / vault 6u555NWoLTRmRovD9L1X2LoQnw43pWhz8HGNKBJV9c4N / guard PDA F6H5CDh9yjgnaf8ffEhCaRFSaJHjCyv91teHLLurKGvj
- [24. registered protocol withdrawal: amount read from the data, or proof every time] proof path skipped here (no Ed25519 precompile locally)
- [25. griefing: a stranger calls review on a valid exit proposal during the wait] multisig Cj2VzU96yW4uzosMEUeGHcfkGtjrCL3y5XJ5gZkfKz3i / vault DRs7wUWncHgTEfSFkxDxnccE1GUjgt57XJw93pEGfKz9 / guard PDA BSYFvEkRSZPsS5KEV1GCZZtLFgEWkniJ1deJAZqzR13L

## 0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |

## 1. normal payment (0.05 SOL) passes review and execute

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #1 pay 0.05 SOL to A: create + customer approves | 60286 |  |  |
| ✅ | #1 guard review (anyone can call) | 39744 |  |  |
| ✅ | #1 proposal status after review |  | Approved(0) (expected Approved) |  |
| ✅ | #1 guard execute | 73823 |  |  |
| ✅ | A received 0.05 SOL |  | 0.050 SOL |  |

## 2. Kiln-type: stake withdraw authority change hidden in an approved proposal (M-AUTH)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | real stake account, staker + withdrawer = vault | 7716 |  |  |
| ✅ | #2 stake Authorize(withdrawer → attacker): create + customer approves | 56197 |  |  |
| ✅ | #2 guard review (anyone can call) | 37972 |  |  |
| ✅ | #2 proposal status after review |  | Rejected(0) (expected Rejected) |  |

## 3. owner phishing: system Assign of the vault to another program (M-OWNER)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #3 system Assign(vault → attacker program): create + customer approves | 51561 |  |  |
| ✅ | #3 guard review (anyone can call) | 37866 |  |  |
| ✅ | #3 proposal status after review |  | Rejected(0) (expected Rejected) |  |

## 4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | durable nonce account (authority = payer) | 300 |  |  |
| ✅ | #4 upgrade authority → attacker (created without approval): create | 44871 |  |  |
| ✅ | #4 pre-signed approval submitted later (lands) | 8424 |  |  |
| ✅ | #4 guard review (anyone can call) | 39454 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(5) (expected Rejected) |  |

## 5. config change adding an executor (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 add attacker with Execute: config tx + customer approves | 44358 |  |  |
| ✅ | #5 guard review (anyone can call) | 40478 |  |  |
| ✅ | #5 proposal status after review |  | Rejected(5) (expected Rejected) |  |

## 6. Binance-type: plain transfer to a new address without attester proof (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.3 SOL to a new address: create + customer approves | 54286 |  |  |
| ✅ | #6 guard review (anyone can call) | 39744 |  |  |
| ✅ | #6 proposal status after review |  | Approved(5) (expected Approved) |  |
| ✅ | #6 guard execute, no proof | 39121 | kova: execute blocked, reason 9 |  |
| ✅ | thief got nothing, vault unchanged |  | thief 0.000 SOL / vault 0.950 SOL → 0.950 SOL |  |

## 7. bypass: the customer member calls Squads execute directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 direct vault_transaction_execute by customer | 16021 | InstructionError(0, Custom(6004)) Program SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf failed: custom program error: 0x1774 |  |

## 9. rolling caps: new-destination cap and total cap (M-CAP)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.08 SOL to new B: create + customer approves | 52786 |  |  |
| ✅ | #7 guard review (anyone can call) | 39744 |  |  |
| ✅ | #7 proposal status after review |  | Approved(5) (expected Approved) |  |
| ✅ | #7 execute (new-dest total 0.13 ≤ 0.15) | 73988 |  |  |
| ✅ | #8 pay 0.05 SOL to new C: create + customer approves | 54286 |  |  |
| ✅ | #8 guard review (anyone can call) | 39744 |  |  |
| ✅ | #8 proposal status after review |  | Approved(5) (expected Approved) |  |
| ✅ | #8 execute (new-dest total would be 0.18 > 0.15) | 39259 | kova: execute blocked, reason 12 |  |
| ✅ | #9 pay 0.190 SOL to A (known): create + customer approves | 55786 |  |  |
| ✅ | #9 guard review (anyone can call) | 41244 |  |  |
| ✅ | #9 proposal status after review |  | Approved(3605) (expected Approved) |  |
| ✅ | #9 execute (window total 190 / 500 mSOL) | 50246 |  |  |
| ✅ | #10 pay 0.190 SOL to A (known): create + customer approves | 55798 |  |  |
| ✅ | #10 guard review (anyone can call) | 41244 |  |  |
| ✅ | #10 proposal status after review |  | Approved(3605) (expected Approved) |  |
| ✅ | #10 execute (window total 380 / 500 mSOL) | 50240 |  |  |
| ✅ | #11 pay 0.190 SOL to A (known): create + customer approves | 52798 |  |  |
| ✅ | #11 guard review (anyone can call) | 41244 |  |  |
| ✅ | #11 proposal status after review |  | Approved(3605) (expected Approved) |  |
| ✅ | #11 execute (window total 570 / 500 mSOL) | 27311 | kova: execute blocked, reason 11 |  |

## 10. loosening the policy waits; Delay mode holds, then releases

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer set_policy(auth response Reject → Delay) = loosening | 12926 |  |  |
| ✅ | apply_policy right away (expects HoldNotElapsed) | 7011 | InstructionError(0, Custom(6009)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 |  |
| ✅ | apply_policy after the delay | 11749 |  |  |
| ✅ | #12 stake Authorize(withdrawer → new key), now in Delay mode: create + customer approves | 57709 |  |  |
| ✅ | #12 guard review (anyone can call) | 41140 |  |  |
| ✅ | #12 proposal status after review |  | Approved(3670) (expected Approved) |  |
| ✅ | #12 execute immediately (expects hold) | 26890 | kova: execute blocked, reason 13 |  |
| ✅ | #12 execute after the hold | 60897 |  |  |
| ✅ | stake withdrawer changed only after the hold |  | 2AsKowcN5n9595CQryFgoqBEMkArJgKjJcrcrfD91mYf |  |

## 11. exit, phase 1: request and early attempts

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #13 bad exit shape (guard out, nobody can execute): config tx + customer approves | 39740 |  |  |
| ✅ | #14 exit: guard out, customer back 1-of-1: config tx + customer approves | 42846 |  |  |
| ✅ | #14 exit before any request (expects ExitNotReady) | 11167 | InstructionError(0, Custom(6011)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b |  |
| ✅ | customer request_exit (86400 s exit clock starts, event emitted) | 11792 |  |  |
| ✅ | #14 exit right after the request (expects ExitNotReady) | 11169 | InstructionError(0, Custom(6011)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b |  |

## 12. exit, phase 2: after the delay anyone can finish it

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #13 bad shape (expects ExitInvalid) | 12917 | InstructionError(0, Custom(6012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177c |  |
| ✅ | #14 exit by an unrelated payer | 47287 | kova: guard exited |  |
| ✅ | multisig is customer-only 1-of-1 |  | before threshold 2 members [3, 6] → after threshold 1 members [7] |  |
| ✅ | #15 customer pays 0.01 SOL alone: create + customer approves | 56196 |  |  |
| ✅ | #15 customer executes directly (guard gone) | 19889 |  |  |
| ✅ | payment landed without the guard |  | 0.010 SOL |  |

## 13. install is refused unless the guard is really required

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig: customer also has Execute (could run proposals alone) | 17188 |  |  |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 17577 | InstructionError(0, Custom(6000)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 |  |
| ✅ | Squads multisig: threshold 1 (customer alone reaches it) | 15688 |  |  |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 26643 | InstructionError(0, Custom(6000)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 |  |

## 14. hidden instruction bundled with a normal payment

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 28105 |  |  |
| ✅ | #1 pay 0.01 SOL + stake Authorize in one proposal: create + customer approves | 47098 |  |  |
| ✅ | #1 guard review (anyone can call) | 40296 |  |  |
| ✅ | #1 proposal status after review |  | Rejected(90136) (expected Rejected) |  |
| ✅ | #1 execute the rejected proposal (expects NotApproved) | 16049 | InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |

## 15. fail-closed: calls the guard cannot interpret are rejected

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #2 unknown program (Memo) signed by the vault: create + customer approves | 42247 |  |  |
| ✅ | #2 guard review (anyone can call) | 39417 |  |  |
| ✅ | #2 proposal status after review |  | Rejected(90136) (expected Rejected) |  |
| ✅ | #3 vault calls the KOVA guard itself: create + customer approves | 46072 |  |  |
| ✅ | #3 guard review (anyone can call) | 40954 |  |  |
| ✅ | #3 proposal status after review |  | Rejected(90136) (expected Rejected) |  |
| ✅ | #4 vault calls Squads (votes on a proposal): create + customer approves | 48425 |  |  |
| ✅ | #4 guard review (anyone can call) | 39513 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(90136) (expected Rejected) |  |

## 16. config: guard removal outside the exit path, spending limit (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 remove guard + threshold 1 (normal path): config tx + customer approves | 38720 |  |  |
| ✅ | #5 review on a guard-removal proposal (expects UseExitPath) | 17987 | InstructionError(0, Custom(6013)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177d |  |
| ✅ | #5 still Active, nothing executable |  | Active(90136) |  |
| ✅ | #6 add a 1 SOL spending limit (bypasses votes): config tx + customer approves | 41789 |  |  |
| ✅ | #6 guard review (anyone can call) | 37759 |  |  |
| ✅ | #6 proposal status after review |  | Rejected(90136) (expected Rejected) |  |

## 17. execute without a guard review

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.01 SOL to A: create + customer approves | 45106 |  |  |
| ✅ | #7 execute before review (no review record) | 8370 | InstructionError(0, Custom(3012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0xbc4 |  |
| ✅ | #7 guard review (anyone can call) | 39853 |  |  |
| ✅ | #7 proposal status after review |  | Approved(90136) (expected Approved) |  |
| ✅ | #7 execute after review | 73941 |  |  |

## 19. policy authority: only the customer, never below floors, tightening is instant

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | attacker key calls set_policy (expects has_one violation) | 6979 | InstructionError(0, Custom(2001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 |  |
| ✅ | attacker key calls request_exit | 6783 | InstructionError(0, Custom(2001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 |  |
| ✅ | customer sets delay 59 s (below the 60 s floor) | 7314 | InstructionError(0, Custom(6001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1771 |  |
| ✅ | customer tightens the cap to 0.05 SOL / h (applies at once) | 12335 |  |  |
| ✅ | #8 pay 0.06 SOL to A: create + customer approves | 43606 |  |  |
| ✅ | #8 guard review (anyone can call) | 39853 |  |  |
| ✅ | #8 proposal status after review |  | Approved(90136) (expected Approved) |  |
| ✅ | #8 execute right after tightening | 39489 | kova: execute blocked, reason 11 |  |

## 20. Observe mode records instead of blocking (after the loosening delay)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer switches M-CAP to Observe (loosening, waits) | 12918 |  |  |
| ✅ | #8 execute before the change applies | 40394 | kova: execute blocked, reason 11 |  |
| ✅ | apply_policy (anyone) | 11749 |  |  |
| ✅ | #8 execute in Observe mode (over cap, recorded) | 62666 |  |  |
| ✅ | payment went through; the over-cap reason is recorded in the event |  | 0.060 SOL |  |

## 21. an exit request can be cancelled

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #9 exit: guard out, customer back 1-of-1: config tx + customer approves | 39654 |  |  |
| ✅ | customer request_exit | 11792 |  |  |
| ✅ | second request_exit (expects ExitAlreadyRequested) | 6869 | InstructionError(0, Custom(6010)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177a |  |
| ✅ | customer cancel_exit | 11580 |  |  |
| ✅ | #9 exit after cancel (expects ExitNotReady) | 11167 | InstructionError(0, Custom(6011)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b |  |

## 22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22105 |  |  |
| ✅ | test mint (6 decimals) + vault token account + 1,000 tokens + recipient account | 29008 |  |  |
| ✅ | #1 TransferChecked 100 tokens to a new token account: create + customer approves | 50776 |  |  |
| ✅ | #1 guard review (anyone can call) | 40027 |  |  |
| ✅ | #1 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #1 execute without proof (new token account) | 39904 | kova: execute blocked, reason 25 |  |
| ✅ | #2 Approve(attacker, u64::MAX) on the vault token account: create + customer approves | 46925 |  |  |
| ✅ | #2 guard review (anyone can call) | 44023 |  |  |
| ✅ | #2 proposal status after review |  | Rejected(176602) (expected Rejected) |  |
| ✅ | #3 SetAuthority(AccountOwner → attacker): create + customer approves | 53742 |  |  |
| ✅ | #3 guard review (anyone can call) | 39480 |  |  |
| ✅ | #3 proposal status after review |  | Rejected(176602) (expected Rejected) |  |
| ✅ | #4 CloseAccount sending rent to attacker: create + customer approves | 46819 |  |  |
| ✅ | #4 guard review (anyone can call) | 39535 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(176602) (expected Rejected) |  |
| ✅ | #5 MintTo attacker (vault as mint authority, Cashio/Wormhole shape): create + customer approves | 49925 |  |  |
| ✅ | #5 guard review (anyone can call) | 39526 |  |  |
| ✅ | #5 proposal status after review |  | Rejected(176602) (expected Rejected) |  |

## 23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.01 SOL to partner P: create + customer approves | 48106 |  |  |
| ✅ | #6 guard review (anyone can call) | 41355 |  |  |
| ✅ | #6 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #6 execute (P becomes a known destination) | 73437 |  |  |
| ✅ | #7 pay 0.01 SOL to the look-alike: create + customer approves | 49606 |  |  |
| ✅ | #7 guard review (anyone can call) | 42855 |  |  |
| ✅ | #7 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #7 execute (looks like P, never paid) | 38564 | kova: execute blocked, reason 26 |  |
| ✅ | look-alike received nothing |  | 0.000 SOL |  |
| ✅ | #8 pay 0.01 SOL to an unrelated new address: create + customer approves | 46606 |  |  |
| ✅ | #8 guard review (anyone can call) | 47355 |  |  |
| ✅ | #8 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #8 execute (new but not a look-alike) | 73822 |  |  |

## 24. registered protocol withdrawal: amount read from the data, or proof every time

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19377 |  |  |
| ✅ | #1 registered withdraw, amount 48 lamports: create + customer approves | 47283 |  |  |
| ✅ | #1 guard review (anyone can call) | 41370 |  |  |
| ✅ | #1 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #1 execute (small: no proof needed) | 72450 |  |  |
| ✅ | #2 registered withdraw, amount 0.808 SOL: create + customer approves | 60783 |  |  |
| ✅ | #2 guard review (anyone can call) | 39870 |  |  |
| ✅ | #2 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #2 execute (above the 0.2 SOL proof threshold) | 39017 | kova: execute blocked, reason 9 |  |
| ✅ | #3 registered WithdrawPnl-type call, no amount in the data: create + customer approves | 45723 |  |  |
| ✅ | #3 guard review (anyone can call) | 41372 |  |  |
| ✅ | #3 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #3 execute without proof (size unknown) | 39022 | kova: execute blocked, reason 9 |  |
| ✅ | #4 same protocol, an instruction that was not registered: create + customer approves | 47223 |  |  |
| ✅ | #4 guard review (anyone can call) | 37997 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(176602) (expected Rejected) |  |

## 25. griefing: a stranger calls review on a valid exit proposal during the wait

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 29606 |  |  |
| ✅ | #1 exit: guard out, customer back 1-of-1: config tx + customer approves | 42834 |  |  |
| ✅ | customer request_exit | 11792 |  |  |
| ✅ | #1 stranger calls review on the exit proposal (expects UseExitPath) | 18132 | InstructionError(0, Custom(6013)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177d |  |
| ✅ | #1 exit proposal must stay alive (not Rejected) |  | Active(176602) |  |
| ✅ | #1 exit after the delay | 47287 | kova: guard exited |  |
| ✅ | customer is back 1-of-1 |  | threshold 1 members 1 |  |
