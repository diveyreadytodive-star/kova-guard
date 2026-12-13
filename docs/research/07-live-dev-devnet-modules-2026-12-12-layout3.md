# KOVA live scenes — devnet M-TOKEN / M-LOOKALIKE — 개발 모드(대기 단축)

chain: devnet · steps 52 · pass 52 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)] multisig FiYJfLasqwwcuZFkiGyAnTnMLXK68PTpoMJoViorHhez / vault 5ZctnK3GYS7atmrKAn7hRBiS3HvsCL5ZNk5y5LtRDykP / guard PDA W2LTqYwXRB7mq9ragoUDnQzu1ux8H4UkhtSn7Asdu32
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] P 9V2G…BED5 = 9V2G4hrsepv9Tf2GjxkJcTwpzNEnymiTmnkCAY4HBED5
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] look-alike 9V2G…BED5 = 9V2G4hrsepv9Tf2GjxkJcT1zzNEnymiTmnkCAY4HBED5
- [24. registered protocol withdrawal: amount read from the data, or proof every time] multisig EvQiRhyXXQGyDxVYexGSQcAHNCbDDeqT4k4GrQ4x4xrM / vault HYHACNNZUdsguwsY3btn15KQFmXTUMS1TPiFravS2moB / guard PDA 4EreQeddNfLA6CKR52vVDLNskUoovpRvNYkAdZqySkcH

## 22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/2MJ5eeRjfPnuRWWqxVHf3LZawH6nqiAw1XvjhpTSVe92jnhrNsvCGYJnYniTMcQM1ZxgPcQLGmkZqbSv2dkungq4?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 30680 |  | [tx](https://explorer.solana.com/tx/2XVCz3JMNNRvUsniBKVv9zJcXkv3hKqPY5tPp5StCkUshHYqgZvzdHGLHbEu3nnxJjcbzBcbse1pxQPjxTPGgmgt?cluster=devnet) |
| ✅ | test mint (6 decimals) + vault token account + 1,000 tokens + recipient account | 27496 |  | [tx](https://explorer.solana.com/tx/2NtEJodbqWmcwPLUAMBZKLn7tXJbTRiXYySPQT4D2fun25JAFXPhVLHRZuWKqMQd5dgZSoN891TeskiSBTj4qLqH?cluster=devnet) |
| ✅ | #1 TransferChecked 100 tokens to a new token account: create + customer approves | 49276 |  | [tx](https://explorer.solana.com/tx/5gBBumoEqoa9CDWft6nNpnicYde24AEe689YCfegYU6rNM5hWWcDdmk8iwARy1RyUWuV1rFW6m2BV25h3ouH47Cy?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 41746 |  | [tx](https://explorer.solana.com/tx/4AQqbXbTHpzJ6z8c8YLjZdX3PoUmhDEtMHh3yFd1WKskBGwmFmy8AGWmL1ptubLL9Hy8DvSmUfoNqK5kXK3MwUyM?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1797054969) (expected Approved) |  |
| ✅ | #1 execute without proof (new token account) | 45815 | kova: execute blocked, reason 25 | [tx](https://explorer.solana.com/tx/tiwDfj8oBSqUBr3cStLsHazg2CvrpVxqo7vEzzi3LGMDQjt5kW1bdXhsiqERH5G7t5aXTX4Wzn5KroRFTr9gBSw?cluster=devnet) |
| ✅ | #1 execute with attester proof | 86396 |  | [tx](https://explorer.solana.com/tx/5sEtT3R1GbybipfEh7mrqWNUpLtE3Xx98wH6WMidZmn1CdQ9uwLWj3n1WUfPw5DTzV7AserY9dZkxx4YJqJB3YCW?cluster=devnet) |
| ✅ | recipient token balance |  | 100 tokens |  |
| ✅ | #2 Approve(attacker, u64::MAX) on the vault token account: create + customer approves | 43925 |  | [tx](https://explorer.solana.com/tx/4fw2qGgCU3qg4BGFNtvJAkEkHNnAeiicPuPS5Y36EcK9hi1viKd8dmN2pEoqE6tXnqB1PUHcmrzmchTujubHHmh2?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 39514 |  | [tx](https://explorer.solana.com/tx/5EtK1paYeuyy6vDyX1KCvkXU6vVJESFnNjhqKhJxjvxhBHZwXQFjK4yzogCBPdL6okPXzrGuSRBz68DYTyCrXD4G?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1797054976) (expected Rejected) |  |
| ✅ | #3 SetAuthority(AccountOwner → attacker): create + customer approves | 44742 |  | [tx](https://explorer.solana.com/tx/2yLgQNZaCA2kudb2EHv1rf7KWJ96YHcP58hb5r34meiAMKWW2L9UHfd6d1RXQMCr66i2Thbd4PBhaTAZHeTK76Mx?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 39473 |  | [tx](https://explorer.solana.com/tx/Z4X9BwbhXxLex9wc3gAf3TxwkgfP3kR9Wgi7ouMdMv2gtFwnnYokSdi6Ry5dNMkEJmW5Jfma4L7DaV1pgEmJDjE?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1797054979) (expected Rejected) |  |
| ✅ | #4 CloseAccount sending rent to attacker: create + customer approves | 45319 |  | [tx](https://explorer.solana.com/tx/42oxFVkQrS1p5JdzxxXF5UGiH6gFjKmpJ1ZvEsf3CGn3KHRes2qMyMv17CU75j7SExGCw5Cz8AHYjMX3eypnb1Jt?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 39526 |  | [tx](https://explorer.solana.com/tx/76KfD5T6eR2TTPZD4NZLYb1zpP55uVRUGqhuEbuBwLugSQfPPzAMsphe7z4WaStwHr1yLw6RtqpRJXczdans4XE?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1797054982) (expected Rejected) |  |
| ✅ | #5 MintTo attacker (vault as mint authority, Cashio/Wormhole shape): create + customer approves | 45425 |  | [tx](https://explorer.solana.com/tx/47Ajpsh2bNPRiSN6Bva2RKMmy8eCVTEbUWQA9QxNk9zdxni7kFf7YmtUmDH1ttHaMvG2658jdkiEDrbE2AywV1aK?cluster=devnet) |
| ✅ | #5 guard review (anyone can call) | 39516 |  | [tx](https://explorer.solana.com/tx/vJabh85DXRbnvAs2Qy1nphacUFdCPgWZYDjgWQeucV7FfrZBQCN7Dqf6jEGN1zhvmMmfgTc3VhYKPLKzNjRH9kp?cluster=devnet) |
| ✅ | #5 proposal status after review |  | Rejected(1797054985) (expected Rejected) |  |

## 23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.01 SOL to partner P: create + customer approves | 51106 |  | [tx](https://explorer.solana.com/tx/Y34w3ZWSBzFxoZ5go4xXqWQJfXRwq8bCWgAk1GmKj2HrnXQkVH5N2Gjx1eY5KZ4m2rbCKqMGNdD3CvVWpwVPH3e?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 47328 |  | [tx](https://explorer.solana.com/tx/4T8CU5dmkXE5gCPrqS7jF55eYkSYn82UQTj1hrof96G7nVhPSitK2ZaHq7NE6dvEj1PNuAFeLTb4dtgLqmKVvZ6Z?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Approved(1797054988) (expected Approved) |  |
| ✅ | #6 execute (P becomes a known destination) | 80364 |  | [tx](https://explorer.solana.com/tx/4Yh6HHTYHk9K1efnJAugYcATdfdxs2AWyf7vD1eM297krTBfGXHtEkLMUQmqtBCkhabXrRQU3PjcoCNNZYvRztaN?cluster=devnet) |
| ✅ | #7 pay 0.01 SOL to the look-alike: create + customer approves | 43606 |  | [tx](https://explorer.solana.com/tx/3fGN6Cq3Hah2v6d8z1k85WK4W3VDGuTDb3CRLN5RQkjtpc1iKve6DeJp8VsLetC9UqHT9ZooXGfhftZmUdnqmu1v?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 44328 |  | [tx](https://explorer.solana.com/tx/3iWG1YziqivLeSmeVXnr8vzBwiCdihkuodCDpdwiBL2JxtsUbC9VbXhZsQZaz1ueVJCqQdFZFCmBmZjdaeJGLsWg?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1797054992) (expected Approved) |  |
| ✅ | #7 execute (looks like P, never paid) | 44444 | kova: execute blocked, reason 26 | [tx](https://explorer.solana.com/tx/24FUGqijL2q15ZrJauqhAGh4TGxnagtyVUm2zQAdHqxGQ4zijNEiTnYZQvkKhaqtEj4KMEKnYStvDzCY9gjhDunj?cluster=devnet) |
| ✅ | look-alike received nothing |  | 0.000 SOL |  |
| ✅ | #8 pay 0.01 SOL to an unrelated new address: create + customer approves | 48106 |  | [tx](https://explorer.solana.com/tx/xKHCnEzEaLinQY2hSXzotzdv4Ga9Gaqr9SC64FGWq33YMxiQXXu7siy3773gfTf7UkU1c8oGcD6kRwQieUJEWnH?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 41328 |  | [tx](https://explorer.solana.com/tx/3881XF8qF5nGCL3RNUqbAoHQ6T7VMHzZ9XwCkebSagGQe1VDY3HwfH9ebntacCvpRM6GncUGYDWmTGDYoexMUoo9?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1797054997) (expected Approved) |  |
| ✅ | #8 execute (new but not a look-alike) | 80489 |  | [tx](https://explorer.solana.com/tx/2j7CxSppMW3au4xmjGALXcQZe5cPq2o28hJ4UvVvJ9n6WU4a6Jymxd4zYKCxV1Vad7xn9Dzgb2RcNBw85bTjYPMr?cluster=devnet) |

## 24. registered protocol withdrawal: amount read from the data, or proof every time

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/MNRwHdPhQsNywbGxmCFwuzQdKuGZNTo2UyxM1ULzwgZMNTDsHzG4wR2xh9sEDvMbMsXTuc3aT32AFaU4iy26t6T?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 29680 |  | [tx](https://explorer.solana.com/tx/2YGVCpRvQ8aFUbmyp4CpyjcvhiKPxe4wUxwhDymP2zXPnAtfXW5xwpkGBTuR9yM9RKJ7Ct63mfNVQQgevwrCWHyy?cluster=devnet) |
| ✅ | #1 registered withdraw, amount 48 lamports: create + customer approves | 42783 |  | [tx](https://explorer.solana.com/tx/2oGD5HFMDRBSRxmASsG7sdGcufvKcf7CpRzLeDEqw1xEkjT3woEfnyhTWe8VpVKVroMaLGj67EcfBKwitubB5wLa?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 41357 |  | [tx](https://explorer.solana.com/tx/dYcyUcVHHV4QPZdxB22W8Z7dQJv71CPNWuaSVRwmXJKofTqAQt7RfTWAV6gnkRE94DLFGkciKzFcayT3m8oPtmz?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1797055004) (expected Approved) |  |
| ✅ | #1 execute (small: no proof needed) | 91211 |  | [tx](https://explorer.solana.com/tx/ee7jeC1bRRCUFf5Djw1S3PzC3r7AaCvaNYmVcxSyjm7q6LnxfqRXwUHCXbSEXohUb7W866T2mSzggsFgvJDm2JA?cluster=devnet) |
| ✅ | #2 registered withdraw, amount 0.808 SOL: create + customer approves | 47283 |  | [tx](https://explorer.solana.com/tx/LYtHzV6ebYn52EBi9TXkVkxNb6qaftre66RX5LLgyx82gsw8yaGAPUxuWsJcTniHaohi5qkKaWpCkTawfNuVAC7?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 44357 |  | [tx](https://explorer.solana.com/tx/Uc7nMENyHDxX49ECP9YnPziM7bwh5ivoAnFr4CEb2Qtq93FoWpfe1cz2N9vWg113zhwRUbAWyZdZnARsFDWTFEz?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Approved(1797055013) (expected Approved) |  |
| ✅ | #2 execute (above the 0.2 SOL proof threshold) | 32810 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/5761Q74DqH8E6heNW8hKURsi3Tc6b3ZD1zZqL1Vn4uf67qaW6pYyWuipszDub7aNsNLsRsx2dck2g7CN1XAHHMtA?cluster=devnet) |
| ✅ | #3 registered WithdrawPnl-type call, no amount in the data: create + customer approves | 42723 |  | [tx](https://explorer.solana.com/tx/dndj6iTUjUno1NMEEThWhLymF2S8tmugzmukijEPtm8B6A2nS2w9JtCqJWJ6FxiwcYyPEnNf2hcGZdXoQxkgLa2?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 41361 |  | [tx](https://explorer.solana.com/tx/E4ieLy37tQRNxBnHxwVgKTVhxUiLgsoZB6pbm72kzniEQ2toFogPF4KWkD2tk6pkBfFiSP7p2tc3jUkC2xQmbSa?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Approved(1797055018) (expected Approved) |  |
| ✅ | #3 execute without proof (size unknown) | 32819 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/5uhTJFCCiWoxNVhXjBUbST82d6JWwLrBqCML1ZfEjjqEFJcZLUKZexKuWHp4JpbmBU2PfLnwhjUzi8wV6Yz6ymbu?cluster=devnet) |
| ✅ | #3 execute with attester proof | 75158 |  | [tx](https://explorer.solana.com/tx/kdAtPfgvGC5xkynGnv5tBYD86T1Ejx51P92SrW7ryAJkigywMGv2JRPGW8UBXB2DcYK61jRCUtQSCHifpXyq3hs?cluster=devnet) |
| ✅ | #4 same protocol, an instruction that was not registered: create + customer approves | 44223 |  | [tx](https://explorer.solana.com/tx/4gxAYjxXttGREZc4h8EV5G4gCSddJ5CCiLW8Dpr5f4SBv8V9smfut8s7uuiyZG3L7oaGLeGRSYYtuhQAwuVzxeAh?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 39511 |  | [tx](https://explorer.solana.com/tx/38YqUM4BLvgL7yQQ5e9tNvRAzYgrJEvEUAZCDgXG9rDjF13EdQeWxeV8qSevYTxLLxUfwY2jnhntE6DUaqH7SNnU?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1797055025) (expected Rejected) |  |
