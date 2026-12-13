# KOVA live scenes — devnet M-TOKEN / M-LOOKALIKE — 개발 모드(대기 단축)

chain: devnet · steps 70 · pass 70 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)] multisig 6XjCaXLYJvhHFgtJBxrNSLkP9p2SJGsxREUpex6rphn / vault DtEbTmNs2DBSvzrrmJvunwJuf8egpZA7QuuVGU4St7mt / guard PDA CzA7NpUzr93rjp4VjAZNGszwnsrUzAupxLdVVdHNLzHK
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] P ELjG…XsKV = ELjGG891SE8Hp6pdozqQVhLgcLQfByCf5UVm63fXXsKV
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] look-alike ELjG…XsKV = ELjGG891SE8Hp6pdozqQVh1zcLQfByCf5UVm63fXXsKV
- [24. registered protocol withdrawal: amount read from the data, or proof every time] multisig 2igisPoMW7uMgEzEpRbB7ViR15M98KAZZnPSdZwsjTkd / vault 2QLxPZwMs47JahosHB8Zbyoxc7nP1njH2rLEFhZc6GDQ / guard PDA 3wFv2EMt7C1rTqYDhr86XRG8iuLhHo95KsGHYRU8mPYq
- [reclaim 1. close the review records of finished proposals (rent back to the payer)] reclaim: 12 records closed, rent 9331800 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim: config + book rent 0 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim total: payer 14258395532 → 14342266182 lamports (+83870650 lamports, fees included)

## 22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/5E4U6UHK49wPnXGzUunREL14NzLp16arfURTnCquPfPRDqS97yNCw1ovQU37bc8VL8L7vYydLjN4FpmdHqsDA8Ma?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 50181 |  | [tx](https://explorer.solana.com/tx/moPhdK6RPyTc2Fxypef8fQfQwPsGYifif7dFAs21e3y5qeojbgBp7EATVptLCFkeg1f8YgPsnmMmDJo3B3vrMxC?cluster=devnet) |
| ✅ | test mint (6 decimals) + vault token account + 1,000 tokens + recipient account | 27496 |  | [tx](https://explorer.solana.com/tx/3Fm2NJa72Mup2xyZB73Myc3Rc86uFDFwJh9aTv2MfqqfZCRZ8DesU6AQkNbpyjd6Jv4W1sdcaEKC6R49BdvzV3fK?cluster=devnet) |
| ✅ | #1 TransferChecked 100 tokens to a new token account: create + customer approves | 49456 |  | [tx](https://explorer.solana.com/tx/4P3su7rMzSqJYyg8kciGWJ5M4p4G2qQRKZRS5Wgq4anjDy1a6KxwAXXE1XGFHiPUqW3hfYdqYxNaV1NTwNT3gcZf?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 43135 |  | [tx](https://explorer.solana.com/tx/3JAUPyCDid8ipjEbuyXEgzDw3ZUasgAbwSoME3hDspi9zjPGrwqDvwE4YHnXgUwraaUq6X2TSua7rZJjJkK1fY26?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1797135401) (expected Approved) |  |
| ✅ | #1 execute without proof (new token account) | 45886 | kova: execute blocked, reason 25 | [tx](https://explorer.solana.com/tx/2m1YZzCb6nBeG54848JmqGgmyg5JXpNYU1Coc5cdop1oGig5sUQdjEsbE6r6NEZnVB8LtYxvC9TVcv8r8TARAnEu?cluster=devnet) |
| ✅ | #1 execute with attester proof | 86600 |  | [tx](https://explorer.solana.com/tx/xom5MUdEbFUF4bcosLze5sgd3pvfUsTtj2Cy59WoHu5a9PAESx5kvab2pKL3AqjQ3MTTWvcAsYW4bggd2BAkCau?cluster=devnet) |
| ✅ | recipient token balance |  | 100 tokens |  |
| ✅ | #2 Approve(attacker, u64::MAX) on the vault token account: create + customer approves | 48605 |  | [tx](https://explorer.solana.com/tx/47yz1aqg61d7A8UtXorxt4yjiD2E2NjQ8PtsG8ZKXjPfnX7HzUNv1BxCoEzHmmFJnUnUahCCHNu3ASQuEeLFgswt?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 42455 |  | [tx](https://explorer.solana.com/tx/3hqwV9MVPC2xjUvuUHwxGEXk4GoQBPnpSVsFefsQFXwwpPsAntbuXm7DzKE864Gp3unzspTsWcK3NWPTGi5sDg2D?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1797135408) (expected Rejected) |  |
| ✅ | #3 SetAuthority(AccountOwner → attacker): create + customer approves | 46422 |  | [tx](https://explorer.solana.com/tx/579k4qkksLNakhZ5XSi4uRno3P3s7uGxffsuRtQ1v3cf5A1jU3PTfvgpoXW52XEbKnYhNEb1VyTs6XEqj6CVTUL6?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 45414 |  | [tx](https://explorer.solana.com/tx/4cqcqYPi6vW1oQSvpq46Y5suzmvHUoFcD9W36SSe8ihEEA6X7bjRSi5GLe4bx2RiVymqfuhjfeqgAm2pT6tTzHYa?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1797135411) (expected Rejected) |  |
| ✅ | #4 CloseAccount sending rent to attacker: create + customer approves | 48499 |  | [tx](https://explorer.solana.com/tx/4p6zBHVpdiEVrJeaqR2iHK7QUpQGVtEr5mZWBf4YuW3NFeWQmTe6PPmWnsjr9NytJXnegbhcaJ36cPvXtjGAtCer?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 43967 |  | [tx](https://explorer.solana.com/tx/2PuCBKZaxfytTAU9jShLenKaiLWf2YH5pbVckgNZ4VB5JVMDaurX1gfgbwDRGaQePwcoCajYjaHryE3RWKFPzekH?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1797135415) (expected Rejected) |  |
| ✅ | #5 MintTo attacker (vault as mint authority, Cashio/Wormhole shape): create + customer approves | 44105 |  | [tx](https://explorer.solana.com/tx/2BuSXH3QFZWDqRJGGMTBY5mZ8ZtDKoTcTi3CiLy1FrANY5uV5gvTgxpAmBDYiuftU8bx8tjED8ZygNewsEEDBay2?cluster=devnet) |
| ✅ | #5 guard review (anyone can call) | 42457 |  | [tx](https://explorer.solana.com/tx/3QKCVeXs5eAEHDapkDNRqfGrgww8xX6ZRUabX6CRdPppzhD6M3ofZzNNnk1SLZDkjJHMi8AePtjEPHym2KWuGdAr?cluster=devnet) |
| ✅ | #5 proposal status after review |  | Rejected(1797135418) (expected Rejected) |  |

## 23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.01 SOL to partner P: create + customer approves | 43786 |  | [tx](https://explorer.solana.com/tx/46sFVyUG3RThFsQ48Tvx635gA85WWwsA77ikHcjCwpZnnoh3r3ATYD7xasPV5JjjfgVWac9uYbBu84HEETz3v9bg?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 45717 |  | [tx](https://explorer.solana.com/tx/5otQKhCbJUv6i35tEBuAziiUj7KD4xK1D5NoZj3YWoGwpXzY5bSyS4qVyPUoJRpnz7gesPcRqxMEeyznPKjPY4MZ?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Approved(1797135422) (expected Approved) |  |
| ✅ | #6 execute (P becomes a known destination) | 80494 |  | [tx](https://explorer.solana.com/tx/2DV66XQdtv8oZkQmANmgJ8fAYgFaiKrSnDTUUEzFKHDF7PPHNDn2E4tMdPxhKbsLaGwhrcQxe6tWqqdomaf5micw?cluster=devnet) |
| ✅ | #7 pay 0.01 SOL to the look-alike: create + customer approves | 43786 |  | [tx](https://explorer.solana.com/tx/2wQAXPvHbSThQkx5eyGXsCqBkRFTK7pBGWB5gnC5ALPGrD5VSqRtAGCdLrG3weQNJtC4XDuVcBRofn5KjiptczSS?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 41217 |  | [tx](https://explorer.solana.com/tx/3KuBiLwN8Ur38WCNsPgNFyWCxiZEwuGx4WmbgSUy6vDPEFup1zn2nhdTCDbzPgcFSXJoxg45LPuHFNTzaWN7tL1V?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1797135428) (expected Approved) |  |
| ✅ | #7 execute (looks like P, never paid) | 44492 | kova: execute blocked, reason 26 | [tx](https://explorer.solana.com/tx/2MjTpWzEDdMugWvMdY2h1MF9jC8FmDAyQN7MQdVa2quWiFHMGbH9tw9CMYmxGFWC2R5KVMiXhfzpHfUAzC69tsYf?cluster=devnet) |
| ✅ | look-alike received nothing |  | 0.000 SOL |  |
| ✅ | #8 pay 0.01 SOL to an unrelated new address: create + customer approves | 46786 |  | [tx](https://explorer.solana.com/tx/hcv8bHkNoagqeU5tcnhcqQ66Mm2LLkGR7z44j5EKRyiVTSYKAqhZFXxK4jfaDiLqWDLYpfnSGn7N1HG2ix7hXEd?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 41217 |  | [tx](https://explorer.solana.com/tx/3BDjovqHHxpABHuXd3KFGiZdwg5uJj6vDe9LmfrzwmJMbH1kQy5DbMu3eWKtqfcM8U8fjPiGGBS7nnit3krRUZ2y?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1797135436) (expected Approved) |  |
| ✅ | #8 execute (new but not a look-alike) | 80640 |  | [tx](https://explorer.solana.com/tx/5AxXnhpWgyTdHXsd7gcuVgdEfAN3V9JRn11iTLE5QjMcoEo6sLcCAErjAToQ2ZkBiq2TVXNzq1QQKBkK3vRACU8Y?cluster=devnet) |

## 24. registered protocol withdrawal: amount read from the data, or proof every time

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  | [tx](https://explorer.solana.com/tx/61XazMMnpJArp7jfDb5opMynNMjxrRpzhnQVCox14DSZp6PBr4XhjkRJ17hxpHpp6b7YLJ2BPafxc2Rph5VJYeBc?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 28179 |  | [tx](https://explorer.solana.com/tx/2FbwC556C7Vg3MiA4MjqVTT5WcwysZxhzep14ePU8w1nM6ijcd9ujapAvn48pqeSuCRoTGh8PJRhNTquciwCG3Q7?cluster=devnet) |
| ✅ | #1 registered withdraw, amount 48 lamports: create + customer approves | 50103 |  | [tx](https://explorer.solana.com/tx/5xsgzCTZaggvG5ykDhcRXrQt7eTpx2KUKHqSEHU57evMn2FKEL5B5XsXu8R57a2LFRbTWGgpA6qK9FmsQ2MUQmwT?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 42968 |  | [tx](https://explorer.solana.com/tx/4a3oyMA99KpXnCpud6FAtw11W7p2c63KMAEYt2n2Nq7CjJ33WJtG8SC9gj3sX2Tmri7ZGgdnJHR5SLQtmK8bKJNN?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1797135447) (expected Approved) |  |
| ✅ | #1 execute (small: no proof needed) | 90879 |  | [tx](https://explorer.solana.com/tx/5jozZyiGBK1iW2UbA92kfrVC2ugLmQS9FGvAp2p5PG2Zmqw7irLqycU8VhWrk3YT9rogVRPu6P9xEch7V55Zrcz5?cluster=devnet) |
| ✅ | #2 registered withdraw, amount 0.808 SOL: create + customer approves | 42603 |  | [tx](https://explorer.solana.com/tx/2qLNrrWu3qjobeG97F4wDfyAXz7dAhSVJxwFMP656CWiwvZrKBcFUjUpMGJTpm7vF14gNeq3zUvTTm1sY6ztiJtb?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 41468 |  | [tx](https://explorer.solana.com/tx/3R67bWcFXqVBarogzeYdTgb1TAQJPkR78wbLPPG1NzDfr7VXr6Yie7HjMRxukmk28iZp8rsz4Lj3kpXPmzYVxvCQ?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Approved(1797135453) (expected Approved) |  |
| ✅ | #2 execute (above the 0.2 SOL proof threshold) | 32807 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/2EXWqWvKpcRiU4asXtvV28qDRUu6cspa5fWRF3t4HLpbELKxCBM6NfXTAMQf9wxxKoRHFRRNGtgSrrsVEqxpRnmg?cluster=devnet) |
| ✅ | #3 registered WithdrawPnl-type call, no amount in the data: create + customer approves | 48543 |  | [tx](https://explorer.solana.com/tx/4bKimc8GUKrsnBfk2D2V33zSzi1qNXv5MsMTq5Lc7jFbg2o7Ttza8rQSn3dVzN5sZjP5tnmuT4FRhB2WWuoQbdge?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 42972 |  | [tx](https://explorer.solana.com/tx/fJkA3nwBYEgcKmtwXLWosBjbMjRkpBzDCG98Kk94XWFmSCBm6ge3eVdAwK4vWrN8ZnPE2d59e5caKz3hGWTHrEw?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Approved(1797135458) (expected Approved) |  |
| ✅ | #3 execute without proof (size unknown) | 32816 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/5yL4GFdmssJX1t9hfM1Afffni75GYLD3BnrvDB2ygdZWVo1KMYwe2G54QmxKXLcbfhfJuxMmVbiuCPgkLZBoxBZe?cluster=devnet) |
| ✅ | #3 execute with attester proof | 75100 |  | [tx](https://explorer.solana.com/tx/2irJd2UcMw3ATfXbn9MjQhjZ4ngXSUUnVVRT6YzhoMvg6wpEhTwtuGx2Ep7kPdiFsKzBHjrvKuPw6cttufXiw9xr?cluster=devnet) |
| ✅ | #4 same protocol, an instruction that was not registered: create + customer approves | 44043 |  | [tx](https://explorer.solana.com/tx/S2yjXRGK8i6WDuMrDxK7wQRfgbrvnN9LD8LiySjaKESPE6pM5ksCfRzge2F5Ybr2xLJxAjZFgpVuApeD2rUtocR?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 42570 |  | [tx](https://explorer.solana.com/tx/3bpPzELLnrJZD2EjrKbakZU6VPwQbFQDxowfLwvBrh2jkNaJk1zMGuuUargKDw2Lo8BA22qNUWvM9zmwG73BSStk?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1797135465) (expected Rejected) |  |

## reclaim. the customers take the vault SOL back to the payer (normal paths only)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #9 6XjCaX… return 0.03 SOL to the payer: create + customer approves | 43786 |  | [tx](https://explorer.solana.com/tx/238ja4vKQnJZt1X3xjYiGWsFVAPp5tpa5JBWMdU7hU4eb4M1uD5ccWCn4UzCkzzz9jwa3F8ukVB9yJXzMqKvYNp9?cluster=devnet) |
| ✅ | (observed) #9 guard review | 44217 | landed  | [tx](https://explorer.solana.com/tx/2ZpT1UVDgjvRYZGiaBmVo9n9NRPL6ZDz4GhvWnZwMPpReg8c7sJkV92sCtkicyPdjB9ZwAMPhSJf7fyAVerTQ5V8?cluster=devnet) |
| ✅ | (observed) #9 guard execute | 80285 | landed  | [tx](https://explorer.solana.com/tx/5ez2QBnWawuWW1bq8bmMVg3Hegv8ZhZqgjiihAebGu94rxurbe7uNBeSqyv2FgfekMqBP9uZfdHqi3MFCcUNqMB2?cluster=devnet) |
| ✅ | #5 2igisP… return 0.05 SOL to the payer: create + customer approves | 45106 |  | [tx](https://explorer.solana.com/tx/2LLPc77Fhn7pvmnxdAZP1keytfPKTVCasM86bfK2Pn3uUVvLDoPjXifqEsCCzSWEytwszTe9XwLMjKy1Q4c3MT5R?cluster=devnet) |
| ✅ | (observed) #5 guard review | 45945 | landed  | [tx](https://explorer.solana.com/tx/4KiAwVBvejezSYcyvdKrVqfdHTwj6xTG5zwbifPLAHMsiy1eZMwj9NGRTxT9n1ymQUmMCkF6FUmUzsTA38JjxfYJ?cluster=devnet) |
| ✅ | (observed) #5 guard execute | 80225 | landed  | [tx](https://explorer.solana.com/tx/2KfNPfvYZf8bxMZf7Js5sdrDeEdjsVbw5G4LjUY1n5cQDja2F3xrhGdhdwRQjeJFFHWzXM1e7vA9hBwvHXarQgfg?cluster=devnet) |

## reclaim 1. close the review records of finished proposals (rent back to the payer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) 2stbeF… #1 (Executed(1797135405)) close_record | 17032 | landed  | [tx](https://explorer.solana.com/tx/3mdbFj6AJ4EFKAoMDeLwC5pqJfZLczGeCZ4Uvbyp64f9EcHbHSVBUq1gYjuuLExWryfxcpTNSJmnwjtn7BebNJWB?cluster=devnet) |
| ✅ | (observed) 2stbeF… #2 (Rejected(1797135408)) close_record | 21573 | landed  | [tx](https://explorer.solana.com/tx/5e3CjpyspT32jfjh418hYEwtQ3XGScg1pW1SGzXg1pE2FL758K6iEpkBznhXecE2gzV4WKCtKZgwbsSomC4FYNHV?cluster=devnet) |
| ✅ | (observed) 2stbeF… #3 (Rejected(1797135411)) close_record | 18573 | landed  | [tx](https://explorer.solana.com/tx/3ofjKFaTTuRqhYKvRySYfeEoU4boRbDm4CUjQUBa9rjPfZ2Zidpj5p6pNzTaShXKh4fP2LUxZEaJ3aeaDdAyhSYd?cluster=devnet) |
| ✅ | (observed) 2stbeF… #4 (Rejected(1797135415)) close_record | 17073 | landed  | [tx](https://explorer.solana.com/tx/5cTfmrLHFp2qvi6g3pY8zLDE8NbHjG5dBFKVx9MifkVHqd5hoAdCevMsc7fsN1eoRGC967gtFwKxRTMSaUXvXefz?cluster=devnet) |
| ✅ | (observed) 2stbeF… #5 (Rejected(1797135418)) close_record | 17073 | landed  | [tx](https://explorer.solana.com/tx/2o1ymKsrwLw2MLmHBSn79GBigLUsZexXxiUfj5nwAScrQC7eZrEEtHHEaPj77tqqVoEVAqD2iEYFY9nCjrYymVAD?cluster=devnet) |
| ✅ | (observed) 2stbeF… #6 (Executed(1797135423)) close_record | 17032 | landed  | [tx](https://explorer.solana.com/tx/2vRgzuwUmvJDmDWqYz1SZRqzVunsyJLmT74391WHCnxs2aBL8yEyDc1bKrEWjcHZuBcYerRb5F3mcDfKDKhSKuDY?cluster=devnet) |
| ✅ | (observed) 2stbeF… #8 (Executed(1797135439)) close_record | 18532 | landed  | [tx](https://explorer.solana.com/tx/2hENRKbSqBmPyYPM12gRmm3gR8dzYMgcEaSW1z1gyANZZjcgmYmsEryVsgsp2zn3U186GDirz8nKx3f7Rf6ZZSJJ?cluster=devnet) |
| ✅ | (observed) 2stbeF… #9 (Executed(1797135470)) close_record | 17032 | landed  | [tx](https://explorer.solana.com/tx/2ykMVjrgZ4L3rog1mzCWZRj6dDcb1DQvWwnAUUtAoRZaqPin6hptKNhG76uNgsyQRSW8FEwpLPQSMiwZodK6AsA6?cluster=devnet) |
| ✅ | (observed) FgCcGh… #1 (Executed(1797135449)) close_record | 14032 | landed  | [tx](https://explorer.solana.com/tx/4bi3CoghCQfR8fKz4TQFngGBtL3GMNnKTcAbCsFHTj3wtHn6X7E8dVCXzFg1tXaQ9yMw47fwi34C96Bt9ux4KfBA?cluster=devnet) |
| ✅ | (observed) FgCcGh… #3 (Executed(1797135462)) close_record | 17032 | landed  | [tx](https://explorer.solana.com/tx/2DuRM67jFL9JN62TjW1ybpEFSuUrw9jSvHX2jD6Qmo18yUcHDXxMVRwUgVXJgWhaLCSB3PxzLFFY5HxuBiufSefs?cluster=devnet) |
| ✅ | (observed) FgCcGh… #4 (Rejected(1797135465)) close_record | 14073 | landed  | [tx](https://explorer.solana.com/tx/5sboU2PcTn1dfVHgsbshQWm9Do3KYkjrkMvZUHwtXDG41Lw5qgqHtGcG2gJDpcftwHeFMA2uFjr54pAGcTkQ1VpZ?cluster=devnet) |
| ✅ | (observed) FgCcGh… #5 (Executed(1797135476)) close_record | 12532 | landed  | [tx](https://explorer.solana.com/tx/4N2BWE1pfZ5yspzXYrneu7W6R9ZVZCzRgT3E9m2qYR9JZpWUTgao3hH3jeNq6ePZHJgoBWRBLHqbPPP7nVVT1t6P?cluster=devnet) |
