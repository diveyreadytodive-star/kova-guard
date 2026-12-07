# KOVA live scenes — devnet M-TOKEN / M-LOOKALIKE (둘째 프로그램, 운영 하한)

chain: devnet · steps 52 · pass 52 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ

- [22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)] multisig E7iJyRZCojBtJemaXVmphZopiV41qxER4b5ynj4xW7yG / vault AgGNoyXJy93GVyRMHi4RTMAVjSWeA3NesvieeSEs8UaG / guard PDA 3i3DkTGv5jTTKspmmn2yunBCwempfsqxwGC9CWS7CKce
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] P DP9C…ny8J = DP9CEosbPgmrEJzX4ooHXJyWus5L2tQvPYag3LcVny8J
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] look-alike DP9C…ny8J = DP9CEosbPgmrEJzX4ooHXJ1zus5L2tQvPYag3LcVny8J
- [24. registered protocol withdrawal: amount read from the data, or proof every time] multisig Fg2KHnPhSqvMaamuwmhwukfr1GVQFiR64rmQ2ftGTvNE / vault 7UiDkkVqH6nSJEzpqwmSYSpxSNsZ4a8RBPZWWzRG5tiz / guard PDA 6xsMPPEQd3VmPZa7o1fSdH5fkVnn49ZXZJ1yNzSwDxt2

## 22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  | [tx](https://explorer.solana.com/tx/2pqSkDwti5XbnivqZP5ZbjrVomKYFBUySvysvDkkZmQCmSjR1E8MDzCc6WHCYM1491oCVVK2YJdEXFtQCi3kVSVZ?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B) | 20225 |  | [tx](https://explorer.solana.com/tx/4LNYGoNGprDF4JKYSNWX4f1eyQY2R4TY3ux11zc3jSGTEvRJWGaS4mJgzXmJAsww53NFX4V28ohwR7RoyaZJrtgG?cluster=devnet) |
| ✅ | test mint (6 decimals) + vault token account + 1,000 tokens + recipient account | 31996 |  | [tx](https://explorer.solana.com/tx/dVWEbGg1ADCrbVyWmXy92YFMhDmn9FeBxKaTTpXcMMB3Zj2weDd3r8PgTv1vgGAcaeaXW2yVr171F8qoiFRB6w9?cluster=devnet) |
| ✅ | #1 TransferChecked 100 tokens to a new token account: create + customer approves | 47776 |  | [tx](https://explorer.solana.com/tx/3BqGa5LY3xqmduCTkCdMUFqX7aUhFMnLmf2dBkeTYKsuAtGJEXbRix6FArf9vYLJra5aEZ18UZ2XTSbjk9Bj5mbX?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 33680 |  | [tx](https://explorer.solana.com/tx/25fiZyniuAusU5srQY7xemGJcfmnViyBD8vecuhFPHAudzkXecsJutH2evVwmYYSDGrPiQAFvHaDEY9sz58jQ2pi?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1796257756) (expected Approved) |  |
| ✅ | #1 execute without proof (new token account) | 33341 | kova: execute blocked, reason 25 | [tx](https://explorer.solana.com/tx/L3YCTJgb1sGnpgrhdbKq5L9LfqrtF1P2iQuZGjhbu1rMhNm1Ar3kNefr5APPjENStyV4QR7TKXppSnnxLFPG9Yn?cluster=devnet) |
| ✅ | #1 execute with attester proof | 72895 |  | [tx](https://explorer.solana.com/tx/FrPeczB57edd9QjCVzJqfDgPJQwS9vvKWCDQCuGtdQ5SCB69GLo41sowpBPqw8NtnioYoub4hDD45Myb1uEwHXz?cluster=devnet) |
| ✅ | recipient token balance |  | 100 tokens |  |
| ✅ | #2 Approve(attacker, u64::MAX) on the vault token account: create + customer approves | 51425 |  | [tx](https://explorer.solana.com/tx/3UVdHsvrr2Q7id245hexp1mcFj9javVVW3ShYerL4SMcWjFA6UqqZeo4dRc7TT4NiPGbdzmaE5H3KBV6k5fbZpJo?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 31851 |  | [tx](https://explorer.solana.com/tx/3RkBx9A55gn2iCjUU7K6EmfVtFj89GdhxYFaxWrBeQoeiiwejqVPYWsSstetwhhiX8DBBuejebYriesBXcfgWfYu?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1796257764) (expected Rejected) |  |
| ✅ | #3 SetAuthority(AccountOwner → attacker): create + customer approves | 50742 |  | [tx](https://explorer.solana.com/tx/4pRWMxuY6q2uHP8gd3W8ij6xxR9VAiqtvSVgxFY464Kog8KoaB4xTNiMrf4RgWop3nSikjjsFfCpKuCR8x8PEAbA?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 36308 |  | [tx](https://explorer.solana.com/tx/DfCU1iAEdNK88tqWPK3T8Uds8QuuaotsZY5AZiV8CgGwEenBJ3yCwM3NPhxTFQMmir6Kg2RX3nS5jSr2PHEW74o?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1796257767) (expected Rejected) |  |
| ✅ | #4 CloseAccount sending rent to attacker: create + customer approves | 48319 |  | [tx](https://explorer.solana.com/tx/DedGsqSvMgnCoCooxqd7Hczkwu35VGnXmodWZLhpPKuHbZtd6be9jVAX4g914YtTZFwvNprubqt4Q4tu66xVr9k?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 33365 |  | [tx](https://explorer.solana.com/tx/5dAhre7tsP3H6ZDwmwtSmbmDsR9P7NxN7x7FSv6gmjwSPkdyTF2bP8iYKfAvsj4N2dXwgHS6jX3LZWD1CHiAdxqN?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1796257770) (expected Rejected) |  |
| ✅ | #5 MintTo attacker (vault as mint authority, Cashio/Wormhole shape): create + customer approves | 45425 |  | [tx](https://explorer.solana.com/tx/4PwsoDU7szVG82N5mPwEL2EbEZrMc7kegcC294CgpHwnkYAinNNauBbNi61eufYwn4TPy2fmWFFMTdBVzgdpqVXV?cluster=devnet) |
| ✅ | #5 guard review (anyone can call) | 31855 |  | [tx](https://explorer.solana.com/tx/fNQBS6toTeVz8JbmYwFBB4vPpAQXx5yQfb3NTtRULA2NXw3eNhbdaJtnd7FzTNqmvneicwy673ix6tm1fVnjZAV?cluster=devnet) |
| ✅ | #5 proposal status after review |  | Rejected(1796257773) (expected Rejected) |  |

## 23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.01 SOL to partner P: create + customer approves | 43606 |  | [tx](https://explorer.solana.com/tx/5h9fK5WjNQ7jfJAR8keDxh3uQBAoDchs658BMrANrifQrvkGoCMCBjgraA3nCum4UukYbiBWDwrFDXbMeejsrDM2?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 32006 |  | [tx](https://explorer.solana.com/tx/5LXdKRUeZhnkGqmKuyCKfof6UBeDzwCAaZ3qjbVuVQcCHRjRaKpTdxRSjK4DttJidjnQTxMXqWQfQU6iGXkiPTx3?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Approved(1796257777) (expected Approved) |  |
| ✅ | #6 execute (P becomes a known destination) | 66985 |  | [tx](https://explorer.solana.com/tx/5XsWVXoxffctkPYMBpis2ne2WDZPzno4jUrXxNPAhsKsq7fBwrHYNb9QxNq7GmQh4J3qBPW73sUvtL2cT1gkWQrS?cluster=devnet) |
| ✅ | #7 pay 0.01 SOL to the look-alike: create + customer approves | 45106 |  | [tx](https://explorer.solana.com/tx/2UDBRGpjryaSNXTkaGsHw2S51Qa1ERge29FcG96m8KnZ3ZdJyiib6G9zd9LTeitec7gsP7Naz8NDSGhBfwjp6zaP?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 32006 |  | [tx](https://explorer.solana.com/tx/2xvuFBqNpzJgQT19NT81arjpGZJMR6aZwThdb4C6SMxM8N995k274iu4tzKrktLSLc2Jcz7toDrRSVVLg4ySEg47?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1796257781) (expected Approved) |  |
| ✅ | #7 execute (looks like P, never paid) | 32451 | kova: execute blocked, reason 26 | [tx](https://explorer.solana.com/tx/4PhnFefNPYr9S8r3ofFYUzm4RHReJZ9CpUtyjWC6qYzwk8M1tfggxuueDyjoPxuzrY6kpEaFrAz4vkLCP3wGyRHJ?cluster=devnet) |
| ✅ | look-alike received nothing |  | 0.000 SOL |  |
| ✅ | #8 pay 0.01 SOL to an unrelated new address: create + customer approves | 48106 |  | [tx](https://explorer.solana.com/tx/22dWqEjep4TrcjsQ4nGRUeYdTvahrSYC9s5KPqJNE63hoTWgVEgx5ja1GeGu7W56BPx6U2aVSxZXPJK3JACfgAWa?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 32006 |  | [tx](https://explorer.solana.com/tx/L1DabojEL9DSLNTovHmsnnoeUE6n6GTZU1EqJdD4Tnwc7fd4gq3mPPuF1BBbZrC3Bm1e19DKr1MPFScTnHDhZB3?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1796257787) (expected Approved) |  |
| ✅ | #8 execute (new but not a look-alike) | 66668 |  | [tx](https://explorer.solana.com/tx/iF6pdDLtDrDGvGKDx9okbMjrz5QyJ2c3Rdm5gAxi97ntjsTdUqP6v6atDhS3wdUneoz3eejvESxMXH1mTLSWaJG?cluster=devnet) |

## 24. registered protocol withdrawal: amount read from the data, or proof every time

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/2AEp7HmtAPUCRK6mBGok9nbUdV1RUc1ZcbJabwivqCpKtEzYG7RPKCuvVyrYmKLuuGY6mufebd4nZkqFqRL2bDYR?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B) | 14495 |  | [tx](https://explorer.solana.com/tx/Ju9BYVxKq3k3dGvBtD1kVeKk6wFhbxdZQY83R4KqynUmms5sjwJ1p7FNPqULYuZEwctkGLYjJsSavCcep5yfTvp?cluster=devnet) |
| ✅ | #1 registered withdraw, amount 48 lamports: create + customer approves | 47103 |  | [tx](https://explorer.solana.com/tx/31XKurgZYu9onrA8SwemQGRm32NPS3TEmg26g5QP69fUKDy7TuFKr8j5KVwSURrprveTUcyxhNEUEScoWxMNDdgp?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 32134 |  | [tx](https://explorer.solana.com/tx/oymkb45ikdqHwQAoD1tHeiuu3G75A8Xtt3ggotN1ckYwVtSxVvvWYRq2XWZ1inHbakFcDxj3v6ERV2bd9qkQB2b?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1796257795) (expected Approved) |  |
| ✅ | #1 execute (small: no proof needed) | 89572 |  | [tx](https://explorer.solana.com/tx/4KMrRpsZ32G6NqyXPDbprNkRNZLnmw8DbBHpwkdbNBng1Q6wmAydkR4Tw39iCHBRHApiB2PxutKybs8U7aC46hiB?cluster=devnet) |
| ✅ | #2 registered withdraw, amount 0.808 SOL: create + customer approves | 47103 |  | [tx](https://explorer.solana.com/tx/2EnBkrY4dk61CnK89LQpTThHWvuk86WGxTXzGiWGcNk9UyjVztdNHEMPUkkBxxCbkuFVq7VfUAeVwAtgyVKo5jVC?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 32134 |  | [tx](https://explorer.solana.com/tx/2gvV5ZHAEcA3axbo13hckwNbNvQBuFDDqTHgEpuMN8b7WNwYMCqLkcP3Q4ntPixf6ANJjkvZeGVg2iB54WfBcnTr?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Approved(1796257800) (expected Approved) |  |
| ✅ | #2 execute (above the 0.2 SOL proof threshold) | 20912 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/3DeFjsc5wwwaT4VRLhQYeBFjJVvch1DdSKP9UXNKWqGMtHUo6rBUCfr14Hagr3ynrSM8cstAovGJhCCyuxoD3JPU?cluster=devnet) |
| ✅ | #3 registered WithdrawPnl-type call, no amount in the data: create + customer approves | 51543 |  | [tx](https://explorer.solana.com/tx/2fLSvXaCYYY4ivB3LChtmrm9YG2DYSC2oqteBdpK4Sx8T4aJkP1x3UdQqmmwGzojgkwSGvuFdi62yeZJzxTKj1u9?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 32138 |  | [tx](https://explorer.solana.com/tx/5y6bQ2MPWHonvnamiCgfmG4eyVGeFEuW5rXXTiSjZdGowMYdE94fFwCAguiK7WXyckEeNezqXx3xM2emN9NA1ce?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Approved(1796257805) (expected Approved) |  |
| ✅ | #3 execute without proof (size unknown) | 20927 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/38q7CoEdSSfv8JzgisUt2vxSQPSK7epCmcysApHxyVtJJmkvG56grhRtoGRBGUTHDYQ3h92KTLieJiMhqNhRqfGH?cluster=devnet) |
| ✅ | #3 execute with attester proof | 62408 |  | [tx](https://explorer.solana.com/tx/3zCRVxc6kvGT2BFjVLMxYi9fdkHoaNQV6GbirPCcAiqJH66dybPysZCFRcxPUNFN2H8njWmxpgHAEjQVEsjHhu23?cluster=devnet) |
| ✅ | #4 same protocol, an instruction that was not registered: create + customer approves | 42543 |  | [tx](https://explorer.solana.com/tx/3EVxYdvgFJsqTfZgSaixXnGYthVt51tNBpS9SqhpJFTZsgW6YwJPKN5vrV5QK2xgs4j7pgPCjzbT52RJVmocs4Di?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 37883 |  | [tx](https://explorer.solana.com/tx/5ByEX1aFU8hAKazsCNVovHFmMVUvDWJotn6ympYwn14Hw6Szxf7UCVdCAx6i9PW7mEGUmJ9Wux1zd9cgWSwoMfPv?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1796257813) (expected Rejected) |  |
