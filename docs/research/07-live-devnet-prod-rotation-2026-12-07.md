# KOVA live scenes — devnet registered program-authority rotation (scenes 26-30) (둘째 프로그램, 운영 하한)

chain: devnet · steps 38 · pass 38 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ

- [26. install with M-AUTH response "registered rotation only" (policy authority = a separate registrar)] multisig 5zktPnmfKGUirBWmSoaWmG26dqWmB9UixeqZSmSgQU6m / vault 35x5wEoAjmTn18U51yd5DBzLY8hc3XPTvdH2EyLUH7GG / guard PDA 4tGrzYU12iBqbGNKZfqnxM3gXHSx5KqkasECrXNVsT1e / registrar VQMkgrVUjgfBhVRNqNpXttazzetKbtRmMDqGXxcTrHN / target program AhEL4M1qCP1RgZoAjTkapqfCsdAU8FQYJwq26W7QMzs7 (programdata CUaghngJZx4pJxoPnz3bj3AXR14x1Weq1w3tiQgUue1G)
- [30. left waiting for kova watch: one registered rotation, one without registration] left for kova watch on 5zktPnmfKGUirBWmSoaWmG26dqWmB9UixeqZSmSgQU6m: #4 registered (expires unix 1797221455), #5 not registered. The target program's upgrade authority stays with vault 35x5wEoAjmTn18U51yd5DBzLY8hc3XPTvdH2EyLUH7GG

## 26. install with M-AUTH response "registered rotation only" (policy authority = a separate registrar)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 + fund the registrar 0.02 SOL | 17338 |  | [tx](https://explorer.solana.com/tx/2JUNoGMoRDqVthDVNFyVJxFgzwsLmDrgYeeWuRmwr7QG6hmTEHQSGfpBNxUA6GG7k5RbgXW5pAGD4GoB3UCTRYH6?cluster=devnet) |
| ✅ | KOVA initialize (auth_response 2 = registered rotation only, policy authority = registrar, customer signs) | 23611 |  | [tx](https://explorer.solana.com/tx/4dkucCB1ee7ge31VSSnkJLYjqFQGHyyGzqXMvBdkx5yE4Hz8RuBTqeUPaLNWUxweqC3h5LGwZBmBtgjVXEB3qFc1?cluster=devnet) |

## 27. a registered rotation: blocked (29) without the receipt, executes with it

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | setup: target program upgrade authority payer → vault (payer signs) | 2370 |  | [tx](https://explorer.solana.com/tx/29yFXyid46Kmtc3Q6PALRXGgHjPvzBKAioy1DWr2HSo4EDZx5axni1fBDTQrDZqu4UMgvWJSSKJppp5Tcbum8ENP?cluster=devnet) |
| ✅ | #1 rotate the upgrade authority vault → payer: create + customer approves | 52959 |  | [tx](https://explorer.solana.com/tx/eA5P39C8QabcpbssDhSvGnBUxhujkWZLQTvGzLvN7siT4Vax5QjncRonAMFsrQ5duPFgDmA1fdY4eaGfVGFAUaR?cluster=devnet) |
| ✅ | #1 guard review | 42892 |  | [tx](https://explorer.solana.com/tx/3xVWKE1swsBMNVvRAAQFGwfbMJ7du9kznMQat9nRG8T16et96LiAr7oMY56efpkw2wFDaXaKHKSoMGdCqRa8qmUe?cluster=devnet) |
| ✅ | #1 review record: Hold, reason 29 (RotationApprovalRequired) |  | verdict 1 reason 29 reviewed_at 1796616492 hold_until 1796616552 |  |
| ✅ | #1 execute after the hold, no registration (expects blocked, reason 29) | 33038 | kova: execute blocked, reason 29 | [tx](https://explorer.solana.com/tx/4dppoYzxpTFsV3DoJX4FwVkGSwvp8UsQVYGxcNi8yFLobCgquhFxg9jnNB6GPm18Aep9XFjjgeBjZzknrsK3Z4dG?cluster=devnet) |
| ✅ | upgrade authority is still the vault |  | Some(35x5wEoAjmTn18U51yd5DBzLY8hc3XPTvdH2EyLUH7GG) |  |
| ✅ | registrar register_rotation #1 (expires in 1 h, emits RotationRegistered) | 30174 |  | [tx](https://explorer.solana.com/tx/62nKkH6b7VQXgidwReRRp6SCBzq7vnfzNzygHnxhttMtkRXRXLNuunozqhscUfth1R5x8LifrqycZeWFnQqYjGd5?cluster=devnet) |
| ✅ | #1 execute with the receipt as the last account | 60298 |  | [tx](https://explorer.solana.com/tx/XkGGy5AV2NMR8tYDzQU1tSusS9hEvzBNpB1wc3XgLCkhgFyaWftXkQURzuQLYxMZXLPrdXgDv6M2PXDQ6rxXz7j?cluster=devnet) |
| ✅ | #1 proposal status |  | Executed(1796616563) |  |
| ✅ | upgrade authority moved to the successor (payer) |  | Some(4VG6wXfgJLJFFgxrLPSZzRfZqTqAgSzGcCSJwehUaP9T) |  |
| ✅ | registrar close_rotation #1 (rent back, emits RotationClosed) | 11903 |  | [tx](https://explorer.solana.com/tx/4oTuT9qpq6gmcM2sBXhzEqpUWfnkoJPUpC5DG6NqqGoeGMvNUbifBUbWAnVu7n2VocwDE8kd9T3DjDtaFNPQsxYD?cluster=devnet) |

## 28. an expired registration blocks (29); close and register again, then it executes

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | setup: target program upgrade authority payer → vault (payer signs) | 2370 |  | [tx](https://explorer.solana.com/tx/4G876GiWaBLEtbcM74mpSQG3kNNqzoKS2reeT1yinZ6DqZfz4KxCRFeKqQ3wkJUgiasy5LijR7EttGH31JozkkWi?cluster=devnet) |
| ✅ | #2 rotate the upgrade authority vault → payer: create + customer approves | 48459 |  | [tx](https://explorer.solana.com/tx/57E17AV5nGDxXJKPaPxyEjEtsCsKiNW47jQhAhh8X8PoS4dF3xSJHsyBLugKeLxoRMAWsPdD4tui7pP9qes4CYKu?cluster=devnet) |
| ✅ | #2 guard review | 44392 |  | [tx](https://explorer.solana.com/tx/3v22PoNv9K17QEMCGrmj2Wg8ma4xhq7Uu8CsM6j96r7dqFDqm1fQT2yyupcr88v4Cw7etKy2tBCsehTAZREoy6jK?cluster=devnet) |
| ✅ | #2 review record: Hold, reason 29 (RotationApprovalRequired) |  | verdict 1 reason 29 reviewed_at 1796616569 hold_until 1796616629 |  |
| ✅ | registrar register_rotation #2 (expires in 20 s) | 19674 |  | [tx](https://explorer.solana.com/tx/4kNVL6XELxydDyz2WScKcJ7gUedbbNdFtFgH1wimR4ZzxGfZBcH7fk8ugXhaB6pvsMCteTxjYHgHJdpiad7h4uBu?cluster=devnet) |
| ✅ | #2 execute with the expired receipt (expects blocked, reason 29) | 28937 | kova: execute blocked, reason 29 | [tx](https://explorer.solana.com/tx/4QPKXvUVnaGGdEyRQFMMEYyhfP3aCNkyyNxFhasC8Qh2y9ECmakDhZvCfpL6eiSKm1A1yB6WpekUii5ykLyydJFT?cluster=devnet) |
| ✅ | upgrade authority is still the vault |  | Some(35x5wEoAjmTn18U51yd5DBzLY8hc3XPTvdH2EyLUH7GG) |  |
| ✅ | registrar registers #2 again without closing (expects already in use) | 9002 | {"InstructionError":[0,{"Custom":0}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x0 | [tx](https://explorer.solana.com/tx/52UbYmfDn1YAjE3o7rAwCLyRKoSbntHVbF4q91tkzLksoKcNCkiGqnZ97izTbXtQpRsCdH6BZkYQrw3NKrSRtGGh?cluster=devnet) |
| ✅ | registrar close_rotation + register_rotation #2 in one transaction | 27077 |  | [tx](https://explorer.solana.com/tx/5upQp4PGoo65tmqjoVdSjAcdB66N5sY3FgF8a9MMfSK8PXhXXf7DpoLLXJq2q7Ke5L2KF7RiR6B8TtUNQYmjUbCj?cluster=devnet) |
| ✅ | #2 execute with the new receipt | 55793 |  | [tx](https://explorer.solana.com/tx/5FhTuwbRktHEDqaqjejvN5vecTSTasfVnfgrJR1kwpVspysV7YmLLq9Skv4iT5dP9HWziyvRJ8eY7X5GNYPtJQNx?cluster=devnet) |
| ✅ | upgrade authority moved to the successor (payer) |  | Some(4VG6wXfgJLJFFgxrLPSZzRfZqTqAgSzGcCSJwehUaP9T) |  |
| ✅ | registrar close_rotation #2 | 7403 |  | [tx](https://explorer.solana.com/tx/4Rs4qnQoJot4Wf2FtH2q5NAXaQYGWWaSDCDPgo1J1cybuD7s259nPdPotibUbQJKK3NiGdvp2rLNwyV6am76hjiE?cluster=devnet) |

## 29. other authority changes stay rejected under "registered rotation only" (program upgrade)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #3 program Upgrade from a buffer (loader 3): create + customer approves | 47259 |  | [tx](https://explorer.solana.com/tx/4sxinXNihreWhragRroPzgicykVCFjp3Jx4rwt8QgXXMGaswJ3NxEVCB98ktRUdprwRdCPHSP4cZ27HgxdxvecEm?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 38391 |  | [tx](https://explorer.solana.com/tx/3iUYudkX2vjn7uqWVjHt6Z1kRYpkLXkxEWr3KVrUyxt8kFMT32pq8bmS9o2d8RNoFwMyMkpGVA6PxcNE5DjncUHM?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1796616648) (expected Rejected) |  |
| ✅ | #3 review record: Reject, reason 1 (AuthChange) |  | verdict 2 reason 1 reviewed_at 1796616648 hold_until 1796616648 |  |
| ✅ | registrar register_rotation #3 for the Upgrade proposal (expects 6018) | 22336 | {"InstructionError":[0,{"Custom":6018}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1782 | [tx](https://explorer.solana.com/tx/33rTtUBrqgabcZeASduKH2eCHu7HkjZtx7jvUHhCcq3hsjSXgyPJvGsAUHp5CJXd74WJS65JgDjgm3kMuxcaaHJR?cluster=devnet) |

## 30. left waiting for kova watch: one registered rotation, one without registration

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | setup: target program upgrade authority payer → vault (payer signs) | 2370 |  | [tx](https://explorer.solana.com/tx/4qC3kKoDaCMhHjN6obBHFkg6goEbLDn8azXeDnSE73p7DENQfmkzoWNozixwER6USk1GsWgC7dBZcvr34swMYF6R?cluster=devnet) |
| ✅ | #4 rotation A (will be registered, left waiting): create + customer approves | 43959 |  | [tx](https://explorer.solana.com/tx/3kYT5rNmnrQ2LcK1hunuMhtQmUMMFkrG4Y5bigUyv8SNic4pKKMxH8boZYxtnXvZxqCbXArxcq3D9pP27YWYVBBj?cluster=devnet) |
| ✅ | #4 guard review | 39892 |  | [tx](https://explorer.solana.com/tx/2JEiV6p8sZWuN66b21EsYFPPzcHEvTVEt2zNvbkLDT9zYeSBLENnppgN8SkiC7e9m9heWTnnAb2fwAuF8J8zfVx5?cluster=devnet) |
| ✅ | #4 review record: Hold, reason 29 (RotationApprovalRequired) |  | verdict 1 reason 29 reviewed_at 1796616655 hold_until 1796616715 |  |
| ✅ | registrar register_rotation #4 (expires in 7 days) | 19674 |  | [tx](https://explorer.solana.com/tx/2bNFpGLZUC8LAjSnbYjwoASMDVwCzJquPNWouf2Wa6qpYiT2vpDmjUwgqaAhWrAfWWntSwAhJ2UpGzkKqeETSW9w?cluster=devnet) |
| ✅ | #5 rotation B (no registration, left waiting): create + customer approves | 46959 |  | [tx](https://explorer.solana.com/tx/2PCxo7vm8pC8z2TUrBrX4mHeiUjjtqMidCBubR6BMYZyKWVQngJ1NtEu7CBARR8RDZkRaUibcz5UWeL92vGtwAcR?cluster=devnet) |
| ✅ | #5 guard review | 39892 |  | [tx](https://explorer.solana.com/tx/3yom3quzEE3gVouacoE3FRcWkQ1KPFN2JU1Rt1VsJirLbyJKSugA9cSfMNMHDg55d2rGg35sFuFZJ7Uc45A7W9JE?cluster=devnet) |
| ✅ | #5 review record: Hold, reason 29 (RotationApprovalRequired) |  | verdict 1 reason 29 reviewed_at 1796616660 hold_until 1796616720 |  |
