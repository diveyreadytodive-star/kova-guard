# KOVA live scenes — devnet M-TOKEN / M-LOOKALIKE (둘째 프로그램, 운영 하한)

chain: devnet · steps 70 · pass 70 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ

- [22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)] multisig CdBX9fpa6uuFXo9fN7oiTXjRY3BQj2AtU5g73RN3AUcn / vault GWaDMCHF1jwpc2ewZoL6BfsbBM7a1WG9gqLc2CHBF7ZX / guard PDA 21x9SmexDtGRbqe5THW8GQ3iqMjXXQ2x6ipqpXNrhCAw
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] P 9MeH…SGiM = 9MeHu2w3rY33muxPgoyENpao9LpBzKdThAGdnThgSGiM
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] look-alike 9MeH…SGiM = 9MeHu2w3rY33muxPgoyENp1z9LpBzKdThAGdnThgSGiM
- [24. registered protocol withdrawal: amount read from the data, or proof every time] multisig 5wVfGgu5ExqeF8uQi9uPYzSyqBFwZAq8BkWKM6j2P92s / vault 78qvd5NUFgCpowdT7V76ey62jvX5tbRBjR2DNSEeuT3u / guard PDA 5SK2Dnbh5EBPDQN4Tk3Jgd6d5Qj5STcBpjRozEZyYErC
- [reclaim 1. close the review records of finished proposals (rent back to the payer)] reclaim: 12 records closed, rent 9331800 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim: config + book rent 0 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim total: payer 15143905482 → 15227776132 lamports (+83870650 lamports, fees included)

## 22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  | [tx](https://explorer.solana.com/tx/5FGHkx3LAHqoaoseE26FbsFMwuzipo4bFScsbb9BgqMuvugDBtM9PLp4ZK3kYT3vpNKp71CspDFTtXGrVKzDK5yN?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 29077 |  | [tx](https://explorer.solana.com/tx/54TyX74j4ZAufdYKssTbByXpcTipHxxkRNNoaBpPuM9qQNXkLdMCofoSZ3hSUFVV1CQQ7BQSK3kaF9aU8CLEYPAT?cluster=devnet) |
| ✅ | test mint (6 decimals) + vault token account + 1,000 tokens + recipient account | 30496 |  | [tx](https://explorer.solana.com/tx/5586K45GYpJxT5AWugmWArjRxwGNytsYsNGHne6EXyecHVXXDHB8YkqWaLS1ccG6c4bmvwDBQ2Js57iGyzGJCMNE?cluster=devnet) |
| ✅ | #1 TransferChecked 100 tokens to a new token account: create + customer approves | 44776 |  | [tx](https://explorer.solana.com/tx/5Cf51mxYMdBrWHPgihVGHf9QcuompfQFyJh21UpvJTrsutNGjFop6LrGuPKoVNs93Ne6S3CaLecrsW3VqQ77vo2h?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 44748 |  | [tx](https://explorer.solana.com/tx/4F39aC3MroM3fUxxFEALxEcXD3ErKcFZ93hVuVfTadjUDSqH3iNYGKKfHCX48raXEsKagbvRBkwpYz4aie5WVg62?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1797134548) (expected Approved) |  |
| ✅ | #1 execute without proof (new token account) | 45886 | kova: execute blocked, reason 25 | [tx](https://explorer.solana.com/tx/8SNZrwcBn6QcN7wkesu1zBwFdWYUYe3hHjcAZDnp9eAHdwTwACf89Q9aoVheTkNu4JGVsdB7YXWz4WQVbWW7g6F?cluster=devnet) |
| ✅ | #1 execute with attester proof | 86660 |  | [tx](https://explorer.solana.com/tx/5MY4A87pNEneqdLRykkJRYgXwscytUkuBFKXuciM3Ts3y6CwdbjBXoSf8KAj37ARnucP31oWafxzuL7L4tWAG7Nc?cluster=devnet) |
| ✅ | recipient token balance |  | 100 tokens |  |
| ✅ | #2 Approve(attacker, u64::MAX) on the vault token account: create + customer approves | 46925 |  | [tx](https://explorer.solana.com/tx/3hsSdWGsrctroy3AXLz5z7vdfxtn6K88MC6sxwCrfDYJacRVLS1FfK6euTLHF1mgoFnCdCVkeP9RCttR8XtY7LMP?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 39514 |  | [tx](https://explorer.solana.com/tx/4yqcefeppYXMaLJsNt6nDHLVWXefArv25L1PxUL9DxsZNy51P4AJEpp5P2vq7f7u9o9qcqtsEJrpoaZHp3BWvYdn?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1797134555) (expected Rejected) |  |
| ✅ | #3 SetAuthority(AccountOwner → attacker): create + customer approves | 49242 |  | [tx](https://explorer.solana.com/tx/dSDk9oddN7NDtfnnnzcSttXCfKaVjFjcZY93LqLa93X9LcasjkbukuwiKUVygsxJJZq3p6bcqXJsVq5bj28nGBC?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 40973 |  | [tx](https://explorer.solana.com/tx/tH3v3soc1AZhzYmWSJgeZDQRMv7gGAfqnq3C8oza6aEaRvdFDbfv9Pg2SEcG55jwGjsjdN66wgJ1qn9gAHGmfvc?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1797134558) (expected Rejected) |  |
| ✅ | #4 CloseAccount sending rent to attacker: create + customer approves | 45319 |  | [tx](https://explorer.solana.com/tx/5uaTyXMtCkwHGtSy1xEkhDyoFfUztP97ugWEhZgfxmmigT7gyHsZW6pfsj8fUGh2KCHs4tV9DwvrwdnTfGQsUohG?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 39526 |  | [tx](https://explorer.solana.com/tx/3GF23upm1mwYkUhXn34LLSGH4v4k2uC2e9zW4Ne8vDyw4YkA9AWy7DZnqi94d7x9zJ53fEFpNqA8cXceZV96hZ9d?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1797134561) (expected Rejected) |  |
| ✅ | #5 MintTo attacker (vault as mint authority, Cashio/Wormhole shape): create + customer approves | 48425 |  | [tx](https://explorer.solana.com/tx/461jGSiBJM5Lj4vJ7VwkjzRKQ4UvdQRmFToAKjEfZBE4GLjmHD1bMeWcE1i7e368rYj1qWiKkPnbUu4X44A6iwXG?cluster=devnet) |
| ✅ | #5 guard review (anyone can call) | 41016 |  | [tx](https://explorer.solana.com/tx/2b3A84eWSzwS6G7BuFH4axRF42h5k3wMDLG1o75hFYev35NPPcNrwFNPCRWYCM67q8QS9pduZcz1i334GvsBLJJm?cluster=devnet) |
| ✅ | #5 proposal status after review |  | Rejected(1797134564) (expected Rejected) |  |

## 23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.01 SOL to partner P: create + customer approves | 43606 |  | [tx](https://explorer.solana.com/tx/39ohdZUFqsSjz1zyhRqZCTcqV3qQinqrT2yDCTHBRzSDJc24sYyVzmqERFD86xfhhcPJ6y9NiJ3xU5GbFCxJmqUa?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 42830 |  | [tx](https://explorer.solana.com/tx/5ZMtg9s9TYH3epEsxRiWBRKpwWahZb54p7FGyQvqUc5CNcR8WvhQzPYH157hZAc4MfbT2SLw26cfNiXUktM2Pd8Z?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Approved(1797134568) (expected Approved) |  |
| ✅ | #6 execute (P becomes a known destination) | 80471 |  | [tx](https://explorer.solana.com/tx/5qsi3efMoaP4j2QR2q7e16TWiBctSKu7XcUoAwVCCbB9erV4nN3M21Zeop2KxZLyau3Y3vHG99839WyGsxqUVA9d?cluster=devnet) |
| ✅ | #7 pay 0.01 SOL to the look-alike: create + customer approves | 49606 |  | [tx](https://explorer.solana.com/tx/4E1gf3DpQ7NcmKExdjeFinKgZzrdJiyZ3tdXpzkChj1HLEwVR3zTxJmdonh3o624kJN12y12EoTAKFcB6U2RRjy?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 42830 |  | [tx](https://explorer.solana.com/tx/2BuXVUFWG2n3Btd8bPK2dqC5Gr4qobFQggXJtUw3LrxdbLWT8kh2TWundim1fSWDhnWs3Nn54AVLy7U4awEKe3HJ?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1797134572) (expected Approved) |  |
| ✅ | #7 execute (looks like P, never paid) | 44446 | kova: execute blocked, reason 26 | [tx](https://explorer.solana.com/tx/4L2Prf6YEc6o5cJXgAesw6Dref7CRXroXmm8a5iLSKLeo5RiBfkkChoyjWEhKtFfofTUZ2UzuFnA3q59QSbNb6fJ?cluster=devnet) |
| ✅ | look-alike received nothing |  | 0.000 SOL |  |
| ✅ | #8 pay 0.01 SOL to an unrelated new address: create + customer approves | 48106 |  | [tx](https://explorer.solana.com/tx/2xNeFJxtyS4oPEiokdXMwkLTjNWrFSG1PHwzxqZPLfcdLQTPcFZKZTn5VSjdQcyiyjxuXhEQ8FPkYVjpXH8LqAb3?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 44330 |  | [tx](https://explorer.solana.com/tx/2DFjvTJGqkiFKTovvn6jCipX9ESbvAaBJDAf9eC6YfNGJiaDtgZYy9ZJdFogNgeohxZLkYS3CSoMCBArEYYJzqy7?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1797134577) (expected Approved) |  |
| ✅ | #8 execute (new but not a look-alike) | 80698 |  | [tx](https://explorer.solana.com/tx/4QSBX62xtExAFTYxbrkNTJwvco24tVd5ok1qicAwWAT3oPzCkt5Vqi2AwMxNDBgWPTrjaUW88uyHdaAVKeP8RHoo?cluster=devnet) |

## 24. registered protocol withdrawal: amount read from the data, or proof every time

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/35JkVDuyJQmSkf2LXqcFAJtHsvQs1jVr9Y1sGAxEGSFKXM4YQ9hkoqaBVb9LQgP8mArbPuUKkZ7qTGt8kdWZQ6KE?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 31076 |  | [tx](https://explorer.solana.com/tx/56qFQK1TyvAEhZY579ai1UYNH6QUpvi27HkFn3zdBUmmL18my5611dhCfNVghXFgnqZ3gypfcBhxUY8UKCJvuUic?cluster=devnet) |
| ✅ | #1 registered withdraw, amount 48 lamports: create + customer approves | 57603 |  | [tx](https://explorer.solana.com/tx/N1XUhYvWJsDXFv4Ry6y6CsYUoxWxWuZZqxCwH2JV43ATYmZog21D8v4dCdtqDo8cMuCTJzBPaVtdeka5CUeAEDe?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 47468 |  | [tx](https://explorer.solana.com/tx/5miEYjXM5vrGedRSKYnuC3ckyuTzHENroPtRA79WpNsqz5NhQ6oxxZYzKfoWTsJAjEj6YxzR91FyBNwr6gdBw48t?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1797134586) (expected Approved) |  |
| ✅ | #1 execute (small: no proof needed) | 91191 |  | [tx](https://explorer.solana.com/tx/2qxCpsSgDkBhEMZo97paVsZC1omU6JY1grjkVRQ6P4ZTqANaC7BvkjjpxfUSCYPTdqFquLSYS8ghY4upusYzULtj?cluster=devnet) |
| ✅ | #2 registered withdraw, amount 0.808 SOL: create + customer approves | 50103 |  | [tx](https://explorer.solana.com/tx/2kdWZXeem3TDDJBhreQSH71dGSoeRrMGs1bMWVNk7fawmaLLeJRTPRnDYTxhXcya2boGgyekthNdwzyLX2yQyb4Z?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 41468 |  | [tx](https://explorer.solana.com/tx/5Nr7K3r2gTLrag6ZSvxW4En9Vyh7V7WP6qGQyVDdbWDBB6tMNrrJfGgkbEXV2FXs1oFjouw3QhCQPhUJDeFfiD7q?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Approved(1797134592) (expected Approved) |  |
| ✅ | #2 execute (above the 0.2 SOL proof threshold) | 32807 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/58UG7LG4xmuNZfAFJqLuSLr9niSLuSypPmmEv26fRhVhCbfJbjjBB8uMUckCy9Jbj1VQxWgCTyM1B4jC6QUSyjxz?cluster=devnet) |
| ✅ | #3 registered WithdrawPnl-type call, no amount in the data: create + customer approves | 51543 |  | [tx](https://explorer.solana.com/tx/3kp2C81hBisMLj811b4K1BTLZgRM97S5Mc6W9JzkfNxCHPTBnj7LWu6gPimFHsjFvD2i4rfHnrtWuAQ6UiVERDsn?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 41472 |  | [tx](https://explorer.solana.com/tx/2KjMUhqG9dcWxcUjSknHMBV7Hx4kaZcW9RQ9bRKzVr6kdR2dESZGoJd9TA44T6voTPmeUVAS6STpuw96qTwkRwDE?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Approved(1797134597) (expected Approved) |  |
| ✅ | #3 execute without proof (size unknown) | 32816 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/2p8nUJgADVHpY6JM6iJRwzUst4hEReiKW79FruLLrwvmZpzLnhfxd1NJuguRjJPCgVZ1L6UcZEJUEmz5pHP4SSYb?cluster=devnet) |
| ✅ | #3 execute with attester proof | 75244 |  | [tx](https://explorer.solana.com/tx/5biPX6d82miGp66FZx9BU5pYghJmV59u7X7LMPf4gGSy6EYfJkkGVKL1nNkf5ezB9oLU4osMS62WDHicDYbhHFh5?cluster=devnet) |
| ✅ | #4 same protocol, an instruction that was not registered: create + customer approves | 57543 |  | [tx](https://explorer.solana.com/tx/3fzbGgWJLKncSkENsJwtRCwNpWeutJE5EJAJmMLJzzXJdpfqwu3BQch8V3xQ1qvMqorRreEs27eJBG5B36SWYsGM?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 39570 |  | [tx](https://explorer.solana.com/tx/4aombgxhv4wWGFDQ8b2GhFvbZsThkEB1uSv3RbYPbhpnzGrDUeNQgu5DeZZBvp1mvxREQTox7o59MGzKg4nv2GEf?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1797134604) (expected Rejected) |  |

## reclaim. the customers take the vault SOL back to the payer (normal paths only)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #9 CdBX9f… return 0.03 SOL to the payer: create + customer approves | 45106 |  | [tx](https://explorer.solana.com/tx/jC8wec7gKGBuGssC2YMVaucWTWnB7ze2gngkAE8Ka3w1Z3tPuoEqPJWMwEpiqC1Y13SEBJgNFLwAr1gveLZJ9f1?cluster=devnet) |
| ✅ | (observed) #9 guard review | 41330 | landed  | [tx](https://explorer.solana.com/tx/5r4ANn2wb3DZJPCMax8QR1gHF7o4euUcCh3qJBafaC6fvDzsMMc2s9mj46hKi1JxyJAfZrrDcNCeyzm3ZtYLxgxu?cluster=devnet) |
| ✅ | (observed) #9 guard execute | 80345 | landed  | [tx](https://explorer.solana.com/tx/3n7JUMVW7Q7Nq1WJG87Gbieh2xR3xt4i4gqKYyS6Bdw5Td5QGo6PpsL2dQmp4LjQVCBoo8cfTjedp9f66FfgDHHX?cluster=devnet) |
| ✅ | #5 5wVfGg… return 0.05 SOL to the payer: create + customer approves | 51106 |  | [tx](https://explorer.solana.com/tx/5FAtuoYPZLgsfMntmst1KEZy6sp4J8mEapKsye1ABwYGwt1Pi2vNAxwpCbk7XiUomFLrrvfxoarS9XwqS4B4hdv4?cluster=devnet) |
| ✅ | (observed) #5 guard review | 44445 | landed  | [tx](https://explorer.solana.com/tx/ZszLoA3pxQ2Jm9Hz2zUdakjPtC8j5eMtBhTkT2e7bW6cCZ6kzk92QdiwDqtBzoVLufBj5FN6JqKD7a1WfxnLvwm?cluster=devnet) |
| ✅ | (observed) #5 guard execute | 80225 | landed  | [tx](https://explorer.solana.com/tx/3WsYxNutL5bZFBByNEGnnSXXVCv9PTfy6XuydXRt6SkN4ibtuYhGJNm5CvM7PtoQaKeYCMRKV782pKCACFGCXMBu?cluster=devnet) |

## reclaim 1. close the review records of finished proposals (rent back to the payer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) 9zfnrV… #1 (Executed(1797134551)) close_record | 14032 | landed  | [tx](https://explorer.solana.com/tx/4VuU61vPg81eMY6emVoCEcko18f9P6Tpssmuan3NNxyChwwkiHiWcChEePQs8GEDsgUReHwyYkA8Ji9ouQe4F9fC?cluster=devnet) |
| ✅ | (observed) 9zfnrV… #2 (Rejected(1797134555)) close_record | 14073 | landed  | [tx](https://explorer.solana.com/tx/5PJQMwKVBZbovQVpXDk6CPJ7yWNjwqTXC8T1ysoMYEU5ioVyuMJEeHXUPdEJEERxsyPgjWqD1a1nwGYVPKrgQRse?cluster=devnet) |
| ✅ | (observed) 9zfnrV… #3 (Rejected(1797134558)) close_record | 17073 | landed  | [tx](https://explorer.solana.com/tx/65rgzdU8yHtmkzKs31ug7BqWidD26fYfynRcgHJFh5wRN33uqiLwoGtSGwGT5tdJAJoBgCdFG1fRzgk5AdSyWZ75?cluster=devnet) |
| ✅ | (observed) 9zfnrV… #4 (Rejected(1797134561)) close_record | 14073 | landed  | [tx](https://explorer.solana.com/tx/4i9HcKymH1yMGJCKPjPBNQs5F7vUVSakk1D4fKAKrqS4z5KthHtNPsCAv4hHhaEFSmyuAA8An8qMYiKAvMHLb9XN?cluster=devnet) |
| ✅ | (observed) 9zfnrV… #5 (Rejected(1797134564)) close_record | 18573 | landed  | [tx](https://explorer.solana.com/tx/44pwKuf5WfVbqcaDhwSLHvwc8cvEJkB9EZG8WJfTyDUjLgiTSTqn7d3DuS3d9NuZ26cEBzrRX5WtcNea3wBz54S1?cluster=devnet) |
| ✅ | (observed) 9zfnrV… #6 (Executed(1797134569)) close_record | 14032 | landed  | [tx](https://explorer.solana.com/tx/Dr97PVrdDGcsgvcgLTkcdpP82fr9pFTEX4Pd8kHrcMfH7YTnTNtgK9KVoBAtfQQq4uC8iDdWy3Ke1jjyJia97mB?cluster=devnet) |
| ✅ | (observed) 9zfnrV… #8 (Executed(1797134579)) close_record | 18532 | landed  | [tx](https://explorer.solana.com/tx/3pKM2CnAXNewmgJq3FbtRSVvotadMFrPpXbsbpzionp3277jJ1NLPTDJ9rxwV9KV864JWZzQpKxdzPYZsyg96xMb?cluster=devnet) |
| ✅ | (observed) 9zfnrV… #9 (Executed(1797134609)) close_record | 15532 | landed  | [tx](https://explorer.solana.com/tx/3nptJx9fBLnDAgkMvRstvS87rHxXL9qAZD9FJjywMc6FNi8H9CdhsPeiVUEgH1T2WPGBCQ2KfeetdkHNn4LubBTJ?cluster=devnet) |
| ✅ | (observed) G5Do1m… #1 (Executed(1797134589)) close_record | 20032 | landed  | [tx](https://explorer.solana.com/tx/2LyyRF8u4EiQcHsAL2K17CcUxVKc8yyxeXL11EgdMzWwXKwFLamLQfZytTiaNorXRE9xSM9aasWtcjjVebp9TchS?cluster=devnet) |
| ✅ | (observed) G5Do1m… #3 (Executed(1797134601)) close_record | 12532 | landed  | [tx](https://explorer.solana.com/tx/43hju1Mx2HNWhyMR3jmGUkgArDZqTZ7baW3wAfx2V28p1s9sYU9Rct45KemUtYD6qHunccEmVE3LmGhFaQu7UeGV?cluster=devnet) |
| ✅ | (observed) G5Do1m… #4 (Rejected(1797134604)) close_record | 17073 | landed  | [tx](https://explorer.solana.com/tx/5paA7cWBrbayejYWvcF6cpUfv4S5bBwLqMjJpNrZbV1yTkh7fsVj1sR8iapWmu46Psi7mXSZrbdCJmx7WwisDoqD?cluster=devnet) |
| ✅ | (observed) G5Do1m… #5 (Executed(1797134615)) close_record | 12532 | landed  | [tx](https://explorer.solana.com/tx/h7imGM4ijmkiy2Rh9BD6enX83efV9ymL321zKvbRLdiHMuqDRKgeqFS6pXNvsRi7xxnbCd6Bi1NNkS63LMyRpq5?cluster=devnet) |
