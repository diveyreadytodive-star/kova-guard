# KOVA live scenes — local LiteSVM (real Squads instructions)

chain: local LiteSVM · steps 169 · pass 169 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

- [0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard] multisig 4fH17A24u5XATGHMrWoCNEw4gR2gqv7SVQTCWNQETzvM / vault 8qHxXtDnCJhP4unzWJdBLN1WcDpsTdQr8J9b6AgMZbQh / guard PDA DtRDPLapW7RT1ZuPcn8WXeH98YApc26xqTkaK9dwFMFz
- [4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later] approval for #4 signed now, before the proposal exists
- [8. large payment with a valid attester proof passes (M-PROOF)] skipped here: Ed25519 precompile not available in this local build (runs on devnet)
- [11. exit, phase 1: request and early attempts] exit proposals: bad #12, good #13
- [14. hidden instruction bundled with a normal payment] multisig J9dEpoii9ygzrxY3zkrzYAxXSJN88o6v2naEUZBfKNf7 / vault CSRjZ7M4hSY37zqZrUNeeZ6WpnVxbhHpb4bqsJW9sgU5 / guard PDA HUdvc3adCEb8yx2pA5RwJKWSmJQ1RUL9AyvK6Q74BH4r
- [18. proof misuse: other proposal, expired, too long-lived (M-PROOF)] skipped here: Ed25519 precompile not available in this local build (runs on devnet)
- [22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)] multisig J6P2QFU2K4PmPQxNR7VMYPii86Q3QuZzBtvSUcfcQ7zk / vault GbCAUTCDCfjxCjUhnQoDmhuznDstwoFJMK55bxMWdJuK / guard PDA 6nZQ12iLQV5WmLArob1oaUjABX7NuPaDyZCLqFrbEPW6
- [22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)] proof path skipped here (no Ed25519 precompile locally)
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] P 81qY…FHn3 = 81qYv63okVWc5RvFiPYP4bkyxrAAXnAeBnraCUgUFHn3
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] look-alike 81qY…FHn3 = 81qYv63okVWc5RvFiPYP4b1zxrAAXnAeBnraCUgUFHn3
- [24. registered protocol withdrawal: amount read from the data, or proof every time] multisig 9uJ9pbQvzQ4aKhfxgCYaJbN5ikeNSoxoDFWoWygTQoUA / vault 2DAfPBcSJa3N3m1r8fy2g8SsfmCGwx9CebEGagBDHb3o / guard PDA wNbeFjy5DSBRBHWdJWSRNomm99nGyWDDMX8Xy5cSQ1j
- [24. registered protocol withdrawal: amount read from the data, or proof every time] proof path skipped here (no Ed25519 precompile locally)
- [25. griefing: a stranger calls review on a valid exit proposal during the wait] multisig A3aMqKikCTYTMSe6kCLGTArxJVHowHSgL2GSMjKfc4fS / vault AyXV9mEAYeTq7Qp8GSbp3hYVz4uGjaGW2d7caYNXWt2Y / guard PDA FkHRkqcv1NTGZYXJeJNWbAH6ycP7hWkvTXmqNAwAfKtr

## 0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B) | 20285 |  |  |

## 1. normal payment (0.05 SOL) passes review and execute

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #1 pay 0.05 SOL to A: create + customer approves | 43786 |  |  |
| ✅ | #1 guard review (anyone can call) | 33603 |  |  |
| ✅ | #1 proposal status after review |  | Approved(0) (expected Approved) |  |
| ✅ | #1 guard execute | 68701 |  |  |
| ✅ | A received 0.05 SOL |  | 0.050 SOL |  |

## 2. Kiln-type: stake withdraw authority change hidden in an approved proposal (M-AUTH)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | real stake account, staker + withdrawer = vault | 7716 |  |  |
| ✅ | #2 stake Authorize(withdrawer → attacker): create + customer approves | 47197 |  |  |
| ✅ | #2 guard review (anyone can call) | 31838 |  |  |
| ✅ | #2 proposal status after review |  | Rejected(0) (expected Rejected) |  |

## 3. owner phishing: system Assign of the vault to another program (M-OWNER)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #3 system Assign(vault → attacker program): create + customer approves | 42561 |  |  |
| ✅ | #3 guard review (anyone can call) | 33224 |  |  |
| ✅ | #3 proposal status after review |  | Rejected(0) (expected Rejected) |  |

## 4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | durable nonce account (authority = payer) | 300 |  |  |
| ✅ | #4 upgrade authority → attacker (created without approval): create | 40371 |  |  |
| ✅ | #4 pre-signed approval submitted later (lands) | 8424 |  |  |
| ✅ | #4 guard review (anyone can call) | 31816 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(5) (expected Rejected) |  |

## 5. config change adding an executor (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 add attacker with Execute: config tx + customer approves | 38358 |  |  |
| ✅ | #5 guard review (anyone can call) | 32723 |  |  |
| ✅ | #5 proposal status after review |  | Rejected(5) (expected Rejected) |  |

## 6. Binance-type: plain transfer to a new address without attester proof (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.3 SOL to a new address: create + customer approves | 43786 |  |  |
| ✅ | #6 guard review (anyone can call) | 33603 |  |  |
| ✅ | #6 proposal status after review |  | Approved(5) (expected Approved) |  |
| ✅ | #6 guard execute, no proof | 34321 | kova: execute blocked, reason 9 |  |
| ✅ | thief got nothing, vault unchanged |  | thief 0.000 SOL / vault 0.950 SOL → 0.950 SOL |  |

## 7. bypass: the customer member calls Squads execute directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 direct vault_transaction_execute by customer | 16021 | InstructionError(0, Custom(6004)) Program SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf failed: custom program error: 0x1774 |  |

## 9. rolling caps: new-destination cap and total cap (M-CAP)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.08 SOL to new B: create + customer approves | 46786 |  |  |
| ✅ | #7 guard review (anyone can call) | 35103 |  |  |
| ✅ | #7 proposal status after review |  | Approved(5) (expected Approved) |  |
| ✅ | #7 execute (new-dest total 0.13 ≤ 0.15) | 68726 |  |  |
| ✅ | #8 pay 0.05 SOL to new C: create + customer approves | 46786 |  |  |
| ✅ | #8 guard review (anyone can call) | 33603 |  |  |
| ✅ | #8 proposal status after review |  | Approved(5) (expected Approved) |  |
| ✅ | #8 execute (new-dest total would be 0.18 > 0.15) | 34448 | kova: execute blocked, reason 12 |  |
| ✅ | #9 pay 0.190 SOL to A (known): create + customer approves | 45286 |  |  |
| ✅ | #9 guard review (anyone can call) | 35103 |  |  |
| ✅ | #9 proposal status after review |  | Approved(5) (expected Approved) |  |
| ✅ | #9 execute (window total 320 / 500 mSOL) | 45695 |  |  |
| ✅ | #10 pay 0.190 SOL to A (known): create + customer approves | 43798 |  |  |
| ✅ | #10 guard review (anyone can call) | 33603 |  |  |
| ✅ | #10 proposal status after review |  | Approved(5) (expected Approved) |  |
| ✅ | #10 execute (window total 510 / 500 mSOL) | 22765 | kova: execute blocked, reason 11 |  |

## 10. loosening the policy waits; Delay mode holds, then releases

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer set_policy(auth response Reject → Delay) = loosening | 8468 |  |  |
| ✅ | apply_policy right away (expects HoldNotElapsed) | 5490 | InstructionError(0, Custom(6009)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 |  |
| ✅ | apply_policy after the delay | 7326 |  |  |
| ✅ | #11 stake Authorize(withdrawer → new key), now in Delay mode: create + customer approves | 47209 |  |  |
| ✅ | #11 guard review (anyone can call) | 35004 |  |  |
| ✅ | #11 proposal status after review |  | Approved(70) (expected Approved) |  |
| ✅ | #11 execute immediately (expects hold) | 20719 | kova: execute blocked, reason 13 |  |
| ✅ | #11 execute after the hold | 56286 |  |  |
| ✅ | stake withdrawer changed only after the hold |  | HzrdB6dPjKbd6BpV3prb6XFC8SZTwAegmvpK8JeS6Wq |  |

## 11. exit, phase 1: request and early attempts

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #12 bad exit shape (guard out, nobody can execute): config tx + customer approves | 39740 |  |  |
| ✅ | #13 exit: guard out, customer back 1-of-1: config tx + customer approves | 44346 |  |  |
| ✅ | #13 exit before any request (expects ExitNotReady) | 9638 | InstructionError(0, Custom(6011)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b |  |
| ✅ | customer request_exit (86400 s exit clock starts, event emitted) | 7361 |  |  |
| ✅ | #13 exit right after the request (expects ExitNotReady) | 9640 | InstructionError(0, Custom(6011)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b |  |

## 12. exit, phase 2: after the delay anyone can finish it

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #12 bad shape (expects ExitInvalid) | 11377 | InstructionError(0, Custom(6012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177c |  |
| ✅ | #13 exit by an unrelated payer | 42819 | kova: guard exited |  |
| ✅ | multisig is customer-only 1-of-1 |  | before threshold 2 members [3, 6] → after threshold 1 members [7] |  |
| ✅ | #14 customer pays 0.01 SOL alone: create + customer approves | 45696 |  |  |
| ✅ | #14 customer executes directly (guard gone) | 19889 |  |  |
| ✅ | payment landed without the guard |  | 0.010 SOL |  |

## 13. install is refused unless the guard is really required

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig: customer also has Execute (could run proposals alone) | 19996 |  |  |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 14238 | InstructionError(0, Custom(6000)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 |  |
| ✅ | Squads multisig: threshold 1 (customer alone reaches it) | 15496 |  |  |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 15816 | InstructionError(0, Custom(6000)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 |  |

## 14. hidden instruction bundled with a normal payment

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B) | 17285 |  |  |
| ✅ | #1 pay 0.01 SOL + stake Authorize in one proposal: create + customer approves | 53278 |  |  |
| ✅ | #1 guard review (anyone can call) | 35606 |  |  |
| ✅ | #1 proposal status after review |  | Rejected(86536) (expected Rejected) |  |
| ✅ | #1 execute the rejected proposal (expects NotApproved) | 14488 | InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |

## 15. fail-closed: calls the guard cannot interpret are rejected

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #2 unknown program (Memo) signed by the vault: create + customer approves | 49927 |  |  |
| ✅ | #2 guard review (anyone can call) | 34722 |  |  |
| ✅ | #2 proposal status after review |  | Rejected(86536) (expected Rejected) |  |
| ✅ | #3 vault calls the KOVA guard itself: create + customer approves | 47752 |  |  |
| ✅ | #3 guard review (anyone can call) | 31761 |  |  |
| ✅ | #3 proposal status after review |  | Rejected(86536) (expected Rejected) |  |
| ✅ | #4 vault calls Squads (votes on a proposal): create + customer approves | 47105 |  |  |
| ✅ | #4 guard review (anyone can call) | 31820 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(86536) (expected Rejected) |  |

## 16. config: guard removal outside the exit path, spending limit (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 remove guard + threshold 1 (normal path): config tx + customer approves | 37400 |  |  |
| ✅ | #5 review on a guard-removal proposal (expects UseExitPath) | 16424 | InstructionError(0, Custom(6013)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177d |  |
| ✅ | #5 still Active, nothing executable |  | Active(86536) |  |
| ✅ | #6 add a 1 SOL spending limit (bypasses votes): config tx + customer approves | 40469 |  |  |
| ✅ | #6 guard review (anyone can call) | 32961 |  |  |
| ✅ | #6 proposal status after review |  | Rejected(86536) (expected Rejected) |  |

## 17. execute without a guard review

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.01 SOL to A: create + customer approves | 58786 |  |  |
| ✅ | #7 execute before review (no review record) | 6841 | InstructionError(0, Custom(3012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0xbc4 |  |
| ✅ | #7 guard review (anyone can call) | 33603 |  |  |
| ✅ | #7 proposal status after review |  | Approved(86536) (expected Approved) |  |
| ✅ | #7 execute after review | 68955 |  |  |

## 19. policy authority: only the customer, never below floors, tightening is instant

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | attacker key calls set_policy (expects has_one violation) | 5450 | InstructionError(0, Custom(2001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 |  |
| ✅ | attacker key calls request_exit | 5254 | InstructionError(0, Custom(2001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 |  |
| ✅ | customer sets delay 59 s (below the 60 s floor) | 5610 | InstructionError(0, Custom(6001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1771 |  |
| ✅ | customer tightens the cap to 0.05 SOL / h (applies at once) | 7501 |  |  |
| ✅ | #8 pay 0.06 SOL to A: create + customer approves | 51286 |  |  |
| ✅ | #8 guard review (anyone can call) | 33603 |  |  |
| ✅ | #8 proposal status after review |  | Approved(86536) (expected Approved) |  |
| ✅ | #8 execute right after tightening | 22756 | kova: execute blocked, reason 11 |  |

## 20. Observe mode records instead of blocking (after the loosening delay)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer switches M-CAP to Observe (loosening, waits) | 8460 |  |  |
| ✅ | #8 execute before the change applies | 23658 | kova: execute blocked, reason 11 |  |
| ✅ | apply_policy (anyone) | 7326 |  |  |
| ✅ | #8 execute in Observe mode (over cap, recorded) | 45874 |  |  |
| ✅ | payment went through; the over-cap reason is recorded in the event |  | 0.060 SOL |  |

## 21. an exit request can be cancelled

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #9 exit: guard out, customer back 1-of-1: config tx + customer approves | 44334 |  |  |
| ✅ | customer request_exit | 7361 |  |  |
| ✅ | second request_exit (expects ExitAlreadyRequested) | 5340 | InstructionError(0, Custom(6010)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177a |  |
| ✅ | customer cancel_exit | 7149 |  |  |
| ✅ | #9 exit after cancel (expects ExitNotReady) | 9638 | InstructionError(0, Custom(6011)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b |  |

## 22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B) | 14285 |  |  |
| ✅ | test mint (6 decimals) + vault token account + 1,000 tokens + recipient account | 33508 |  |  |
| ✅ | #1 TransferChecked 100 tokens to a new token account: create + customer approves | 44956 |  |  |
| ✅ | #1 guard review (anyone can call) | 35277 |  |  |
| ✅ | #1 proposal status after review |  | Approved(173002) (expected Approved) |  |
| ✅ | #1 execute without proof (new token account) | 35259 | kova: execute blocked, reason 25 |  |
| ✅ | #2 Approve(attacker, u64::MAX) on the vault token account: create + customer approves | 45605 |  |  |
| ✅ | #2 guard review (anyone can call) | 34826 |  |  |
| ✅ | #2 proposal status after review |  | Rejected(173002) (expected Rejected) |  |
| ✅ | #3 SetAuthority(AccountOwner → attacker): create + customer approves | 43422 |  |  |
| ✅ | #3 guard review (anyone can call) | 36283 |  |  |
| ✅ | #3 proposal status after review |  | Rejected(173002) (expected Rejected) |  |
| ✅ | #4 CloseAccount sending rent to attacker: create + customer approves | 48499 |  |  |
| ✅ | #4 guard review (anyone can call) | 34840 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(173002) (expected Rejected) |  |
| ✅ | #5 MintTo attacker (vault as mint authority, Cashio/Wormhole shape): create + customer approves | 47105 |  |  |
| ✅ | #5 guard review (anyone can call) | 31830 |  |  |
| ✅ | #5 proposal status after review |  | Rejected(173002) (expected Rejected) |  |

## 23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.01 SOL to partner P: create + customer approves | 55786 |  |  |
| ✅ | #6 guard review (anyone can call) | 39603 |  |  |
| ✅ | #6 proposal status after review |  | Approved(173002) (expected Approved) |  |
| ✅ | #6 execute (P becomes a known destination) | 68787 |  |  |
| ✅ | #7 pay 0.01 SOL to the look-alike: create + customer approves | 43786 |  |  |
| ✅ | #7 guard review (anyone can call) | 33603 |  |  |
| ✅ | #7 proposal status after review |  | Approved(173002) (expected Approved) |  |
| ✅ | #7 execute (looks like P, never paid) | 34218 | kova: execute blocked, reason 26 |  |
| ✅ | look-alike received nothing |  | 0.000 SOL |  |
| ✅ | #8 pay 0.01 SOL to an unrelated new address: create + customer approves | 43786 |  |  |
| ✅ | #8 guard review (anyone can call) | 33603 |  |  |
| ✅ | #8 proposal status after review |  | Approved(173002) (expected Approved) |  |
| ✅ | #8 execute (new but not a look-alike) | 68976 |  |  |

## 24. registered protocol withdrawal: amount read from the data, or proof every time

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B) | 16050 |  |  |
| ✅ | #1 registered withdraw, amount 48 lamports: create + customer approves | 51603 |  |  |
| ✅ | #1 guard review (anyone can call) | 33842 |  |  |
| ✅ | #1 proposal status after review |  | Approved(173002) (expected Approved) |  |
| ✅ | #1 execute (small: no proof needed) | 67367 |  |  |
| ✅ | #2 registered withdraw, amount 0.808 SOL: create + customer approves | 53103 |  |  |
| ✅ | #2 guard review (anyone can call) | 35342 |  |  |
| ✅ | #2 proposal status after review |  | Approved(173002) (expected Approved) |  |
| ✅ | #2 execute (above the 0.2 SOL proof threshold) | 22674 | kova: execute blocked, reason 9 |  |
| ✅ | #3 registered WithdrawPnl-type call, no amount in the data: create + customer approves | 51543 |  |  |
| ✅ | #3 guard review (anyone can call) | 33846 |  |  |
| ✅ | #3 proposal status after review |  | Approved(173002) (expected Approved) |  |
| ✅ | #3 execute without proof (size unknown) | 22689 | kova: execute blocked, reason 9 |  |
| ✅ | #4 same protocol, an instruction that was not registered: create + customer approves | 47043 |  |  |
| ✅ | #4 guard review (anyone can call) | 31917 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(173002) (expected Rejected) |  |

## 25. griefing: a stranger calls review on a valid exit proposal during the wait

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B) | 20279 |  |  |
| ✅ | #1 exit: guard out, customer back 1-of-1: config tx + customer approves | 42654 |  |  |
| ✅ | customer request_exit | 7361 |  |  |
| ✅ | #1 stranger calls review on the exit proposal (expects UseExitPath) | 16569 | InstructionError(0, Custom(6013)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177d |  |
| ✅ | #1 exit proposal must stay alive (not Rejected) |  | Active(173002) |  |
| ✅ | #1 exit after the delay | 43081 | kova: guard exited |  |
| ✅ | customer is back 1-of-1 |  | threshold 1 members 1 |  |
