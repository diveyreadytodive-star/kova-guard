# KOVA live scenes — devnet extra cases — 개발 모드(대기 단축)

chain: devnet · steps 58 · pass 58 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [14. hidden instruction bundled with a normal payment] multisig BoEb8hvkFeccVgtYyGrZRozkGcg8o5rfu6cD59a28po6 / vault 2YQMad5zJnnXD6JNDCNeKSdVY1dV3petNavCk2L2d9ku / guard PDA 2Nv1YqugBP1Y3xkm2amr1Vpf384iL3moNbkbrMR1qEa6

## 13. install is refused unless the guard is really required

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig: customer also has Execute (could run proposals alone) | 15688 |  | [tx](https://explorer.solana.com/tx/3PeKN5yebbTGomSTbEUaY4Si9otdsJFs6YNG9y3GagKcWRqR1CJ9vtRK4c5GFRuPF2VoNknQvV9xDsjTpmDwfTPK?cluster=devnet) |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 12747 | {"InstructionError":[0,{"Custom":6000}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/uVWJChJ9tJHCYTdF8JDgPKJG9wfvSgqJnrcwR8nXHoXmApPEcD6Yi4J9FeybbxzjbMALJV3YBMoWSarTBcbNw3p?cluster=devnet) |
| ✅ | Squads multisig: threshold 1 (customer alone reaches it) | 15688 |  | [tx](https://explorer.solana.com/tx/4ysm17eYXJWoRNjiMx9sMGqLjEVdwBsRCdLmo5oGNHzR9tABLKWkj3E5YAhoySGNNyAnxnBKeh7RJmpu9WJ9gMSH?cluster=devnet) |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 12813 | {"InstructionError":[0,{"Custom":6000}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/qmWjifnbqLtggCW7aszbAwJrPKJm1aQzjZjDp6EViEAUMcUfekQ4w8D6W9jmkr4T3upCZ1Mfyc1s1sXp1n2R8Cd?cluster=devnet) |

## 14. hidden instruction bundled with a normal payment

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/5SZ46paBVMcWRHyWkLpzZYuBiAztBK2hukWt2EnYSZoDHauXDhftX3mXqY3x4RPXGjuBrXtMg2LSZiU8gWqMBoJm?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B) | 17331 |  | [tx](https://explorer.solana.com/tx/55sU8DtJTvsfY86tDErpwhvNTEJTDmtb5cmNqrtfPieZXya84yeeHY4EGPDyVdj1GvTLdDoUMijAj5EZW8VKEvte?cluster=devnet) |
| ✅ | #1 pay 0.01 SOL + stake Authorize in one proposal: create + customer approves | 50098 |  | [tx](https://explorer.solana.com/tx/5Ajd8ZXyQfRzvQ3ph9kHXUnzTPkioAqQGWmojDaHwzoL458fPumbggf6NdfaXfaRz9NDqQfVhedxfzyouPpQtkWb?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 35631 |  | [tx](https://explorer.solana.com/tx/4P21XqwqX835oVHU6tXG5XjuGVnE5rU5SFq6tcoS5JQdDz2jKtEEryf6rqq4AjsKLg7yg1ZRf4Tnv4tcG8vT9uGE?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Rejected(1796192740) (expected Rejected) |  |
| ✅ | #1 execute the rejected proposal (expects NotApproved) | 14466 | {"InstructionError":[0,{"Custom":6007}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/4AvFDQuHXMZYrnD4bpYAAFQZRtnw6FgsMeh6Efxa8gLecF2ie9JqSKWqhVsPuSf2EtwXow64NzWC4GhdJ6Kwp7Bq?cluster=devnet) |

## 15. fail-closed: calls the guard cannot interpret are rejected

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #2 unknown program (Memo) signed by the vault: create + customer approves | 49747 |  | [tx](https://explorer.solana.com/tx/5FDd8RCxEufZg42RppLvgeWiEH1V9PXRaACRr5pah7MmnqrVKDkGjMJJkm2uJsUQStBQs8qBceBXEjK6EsYDQBTA?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 31747 |  | [tx](https://explorer.solana.com/tx/4riKjFw3jiyP6RMDThuvpDXp2uzJ74P31GGxizJbQqAZLAk5tMJyJhXAXAEHPdE3VbsBbXYonaCoYPrr9deq8etB?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1796192745) (expected Rejected) |  |
| ✅ | #3 vault calls the KOVA guard itself: create + customer approves | 53572 |  | [tx](https://explorer.solana.com/tx/3uoZNNY7iEa3kEcTMCb7DGGMh9g6vrW6WHivUySc3CKrgkUBH4ekwafoQa7oqqdUNyCWoA7m8wCcvc2gbZ2a291E?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 33286 |  | [tx](https://explorer.solana.com/tx/5SMaaBxVwsoWSKopt9a1BaRyuFuqmspLXu5tKkXP95FGXWwDCCeTBKLoq6XzgaKM5Gi94EvNzAhw3WvbN3R5Th5r?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1796192748) (expected Rejected) |  |
| ✅ | #4 vault calls Squads (votes on a proposal): create + customer approves | 48425 |  | [tx](https://explorer.solana.com/tx/yoouSLae3fFrPsAYrzKhqvE11SbFr2MyTpmQ4r41AzLVsZDpuooHrhENZPezgooXnCJpj9tUnEqmiLAn7qvDJRA?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 36345 |  | [tx](https://explorer.solana.com/tx/2amGAji4rj8Ub49Esg4aNbmaiC8vUdSAJUW9vW1MdxHYrj4o6fz2gPMAxEmaBNXx3HvpZP5PNZB7XvBvkpWcdcY?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1796192751) (expected Rejected) |  |

## 16. config: guard removal outside the exit path, spending limit (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 remove guard + threshold 1 (normal path): config tx + customer approves | 43220 |  | [tx](https://explorer.solana.com/tx/2cPbDdb3d4onPVi1zCtmhvRPPStRpFmKnUG4sdY3UP4hhtsf7UfSpyo2vN24CCJrWPtzbc1eiEeWcRpqP2rQ7KrZ?cluster=devnet) |
| ✅ | #5 review on a guard-removal proposal (expects UseExitPath) | 22441 | {"InstructionError":[0,{"Custom":6013}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177d | [tx](https://explorer.solana.com/tx/dLvg36uvXHmfLwDGh8yFdCBjcJ8VZtN29UAbEPzLMUBmyHxaxU9TM4wYEq2tqKLhwnRYQqC6xwCCXTVZmQsVH9T?cluster=devnet) |
| ✅ | #5 still Active, nothing executable |  | Active(1796192753) |  |
| ✅ | #6 add a 1 SOL spending limit (bypasses votes): config tx + customer approves | 44789 |  | [tx](https://explorer.solana.com/tx/oa1B1kpioPBt4iLiMuFn7Y8P9USG5gvZccrykszT3GvUYT93smoCdb5mF6jfWjKZVR4nQWzF8YnQePDbEnQtofi?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 34481 |  | [tx](https://explorer.solana.com/tx/4QMPijPJvXzqqBpXsXmE2CdK2EGdPxxZx8u6KnHnv87XDR8JNXfQfed5FpEaCisbKEMABw2m84wkThdLhJsSiAUq?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Rejected(1796192758) (expected Rejected) |  |

## 17. execute without a guard review

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.01 SOL to A: create + customer approves | 48106 |  | [tx](https://explorer.solana.com/tx/s4YVKFvZw3BdBSDY5g39BVLat3FMuAARbDh7UmoxBS1siLoaqYKrMz7CimbVB76UTRcemqB6LBWMXavKqKfePVi?cluster=devnet) |
| ✅ | #7 execute before review (no review record) | 6802 | {"InstructionError":[0,{"Custom":3012}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0xbc4 | [tx](https://explorer.solana.com/tx/4HRH36Sfxe6yvy4YtRkdTvcRsPpV79FeZKEYHAVwmADoFSYDP3qRj1pZ2JaBSfR5QKxt3QYySxgpAsZanmbPAkLX?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 33506 |  | [tx](https://explorer.solana.com/tx/5FQoMHD2jrkx37SpX4RuYWBr9toBmkY5ma5YQHsJk8bzmtnj3z1osMLJDZ2Ci9JUSDV3FCgTAKGLt7NyPNQSaBQK?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1796192763) (expected Approved) |  |
| ✅ | #7 execute after review | 66864 |  | [tx](https://explorer.solana.com/tx/4FaFMtKHQwKM51q4tb9BkfYMrzZs1YjPUSjXBTdmgYJE4cCMutJmMa243YqxV9g9K8NuEppkbRMeDcGMSBEkDL3u?cluster=devnet) |

## 18. proof misuse: other proposal, expired, too long-lived (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #8 pay 0.25 SOL to A (proposal X): create + customer approves | 51106 |  | [tx](https://explorer.solana.com/tx/WyibrKoRUmcxXxtSboQpfatkEYgEHo8A2h2YYHPGLaDBcGxbqfiyFSJmWP7Hu2CP7knAaNKxzmybbjeaKryE7Y3?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 35006 |  | [tx](https://explorer.solana.com/tx/5H6dp37cVusSCGgbLs5ZnNEWbz4YYjFYfqd9p3XrZkfV2F4BPuv13Y8racoqhFMfsExXwgs9aL8Dt1E8ttCoZEn6?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1796192767) (expected Approved) |  |
| ✅ | #9 pay 0.25 SOL to A (proposal Y): create + customer approves | 46606 |  | [tx](https://explorer.solana.com/tx/2PvEXajvVvGuxX3XKarE25uj8LDWXjXg3GSvL6WET86VJf9X8QpTdhfy8Hu6mtfGtcChQ4ajT4Ss4FkmHPxV5arD?cluster=devnet) |
| ✅ | #9 guard review (anyone can call) | 33506 |  | [tx](https://explorer.solana.com/tx/TwugzPdQvPnMV8NWhmV3f68Tt6Zv41SFfFqVv8zSUbKsxK5UEhbtJLLnSjtp4qhF2QyNwrbCJWURHEDrJqRt2fP?cluster=devnet) |
| ✅ | #9 proposal status after review |  | Approved(1796192771) (expected Approved) |  |
| ✅ | #9 execute with the proof issued for #8 | 24423 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/5J1wkPjhC3nbLaerze6bHZjPc8iT46YT8ZnVJt3Tom5tx1zabF4qf37s6Eq711gpNzbdEbk8vVb9gDS6zYqBgrYX?cluster=devnet) |
| ✅ | #9 execute with an expired proof | 20951 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/3xE7PkVsKd6fB3fgMLXZ2iugKHDTPXMTsxWHVwJRA8op7j2qGAKD7Z6XWXJh3aDpCwDBaXdMRg8V2oQNyhrZ291d?cluster=devnet) |
| ✅ | #9 execute with a proof valid for 1 h (max 10 min) | 20963 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/2B5sseKrEDeQUNq4YPujp9n62RSaQJrruPm2bA86CFgQZfGL4FaeH459HxwecWE1HvMGNJ52jSy5v3vBJJ6Eeiu4?cluster=devnet) |
| ✅ | #9 execute with its own fresh proof | 46008 |  | [tx](https://explorer.solana.com/tx/2m2Djgeq1fzZFMREftP2PENXGYf7xaRAaQALiXbLwVFJov4tufkniGBkbj3S6vGEEsBqadbswRiMXyQXGgpz5FQ3?cluster=devnet) |

## 19. policy authority: only the customer, never below floors, tightening is instant

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | attacker key calls set_policy (expects has_one violation) | 5386 | {"InstructionError":[0,{"Custom":2001}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 | [tx](https://explorer.solana.com/tx/3xZ62SA1RvQG45btKcxYzB1vcSnwBV8JizvXEzA7A8uc6KaScER9qjiY7aBhwh2xocsVe9QaGGkwgvMKKALuVWYt?cluster=devnet) |
| ✅ | attacker key calls request_exit | 5190 | {"InstructionError":[0,{"Custom":2001}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 | [tx](https://explorer.solana.com/tx/5EgDcfrHf3AXxYqyzpHPCBZNBn65h7n6tE4D4ASvdxd3KayB8FsJZ2kTFr7dw6pZdVjf9uSyFTTcw5jDpZZu5zp5?cluster=devnet) |
| ✅ | customer sets delay 9 s (below the 10 s floor) | 5628 | {"InstructionError":[0,{"Custom":6001}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1771 | [tx](https://explorer.solana.com/tx/59QojKUvtwTb5AkuhkniWfTtFwriWuB6qHpbXCU9LpESyUt2KLZtFWYWPs79ZH6TUWe2WB8BYHNqcs8W8R1Eqaoa?cluster=devnet) |
| ✅ | customer tightens the cap to 0.05 SOL / h (applies at once) | 7475 |  | [tx](https://explorer.solana.com/tx/5PaNXN94UQgojvRK2KhK3Hbqm2iEW6NqnKMkMgLj3yZKE21uHCk9QYyg22xVoyjvS7JXVwcBJVMxgxJGQ979zzQZ?cluster=devnet) |
| ✅ | #10 pay 0.06 SOL to A: create + customer approves | 51118 |  | [tx](https://explorer.solana.com/tx/4BEvEb7UZZTM1V8CQip4i4CvV7Zzm8DLNSWbis6b4fEHvDvQoe11uNMqaHp1H44yuPJgJ6taBR33UsZ5u8FstMew?cluster=devnet) |
| ✅ | #10 guard review (anyone can call) | 32006 |  | [tx](https://explorer.solana.com/tx/5npPFLxdzRQKqRn8zKKGN5hGNXnRHWbMj5qVDWyhMZMduTPg9QmP9fxcH234xnYj5L1ibUrFNGB5GqFbYsKHHXEb?cluster=devnet) |
| ✅ | #10 proposal status after review |  | Approved(1796192788) (expected Approved) |  |
| ✅ | #10 execute right after tightening | 20979 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/HuqbcFaxEB6bambkx2m1mTxbsjCjFPMtsGtCERP88BEt3Py9hoJVsKoA6UPiUkoEm3ZkH7ehxaoCEevTNEQDvDo?cluster=devnet) |

## 20. Observe mode records instead of blocking (after the loosening delay)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer switches M-CAP to Observe (loosening, waits) | 8433 |  | [tx](https://explorer.solana.com/tx/3w5cGpASne9ttd3tair9CLtRkaxan4GFEfDGFatS5JMF52jAFakteY6vk1UBQYnNu8u5hVhH6YgF8rmW5h7LfLRE?cluster=devnet) |
| ✅ | #10 execute before the change applies | 21881 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/4GSqVfBG7mFN8JEbacpb6H4o2iTmAg1tbut7yNpizyW7GmZzL8CsJyEFMw8rr2fLsH78dPFpo149Mjr2JRkjTxUb?cluster=devnet) |
| ✅ | apply_policy (anyone) | 7264 |  | [tx](https://explorer.solana.com/tx/58h5SyaC1otv655hB3fZVBTdRQhdvv6RNUd8sXWkjYvFE3mkVYZJJ1XavkoBANzVBtKEPBesTuHZUtjX4ryJW1fP?cluster=devnet) |
| ✅ | #10 execute in Observe mode (over cap, recorded) | 44080 |  | [tx](https://explorer.solana.com/tx/47FEjsvL2av113baZuhDC3Kdt62Ekx3iFWTa9RKSXQCVHrUSo2WyVHjTBB6PyXMQUjNQnD5JQJawq85WVrpFaPZD?cluster=devnet) |
| ✅ | payment went through; the over-cap reason is recorded in the event |  | 0.060 SOL |  |

## 21. an exit request can be cancelled

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 exit: guard out, customer back 1-of-1: config tx + customer approves | 41166 |  | [tx](https://explorer.solana.com/tx/4sbwEPY2vm15h3J4yRfrZ2oBcQSKiL3JmS16f9X62W1sqZCiGGEXjXpHRiDU1vLXPrvU6rCWYzdShd6R8VRvaSMC?cluster=devnet) |
| ✅ | customer request_exit | 7434 |  | [tx](https://explorer.solana.com/tx/28JYa6EexW5wgwymkfW3FtXQ8Fe9usbwCqtGN4sQgG8PgR2qte5LEybi5FGN5x1rBUNn5tPkW8an5XNawCpQKmLe?cluster=devnet) |
| ✅ | second request_exit (expects ExitAlreadyRequested) | 5354 | {"InstructionError":[0,{"Custom":6010}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177a | [tx](https://explorer.solana.com/tx/tYSaHbGwysbpu3e9zMKgvpwTmxxsQu5F6uhKguAABuyERVsLiENGahrn6RG4GtaVcpcwh36p7yhQ5YsJkS1sYNy?cluster=devnet) |
| ✅ | customer cancel_exit | 7122 |  | [tx](https://explorer.solana.com/tx/3xvvQjCoD4z9c5T49t7VUFq64gmV9sL5B3Qq8LfptGeunSzy4zTA8upRWSnpxtPA1QbSJejgUGbTyN1UZtcyud8i?cluster=devnet) |
| ✅ | #11 exit after cancel (expects ExitNotReady) | 9650 | {"InstructionError":[0,{"Custom":6011}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/27qaoMJZ42QoqSQsWcZLtu6sMBD7d94MSShzxTmexdNwKP89AdCWHQBZrwTx2J44kJiJfmLUefvPEy2MjqGeNRjp?cluster=devnet) |
