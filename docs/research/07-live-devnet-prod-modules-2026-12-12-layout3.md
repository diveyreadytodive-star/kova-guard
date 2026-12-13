# KOVA live scenes — devnet M-TOKEN / M-LOOKALIKE (둘째 프로그램, 운영 하한)

chain: devnet · steps 70 · pass 66 · fail 4

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ

- [22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)] multisig CZw8KnyL4t2mfQM2HagERtQFB7wd8BRTUc2BwsSAuV6u / vault EwJoqYcB4Y9zuikRApohiZ96vwqafkQUMYUZ4gj7GnN6 / guard PDA 34yqYj6FD5Dmy1JMWFByE9Ez1s4aCR4PKruQ8ShAGxtc
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] P DY3k…L3mj = DY3k9Wxxxj4m3Pt15iKht5q69RT946JCTZaT3rgqL3mj
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] look-alike DY3k…L3mj = DY3k9Wxxxj4m3Pt15iKht51z9RT946JCTZaT3rgqL3mj
- [24. registered protocol withdrawal: amount read from the data, or proof every time] multisig HMaG2kAtnhacdnfV9W8sqxbmwfreGkx47ea6AK1LbJHF / vault 6pXQi5QnnTMunF5ynoPEJ2rWQTjgCgEgSnpPLbkHnTcm / guard PDA FMJWq9fZQErFkeC7GeDBvzCiUeKwjvcnS9jGXr1bqoeA
- [reclaim 1. close the review records of finished proposals (rent back to the payer)] reclaim: 12 records closed, rent 9331800 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim: config + book rent 0 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim total: payer 19411173565 → 19495044215 lamports (+83870650 lamports, fees included)

## 22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  | [tx](https://explorer.solana.com/tx/5QLwtuzDix6m1S4c6ESFoHdxceJsD5L2VzWHE2RtvE1NxTkv3fVYfsZ74iD6Tuqoe8bcDFjDa2r2sK43MHSebvUt?cluster=devnet) |
| ❌ | KOVA initialize (checks structure B, customer signs) |  | not confirmed within 90 s (expired?)  | [tx](https://explorer.solana.com/tx/4Vd8eYS2FMxfYHsyki8msNmbDw1VZZPbv85UNzCk6YrFud174fPUobL7CSmbW55J9NSmkf38DaGBmTaiRNTQvF4q?cluster=devnet) |
| ✅ | test mint (6 decimals) + vault token account + 1,000 tokens + recipient account | 30496 |  | [tx](https://explorer.solana.com/tx/5uMYLstrvUhnsfw2hjQcKCn4WJHhykHC2augCMuKLicV49Eertd3Mm5LXm1YY648e9xfWrgK5eDGmHg3ksgeQhhL?cluster=devnet) |
| ✅ | #1 TransferChecked 100 tokens to a new token account: create + customer approves | 46276 |  | [tx](https://explorer.solana.com/tx/3UZVtmKavGucJCXv93B79kNwhbHmmJZY5YaknYAPiqeHt9FoR6ZRVzr1t6MG8MQRrecxs1UaUDHZEUgWUuCuvTZt?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 46246 |  | [tx](https://explorer.solana.com/tx/4hA7ergwraK16wrmAFcQCWBhNUUqzLgo85o7Lqr1BigHNbATQmiRb98i3ea8rdT9WUtzWFUDpN57C7hkWmWHLapa?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1797061540) (expected Approved) |  |
| ✅ | #1 execute without proof (new token account) | 45787 | kova: execute blocked, reason 25 | [tx](https://explorer.solana.com/tx/4w37rhkUrm1Gk3ac7z1Drmjra1n5c5QtgGtGdGjUxUe5YwayKbKtJcFYwjVrtGJvpJFbkeMxrqjZz697GCEQ9c5X?cluster=devnet) |
| ✅ | #1 execute with attester proof | 86340 |  | [tx](https://explorer.solana.com/tx/4q94bu45LYB4xfcssPXKsBVTmFGvH3Ejwn34AQxZhsitpfGBdDSa6Tf88Xsxx4fmHkYdVCduadvrttW5VH5FTo62?cluster=devnet) |
| ✅ | recipient token balance |  | 100 tokens |  |
| ✅ | #2 Approve(attacker, u64::MAX) on the vault token account: create + customer approves | 45425 |  | [tx](https://explorer.solana.com/tx/3NTHykw3SPDzy1AkqLCJC9FVxS6jxaEUmTJKN8Rj85MuFvAbVTJs7CahKfq9X2e6hHrdW7FhgkjmNWQ5tn7fAbEB?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 39514 |  | [tx](https://explorer.solana.com/tx/3XWwTN132XtTWwDr9KRAyvqcAFPNUCh7hMSdSFxPahbx1qGBeEfZtLi1TH6FQzjAnMwABR8chiQjrBqg9t9dvbTF?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1797061553) (expected Rejected) |  |
| ✅ | #3 SetAuthority(AccountOwner → attacker): create + customer approves | 43242 |  | [tx](https://explorer.solana.com/tx/5VkXK1MXyga8etcnWXUtpKCw4R8zZ5fvwHUCF3svALNCLJiyWLw6vfN9y47cHDTT5rJhBUCawpdZS7pw2ZmisAVH?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 39473 |  | [tx](https://explorer.solana.com/tx/Lq2vWKcdkXg6MYvsf5xQXzoYYHQgNFBPKwVRKBkUawWA5Ajh6ASBSbLdA6ZTMvdwjtttoqz8s7E8ztRA6kbwhAo?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1797061562) (expected Rejected) |  |
| ✅ | #4 CloseAccount sending rent to attacker: create + customer approves | 48319 |  | [tx](https://explorer.solana.com/tx/2pFnD2tBKChW7nuhaocrJErPfyhhGNAUiqDGg3BmkbScEi6QqjM2SP5Wn6y62LrABdunoJnwcxrjsqdyA8nSBnQ2?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 39526 |  | [tx](https://explorer.solana.com/tx/5Lx91moYXUJgv3Brs1BaVDiz3DA2mUkSjTU1bMJYk2sE7jiLDouGStEMafC51ZEAUkZzdHjWHxZB7vpKZvyv69em?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1797072684) (expected Rejected) |  |
| ✅ | #5 MintTo attacker (vault as mint authority, Cashio/Wormhole shape): create + customer approves | 43925 |  | [tx](https://explorer.solana.com/tx/3M8pEsBQGdDTi1WUSYttrbmdm5zdoCVqH5kY4Vt439iNMUVscNrCmQLL22D1cn3Et4N5ZHMA5VqoxpVM1owfDFGq?cluster=devnet) |
| ❌ | #5 guard review (anyone can call) |  | not confirmed within 90 s (expired?)  | [tx](https://explorer.solana.com/tx/61EXRNVqwcW9sVrAWA4TeGCYNNsSwXZGsHBVMTkMysehpJ57VUKBvVEEy9pRUfVBU91pJ4QaEDCv5x9bBtBiUvX2?cluster=devnet) |
| ✅ | #5 proposal status after review |  | Rejected(1797072694) (expected Rejected) |  |

## 23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.01 SOL to partner P: create + customer approves | 43606 |  | [tx](https://explorer.solana.com/tx/5fLnY1ihbydwUcPwEnRvWAvMYcwihcVP2rizRzmpegbEcLr2nhX1bnWEXRi1wLzuCJdxH3wep8MSVxdE4bYpdz1R?cluster=devnet) |
| ❌ | #6 guard review (anyone can call) |  | not confirmed within 90 s (expired?)  | [tx](https://explorer.solana.com/tx/jXxEyyvpnScNSYKzdAtuAcQzd5mqHdx262PM7GZc5425qZh5RrRshkEbifJe6QDGccJSikttE5FzE6XcDtNpqre?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Approved(1797072805) (expected Approved) |  |
| ❌ | #6 execute (P becomes a known destination) |  | not confirmed within 90 s (expired?)  | [tx](https://explorer.solana.com/tx/2WDMsmmd2Xjub6HnzaJdrwwrSFdZH8kiECCzY2Cvx95xHYzx8vHwe3AKN5uuuGXrzBUE3UUj1AxZZdg3CHkT8eMu?cluster=devnet) |
| ✅ | #7 pay 0.01 SOL to the look-alike: create + customer approves | 43606 |  | [tx](https://explorer.solana.com/tx/akeU898H1am3eyDzKrg6Vu2bmbFyiAHFg382SE4JuSBLFyvLZEqHz6qQWqsFPsH8VouYEewm5kKc39eQ492ebKM?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 45828 |  | [tx](https://explorer.solana.com/tx/5y65yokFogqfNndZWDB1zV1FFbW24yJyqzmPKq8KnGUr68PYniEJFS31HPygkNtNNaqNr2XcMFfJaqE9U2Y3cRum?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1797073008) (expected Approved) |  |
| ✅ | #7 execute (looks like P, never paid) | 44486 | kova: execute blocked, reason 26 | [tx](https://explorer.solana.com/tx/3WbdrkBUZ2QWTRZ9s3YPVWvaCRd4jmsjpDjr25JaqgHLUnnZvJzfpG7JB4Ue16Z2SZaHac1ZA3MSjxUF1R8mM7kx?cluster=devnet) |
| ✅ | look-alike received nothing |  | 0.000 SOL |  |
| ✅ | #8 pay 0.01 SOL to an unrelated new address: create + customer approves | 43606 |  | [tx](https://explorer.solana.com/tx/4VzGiqs7FoGfpU3icDC2KPtNZQkPf6arySjoXucKmKdRb3w1pJkxw7ZoVpXjVUbdtFwz2vk7BeYMwNkj3HUCH7rC?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 41328 |  | [tx](https://explorer.solana.com/tx/45ghfWrv92kDAhiS4ba1jqEdgWnGVNdCLznxRdearxAutfpmAcd4BmxorHgczmFgKMKZMu1a8CKEFcQrnR8bEjAD?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1797073061) (expected Approved) |  |
| ✅ | #8 execute (new but not a look-alike) | 80238 |  | [tx](https://explorer.solana.com/tx/5Nb6otJ7RrqddmCfrC3Tq4hPnodSRZLec9yKqKjjEAdhXGUakTo7zBZ6wX4Yg79Gp7CwZVq2ACEQfTJHnZHRMdP?cluster=devnet) |

## 24. registered protocol withdrawal: amount read from the data, or proof every time

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/2ga1gnukKDUejeSfTfqeJAQq8tDk8aPov3SqDxwktEFG6dwk7fEujnogxfzaATZPh8n81u6oTAHq6jbQJzJE1c55?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 34077 |  | [tx](https://explorer.solana.com/tx/3Yd2hRnFCeveZwTMqpm8MGWMcFkLgEVBZSPdkyUaNWtGuRZeWXzsbsq5NFGn5k4tdpWLovwHDmD1toMqWQabQ7jN?cluster=devnet) |
| ✅ | #1 registered withdraw, amount 48 lamports: create + customer approves | 42783 |  | [tx](https://explorer.solana.com/tx/2PXQMyr8bP5qtGKyGC3STtynASbCJa5THHAJgiH1i6vENmfWRNyfQjyBWYRPW5TxhH6AvudvKKLNXxEvUKqZ5cVk?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 41355 |  | [tx](https://explorer.solana.com/tx/4DbCM8pLc5JQTxCLLVhePABwe6ykfVzhEnWQ2qsKjLA7kjXEAccQvfxo4ZqqfM5VEKNqS2iWFjewyhiWeMMAnceT?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1797073069) (expected Approved) |  |
| ✅ | #1 execute (small: no proof needed) | 91003 |  | [tx](https://explorer.solana.com/tx/oAxA9yk3Zcrr1Ncbg85o4Vhc2rLKbSap3F6NQ2NFCz9qxJNt34hkaoYGnQsYtjpRo9bKbEKWmqRU39eLLmFcTdR?cluster=devnet) |
| ✅ | #2 registered withdraw, amount 0.808 SOL: create + customer approves | 44283 |  | [tx](https://explorer.solana.com/tx/5AU2gsFh9QyfE2HSWsePbhRzRvmwTE9EnkX278Mka4dXV5grbyAKeS3oUqWnh9jPoeV9doaawUuRgjWscNxrE5wB?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 41355 |  | [tx](https://explorer.solana.com/tx/4V17v2ZcirF8BsZe2T3X97uKY5gfAVuKQphR4ppriCkH15b7ibM51QWc3iH5X3QWJ7vvZ7E3dn2PMbjzn336kDJo?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Approved(1797073073) (expected Approved) |  |
| ✅ | #2 execute (above the 0.2 SOL proof threshold) | 32810 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/5k4nN2FxkRaG8X8np6Jd6TXAX65AJidBFmAEEf4fJQtRa2vhFPbkHcvHHzxb9aXRp9FgJaHvLpUrWq7qS5Dg4NU8?cluster=devnet) |
| ✅ | #3 registered WithdrawPnl-type call, no amount in the data: create + customer approves | 45723 |  | [tx](https://explorer.solana.com/tx/3549YSjTnt43s55PWTF6Zx7UodiVm4X5dxVtDTzRNSiC6MTV7styBLYe64Q4mgDPMegGr8YSd8tx23uz3i44VjsZ?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 42859 |  | [tx](https://explorer.solana.com/tx/5ftyWg2oTAnEqtT4ADdDf19WkFvp9huRcRwvFuUtaEQTrXmTu3SgeyDgQ8ksJY9tGAgMzPDTYkqVwCZwqSmrcw1p?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Approved(1797073078) (expected Approved) |  |
| ✅ | #3 execute without proof (size unknown) | 32819 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/5KB9s6pdbFVRzi2w1ceEx3GTADMGHAgtqLcbwyy9XWkAxogecC11EpcS7rejXiuqDKwBYUfzw7K3c8b84Knm361Y?cluster=devnet) |
| ✅ | #3 execute with attester proof | 75062 |  | [tx](https://explorer.solana.com/tx/owgKecG2eCtQzApJpFnupQsW7PBDjcobyhmGEXNwv1G84jzNXSoR1BkfLfJYJCzYDTNvghmKq3hhuMGmc6tZYoh?cluster=devnet) |
| ✅ | #4 same protocol, an instruction that was not registered: create + customer approves | 44223 |  | [tx](https://explorer.solana.com/tx/2xzzQoEig8K1UnCFbQH6ofbwt3nLAtwFEuQNGzrPNZAaFSxa57ts7fKLNKvpyeqxunjmj6bLsLJW7GnezdjSYfRU?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 42509 |  | [tx](https://explorer.solana.com/tx/5EL9pZZgAMVZcdsSV8h623g2e5gj5wR17gLY29TRVZnCp8z8pgyX3z4cSLEv8ppESgHuSECakp43GEeG3ExS4XPm?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1797073085) (expected Rejected) |  |

## reclaim. the customers take the vault SOL back to the payer (normal paths only)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #9 CZw8Kn… return 0.03 SOL to the payer: create + customer approves | 55606 |  | [tx](https://explorer.solana.com/tx/4vCZnGzX8Q8ro1w5wDtLFZyCWtxznJqcLxgkgzKRbob74tdmkpeyG7TEXunHrPK3TSt5WRPVFq5SKB5zi9hs4uxh?cluster=devnet) |
| ✅ | (observed) #9 guard review | 44328 | landed  | [tx](https://explorer.solana.com/tx/67Rz3TL4SSHkfuad6vDbBuMgdB6bf3zQEum5hYhKgruKyoaZLqmSpyqmhomYFStCopf5gfsDpJuMhgdnEy6j3jei?cluster=devnet) |
| ✅ | (observed) #9 guard execute | 80221 | landed  | [tx](https://explorer.solana.com/tx/4TDxbcySNLH89PedU5XGiHxgrH96nzNwcv7WKtsPKJktaWcuD2RuGaVVDMniR6tKgy4qjNVySZz32Ga9Zhb2HJyX?cluster=devnet) |
| ✅ | #5 HMaG2k… return 0.05 SOL to the payer: create + customer approves | 49786 |  | [tx](https://explorer.solana.com/tx/2eC9VsP8wi36T4iJdH8s2qsmXbGdaLi36xs94xyxiVLcC9t7YShv5DdEVZfydAMH7a6s72KSPB4r8hGhA1XkQsZx?cluster=devnet) |
| ✅ | (observed) #5 guard review | 41332 | landed  | [tx](https://explorer.solana.com/tx/5tLFwp33CqjZJPaSzTm8fKUKqLqCJfQbiQYS9uDGkzhbxSvvsKQXFCtmjto4K3Mt58RBMLo5nz73AoW9GwwyfRsj?cluster=devnet) |
| ✅ | (observed) #5 guard execute | 80039 | landed  | [tx](https://explorer.solana.com/tx/354L989Szb7JVMYX5za78xmwgD3vNHoHXPzX5463hNPmzyBjSGyj8rJyzqw5W8M5zb2qwHYqHWipPjaRHfmxw8KP?cluster=devnet) |

## reclaim 1. close the review records of finished proposals (rent back to the payer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) 4zMkd8… #1 (Executed(1797061548)) close_record | 12532 | landed  | [tx](https://explorer.solana.com/tx/UyfMYEvJGz9i4i78mynvYBaqrt18X6j4d4bzGu9h67uYc9heBB2ZuSvMh4KVVvJzpgWQY4fiVsCiku5kutieBc1?cluster=devnet) |
| ✅ | (observed) 4zMkd8… #2 (Rejected(1797061553)) close_record | 12573 | landed  | [tx](https://explorer.solana.com/tx/fgc9zpRzNm7Q4rXxCF87rjS5mNBnJWfGjkx9rFwGBCzPxGjB7HMQUFrsdRQMF9X7gEgLNskHREJ5DpbnhdHQ5q8?cluster=devnet) |
| ✅ | (observed) 4zMkd8… #3 (Rejected(1797061562)) close_record | 12573 | landed  | [tx](https://explorer.solana.com/tx/5drzwTjmQ49jp9ng6k5cSs8nEczJ3rp9zjpeytoYAwYV27nLinMxp7FkBBqFoRHpmhcxk7VVuE7vstpKqAzTbqGN?cluster=devnet) |
| ✅ | (observed) 4zMkd8… #4 (Rejected(1797072684)) close_record | 14073 | landed  | [tx](https://explorer.solana.com/tx/3XXbx8UF57Rq8oJWuUiHmUgBQNZ2dzEYbeKTZfAgjyNGm7FB6Q2b3KzJ1EtoHhWgmnUWvhUDYLhM3L4PYHtZj9gY?cluster=devnet) |
| ✅ | (observed) 4zMkd8… #5 (Rejected(1797072694)) close_record | 12573 | landed  | [tx](https://explorer.solana.com/tx/15ncM7aB6efZRekwuZ5dVsWTYgEXP6framqUc6Vzfbor5UjxubqxvZsjaRDZ2d2emzpFgfRV6gJe49GaZ63Gy9z?cluster=devnet) |
| ✅ | (observed) 4zMkd8… #6 (Executed(1797072903)) close_record | 12532 | landed  | [tx](https://explorer.solana.com/tx/3XD8Y7EBS2r4ABH8DbB65yZ3aurV7rGCRKP7qETMjNqRQJg6zbkZ2TeHdkK6ySy391WvbA2g27UezD8iRvxw3xTR?cluster=devnet) |
| ✅ | (observed) 4zMkd8… #8 (Executed(1797073063)) close_record | 12532 | landed  | [tx](https://explorer.solana.com/tx/55D7jmnedqWfqTJbGj1b3LfU2HMAipqsPJ8sVf4pqsL53AkueLimquQHVZnL2fuGynXrmJMr4RhiCew3wdXVimui?cluster=devnet) |
| ✅ | (observed) 4zMkd8… #9 (Executed(1797073090)) close_record | 15532 | landed  | [tx](https://explorer.solana.com/tx/5cdV89K84LmmLDkvrajT4U8HDe3Ggs85g9fxYC3hMJYg46LudSQcbKTX7kHYBam7chm1NEM4s3WMcXNUfodmS8F?cluster=devnet) |
| ✅ | (observed) GmcYDC… #1 (Executed(1797073070)) close_record | 15532 | landed  | [tx](https://explorer.solana.com/tx/3ay66DdqN9TXNjfxYtrhf14dmkoCcDoHSPWNRzFiA9mXCtnXNwapk2J4Tj2Tq4iGVruyd8opF2bBvHYVgvzjts5V?cluster=devnet) |
| ✅ | (observed) GmcYDC… #3 (Executed(1797073082)) close_record | 17032 | landed  | [tx](https://explorer.solana.com/tx/2qM8iNge41MnDKXqzuC5dn77Y2TXK7uTyyTGRjcoPXPKsygQZrFw72N8irBPnKFyoERD1eMo5Hq4B5qRmk2qrCVX?cluster=devnet) |
| ✅ | (observed) GmcYDC… #4 (Rejected(1797073085)) close_record | 17073 | landed  | [tx](https://explorer.solana.com/tx/2fkQ8EMMtq7YeguvpFKSSmMvCd6LnPbSiMGDyVUwpAtHB645NcS1qLdC7ThqQNamv6YjWAeGp9Kb3Se4CJWFNYak?cluster=devnet) |
| ✅ | (observed) GmcYDC… #5 (Executed(1797073096)) close_record | 20032 | landed  | [tx](https://explorer.solana.com/tx/292zJZuYCvYxtiRfMxhudu4x8cueVP776uNLGwwUEE3KvZFg3539J4HVvdCaFWz3hj4Z6DR5Yhaui3SuhJ7zcU1q?cluster=devnet) |
