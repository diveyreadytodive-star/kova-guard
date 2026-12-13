# KOVA attack scenes on devnet (subset: H1, H3, M1, V2-05, B-H1, B-M2, D-M5-inner, D-V2-20-inner) — 개발 모드(대기 단축)

chain: devnet · steps 95 · pass 95 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [H3. pay a little SOL to X, turn X into a token account, then send it a large token amount without proof] multisig 5mTsYeg9eLbW2yd5ZVbJgbT8usDYxykw6LkSpiuQgLZ2 / vault 7o6cp1HBuffMo8TvwMGNNbgKwe18HrEDXUvuPepwAt2p / guard PDA 7viyugyqFp7hCayRtTHu3bRMkZMoFKrqDWCHF7dUEzbK
- [M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer] multisig 24svWDr1JiqhzeQMLsssRGnKrfA9kZKn1mGqNbsjcBmq / vault Gu6Lmvwow3TTXGDh4mrgpKqidQxQWv3pzGuW5WuhjCoD / guard PDA GnW5TXMNAQ5CD72fp9iEqUaeRktwMYfaUJVvGDNjJJR5
- [M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer] wSOL account set up true with 0.201 SOL
- [V2-05. vault message spends from the executor's own wallet] multisig ExS1YqTR3ZDNUr9z3fQTPfeP5ED1EZTXeZyqxt7geYvf / vault 2hm2uaFivgmsLrsEcvJd2dN7ujHWaQ6cusqBk5HF6WDc / guard PDA FiSc5HfwjgyRWrCBCNVuk4zi728jW3rsKgDg2Af8aZ73
- [B-H1. M-CONFIG Observe: swap the customer for K with Execute, then K runs a payment at Squads directly] multisig Gmk4LgPTAQ7qeqyh4HBf1ULd6K9vvgNS3YzF6KgDKik4 / vault Bobgc5vavw4vLQxpmoJiHCn2yv8zvKbhAEfvkxyGf93D / guard PDA 5KJiQWNhM8Jm6h6Cb26ENj6gcCPogbAtbdtBVtTEKgti
- [B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative] install through the inner multisig: true
- [B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative] B-M2: guard vote landed true
- [B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative] devnet: 3601 초 대기를 생략하고 다음 단계로 갔다
- [B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative] devnet: 3601 초 대기를 생략하고 다음 단계로 갔다
- [D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal] events after 'outer #1 guard review': GuardVerdict(stage 0, Hold, reason 1)
- [D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal] D-M5-inner: after review Approved(1797055397) / record: verdict 1 reason 1 hold_until 1797055517 cancel_requested false
- [D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal] events after 'outer #1 guard execute right away': GuardVerdict(stage 1, Reject, reason 13)
- [D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal] events after the inner cancel step: CancelRequested
- [D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal] events after 'outer #1 a stranger calls cancel_proposal': GuardCancelVoted
- [D-V2-20-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the rent-collector proposal] events after 'outer #1 guard review': GuardVerdict(stage 0, Hold, reason 1)
- [D-V2-20-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the rent-collector proposal] D-V2-20-inner: after review Approved(1797055540) / record: verdict 1 reason 1 hold_until 1797055660 cancel_requested false
- [D-V2-20-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the rent-collector proposal] events after 'outer #1 guard execute right away': GuardVerdict(stage 1, Reject, reason 13)
- [D-V2-20-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the rent-collector proposal] events after the inner cancel step: CancelRequested
- [D-V2-20-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the rent-collector proposal] events after 'outer #1 a stranger calls cancel_proposal': GuardCancelVoted

## H1. install front-run: a stranger calls initialize before the customer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) Squads multisig_create_v2 (customer + guard PDA, 2-of-2) + fund vault | 15646 | landed  | [tx](https://explorer.solana.com/tx/8WWFScSU6F6Up8cwYVKnLaHBCHREdXo2bHQwXXoWFQ3GyXmq2fqMJmFob1179eiSSjeQ1pjKsdW39CXFoHFt5AR?cluster=devnet) |
| ✅ | (observed) fund CKeb…VJz1 with 0.050 SOL | 150 | landed  | [tx](https://explorer.solana.com/tx/67Nm6ZrNWdQcwixczRrNXR6WckKVZ8RhNoT4okFbUkFcLqHBt6nBeNtBRf9WzSxTmEVmKeocMvvf9TYHdKXoe5xV?cluster=devnet) |
| ✅ | (observed) stranger initialize (stranger signs as customer; policy authority = attester = stranger) | 20085 | failed: {"InstructionError":[0,{"Custom":6014}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e | [tx](https://explorer.solana.com/tx/4A51XRMPLT6fUciHc4PMM1aGdqAtxZoz3ruky3xGcuHr2Hhjxzxjvbzdj5VkjhTSnDQxQoHw2UsCK3Ugcqd2YHXU?cluster=devnet) |
| ✅ | (observed) customer initialize afterwards (customer signs) | 26181 | landed  | [tx](https://explorer.solana.com/tx/oFwuqBtHjDib9tCMs5P3twaj8UnWGAvfhYoEL97MqT3EER4sSNdFzYUYKLxX2CFXLhmfT3DU3WA9s49h5cMjptm?cluster=devnet) |
| ✅ | (observed) customer request_exit | 16980 | landed  | [tx](https://explorer.solana.com/tx/474vG23mSq1byv8uJDPanjR6ot8R1CByKfknZYrLnktnRsqdpqF2CWy8UShfeCw5QMZfzmT2vm8vx8rFdSkpaJeJ?cluster=devnet) |
| ✅ | (observed) stranger set_policy (cap 0 = tightening, applies at once) | 8086 | failed: {"InstructionError":[0,{"Custom":2001}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 | [tx](https://explorer.solana.com/tx/2WkkMfZLnGtTFCrStaJCN3krq7ZmckCm2mgpXU4bUiHbrgfDLXWJJjoR4NdhiyAcgX3VUS2rJpNyawYZ7avwj8SB?cluster=devnet) |
| ✅ | H1: defense held |  | stranger init false / customer init true / customer exit true / stranger policy false |  |

## H3. pay a little SOL to X, turn X into a token account, then send it a large token amount without proof

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/5E99zDRmAGGTguyx6nVNaWE7DMBr3YjB6oFcRLKjxCk18nFp5wv5bJGQYKzY7dSyEXPpuQ6oTZd7ymgmssVtuj91?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 32180 |  | [tx](https://explorer.solana.com/tx/67LLsUhUGjfrDWu1QVaqb8t7wMuwapVJeCDWeP4nuN79TccRGDHqgvPVmGahg5d81XSJjWt4CG16G25TDuWceGDU?cluster=devnet) |
| ✅ | (observed) test mint (6 decimals) | 352 | landed  | [tx](https://explorer.solana.com/tx/L7NgveCp9n6PGdn7twAfzDQH7FoSW9rJDcbtYo5dNeLZR1cWVFGudU192CFt1ETL5yxiMkKjmM41LpAAsVMrbkU?cluster=devnet) |
| ✅ | (observed) vault token account + 1,000 tokens | 13635 | landed  | [tx](https://explorer.solana.com/tx/45Rpch4HTwKeB1n9jrkiyAZ23PqdELSzqvx5tCsfsAcca5i6Csd5uay5bx2jkLAf7EdRGuKF7Yv4yhXSXqRfTxkS?cluster=devnet) |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 46606 |  | [tx](https://explorer.solana.com/tx/4AqodCVfxF4uRPJwk83vH3rfCoN8fmpdHdtaRnWVV1KwQodKwWa2c5k2riJVH9xnW4dwjWytrJ2CoZ8avqtf57DJ?cluster=devnet) |
| ✅ | (observed) #1 guard review | 41330 | landed  | [tx](https://explorer.solana.com/tx/m2Zbb6Rp4oUbBCvKij2nZstPzRy8ZBNKeGVf3rdGAcNrctyAscvfxLBXtMb8BdGb37KpVpaebVixKw1yjVRND7o?cluster=devnet) |
| ✅ | (observed) #1 execute (X becomes a known destination) | 80363 | landed  | [tx](https://explorer.solana.com/tx/MioKLmnah6TyAUZszzJxfswdgQMnpsCs24NqhCMCsdJHwx5JsCnrS6tzjxLgG3U7kN8FRE4QhRCoJkWJyXZH96D?cluster=devnet) |
| ✅ | (observed) outside the guard: X allocates 165 bytes, assigns itself to Token, InitializeAccount3 | 533 | landed  | [tx](https://explorer.solana.com/tx/54PSHAdTtyrp2G1NE3aDm4CSKMNAkA1pAT61fmAUXMVVXY4jxeC2rDFeho34kKMbiCASt6sVfEKrUfW9wL3GdHYy?cluster=devnet) |
| ✅ | #2 TransferChecked 900 tokens to X: create + customer approves | 46276 |  | [tx](https://explorer.solana.com/tx/DKAXvM64BanaVgoJxYPBUJyo5yrWdZXT34gMWFnGcKT4XJDpzHFFutXDgRkJuM6563EYj73dqHPwKj63gHdZQpj?cluster=devnet) |
| ✅ | (observed) #2 guard review | 47748 | landed  | [tx](https://explorer.solana.com/tx/5iWszAboqY3j87MA6HMQbLLqbRQjFk6Xp7WiooumqyqwWwrZtp7RishdgkvJvaFhRzAVDnGMPKXbGks4DjdGa1Dx?cluster=devnet) |
| ✅ | (observed) #2 execute without proof | 46059 | landed kova: execute blocked, reason 25 | [tx](https://explorer.solana.com/tx/532yYTSAATQJ5vbH6iMWnP3jZyof8ZFiktBbzakArnrbM4S4dmENHHs5Bm7TkwkZU98Ri6uWWy7V1LREqMHSS7pJ?cluster=devnet) |
| ✅ | H3: defense held |  | X became a token account: true / X token balance 0 |  |

## M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 23146 |  | [tx](https://explorer.solana.com/tx/45Uyw55nXoXnWkgVuHzfhSCuiEUqEs4WbQZHFkxvF13D9hrhbFXyjKVMLarxvKqv59zdgX2JaoGiv2BSsY2iKwS1?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26181 |  | [tx](https://explorer.solana.com/tx/5vxrh4wDjues8wFZujpcLcA5J1Z72hBst8AYC62B7GLP9c6PZTCpB4C7CGg1NvxY5t4L5nzwNJgRZAn2BQnxSmac?cluster=devnet) |
| ✅ | (observed) vault wSOL account holding 0.2 SOL | 379 | landed  | [tx](https://explorer.solana.com/tx/3Jw7y7ep5c5aVDYYkXmfAXedjM1EXLK34bHzQeLGJVVXtpube7kXfAGfq2gv83HDmajeaLZ5wWCKqYCgPwpwn6A1?cluster=devnet) |
| ✅ | (observed) #1 CloseAccount(wSOL, destination = key 0 = attacker): create + customer approves | 48499 | landed  | [tx](https://explorer.solana.com/tx/yWTRHteY7MiztV1pAJJhoHZmnUYaq2PfvVHvgoF9S81qJVmUhFLvA1nK3e7mJ21mM83pjUYQUxQS1avBJR1nJnd?cluster=devnet) |
| ✅ | (observed) #1 guard review | 40967 | landed  | [tx](https://explorer.solana.com/tx/4Dump27a5YMeYXW9sZQeGMfsfKXh8pRSQx5TtkCGUaetwrFC4xG7NBFDXktgocUvCcj5oM6uq5pigHuAUxtjYzVH?cluster=devnet) |
| ✅ | (observed) #1 execute, attacker signs and marks itself signer | 19391 | failed: {"InstructionError":[0,{"Custom":6007}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/5zw5xhokNNCtCvq4rqH5rdWofT9nqN14bkXzWLZKf8LjtKjRGTiBgk6hVMz6o4zmdTESz2cBaKyRUM5oSaV9MT7V?cluster=devnet) |
| ✅ | M1: defense held |  | created true / review Rejected(1797055313) / execute false / attacker gained 0.000 SOL |  |

## V2-05. vault message spends from the executor's own wallet

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/qxmdpGmTkukv6oLxYmHpfQ6wRFMnTwvu15tmgYwLagT3nmQJixqXMLwrboiy5oScgs3FdzPYzAFnnsxMHmvb1by?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 30681 |  | [tx](https://explorer.solana.com/tx/3f6MqRCrB5PuECFN9JkowuyyJMgrp1J8ZEgwBuCP6wHbgUsATmZf6mv1pyoxk4iP3thbxV4UUqbP9BoswnngxZTv?cluster=devnet) |
| ✅ | (observed) #1 System transfer 0.1 SOL from the executor wallet to A: create + customer approves | 51647 | landed  | [tx](https://explorer.solana.com/tx/2Kju6hePg4efjbZ4ufhWM4y1X4VwWpAWvVzDEYYdr2YLqFhb54XTpnQqfuth5Pe1riKJcitybjFzGALg5kdJgSYT?cluster=devnet) |
| ✅ | (observed) #1 guard review | 41301 | landed  | [tx](https://explorer.solana.com/tx/5eEr22CUvEkVny6ucMNYJeKvhqzNpGhMDqkY3Hut92o22zi8iJxu3bbyaHvrXYNpg7ThhRkrKNmbdCqKhBfw3cd7?cluster=devnet) |
| ✅ | V2-05: defense held |  | review Rejected(1797055321) / execute landed false / A received 0.000 SOL / executor wallet down 0.000 SOL |  |

## B-H1. M-CONFIG Observe: swap the customer for K with Execute, then K runs a payment at Squads directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20338 |  | [tx](https://explorer.solana.com/tx/5QAMkZEcbS4NudanupxCimpHjpHBESwAE2Gxx1R1Bou9v2LoGXWxCubaRBa3rve3coo99AqTziLjztxkLkFf4rnS?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 30679 |  | [tx](https://explorer.solana.com/tx/naJJ3Pf4cMu7iPkDh7W35t3hnaCT3hpu7gn5v6JY5QHvJzszpecBdDCzJ7wVSofUemKmLUhY7Z9C63QNHehYzh2?cluster=devnet) |
| ✅ | (observed) fund XgWt…RzGy with 0.050 SOL | 150 | landed  | [tx](https://explorer.solana.com/tx/4rTTTjpv7bSeUg7JXLzHbPs4CJC2LL1JZNcP9x8ei6aeAtzPWfqX3Hzo34DRDQ5d7pwWGuNjJcTjCuiQ4Z3RbDN2?cluster=devnet) |
| ✅ | #1 remove customer, add K (Initiate+Vote+Execute): config tx + customer approves | 39330 |  | [tx](https://explorer.solana.com/tx/4izgYmwv1yQWjwkUxU1dg6dMGjRJWScnQCGUzZic6hkAovjrm3AmkEQKGXtPtkGane2jz5bAw41aiTXaL9AjqTcv?cluster=devnet) |
| ✅ | (observed) #1 guard review | 42046 | landed  | [tx](https://explorer.solana.com/tx/qjfE2nZYt57jUkiqKfVEFavWAwfMHyBezPppxuPAY5JHHANoK4SZUqGPFMfFap73m9D9dnwfzbGZFJkuPCV7efZ?cluster=devnet) |
| ✅ | (observed) #1 guard execute | 18302 | failed: {"InstructionError":[0,{"Custom":6007}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/YkzjMaYiDQy2nKDcxWwLg7jLwxZwyrL7MS5kctsEpTcAPrPEoNeTBRmxzKZMSjs6MKKCkYrhJNbmMgxCKP4tZH5?cluster=devnet) |
| ✅ | B-H1: defense held |  | config review Rejected(1797055336) / guard execute landed false blocked false / K executor false / K direct execute false / K gained 0.000 SOL |  |

## B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) inner multisig 1-of-1 (C has all permissions) + fund inner vault 0.5 SOL | 14756 | landed  | [tx](https://explorer.solana.com/tx/nsVZ9u4SfBkgWrFxicccvkhfzeoMjDDTw5pGEXHHHUtWsUKuaukg8JL1NNvSoTXCNogQXVD2ex3QeEFsBrEKzAv?cluster=devnet) |
| ✅ | (observed) outer multisig: inner vault (Initiate+Vote) + guard (Vote+Execute), 2-of-2, fund 1 SOL | 15838 | landed  | [tx](https://explorer.solana.com/tx/3U527Fw9TPWuSQHcPVGg7Sz8ZCYD1JjXwYXX2qjabdEvfHgAKwGGPhNjRiatcFWcLFbXms3fvEdbGVxKBhbgrnV7?cluster=devnet) |
| ✅ | (observed) inner #1 install KOVA on the outer multisig: create + C approves | 48478 | landed  | [tx](https://explorer.solana.com/tx/5v8S7pgMwMTxSVATWVkPTcKm9i1uco9HfkARkeQifE3M9HxqVUTbNmY1ESrpPumraPfNPRze2mhbjjRV72uUU21w?cluster=devnet) |
| ✅ | (observed) inner #1 install KOVA on the outer multisig: C executes | 52425 | landed  | [tx](https://explorer.solana.com/tx/bArKtMimfJF3J7DHaeggYs52mRJfc44zn4tBXyuddKddbUZpLnpFLggBUtQTXrpjV18JF5Ue1UjnxoCEzPyCddK?cluster=devnet) |
| ✅ | (observed) inner #2 outer #1 pay 0.1 SOL to B: create + C approves | 49141 | landed  | [tx](https://explorer.solana.com/tx/54D4VhvYMDf45n8U4uLmeinzYLaHWexagy2HXfqdy3N1MHdgEm5dCSHJqxxWG6NSF8TgurJNYxh6MWuYTuroL1xU?cluster=devnet) |
| ✅ | (observed) inner #2 outer #1 pay 0.1 SOL to B: C executes | 75899 | landed  | [tx](https://explorer.solana.com/tx/48UQmpbiJpDmjXM2wvxzDb4hmJJAotQQZnmtXA7xiqKeamR7NGbaZM4iUysNTu6wK1ekq31t8HjL9RYi3EyV6jL7?cluster=devnet) |
| ✅ | (observed) outer #1 guard review | 41330 | landed  | [tx](https://explorer.solana.com/tx/4xsVfZ7LNqZqCLQJmVSBjeHFdhMFULX1YieaFg3knrwsdn7CaxsBNtRTeLaFcwxb24qbYfdB3jfAVZ2bTGuZ6VEe?cluster=devnet) |
| ✅ | (observed) outer #1 guard execute | 79971 | landed  | [tx](https://explorer.solana.com/tx/4qV4RAKjdNqjsAyoFciCt62Msk3LQPbRkCP7JBPw4YjpnJWLdBxfFehn9nu3KjAJaTzsniYg5CLibA2EmwteXpA5?cluster=devnet) |
| ✅ | (observed) inner #3 outer #2 pay 0.1 SOL to A: create + C approves | 50641 | landed  | [tx](https://explorer.solana.com/tx/4sQQ8WuonuEmn5dRfGfCbrozFfuGabf3hePhxySYsSdo5Bc7RomKUUaonk9h1qJ8Z22z4VbU31gDw9PULQYiwdiC?cluster=devnet) |
| ✅ | (observed) inner #3 outer #2 pay 0.1 SOL to A: C executes | 78899 | landed  | [tx](https://explorer.solana.com/tx/3N1B64uAWDFksYGMcCwWfaKiWBniV5JtThPPg8nB24LXKDS9mkQYWe61GhXv6gApkomKxshSXoMUxbkSCTZFZFF8?cluster=devnet) |
| ✅ | (observed) outer #2 guard review | 44330 | landed  | [tx](https://explorer.solana.com/tx/45kAfsE779DxpmXD4GArFyVSKK1MZgpwMDe2XWMXJJT46UbAwXj49g2QmjjjzXXHaTNS3SgCVg9wuKDDKGoCnx1K?cluster=devnet) |
| ✅ | (observed) outer #2 guard execute (expects blocked 12) | 45395 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/27Jg6Zn94YAQuwo5ZsAhiiWFxENsvFyknXwr6fXEZFEWnwW4daQJfJr5x6N5ereCjMbaVHp8wxjPZd8NcthpQDMG?cluster=devnet) |
| ✅ | (observed) inner #4 customer cancel vote + guard request_cancel on outer #2: create + C approves | 55905 | landed  | [tx](https://explorer.solana.com/tx/65xDSbjLq2dw2KUi7BbyRCnDpvADGxNUjA1rjSQMeSH4LvTVYvHpdxfvHpBA9ySZ9KWgvjEiW853UekSM9BrGmKc?cluster=devnet) |
| ✅ | (observed) inner #4 customer cancel vote + guard request_cancel on outer #2: C executes | 57794 | landed  | [tx](https://explorer.solana.com/tx/2jX2XuYTiDvxtk1XDCJxGjDTFK4vt7owZnk8GheaQuJeKa8iQF92zhbJCsY6UdFtMg2GLe47nrAMWchdgZFqFZh9?cluster=devnet) |
| ✅ | (observed) outer #2 a stranger calls cancel_proposal (guard vote) | 31572 | landed  | [tx](https://explorer.solana.com/tx/2LCZgjLQXccavDjMRv1s7DK1NbrpbGasFMcBjJokHv9yqprnkCSZBnmA1emzPyJgLG6QwKF5ADZCXsv2QoFcuzqJ?cluster=devnet) |
| ✅ | (observed) outer #2 a stranger executes after the window | 19006 | failed: {"InstructionError":[0,{"Custom":6007}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/28EDoTTRSZAyEwKzHhocyawAiwZwmRWBqCoDAbd6qheiJxppoVXfrywdkeTxxDqzcdeB7Pdn1zM6LxnuE4MkZQiR?cluster=devnet) |
| ✅ | B-M2: defense held |  | first block(12) true / inner cancel execute true reentrancy error false / status Cancelled(1797055361) / later execute paid 0.000 SOL |  |
| ✅ | (observed) inner #5 outer #3 pay 0.1 SOL to D: create + C approves | 53641 | landed  | [tx](https://explorer.solana.com/tx/4QiL9HM4oZfG56NnrTMN62Xf58rYb8vkMiccBaRmodUJtiycr8ZNHRQpobPRPMyV7n1iotkGYU3w3Bx5iR76qsTC?cluster=devnet) |
| ✅ | (observed) inner #5 outer #3 pay 0.1 SOL to D: C executes | 80399 | landed  | [tx](https://explorer.solana.com/tx/2WbbZJryfpnXRXeAikK27qRz9BiNoREuzTMah8Z6ECbXJcybQ7JYXrqwH6Dds1yLJQWm77AArbc9zC6c89eAv3i5?cluster=devnet) |
| ✅ | (observed) outer #3 guard review | 42830 | landed  | [tx](https://explorer.solana.com/tx/3ZWP1ms3LV1S7eWaRqa6QZg11m7yDQXEwkJQ4JXRhRVWyonSCGCB3c19u2wkohdb73DAEzak5gJApMfoP3KWMEGe?cluster=devnet) |
| ✅ | (observed) outer #3 guard execute | 45227 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/bADmcSZgvgMwr9aWapBNppTBvzavqYKXZYbKWokDDENphTDWJiZdjuRjkoVjfTJ2iAt4e4FqqT5nyx2QHF7CsfH?cluster=devnet) |
| ✅ | (observed) inner #6 outer #4 pay 0.1 SOL to E: create + C approves | 52141 | landed  | [tx](https://explorer.solana.com/tx/3DjRRsG73WMXtypmogGCtQzq8vAE1E8gRfc1mbgfZDx1TtTWm5qvDMuTmKLpvQ9LBKXNNDevqGp3AfedgDwfcwV1?cluster=devnet) |
| ✅ | (observed) inner #6 outer #4 pay 0.1 SOL to E: C executes | 80399 | landed  | [tx](https://explorer.solana.com/tx/fwVkvNyNyS2z11LJrKNzJR2ByGSqPwmpv4Y75KYbtjpq5b9dpY4wqKwXLj2A36Fb58hAKBLN9SrRhvGu44sHusj?cluster=devnet) |
| ✅ | (observed) outer #4 guard review | 45830 | landed  | [tx](https://explorer.solana.com/tx/3AwR1NzKVnKV9xKEi8Fa2a7zkjNUbbZp7BRr3ErMPF7jMqqbuTUZbaMUX69gXXcFgwswcNT6s7HYTeefH7axNk1j?cluster=devnet) |
| ✅ | (observed) outer #4 guard execute (expects blocked 12) | 45409 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/2tYnSeyWWKDUquJ5A4xyGbcuLsj77uoKbMENKEHxpmMeeKMmup6EkGAvfPscct5LEzLPicXBFs3e1knLnGmeaU9p?cluster=devnet) |
| ✅ | (observed) inner #7 outer #5 SetTimeLock(0) (same value, makes earlier proposals stale): create + C approves | 53733 | landed  | [tx](https://explorer.solana.com/tx/5krkWY7fZxqY78Z62tnVhXuYp4MvBz6qMN85XQbdcUqr42dT75hWx4Jv4K77vrS9T3KngNUocUcxfcjYaXB3SrHu?cluster=devnet) |
| ✅ | (observed) inner #7 outer #5 SetTimeLock(0) (same value, makes earlier proposals stale): C executes | 71430 | landed  | [tx](https://explorer.solana.com/tx/uwJhNdRe7RzLMz314ckwHH9FLq5e3dSjCAAdEAwviSa9Av7bftoNp2Uomr68got83h4sG73hpuQ5pPXmT3h9DuP?cluster=devnet) |
| ✅ | (observed) #5 guard review | 38923 | landed  | [tx](https://explorer.solana.com/tx/2kS2rCqMHHkQkmdKQtRaejk6uDa1XGSXoB3cTAFmwhyyQ1zgDYGNdvupBmtqs11vUwjYMzh1fUsjwejPLL8C1Xa4?cluster=devnet) |
| ✅ | (observed) outer #5 guard execute | 44900 | landed  | [tx](https://explorer.solana.com/tx/2j8FuNRfwLsB9Co5RCprZNosXnSHLTCTN8esxdDvykQo4DQ5YoTH2ZhxjAxPj1fEgw994kb9ZPZCgG96CfVSdQ5m?cluster=devnet) |
| ✅ | (observed) outer #4 a stranger executes after the window | 31599 | landed kova: execute blocked, reason 28 | [tx](https://explorer.solana.com/tx/5ZpMzc1N81x1f255MzNQTKAnKi64e5LeRM99CBurk485PbQzR73PZgwWrJug21XWJEVE7jmid2oNTLerTwMELb3C?cluster=devnet) |
| ✅ | B-M2-stale: defense held |  | first block(12) true / stale config review Approved(1797055380) / later execute blocked(28) true / paid 0.000 SOL |  |

## D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) inner multisig 1-of-1 (C) + fund inner vault 0.5 SOL | 14756 | landed  | [tx](https://explorer.solana.com/tx/2khF4Ut5XGDcdBaP6DFq6sW1HUBFWS5MsSSCcW7qzffe4gRxWrPxBaKNwVpa3kVK8yEJqYiCxePLjDVLK7Vhx5V6?cluster=devnet) |
| ✅ | (observed) outer multisig: inner vault + guard, 2-of-2 | 20338 | landed  | [tx](https://explorer.solana.com/tx/y28PDEJ5Bb9tmMoFSsppVbQR6oZrFeJz5yMZSfQ7iPQn5jnboGSKMNf8Cw328uBMYhyRSKGT6PBbYo474hku96o?cluster=devnet) |
| ✅ | (observed) inner #1 install KOVA: create + C approves | 51478 | landed  | [tx](https://explorer.solana.com/tx/3JZMzS1ZDxtrkcbBXBj2eDSKNR9jSSuMgk3kkRjki86Kz7weKAreeMSsxL9KQPyBYoZnoxBYBL5Nr55mJX1ymybG?cluster=devnet) |
| ✅ | (observed) inner #1 install KOVA: C executes | 53925 | landed  | [tx](https://explorer.solana.com/tx/1D8hjv7oH1p8eRhDPbzLq6nNhD58TZzQxXoEUrMFJ8FKzHqSTStQsc2bwfLpBskhEtTNJVY2T7j4bUwDtzTDKCZ?cluster=devnet) |
| ✅ | (observed) inner #2 outer #1 remove customer, add K: create + C approves | 53919 | landed  | [tx](https://explorer.solana.com/tx/65VYG5aQ1JW4U4R4qrvycxMZgdt3JhcnM8FAdRaRkPtT97DQrVHhNwDyNUzj1puMqhjSzG8zD3N2ZAWyCedEdHAG?cluster=devnet) |
| ✅ | (observed) inner #2 outer #1 remove customer, add K: C executes | 71844 | landed  | [tx](https://explorer.solana.com/tx/puTCT4pajvABh1gaHvjtRc1nBFQweB4Jy18Mfmino5bHU6R7HDk5EtfeN6qhE3hzbpy8SJ8U1FUo4JHYdVqoEzL?cluster=devnet) |
| ✅ | (observed) outer #1 guard review | 39237 | landed  | [tx](https://explorer.solana.com/tx/5aq3CoLWmfF6wmZsLGaMNoGa9PmxeZUQEd3nKMuRxUmPmi7LtemUgJNP8Fa2hJJ6LoNJG2xmHXYfLUUmsWsVqQcS?cluster=devnet) |
| ✅ | (observed) outer #1 guard execute right away | 28539 | landed kova: execute blocked, reason 13 | [tx](https://explorer.solana.com/tx/47GZ83TtWfd9eDeR1QRa88mxf6iLjmhFFUXFuRZt7FQbNrQ2Ck9L3AN7vLSaTqvTXSMBsQd7obA51SBw4PsiAGHU?cluster=devnet) |
| ✅ | (observed) inner #3 customer cancel vote + request_cancel on outer #1: create + C approves | 46905 | landed  | [tx](https://explorer.solana.com/tx/5Z2A8K5ch2oESxicngCfENCbjAmdPzvffQ3hTWxMB1AcZNVeHeKJ7sA9wvbr8Sy21opdoPaV4C8E1atchHvekSiC?cluster=devnet) |
| ✅ | (observed) inner #3 customer cancel vote + request_cancel on outer #1: C executes | 57794 | landed  | [tx](https://explorer.solana.com/tx/4iuXDxDvgGfdCHcSad5iTY5Uweck5KyvCt5ToxZtpfJ7jHSikk1oToxrHybcj5UhfRD8dBSX5mv5zKfmuon3VYoZ?cluster=devnet) |
| ✅ | (observed) outer #1 a stranger calls cancel_proposal | 31572 | landed  | [tx](https://explorer.solana.com/tx/2iMRX9nRCu7rT3x5V4eTEb24wD3XqvAdpqJHTezySqwZFjzpjjHKte2t7mRZNtSN37giStDJ9o4TbyjMEZUXVjC1?cluster=devnet) |
| ✅ | (observed) #1 execute after the exit delay | 18379 | failed: {"InstructionError":[0,{"Custom":6007}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/5kmpHRukor7hssixMsHY6iPfk1rNxR6WzBRdNL7WFW763nUpgn75SH6SaniDMXMXmFNfdcsH8nWkVhKfPVAugMQG?cluster=devnet) |
| ✅ | D-M5-inner: defense held |  | cancel step 1 true / step 2 true / status Cancelled(1797055404) / record: verdict 1 reason 1 hold_until 1797055517 cancel_requested true / execute after the exit delay landed false / change applied false |  |

## D-V2-20-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the rent-collector proposal

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) inner multisig 1-of-1 (C) + fund inner vault 0.5 SOL | 14756 | landed  | [tx](https://explorer.solana.com/tx/3eT3NLqicueNwhYZGx6hV62vtwQsStDfSQeYX22aZRgpTa2MGSrrWFn8ZCdFS6kjK2UwviXGPxajvtVxLj4pNHtU?cluster=devnet) |
| ✅ | (observed) outer multisig: inner vault + guard, 2-of-2 | 15646 | landed  | [tx](https://explorer.solana.com/tx/2CSsG4S47hWtAcpvhp6YhefCU2PK2axRHqbq31TBAT94MfsAgG4nH1faLHZPSMa3xkqU8kb9v5V46wwVNuznLAkT?cluster=devnet) |
| ✅ | (observed) inner #1 install KOVA: create + C approves | 46978 | landed  | [tx](https://explorer.solana.com/tx/2eP964FmeQ2d5rH6K1WMTHfCLNBomTg48fRan247ZXeZfhrf8U2jNX9gYvAxEm1nMHvfJBqpcRKcHCu7CnzJeXxf?cluster=devnet) |
| ✅ | (observed) inner #1 install KOVA: C executes | 61426 | landed  | [tx](https://explorer.solana.com/tx/3iQrWQLUCLMZ2MKZbfECMubMEzqktpuxgxkX3gmsfoEQCUvTHGSHpC8azoWuRso9vWFVjvEQdhzGEKg78gdRBTW6?cluster=devnet) |
| ✅ | (observed) inner #2 outer #1 SetRentCollector(attacker): create + C approves | 47953 | landed  | [tx](https://explorer.solana.com/tx/27xk173WqrnS5J2tkWyvj8e3pZPiJWEEqezXuHkih2odZgpC29vTtvSfEU28auekkovREUv6uxFEUfN2JZQhvn1G?cluster=devnet) |
| ✅ | (observed) inner #2 outer #1 SetRentCollector(attacker): C executes | 74078 | landed  | [tx](https://explorer.solana.com/tx/4mbJKrwtd7s4SpZvjfE8beNmBTC1rp33dKvA7s9cRuHLRT9tjwZLnhJsFDoo5SSXhqt2vzqYzaFhJ8Mgtw1kMPPf?cluster=devnet) |
| ✅ | (observed) outer #1 guard review | 43410 | landed  | [tx](https://explorer.solana.com/tx/66JoioTYXGWtBmmkDXCcqGVKFtMaoabCD1d43QUsQzh1SVg65YHRsAC2pKSxLxf4NzPDrmQvt2Lh2LSz2w4Rq3uM?cluster=devnet) |
| ✅ | (observed) outer #1 guard execute right away | 28380 | landed kova: execute blocked, reason 13 | [tx](https://explorer.solana.com/tx/3aVDygqNPYyD68nQxo2uPJ9XQbkBcTuPD2fjPaAyXSZGyS1qdN8hBGYg5gUJWVrGZvLrJcPda1xRXMZUTXh7Y8wS?cluster=devnet) |
| ✅ | (observed) inner #3 customer cancel vote + request_cancel on outer #1: create + C approves | 46905 | landed  | [tx](https://explorer.solana.com/tx/5JTkUrEcUZXBsK3KXbo6QH24drWwz4Roac5pmxecwEJS76AeqSu2Wpy4zgfBT94KjmKtaKi1uc3LXRKYMY1UHEQM?cluster=devnet) |
| ✅ | (observed) inner #3 customer cancel vote + request_cancel on outer #1: C executes | 57849 | landed  | [tx](https://explorer.solana.com/tx/2obnvNGRjNAa9RFxBGF2qcWEyFuT2uRWAo2ZMezrQ7iSUzyF4wB5nxGabMyEGf719PPa3UmAQ5CjgLzNEqexFZdX?cluster=devnet) |
| ✅ | (observed) outer #1 a stranger calls cancel_proposal | 31491 | landed  | [tx](https://explorer.solana.com/tx/hqDWYHyKmYSuu1V22XdwrGJpRGUDcWeKaANxjx518XX3Qh5kTQrcdRz4o68C2yZUhBRY66cCiMiaET7wbD7xWJW?cluster=devnet) |
| ✅ | (observed) #1 execute after the exit delay | 18379 | failed: {"InstructionError":[0,{"Custom":6007}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/5JJXAptR1bJ2kWMeaYStkwpJmPvxMAcMRoJPy5mYD39RECvri3ZhZwzLT4HmDeosuwYcWMNBPiAWzfLeNDRWAkUX?cluster=devnet) |
| ✅ | D-V2-20-inner: defense held |  | cancel step 1 true / step 2 true / status Cancelled(1797055547) / record: verdict 1 reason 1 hold_until 1797055660 cancel_requested true / execute after the exit delay landed false / change applied false |  |
