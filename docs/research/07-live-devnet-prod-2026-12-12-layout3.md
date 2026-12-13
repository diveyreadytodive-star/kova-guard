# KOVA live scenes — devnet phase 1 (둘째 프로그램, 운영 하한)

chain: devnet · steps 56 · pass 50 · fail 6

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ

- [0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard] multisig 4HbSZdQHmyRymZcgzwWsEm7SY1KVvp4i6zaVao6bB747 / vault 2PsqKWFVe2AmkuWFNtdijMoRcJMDiKAyiq8hxtfn19P6 / guard PDA HxmrFVErvjwKdAf6nLvQv765R4qpXuJhaiMTPAJQmEmH
- [4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later] approval for #4 signed now, before the proposal exists
- [9. rolling caps: new-destination cap and total cap (M-CAP)] devnet 생략, 로컬에서만 확인(실제 1시간 대기): 아는 주소 A로 0.19 SOL씩 보내 시간당 총 상한(사유 11)에 닿는 단계. 새 주소 시간창(1시간)이 지나야 A가 아는 주소가 되므로 대기 뒤에 돈다
- [10. loosening the policy waits; Delay mode holds, then releases] devnet: 86405 초 대기를 생략하고 다음 단계로 갔다
- [11. exit, phase 1: request and early attempts] exit proposals: bad #11, good #12
- [11. exit, phase 1: request and early attempts] phase 2 (exit) can run after unix 1797147006

## 0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  | [tx](https://explorer.solana.com/tx/3yQLDvH6Hpa1ExJ52MiMQEo4HW7oorDcyqdX6FscfT8eWDY6HhwWiMGNPiY9CdqJTvq9Q6Nr5XTsMieAabAT8wEc?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26078 |  | [tx](https://explorer.solana.com/tx/2W1NcFkKuPXZLSyiUBU772CAxneQct3Wqvbqcgp3uBNrEyp1kvzRVtuRRevZvkgSK2Nqwh1rELGDq6awKfHYh26H?cluster=devnet) |

## 1. normal payment (0.05 SOL) passes review and execute

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #1 pay 0.05 SOL to A: create + customer approves | 46786 |  | [tx](https://explorer.solana.com/tx/4jrTsvxPecVHDHdteA4WqdYEQJuxkPNuW3KCboFQzvXRUBmPHhkHuPE9EifWW93P8vswjNs3hfM9AQQKaxedFPYU?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 41217 |  | [tx](https://explorer.solana.com/tx/jUQse8QKjHqWRaTHdwJjkWg3oaWX3c8Ky4TsXGSSWyR4pAJYBTxXuSt9Cv4CAcWE7JLiPdjiFXyduzaurPBDgmG?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1797059508) (expected Approved) |  |
| ✅ | #1 guard execute | 80107 |  | [tx](https://explorer.solana.com/tx/3z6zUF3idBLjwmodYSVods5BGpJu8T2K4M976Hra6iWpfcK5YRWHuznFqYEWrXsHXV6eJ2YeKSsR6LPRNtLQ3DR9?cluster=devnet) |
| ✅ | A received 0.05 SOL |  | 0.050 SOL |  |

## 2. Kiln-type: stake withdraw authority change hidden in an approved proposal (M-AUTH)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | real stake account, staker + withdrawer = vault | 7906 |  | [tx](https://explorer.solana.com/tx/5FyNJDzZaUrzUrP46GJjqeGYukzM8Rw5KD46SKsJ5YiVNesEy1mZZXg4wWLnNkJVU5u5WZ8DRu8Y5xRymDHPhcGL?cluster=devnet) |
| ✅ | #2 stake Authorize(withdrawer → attacker): create + customer approves | 60697 |  | [tx](https://explorer.solana.com/tx/5ZnKzsK4ZzBmexbSCn9p4XJXLG4CjRnGMFjRnbBhn2CLNmss5jppYfNZc2EvSK1M1ku1u14xN78GVzBPNiNsPFxk?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 40968 |  | [tx](https://explorer.solana.com/tx/3GmE5qthPR1FLTLuMGgERXqxT29awFybP7N38D4BkR4Hdz59MEYRdNdEdYRVZ5fvqwWgATMLmNfGWeT4t2eVNEUs?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1797059591) (expected Rejected) |  |

## 3. owner phishing: system Assign of the vault to another program (M-OWNER)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #3 system Assign(vault → attacker program): create + customer approves | 50061 |  | [tx](https://explorer.solana.com/tx/5xUEWMGY3WAtPNZ4hZ8uMjuS1uQy1efN2L4wnQoFVEW8hjyQAjAB2ZG7bMk333vwUzZoZVttBhn89GSaEn4THdvx?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 42340 |  | [tx](https://explorer.solana.com/tx/3N9kbkq8x8sxz328GM3Av8mbfw7HrgYAzfXzQXT9rfu3BWc68JTMQKgqUpXreNNJiXZkrMEn2u1bVu8xDYwNVLrE?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1797059605) (expected Rejected) |  |

## 4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | durable nonce account (authority = payer) | 300 |  | [tx](https://explorer.solana.com/tx/5eaSiCNprt28cUsk7aygEZasrNWSJSHbNVUFgwVHRyGGXeYAtWM5eqAh2ipgEdWcgnHRunWLMEMCVcW94r94rC9U?cluster=devnet) |
| ❌ | #4 upgrade authority → attacker (created without approval): create |  | not confirmed within 90 s (expired?)  | [tx](https://explorer.solana.com/tx/5czDzve28SzH66VogPv8oHsPysZEAiGZRRvTV4Vp7erGevdBxEHPd2GXdYYbLpPMrQpfUFBQ3whmoyxFUmKSGFG6?cluster=devnet) |
| ✅ | #4 pre-signed approval submitted later (lands) | 8424 |  | [tx](https://explorer.solana.com/tx/3xp6xopaZSUoQrBhH8M8FVXtG955SzLCxkPHvhAzeVYFDG536SS7di3xsDx7XPpsX33zqXfR2PaV6yR7c5sPcGL4?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 40950 |  | [tx](https://explorer.solana.com/tx/FVNRz1RQqx9vgLXcRQJGPYTwPk5Eimgb49mWDbK9AjQhB2a4xCshR3Qzf3hcLNPn7yk5XPvJ7WdTVFkRA3p2SuV?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1797059955) (expected Rejected) |  |

## 5. config change adding an executor (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 add attacker with Execute: config tx + customer approves | 36858 |  | [tx](https://explorer.solana.com/tx/3NKExT5Nk4TTx38cSPc78bxEHi9hLgAuVK38RUQPzZcrPvMeixyB2XvooswcEcpAg3xpTRhqvd2skexsihsys8zQ?cluster=devnet) |
| ✅ | #5 guard review (anyone can call) | 38953 |  | [tx](https://explorer.solana.com/tx/5C561qTy2pPnGANGgiFgAtuZNi1tJf39u3J13e1T5YWh1Y6QKjTrywKbQjb95Bbr3BEcfFhtcJo8HdtDa2JPoLR4?cluster=devnet) |
| ✅ | #5 proposal status after review |  | Rejected(1797059958) (expected Rejected) |  |

## 6. Binance-type: plain transfer to a new address without attester proof (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.3 SOL to a new address: create + customer approves | 49786 |  | [tx](https://explorer.solana.com/tx/5LEzHT2oAk1NE1acioyVe42NNjQ2nZuw2N4Q1tXd2cg65ddNEosTrd64T7aFiF3LtCDNXo8uf12pX7SAJeESsH7o?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 41217 |  | [tx](https://explorer.solana.com/tx/qJuVwKN9Bk89qBz9NGiULgPk3nUcHmsyjkRSs6psr7oC5W3ziKyYFiEtveMobrAJQqBuNZo1ctxjAZTSCNQwJBV?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Approved(1797059963) (expected Approved) |  |
| ✅ | #6 guard execute, no proof | 44562 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/59LkVunfx7RZxEssww2XiZuxfPJyApYmPztmxczRkVUDDnnjLF9Ki8PDNTAVpuEB2H7hSrDakC5dcQjeR6rsi5vH?cluster=devnet) |
| ✅ | thief got nothing, vault unchanged |  | thief 0.000 SOL / vault 0.450 SOL → 0.450 SOL |  |

## 7. bypass: the customer member calls Squads execute directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 direct vault_transaction_execute by customer | 16021 | {"InstructionError":[0,{"Custom":6004}]} Program SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf failed: custom program error: 0x1774 | [tx](https://explorer.solana.com/tx/3MnPLvGWuLLLGwLUA5aziGxamx1sKckmysDTte5bUmPsMkq4dA5GoNyU3eDi2BnrUvXFHtzgUNxkC7jARn49aUVM?cluster=devnet) |

## 8. large payment with a valid attester proof passes (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.25 SOL to A (known): create + customer approves | 49786 |  | [tx](https://explorer.solana.com/tx/2T6SkNHKoR5uZNMp1mFX7ABnHfrP6VdbP34q7vFNpffYnqtNA6PWqDSQAT1zZiPgbrNTrPgnkYXe5kMSEUSgjNQ?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 45717 |  | [tx](https://explorer.solana.com/tx/3D4aRPVKrQRjG24UkjZhd7w9cC7HF1QFJazm9mKwe4Bbs6CEFjpArLXvZC51g4bEoULGmJf2hkNnaewNAbMqLcWB?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1797060286) (expected Approved) |  |
| ✅ | #7 execute with a proof signed by the wrong key | 48439 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/2SN27o9YqWbQExXVGX6nSKctaFwrbPF6aJVX1Y5EQTUU9UWeN5LWKTQcPk65Re9ZihywCdKUrbW44wwntajhdbhQ?cluster=devnet) |
| ✅ | #7 execute with attester proof | 70780 |  | [tx](https://explorer.solana.com/tx/4SmiPhSmxGRh1P9fBDjHhBRnuojMQgZw2JRXDWmq8DZiC9HbN8myTvBNJceDwy5KfMTCNn1BUzfEHASX3REHEZe6?cluster=devnet) |
| ✅ | A received 0.25 SOL |  | 0.250 SOL |  |

## 9. rolling caps: new-destination cap and total cap (M-CAP)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #8 pay 0.08 SOL to new B: create + customer approves | 48286 |  | [tx](https://explorer.solana.com/tx/2ihft1MdxYmeRHdYye5oLKGZqPKKKQFr3d7T2an9vRTD9xPU8cnhJPHnp3Y7a9qeVyNAPUs48NHWCP3v2L5uGBFS?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 42717 |  | [tx](https://explorer.solana.com/tx/2UD7VEE4EqDdNDzH81BMQ5aSLshxhAVHWKywF796YUXcSAn1AeHPLLwcN8z2ykw5a37VgX2izHPjyZSPe4TCzrYD?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1797060349) (expected Approved) |  |
| ✅ | #8 execute (new-dest total 0.13 ≤ 0.15) | 80061 |  | [tx](https://explorer.solana.com/tx/4pJqZnvrH1mxF4LcQ2yrKnBb9hPo3q8S7LfdvDa5wpxmJinNkrq9iMGorJSmoqGo5RrjDPmzxTDGi5PTGGPMmgLc?cluster=devnet) |
| ✅ | #9 pay 0.05 SOL to new C: create + customer approves | 55786 |  | [tx](https://explorer.solana.com/tx/BjgnrnqTKXaC7E2VHFNjtkbnCdjGCZg3SVJJ4b12xhp8MNuEFi3wzTFYbUjCbzaGTVBgxUCmuvh95MQ4LkZEDrV?cluster=devnet) |
| ✅ | #9 guard review (anyone can call) | 41217 |  | [tx](https://explorer.solana.com/tx/x5SbV9hgC9qrzWSinxxRaqDrjUmERadcKayCsqzQWPpKRUe2Va8HGBWZYtupBR8XhASBWGBespzct2ZzXLnLq8G?cluster=devnet) |
| ✅ | #9 proposal status after review |  | Approved(1797060359) (expected Approved) |  |
| ✅ | #9 execute (new-dest total would be 0.18 > 0.15) | 45557 | kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/3aa21PTnp2KWA7fizKBZo5MmJr4HVHoFf8saVdcoyAYzGqYirL3JxAafKVsoiVShpMaB4eXfTPNMTPBNq37FzJ3a?cluster=devnet) |

## 10. loosening the policy waits; Delay mode holds, then releases

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer set_policy(auth response Reject → Delay) = loosening | 15283 |  | [tx](https://explorer.solana.com/tx/2kWMvGXwtWSzw76JXgrTbW4BEmWLuCjY7J82kgWj1EET5gSQ6oPRhfgqu1koZdPXwzyWQWpuwCsVVcsJHFCV8kSU?cluster=devnet) |
| ✅ | apply_policy right away (expects HoldNotElapsed) | 8123 | {"InstructionError":[0,{"Custom":6009}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/2ybqxvs4TqA6LX7TcRmQ2xvaZexJL27AinebKftbYGzYVmbE5BMQKnX5cpiKxo82uZcLnLFdpLKoocoN13XQpWks?cluster=devnet) |
| ❌ | apply_policy after the delay | 8123 | {"InstructionError":[0,{"Custom":6009}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/26dc31TJWD8cBuM5J1EQFuvYp8hmMgfH7DML2sF1hx9sijovRGpxpsWJVczBUHgiD1tYe9uFfEYUSVphrfGy18vo?cluster=devnet) |
| ✅ | #10 stake Authorize(withdrawer → new key), now in Delay mode: create + customer approves | 51709 |  | [tx](https://explorer.solana.com/tx/4GBg1yGZnTo5tHFYWb4zXeNJfbt7AoaTkW8mZap79WPyVbdMi7wKGgJUrfq9LFNMzJri3xqvVaxm27F7yzbFuHKt?cluster=devnet) |
| ✅ | #10 guard review (anyone can call) | 41356 |  | [tx](https://explorer.solana.com/tx/4xTGAaMSiQ4HzYQc48kZGRNbTisz1hcmwuMwDTc8eifP8ZDZ4wthhfYKbvmhX9zT1jUFnA8jo5tKykVz3ivz6yR8?cluster=devnet) |
| ❌ | #10 proposal status after review |  | Rejected(1797060441) (expected Approved) |  |
| ❌ | #10 execute immediately (expects hold) | 19961 | {"InstructionError":[0,{"Custom":6007}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/5GSFmYpTSLirShRVtEiDQPuAZhLwBjbC1shnRRanR6ciuAYFMnixNNjiHjcwVsJKrs6Est7KJiSeH96UXx2tuU3J?cluster=devnet) |
| ❌ | #10 execute after the hold | 19961 | {"InstructionError":[0,{"Custom":6007}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/5u35xMomQqWqngWjrTDSbZERSf3h13Vk62VyxjFBv5Xm2FgSLJvP66yaUKBaArKyQXM1ftXEnYVMgYiAswYnU8U7?cluster=devnet) |
| ❌ | stake withdrawer changed only after the hold |  | 2PsqKWFVe2AmkuWFNtdijMoRcJMDiKAyiq8hxtfn19P6 |  |

## 11. exit, phase 1: request and early attempts

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 bad exit shape (guard out, nobody can execute): config tx + customer approves | 42740 |  | [tx](https://explorer.solana.com/tx/5A1idR7eg5cm4LYKVCinHTJrSMYvPY9Yy5mJLcXjgppBnJfiwearfT5Nci8vsb8v2DVMuoJgm7pyynQozei3dy18?cluster=devnet) |
| ✅ | #12 exit: guard out, customer back 1-of-1: config tx + customer approves | 41346 |  | [tx](https://explorer.solana.com/tx/4zmi4iu6TBLAfs5hcgMUHk9zUjoAM1rEHL5HuwB71o8FUNXzPeYxydQ564uTJTdkAZKxv6WpGZVSjDn9qM1Dv7KL?cluster=devnet) |
| ✅ | #12 exit before any request (expects ExitNotReady) | 12498 | {"InstructionError":[0,{"Custom":6011}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/5jVVoy5E5gJCrUBjkSGuKZVCu7XpAiK36wJzK8Cyf1JR8b6YmhVKLUsb2iqFU6mmZXJKujbJST7w5aMCtttrf1kc?cluster=devnet) |
| ✅ | customer request_exit (86400 s exit clock starts, event emitted) | 18764 |  | [tx](https://explorer.solana.com/tx/3rotzdWe4gp3TX4Zx6RMnavT1md2iiTFZBBChj3MF4VVNiqGxjFkpntGH9KFxDxDnwSnzxTp7bxnw4oDVXCTWkeM?cluster=devnet) |
| ✅ | #12 exit right after the request (expects ExitNotReady) | 12500 | {"InstructionError":[0,{"Custom":6011}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/21QgAynZS9DepsLnUWGQJurtyUc5bayrgAv6n9bEbGRaXRaVA2HFTmi7sFJtu89MToCh7BCKNBdgYyb146NbcrHF?cluster=devnet) |
