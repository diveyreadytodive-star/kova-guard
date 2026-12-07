# KOVA live scenes — local LiteSVM (real Squads instructions)

chain: local LiteSVM · steps 169 · pass 169 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

- [0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard] multisig HFe8YYs3jWD9JnWUgfqkuHrgLVjhJd5T4mxwz8ie1XVY / vault CA53rCGeHJDoAs72BTgJ8v6UZSn8jvma4qeveSpCjayo / guard PDA w1SdL7xMcBChwb75wNdWpC7yt5S61f4pmrVUYUu72ug
- [4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later] approval for #4 signed now, before the proposal exists
- [8. large payment with a valid attester proof passes (M-PROOF)] skipped here: Ed25519 precompile not available in this local build (runs on devnet)
- [11. exit, phase 1: request and early attempts] exit proposals: bad #12, good #13
- [14. hidden instruction bundled with a normal payment] multisig 29Fpaj57MsjiHQtrz15Z1rcBiKPPVea7dHt2A4SXcnz7 / vault 34zRtWrnNqgmUskCzFNVE3U2BGYMgeicU6sQLrZWYf1w / guard PDA E1bdz4baMV5yZAbXyJqrzDssduyPsMJaV263WcVo6ie
- [18. proof misuse: other proposal, expired, too long-lived (M-PROOF)] skipped here: Ed25519 precompile not available in this local build (runs on devnet)
- [22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)] multisig 3N6BC4brcEDR8LxN9zdNnpFVx7gGpYLCGQbv2CKeMT1h / vault 26K5NKgcdGAuZDHHAE1mynF4sr7mzBj6wAQzHoXHVfqi / guard PDA FCBki4oNDEhWVm6Qid3uBRFHdPhK1rpGWeM2X1EVXQeZ
- [22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)] proof path skipped here (no Ed25519 precompile locally)
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] P 2YfF…X5Us = 2YfFyEgRmhn6YS4jTqX6YuYVoPfrA3tXPQbhMsMaX5Us
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] look-alike 2YfF…X5Us = 2YfFyEgRmhn6YS4jTqX6Yu1zoPfrA3tXPQbhMsMaX5Us
- [24. registered protocol withdrawal: amount read from the data, or proof every time] multisig HcVGvhBJp6KEpq9EfJfH4LoarseFjRRjvwnsopLs1Sjy / vault BPexxXbga1iMkQqB8adxuVsJjTyPLvwuXLiPu3pbWiW4 / guard PDA 6wMh5vwK9zygH44qSDvMYejs5g9A9X6YZpgVVhzDSVAa
- [24. registered protocol withdrawal: amount read from the data, or proof every time] proof path skipped here (no Ed25519 precompile locally)
- [25. griefing: a stranger calls review on a valid exit proposal during the wait] multisig EJen6exasKh4cmK5aZhFKckvvBK4TRi8VEhQS5CJMB2n / vault DZvnkguJYuKxqZBbdMvW1dFsw6JtRcB5TuK5eCWHdqFS / guard PDA XVis57BNvQdeK5yGAWsg8e4DLg6H8TatGCXWYsBYSzJ

## 0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B) | 17225 |  |  |

## 1. normal payment (0.05 SOL) passes review and execute

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #1 pay 0.05 SOL to A: create + customer approves | 54106 |  |  |
| ✅ | #1 guard review (anyone can call) | 38006 |  |  |
| ✅ | #1 proposal status after review |  | Approved(0) (expected Approved) |  |
| ✅ | #1 guard execute | 66555 |  |  |
| ✅ | A received 0.05 SOL |  | 0.050 SOL |  |

## 2. Kiln-type: stake withdraw authority change hidden in an approved proposal (M-AUTH)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | real stake account, staker + withdrawer = vault | 7716 |  |  |
| ✅ | #2 stake Authorize(withdrawer → attacker): create + customer approves | 45517 |  |  |
| ✅ | #2 guard review (anyone can call) | 31863 |  |  |
| ✅ | #2 proposal status after review |  | Rejected(0) (expected Rejected) |  |

## 3. owner phishing: system Assign of the vault to another program (M-OWNER)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #3 system Assign(vault → attacker program): create + customer approves | 51381 |  |  |
| ✅ | #3 guard review (anyone can call) | 36249 |  |  |
| ✅ | #3 proposal status after review |  | Rejected(0) (expected Rejected) |  |

## 4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | durable nonce account (authority = payer) | 300 |  |  |
| ✅ | #4 upgrade authority → attacker (created without approval): create | 38751 |  |  |
| ✅ | #4 pre-signed approval submitted later (lands) | 8364 |  |  |
| ✅ | #4 guard review (anyone can call) | 34841 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(5) (expected Rejected) |  |

## 5. config change adding an executor (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 add attacker with Execute: config tx + customer approves | 36678 |  |  |
| ✅ | #5 guard review (anyone can call) | 32743 |  |  |
| ✅ | #5 proposal status after review |  | Rejected(5) (expected Rejected) |  |

## 6. Binance-type: plain transfer to a new address without attester proof (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.3 SOL to a new address: create + customer approves | 43606 |  |  |
| ✅ | #6 guard review (anyone can call) | 33506 |  |  |
| ✅ | #6 proposal status after review |  | Approved(5) (expected Approved) |  |
| ✅ | #6 guard execute, no proof | 32449 | kova: execute blocked, reason 9 |  |
| ✅ | thief got nothing, vault unchanged |  | thief 0.000 SOL / vault 0.950 SOL → 0.950 SOL |  |

## 7. bypass: the customer member calls Squads execute directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 direct vault_transaction_execute by customer | 15961 | InstructionError(0, Custom(6004)) Program SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf failed: custom program error: 0x1774 |  |

## 9. rolling caps: new-destination cap and total cap (M-CAP)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.08 SOL to new B: create + customer approves | 45106 |  |  |
| ✅ | #7 guard review (anyone can call) | 32006 |  |  |
| ✅ | #7 proposal status after review |  | Approved(5) (expected Approved) |  |
| ✅ | #7 execute (new-dest total 0.13 ≤ 0.15) | 66819 |  |  |
| ✅ | #8 pay 0.05 SOL to new C: create + customer approves | 43606 |  |  |
| ✅ | #8 guard review (anyone can call) | 32006 |  |  |
| ✅ | #8 proposal status after review |  | Approved(5) (expected Approved) |  |
| ✅ | #8 execute (new-dest total would be 0.18 > 0.15) | 32530 | kova: execute blocked, reason 12 |  |
| ✅ | #9 pay 0.190 SOL to A (known): create + customer approves | 67606 |  |  |
| ✅ | #9 guard review (anyone can call) | 33506 |  |  |
| ✅ | #9 proposal status after review |  | Approved(5) (expected Approved) |  |
| ✅ | #9 execute (window total 320 / 500 mSOL) | 43900 |  |  |
| ✅ | #10 pay 0.190 SOL to A (known): create + customer approves | 43618 |  |  |
| ✅ | #10 guard review (anyone can call) | 32006 |  |  |
| ✅ | #10 proposal status after review |  | Approved(5) (expected Approved) |  |
| ✅ | #10 execute (window total 510 / 500 mSOL) | 20988 | kova: execute blocked, reason 11 |  |

## 10. loosening the policy waits; Delay mode holds, then releases

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer set_policy(auth response Reject → Delay) = loosening | 8441 |  |  |
| ✅ | apply_policy right away (expects HoldNotElapsed) | 5470 | InstructionError(0, Custom(6009)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 |  |
| ✅ | apply_policy after the delay | 7264 |  |  |
| ✅ | #11 stake Authorize(withdrawer → new key), now in Delay mode: create + customer approves | 48529 |  |  |
| ✅ | #11 guard review (anyone can call) | 34907 |  |  |
| ✅ | #11 proposal status after review |  | Approved(70) (expected Approved) |  |
| ✅ | #11 execute immediately (expects hold) | 18974 | kova: execute blocked, reason 13 |  |
| ✅ | #11 execute after the hold | 54538 |  |  |
| ✅ | stake withdrawer changed only after the hold |  | EVKuXbYLfB72gKk1TWTvFZa1k5US1avbXq41C7wiFooV |  |

## 11. exit, phase 1: request and early attempts

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #12 bad exit shape (guard out, nobody can execute): config tx + customer approves | 38060 |  |  |
| ✅ | #13 exit: guard out, customer back 1-of-1: config tx + customer approves | 39666 |  |  |
| ✅ | #13 exit before any request (expects ExitNotReady) | 9650 | InstructionError(0, Custom(6011)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b |  |
| ✅ | customer request_exit (86400 s exit clock starts, event emitted) | 7331 |  |  |
| ✅ | #13 exit right after the request (expects ExitNotReady) | 9652 | InstructionError(0, Custom(6011)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b |  |

## 12. exit, phase 2: after the delay anyone can finish it

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #12 bad shape (expects ExitInvalid) | 11401 | InstructionError(0, Custom(6012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177c |  |
| ✅ | #13 exit by an unrelated payer | 43047 | kova: guard exited |  |
| ✅ | multisig is customer-only 1-of-1 |  | before threshold 2 members [6, 3] → after threshold 1 members [7] |  |
| ✅ | #14 customer pays 0.01 SOL alone: create + customer approves | 50196 |  |  |
| ✅ | #14 customer executes directly (guard gone) | 19889 |  |  |
| ✅ | payment landed without the guard |  | 0.010 SOL |  |

## 13. install is refused unless the guard is really required

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig: customer also has Execute (could run proposals alone) | 15688 |  |  |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 18747 | InstructionError(0, Custom(6000)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 |  |
| ✅ | Squads multisig: threshold 1 (customer alone reaches it) | 15496 |  |  |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 12819 | InstructionError(0, Custom(6000)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 |  |

## 14. hidden instruction bundled with a normal payment

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20338 |  |  |
| ✅ | KOVA initialize (checks structure B) | 14225 |  |  |
| ✅ | #1 pay 0.01 SOL + stake Authorize in one proposal: create + customer approves | 54598 |  |  |
| ✅ | #1 guard review (anyone can call) | 34131 |  |  |
| ✅ | #1 proposal status after review |  | Rejected(86536) (expected Rejected) |  |
| ✅ | #1 execute the rejected proposal (expects NotApproved) | 14466 | InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |

## 15. fail-closed: calls the guard cannot interpret are rejected

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #2 unknown program (Memo) signed by the vault: create + customer approves | 48247 |  |  |
| ✅ | #2 guard review (anyone can call) | 31747 |  |  |
| ✅ | #2 proposal status after review |  | Rejected(86536) (expected Rejected) |  |
| ✅ | #3 vault calls the KOVA guard itself: create + customer approves | 56572 |  |  |
| ✅ | #3 guard review (anyone can call) | 33286 |  |  |
| ✅ | #3 proposal status after review |  | Rejected(86536) (expected Rejected) |  |
| ✅ | #4 vault calls Squads (votes on a proposal): create + customer approves | 51425 |  |  |
| ✅ | #4 guard review (anyone can call) | 31845 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(86536) (expected Rejected) |  |

## 16. config: guard removal outside the exit path, spending limit (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 remove guard + threshold 1 (normal path): config tx + customer approves | 41720 |  |  |
| ✅ | #5 review on a guard-removal proposal (expects UseExitPath) | 16441 | InstructionError(0, Custom(6013)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177d |  |
| ✅ | #5 still Active, nothing executable |  | Active(86536) |  |
| ✅ | #6 add a 1 SOL spending limit (bypasses votes): config tx + customer approves | 38789 |  |  |
| ✅ | #6 guard review (anyone can call) | 32981 |  |  |
| ✅ | #6 proposal status after review |  | Rejected(86536) (expected Rejected) |  |

## 17. execute without a guard review

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.01 SOL to A: create + customer approves | 49606 |  |  |
| ✅ | #7 execute before review (no review record) | 6802 | InstructionError(0, Custom(3012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0xbc4 |  |
| ✅ | #7 guard review (anyone can call) | 36506 |  |  |
| ✅ | #7 proposal status after review |  | Approved(86536) (expected Approved) |  |
| ✅ | #7 execute after review | 66920 |  |  |

## 19. policy authority: only the customer, never below floors, tightening is instant

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | attacker key calls set_policy (expects has_one violation) | 5386 | InstructionError(0, Custom(2001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 |  |
| ✅ | attacker key calls request_exit | 5190 | InstructionError(0, Custom(2001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 |  |
| ✅ | customer sets delay 59 s (below the 60 s floor) | 5628 | InstructionError(0, Custom(6001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1771 |  |
| ✅ | customer tightens the cap to 0.05 SOL / h (applies at once) | 7475 |  |  |
| ✅ | #8 pay 0.06 SOL to A: create + customer approves | 48106 |  |  |
| ✅ | #8 guard review (anyone can call) | 33506 |  |  |
| ✅ | #8 proposal status after review |  | Approved(86536) (expected Approved) |  |
| ✅ | #8 execute right after tightening | 20979 | kova: execute blocked, reason 11 |  |

## 20. Observe mode records instead of blocking (after the loosening delay)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer switches M-CAP to Observe (loosening, waits) | 8433 |  |  |
| ✅ | #8 execute before the change applies | 21881 | kova: execute blocked, reason 11 |  |
| ✅ | apply_policy (anyone) | 7264 |  |  |
| ✅ | #8 execute in Observe mode (over cap, recorded) | 44080 |  |  |
| ✅ | payment went through; the over-cap reason is recorded in the event |  | 0.060 SOL |  |

## 21. an exit request can be cancelled

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #9 exit: guard out, customer back 1-of-1: config tx + customer approves | 39654 |  |  |
| ✅ | customer request_exit | 7331 |  |  |
| ✅ | second request_exit (expects ExitAlreadyRequested) | 5354 | InstructionError(0, Custom(6010)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177a |  |
| ✅ | customer cancel_exit | 7122 |  |  |
| ✅ | #9 exit after cancel (expects ExitNotReady) | 9650 | InstructionError(0, Custom(6011)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b |  |

## 22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B) | 17231 |  |  |
| ✅ | test mint (6 decimals) + vault token account + 1,000 tokens + recipient account | 39508 |  |  |
| ✅ | #1 TransferChecked 100 tokens to a new token account: create + customer approves | 47956 |  |  |
| ✅ | #1 guard review (anyone can call) | 32069 |  |  |
| ✅ | #1 proposal status after review |  | Approved(173002) (expected Approved) |  |
| ✅ | #1 execute without proof (new token account) | 33145 | kova: execute blocked, reason 25 |  |
| ✅ | #2 Approve(attacker, u64::MAX) on the vault token account: create + customer approves | 44105 |  |  |
| ✅ | #2 guard review (anyone can call) | 36292 |  |  |
| ✅ | #2 proposal status after review |  | Rejected(173002) (expected Rejected) |  |
| ✅ | #3 SetAuthority(AccountOwner → attacker): create + customer approves | 44922 |  |  |
| ✅ | #3 guard review (anyone can call) | 31749 |  |  |
| ✅ | #3 proposal status after review |  | Rejected(173002) (expected Rejected) |  |
| ✅ | #4 CloseAccount sending rent to attacker: create + customer approves | 48499 |  |  |
| ✅ | #4 guard review (anyone can call) | 31806 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(173002) (expected Rejected) |  |
| ✅ | #5 MintTo attacker (vault as mint authority, Cashio/Wormhole shape): create + customer approves | 48605 |  |  |
| ✅ | #5 guard review (anyone can call) | 36296 |  |  |
| ✅ | #5 proposal status after review |  | Rejected(173002) (expected Rejected) |  |

## 23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.01 SOL to partner P: create + customer approves | 43786 |  |  |
| ✅ | #6 guard review (anyone can call) | 33395 |  |  |
| ✅ | #6 proposal status after review |  | Approved(173002) (expected Approved) |  |
| ✅ | #6 execute (P becomes a known destination) | 66412 |  |  |
| ✅ | #7 pay 0.01 SOL to the look-alike: create + customer approves | 43786 |  |  |
| ✅ | #7 guard review (anyone can call) | 31895 |  |  |
| ✅ | #7 proposal status after review |  | Approved(173002) (expected Approved) |  |
| ✅ | #7 execute (looks like P, never paid) | 32194 | kova: execute blocked, reason 26 |  |
| ✅ | look-alike received nothing |  | 0.000 SOL |  |
| ✅ | #8 pay 0.01 SOL to an unrelated new address: create + customer approves | 49786 |  |  |
| ✅ | #8 guard review (anyone can call) | 33395 |  |  |
| ✅ | #8 proposal status after review |  | Approved(173002) (expected Approved) |  |
| ✅ | #8 execute (new but not a look-alike) | 66925 |  |  |

## 24. registered protocol withdrawal: amount read from the data, or proof every time

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B) | 19001 |  |  |
| ✅ | #1 registered withdraw, amount 48 lamports: create + customer approves | 51783 |  |  |
| ✅ | #1 guard review (anyone can call) | 33523 |  |  |
| ✅ | #1 proposal status after review |  | Approved(173002) (expected Approved) |  |
| ✅ | #1 execute (small: no proof needed) | 65715 |  |  |
| ✅ | #2 registered withdraw, amount 0.808 SOL: create + customer approves | 54783 |  |  |
| ✅ | #2 guard review (anyone can call) | 35023 |  |  |
| ✅ | #2 proposal status after review |  | Approved(173002) (expected Approved) |  |
| ✅ | #2 execute (above the 0.2 SOL proof threshold) | 20912 | kova: execute blocked, reason 9 |  |
| ✅ | #3 registered WithdrawPnl-type call, no amount in the data: create + customer approves | 50223 |  |  |
| ✅ | #3 guard review (anyone can call) | 32027 |  |  |
| ✅ | #3 proposal status after review |  | Approved(173002) (expected Approved) |  |
| ✅ | #3 execute without proof (size unknown) | 20927 | kova: execute blocked, reason 9 |  |
| ✅ | #4 same protocol, an instruction that was not registered: create + customer approves | 47223 |  |  |
| ✅ | #4 guard review (anyone can call) | 31824 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(173002) (expected Rejected) |  |

## 25. griefing: a stranger calls review on a valid exit proposal during the wait

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B) | 18725 |  |  |
| ✅ | #1 exit: guard out, customer back 1-of-1: config tx + customer approves | 39654 |  |  |
| ✅ | customer request_exit | 7331 |  |  |
| ✅ | #1 stranger calls review on the exit proposal (expects UseExitPath) | 16586 | InstructionError(0, Custom(6013)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177d |  |
| ✅ | #1 exit proposal must stay alive (not Rejected) |  | Active(173002) |  |
| ✅ | #1 exit after the delay | 43047 | kova: guard exited |  |
| ✅ | customer is back 1-of-1 |  | threshold 1 members 1 |  |
