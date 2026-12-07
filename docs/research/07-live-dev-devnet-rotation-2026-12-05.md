# KOVA live scenes — devnet registered program-authority rotation (scenes 26-30) — 개발 모드(대기 단축)

chain: devnet · steps 38 · pass 38 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [26. install with M-AUTH response "registered rotation only" (policy authority = a separate registrar)] multisig ETfyPqhhS21wt7UD9WTJeZ61XipNNP82j3NYgL8EXp2j / vault HjoG14a532AKeyegv5kHzMepCdpLNZrKyWtifEghXi2L / guard PDA 56hgudxC8Pt8KpJFV7UGAg64vr3zw3EKsEN8gxW6rNWY / registrar Hg1ciE3hbV21PmwT33rtNDFirwF6AZ4TN4N5GZjdEVdm / target program 8GAV5uWAa7fBXzFUvtic6WJKB6jbJwHd2GGkXmf57iEo (programdata EneJBN7xfdfrRL6jZt7C5UvdzD4UyveLezKTnCcBtuGb)
- [30. left waiting for kova watch: one registered rotation, one without registration] left for kova watch on ETfyPqhhS21wt7UD9WTJeZ61XipNNP82j3NYgL8EXp2j: #4 registered (expires unix 1797084307), #5 not registered. The target program's upgrade authority stays with vault HjoG14a532AKeyegv5kHzMepCdpLNZrKyWtifEghXi2L

## 26. install with M-AUTH response "registered rotation only" (policy authority = a separate registrar)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 + fund the registrar 0.02 SOL | 17338 |  | [tx](https://explorer.solana.com/tx/4xswjj8Sh9umAGMDKJqEu9SQ4DZMonUJMH8i7yWJu96fyE5GLzJowXzbmJYbNZVKtUtqCMtjLAQ6ZrEVJucrpjFp?cluster=devnet) |
| ✅ | KOVA initialize (auth_response 2 = registered rotation only, policy authority = registrar, customer signs) | 19215 |  | [tx](https://explorer.solana.com/tx/2ekxt6AZMhweLEtVTGrU6A5fwkEn6R6GwCWDUKSeZAba3CvgMBWFA2o8kaNZ8Xp1wtNL1naXWYBgTU6fiKmCGx8k?cluster=devnet) |

## 27. a registered rotation: blocked (29) without the receipt, executes with it

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | setup: target program upgrade authority payer → vault (payer signs) | 2370 |  | [tx](https://explorer.solana.com/tx/ApFQwK6nve6m3QLDQnnddo4W9enZTrQ4dsuzcxZuXH96a4ea8fjJjbXaJmR7Bz3tLkqFYxUwQP4DN9kA8vepin9?cluster=devnet) |
| ✅ | #1 rotate the upgrade authority vault → payer: create + customer approves | 48459 |  | [tx](https://explorer.solana.com/tx/5Fm25yBm7q8dgM6N2ZBf3zT3rzJfF7iLLhFEhaDSqJZcMiFXey4HAKrBc3c7AjHYpSD3xpvWVkVL2gx4gLdbpZwM?cluster=devnet) |
| ✅ | #1 guard review | 41392 |  | [tx](https://explorer.solana.com/tx/YmbYN4AMG47QTKGtStFUTos6tEPCMrqcQmAitP8qcJjjEWbBm3U4tL7JpJGTBPYhHQqVF5HRqN9pQMaNRfPhqFx?cluster=devnet) |
| ✅ | #1 review record: Hold, reason 29 (RotationApprovalRequired) |  | verdict 1 reason 29 reviewed_at 1796479422 hold_until 1796479432 |  |
| ✅ | #1 execute after the hold, no registration (expects blocked, reason 29) | 28538 | kova: execute blocked, reason 29 | [tx](https://explorer.solana.com/tx/5Q6EX87FdvG4VrXksiGThiM9p4yFL6cgS8n2zExpHrzgbAUSyCrisR7RtCQD9PfLVsHBqYvG9UNsSvozWNaUjwya?cluster=devnet) |
| ✅ | upgrade authority is still the vault |  | Some(HjoG14a532AKeyegv5kHzMepCdpLNZrKyWtifEghXi2L) |  |
| ✅ | registrar register_rotation #1 (expires in 1 h, emits RotationRegistered) | 19674 |  | [tx](https://explorer.solana.com/tx/5f8Tq6njLfnPNQNXdBYYFMXXeJVyJ6ce6PcenSJUCPW53hx7fye2Su5yc28avk5S2dgUW1wbxojMYUtkhzQdQwuj?cluster=devnet) |
| ✅ | #1 execute with the receipt as the last account | 55798 |  | [tx](https://explorer.solana.com/tx/X4hRSd4ZqXvyr6hh3M5AhYq8tBL6TPsrboaXDt84qcV3MsPYqpjtccifcKV2npAswFmedRT3XpVNusGpcPjifjb?cluster=devnet) |
| ✅ | #1 proposal status |  | Executed(1796479442) |  |
| ✅ | upgrade authority moved to the successor (payer) |  | Some(4VG6wXfgJLJFFgxrLPSZzRfZqTqAgSzGcCSJwehUaP9T) |  |
| ✅ | registrar close_rotation #1 (rent back, emits RotationClosed) | 7403 |  | [tx](https://explorer.solana.com/tx/GNHBF9YcJd7ZXQHAhWYbXN5ouJucapnsoKHw7p6FPbRxmH9UE6DzwQVKXFvsyvZjzuQHPjmKYpUJ5utkYH5zcHU?cluster=devnet) |

## 28. an expired registration blocks (29); close and register again, then it executes

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | setup: target program upgrade authority payer → vault (payer signs) | 2370 |  | [tx](https://explorer.solana.com/tx/2iF9L6BvLgC69rKLEAk5jvW3s9TrKbTbMcyqRkW1xtHJueoZQE5sU7HKBu8umvEirQerF7EDyHoqyATDpnP3cQfR?cluster=devnet) |
| ✅ | #2 rotate the upgrade authority vault → payer: create + customer approves | 46959 |  | [tx](https://explorer.solana.com/tx/3MQcNoksGrzGhNrjLX4tvfyDGcgr3vhef2p6UEiGW83Yy8v96koQC7d1qdmGf3dTzPLxqjYJVTJvAWviEjR9gDHg?cluster=devnet) |
| ✅ | #2 guard review | 44392 |  | [tx](https://explorer.solana.com/tx/4KJ3P3keRQ1qYqCN1T6xiaDhXAPux8Fz2NNXED5AsQL6BFzNzUez1o46cRAtUPGET3vDLyw3C1GmtrQoLxsjfUrH?cluster=devnet) |
| ✅ | #2 review record: Hold, reason 29 (RotationApprovalRequired) |  | verdict 1 reason 29 reviewed_at 1796479450 hold_until 1796479460 |  |
| ✅ | registrar register_rotation #2 (expires in 20 s) | 18174 |  | [tx](https://explorer.solana.com/tx/iEPiJsNLcqy2MUUk2puSqArgSGDWAzWKSQYjLU1Wr1SFTvtXtVE5VekTfDoEyH95foCk5FfTL2cHiDmWDop5j6t?cluster=devnet) |
| ✅ | #2 execute with the expired receipt (expects blocked, reason 29) | 28937 | kova: execute blocked, reason 29 | [tx](https://explorer.solana.com/tx/Rd6xttLDpyj1XGuDMfXCdp1Zh9z9w8JeUYXNVWL4Q3WjQNpEevcBecpzyiXYbRAHTTmZk69n6iqAt4pUHEXKD17?cluster=devnet) |
| ✅ | upgrade authority is still the vault |  | Some(HjoG14a532AKeyegv5kHzMepCdpLNZrKyWtifEghXi2L) |  |
| ✅ | registrar registers #2 again without closing (expects already in use) | 9002 | {"InstructionError":[0,{"Custom":0}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x0 | [tx](https://explorer.solana.com/tx/VxfQvEbKz6hbPsV6VJFvbKxCCt3vJU93F8LcPPuTjyMjsYTLg31KGYhMmXzpP7iGx5wxDWFJsut7yY3vERHLMa7?cluster=devnet) |
| ✅ | registrar close_rotation + register_rotation #2 in one transaction | 25577 |  | [tx](https://explorer.solana.com/tx/4HMvVEBPWy7njVNzg2kdspFUfVQhAhbMveM16XJSrqtbtBEwqkGZo22qA2dUVrnQYPEQTc7HUeqBymW8czqNwW7N?cluster=devnet) |
| ✅ | #2 execute with the new receipt | 55793 |  | [tx](https://explorer.solana.com/tx/yFkiSNpA8uAuVmzNuGcXwgAuSEwfhgVdCgeFsT9ft9TdDNCj7JZYzYWrmKX2Jz1MasCGhvRq7ni78ZY5AzKK4Ho?cluster=devnet) |
| ✅ | upgrade authority moved to the successor (payer) |  | Some(4VG6wXfgJLJFFgxrLPSZzRfZqTqAgSzGcCSJwehUaP9T) |  |
| ✅ | registrar close_rotation #2 | 7403 |  | [tx](https://explorer.solana.com/tx/r4G9TFLMLJctKfAQWvZC38HoWDeM3vyt58uhZaJJAJJw573a5qU4DFWpk6aUSW7URxM9PGbLVzQWrQK71TErv4f?cluster=devnet) |

## 29. other authority changes stay rejected under "registered rotation only" (program upgrade)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #3 program Upgrade from a buffer (loader 3): create + customer approves | 53259 |  | [tx](https://explorer.solana.com/tx/mJL3omBY3yQ6iYMAwPxghMwwYyMMWi1bbwKGDXEDpbzKT65es1XnWqq8jvpQwBEFCM4GoMErMxd4EoSGVdZu5L5?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 39891 |  | [tx](https://explorer.solana.com/tx/5eHS1Y8EUSPtgAaXmsTE217T7odntP8oaXLqeygii5DgeFNWJxUujT1KXybphe8QvS9B3FxudTxHqdoWoU42YYPn?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1796479496) (expected Rejected) |  |
| ✅ | #3 review record: Reject, reason 1 (AuthChange) |  | verdict 2 reason 1 reviewed_at 1796479496 hold_until 1796479496 |  |
| ✅ | registrar register_rotation #3 for the Upgrade proposal (expects 6018) | 23836 | {"InstructionError":[0,{"Custom":6018}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1782 | [tx](https://explorer.solana.com/tx/2zn2axyViuB1yzaimvimF9Ehx7dxcd1rEqsRgRtY7ioGQQPivvXtC719xZEj2F8naWyjdqg9NgXGCKqwxvygDJxP?cluster=devnet) |

## 30. left waiting for kova watch: one registered rotation, one without registration

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | setup: target program upgrade authority payer → vault (payer signs) | 2370 |  | [tx](https://explorer.solana.com/tx/3RBBTWkPn25wDoMmtynUShtXMdS3vwiZe3bo5bw12J21MkT5UfVNxmuT4d7YA6cMabeHJztjk1Mz31jNVs1JyZYw?cluster=devnet) |
| ✅ | #4 rotation A (will be registered, left waiting): create + customer approves | 51459 |  | [tx](https://explorer.solana.com/tx/3czo7rCQUnUu2ZjFUzkaiRAbE9mpfk3EfKwq8sjNPdGFnHQLCyWGWe7P5neEufujv7Mrund34hohSKBg9zgteVeW?cluster=devnet) |
| ✅ | #4 guard review | 39892 |  | [tx](https://explorer.solana.com/tx/5Wx1wnv8CLwH1EkL9mCzApd8z9dtnMnn4qUzrcfZ7TbQoTSiiqvAahYUWjMexHo8JJuBg9Gs2natnC77T6CsZ18z?cluster=devnet) |
| ✅ | #4 review record: Hold, reason 29 (RotationApprovalRequired) |  | verdict 1 reason 29 reviewed_at 1796479506 hold_until 1796479516 |  |
| ✅ | registrar register_rotation #4 (expires in 7 days) | 22674 |  | [tx](https://explorer.solana.com/tx/5C96qz4YUXMChRuvN9UC7DoQM6zdqP7tZjGWcJ4SZT3iJ5cHQEeYeRATevdfur8U9qwksuwUYyE3NYx4zDD5eKLp?cluster=devnet) |
| ✅ | #5 rotation B (no registration, left waiting): create + customer approves | 45459 |  | [tx](https://explorer.solana.com/tx/4jUkasxFuNivKQ2sFhpNvcJ1SZD8AS7QRhbHqb56ngJBa3vhWeyj8m8Z2mZ7BXQCAhYvxvL4bUig1wVFYuuApsK9?cluster=devnet) |
| ✅ | #5 guard review | 39892 |  | [tx](https://explorer.solana.com/tx/2qXBbks5CvjTaHH8wNe3kEwoRC2iginbKXgFFDnvDQLxVJ7Mo7CZkCLiuV8Umvgu7QZwdmptoUMSFu1trwu1dczN?cluster=devnet) |
| ✅ | #5 review record: Hold, reason 29 (RotationApprovalRequired) |  | verdict 1 reason 29 reviewed_at 1796479512 hold_until 1796479522 |  |
