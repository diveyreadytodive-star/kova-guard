# KOVA 12-12 fixes F1-F16, F19 — before (build D) and after (layout 3), local LiteSVM

chain: local LiteSVM · steps 311 · pass 311 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

- build D (before) = target/old-build-d/kova_guard.so, sha256 2823767fe648d045
- [F1 [build D]. the policy authority switches M-CAP off: when can it apply] multisig BSYAgmzfDfMdzy6Yw7GYsgtboisjGgyoaxDg1hehdbMk / vault CSLTGaTTwXX87MVCo6hSHX3wELZaYBodSXHBRJvpMzxR / guard PDA Gr9AqzCGjfsWbXD77j8F4mk2EzzeNb1Hy3vo6xeD29vs
- [F2 [build D]. replace the attester, add and remove a registered protocol, 16 slots] multisig BBWuacELUSP4EbgFsBTbLhwhxjttMkpdpk8oMD7QmQd6 / vault BVZx8qoDe8vPPfoyKAjanaBJ8fEVarH5qKqvcCEgg5tY / guard PDA 7QgEJxCUFziZAdrnhncmnv38KSsCjDn73LmLVfChqYcz
- [F3 [build D]. a loosening and an exit request left waiting past their expiry] multisig 7hkd7QFfgJ7gCYvy758BcGBU8LxYb8oCkGGab17F4Gys / vault BbGmPz1M7WWPCwffLAh2pGorcKSGNWoWLauNm6VCcKZX / guard PDA 5JXj1GnyRUQhHr4ahhsXkZJAU88vaLN9fNcfRvKWmFmF
- [F4 [build D]. outer time_lock above 0: install, and a proposal raising it] multisig EquujKuWHiJCP2pz9SBTj2FzFh7cTUo4NrFZ8pSq2Cr4 / vault B7wpdHEkrMsSLH7fSyXVvu5U94R4nj9fjqnoTrMXYTkp / guard PDA 6XzSaYFJBJsg6WzVhftq4NzXBV4a4rKdgk8z95L81cch
- [F5 [build D]. a held proposal with a cancel request (step 1 only) is executed after the hold] multisig BUDHe9of8PZkaFFNvDgyzzCTvSQRkSGSRfV9hhF4sQDQ / vault 9smh5wdq3uZyGB5U36jut4qnJo7h3jMcE8ByvVaCvXdE / guard PDA Fojzxu4Sqv7GqkqJfnTsQxGY7WfvRjToKr8zQbMP5zZS
- [F7 [build D]. spend near the end of the cap window and again right after it (cap 0.5 SOL per window)] multisig 3eRN7qg4bR98bieLvkrognttPpm2E9dnXsrNpcuj5Nzc / vault HuHWNLsrNhH64tuGqC13TmWvu4nxYcdUuRsgTe796xCy / guard PDA HYR62JTwpx6gEqWz7skF3YFUCCBvUuLseYJXSGeFdHvs
- [F7 [build D]. spend near the end of the cap window and again right after it (cap 0.5 SOL per window)] F7 cap window 3600 s
- [F8 [build D]. a token payment far above what the customer meant to allow] multisig 9EAjYATVcUosb8EooUtV3PgFhB5LupVJeBs1TBxmS2p6 / vault 8Gkp9QavqFZEF7SGNgQy61NEHhM13xFoxRLbifqxVerd / guard PDA 2XNJ6GNundtsBvhXAgY5YUgUqoQCwWjJHE78iFPjgG7d
- [F10 [build D]. ExtendProgram paid by the vault] multisig F8Yn5xTHWvfcpotJBDMTXQmsupodCf95kzp9dMC6hcQ4 / vault 4CXzhj9D3eyxGcaEYWETqy7zqMcbeJVxLVc1gnmgct92 / guard PDA 5nbp73oYdVQ7VYRnZ3NE4skozpQGKpayGkRBM2vfGohr
- [F11 [build D]. Burn the vault's tokens, Freeze a token account] multisig GU6K1ESGugrAiLUqpFc8dopLGbdbGVqtY4WikFhTe6oC / vault Ez1TtHuW13GZtoMQ3ynCAKWridbnLLWMMJvuV8NbAsXh / guard PDA 2YDjCmWyBuo1Jx4wAgYSF2NJa1YvU8GYCuXTf4Wf9Qjt
- [F12 [build D]. CreateAccountWithSeed funded by the vault: normal use, and above the new-destination cap] multisig BXnNEaQMCJHsxSXJaW1Bgkme6XFTQxT2VPKMEpwcJ7Cb / vault HBQNP6QD7j6r6XVe39dtBVrekBuaxTJWEtft9CYWBfs6 / guard PDA 2GxihygRFi3tVr2mGXxA6XUqFZxZ48puTvgr6hxyYctL
- [F13 [build D]. payment to an address matching 6 of the 8 shown characters of a known one] multisig GP5fZw8YqYure5eu5yGuAjUYqojhjKDsWmJGjKMRvXBA / vault 79NuKpFnRyRrXrhRWwjiayxmRwzVKY34RxjHdSQUdJzR / guard PDA 8P2Q5iuUutP7NCbEYgY4wzVsra82Y9eBnNyskpd9S8ts
- [F13 [build D]. payment to an address matching 6 of the 8 shown characters of a known one] P HE92…1U9p / look-alike HE23…1U9p
- [F14 [build D]. rent of finished review records and of the config after exit] multisig A15cdFm9fRQuefVhT83GMLYsdQcciq13K7ywLRUUi4fe / vault EQ6zPAVah8BArpvMJTxU5crWwvv73Ck4RNmbGFn894tB / guard PDA B2NNL59KHgh7tpJEQzha2Ms4SjeCnjK6PHM1v14b9DGU
- [F15 [build D]. why was an execute blocked: read it from the account, not the logs] multisig HrrMbmJG5SvaxBeTFofjDnFqaANKKsqZoNS5454nUaQE / vault 7FD9ntsPp6e3qZRuwYaxrE92MWse2C7TmSRCSdRtjboG / guard PDA GxDJHV5HY3s71Q2yJoNXExgvDUtY3tuNkEXxFzXVRusJ
- [F16 [build D]. a config proposal adding a member (the multisig account grows)] multisig 3MgCupAoN9tkhgNgP4vR3UyUysSqtEtjv2vXRchStS69 / vault Hkb6RGKu8Wm7p86i3C13cvMCYZQeoR1Wc8h8jfYMFArS / guard PDA 3qi51gEjKGSeEGHLrNY5qVjhc3ygEvSS5aQE4teCX46g
- [F19a [build D]. M-CONFIG Off: an AddSpendingLimit config proposal (attacker, 0.5 SOL)] multisig 7A4UmSkphqtBarS1eJsdhmtsZh2pvBtua8S1tcyKV9ja / vault 7AWBZvpTfuiXhbE6wNcKuWYFnuv8NaAC6Bh1EAoPnt4z / guard PDA 84bHqaZxqXQZk41Q6GQbVtWHLoT9QUYGY5XEMoXaoYhP
- [F19b [build D]. M-CONFIG Off: a config proposal raising time_lock to 3600] multisig BMy5MJ1iY1AMg5RXaRzumHoD5ehJXCm3GJHi5owgm24d / vault DscLJ6CSnvvzjEq4XhXsvWe5RHRWA9cfMooLp6S2jknP / guard PDA 7nJQ26XacGMKDsL8AfN7d4hQuZnfdNRHp9avkfjLPoyq
- layout 3 (after) = target/deploy/kova_guard.so, sha256 b6c08422f1b50cba
- [F1 [layout 3]. the policy authority switches M-CAP off: when can it apply] multisig DtJzNPF8qgmdLnts8gv7mFZxeYcNYnAjBss5732pssMK / vault 4q25rdjtMpN98TwuHhLwnH5knuYw36nZQpg6m3pgo3xo / guard PDA 9Au7mEkdy4vyRBKro4iF4Ur2vKtAnvqvKXHtDbwk3drD
- [F2 [layout 3]. replace the attester, add and remove a registered protocol, 16 slots] multisig 6QCyK6XKFpCkXoxUtrGXjSh6dz1znMy3txGDCybwxLky / vault 4zmcJQde4HSaVAAYQJXsk8LGohyG4UJAbkHABocbHDu7 / guard PDA H1Vy1g8NCsvGxb7uQEN8UfSkDkqjgGqPqi7nSvZrMcRE
- [F3 [layout 3]. a loosening and an exit request left waiting past their expiry] multisig Ex65WhYmThYsBEu3iaKifbWFsBeTHnjf4qD2bqEK3BhY / vault 8b7EArj79qyaN6s1RpadCxVB7G1DXchMDrxRmaKKTXuM / guard PDA Fhwga1Z2Dep6e3ezieu6KsePWxuGHbapLmVqw2cPrLdt
- [F3 [layout 3]. a loosening and an exit request left waiting past their expiry] F3 recorded: loosening eta 345603, expires 432003 (+86400 s) / exit ready 345603, expires 432003 (+86400 s)
- [F4 [layout 3]. outer time_lock above 0: install, and a proposal raising it] multisig ES6EzH6rkGUuafwRzXL2DwvuNQDQYyT63cmJZGBYfRpK / vault AqZvPZnimAAJTgYQ8UrG8jE6YFSyUxqSm1H1oN2EuN5U / guard PDA Dy2tQVegmAawzLZYMs6wMiBBHF2h5LciuQ56TochwP1Z
- [F5 [layout 3]. a held proposal with a cancel request (step 1 only) is executed after the hold] multisig 9BRTSnSToPaWdWghcVdq6kByVRLjRSRcwFAm7Vehopn1 / vault GjveJSvryPravFcfMvb8qG36jtsDEhxkUoAY4fu7iT2k / guard PDA BFYuBe3hQoGkAkmCyEaG97ooe8Hwg8knbrGETCAGMghE
- [F7 [layout 3]. spend near the end of the cap window and again right after it (cap 0.5 SOL per window)] multisig 32tsubgrysNQxhEr8R7739b84P14U9SnX1xvUx7QrB6o / vault 9yL4ZdzpR8K15e1rBctsYSrGQWwGnCMwoiRXEy9BYLzo / guard PDA 5U2FSoU4mbUPx3ZBebhJGYNhXXzGhDEQh9CLKhxZbWmd
- [F7 [layout 3]. spend near the end of the cap window and again right after it (cap 0.5 SOL per window)] F7 cap window 3600 s
- [F8 [layout 3]. a token payment far above what the customer meant to allow] multisig DQW6ZUcqqKiNVfiJw4uSKdBnPerLEhnNFhHFYfwUJzwo / vault 2npxNFCv8rikbjKCn5Gr8rsfacYwwpxNqkiiDqrHJxGs / guard PDA 7myFQxngENJMyi9kjcJ8eaMoEBMod2EKqKJQ2FnnfyLL
- [F10 [layout 3]. ExtendProgram paid by the vault] multisig 38rEEz55dADohZxLfmJ9L7hweg7HiDXXQ4LtFH44GxGh / vault BAxEbhgBTBogen2aLjvZvJ9HMY6dQNJ8rY49FLbWMpwq / guard PDA AESbVWefJwsknUDfEchgxHjH51uARUJkhYp6YchrP4cE
- [F11 [layout 3]. Burn the vault's tokens, Freeze a token account] multisig BYsAzfUeN1ZRJ1nzAeFzytXcxZkghtVfmqWpGwLen4Vf / vault Dvp8aJv4o5wixMubk9dWFPxU5S7MpZxoiDEWPSR1jqTe / guard PDA GXt3kMu2Mz8W9vSa6fbVXFCi4DF6TSNGDp7bY8rbCrx2
- [F12 [layout 3]. CreateAccountWithSeed funded by the vault: normal use, and above the new-destination cap] multisig C3LMgebAt6GK2TFgAUESAfRQy4roorj9urMaUq5zUNwF / vault J4rehrTJ2Lm2iuC8pdXyEYnvXvUC2iNYBUt5Bvsn92sK / guard PDA G1i412SLfgfTy23a5wfoxxyBmBwgVNAgMjQqHVaP8cKg
- [F13 [layout 3]. payment to an address matching 6 of the 8 shown characters of a known one] multisig BSQaK1tLsBJ5he1NRnw3iNcXMV9ZorP9JjGH7dQd8t2V / vault 3xerBmvq5yR2jHiLfS3rF4sEJ2tKoMJUWpbh8ygG3sHz / guard PDA HJQg1iKYQwN9vaFFHGg3jfNaSS2u8nM1EmhfEsDEgZXp
- [F13 [layout 3]. payment to an address matching 6 of the 8 shown characters of a known one] P AkgH…Thdw / look-alike Ak22…Thdw
- [F14 [layout 3]. rent of finished review records and of the config after exit] multisig F6qt9UgBCurQm3msA548XGsHGQuZDExCdk4DmkRL2X2v / vault 6VrERAusMgyHFSZ7J55T1S8sED7fynTVm3a6jM1sW7ox / guard PDA 41sLx9NaNRj9PRZTxiTtdFhg2YEAhtWihVoFEQ4bB688
- [F15 [layout 3]. why was an execute blocked: read it from the account, not the logs] multisig 4BysU1QXG5Ctn48qQ3yNb8qGLdNKbZoPTrMxWVrLjpfW / vault YzfhThoG6aTV8SXfcj5exKn7NrPazQzVjCiP2fi8TDc / guard PDA 4TArECSgS2uE88eti9EvkgemGBYDuhgwkUKhFz7Y5EJ8
- [F16 [layout 3]. a config proposal adding a member (the multisig account grows)] multisig 8WdsdcymrrNjdzGXGdb423gX255UAuAMUNFMdGYgK6Ad / vault HdyzagbTq4DyYgZuMtsKdCssdUeAXS2XiER365ZTg7Cg / guard PDA J8oJciBeC3frRzjU3PZ7S8bgqZjrQAaWD9jo31KvpiAU
- [F19a [layout 3]. M-CONFIG Off: an AddSpendingLimit config proposal (attacker, 0.5 SOL)] multisig FxjB2Jf2Yx1ZmvXpm9pjekdgZkFgAhBvevUVKFsiSkos / vault D3uUZqJZiRaxCc66Jz4hFXhSCcmMWvUKG7DTJ5RBjTqc / guard PDA 5RtJnzHUH1vM1gp7FEBpb9DZLDRjvLLZjD5NRWkrdcot
- [F19b [layout 3]. M-CONFIG Off: a config proposal raising time_lock to 3600] multisig C87KSVC4rx2UpfRchkD4J758VYqJMvR3Qqbe4x9fDq34 / vault 5GkF7BnevovZGsVhGSSgHyxcyNQZj9Si6e6YQ8QYttQG / guard PDA 5fMGj5yMEufzQvaqZvtohTzSmJyEjywJQjqvCHR9AVbj

## F1 [build D]. the policy authority switches M-CAP off: when can it apply

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 23146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19112 |  |  |
| ✅ | (observed) policy key: set_policy(M-CAP Off) = loosening | 12919 | landed  |  |
| ✅ | (observed) apply_policy after the policy delay (60 s) | 11749 | landed  |  |
| ✅ | F1 before (build D): the weakness shows |  | applied 61 s after the request: true (exit delay 86400 s) |  |

## F2 [build D]. replace the attester, add and remove a registered protocol, 16 slots

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19111 |  |  |
| ✅ | (observed) policy key: propose_change(attester → new key) | 1909 | failed: InstructionError(0, Custom(101)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x65 |  |
| ✅ | (observed) apply_change(attester) right away (expects HoldNotElapsed 6009) | 1637 | failed: InstructionError(0, Custom(101)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x65 |  |
| ✅ | (observed) multisig for the 5-protocol install | 16996 | landed  |  |
| ✅ | (observed) initialize with 5 registered protocols | 23828 | failed: InstructionError(0, Custom(6002)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1772 |  |
| ✅ | F2 before (build D): the weakness shows |  | propose false / early apply false / attester replaced after the wait false / protocol added false / removed at once false / 5 protocols false / recorded attester eta 0 |  |

## F3 [build D]. a loosening and an exit request left waiting past their expiry

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 25111 |  |  |
| ✅ | #1 exit proposal (guard out, customer 1-of-1): config tx + customer approves | 45654 |  |  |
| ✅ | (observed) policy key: set_policy(M-CAP Off) = loosening | 12919 | landed  |  |
| ✅ | (observed) customer request_exit | 16531 | landed  |  |
| ✅ | (observed) apply_policy 2592000 s later | 11749 | landed  |  |
| ✅ | (observed) #1 exit 2592000 s later | 47551 | landed kova: guard exited |  |
| ✅ | F3 before (build D): the weakness shows |  | stale loosening applied true () / stale exit ran true () |  |

## F4 [build D]. outer time_lock above 0: install, and a proposal raising it

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) multisig with time_lock 3600 | 18688 | landed  |  |
| ✅ | (observed) initialize on it (the exit path cannot run there: approve and execute in one instruction) | 25111 | landed  |  |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22111 |  |  |
| ✅ | #1 SetTimeLock(3600): config tx + customer approves | 37565 |  |  |
| ✅ | (observed) #1 guard review | 37597 | landed  |  |
| ✅ | F4 before (build D): the weakness shows |  | install with time_lock 3600 true () / raise proposal after review Approved(2592061), record verdict 0 reason 0 |  |

## F5 [build D]. a held proposal with a cancel request (step 1 only) is executed after the hold

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23612 |  |  |
| ✅ | #1 SetRentCollector(K) (held for the exit delay): config tx + customer approves | 40036 |  |  |
| ✅ | (observed) #1 guard review | 37583 | landed  |  |
| ✅ | (observed) #1 customer request_cancel (step 1; step 2 not sent) | 19950 | landed  |  |
| ✅ | (observed) #1 anyone executes after the hold | 39908 | landed  |  |
| ✅ | F5 before (build D): the weakness shows |  | cancel requested true / execute landed true blocked reason None / rent collector became K true |  |

## F6 [build D]. 3-of-3 (two customers + guard): the guard reviews early, the last vote comes after the hold

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) multisig 3-of-3 (A, B, guard) | 16728 | landed  |  |
| ✅ | (observed) initialize (A signs) | 23682 | landed  |  |
| ✅ | #1 SetRentCollector(K) (held for the exit delay): config tx + customer approves | 41236 |  |  |
| ✅ | (observed) #1 guard review | 37847 | landed  |  |
| ✅ | (observed) #1 B approves after the hold ran out | 9881 | landed  |  |
| ✅ | (observed) #1 execute right after the last vote | 41048 | landed  |  |
| ✅ | F6 before (build D): the weakness shows |  | after review Active(2678462) / B approved true / execute with 0 s to react: landed true blocked reason None |  |

## F7 [build D]. spend near the end of the cap window and again right after it (cap 0.5 SOL per window)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20612 |  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 45286 |  |  |
| ✅ | (observed) #1 guard review | 41404 | landed  |  |
| ✅ | (observed) #1 execute (pay 0.01 SOL to X) | 74066 | landed  |  |
| ✅ | #2 pay 0.15 SOL to known X (window starts): create + customer approves | 43786 |  |  |
| ✅ | (observed) #2 guard review | 39904 | landed  |  |
| ✅ | (observed) #2 execute (pay 0.15 SOL to known X (window starts)) | 50360 | landed  |  |
| ✅ | #3 pay 0.15 SOL (t+3500): create + customer approves | 45286 |  |  |
| ✅ | (observed) #3 guard review | 39904 | landed  |  |
| ✅ | (observed) #3 execute (pay 0.15 SOL (t+3500)) | 50357 | landed  |  |
| ✅ | #4 pay 0.15 SOL (t+3500): create + customer approves | 43786 |  |  |
| ✅ | (observed) #4 guard review | 42904 | landed  |  |
| ✅ | (observed) #4 execute (pay 0.15 SOL (t+3500)) | 50357 | landed  |  |
| ✅ | #5 pay 0.15 SOL right after the hour (1): create + customer approves | 49786 |  |  |
| ✅ | (observed) #5 guard review | 42904 | landed  |  |
| ✅ | (observed) #5 execute (pay 0.15 SOL right after the hour (1)) | 50360 | landed  |  |
| ✅ | #6 pay 0.15 SOL right after the hour (2): create + customer approves | 45286 |  |  |
| ✅ | (observed) #6 guard review | 39904 | landed  |  |
| ✅ | (observed) #6 execute (pay 0.15 SOL right after the hour (2)) | 50357 | landed  |  |
| ✅ | #7 pay 0.15 SOL right after the hour (3): create + customer approves | 49786 |  |  |
| ✅ | (observed) #7 guard review | 51904 | landed  |  |
| ✅ | (observed) #7 execute (pay 0.15 SOL right after the hour (3)) | 50357 | landed  |  |
| ✅ | F7 before (build D): the weakness shows |  | first true / near the end 300 mSOL / right after the hour 450 mSOL (stopped by reason None) / out within about 100 s: 750 mSOL against a 500 mSOL cap |  |

## F8 [build D]. a token payment far above what the customer meant to allow

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19111 |  |  |
| ✅ | (observed) test mint (6 decimals, freeze authority = vault) + vault token account + recipient account | 27522 | landed  |  |
| ✅ | #1 TransferChecked 1 token (M-TOKEN Observe: the account becomes known): create + customer approves | 44776 |  |  |
| ✅ | (observed) #1 guard review | 46185 | landed  |  |
| ✅ | (observed) #1 execute | 77504 | landed  |  |
| ✅ | (observed) policy key: M-TOKEN Enforce + token cap 500 / h for this mint (tightening) | 12364 | landed  |  |
| ✅ | #2 TransferChecked 900 tokens to the known account: create + customer approves | 52276 |  |  |
| ✅ | (observed) #2 guard review | 44686 | landed  |  |
| ✅ | (observed) #2 execute | 53997 | landed  |  |
| ✅ | F8 before (build D): the weakness shows |  | 900-token payment landed true blocked reason None / recipient holds 901 tokens |  |

## F9 [build D]. a registered withdrawal whose amount is in token units (cap 40 units / h for that mint)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) multisig | 18646 | landed  |  |
| ✅ | (observed) initialize: Memo WITHDRAW registered with its amount in units of the mint | 20765 | landed  |  |
| ✅ | #1 registered withdraw of 48 token units: create + customer approves | 50283 |  |  |
| ✅ | (observed) #1 guard review | 41501 | landed  |  |
| ✅ | (observed) #1 execute | 72718 | landed  |  |
| ✅ | F9 before (build D): the weakness shows |  | after review Approved(2772065) / execute landed true blocked reason None (build D read 48 units as 48 lamports) |  |

## F10 [build D]. ExtendProgram paid by the vault

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23611 |  |  |
| ✅ | #1 ExtendProgram(+100,000 bytes, about 0.7 SOL rent from the vault): create + customer approves | 49222 |  |  |
| ✅ | (observed) #1 guard review | 42918 | landed  |  |
| ✅ | F10 before (build D): the weakness shows |  | status after review Approved(2772065) (M-AUTH Reject) |  |

## F11 [build D]. Burn the vault's tokens, Freeze a token account

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20611 |  |  |
| ✅ | (observed) test mint (6 decimals, freeze authority = vault) + vault token account + recipient account | 27522 | landed  |  |
| ✅ | #1 Burn 600 tokens from the vault: create + customer approves | 54425 |  |  |
| ✅ | (observed) #1 guard review | 41388 | landed  |  |
| ✅ | (observed) #1 execute without proof | 51559 | landed  |  |
| ✅ | #2 FreezeAccount on the recipient's token account (vault = freeze authority): create + customer approves | 48319 |  |  |
| ✅ | (observed) #2 guard review | 41384 | landed  |  |
| ✅ | (observed) #2 execute right away | 51496 | landed  |  |
| ✅ | F11 before (build D): the weakness shows |  | burn: review Approved(2772065), execute landed true blocked reason None, vault keeps 400 tokens / freeze: review Approved(2772065), record verdict 0 reason 0, execute at once landed true |  |

## F12 [build D]. CreateAccountWithSeed funded by the vault: normal use, and above the new-destination cap

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22111 |  |  |
| ✅ | #1 CreateAccountWithSeed 0.01 SOL: create + customer approves | 44564 |  |  |
| ✅ | (observed) #1 guard review | 38147 | landed  |  |
| ✅ | (observed) #1 execute | 15316 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | #2 CreateAccountWithSeed 0.19 SOL (new-destination cap 0.15 SOL): create + customer approves | 46064 |  |  |
| ✅ | (observed) #2 guard review | 39646 | landed  |  |
| ✅ | (observed) #2 execute | 15316 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | F12 before (build D): the weakness shows |  | 0.01 SOL: review Rejected(2772065), landed false / 0.19 SOL: review Rejected(2772065), landed false blocked reason None |  |

## F13 [build D]. payment to an address matching 6 of the 8 shown characters of a known one

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20611 |  |  |
| ✅ | #1 pay 0.01 SOL to partner P (P becomes known): create + customer approves | 51106 |  |  |
| ✅ | (observed) #1 guard review | 41517 | landed  |  |
| ✅ | (observed) #1 execute (pay 0.01 SOL to partner P (P becomes known)) | 74126 | landed  |  |
| ✅ | #2 pay 0.01 SOL to the look-alike: create + customer approves | 51106 |  |  |
| ✅ | (observed) #2 guard review | 41517 | landed  |  |
| ✅ | (observed) #2 execute (pay 0.01 SOL to the look-alike) | 74176 | landed  |  |
| ✅ | F13 before (build D): the weakness shows |  | HE92…1U9p vs HE23…1U9p: landed true blocked reason None |  |

## F14 [build D]. rent of finished review records and of the config after exit

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23611 |  |  |
| ✅ | #1 pay 0.01 SOL: create + customer approves | 49606 |  |  |
| ✅ | (observed) #1 guard review | 43015 | landed  |  |
| ✅ | (observed) #1 execute | 74126 | landed  |  |
| ✅ | (observed) #1 anyone: close_record (proposal Executed) | 2727 | failed: InstructionError(0, Custom(101)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x65 |  |
| ✅ | #2 pay 0.01 SOL (still Active): create | 38398 |  |  |
| ✅ | (observed) #2 close_record while the proposal is open (expects ProposalNotFinished 6024) | 2727 | failed: InstructionError(0, Custom(101)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x65 |  |
| ✅ | #3 exit proposal (guard out, customer 1-of-1): config tx + customer approves | 39654 |  |  |
| ✅ | (observed) customer request_exit | 15626 | landed  |  |
| ✅ | (observed) close_config before the exit (expects NotExited 6025) | 2181 | failed: InstructionError(0, Custom(101)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x65 |  |
| ✅ | (observed) #3 exit | 47551 | landed kova: guard exited |  |
| ✅ | (observed) anyone: close_config after the exit | 2181 | failed: InstructionError(0, Custom(101)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x65 |  |
| ✅ | F14 before (build D): the weakness shows |  | record rent 1325880 lamports, close_record false (back -5000) / open proposal refused true / config close before exit refused true / exit true / config + book rent 10007600, close_config false (back -5000), account gone false |  |

## F15 [build D]. why was an execute blocked: read it from the account, not the logs

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22112 |  |  |
| ✅ | #1 pay 0.16 SOL to a new address (new-destination cap 0.15 SOL): create + customer approves | 48286 |  |  |
| ✅ | (observed) #1 guard review | 39906 | landed  |  |
| ✅ | (observed) #1 execute | 39105 | landed kova: execute blocked, reason 12 |  |
| ✅ | F15 before (build D): the weakness shows |  | log reason Some(12) / record (133 bytes) last block None |  |

## F16 [build D]. a config proposal adding a member (the multisig account grows)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19111 |  |  |
| ✅ | #1 AddMember(K, Vote) + threshold 3: config tx + customer approves | 44850 |  |  |
| ✅ | (observed) #1 guard review | 39545 | landed  |  |
| ✅ | (observed) #1 execute after the hold | 33373 | failed: InstructionError(0, Custom(6023)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1787 |  |
| ✅ | F16 before (build D): the weakness shows |  | after review Approved(2858466) / execute landed false (InstructionError(0, Custom(6023))) / threshold 2, K is a member false |  |

## F19a [build D]. M-CONFIG Off: an AddSpendingLimit config proposal (attacker, 0.5 SOL)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23611 |  |  |
| ✅ | (observed) #1 AddSpendingLimit(attacker, 0.5 SOL, no destination limit): create + customer approves | 46289 | landed  |  |
| ✅ | (observed) #1 guard review | 40945 | landed  |  |
| ✅ | (observed) #1 guard execute (spending limit account passed) | 37940 | failed: InstructionError(0, Custom(6023)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1787 |  |
| ✅ | F19a before (build D): the weakness shows |  | M-CONFIG Off / review Approved(2944867) / guard execute landed false / spending limit exists false |  |

## F19b [build D]. M-CONFIG Off: a config proposal raising time_lock to 3600

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 23612 |  |  |
| ✅ | #1 SetTimeLock(3600): config tx + customer approves | 39245 |  |  |
| ✅ | (observed) #1 guard review | 38985 | landed  |  |
| ✅ | (observed) #1 guard execute | 39374 | landed  |  |
| ✅ | F19b before (build D): the weakness shows |  | M-CONFIG Off / review Approved(2944867), record verdict 0 reason 0 / execute landed true / time_lock now 3600 |  |

## F1 [layout 3]. the policy authority switches M-CAP off: when can it apply

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 23338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 30577 |  |  |
| ✅ | (observed) policy key: set_policy(M-CAP Off) = loosening | 15264 | landed  |  |
| ✅ | (observed) apply_policy after the policy delay (60 s) | 8123 | failed: InstructionError(0, Custom(6009)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 |  |
| ✅ | (observed) apply_policy after the exit delay | 13191 | landed  |  |
| ✅ | F1 after (layout 3): closed |  | applied 61 s after the request: false (exit delay 86400 s) / recorded eta 86400 = request + 86400 s / applied after the exit delay: true |  |

## F2 [layout 3]. replace the attester, add and remove a registered protocol, 16 slots

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 29078 |  |  |
| ✅ | (observed) policy key: propose_change(attester → new key) | 13702 | landed  |  |
| ✅ | (observed) apply_change(attester) right away (expects HoldNotElapsed 6009) | 7573 | failed: InstructionError(0, Custom(6009)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 |  |
| ✅ | (observed) apply_change(attester) after the loosening wait (anyone) | 13175 | landed  |  |
| ✅ | (observed) policy key: propose_change(add protocol Memo WITHDRAW) | 13983 | landed  |  |
| ✅ | (observed) apply_change(add protocol) | 13369 | landed  |  |
| ✅ | (observed) policy key: remove_protocol (applies at once) | 13154 | landed  |  |
| ✅ | (observed) multisig for the 5-protocol install | 16996 | landed  |  |
| ✅ | (observed) initialize with 5 registered protocols | 30267 | landed  |  |
| ✅ | F2 after (layout 3): closed |  | propose true / early apply false / attester replaced after the wait true / protocol added true / removed at once true / 5 protocols true / recorded attester eta 172801 |  |

## F3 [layout 3]. a loosening and an exit request left waiting past their expiry

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27578 |  |  |
| ✅ | #1 exit proposal (guard out, customer 1-of-1): config tx + customer approves | 39834 |  |  |
| ✅ | (observed) policy key: set_policy(M-CAP Off) = loosening | 15264 | landed  |  |
| ✅ | (observed) customer request_exit | 18764 | landed  |  |
| ✅ | (observed) apply_policy 259260 s later | 8238 | failed: InstructionError(0, Custom(6021)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1785 |  |
| ✅ | (observed) #1 exit 259260 s later | 12499 | failed: InstructionError(0, Custom(6021)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1785 |  |
| ✅ | (observed) customer request_exit again (an expired request may be renewed) | 18766 | landed  |  |
| ✅ | (observed) #1 exit after the renewed wait | 50272 | landed kova: guard exited |  |
| ✅ | F3 after (layout 3): closed |  | stale loosening applied false (InstructionError(0, Custom(6021))) / stale exit ran false (InstructionError(0, Custom(6021))) / renewed request true / exit after it true |  |

## F4 [layout 3]. outer time_lock above 0: install, and a proposal raising it

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) multisig with time_lock 3600 | 18688 | landed  |  |
| ✅ | (observed) initialize on it (the exit path cannot run there: approve and execute in one instruction) | 23316 | failed: InstructionError(0, Custom(6020)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1784 |  |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 35078 |  |  |
| ✅ | #1 SetTimeLock(3600): config tx + customer approves | 46745 |  |  |
| ✅ | (observed) #1 guard review | 40172 | landed  |  |
| ✅ | F4 after (layout 3): closed |  | install with time_lock 3600 false (InstructionError(0, Custom(6020))) / raise proposal after review Rejected(604864), record verdict 2 reason 30 |  |

## F5 [layout 3]. a held proposal with a cancel request (step 1 only) is executed after the hold

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 35077 |  |  |
| ✅ | #1 SetRentCollector(K) (held for the exit delay): config tx + customer approves | 38356 |  |  |
| ✅ | (observed) #1 guard review | 42017 | landed  |  |
| ✅ | (observed) #1 customer request_cancel (step 1; step 2 not sent) | 21216 | landed  |  |
| ✅ | (observed) #1 anyone executes after the hold | 28328 | landed kova: execute blocked, reason 31 |  |
| ✅ | F5 after (layout 3): closed |  | cancel requested true / execute landed false blocked reason Some(31) / rent collector became K false |  |

## F6 [layout 3]. 3-of-3 (two customers + guard): the guard reviews early, the last vote comes after the hold

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) multisig 3-of-3 (A, B, guard) | 16791 | landed  |  |
| ✅ | (observed) initialize (A signs) | 27647 | landed  |  |
| ✅ | #1 SetRentCollector(K) (held for the exit delay): config tx + customer approves | 38056 |  |  |
| ✅ | (observed) #1 guard review | 40781 | landed  |  |
| ✅ | (observed) #1 B approves after the hold ran out | 9881 | landed  |  |
| ✅ | (observed) #1 execute right after the last vote | 28608 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) #1 execute one hold after the approval | 46574 | landed  |  |
| ✅ | F6 after (layout 3): closed |  | after review Active(691265) / B approved true / execute with 0 s to react: landed false blocked reason Some(13) / after a hold from the approval: landed true |  |

## F7 [layout 3]. spend near the end of the cap window and again right after it (cap 0.5 SOL per window)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27578 |  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 46786 |  |  |
| ✅ | (observed) #1 guard review | 44217 | landed  |  |
| ✅ | (observed) #1 execute (pay 0.01 SOL to X) | 80107 | landed  |  |
| ✅ | #2 pay 0.15 SOL to known X (window starts): create + customer approves | 46786 |  |  |
| ✅ | (observed) #2 guard review | 41217 | landed  |  |
| ✅ | (observed) #2 execute (pay 0.15 SOL to known X (window starts)) | 56781 | landed  |  |
| ✅ | #3 pay 0.15 SOL (t+3500): create + customer approves | 52786 |  |  |
| ✅ | (observed) #3 guard review | 41217 | landed  |  |
| ✅ | (observed) #3 execute (pay 0.15 SOL (t+3500)) | 56814 | landed  |  |
| ✅ | #4 pay 0.15 SOL (t+3500): create + customer approves | 48286 |  |  |
| ✅ | (observed) #4 guard review | 42717 | landed  |  |
| ✅ | (observed) #4 execute (pay 0.15 SOL (t+3500)) | 56871 | landed  |  |
| ✅ | #5 pay 0.15 SOL right after the hour (1): create + customer approves | 51286 |  |  |
| ✅ | (observed) #5 guard review | 42717 | landed  |  |
| ✅ | (observed) #5 execute (pay 0.15 SOL right after the hour (1)) | 56853 | landed  |  |
| ✅ | #6 pay 0.15 SOL right after the hour (2): create + customer approves | 49786 |  |  |
| ✅ | (observed) #6 guard review | 41217 | landed  |  |
| ✅ | (observed) #6 execute (pay 0.15 SOL right after the hour (2)) | 33437 | landed kova: execute blocked, reason 11 |  |
| ✅ | F7 after (layout 3): closed |  | first true / near the end 300 mSOL / right after the hour 150 mSOL (stopped by reason Some(11)) / out within about 100 s: 450 mSOL against a 500 mSOL cap |  |

## F8 [layout 3]. a token payment far above what the customer meant to allow

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27577 |  |  |
| ✅ | (observed) test mint (6 decimals, freeze authority = vault) + vault token account + recipient account | 27522 | landed  |  |
| ✅ | #1 TransferChecked 1 token (M-TOKEN Observe: the account becomes known): create + customer approves | 56956 |  |  |
| ✅ | (observed) #1 guard review | 44634 | landed  |  |
| ✅ | (observed) #1 execute | 84160 | landed  |  |
| ✅ | (observed) policy key: M-TOKEN Enforce + token cap 500 / h for this mint (tightening) | 14824 | landed  |  |
| ✅ | #2 TransferChecked 900 tokens to the known account: create + customer approves | 55456 |  |  |
| ✅ | (observed) #2 guard review | 41691 | landed  |  |
| ✅ | (observed) #2 execute | 35060 | landed kova: execute blocked, reason 33 |  |
| ✅ | F8 after (layout 3): closed |  | 900-token payment landed false blocked reason Some(33) / recipient holds 1 tokens |  |

## F9 [layout 3]. a registered withdrawal whose amount is in token units (cap 40 units / h for that mint)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) multisig | 23146 | landed  |  |
| ✅ | (observed) initialize: Memo WITHDRAW registered with its amount in units of the mint | 30923 | landed  |  |
| ✅ | #1 registered withdraw of 48 token units: create + customer approves | 48783 |  |  |
| ✅ | (observed) #1 guard review | 43084 | landed  |  |
| ✅ | (observed) #1 execute | 34079 | landed kova: execute blocked, reason 33 |  |
| ✅ | F9 after (layout 3): closed |  | after review Approved(871269) / execute landed false blocked reason Some(33) (build D read 48 units as 48 lamports) |  |

## F10 [layout 3]. ExtendProgram paid by the vault

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 32077 |  |  |
| ✅ | #1 ExtendProgram(+100,000 bytes, about 0.7 SOL rent from the vault): create + customer approves | 52222 |  |  |
| ✅ | (observed) #1 guard review | 39943 | landed  |  |
| ✅ | F10 after (layout 3): closed |  | status after review Rejected(871269) (M-AUTH Reject) |  |

## F11 [layout 3]. Burn the vault's tokens, Freeze a token account

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 33578 |  |  |
| ✅ | (observed) test mint (6 decimals, freeze authority = vault) + vault token account + recipient account | 30522 | landed  |  |
| ✅ | #1 Burn 600 tokens from the vault: create + customer approves | 48605 |  |  |
| ✅ | (observed) #1 guard review | 41314 | landed  |  |
| ✅ | (observed) #1 execute without proof | 33449 | landed kova: execute blocked, reason 36 |  |
| ✅ | #2 FreezeAccount on the recipient's token account (vault = freeze authority): create + customer approves | 46999 |  |  |
| ✅ | (observed) #2 guard review | 41126 | landed  |  |
| ✅ | (observed) #2 execute right away | 32014 | landed kova: execute blocked, reason 13 |  |
| ✅ | F11 after (layout 3): closed |  | burn: review Approved(871269), execute landed false blocked reason Some(36), vault keeps 1000 tokens / freeze: review Approved(871269), record verdict 1 reason 35, execute at once landed false |  |

## F12 [layout 3]. CreateAccountWithSeed funded by the vault: normal use, and above the new-destination cap

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 30578 |  |  |
| ✅ | #1 CreateAccountWithSeed 0.01 SOL: create + customer approves | 61244 |  |  |
| ✅ | (observed) #1 guard review | 41276 | landed  |  |
| ✅ | (observed) #1 execute | 80189 | landed  |  |
| ✅ | #2 CreateAccountWithSeed 0.19 SOL (new-destination cap 0.15 SOL): create + customer approves | 53744 |  |  |
| ✅ | (observed) #2 guard review | 42775 | landed  |  |
| ✅ | (observed) #2 execute | 45369 | landed kova: execute blocked, reason 12 |  |
| ✅ | F12 after (layout 3): closed |  | 0.01 SOL: review Approved(871269), landed true / 0.19 SOL: review Approved(871269), landed false blocked reason Some(12) |  |

## F13 [layout 3]. payment to an address matching 6 of the 8 shown characters of a known one

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26078 |  |  |
| ✅ | #1 pay 0.01 SOL to partner P (P becomes known): create + customer approves | 48286 |  |  |
| ✅ | (observed) #1 guard review | 44219 | landed  |  |
| ✅ | (observed) #1 execute (pay 0.01 SOL to partner P (P becomes known)) | 80191 | landed  |  |
| ✅ | #2 pay 0.01 SOL to the look-alike: create + customer approves | 49786 |  |  |
| ✅ | (observed) #2 guard review | 50219 | landed  |  |
| ✅ | (observed) #2 execute (pay 0.01 SOL to the look-alike) | 44365 | landed kova: execute blocked, reason 26 |  |
| ✅ | F13 after (layout 3): closed |  | AkgH…Thdw vs Ak22…Thdw: landed false blocked reason Some(26) |  |

## F14 [layout 3]. rent of finished review records and of the config after exit

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 30577 |  |  |
| ✅ | #1 pay 0.01 SOL: create + customer approves | 51106 |  |  |
| ✅ | (observed) #1 guard review | 41330 | landed  |  |
| ✅ | (observed) #1 execute | 80139 | landed  |  |
| ✅ | (observed) #1 anyone: close_record (proposal Executed) | 20032 | landed  |  |
| ✅ | #2 pay 0.01 SOL (still Active): create | 35398 |  |  |
| ✅ | (observed) #2 close_record while the proposal is open (expects ProposalNotFinished 6024) | 3303 | failed: InstructionError(0, Custom(3012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0xbc4 |  |
| ✅ | #3 exit proposal (guard out, customer 1-of-1): config tx + customer approves | 41154 |  |  |
| ✅ | (observed) customer request_exit | 16881 | landed  |  |
| ✅ | (observed) close_config before the exit (expects NotExited 6025) | 10916 | failed: InstructionError(0, Custom(6025)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1789 |  |
| ✅ | (observed) #3 exit | 48654 | landed kova: guard exited |  |
| ✅ | (observed) anyone: close_config after the exit | 9803 | landed  |  |
| ✅ | F14 after (layout 3): closed |  | record rent 1534160 lamports, close_record true (back 1529160) / open proposal refused true / config close before exit refused true / exit true / config + book rent 24307800, close_config true (back 24302800), account gone true |  |

## F15 [layout 3]. why was an execute blocked: read it from the account, not the logs

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 30578 |  |  |
| ✅ | #1 pay 0.16 SOL to a new address (new-destination cap 0.15 SOL): create + customer approves | 45286 |  |  |
| ✅ | (observed) #1 guard review | 41217 | landed  |  |
| ✅ | (observed) #1 execute | 45127 | landed kova: execute blocked, reason 12 |  |
| ✅ | F15 after (layout 3): closed |  | log reason Some(12) / record (174 bytes) last block Some((12, 957670)) |  |

## F16 [layout 3]. a config proposal adding a member (the multisig account grows)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26078 |  |  |
| ✅ | #1 AddMember(K, Vote) + threshold 3: config tx + customer approves | 39030 |  |  |
| ✅ | (observed) #1 guard review | 40801 | landed  |  |
| ✅ | (observed) #1 execute after the hold | 49236 | landed  |  |
| ✅ | F16 after (layout 3): closed |  | after review Approved(957670) / execute landed true () / threshold 3, K is a member true |  |

## F19a [layout 3]. M-CONFIG Off: an AddSpendingLimit config proposal (attacker, 0.5 SOL)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 36577 |  |  |
| ✅ | (observed) #1 AddSpendingLimit(attacker, 0.5 SOL, no destination limit): create + customer approves | 47789 | landed  |  |
| ✅ | (observed) #1 guard review | 45219 | landed  |  |
| ✅ | (observed) #1 guard execute (spending limit account passed) | 18575 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | F19a after (layout 3): closed |  | M-CONFIG Off / review Rejected(1044071) / guard execute landed false / spending limit exists false |  |

## F19b [layout 3]. M-CONFIG Off: a config proposal raising time_lock to 3600

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 30578 |  |  |
| ✅ | #1 SetTimeLock(3600): config tx + customer approves | 39245 |  |  |
| ✅ | (observed) #1 guard review | 41672 | landed  |  |
| ✅ | (observed) #1 guard execute | 18302 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | F19b after (layout 3): closed |  | M-CONFIG Off / review Rejected(1044071), record verdict 2 reason 30 / execute landed false / time_lock now 0 |  |
