# KOVA live scenes — local LiteSVM (real Squads instructions)

chain: local LiteSVM · steps 173 · pass 173 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

- [0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard] multisig 5eNkwBxKQTTadjrTQcW2vjHvH4S1ZbPUPBWj4ZeTw23m / vault GwN5zJypb83ZspUmEZJDsnnj3Fnhue92atk7HQ4FjERz / guard PDA JBNtY57Wej7dUCPBuzqTNst3wqjJArVrTKQtHsLmkP26
- [4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later] approval for #4 signed now, before the proposal exists
- [8. large payment with a valid attester proof passes (M-PROOF)] skipped here: Ed25519 precompile not available in this local build (runs on devnet)
- [11. exit, phase 1: request and early attempts] exit proposals: bad #13, good #14
- [14. hidden instruction bundled with a normal payment] multisig BMSVZV4hbzTCaSi2jnFGLEYvZRJr8eNJ7Yk1QAMnHy7s / vault 4XunW2QySW85tqgCmQmu7Snhr6FwrH8MR9tdeFGcJKPX / guard PDA FartSPhEFXtcKrB2HwD9mTm8rsKDDRRjNT8muiWmDS7Y
- [18. proof misuse: other proposal, expired, too long-lived (M-PROOF)] skipped here: Ed25519 precompile not available in this local build (runs on devnet)
- [22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)] multisig 8hvBxTF371oVChjB6y2ddSsGy6wnfMikkLhZ7eonBAf9 / vault BJjNujDnCKq4yEqMtTecmbpr9kmnqNeC3JJEu8Deom1b / guard PDA B2QjvVUCqjm4cMJziowsKFzdugLkiBtk3XV1c4W4NCXa
- [22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)] proof path skipped here (no Ed25519 precompile locally)
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] P 8X2z…abF3 = 8X2zcDYFkhzqXbKJVCW2r7VARXp2x1PWDy2tW7DxabF3
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] look-alike 8X2z…abF3 = 8X2zcDYFkhzqXbKJVCW2r71zRXp2x1PWDy2tW7DxabF3
- [24. registered protocol withdrawal: amount read from the data, or proof every time] multisig 9A5YCykyqoS7GBop6iTXcmMAoPYTimPg2PiCaLAEFKSP / vault CQY3Z36m3Q6joa1g9Nq3eY1Pb8SBAjfZdtNpgJfcYG5w / guard PDA ComFun2HeQcEkzPQA6AkgHt7AasuhSaDFdUAgfNZ2ERG
- [24. registered protocol withdrawal: amount read from the data, or proof every time] proof path skipped here (no Ed25519 precompile locally)
- [25. griefing: a stranger calls review on a valid exit proposal during the wait] multisig ErkfkTuDzsd6V46Sq39FSbNwRmQMqvX7Bs8wuACsMgMh / vault EupdX7Nb22cRjrSQUvPSggee6HcAQjzmbZQE4wDqRjFN / guard PDA FmfzEne5iqjoXY3HMzykrv1ehzqSGhhPbWx7XVwr3t6v

## 0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 21646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27578 |  |  |

## 1. normal payment (0.05 SOL) passes review and execute

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #1 pay 0.05 SOL to A: create + customer approves | 48286 |  |  |
| ✅ | #1 guard review (anyone can call) | 41219 |  |  |
| ✅ | #1 proposal status after review |  | Approved(0) (expected Approved) |  |
| ✅ | #1 guard execute | 80083 |  |  |
| ✅ | A received 0.05 SOL |  | 0.050 SOL |  |

## 2. Kiln-type: stake withdraw authority change hidden in an approved proposal (M-AUTH)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | real stake account, staker + withdrawer = vault | 7716 |  |  |
| ✅ | #2 stake Authorize(withdrawer → attacker): create + customer approves | 45697 |  |  |
| ✅ | #2 guard review (anyone can call) | 40970 |  |  |
| ✅ | #2 proposal status after review |  | Rejected(0) (expected Rejected) |  |

## 3. owner phishing: system Assign of the vault to another program (M-OWNER)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #3 system Assign(vault → attacker program): create + customer approves | 50061 |  |  |
| ✅ | #3 guard review (anyone can call) | 40842 |  |  |
| ✅ | #3 proposal status after review |  | Rejected(0) (expected Rejected) |  |

## 4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | durable nonce account (authority = payer) | 300 |  |  |
| ✅ | #4 upgrade authority → attacker (created without approval): create | 41871 |  |  |
| ✅ | #4 pre-signed approval submitted later (lands) | 8424 |  |  |
| ✅ | #4 guard review (anyone can call) | 39452 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(5) (expected Rejected) |  |

## 5. config change adding an executor (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 add attacker with Execute: config tx + customer approves | 47358 |  |  |
| ✅ | #5 guard review (anyone can call) | 38953 |  |  |
| ✅ | #5 proposal status after review |  | Rejected(5) (expected Rejected) |  |

## 6. Binance-type: plain transfer to a new address without attester proof (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.3 SOL to a new address: create + customer approves | 48286 |  |  |
| ✅ | #6 guard review (anyone can call) | 42719 |  |  |
| ✅ | #6 proposal status after review |  | Approved(5) (expected Approved) |  |
| ✅ | #6 guard execute, no proof | 44307 | kova: execute blocked, reason 9 |  |
| ✅ | thief got nothing, vault unchanged |  | thief 0.000 SOL / vault 0.950 SOL → 0.950 SOL |  |

## 7. bypass: the customer member calls Squads execute directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 direct vault_transaction_execute by customer | 16021 | InstructionError(0, Custom(6004)) Program SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf failed: custom program error: 0x1774 |  |

## 9. rolling caps: new-destination cap and total cap (M-CAP)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.08 SOL to new B: create + customer approves | 49786 |  |  |
| ✅ | #7 guard review (anyone can call) | 41219 |  |  |
| ✅ | #7 proposal status after review |  | Approved(5) (expected Approved) |  |
| ✅ | #7 execute (new-dest total 0.13 ≤ 0.15) | 80092 |  |  |
| ✅ | #8 pay 0.05 SOL to new C: create + customer approves | 49786 |  |  |
| ✅ | #8 guard review (anyone can call) | 42719 |  |  |
| ✅ | #8 proposal status after review |  | Approved(5) (expected Approved) |  |
| ✅ | #8 execute (new-dest total would be 0.18 > 0.15) | 45411 | kova: execute blocked, reason 12 |  |
| ✅ | #9 pay 0.190 SOL to A (known): create + customer approves | 45286 |  |  |
| ✅ | #9 guard review (anyone can call) | 44219 |  |  |
| ✅ | #9 proposal status after review |  | Approved(3605) (expected Approved) |  |
| ✅ | #9 execute (window total 190 / 500 mSOL) | 56806 |  |  |
| ✅ | #10 pay 0.190 SOL to A (known): create + customer approves | 52798 |  |  |
| ✅ | #10 guard review (anyone can call) | 41219 |  |  |
| ✅ | #10 proposal status after review |  | Approved(3605) (expected Approved) |  |
| ✅ | #10 execute (window total 380 / 500 mSOL) | 56847 |  |  |
| ✅ | #11 pay 0.190 SOL to A (known): create + customer approves | 51298 |  |  |
| ✅ | #11 guard review (anyone can call) | 41219 |  |  |
| ✅ | #11 proposal status after review |  | Approved(3605) (expected Approved) |  |
| ✅ | #11 execute (window total 570 / 500 mSOL) | 33410 | kova: execute blocked, reason 11 |  |

## 10. loosening the policy waits; Delay mode holds, then releases

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer set_policy(auth response Reject → Delay) = loosening | 15283 |  |  |
| ✅ | apply_policy right away (expects HoldNotElapsed) | 8123 | InstructionError(0, Custom(6009)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 |  |
| ✅ | apply_policy after the delay | 13191 |  |  |
| ✅ | #12 stake Authorize(withdrawer → new key), now in Delay mode: create + customer approves | 53209 |  |  |
| ✅ | #12 guard review (anyone can call) | 45641 |  |  |
| ✅ | #12 proposal status after review |  | Approved(90010) (expected Approved) |  |
| ✅ | #12 execute immediately (expects hold) | 32029 | kova: execute blocked, reason 13 |  |
| ✅ | #12 execute after the hold | 67460 |  |  |
| ✅ | stake withdrawer changed only after the hold |  | J7SHQXYnC85vnB6RUkLg7H7YxkKRjUeY9oDmmc13w9M7 |  |

## 11. exit, phase 1: request and early attempts

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #13 bad exit shape (guard out, nobody can execute): config tx + customer approves | 39740 |  |  |
| ✅ | #14 exit: guard out, customer back 1-of-1: config tx + customer approves | 44346 |  |  |
| ✅ | #14 exit before any request (expects ExitNotReady) | 11930 | InstructionError(0, Custom(6011)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b |  |
| ✅ | customer request_exit (86400 s exit clock starts, event emitted) | 16875 |  |  |
| ✅ | #14 exit right after the request (expects ExitNotReady) | 11932 | InstructionError(0, Custom(6011)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b |  |

## 12. exit, phase 2: after the delay anyone can finish it

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #13 bad shape (expects ExitInvalid) | 13682 | InstructionError(0, Custom(6012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177c |  |
| ✅ | #14 exit by an unrelated payer | 48384 | kova: guard exited |  |
| ✅ | multisig is customer-only 1-of-1 |  | before threshold 2 members [3, 6] → after threshold 1 members [7] |  |
| ✅ | #15 customer pays 0.01 SOL alone: create + customer approves | 56196 |  |  |
| ✅ | #15 customer executes directly (guard gone) | 19889 |  |  |
| ✅ | payment landed without the guard |  | 0.010 SOL |  |

## 13. install is refused unless the guard is really required

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig: customer also has Execute (could run proposals alone) | 16996 |  |  |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 28015 | InstructionError(0, Custom(6000)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 |  |
| ✅ | Squads multisig: threshold 1 (customer alone reaches it) | 15496 |  |  |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 25093 | InstructionError(0, Custom(6000)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 |  |

## 14. hidden instruction bundled with a normal payment

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 32078 |  |  |
| ✅ | #1 pay 0.01 SOL + stake Authorize in one proposal: create + customer approves | 50278 |  |  |
| ✅ | #1 guard review (anyone can call) | 47702 |  |  |
| ✅ | #1 proposal status after review |  | Rejected(176476) (expected Rejected) |  |
| ✅ | #1 execute the rejected proposal (expects NotApproved) | 19747 | InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |

## 15. fail-closed: calls the guard cannot interpret are rejected

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #2 unknown program (Memo) signed by the vault: create + customer approves | 43927 |  |  |
| ✅ | #2 guard review (anyone can call) | 39332 |  |  |
| ✅ | #2 proposal status after review |  | Rejected(176476) (expected Rejected) |  |
| ✅ | #3 vault calls the KOVA guard itself: create + customer approves | 47077 |  |  |
| ✅ | #3 guard review (anyone can call) | 42417 |  |  |
| ✅ | #3 proposal status after review |  | Rejected(176476) (expected Rejected) |  |
| ✅ | #4 vault calls Squads (votes on a proposal): create + customer approves | 51605 |  |  |
| ✅ | #4 guard review (anyone can call) | 39422 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(176476) (expected Rejected) |  |

## 16. config: guard removal outside the exit path, spending limit (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 remove guard + threshold 1 (normal path): config tx + customer approves | 38900 |  |  |
| ✅ | #5 review on a guard-removal proposal (expects UseExitPath) | 21936 | InstructionError(0, Custom(6013)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177d |  |
| ✅ | #5 still Active, nothing executable |  | Active(176476) |  |
| ✅ | #6 add a 1 SOL spending limit (bypasses votes): config tx + customer approves | 38969 |  |  |
| ✅ | #6 guard review (anyone can call) | 39158 |  |  |
| ✅ | #6 proposal status after review |  | Rejected(176476) (expected Rejected) |  |

## 17. execute without a guard review

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.01 SOL to A: create + customer approves | 49786 |  |  |
| ✅ | #7 execute before review (no review record) | 9760 | InstructionError(0, Custom(3012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0xbc4 |  |
| ✅ | #7 guard review (anyone can call) | 47219 |  |  |
| ✅ | #7 proposal status after review |  | Approved(176476) (expected Approved) |  |
| ✅ | #7 execute after review | 79995 |  |  |

## 19. policy authority: only the customer, never below floors, tightening is instant

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | attacker key calls set_policy (expects has_one violation) | 8086 | InstructionError(0, Custom(2001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 |  |
| ✅ | attacker key calls request_exit (not a customer member; expects NotCustomer) | 11329 | InstructionError(0, Custom(6014)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e |  |
| ✅ | customer sets delay 59 s (below the 60 s floor) | 8654 | InstructionError(0, Custom(6001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1771 |  |
| ✅ | customer tightens the cap to 0.05 SOL / h (applies at once) | 14693 |  |  |
| ✅ | #8 pay 0.06 SOL to A: create + customer approves | 43786 |  |  |
| ✅ | #8 guard review (anyone can call) | 41219 |  |  |
| ✅ | #8 proposal status after review |  | Approved(176476) (expected Approved) |  |
| ✅ | #8 execute right after tightening | 45335 | kova: execute blocked, reason 11 |  |

## 20. Observe mode records instead of blocking (after the loosening delay)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer switches M-CAP to Observe (loosening, waits) | 15264 |  |  |
| ✅ | #8 execute before the change applies | 47223 | kova: execute blocked, reason 11 |  |
| ✅ | apply_policy (anyone) | 13191 |  |  |
| ✅ | #8 execute in Observe mode (over cap, recorded) | 56967 |  |  |
| ✅ | payment went through; the over-cap reason is recorded in the event |  | 0.060 SOL |  |

## 21. an exit request can be cancelled

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #9 exit: guard out, customer back 1-of-1: config tx + customer approves | 42834 |  |  |
| ✅ | customer request_exit | 16875 |  |  |
| ✅ | second request_exit (expects ExitAlreadyRequested) | 11466 | InstructionError(0, Custom(6010)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177a |  |
| ✅ | customer cancel_exit | 16519 |  |  |
| ✅ | #9 exit after cancel (expects ExitNotReady) | 11930 | InstructionError(0, Custom(6011)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b |  |

## 22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26078 |  |  |
| ✅ | test mint (6 decimals) + vault token account + 1,000 tokens + recipient account | 32008 |  |  |
| ✅ | #1 TransferChecked 100 tokens to a new token account: create + customer approves | 49456 |  |  |
| ✅ | #1 guard review (anyone can call) | 41635 |  |  |
| ✅ | #1 proposal status after review |  | Approved(349282) (expected Approved) |  |
| ✅ | #1 execute without proof (new token account) | 45801 | kova: execute blocked, reason 25 |  |
| ✅ | #2 Approve(attacker, u64::MAX) on the vault token account: create + customer approves | 50105 |  |  |
| ✅ | #2 guard review (anyone can call) | 39455 |  |  |
| ✅ | #2 proposal status after review |  | Rejected(349282) (expected Rejected) |  |
| ✅ | #3 SetAuthority(AccountOwner → attacker): create + customer approves | 50922 |  |  |
| ✅ | #3 guard review (anyone can call) | 40914 |  |  |
| ✅ | #3 proposal status after review |  | Rejected(349282) (expected Rejected) |  |
| ✅ | #4 CloseAccount sending rent to attacker: create + customer approves | 49999 |  |  |
| ✅ | #4 guard review (anyone can call) | 42467 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(349282) (expected Rejected) |  |
| ✅ | #5 MintTo attacker (vault as mint authority, Cashio/Wormhole shape): create + customer approves | 47105 |  |  |
| ✅ | #5 guard review (anyone can call) | 42457 |  |  |
| ✅ | #5 proposal status after review |  | Rejected(349282) (expected Rejected) |  |

## 23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.01 SOL to partner P: create + customer approves | 52786 |  |  |
| ✅ | #6 guard review (anyone can call) | 47217 |  |  |
| ✅ | #6 proposal status after review |  | Approved(349282) (expected Approved) |  |
| ✅ | #6 execute (P becomes a known destination) | 80135 |  |  |
| ✅ | #7 pay 0.01 SOL to the look-alike: create + customer approves | 46786 |  |  |
| ✅ | #7 guard review (anyone can call) | 41217 |  |  |
| ✅ | #7 proposal status after review |  | Approved(349282) (expected Approved) |  |
| ✅ | #7 execute (looks like P, never paid) | 44340 | kova: execute blocked, reason 26 |  |
| ✅ | look-alike received nothing |  | 0.000 SOL |  |
| ✅ | #8 pay 0.01 SOL to an unrelated new address: create + customer approves | 49786 |  |  |
| ✅ | #8 guard review (anyone can call) | 41217 |  |  |
| ✅ | #8 proposal status after review |  | Approved(349282) (expected Approved) |  |
| ✅ | #8 execute (new but not a look-alike) | 79746 |  |  |

## 24. registered protocol withdrawal: amount read from the data, or proof every time

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 31077 |  |  |
| ✅ | #1 registered withdraw, amount 48 lamports: create + customer approves | 45783 |  |  |
| ✅ | #1 guard review (anyone can call) | 42855 |  |  |
| ✅ | #1 proposal status after review |  | Approved(349282) (expected Approved) |  |
| ✅ | #1 execute (small: no proof needed) | 67164 |  |  |
| ✅ | #2 registered withdraw, amount 0.808 SOL: create + customer approves | 42783 |  |  |
| ✅ | #2 guard review (anyone can call) | 42855 |  |  |
| ✅ | #2 proposal status after review |  | Approved(349282) (expected Approved) |  |
| ✅ | #2 execute (above the 0.2 SOL proof threshold) | 32810 | kova: execute blocked, reason 9 |  |
| ✅ | #3 registered WithdrawPnl-type call, no amount in the data: create + customer approves | 47223 |  |  |
| ✅ | #3 guard review (anyone can call) | 41359 |  |  |
| ✅ | #3 proposal status after review |  | Approved(349282) (expected Approved) |  |
| ✅ | #3 execute without proof (size unknown) | 32819 | kova: execute blocked, reason 9 |  |
| ✅ | #4 same protocol, an instruction that was not registered: create + customer approves | 53223 |  |  |
| ✅ | #4 guard review (anyone can call) | 39509 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(349282) (expected Rejected) |  |

## 25. griefing: a stranger calls review on a valid exit proposal during the wait

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 23146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 32078 |  |  |
| ✅ | #1 exit: guard out, customer back 1-of-1: config tx + customer approves | 39834 |  |  |
| ✅ | customer request_exit | 16876 |  |  |
| ✅ | #1 stranger calls review on the exit proposal (expects UseExitPath) | 19081 | InstructionError(0, Custom(6013)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177d |  |
| ✅ | #1 exit proposal must stay alive (not Rejected) |  | Active(349282) |  |
| ✅ | #1 exit after the delay | 48384 | kova: guard exited |  |
| ✅ | customer is back 1-of-1 |  | threshold 1 members 1 |  |
