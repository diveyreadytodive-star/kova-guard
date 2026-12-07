# KOVA live scenes — devnet extra cases — 개발 모드(대기 단축)

chain: devnet · steps 58 · pass 58 · fail 0

> 빌드: 세대 C(12-03, 증명 면제까지), 개발 모드(대기 단축) 빌드 sha256 앞 16자 `bd1b82c9faeda2c8`, 74kJ…에 12-03 배포(운영 빌드는 `fa5e9a60875dce7f`). 세대 구분은 `docs/explainer.md` 7.1.

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [14. hidden instruction bundled with a normal payment] multisig Fe5u5ia9EF7ReRyHUxmSZQskNaaLGxKtbNtggqiewKs9 / vault EKmcqcNYB1oktSwwELoSNa896w1bgsHEtxNU2RnnMbbc / guard PDA BiFFpCKgMthHusxhyCyLaW2tkMK9N32a9GBH5PKeqCmg

## 13. install is refused unless the guard is really required

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig: customer also has Execute (could run proposals alone) | 19996 |  | [tx](https://explorer.solana.com/tx/ZKRcCLHN2KR12pDXG7RoGp4CLQVH82EsmvVRsPeFksvoCucCvV1jNR3bYLikn1Svq4Xe4wU13FjVd6uH4sdPDxx?cluster=devnet) |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 14571 | {"InstructionError":[0,{"Custom":6000}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/2xWoHU3fXDgjUJaFAdVBQPWnvjHk8DrgaMStyYkashaE8AEeB38GMxb5yMetWLD3E3idjbC9nMKTgztxYWM3pxRb?cluster=devnet) |
| ✅ | Squads multisig: threshold 1 (customer alone reaches it) | 16996 |  | [tx](https://explorer.solana.com/tx/3DmE99CgH94Bae2LesJRDYMADsAKcdSJYzM2L2yf7jsUjWKSyJ2ryjRTtXbLYhnz7hmSKG6utQwxqdkfc674qVDn?cluster=devnet) |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 17649 | {"InstructionError":[0,{"Custom":6000}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/vbrsfC9xVFmvH9NaJT1UqPnhttGNSwb1xxEFhqtTFAUhCJrtBjZDDt7gCUAbupJztXh736qJkvz9SwYdzV1mm24?cluster=devnet) |

## 14. hidden instruction bundled with a normal payment

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/5WJyNbrj98LQiUuvjZ1RnkQksTp2jFjSc1CVn9gmk2tkEYReXqXX5SCgbMb1SwZkzMoo2k24w7M7Tx1YX76MSd6C?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20709 |  | [tx](https://explorer.solana.com/tx/3ysweADjjnYu2QJ7EdexNS1ufPktud8W4S41jBbuWsZr3rExF1qwTzwgFi8iFbPJNLjHNsd1W3GHPuURHkrgxDc3?cluster=devnet) |
| ✅ | #1 pay 0.01 SOL + stake Authorize in one proposal: create + customer approves | 56098 |  | [tx](https://explorer.solana.com/tx/5PPP3DX6iSF8EeVxMiAZAdgYMmTSvUz6nehGy27AH9VH4g5y4zu5Bt412FDzJMbH4LV8mXxPfzfqXYY8D5CdyRbR?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 38927 |  | [tx](https://explorer.solana.com/tx/2mGz1WbPm2Axoe3eQyvDPKX2KggAY1BuJVwmYbPJH7YQuwiyrhMwJLJ9HrZ931U3BEKtJmFDRQWJWdxz81zbjYyn?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Rejected(1796287964) (expected Rejected) |  |
| ✅ | #1 execute the rejected proposal (expects NotApproved) | 16131 | {"InstructionError":[0,{"Custom":6007}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/4j1EaTQDMrrBDxmchStuwiaFwu3JrtVq9Eo4YcoZiybQvYQZqvGauoJGBHhG4kmRkDaFYfCro9ck9pFAJZH4aeE4?cluster=devnet) |

## 15. fail-closed: calls the guard cannot interpret are rejected

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #2 unknown program (Memo) signed by the vault: create + customer approves | 46747 |  | [tx](https://explorer.solana.com/tx/3gQR7idRrz6MsYug841DM3uRyzMQ8cWaWd5wkQ2jTcK4uc9wKiTnVHp36BXczk2P26h1snbLRcFQMjMCszaq4xT9?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 38050 |  | [tx](https://explorer.solana.com/tx/5zLG78n4VVbNgLAmACrXcydTCQEaduen3xqo1kC3uNmcWnQeum8ghBw7L2vFQjSXf56biVhR4NAMQAePSUjzyTt7?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1796287969) (expected Rejected) |  |
| ✅ | #3 vault calls the KOVA guard itself: create + customer approves | 51397 |  | [tx](https://explorer.solana.com/tx/5VL6ZGBxmigSgCQD1Ne1VeBQqf3uQQ6NndRQWLVP3V1MXc7btYh3L8QPBEx9y7seTP5ECdi2SwdsTW5sNfM2qJCL?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 39642 |  | [tx](https://explorer.solana.com/tx/bqNhkQocFDz2uSDtevfCDqtZLz7B8QeDvQiMnV8g4WFbppEpENQEHUi2iBVR9fM7AETbGmjzdsrQeW8VMz5zvDK?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1796287972) (expected Rejected) |  |
| ✅ | #4 vault calls Squads (votes on a proposal): create + customer approves | 48425 |  | [tx](https://explorer.solana.com/tx/5111zwoPKTJdbJHFihcThNQVFgJ9aAhTiGRVw5tjYbZk6LEXqrXrMNQfuk5sXAgE9ZoaajeALZvthfSmXHtceWU5?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 38146 |  | [tx](https://explorer.solana.com/tx/3SxJD4wfywCf6aNYAMws417W8FfZXrwUNjMHCJEQ6yg9ZmmodtcsuL1RW16LXRZC8tTZ74LmzqC97XgdSZhaXGjc?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1796287975) (expected Rejected) |  |

## 16. config: guard removal outside the exit path, spending limit (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 remove guard + threshold 1 (normal path): config tx + customer approves | 37220 |  | [tx](https://explorer.solana.com/tx/5McFCS4iPSWrfrNFWQKtJanCTHW12dC2fwp4Vx8KHDGL3AtLiyczpoCBT1gKvRc5WidzrA3kCVm4ud6ikv2KdQS6?cluster=devnet) |
| ✅ | #5 review on a guard-removal proposal (expects UseExitPath) | 18066 | {"InstructionError":[0,{"Custom":6013}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177d | [tx](https://explorer.solana.com/tx/61HbW6ZmvgsS2crt7M51CN9BNRJxGRAsusqwZwPsDL7w1157MXAzh6uBtYRKsKjhsJPeXKLz7nyh7K7sFJA7jBHv?cluster=devnet) |
| ✅ | #5 still Active, nothing executable |  | Active(1796287976) |  |
| ✅ | #6 add a 1 SOL spending limit (bypasses votes): config tx + customer approves | 41789 |  | [tx](https://explorer.solana.com/tx/4pFn2dv6iuVzyKo4vEi6DUMPYVwJpjx3QncZLMHur33DMss6JmUeTK2iqGiiD5rwrcgVwSfyMJqa49R5uTKjJWXR?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 39390 |  | [tx](https://explorer.solana.com/tx/EMwskZetiCozaRabHcYfQZ2wWVzcmoBcMeu6YLrpWzoo3YTikbY2a4ccuYKZ1DaoTzePdgzHFeSoVDJ1SWXCkzK?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Rejected(1796287981) (expected Rejected) |  |

## 17. execute without a guard review

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.01 SOL to A: create + customer approves | 48106 |  | [tx](https://explorer.solana.com/tx/KXbjzQL5oiks3BGGKfUioUdSHfqPTtxh1ab5BiXtL8h9WpYVaEuKGneWHSbsavB4ydAg7b32Dv1KBkrvtcicFgN?cluster=devnet) |
| ✅ | #7 execute before review (no review record) | 8370 | {"InstructionError":[0,{"Custom":3012}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0xbc4 | [tx](https://explorer.solana.com/tx/4377JoE3qe6FpvZE8EnM5Uw2BvrE7zMiFhunXBhr2ETHhFsFZCF7vU8novQZnus5KrAbVLoo7Lw9bvPzYCDJcp1b?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 41486 |  | [tx](https://explorer.solana.com/tx/121x5iJSd63ZD5xzwjbsy7pxodgXHT8kJNtyP4vJyujwBL6hxPNLuyeBSJ6Aa1yURbVSK4ZuB9TQDvjTJkYtQ6Xb?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1796287986) (expected Approved) |  |
| ✅ | #7 execute after review | 73891 |  | [tx](https://explorer.solana.com/tx/p1CzDooC14SuBd4yWyRJdRYAVAqz1bitUkH4fybyfyvvqSAAePWSZnNWSUa1R8RV9vDqYgEvhQn3PtnUtKnf79X?cluster=devnet) |

## 18. proof misuse: other proposal, expired, too long-lived (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #8 pay 0.25 SOL to A (proposal X): create + customer approves | 55606 |  | [tx](https://explorer.solana.com/tx/3wKFsK67koWD2gudLrQenktTVxjP9HrGV2EmB5n7MqFfFk27b824HDAF5jTU3t2mKv6NjefZYfnY54wTiA2X4X1P?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 50486 |  | [tx](https://explorer.solana.com/tx/5FaXyaSEV3qLmqCnGmsuyKirJYCcpxumR8A3YzhUg6DxbsPZsx6ry4CHxM9xciuX3FLqjJo1ziFrLNQheCT31cRF?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1796287991) (expected Approved) |  |
| ✅ | #9 pay 0.25 SOL to A (proposal Y): create + customer approves | 49606 |  | [tx](https://explorer.solana.com/tx/2dhEXGZZGys6B4efazLifaRkwB7UizPUyv3zFQ98iesq4N3VjkbvxkQDV5FEPn44WNxrdueCbKe9mDZ8ifip1v5Z?cluster=devnet) |
| ✅ | #9 guard review (anyone can call) | 41486 |  | [tx](https://explorer.solana.com/tx/2bcqPiTXPYQ5MsvUicrqJHFUC4dfX3roZ24YeiukTYhe7UVoKDfWNJNPapASghjcSjQmHLm7rSsqqyCFJEFmZqA1?cluster=devnet) |
| ✅ | #9 proposal status after review |  | Approved(1796287994) (expected Approved) |  |
| ✅ | #9 execute with the proof issued for #8 | 42776 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/K85JfnQ1c59asbgeP8i6XkXHGSv7KHGyzoXxQSDd6pEFoTG1JW95VvWUewTcas6EDynXFQqj5iLuS3dtxfLRwVn?cluster=devnet) |
| ✅ | #9 execute with an expired proof | 39305 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/4zcasSiDZwxCk4J631i3NvGZMr4mHtpJqsotovi2GP3rDhcGGYM9bmo6MY8t468jpVX2tR8TNW7fMbWw3QJZaFob?cluster=devnet) |
| ✅ | #9 execute with a proof valid for 1 h (max 10 min) | 39316 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/4Xv7NAYEJ1qTDRhWkQUWfYfnh237rd7mD8rTYkJXLSGQAdCSogCNGmFeTTW1pEeUBPTLrmL4g6UDsEhAgF8JC7A2?cluster=devnet) |
| ✅ | #9 execute with its own fresh proof | 64415 |  | [tx](https://explorer.solana.com/tx/4KzTVBvcPeqLP9SxAyxKbdZTAPqWFsTRPxBCyv5W22tX7rKXZAHFhykK29zi5HiPLVnjpvmedGas5TsSDRTk58se?cluster=devnet) |

## 19. policy authority: only the customer, never below floors, tightening is instant

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | attacker key calls set_policy (expects has_one violation) | 6979 | {"InstructionError":[0,{"Custom":2001}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 | [tx](https://explorer.solana.com/tx/zYNbPdfJfguQjFr6Y9dV3FGuw5R5D8wFzm4uUmTaoCybCX6Sag1qXfwWq3j55r3PDK8R9erAKNC4cTZgVDpqQs3?cluster=devnet) |
| ✅ | attacker key calls request_exit (not a customer member; expects NotCustomer) | 10564 | {"InstructionError":[0,{"Custom":6014}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e | [tx](https://explorer.solana.com/tx/31NNmykVxeYemRmEsrLvQdPaqhtJiNCcN6NDBLhdyZhVyrBubhhZ67TcT4NnoUSY4i5o1pgGJCSctqjGoV9iUNFY?cluster=devnet) |
| ✅ | customer sets delay 9 s (below the 10 s floor) | 7314 | {"InstructionError":[0,{"Custom":6001}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1771 | [tx](https://explorer.solana.com/tx/2JCbukMYHnjEKkEgKCX4jSLd7J4cRmSGGDBcEtzvrJbbaVwk2eUbNrJBuZUpZmFTGs9WCMn8pqHrYNUHJ6CoGSxs?cluster=devnet) |
| ✅ | customer tightens the cap to 0.05 SOL / h (applies at once) | 12335 |  | [tx](https://explorer.solana.com/tx/DYnGHoajNe1iuqRa9u9RRkhM36umM3UHEsbZH51nPBLNPdcbUTvoQesVzXV84zgi48E7tXrYbW6us4EF4ZBr29G?cluster=devnet) |
| ✅ | #10 pay 0.06 SOL to A: create + customer approves | 49618 |  | [tx](https://explorer.solana.com/tx/DC9dBeeQj9qRPxW8ETrQnufS9atxY3jLG9cKzyYRp2ciURVrAHM8PRXnUNWxWQ8m7PkBMwqd3h8yKszvNSyRgTC?cluster=devnet) |
| ✅ | #10 guard review (anyone can call) | 39986 |  | [tx](https://explorer.solana.com/tx/2kJx79Tg7wkB5sxzaezLezwgCCbLXBfGRs1LqBswhLUyTEDyoMEZ7XHVhsHMT7zMqogaRnpSiZbKPcmX4a63kg4n?cluster=devnet) |
| ✅ | #10 proposal status after review |  | Approved(1796288011) (expected Approved) |  |
| ✅ | #10 execute right after tightening | 39511 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/2y1yjRSzS5hrLFEXHYtAxSYq5uAeXRZPDvYtGNXUbHuxyBTtBinvwQFUywVWWLuq8TejtZX29EA5bRrmgXAxRbBh?cluster=devnet) |

## 20. Observe mode records instead of blocking (after the loosening delay)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer switches M-CAP to Observe (loosening, waits) | 12918 |  | [tx](https://explorer.solana.com/tx/2bKZHWUHENYRmaJCB3UXQqz7x38z71mw5ZXAeMw6s42Qh5AjycNAohUSnUeV6keECm5b2Y21VpztufUUWoZQHPqY?cluster=devnet) |
| ✅ | #10 execute before the change applies | 40416 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/3KmTgKori3ZRcW6p85N5YneN2hFyyQv1zmtUs1FRyyZikwZMWCteZZmRry5PcECawoGNALGWWZn47ukSpojar3kH?cluster=devnet) |
| ✅ | apply_policy (anyone) | 11762 |  | [tx](https://explorer.solana.com/tx/he5bbP2WG9v2A56SjCTVaJVELALaD4NhGS7iBeZKfyeKeazfNmD1K2BsFBeAC3LQYkV8crrXXSceE5btnBBE7M5?cluster=devnet) |
| ✅ | #10 execute in Observe mode (over cap, recorded) | 62687 |  | [tx](https://explorer.solana.com/tx/29F1KdHCVu939YB4UKG3VWVpd3LWHthBF279Tgx8cghmBaZAk3BWP7VfBYCFZ159i3LgEU7ZLb6ysXdyUpStYzYJ?cluster=devnet) |
| ✅ | payment went through; the over-cap reason is recorded in the event |  | 0.060 SOL |  |

## 21. an exit request can be cancelled

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 exit: guard out, customer back 1-of-1: config tx + customer approves | 50166 |  | [tx](https://explorer.solana.com/tx/5fJpimTYEvw2PgBy29AjdWPrvk8yjTMWikhxFBWHKiYqG18sCZJHrc9NXUcviqoee2axMJJsaXBCo3bHpLjunfTA?cluster=devnet) |
| ✅ | customer request_exit | 15730 |  | [tx](https://explorer.solana.com/tx/4McCdBSiKnA2ZR2Dred2CooyGF9joRa6pzjM6uXt45hCEay6EF2LktPwb4Mut91tKbczCuTqutFBd63FZbMmNGJH?cluster=devnet) |
| ✅ | second request_exit (expects ExitAlreadyRequested) | 10703 | {"InstructionError":[0,{"Custom":6010}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177a | [tx](https://explorer.solana.com/tx/yKNagVYJ6npSKsNrtLuhpCSRhjMo62on42CB3ewmzR3vzP9Y2Ggyj7Doy6jukkCYBvd4c5MTSJT3uXLwZtyYCrb?cluster=devnet) |
| ✅ | customer cancel_exit | 15410 |  | [tx](https://explorer.solana.com/tx/5BAUeKUzob1uQ4ewmMwV5bjCJX8hsHbfuWSfFhRjp1185wvLNwaZh5Y5MKTBdyz53YdAeJULHJPvSS1SGREttuum?cluster=devnet) |
| ✅ | #11 exit after cancel (expects ExitNotReady) | 11159 | {"InstructionError":[0,{"Custom":6011}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/RJhJB7kNUFoz5kVTw7YhqeHGEjoqjoRBgqFNQvbkGuikbc5mQbaxyzK3c4HzRtA9Y5bqFyJaWnarA2ucfs637nP?cluster=devnet) |
