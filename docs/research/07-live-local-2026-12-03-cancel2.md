# KOVA live scenes — local LiteSVM (real Squads instructions)

chain: local LiteSVM · steps 173 · pass 173 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

- [0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard] multisig 7dZX8EBKwEpZxpKpiwmCKwdXnzxxTVm39ajjdq9S6EYy / vault C8LvQapQjdH4aV8AQJvq1CXuP59Z8V6HF7tyKBxtGpHd / guard PDA CprtTWn5j32wADwihCuubXtRmP4QQGCvaQvCU82DQDnL
- [4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later] approval for #4 signed now, before the proposal exists
- [8. large payment with a valid attester proof passes (M-PROOF)] skipped here: Ed25519 precompile not available in this local build (runs on devnet)
- [11. exit, phase 1: request and early attempts] exit proposals: bad #13, good #14
- [14. hidden instruction bundled with a normal payment] multisig Hz5FGuxy8WAQEKYirpghyiVsLQcpszhvFN9vKJWnibER / vault 2AWf7e5MRNfUjL6E3kLDurdENdkwvU5fVxJgJ58LnZGM / guard PDA Bx6tuSEYq3U9gMeagiQpenMyJMewSsDFWKAsc1Nvkouj
- [18. proof misuse: other proposal, expired, too long-lived (M-PROOF)] skipped here: Ed25519 precompile not available in this local build (runs on devnet)
- [22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)] multisig 9RP4n7yddKMoe61xr2gLmUU1KwjXeD3Qhh92FmffEGxQ / vault 2pvzYaH7qhaM7ihygCyed6k52L8wwC4VFfhWi5VQJHjp / guard PDA BNNFZnLTQ7VZXkef3qcohNNAd6t5s7sRNQwBxCf5azET
- [22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)] proof path skipped here (no Ed25519 precompile locally)
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] P 6usm…wNwf = 6usm6sxyGijjPz6ETXsxTs2biEqaQe1iLnC4MLjZwNwf
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] look-alike 6usm…wNwf = 6usm6sxyGijjPz6ETXsxTs1ziEqaQe1iLnC4MLjZwNwf
- [24. registered protocol withdrawal: amount read from the data, or proof every time] multisig AsR9w9dcg5ApY3RRgHf2qcA8Rogya1BmxeQDRfdigkVv / vault EkkSHGLSuFhQmKvEyu4QPHArVgwKpzMimxNo6uf5T2wS / guard PDA 8V5jKBJHfjdm5BsZxDMPXHWG3Xo7qynPYmwu4FDJkTWH
- [24. registered protocol withdrawal: amount read from the data, or proof every time] proof path skipped here (no Ed25519 precompile locally)
- [25. griefing: a stranger calls review on a valid exit proposal during the wait] multisig 5UwV4RBosKVHxZep3Ra7SPbGbjyEwM36VJ4equbfKh97 / vault Hgmo4bxon2UzK8YZVzVo2khhuFFc42XFv3P6e8Ra8eJC / guard PDA DHWdtAvRwodwAK5Q4xR8aNPeq8VejAtxm78Xy34fEbe3

## 0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26606 |  |  |

## 1. normal payment (0.05 SOL) passes review and execute

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #1 pay 0.05 SOL to A: create + customer approves | 43786 |  |  |
| ✅ | #1 guard review (anyone can call) | 41375 |  |  |
| ✅ | #1 proposal status after review |  | Approved(0) (expected Approved) |  |
| ✅ | #1 guard execute | 73789 |  |  |
| ✅ | A received 0.05 SOL |  | 0.050 SOL |  |

## 2. Kiln-type: stake withdraw authority change hidden in an approved proposal (M-AUTH)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | real stake account, staker + withdrawer = vault | 7716 |  |  |
| ✅ | #2 stake Authorize(withdrawer → attacker): create + customer approves | 51697 |  |  |
| ✅ | #2 guard review (anyone can call) | 39605 |  |  |
| ✅ | #2 proposal status after review |  | Rejected(0) (expected Rejected) |  |

## 3. owner phishing: system Assign of the vault to another program (M-OWNER)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #3 system Assign(vault → attacker program): create + customer approves | 45561 |  |  |
| ✅ | #3 guard review (anyone can call) | 37997 |  |  |
| ✅ | #3 proposal status after review |  | Rejected(0) (expected Rejected) |  |

## 4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | durable nonce account (authority = payer) | 300 |  |  |
| ✅ | #4 upgrade authority → attacker (created without approval): create | 41871 |  |  |
| ✅ | #4 pre-signed approval submitted later (lands) | 8424 |  |  |
| ✅ | #4 guard review (anyone can call) | 38087 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(5) (expected Rejected) |  |

## 5. config change adding an executor (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 add attacker with Execute: config tx + customer approves | 36858 |  |  |
| ✅ | #5 guard review (anyone can call) | 39145 |  |  |
| ✅ | #5 proposal status after review |  | Rejected(5) (expected Rejected) |  |

## 6. Binance-type: plain transfer to a new address without attester proof (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.3 SOL to a new address: create + customer approves | 45286 |  |  |
| ✅ | #6 guard review (anyone can call) | 47375 |  |  |
| ✅ | #6 proposal status after review |  | Approved(5) (expected Approved) |  |
| ✅ | #6 guard execute, no proof | 39213 | kova: execute blocked, reason 9 |  |
| ✅ | thief got nothing, vault unchanged |  | thief 0.000 SOL / vault 0.950 SOL → 0.950 SOL |  |

## 7. bypass: the customer member calls Squads execute directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 direct vault_transaction_execute by customer | 16021 | InstructionError(0, Custom(6004)) Program SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf failed: custom program error: 0x1774 |  |

## 9. rolling caps: new-destination cap and total cap (M-CAP)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.08 SOL to new B: create + customer approves | 48286 |  |  |
| ✅ | #7 guard review (anyone can call) | 41375 |  |  |
| ✅ | #7 proposal status after review |  | Approved(5) (expected Approved) |  |
| ✅ | #7 execute (new-dest total 0.13 ≤ 0.15) | 73758 |  |  |
| ✅ | #8 pay 0.05 SOL to new C: create + customer approves | 45286 |  |  |
| ✅ | #8 guard review (anyone can call) | 42875 |  |  |
| ✅ | #8 proposal status after review |  | Approved(5) (expected Approved) |  |
| ✅ | #8 execute (new-dest total would be 0.18 > 0.15) | 39309 | kova: execute blocked, reason 12 |  |
| ✅ | #9 pay 0.190 SOL to A (known): create + customer approves | 48286 |  |  |
| ✅ | #9 guard review (anyone can call) | 41375 |  |  |
| ✅ | #9 proposal status after review |  | Approved(3605) (expected Approved) |  |
| ✅ | #9 execute (window total 190 / 500 mSOL) | 50324 |  |  |
| ✅ | #10 pay 0.190 SOL to A (known): create + customer approves | 45298 |  |  |
| ✅ | #10 guard review (anyone can call) | 39875 |  |  |
| ✅ | #10 proposal status after review |  | Approved(3605) (expected Approved) |  |
| ✅ | #10 execute (window total 380 / 500 mSOL) | 50318 |  |  |
| ✅ | #11 pay 0.190 SOL to A (known): create + customer approves | 45298 |  |  |
| ✅ | #11 guard review (anyone can call) | 42875 |  |  |
| ✅ | #11 proposal status after review |  | Approved(3605) (expected Approved) |  |
| ✅ | #11 execute (window total 570 / 500 mSOL) | 27389 | kova: execute blocked, reason 11 |  |

## 10. loosening the policy waits; Delay mode holds, then releases

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer set_policy(auth response Reject → Delay) = loosening | 12926 |  |  |
| ✅ | apply_policy right away (expects HoldNotElapsed) | 7013 | InstructionError(0, Custom(6009)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 |  |
| ✅ | apply_policy after the delay | 11751 |  |  |
| ✅ | #12 stake Authorize(withdrawer → new key), now in Delay mode: create + customer approves | 45709 |  |  |
| ✅ | #12 guard review (anyone can call) | 42771 |  |  |
| ✅ | #12 proposal status after review |  | Approved(3670) (expected Approved) |  |
| ✅ | #12 execute immediately (expects hold) | 26968 | kova: execute blocked, reason 13 |  |
| ✅ | #12 execute after the hold | 60975 |  |  |
| ✅ | stake withdrawer changed only after the hold |  | 7KENCXpfVVJ2TM8HaMWwtN2dXpuhBtyjkVnYvRDazCFR |  |

## 11. exit, phase 1: request and early attempts

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #13 bad exit shape (guard out, nobody can execute): config tx + customer approves | 38240 |  |  |
| ✅ | #14 exit: guard out, customer back 1-of-1: config tx + customer approves | 41346 |  |  |
| ✅ | #14 exit before any request (expects ExitNotReady) | 11159 | InstructionError(0, Custom(6011)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b |  |
| ✅ | customer request_exit (86400 s exit clock starts, event emitted) | 11796 |  |  |
| ✅ | #14 exit right after the request (expects ExitNotReady) | 11161 | InstructionError(0, Custom(6011)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b |  |

## 12. exit, phase 2: after the delay anyone can finish it

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #13 bad shape (expects ExitInvalid) | 12909 | InstructionError(0, Custom(6012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177c |  |
| ✅ | #14 exit by an unrelated payer | 47279 | kova: guard exited |  |
| ✅ | multisig is customer-only 1-of-1 |  | before threshold 2 members [3, 6] → after threshold 1 members [7] |  |
| ✅ | #15 customer pays 0.01 SOL alone: create + customer approves | 45696 |  |  |
| ✅ | #15 customer executes directly (guard gone) | 19889 |  |  |
| ✅ | payment landed without the guard |  | 0.010 SOL |  |

## 13. install is refused unless the guard is really required

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig: customer also has Execute (could run proposals alone) | 15688 |  |  |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 16077 | InstructionError(0, Custom(6000)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 |  |
| ✅ | Squads multisig: threshold 1 (customer alone reaches it) | 17188 |  |  |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 19143 | InstructionError(0, Custom(6000)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 |  |

## 14. hidden instruction bundled with a normal payment

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22105 |  |  |
| ✅ | #1 pay 0.01 SOL + stake Authorize in one proposal: create + customer approves | 47098 |  |  |
| ✅ | #1 guard review (anyone can call) | 41929 |  |  |
| ✅ | #1 proposal status after review |  | Rejected(90136) (expected Rejected) |  |
| ✅ | #1 execute the rejected proposal (expects NotApproved) | 16131 | InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |

## 15. fail-closed: calls the guard cannot interpret are rejected

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #2 unknown program (Memo) signed by the vault: create + customer approves | 43747 |  |  |
| ✅ | #2 guard review (anyone can call) | 45550 |  |  |
| ✅ | #2 proposal status after review |  | Rejected(90136) (expected Rejected) |  |
| ✅ | #3 vault calls the KOVA guard itself: create + customer approves | 46072 |  |  |
| ✅ | #3 guard review (anyone can call) | 39587 |  |  |
| ✅ | #3 proposal status after review |  | Rejected(90136) (expected Rejected) |  |
| ✅ | #4 vault calls Squads (votes on a proposal): create + customer approves | 48425 |  |  |
| ✅ | #4 guard review (anyone can call) | 38146 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(90136) (expected Rejected) |  |

## 16. config: guard removal outside the exit path, spending limit (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 remove guard + threshold 1 (normal path): config tx + customer approves | 38720 |  |  |
| ✅ | #5 review on a guard-removal proposal (expects UseExitPath) | 22566 | InstructionError(0, Custom(6013)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177d |  |
| ✅ | #5 still Active, nothing executable |  | Active(90136) |  |
| ✅ | #6 add a 1 SOL spending limit (bypasses votes): config tx + customer approves | 46289 |  |  |
| ✅ | #6 guard review (anyone can call) | 43890 |  |  |
| ✅ | #6 proposal status after review |  | Rejected(90136) (expected Rejected) |  |

## 17. execute without a guard review

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.01 SOL to A: create + customer approves | 43606 |  |  |
| ✅ | #7 execute before review (no review record) | 8370 | InstructionError(0, Custom(3012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0xbc4 |  |
| ✅ | #7 guard review (anyone can call) | 44486 |  |  |
| ✅ | #7 proposal status after review |  | Approved(90136) (expected Approved) |  |
| ✅ | #7 execute after review | 74019 |  |  |

## 19. policy authority: only the customer, never below floors, tightening is instant

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | attacker key calls set_policy (expects has_one violation) | 6979 | InstructionError(0, Custom(2001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 |  |
| ✅ | attacker key calls request_exit | 6787 | InstructionError(0, Custom(2001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 |  |
| ✅ | customer sets delay 59 s (below the 60 s floor) | 7314 | InstructionError(0, Custom(6001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1771 |  |
| ✅ | customer tightens the cap to 0.05 SOL / h (applies at once) | 12335 |  |  |
| ✅ | #8 pay 0.06 SOL to A: create + customer approves | 48106 |  |  |
| ✅ | #8 guard review (anyone can call) | 41486 |  |  |
| ✅ | #8 proposal status after review |  | Approved(90136) (expected Approved) |  |
| ✅ | #8 execute right after tightening | 39567 | kova: execute blocked, reason 11 |  |

## 20. Observe mode records instead of blocking (after the loosening delay)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer switches M-CAP to Observe (loosening, waits) | 12918 |  |  |
| ✅ | #8 execute before the change applies | 40472 | kova: execute blocked, reason 11 |  |
| ✅ | apply_policy (anyone) | 11751 |  |  |
| ✅ | #8 execute in Observe mode (over cap, recorded) | 62744 |  |  |
| ✅ | payment went through; the over-cap reason is recorded in the event |  | 0.060 SOL |  |

## 21. an exit request can be cancelled

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #9 exit: guard out, customer back 1-of-1: config tx + customer approves | 45654 |  |  |
| ✅ | customer request_exit | 11796 |  |  |
| ✅ | second request_exit (expects ExitAlreadyRequested) | 6873 | InstructionError(0, Custom(6010)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177a |  |
| ✅ | customer cancel_exit | 11580 |  |  |
| ✅ | #9 exit after cancel (expects ExitNotReady) | 11159 | InstructionError(0, Custom(6011)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b |  |

## 22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | test mint (6 decimals) + vault token account + 1,000 tokens + recipient account | 29008 |  |  |
| ✅ | #1 TransferChecked 100 tokens to a new token account: create + customer approves | 52456 |  |  |
| ✅ | #1 guard review (anyone can call) | 41547 |  |  |
| ✅ | #1 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #1 execute without proof (new token account) | 39926 | kova: execute blocked, reason 25 |  |
| ✅ | #2 Approve(attacker, u64::MAX) on the vault token account: create + customer approves | 47105 |  |  |
| ✅ | #2 guard review (anyone can call) | 41095 |  |  |
| ✅ | #2 proposal status after review |  | Rejected(176602) (expected Rejected) |  |
| ✅ | #3 SetAuthority(AccountOwner → attacker): create + customer approves | 49422 |  |  |
| ✅ | #3 guard review (anyone can call) | 45552 |  |  |
| ✅ | #3 proposal status after review |  | Rejected(176602) (expected Rejected) |  |
| ✅ | #4 CloseAccount sending rent to attacker: create + customer approves | 46999 |  |  |
| ✅ | #4 guard review (anyone can call) | 38107 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(176602) (expected Rejected) |  |
| ✅ | #5 MintTo attacker (vault as mint authority, Cashio/Wormhole shape): create + customer approves | 48605 |  |  |
| ✅ | #5 guard review (anyone can call) | 39598 |  |  |
| ✅ | #5 proposal status after review |  | Rejected(176602) (expected Rejected) |  |

## 23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.01 SOL to partner P: create + customer approves | 49786 |  |  |
| ✅ | #6 guard review (anyone can call) | 41375 |  |  |
| ✅ | #6 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #6 execute (P becomes a known destination) | 73791 |  |  |
| ✅ | #7 pay 0.01 SOL to the look-alike: create + customer approves | 46786 |  |  |
| ✅ | #7 guard review (anyone can call) | 39875 |  |  |
| ✅ | #7 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #7 execute (looks like P, never paid) | 38810 | kova: execute blocked, reason 26 |  |
| ✅ | look-alike received nothing |  | 0.000 SOL |  |
| ✅ | #8 pay 0.01 SOL to an unrelated new address: create + customer approves | 46786 |  |  |
| ✅ | #8 guard review (anyone can call) | 39875 |  |  |
| ✅ | #8 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #8 execute (new but not a look-alike) | 73476 |  |  |

## 24. registered protocol withdrawal: amount read from the data, or proof every time

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20877 |  |  |
| ✅ | #1 registered withdraw, amount 48 lamports: create + customer approves | 50283 |  |  |
| ✅ | #1 guard review (anyone can call) | 44499 |  |  |
| ✅ | #1 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #1 execute (small: no proof needed) | 72696 |  |  |
| ✅ | #2 registered withdraw, amount 0.808 SOL: create + customer approves | 51783 |  |  |
| ✅ | #2 guard review (anyone can call) | 39999 |  |  |
| ✅ | #2 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #2 execute (above the 0.2 SOL proof threshold) | 39179 | kova: execute blocked, reason 9 |  |
| ✅ | #3 registered WithdrawPnl-type call, no amount in the data: create + customer approves | 51723 |  |  |
| ✅ | #3 guard review (anyone can call) | 41501 |  |  |
| ✅ | #3 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #3 execute without proof (size unknown) | 39184 | kova: execute blocked, reason 9 |  |
| ✅ | #4 same protocol, an instruction that was not registered: create + customer approves | 51723 |  |  |
| ✅ | #4 guard review (anyone can call) | 38126 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(176602) (expected Rejected) |  |

## 25. griefing: a stranger calls review on a valid exit proposal during the wait

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23606 |  |  |
| ✅ | #1 exit: guard out, customer back 1-of-1: config tx + customer approves | 41334 |  |  |
| ✅ | customer request_exit | 11796 |  |  |
| ✅ | #1 stranger calls review on the exit proposal (expects UseExitPath) | 21211 | InstructionError(0, Custom(6013)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177d |  |
| ✅ | #1 exit proposal must stay alive (not Rejected) |  | Active(176602) |  |
| ✅ | #1 exit after the delay | 47279 | kova: guard exited |  |
| ✅ | customer is back 1-of-1 |  | threshold 1 members 1 |  |
