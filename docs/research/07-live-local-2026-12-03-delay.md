# KOVA live scenes — local LiteSVM (real Squads instructions)

chain: local LiteSVM · steps 173 · pass 173 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

- [0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard] multisig 6rkpzBz9GzncwHpSKaKmkm1Lzc3mVwp772HXMjenqCFd / vault 9KPBjH4rbDax7mbmMGYFCS8B2uYzGK7DuH9R48A6ozj3 / guard PDA FszWCmb8v7dM1NhkCHMAXtf4WPtwgduUuAp1ySK3m6rM
- [4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later] approval for #4 signed now, before the proposal exists
- [8. large payment with a valid attester proof passes (M-PROOF)] skipped here: Ed25519 precompile not available in this local build (runs on devnet)
- [11. exit, phase 1: request and early attempts] exit proposals: bad #13, good #14
- [14. hidden instruction bundled with a normal payment] multisig 4suM5XcTsoZmu4H1BfM6LJMkrRkMGHgUrF2N88TsVddy / vault BdruXHJoEmqxTPgsZWggmsTs7PnNnPzhKjgHw2UJ5jv9 / guard PDA Cp7jrM5nJrmU8FeYSiCtr1UvzwjvT5d8EU3wmia8zQJ5
- [18. proof misuse: other proposal, expired, too long-lived (M-PROOF)] skipped here: Ed25519 precompile not available in this local build (runs on devnet)
- [22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)] multisig EohQZbuh1fmRMQSvKaNrESJ246sAZqGNFMtRH2NNW1iw / vault DWufTS47GwCiFwGXRewC2QQxPnja9a8B2hfG4YLogMji / guard PDA UQnRHTjfcpP17rmTs2JAc9rUDCm7gyS6gjQHMwxptP2
- [22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)] proof path skipped here (no Ed25519 precompile locally)
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] P HEj8…g3Wx = HEj87c14WZKtdGgHRjnxD8mjLNEzKJiHxNN1RdLjg3Wx
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] look-alike HEj8…g3Wx = HEj87c14WZKtdGgHRjnxD81zLNEzKJiHxNN1RdLjg3Wx
- [24. registered protocol withdrawal: amount read from the data, or proof every time] multisig 72Rk1VXNBEF7vwRiYGcCvbwusb4hb6h2YFtT6CQ3BCaf / vault AXnnkbHDD6gaLs2NhhJLAmM7zV5N6TSTEC42AspAb7Gt / guard PDA DGfEu3Tq5nRjXjV1EbXtsm12z4w31hnBF7BtP3dHYAWo
- [24. registered protocol withdrawal: amount read from the data, or proof every time] proof path skipped here (no Ed25519 precompile locally)
- [25. griefing: a stranger calls review on a valid exit proposal during the wait] multisig 2a9jFMFUejdrCviCkD1oY5zyD3LrpKDMHTxYvSGBit4e / vault HXXLzpvE1yHM52ucRiVHyV9fNsPKPK7nsJzYL4qy6Anh / guard PDA DmFrSoR33WP7Wf4nV8f2necySZeRcmyfBdzmmUHS9Fex

## 0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 24646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |

## 1. normal payment (0.05 SOL) passes review and execute

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #1 pay 0.05 SOL to A: create + customer approves | 46786 |  |  |
| ✅ | #1 guard review (anyone can call) | 44373 |  |  |
| ✅ | #1 proposal status after review |  | Approved(0) (expected Approved) |  |
| ✅ | #1 guard execute | 73985 |  |  |
| ✅ | A received 0.05 SOL |  | 0.050 SOL |  |

## 2. Kiln-type: stake withdraw authority change hidden in an approved proposal (M-AUTH)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | real stake account, staker + withdrawer = vault | 7716 |  |  |
| ✅ | #2 stake Authorize(withdrawer → attacker): create + customer approves | 44197 |  |  |
| ✅ | #2 guard review (anyone can call) | 39603 |  |  |
| ✅ | #2 proposal status after review |  | Rejected(0) (expected Rejected) |  |

## 3. owner phishing: system Assign of the vault to another program (M-OWNER)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #3 system Assign(vault → attacker program): create + customer approves | 45561 |  |  |
| ✅ | #3 guard review (anyone can call) | 42495 |  |  |
| ✅ | #3 proposal status after review |  | Rejected(0) (expected Rejected) |  |

## 4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | durable nonce account (authority = payer) | 300 |  |  |
| ✅ | #4 upgrade authority → attacker (created without approval): create | 41871 |  |  |
| ✅ | #4 pre-signed approval submitted later (lands) | 8424 |  |  |
| ✅ | #4 guard review (anyone can call) | 38085 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(5) (expected Rejected) |  |

## 5. config change adding an executor (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 add attacker with Execute: config tx + customer approves | 36858 |  |  |
| ✅ | #5 guard review (anyone can call) | 40609 |  |  |
| ✅ | #5 proposal status after review |  | Rejected(5) (expected Rejected) |  |

## 6. Binance-type: plain transfer to a new address without attester proof (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.3 SOL to a new address: create + customer approves | 43786 |  |  |
| ✅ | #6 guard review (anyone can call) | 41373 |  |  |
| ✅ | #6 proposal status after review |  | Approved(5) (expected Approved) |  |
| ✅ | #6 guard execute, no proof | 39311 | kova: execute blocked, reason 9 |  |
| ✅ | thief got nothing, vault unchanged |  | thief 0.000 SOL / vault 0.950 SOL → 0.950 SOL |  |

## 7. bypass: the customer member calls Squads execute directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 direct vault_transaction_execute by customer | 16021 | InstructionError(0, Custom(6004)) Program SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf failed: custom program error: 0x1774 |  |

## 9. rolling caps: new-destination cap and total cap (M-CAP)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.08 SOL to new B: create + customer approves | 45286 |  |  |
| ✅ | #7 guard review (anyone can call) | 39873 |  |  |
| ✅ | #7 proposal status after review |  | Approved(5) (expected Approved) |  |
| ✅ | #7 execute (new-dest total 0.13 ≤ 0.15) | 73898 |  |  |
| ✅ | #8 pay 0.05 SOL to new C: create + customer approves | 43786 |  |  |
| ✅ | #8 guard review (anyone can call) | 41373 |  |  |
| ✅ | #8 proposal status after review |  | Approved(5) (expected Approved) |  |
| ✅ | #8 execute (new-dest total would be 0.18 > 0.15) | 39533 | kova: execute blocked, reason 12 |  |
| ✅ | #9 pay 0.190 SOL to A (known): create + customer approves | 43786 |  |  |
| ✅ | #9 guard review (anyone can call) | 45873 |  |  |
| ✅ | #9 proposal status after review |  | Approved(3605) (expected Approved) |  |
| ✅ | #9 execute (window total 190 / 500 mSOL) | 50324 |  |  |
| ✅ | #10 pay 0.190 SOL to A (known): create + customer approves | 45298 |  |  |
| ✅ | #10 guard review (anyone can call) | 42873 |  |  |
| ✅ | #10 proposal status after review |  | Approved(3605) (expected Approved) |  |
| ✅ | #10 execute (window total 380 / 500 mSOL) | 50318 |  |  |
| ✅ | #11 pay 0.190 SOL to A (known): create + customer approves | 46798 |  |  |
| ✅ | #11 guard review (anyone can call) | 39873 |  |  |
| ✅ | #11 proposal status after review |  | Approved(3605) (expected Approved) |  |
| ✅ | #11 execute (window total 570 / 500 mSOL) | 27389 | kova: execute blocked, reason 11 |  |

## 10. loosening the policy waits; Delay mode holds, then releases

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer set_policy(auth response Reject → Delay) = loosening | 12926 |  |  |
| ✅ | apply_policy right away (expects HoldNotElapsed) | 7013 | InstructionError(0, Custom(6009)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 |  |
| ✅ | apply_policy after the delay | 11751 |  |  |
| ✅ | #12 stake Authorize(withdrawer → new key), now in Delay mode: create + customer approves | 47209 |  |  |
| ✅ | #12 guard review (anyone can call) | 41271 |  |  |
| ✅ | #12 proposal status after review |  | Approved(3670) (expected Approved) |  |
| ✅ | #12 execute immediately (expects hold) | 26968 | kova: execute blocked, reason 13 |  |
| ✅ | #12 execute after the hold | 60975 |  |  |
| ✅ | stake withdrawer changed only after the hold |  | 3BjqZhjQxG7ZQwUTRzAyrgFYq7C23BR5sSxN9BphaMxe |  |

## 11. exit, phase 1: request and early attempts

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #13 bad exit shape (guard out, nobody can execute): config tx + customer approves | 39740 |  |  |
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
| ✅ | #15 customer pays 0.01 SOL alone: create + customer approves | 44196 |  |  |
| ✅ | #15 customer executes directly (guard gone) | 19889 |  |  |
| ✅ | payment landed without the guard |  | 0.010 SOL |  |

## 13. install is refused unless the guard is really required

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig: customer also has Execute (could run proposals alone) | 15688 |  |  |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 14577 | InstructionError(0, Custom(6000)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 |  |
| ✅ | Squads multisig: threshold 1 (customer alone reaches it) | 15688 |  |  |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 23643 | InstructionError(0, Custom(6000)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 |  |

## 14. hidden instruction bundled with a normal payment

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | #1 pay 0.01 SOL + stake Authorize in one proposal: create + customer approves | 47278 |  |  |
| ✅ | #1 guard review (anyone can call) | 38870 |  |  |
| ✅ | #1 proposal status after review |  | Rejected(90136) (expected Rejected) |  |
| ✅ | #1 execute the rejected proposal (expects NotApproved) | 16131 | InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |

## 15. fail-closed: calls the guard cannot interpret are rejected

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #2 unknown program (Memo) signed by the vault: create + customer approves | 43927 |  |  |
| ✅ | #2 guard review (anyone can call) | 40989 |  |  |
| ✅ | #2 proposal status after review |  | Rejected(90136) (expected Rejected) |  |
| ✅ | #3 vault calls the KOVA guard itself: create + customer approves | 50752 |  |  |
| ✅ | #3 guard review (anyone can call) | 38026 |  |  |
| ✅ | #3 proposal status after review |  | Rejected(90136) (expected Rejected) |  |
| ✅ | #4 vault calls Squads (votes on a proposal): create + customer approves | 50105 |  |  |
| ✅ | #4 guard review (anyone can call) | 38085 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(90136) (expected Rejected) |  |

## 16. config: guard removal outside the exit path, spending limit (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 remove guard + threshold 1 (normal path): config tx + customer approves | 41900 |  |  |
| ✅ | #5 review on a guard-removal proposal (expects UseExitPath) | 18066 | InstructionError(0, Custom(6013)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177d |  |
| ✅ | #5 still Active, nothing executable |  | Active(90136) |  |
| ✅ | #6 add a 1 SOL spending limit (bypasses votes): config tx + customer approves | 41969 |  |  |
| ✅ | #6 guard review (anyone can call) | 37829 |  |  |
| ✅ | #6 proposal status after review |  | Rejected(90136) (expected Rejected) |  |

## 17. execute without a guard review

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.01 SOL to A: create + customer approves | 46786 |  |  |
| ✅ | #7 execute before review (no review record) | 8370 | InstructionError(0, Custom(3012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0xbc4 |  |
| ✅ | #7 guard review (anyone can call) | 47373 |  |  |
| ✅ | #7 proposal status after review |  | Approved(90136) (expected Approved) |  |
| ✅ | #7 execute after review | 73959 |  |  |

## 19. policy authority: only the customer, never below floors, tightening is instant

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | attacker key calls set_policy (expects has_one violation) | 6979 | InstructionError(0, Custom(2001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 |  |
| ✅ | attacker key calls request_exit | 6787 | InstructionError(0, Custom(2001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 |  |
| ✅ | customer sets delay 59 s (below the 60 s floor) | 7314 | InstructionError(0, Custom(6001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1771 |  |
| ✅ | customer tightens the cap to 0.05 SOL / h (applies at once) | 12335 |  |  |
| ✅ | #8 pay 0.06 SOL to A: create + customer approves | 43786 |  |  |
| ✅ | #8 guard review (anyone can call) | 39873 |  |  |
| ✅ | #8 proposal status after review |  | Approved(90136) (expected Approved) |  |
| ✅ | #8 execute right after tightening | 39567 | kova: execute blocked, reason 11 |  |

## 20. Observe mode records instead of blocking (after the loosening delay)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer switches M-CAP to Observe (loosening, waits) | 12918 |  |  |
| ✅ | #8 execute before the change applies | 40472 | kova: execute blocked, reason 11 |  |
| ✅ | apply_policy (anyone) | 11751 |  |  |
| ✅ | #8 execute in Observe mode (over cap, recorded) | 62684 |  |  |
| ✅ | payment went through; the over-cap reason is recorded in the event |  | 0.060 SOL |  |

## 21. an exit request can be cancelled

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #9 exit: guard out, customer back 1-of-1: config tx + customer approves | 44334 |  |  |
| ✅ | customer request_exit | 11796 |  |  |
| ✅ | second request_exit (expects ExitAlreadyRequested) | 6873 | InstructionError(0, Custom(6010)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177a |  |
| ✅ | customer cancel_exit | 11580 |  |  |
| ✅ | #9 exit after cancel (expects ExitNotReady) | 11159 | InstructionError(0, Custom(6011)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b |  |

## 22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 25105 |  |  |
| ✅ | test mint (6 decimals) + vault token account + 1,000 tokens + recipient account | 29008 |  |  |
| ✅ | #1 TransferChecked 100 tokens to a new token account: create + customer approves | 47776 |  |  |
| ✅ | #1 guard review (anyone can call) | 40158 |  |  |
| ✅ | #1 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #1 execute without proof (new token account) | 40080 | kova: execute blocked, reason 25 |  |
| ✅ | #2 Approve(attacker, u64::MAX) on the vault token account: create + customer approves | 51425 |  |  |
| ✅ | #2 guard review (anyone can call) | 39654 |  |  |
| ✅ | #2 proposal status after review |  | Rejected(176602) (expected Rejected) |  |
| ✅ | #3 SetAuthority(AccountOwner → attacker): create + customer approves | 44742 |  |  |
| ✅ | #3 guard review (anyone can call) | 38111 |  |  |
| ✅ | #3 proposal status after review |  | Rejected(176602) (expected Rejected) |  |
| ✅ | #4 CloseAccount sending rent to attacker: create + customer approves | 52819 |  |  |
| ✅ | #4 guard review (anyone can call) | 42666 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(176602) (expected Rejected) |  |
| ✅ | #5 MintTo attacker (vault as mint authority, Cashio/Wormhole shape): create + customer approves | 51425 |  |  |
| ✅ | #5 guard review (anyone can call) | 39657 |  |  |
| ✅ | #5 proposal status after review |  | Rejected(176602) (expected Rejected) |  |

## 23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.01 SOL to partner P: create + customer approves | 48106 |  |  |
| ✅ | #6 guard review (anyone can call) | 39986 |  |  |
| ✅ | #6 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #6 execute (P becomes a known destination) | 74075 |  |  |
| ✅ | #7 pay 0.01 SOL to the look-alike: create + customer approves | 48106 |  |  |
| ✅ | #7 guard review (anyone can call) | 45986 |  |  |
| ✅ | #7 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #7 execute (looks like P, never paid) | 38918 | kova: execute blocked, reason 26 |  |
| ✅ | look-alike received nothing |  | 0.000 SOL |  |
| ✅ | #8 pay 0.01 SOL to an unrelated new address: create + customer approves | 46606 |  |  |
| ✅ | #8 guard review (anyone can call) | 41486 |  |  |
| ✅ | #8 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #8 execute (new but not a look-alike) | 74040 |  |  |

## 24. registered protocol withdrawal: amount read from the data, or proof every time

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20876 |  |  |
| ✅ | #1 registered withdraw, amount 48 lamports: create + customer approves | 48603 |  |  |
| ✅ | #1 guard review (anyone can call) | 41610 |  |  |
| ✅ | #1 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #1 execute (small: no proof needed) | 72672 |  |  |
| ✅ | #2 registered withdraw, amount 0.808 SOL: create + customer approves | 44103 |  |  |
| ✅ | #2 guard review (anyone can call) | 40110 |  |  |
| ✅ | #2 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #2 execute (above the 0.2 SOL proof threshold) | 39137 | kova: execute blocked, reason 9 |  |
| ✅ | #3 registered WithdrawPnl-type call, no amount in the data: create + customer approves | 45543 |  |  |
| ✅ | #3 guard review (anyone can call) | 40112 |  |  |
| ✅ | #3 proposal status after review |  | Approved(176602) (expected Approved) |  |
| ✅ | #3 execute without proof (size unknown) | 39142 | kova: execute blocked, reason 9 |  |
| ✅ | #4 same protocol, an instruction that was not registered: create + customer approves | 50043 |  |  |
| ✅ | #4 guard review (anyone can call) | 38185 |  |  |
| ✅ | #4 proposal status after review |  | Rejected(176602) (expected Rejected) |  |

## 25. griefing: a stranger calls review on a valid exit proposal during the wait

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19105 |  |  |
| ✅ | #1 exit: guard out, customer back 1-of-1: config tx + customer approves | 45654 |  |  |
| ✅ | customer request_exit | 11796 |  |  |
| ✅ | #1 stranger calls review on the exit proposal (expects UseExitPath) | 22711 | InstructionError(0, Custom(6013)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177d |  |
| ✅ | #1 exit proposal must stay alive (not Rejected) |  | Active(176602) |  |
| ✅ | #1 exit after the delay | 47549 | kova: guard exited |  |
| ✅ | customer is back 1-of-1 |  | threshold 1 members 1 |  |
