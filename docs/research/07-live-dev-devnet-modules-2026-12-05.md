# KOVA live scenes — devnet M-TOKEN / M-LOOKALIKE — 개발 모드(대기 단축)

chain: devnet · steps 52 · pass 52 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)] multisig idU1NU5aSWnzHiWFzuhnmPGygenJGfSxdQo6m9j2iyA / vault GisUY5jrcA83io3Fc4PsfPdmSdXXHc1Cj37uqtqTm5L3 / guard PDA FBnE1mcTJrmEyeQbrhmKPzcvQko7uZVUFQcdRXYWPZQ8
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] P ZbmP…6axa = ZbmP6YqA5pTvcMxtdE2estGQSw11igqqvw1iR856axa
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] look-alike ZbmP…6axa = ZbmP6YqA5pTvcMxtdE2es1zQSw11igqqvw1iR856axa
- [24. registered protocol withdrawal: amount read from the data, or proof every time] multisig HQvNHe2Fs2vg2gq1uMTwH9GuwsxDW1cDM29iDR9HMUvd / vault Aw7cHAxzVvRoZxcVCcZWE9RpNgPyksAKumkJgnHhfnJy / guard PDA 5F4peNSLa8bfrVYqY3K3iJ66XvHjcfsp3T5W9ar5UBBT

## 22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/4Ayz1U2Rvef1rKzoNAagsczdHLDAtFKEQEGZvmjcWg1RhVQuEA8aPpZJJLt5YmqhkEmtBqGNq1U9QhxqKDxBgbEo?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22216 |  | [tx](https://explorer.solana.com/tx/5BJPFahHqfyfiFzvnLo8TKd1FKdR4Rg1FZTGUPa1Mvy2vw8QJSXCyqhTZ1cjpLuXHVaMeDG13kBKigDo64uRRuy2?cluster=devnet) |
| ✅ | test mint (6 decimals) + vault token account + 1,000 tokens + recipient account | 27496 |  | [tx](https://explorer.solana.com/tx/5dUJ3baqA4mto25YWuxHm2mxLjwzF6Pd8htkqqKbyKWMzhqPUsEo1Az9aM89FaU7xvVWfrdDARBEpEmUUtWC5uEQ?cluster=devnet) |
| ✅ | #1 TransferChecked 100 tokens to a new token account: create + customer approves | 47956 |  | [tx](https://explorer.solana.com/tx/2jsihxYxNvvTb8VydfBiAo8kp5mmj8wSNJ1W4FZa6hGW32oEMoqhL8SvhGRkMn8t18YHk3AcmxcePo4ThYb2mYbD?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 40075 |  | [tx](https://explorer.solana.com/tx/iPzKNCdV3E1fFkB18jcJVdpCBRoWubqQYZBV5JRuKGCB17otjegDzq8EjaETiuSamwgoFiH4GPTzi2tFZCMBBzA?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1796479191) (expected Approved) |  |
| ✅ | #1 execute without proof (new token account) | 40024 | kova: execute blocked, reason 25 | [tx](https://explorer.solana.com/tx/2GneYjPxcEtSnHgmb6PH9E9CrJ4XJiiQzTZm9CzbZLGa2ZM7ZgenS6YH5F59gBodeLb478n24U7ZXhFMD2wZ7sAB?cluster=devnet) |
| ✅ | #1 execute with attester proof | 79562 |  | [tx](https://explorer.solana.com/tx/2RQXotWipaWEswDukUof457qNQDkvCcNKudFtZbMe9hjhmm1vkXwP6r9cVrrx9kBFXo8iKgMbdsvPMmxtG22TbKi?cluster=devnet) |
| ✅ | recipient token balance |  | 100 tokens |  |
| ✅ | #2 Approve(attacker, u64::MAX) on the vault token account: create + customer approves | 45605 |  | [tx](https://explorer.solana.com/tx/5FbswqodtUUt1qAGMyvu2a5Z1kkVUb6ptZum4GhD4KNgJJpCFRT3Y6os3JRvxF7fi8FWnCeQjR71DTChFWDJTAkm?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 41124 |  | [tx](https://explorer.solana.com/tx/5HKQDBboYc4abUcxFJy2SuG2z2PpnKGUVUqyJKsPDgXU4L7zZQYUeC3S8bwwCQbtRFYn6QWWVEK1U57Nr1fAGz9E?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1796479198) (expected Rejected) |  |
| ✅ | #3 SetAuthority(AccountOwner → attacker): create + customer approves | 44922 |  | [tx](https://explorer.solana.com/tx/5H7WSZ1RpqzgZfyaoinAjHEvNKwr2ekQm71M9KgLJ2xm9fA92DxHzkVZZ3LTnLBmqCFLCQvrGodJmDaFmS5pNM6X?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 39581 |  | [tx](https://explorer.solana.com/tx/3oMUVcMWeBs4wQ2BjTzFQzJxbzKRoNDgqzFTKcuGM3CztGTi32936mMBQhZWhwf1cbzv1biqJRdDDjs6HeRnxiW4?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1796479202) (expected Rejected) |  |
| ✅ | #4 CloseAccount sending rent to attacker: create + customer approves | 43999 |  | [tx](https://explorer.solana.com/tx/4u6cMa6dWKHxP7hn35NiiaCU5CRTxzhQVBUXhpkvWNcBkmi8vqXCyUJxoukptAeyWCHiWYdXs152FjzsbQEgY7cY?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 39636 |  | [tx](https://explorer.solana.com/tx/399F8iycCWUmCyUqgEa8A5t46SseUtxYPSUrXZFazEFEVbXTmAGyox3j1cNshDFoJSPgNfMwU7uNXoHoEsYfvaZc?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1796479205) (expected Rejected) |  |
| ✅ | #5 MintTo attacker (vault as mint authority, Cashio/Wormhole shape): create + customer approves | 54605 |  | [tx](https://explorer.solana.com/tx/5FvxmiKi8J4FG2qmHD6ik6SdQfS44t3inmatyqur2puWtReSJWjd6zJTAD6MnkYNAZqEEhtvoF4RMhBzqMM5Rurb?cluster=devnet) |
| ✅ | #5 guard review (anyone can call) | 39626 |  | [tx](https://explorer.solana.com/tx/5uc77yg5FXodnYQ1cBum57TpmxsaE4RZHj86y5cvsH4mXjb4x9aossTC3rNnhAtc2pL94aiBLKCuDmkNa8EVF6qZ?cluster=devnet) |
| ✅ | #5 proposal status after review |  | Rejected(1796479208) (expected Rejected) |  |

## 23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.01 SOL to partner P: create + customer approves | 43786 |  | [tx](https://explorer.solana.com/tx/3Tm57Aw2jknb1khBJHbj2BKAqRe6hfrQ7E7mX8qMFqLSFyEA55JewRmmtfgXKKPpsHziQ1y7ajBXJSTjnjKHVkQn?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 39904 |  | [tx](https://explorer.solana.com/tx/GEN1GWKhwzxocATXdC232UdxjGkys6CUn2cozT9uFHq1xnudKbU84PhPAHYTivnU7boTy4HykD2EYjKTZXJgGJe?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Approved(1796479211) (expected Approved) |  |
| ✅ | #6 execute (P becomes a known destination) | 73326 |  | [tx](https://explorer.solana.com/tx/5QehHj7wZPD4S8e3VwJUQTwCF1ZPFKvGKrcSEsTo3WPWqWFH6EBjRJm4TYPTU56tYAUQogMai1UyzcGPVckRNTgX?cluster=devnet) |
| ✅ | #7 pay 0.01 SOL to the look-alike: create + customer approves | 48286 |  | [tx](https://explorer.solana.com/tx/5NTZQKbyyznp2mcQGhgjDZ2PEX89VeniANbruic5juiuCVbq5U6GXzuqYGEYBFQKUpbFNc7ttGfdordGQvRRBPvP?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 39904 |  | [tx](https://explorer.solana.com/tx/2GizKKKoLHWzwPAFixvWfP7ANzx7jGjobhFcGfz6tJaLfqywPZYKuimbHbz3AESHfnZMhhjbuCtNWXx8xgbrqQpG?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1796479217) (expected Approved) |  |
| ✅ | #7 execute (looks like P, never paid) | 38578 | kova: execute blocked, reason 26 | [tx](https://explorer.solana.com/tx/5MHzb2k2ft4RrmXyznv2Pwhbz2NP5qBLXnU59CadNbwSuhd4KaHVD42vy2psg6zcu8KFmS78YJKVpdZ1W5SFgMcs?cluster=devnet) |
| ✅ | look-alike received nothing |  | 0.000 SOL |  |
| ✅ | #8 pay 0.01 SOL to an unrelated new address: create + customer approves | 48286 |  | [tx](https://explorer.solana.com/tx/5pdHrAQ4qeqziyZgCwPPiQ4dtoiucJx1gFTofa54HPPMWQrhpkkJKsmeeEnp39mUE7JNUAE4p7x8fwGkvnuxRt79?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 39904 |  | [tx](https://explorer.solana.com/tx/8xqcZwYQsbQeCiUQRnschM4fPKEAvLsmeoqQX4fKyPxfoce7BAvetYCu2kCpaLhVvRfrRU7jFbi3Hav4SH2WwAL?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1796479222) (expected Approved) |  |
| ✅ | #8 execute (new but not a look-alike) | 74078 |  | [tx](https://explorer.solana.com/tx/5Pki4QSXnPYknF96GwMa1paN9sNEEXLygs64Q8sN1BuBNPtG2pGTbvBdeuBVQYheGbekrk5diPA8LHVBxo1bcBvA?cluster=devnet) |

## 24. registered protocol withdrawal: amount read from the data, or proof every time

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/5y61fjJD7G3gP9A4iwF2VXRySM426sfu9XpkE2Xm5GtPQQPGGBDMVMFMwUS5SCcuXKxcgrmkebizwEJNVDNbh1C7?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20986 |  | [tx](https://explorer.solana.com/tx/47nYMNkvEjLVFPDiSfmYf7NN52kryLEf7irU1U8eyXgav1HkdpDaeckAvJ9L4DvYSHoarG4zdUGDMJK15iiMYY4A?cluster=devnet) |
| ✅ | #1 registered withdraw, amount 48 lamports: create + customer approves | 50103 |  | [tx](https://explorer.solana.com/tx/4AAWRMNKe435YtCxTnsKe28bwb1uE3ZPj7KsbM8TzYGGnpb555sfbDrYbsb74fPdQudCgEAs1Zm8A9k1oX2j3NEM?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 41641 |  | [tx](https://explorer.solana.com/tx/5m6Hegty8VmCKbUbX2iBeQRq2bsAxBEh6XJ3KH3ozLW2Vbo2U2ThYYiKa1iF8v7SE9dCP23tVyN2hFuDAbHczvVh?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1796479231) (expected Approved) |  |
| ✅ | #1 execute (small: no proof needed) | 96708 |  | [tx](https://explorer.solana.com/tx/36YSppcMEr9bGrrBqoBADeDVp7C7XJoPVFF4ZkAAddbChwhm9PGc6SX3oLmZyFFiACzxjZNXYFtWiDdcuiv4fcaf?cluster=devnet) |
| ✅ | #2 registered withdraw, amount 0.808 SOL: create + customer approves | 44103 |  | [tx](https://explorer.solana.com/tx/2jNq877V48JqwME2tkk7xyuedL3an24oeZPmo2cRf52dj9NurwjrL3XVvV9w4tv6pEoP8Fepz4AGqu7ZMpmTjCYC?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 41641 |  | [tx](https://explorer.solana.com/tx/356P9aTY7yt9xCAtWoHnbfmSa1t2upyjYyMMFeLYNwx6hVqSP58rJ4DzHzryBDrV1MmuxSL6KLze6uixbaobjecz?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Approved(1796479235) (expected Approved) |  |
| ✅ | #2 execute (above the 0.2 SOL proof threshold) | 39201 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/4dPz96BcPRsnEtAgHmVgYsJWTKaB7BbpPqca9FsoryCTzc9YrMpoRbyawHRmiPCfMP3wop9uiJqaMckxFziLWiCt?cluster=devnet) |
| ✅ | #3 registered WithdrawPnl-type call, no amount in the data: create + customer approves | 44043 |  | [tx](https://explorer.solana.com/tx/3N24dTJgfNJvCv4hEaewkfMaLBvCaqQC9ZYbzsCvs6QLX8ewftiRF9qzJj9UNiTtFhnQRusQuG9hnkCsA8pyQ8FZ?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 41644 |  | [tx](https://explorer.solana.com/tx/c68nnQFRPasFW5ehVZASAhKEy5WwyS38Yq1SKHT7uiWy2hD5dMWctNsbho4MUM7AEncfJyg1y7mMo8ePDYpJHWy?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Approved(1796479240) (expected Approved) |  |
| ✅ | #3 execute without proof (size unknown) | 39205 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/2hAoaSB5vYsZeBKT2PKe3HznsPsVeXXVQVn9zmcz6XEdJUNEKViH17q2qJBmvM7Ynqcmapr2FivmeoTyNNBVuiFq?cluster=devnet) |
| ✅ | #3 execute with attester proof | 80788 |  | [tx](https://explorer.solana.com/tx/4CEXKpFm96Leuh4RxejTZySDhoarXpfuVUWYaM71Lzox9wbYPMsMpoM6TqFLadFffuhvC43GRRFEyiurKx8EW6uL?cluster=devnet) |
| ✅ | #4 same protocol, an instruction that was not registered: create + customer approves | 45543 |  | [tx](https://explorer.solana.com/tx/3Kq9v1dDVgEGuRwhp1dRQLYbdKu5Z7jK2J8wmuS9vpVXcsMCkG61kSY45s8UJguqh339RLnNiUwQmsAVbCH61dDh?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 38214 |  | [tx](https://explorer.solana.com/tx/44ZKahH8yoKYmBYKEFYmN7z67LRgr4VP8U6LSa22HjFaj4zTMUefRS4YRABLt2r575dN9BbKtJxrVv4Q4Rin7u4k?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1796479247) (expected Rejected) |  |
