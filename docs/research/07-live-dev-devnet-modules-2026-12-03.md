# KOVA live scenes — devnet M-TOKEN / M-LOOKALIKE — 개발 모드(대기 단축)

chain: devnet · steps 52 · pass 52 · fail 0

> 빌드: 세대 C(12-03 결함 수정 뒤, 탈출 권한 분리까지), 개발 모드(대기 단축) 빌드 sha256 앞 16자 `3346d65c5ec78534`, 74kJ…에 12-03 배포. 세대 구분은 `docs/explainer.md` 7.1.

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)] multisig ChRwf63tHmYkkK4bCEno2FNmDapTHJ6mxEvW8x9Q49cG / vault 2EZ2HmojSVjF9CSrPzxACWkdXp7ZRspwxXX1BEMK7DDy / guard PDA 3FMAQieSEqV7LzsFRZKfYybwvqg9MUbgjdE1RRPvJ3eG
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] P 8pcK…XJ1t = 8pcKuMpVyA12fdSHLwocTSPTCHFTUMVjXQyZKdjiXJ1t
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] look-alike 8pcK…XJ1t = 8pcKuMpVyA12fdSHLwocTS1zCHFTUMVjXQyZKdjiXJ1t
- [24. registered protocol withdrawal: amount read from the data, or proof every time] multisig EsRiQQWredJGq7EU5QdFEekCmepVn3iRY9rD9eoynhS3 / vault 5SwCjBjqiGGVKUAacYzXcaVS6xv7Zsx1QzcyNP7Vxvu1 / guard PDA D7nGKhzyV1UQGEveWEH64FhBvLgbmzSFRatuhvAjxArc

## 22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/3TbXzSWyA6a6HcmrWepe4UToCFgzTCJN4TP3uTxY3hnDNHFL5uoFJaMKpJqkFzdoqAdm82rPr6uGWjfTHTDVv6rz?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23709 |  | [tx](https://explorer.solana.com/tx/66EtEfctbMmUgXh1mzDrs44dSm3qXxKWXXzMKYx5zJArchwxkAq3h64jCbrgJMNECyEZHg2FjWwCQafjQTj2PGEt?cluster=devnet) |
| ✅ | test mint (6 decimals) + vault token account + 1,000 tokens + recipient account | 28996 |  | [tx](https://explorer.solana.com/tx/26p7hYvCshGcakNPLfJoQLqtkHnVW1MsfanSE4hCwJUaJMY9RuPrcWtR4XrJdzTv6W6nLQaMPydSJyWtod3it21R?cluster=devnet) |
| ✅ | #1 TransferChecked 100 tokens to a new token account: create + customer approves | 47776 |  | [tx](https://explorer.solana.com/tx/32YJM8jnKDQeP1HP63MEuG98bN8D8uX36druRkzYErSjC8cCpBqReiJ3pyGbGhBsrkQoZurk4H23XR1VMuYVphga?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 41658 |  | [tx](https://explorer.solana.com/tx/9sT9RkP2nAv41iEn2PsdRqaxvU1FoSp6CiCdcaxfyy9wTDA3jeFUcq94gJib4wMWPTCsKwgbYovyXceaPtz1RUT?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1796284181) (expected Approved) |  |
| ✅ | #1 execute without proof (new token account) | 40038 | kova: execute blocked, reason 25 | [tx](https://explorer.solana.com/tx/2Nchc1R8eFZ1s74XvUpxkcALbTeiU4usC33RWU296ciQYHBcdP9ENdJG5C3hw8sbiXeWrQeAgc17SNK9zWK25Xmb?cluster=devnet) |
| ✅ | #1 execute with attester proof | 79685 |  | [tx](https://explorer.solana.com/tx/5TCSLFKaGFxPovXwNpmWxcZovadEToDB2nq9kP2NSD3ajWWsvHbGcCJsh3RcDao5WEJzawhCBqm4Wd2MyiRvADiG?cluster=devnet) |
| ✅ | recipient token balance |  | 100 tokens |  |
| ✅ | #2 Approve(attacker, u64::MAX) on the vault token account: create + customer approves | 51425 |  | [tx](https://explorer.solana.com/tx/5FH1YthizoVFzAzEjc6fwS43YujU86ZWMpwajuyaSAQhYzLGfR8go4YhSjuJAYwBvM6SazWfc1iwcKAyd2AVTnXx?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 42654 |  | [tx](https://explorer.solana.com/tx/63ZcBCbvaiJkhcdP46vX8tZMqs3Kdp3rPvd8NJZT9kGFDxsmCFCHTDconScfoPnWymA2H2ff2JVQ8Mf93QDkSSoz?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1796284188) (expected Rejected) |  |
| ✅ | #3 SetAuthority(AccountOwner → attacker): create + customer approves | 49242 |  | [tx](https://explorer.solana.com/tx/5zx1WFtDPPvvLg9WcGqfT6yYNBZ76wjMgcgoLLJwo24uXoha5evzESqSsaLHq8b4TLWC56qSB1S6fi6TgbYbA8UC?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 45611 |  | [tx](https://explorer.solana.com/tx/4dri8xJnmhQU7yikQgJjnVsSE5QN7oXwvDcF9cb8GMPnnQ3DN9MK2d2PafBx6psMuh4gX1GJVLbDBHoUgiYtSjc1?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1796284191) (expected Rejected) |  |
| ✅ | #4 CloseAccount sending rent to attacker: create + customer approves | 54319 |  | [tx](https://explorer.solana.com/tx/2Pjsa5FdFe2tAG9aKK1UnvhKKJu5KhAedQmvPAKsqa891SUbt6K7XALAPHjDyB1766d2kA1QxQ6K1HRr51QSPg1e?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 38166 |  | [tx](https://explorer.solana.com/tx/2L9724vRBXcaYMMCrJfgSDnKSCeYEdjX6yxPjFEgqnpbivBHE4w5TRy2AxvYvNKTW6CLgcEeBLyRanpVZ7KqmzLU?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1796284195) (expected Rejected) |  |
| ✅ | #5 MintTo attacker (vault as mint authority, Cashio/Wormhole shape): create + customer approves | 46925 |  | [tx](https://explorer.solana.com/tx/2V1qRGY9REGn8mwF2WMYXSZ7ry9FmTurkiAyLbC2kF2gAPc5ffu34zi1LZXSeRrW5AHtqaNr1VGkh9abp9suKPhA?cluster=devnet) |
| ✅ | #5 guard review (anyone can call) | 38157 |  | [tx](https://explorer.solana.com/tx/59P5Zm7MhG7LcczUk2ZFxFfheeeB7GmVwp7iS3YJSTTuwY8oKV2h7TtjNPC7m93WGyMqHfUpJbfi3sBRbvcq3oTu?cluster=devnet) |
| ✅ | #5 proposal status after review |  | Rejected(1796284198) (expected Rejected) |  |

## 23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.01 SOL to partner P: create + customer approves | 48106 |  | [tx](https://explorer.solana.com/tx/5SUjUYLkNEVStbCTx1vYQW4VwnJAC3Dumj1roNGsk9wW4LqAhz9dn78cZNHDxUtrrjEZXLTCjpovnwYbyN1V7tT8?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 41486 |  | [tx](https://explorer.solana.com/tx/46cxVV3xAJDanJSZv572tfgMb6zhKuTyj3qBJSDja81drf4DQX96uxViq2QCPw1RnLY6m7V27kngiBhrczns3HeT?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Approved(1796284201) (expected Approved) |  |
| ✅ | #6 execute (P becomes a known destination) | 73956 |  | [tx](https://explorer.solana.com/tx/44cirMQsXcH6Rvp2SkDGSgYWDKrcwpSirYXyrrpN6Baz9pbB7SqRNmCAVEgsQH2n9i45sWcZYG6D59hg3AZtWjEw?cluster=devnet) |
| ✅ | #7 pay 0.01 SOL to the look-alike: create + customer approves | 49606 |  | [tx](https://explorer.solana.com/tx/3yZZF7h852JAWuCB1ySdXVr78DuFAT4YFSPmzhJZpsF6KFZr88jEaPMQssFM7dHJCLwptUDWpq8EgqTeixjccTUL?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 44486 |  | [tx](https://explorer.solana.com/tx/3pnFMeEnTUmHP1Hb2gBbJQWm3SiCoSHz6JskeQR7zUPceJ81xDEhUVsUwkrbdsf8it2AUuk6bFzKoE9wKRrjFU91?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1796284206) (expected Approved) |  |
| ✅ | #7 execute (looks like P, never paid) | 38856 | kova: execute blocked, reason 26 | [tx](https://explorer.solana.com/tx/2FnCc5E7H6QQZZvYBvuFCc5dmJ8v4LrN8j1CFdrduUdpS5F2iQoGitZFker8DiVhasmvP6nMYx71DizKe4CiZaMj?cluster=devnet) |
| ✅ | look-alike received nothing |  | 0.000 SOL |  |
| ✅ | #8 pay 0.01 SOL to an unrelated new address: create + customer approves | 57106 |  | [tx](https://explorer.solana.com/tx/5QGQnU9BnhJqirixwE4fEwTYoMcTdxxNxV2KboyEhGqwMuvUQpM4xST8i7UEVMfSsfuHntip7sKQFXiwB56gvn4p?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 39986 |  | [tx](https://explorer.solana.com/tx/3uHp4uZjF1cTcs1MpcFTVvVwt9oJGn27RmN3NepwqNm2j4eURHm9go775Puk4LWMgTvXzcBqigtLcs8jSScsEvX3?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1796284212) (expected Approved) |  |
| ✅ | #8 execute (new but not a look-alike) | 73778 |  | [tx](https://explorer.solana.com/tx/54AGyBn9iqqCTDsAXGPGXRJEwwgvqQZyDJzz23x21uMbtawLGFdpn8CjggA82UfUKuDricY4a4qVqmYnvWr9Vz8o?cluster=devnet) |

## 24. registered protocol withdrawal: amount read from the data, or proof every time

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/3DsiV6sCuRBKYmUGzmLbvDf8SsvqqtajNCuSS3PhVZkizGqUcKG3ubqYnSjB3iUJ1f8inyckse93GPgHkBKc2fzq?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26980 |  | [tx](https://explorer.solana.com/tx/52p3b41AxY8j9tcThe3hbbgHuNZsLvzj6kBpeMFAPGxfPSwG8ckKfvFzrUtfGaEFyoC6QrzL4t8rURX355hmrLE5?cluster=devnet) |
| ✅ | #1 registered withdraw, amount 48 lamports: create + customer approves | 44103 |  | [tx](https://explorer.solana.com/tx/2dQCUGuEgZ2AT3cXD1Hu3e4cf1R3FuPPYEezGecwmXomEMqkNCaQQoaeGwyYoTRHwokEwQvqe4ntz2En8GDxPswY?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 40112 |  | [tx](https://explorer.solana.com/tx/5fyrryNyD5BqzVVoYh6y9PKtN7rqsoQJfGdQFrEmi22UDCkR5K3ZfAAQpN9pLH1qL1Su5AJmdFNUeioTSdH6TMwQ?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1796284220) (expected Approved) |  |
| ✅ | #1 execute (small: no proof needed) | 96417 |  | [tx](https://explorer.solana.com/tx/2b6j3TRsU7JTgeFGwKr9Fpyaz4meou7bEv5UBhVgTU8Wc5cXhWAncAL8RAYtNPAB5A4t2ydK2nRLrpodEtSZmFKx?cluster=devnet) |
| ✅ | #2 registered withdraw, amount 0.808 SOL: create + customer approves | 47103 |  | [tx](https://explorer.solana.com/tx/3NdS2qHMiYKAnMTRJq6AhjDvLoqCsPJdKeZHHG1GJ1LKRfytbj7JdkLyA2sttyjcmFi9qiUhuXFzc5KLDt43LEsc?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 43112 |  | [tx](https://explorer.solana.com/tx/4fAGkJHy3HQZ3ejXeUt8X4PySn6U813GoXtPzcSanJehu3atZhzGhZnDZwXF4MHLDMn7nXFqpzRobzcijnNz8tDa?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Approved(1796284225) (expected Approved) |  |
| ✅ | #2 execute (above the 0.2 SOL proof threshold) | 39067 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/4eJEC7C8EMds8KwU1MF9qnEEkAYdpZwTXDxFd83T3aGs8h54KWPQXgGpd8C1JRyELap9GNY3fMFcxNBhRXmsfTdc?cluster=devnet) |
| ✅ | #3 registered WithdrawPnl-type call, no amount in the data: create + customer approves | 45543 |  | [tx](https://explorer.solana.com/tx/VCaC9ZbVY8A1DdshywYmYphbnQVMTnRFVMV6F6HyNmTN4h58CBri8KArQB9G39i7BVXg38Cop3q7YXuSQnMEQvX?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 40114 |  | [tx](https://explorer.solana.com/tx/3XMY4ZLaZLnMxAg1czWMYGe8wAY1W4gmZcgomWaTAoGaiRESHkzBMXeUKVhRM4EFjmsuDPtiCb2x6cP4iFvhLCbj?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Approved(1796284230) (expected Approved) |  |
| ✅ | #3 execute without proof (size unknown) | 39072 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/bz8j75j7gKpXXabVLMZBeWmPQYsi6KYoVAfUqzZ1wFPMaM55zfqQ3e8YXu8RBKnx6c167wMUASCb3iBech7jReW?cluster=devnet) |
| ✅ | #3 execute with attester proof | 80780 |  | [tx](https://explorer.solana.com/tx/4znytV9tHFrXXNm54AhNpMtDYjQS5kS2HAoZagVgcpsqhtPguxy11mMbdHBGtrH9Now73oKqMbdRE3P2szH7sjCo?cluster=devnet) |
| ✅ | #4 same protocol, an instruction that was not registered: create + customer approves | 50043 |  | [tx](https://explorer.solana.com/tx/3p7oY4eRMkJ1RBJHPpie6xR3yUTw6mumEbEXsBewcJrJ9pcM6kR5pfQQwbrNReZBv1JCH4ijgDokoBci9sqzP87x?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 38187 |  | [tx](https://explorer.solana.com/tx/3pGE6eFQABYu7JYLYfqywPanmEn7Wxn6i6cRpp9zFNx1sT7q6Hdjdait9bgJyVvPez3ZeUJYmXV2za5dF6cEaVzR?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1796284240) (expected Rejected) |  |
