# KOVA live scenes — devnet M-TOKEN / M-LOOKALIKE (둘째 프로그램, 운영 하한)

chain: devnet · steps 52 · pass 52 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ

- [22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)] multisig 288AXuNxVRrEgyiZ39b8VLYg5PZAcz5y4Qtpm2KkLFyE / vault 8EBsCQyNnEbZKUxAnWxvJVDLzaoeGN3VaZgTm13k9KJn / guard PDA G4TeWb6UfwCvYm6DrpRf3MGB8fZgWXazqAMqNhWVimF6
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] P FSsT…5RKD = FSsTAgM5T11VphZ4QowVArqMaH8k8LN7pYgFFqbR5RKD
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] look-alike FSsT…5RKD = FSsTAgM5T11VphZ4QowVAr1zaH8k8LN7pYgFFqbR5RKD
- [24. registered protocol withdrawal: amount read from the data, or proof every time] multisig 7J9DfDFsQLrsJ9vkoakBjeHmSsT3WxvkWat2kiYbYSwn / vault FhrLvQ86BssCiQiQ14dt9GjHN27wvPJR1iV5vrZQ7Rf8 / guard PDA 65u6gWAG3aGYLyE1M18kd3qHGnvuMTPTCgY2ktEpdPwL

## 22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  | [tx](https://explorer.solana.com/tx/5Q4vx2GcUSAcqYkxaHX6yHrRU5K7qCFBiK95D4SDMukNaGd8d2V86hNFpCqfQjvZBJqTS588addSHSxMqqe68Mjo?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23612 |  | [tx](https://explorer.solana.com/tx/26mTVDdvtARY9Mit77cuGk7gSTKyUBLLyF4eAWx1JoViynKPKXBrXZ62p8DnoXqHVGtK7dZixPCMoD2bYngg8NsQ?cluster=devnet) |
| ✅ | test mint (6 decimals) + vault token account + 1,000 tokens + recipient account | 28996 |  | [tx](https://explorer.solana.com/tx/3EoMBc31ySzKeXmmv3UmatWe3d3fUVWbbGLizJ3qHEYhSHp9j7iCsnTR6cDnVQ3otEM1Zpa3g6s23zexbFfAsk73?cluster=devnet) |
| ✅ | #1 TransferChecked 100 tokens to a new token account: create + customer approves | 49456 |  | [tx](https://explorer.solana.com/tx/3MyEA8JMZPXAUsfmQNN2cDGDE3iWSCqNq9pY5A88HbhPjHNgYNqXB1ukM9hpneEDdfdvy36uSMYBLQiRTeH16Hk1?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 41575 |  | [tx](https://explorer.solana.com/tx/5VnrEK3j8i12HUDK3bKGiEQXX8ruW2o3CrVUCC8EV6QPyx3FuiVHg2gPkuNRmC54zcbrXjmSnQ9heuH8N8DknQBD?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1796480076) (expected Approved) |  |
| ✅ | #1 execute without proof (new token account) | 40066 | kova: execute blocked, reason 25 | [tx](https://explorer.solana.com/tx/5TLpEkB6Pa7vh8stjzvzBfovpdTZci2u5WxLGLPchJJniGwLsN45nQNmqMWzWD5fj8Eguxwa8RZHf1H21yRLPeFB?cluster=devnet) |
| ✅ | #1 execute with attester proof | 79646 |  | [tx](https://explorer.solana.com/tx/4MFqKAvmYDBa6pDJuiLgkdW6GPANhv98wUcSB8HMrK6YBiBE2Q42nnEuvgfwJc3BGHW4LGNTM2E4xGTCaFHueM6B?cluster=devnet) |
| ✅ | recipient token balance |  | 100 tokens |  |
| ✅ | #2 Approve(attacker, u64::MAX) on the vault token account: create + customer approves | 45605 |  | [tx](https://explorer.solana.com/tx/3tDH1MqSzxNUm1guVk3BtWHwr1QCo8RhV3TV49ZTtxzfSCyXPYcdJsq5Tx55oSsoyzpYEsgN39fzVzihP3jwn42t?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 38124 |  | [tx](https://explorer.solana.com/tx/4WyKcCoYEyUwGDkY7EPhw2kUNqq8RAQCisYTdMydBFE5pQGQqgAtUL5JcMzSBTkMSj4aMAhZpJ5JAn5u4iEGX4mf?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1796480085) (expected Rejected) |  |
| ✅ | #3 SetAuthority(AccountOwner → attacker): create + customer approves | 53922 |  | [tx](https://explorer.solana.com/tx/3ui384MAYQ8MkkwyV2D9SVKa8NUiLSFh8TNSwEimxsd7kydM3wS3ir1w61icgCUpQydoGHWr6MnZ1dVwKaFhHuCs?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 39581 |  | [tx](https://explorer.solana.com/tx/4ZtFDjbj9PJLgp1ytaWFGE6cKm3aSQSTNoWBAonRPpbbk6TDHuob7Va3DhtxPgJnkMA98o7wQgnn697KWtQHwDwA?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1796480088) (expected Rejected) |  |
| ✅ | #4 CloseAccount sending rent to attacker: create + customer approves | 43999 |  | [tx](https://explorer.solana.com/tx/xyr1uv86wmjdFEJAABdSxD1dw1dNibxTQPcoBcnt8JgFXUFou8TX1uCZNzfD23YJt1JmXtrx7wErVmjF6ZnueS2?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 38136 |  | [tx](https://explorer.solana.com/tx/roVuVnAKx3rLnyahefEytBuEr7SWcAsxka45SjF3tG7DX6rAUWvxtGKzQbeYfjpfDCNzPmTeJuASn7xekQ81SLj?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1796480092) (expected Rejected) |  |
| ✅ | #5 MintTo attacker (vault as mint authority, Cashio/Wormhole shape): create + customer approves | 47105 |  | [tx](https://explorer.solana.com/tx/29PDUShkRBvNoF8aY7TSpqQ7UB7EWsCgdNoCx9is81eupTwbNzs3ab6sWYYiPbp9mwVGCgKZpEbDPAPqjc3aXFwJ?cluster=devnet) |
| ✅ | #5 guard review (anyone can call) | 38126 |  | [tx](https://explorer.solana.com/tx/4gdksMSYHzqn2PjcQVxFLaGY46toxKa2FHGDYemDVEtFi92uYay9epJsmEwWwDaj3QtXWmDvsQq7aLPJRF5W5RUT?cluster=devnet) |
| ✅ | #5 proposal status after review |  | Rejected(1796480095) (expected Rejected) |  |

## 23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.01 SOL to partner P: create + customer approves | 48286 |  | [tx](https://explorer.solana.com/tx/2UmkC7SgBNhyuEjmATQgQ2LcNUWxqfstW1KYM86ivPNd8xC4ByNUVAcwPPgBt3bP1q4sxdvpuKPy7BPPPQmh89Jy?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 42904 |  | [tx](https://explorer.solana.com/tx/8goUpGo9LA6NG3druau7dSmYf9cJCDuTxZmTCUeBSbYvWufidqASy6nQqw5C8jxRwyUbyUwgdz5Q6H4dPNbG5Qo?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Approved(1796480099) (expected Approved) |  |
| ✅ | #6 execute (P becomes a known destination) | 74088 |  | [tx](https://explorer.solana.com/tx/22v1J5BeeRyHqsjnFVB7wVrB5tq61h6NoZTCvtygLP5c2KBaCjydssjdf6cCt5WFyX4HPi7AHwwDCyC8dqbgDrW3?cluster=devnet) |
| ✅ | #7 pay 0.01 SOL to the look-alike: create + customer approves | 51286 |  | [tx](https://explorer.solana.com/tx/4NYBoi9YwdBmChmH2GMPGMdcmhiez4Ghq38MKDsjk1i6FkrG8Gv5fZmF7zpLpo1aR26MtzMt3DKiWk42SKYfdMNM?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 47404 |  | [tx](https://explorer.solana.com/tx/4joTo6K6Ga8wFhujKPzhuRwoAX7FSvLcf9z27ccfygmRKmNTyD21rj8z6hNAg7JhUteMDPaupSzUkGv6Ti1fjEJr?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1796480104) (expected Approved) |  |
| ✅ | #7 execute (looks like P, never paid) | 38959 | kova: execute blocked, reason 26 | [tx](https://explorer.solana.com/tx/K6aaPZCrdx9zmkCvR761yGdNZWxVLCr8oq7oKgaHDAiVJk9Sj6CsLsWc5xebRtizBsPmJs5goSdVXR9WNGgCvQT?cluster=devnet) |
| ✅ | look-alike received nothing |  | 0.000 SOL |  |
| ✅ | #8 pay 0.01 SOL to an unrelated new address: create + customer approves | 43786 |  | [tx](https://explorer.solana.com/tx/49cQnCooedyccDk3kv1B5VagBHYXprpLEDbyRhaXNwARaHtfrsTfaSEwcvmKVuF5ch8gEecKW7k9ET6VvQfByAwf?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 41404 |  | [tx](https://explorer.solana.com/tx/2oonPSNwEKahj2KanwTgAYo1378NpZdbBt6qvFsrVEom2mackFsXwokuWW9uNNEoLzKhp8Wa4xs4NvYLDmYBpKmw?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1796480109) (expected Approved) |  |
| ✅ | #8 execute (new but not a look-alike) | 74134 |  | [tx](https://explorer.solana.com/tx/4yjoaWCFCVH7rUzvAw62m4183uWk2BtoUFsnfuLEdHdbddqFdDR8kygDMgXWGmkLkynMnozkXG15VqqrLF1mKewE?cluster=devnet) |

## 24. registered protocol withdrawal: amount read from the data, or proof every time

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/4HPPVhiszVVkBLiYY5b9zmTzmmVEarWJkZLYmLADgdufiqn9t2zdBYK3gGaArA9HKghxjkn7hmrq34pRsnzZVet6?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23883 |  | [tx](https://explorer.solana.com/tx/5VFQxLfKyy8N5zM4QpJ18rwo43Dtuoqq7WxsSScBBDpB9Ys8FHEnd6XHaQahELswrxVDhHFMACDsX4A7wexAVmZ9?cluster=devnet) |
| ✅ | #1 registered withdraw, amount 48 lamports: create + customer approves | 45783 |  | [tx](https://explorer.solana.com/tx/5KcBkEC8j8SwqtobDqKvJBHUJKGYyw1RKQZMaf8Ue9ucbpxfavBaf7DskzPS4ppVvqURET31y6yuh1Z1tVd6jVdP?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 43032 |  | [tx](https://explorer.solana.com/tx/4rQd2RZ7wyPy32D1cFbpqyXHk1BaRk8cY5yiQfEXjYo7ntqK3zQSKanVjCTLn9Xk8hDime63HcV3t4n8vSMzjwTe?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1796480118) (expected Approved) |  |
| ✅ | #1 execute (small: no proof needed) | 96768 |  | [tx](https://explorer.solana.com/tx/5qk8CudTyEAW56MSHaqMbSowWvuf3qDMb8JsQM5Bw5hUPuNCqJKnL4NYGF5rhL4cuFLLVwT1z3MVPHriJN3d7pAj?cluster=devnet) |
| ✅ | #2 registered withdraw, amount 0.808 SOL: create + customer approves | 44283 |  | [tx](https://explorer.solana.com/tx/dNjfdXTxAJuYLGuFKyb4GgeD93HqWPjUwcUtLHVqi46bfnupfuG2jSZjdqFcVdmNkdj2MhkMETDnZEiKiKPSNFV?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 41532 |  | [tx](https://explorer.solana.com/tx/4b14cGMS1XhGuDFMafdmrrJVGqUqFMWa4yinxvPwGjGqW9T9cJJVV8wEzmUc8CVkMtfmirdT6qUeyFihVXJ8d9Mp?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Approved(1796480123) (expected Approved) |  |
| ✅ | #2 execute (above the 0.2 SOL proof threshold) | 39243 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/3aSudQgKt6ftZYWwdER9MZuna5xC4DXCDcX7T4XtE1LbEKTX6dnDuL6U6n3xyAoTxce38r4zANTvMcESHqKW91Wd?cluster=devnet) |
| ✅ | #3 registered WithdrawPnl-type call, no amount in the data: create + customer approves | 48723 |  | [tx](https://explorer.solana.com/tx/4orGRdfaSMRx42c91BWhsgFe8fFnXQPmmvaN9j5UoXfiAYkMH1VJVcvHHk3PFn8Gv7q8v2ikYrhEzfW8sgWnnLH1?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 41535 |  | [tx](https://explorer.solana.com/tx/3JGQ3dwVEfPpbgBqaz7EMXKq1LXi2edzxaRifLT2Pp45eiK7a943Hya4BmqXkcADBy8TpAgvunkvTZCCaZV6mVc1?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Approved(1796480130) (expected Approved) |  |
| ✅ | #3 execute without proof (size unknown) | 39247 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/4ZtntAgC3zR1G4sPmYZYKcHRPCkxvBBMtktz2RAU5wB2CUX8bVrmapctXA6qXWSZuBdQpgFjrLU2jp9RHmLQDww8?cluster=devnet) |
| ✅ | #3 execute with attester proof | 80806 |  | [tx](https://explorer.solana.com/tx/4e5R6HH31wfrApNN6A69kkfeJ23CXvZE6A2DmxhQBJfrxKBjY7NRAoVX5kcM8VY19hyLY31WctX1LfLDvtA5c7MN?cluster=devnet) |
| ✅ | #4 same protocol, an instruction that was not registered: create + customer approves | 44223 |  | [tx](https://explorer.solana.com/tx/5H2Jh9ikNmSD5dVAn8WmJkDdPrV1KNGKydEV4W26ezCFFm42JvTqvmkh1GUNc29DvQZm7oLHtnQnm4Lqv1wyPKwN?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 38157 |  | [tx](https://explorer.solana.com/tx/4oScEH3mNGDkm8pb1QABWZbQP2i1pYDdGsDFELgNDusZnbSbTt88SpQV7EGcewvsjqfzQp1xGwiQehzLv7k9wR9A?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1796480139) (expected Rejected) |  |
