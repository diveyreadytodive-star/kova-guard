# KOVA live scenes — devnet extra cases

chain: devnet · steps 59 · pass 59 · fail 0

> 2026-12-02 메모: 이 보고서는 수정 전 가드(UseExitPath, M-TOKEN, M-LOOKALIKE 없음)로 찍었다. 12-02에 같은 프로그램 ID로 개발 모드(대기 단축) 빌드를 재배포했고, 그 뒤 결과는 [07-live-dev-devnet-modules-2026-12-02.md](07-live-dev-devnet-modules-2026-12-02.md)(22~24, 52/52), [07-live-dev-devnet-extra-2026-12-02.md](07-live-dev-devnet-extra-2026-12-02.md)(13~21, 58/58)에 있다. 16번은 가드 제거가 탈출 경로 전용(UseExitPath)으로 바뀌어 단계 수가 59에서 58로 줄었다.

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

- [14. hidden instruction bundled with a normal payment] multisig Azs7neEjkNLyE7dfmvwVtyNQvTAn6nmHcu8t6Qr9iP93 / vault DfZePo4FYd13rSPbGrAThXiSm23ZEny1kPY64B9UNjLo / guard PDA BRMBaDsPFUMWuvW5pVjh4xJ719md3LLVxyJ7psFHSWa4

## 13. install is refused unless the guard is really required

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig: customer also has Execute (could run proposals alone) | 15688 |  | [tx](https://explorer.solana.com/tx/2xbvDRYUNXqtENCySBgMHHsmap1mnk5JFYFkQWm23CZ9tmSY34DMvyBYv4soPd56UopvMsQaAoqerf7HdvNjTMd2?cluster=devnet) |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 13834 | {"InstructionError":[0,{"Custom":6000}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/3EFJwVJ8pqFapg1iJEX4jwou9VH6jqwsUw6AWmxHUtPz4LggRUGWWTyrwF3xm8kwBKyvhoCnLxfstLCERZ9qdURg?cluster=devnet) |
| ✅ | Squads multisig: threshold 1 (customer alone reaches it) | 15688 |  | [tx](https://explorer.solana.com/tx/MACtTRmd7C4tbYcW3tRt9sWF9YapkF1fciG1xjboVxPsQ7NwkjDZJ14Zux3jFVwsuuuQVfamZ3Pv1v4bWWujYC1?cluster=devnet) |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 18400 | {"InstructionError":[0,{"Custom":6000}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/2YxQufbhBSTMT7oC7Y9uD76JyiuYCputziu71eq6uubRkYviRaHwegc46JkLNmPwrqHa9UoGvxfiqi4Wv4JLn52h?cluster=devnet) |

## 14. hidden instruction bundled with a normal payment

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  | [tx](https://explorer.solana.com/tx/3hxNCifMjqSeFucPHbNpB4YzU5X11MNt7iLfmjwFrdrjzJbuR1QGKGdxQJw9xPodGzPSbg4hCtyevS7NsVDcc8bp?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B) | 15720 |  | [tx](https://explorer.solana.com/tx/5zSDiMsBJwZniReZ8SFpEC2anYCBXomSX5QsbyHdjmqKcWwM6x9fiyoibCmz7vyb1r2Q6BTMuxrzEA1xK6eJWHba?cluster=devnet) |
| ✅ | #1 pay 0.01 SOL + stake Authorize in one proposal: create + customer approves | 59098 |  | [tx](https://explorer.solana.com/tx/xbFVKmqGSCBtyHEJ4oSn3gkdWQnrEbuvsfNMgHNF6h6kz2zb9swPXpS1o749ta3SL83WA3WGpZ2vz4UrJFPhb1Y?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 36751 |  | [tx](https://explorer.solana.com/tx/5WM3EP1jBfUSLUUAat8GY9kphNjLsydNzSPS6uwPrW9NsibmvGe4uDE312SLasRh525PQ2vWFN14wQxLed7ikLDN?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Rejected(1796100501) (expected Rejected) |  |
| ✅ | #1 execute the rejected proposal (expects NotApproved) | 14060 | {"InstructionError":[0,{"Custom":6007}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/4f576ZZkvN9SNHAJwJV8LypTgVgMhAyVh19y31nRHgst8jYZ98BFiNwG89TYucy7kcRTQG6ox1rZV1Ndp5v7iHe1?cluster=devnet) |

## 15. fail-closed: calls the guard cannot interpret are rejected

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #2 unknown program (Memo) signed by the vault: create + customer approves | 45247 |  | [tx](https://explorer.solana.com/tx/2UQksiDHH2rbC7CXCb5Ez2mqTzpbMMqWYR4tDxBhm7pDNCGVpq32VdV1kHsr5yBwgNtnqpF9cw9fRZr2do4cJZ2W?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 31445 |  | [tx](https://explorer.solana.com/tx/4WQFdKq1gCumdrMijS2ty4jNertYEj5y44Fow6AfjTCst12HyEt7XDxA1BPzwbSnqe8rcGgUNXnFZrij7FArAAKQ?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1796100506) (expected Rejected) |  |
| ✅ | #3 vault calls the KOVA guard itself: create + customer approves | 50572 |  | [tx](https://explorer.solana.com/tx/4xSepHbXKWds4h2xaooasuP7SrntjgGHdPtPehCfHNE6Wky4h8eCu774k7GF85RAwbAec3oySMDZV1WvXaQnBCZx?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 29998 |  | [tx](https://explorer.solana.com/tx/5jp5TV6mEB1777jx1oJkK9jMLAAaTAtD8ERTM2MLL4WNDQhH3noajMF14Y2PwNAQSEn1SkRLg5o7VDt5wcWJdSXb?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1796100509) (expected Rejected) |  |
| ✅ | #4 vault calls Squads (votes on a proposal): create + customer approves | 49925 |  | [tx](https://explorer.solana.com/tx/21s1ztGpFsoMfiPHxTEPRZsioJsNePCyJNPv5MqXQuXho7whFoTaGgBviZgJQrJXR3Mpt7iM2WjZTbL6Yw2chRad?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 42057 |  | [tx](https://explorer.solana.com/tx/iAAajLfKxAdZoNabrkPPAm8GD9vtiNSoEVxCRG911xnUCLkacoQJVVpdKB48NnQMrmJVoN3Kd4PrZbJxKNU9HCy?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1796100513) (expected Rejected) |  |

## 16. config: guard removal outside the exit path, spending limit (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 remove guard + threshold 1 (normal path): config tx + customer approves | 41720 |  | [tx](https://explorer.solana.com/tx/3WUXYDf8MLRYwWpTH965vL7YhWmjiXBGCphrjoiDLydnkV7yZ286kKHpzAue992TMVpNcFGgJcD7oXrRzPXiUPZk?cluster=devnet) |
| ✅ | #5 guard review (anyone can call) | 38421 |  | [tx](https://explorer.solana.com/tx/H9rMMnYS5Cqq5obtYdAb53iMFkNuJLF4KbXK28xPRRNRbSt8iXo1PefwQgAP6VUmTdaXy9GkG5kW9HHYBg8MkEX?cluster=devnet) |
| ✅ | #5 proposal status after review |  | Approved(1796100519) (expected Approved) |  |
| ✅ | #5 execute right away (expects hold for the exit delay) | 16889 | kova: execute blocked, reason 13 | [tx](https://explorer.solana.com/tx/3xhGaB3ysxaepngweSBgUBhEQf5hyy5SAL7NMam32bALFbd1Kxkz3KJ5gay16YxdAwV6Anpu2WxiA1bntpg7w6bt?cluster=devnet) |
| ✅ | #6 add a 1 SOL spending limit (bypasses votes): config tx + customer approves | 41789 |  | [tx](https://explorer.solana.com/tx/4NBrbTMDv1PvWnTsNpLb3UMEvLw2g4KHP3XUEQEwN6GAKiq5obPBvs3M4c51kfP2iiut8npBwPiUjE4vsJeVSUKT?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 30987 |  | [tx](https://explorer.solana.com/tx/j8yTQ9z8DNxFQ7ZLWh3gPhK41P9prt2mPwGahu2ZYiAQk9kYSeQcHyB15WFVCgnpF94AjxJPpLieXNqH55TeKxi?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Rejected(1796100524) (expected Rejected) |  |

## 17. execute without a guard review

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.01 SOL to A: create + customer approves | 49606 |  | [tx](https://explorer.solana.com/tx/3qtrx2oUh4yL7ktk184nUQLuPEJdM8VdJNW3WbUpcFkHEc5HJLcsyMChjg2mEcjEd1nL2ERfUpRq5ktKa4gsVMma?cluster=devnet) |
| ✅ | #7 execute before review (no review record) | 6429 | {"InstructionError":[0,{"Custom":3012}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0xbc4 | [tx](https://explorer.solana.com/tx/5Z3oK9Yr5FKgmE3TaeGUoA2jo2bpa6zvG5dPadEyJ5Vj5z6mJsxFD3AthGC9o1uzn5hhKMxSath3LFAQUQUQx4eM?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 34744 |  | [tx](https://explorer.solana.com/tx/22NP33xpWwTFvoaEAwHev3EwQFmWWmvVbpEXaDAmAfeVNihkvTJxFtkgt35GeJS4AUUvUx7qkravhQBqRpA2ZHFo?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1796100528) (expected Approved) |  |
| ✅ | #7 execute after review | 41454 |  | [tx](https://explorer.solana.com/tx/2wbcKS4DBSmYDUbrdCg2bcJUFbUGwVDTTGctymG8YWM3MtKiSDheefhraUCkSKnejP5BD25CZGcn5kGwL4p2cCdk?cluster=devnet) |

## 18. proof misuse: other proposal, expired, too long-lived (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #8 pay 0.25 SOL to A (proposal X): create + customer approves | 52606 |  | [tx](https://explorer.solana.com/tx/4UT5K6Xzam9QQ3XbAMvWkvXmXvRkxuPvF2wLARrSMdm82hBKz25yaHaLPGsJyN3MQiVxqAPw23meJaRYpRiE1vak?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 31744 |  | [tx](https://explorer.solana.com/tx/c35G9FA2oYEUu8t6yyLyespBGZvCwJLLzisLxXaBvzQU1uMs5BP1idyTpSry1Gx8Y1UhR4waRHX4UYK3oTzwpCk?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1796100533) (expected Approved) |  |
| ✅ | #9 pay 0.25 SOL to A (proposal Y): create + customer approves | 48106 |  | [tx](https://explorer.solana.com/tx/WYHekn1znhCnuarMsfjbUFb6cYXWnHwxSz5bFnPD7MKpPtrGaAUfSnsq5ZzdAwJNNTJx55JnkcurTRVXQW6Hx3n?cluster=devnet) |
| ✅ | #9 guard review (anyone can call) | 30244 |  | [tx](https://explorer.solana.com/tx/5hq7N7dxpnPaP4h45QkWojN5yxihCFxRmTDgMkjFto2XZneJaTggfZCWmWGBLmn4mxRKPaMLbVx3MUBu1np9ngFy?cluster=devnet) |
| ✅ | #9 proposal status after review |  | Approved(1796100536) (expected Approved) |  |
| ✅ | #9 execute with the proof issued for #8 | 22019 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/zfAGEuUB3o8wto4Shzz5esiNikEYkDpdHx7xiDbPKiR1YCXRaES2DVWq4vsSc7Sp1qRJG2w9JWi4xpKjaF65rQ3?cluster=devnet) |
| ✅ | #9 execute with an expired proof | 18546 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/3MfA4sj6uZuS3GhKuwn9s8S9cbEXS3JFd8eGWBPK4q96KhjSNwi2x1UdSkANhyozwWUHEVEk9rErbuXVGs9CYnrP?cluster=devnet) |
| ✅ | #9 execute with a proof valid for 1 h (max 10 min) | 18559 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/qkGiQw3fAehqNxwqEFRbVtN7tPJAKKnxqK8qCRNhs837cfBHDU7oWwf1A3qC7pUd3Fn7jJysgk3pKDz6eCHnMt1?cluster=devnet) |
| ✅ | #9 execute with its own fresh proof | 43497 |  | [tx](https://explorer.solana.com/tx/3mCxNBcVPK2C3KDwoeRqMQADes3D53S4UNjYohojhXwU6aAmmHbVgmsjPys6QFu9nW3ghXeJ5v95m1LzwmLHBbyR?cluster=devnet) |

## 19. policy authority: only the customer, never below floors, tightening is instant

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | attacker key calls set_policy (expects has_one violation) | 4979 | {"InstructionError":[0,{"Custom":2001}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 | [tx](https://explorer.solana.com/tx/474gLGyZ928p4kciD8tWKhtFCpeg8yVy5beg4AmZatxX4EzvzNKgYENUhsaVxaKpDHvvLW5y1qCiYyVwwz7ae9ce?cluster=devnet) |
| ✅ | attacker key calls request_exit | 4796 | {"InstructionError":[0,{"Custom":2001}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 | [tx](https://explorer.solana.com/tx/3GL6pysLwuwYWvRoKbdEnzAgr8styrq46sUkUaaptQTcSbGgToB7BYk8J8AN3r35DrveuvTBmkQMXMSSiTsSsuvR?cluster=devnet) |
| ✅ | customer sets delay 10 s (below the 60 s floor) | 5040 | {"InstructionError":[0,{"Custom":6001}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1771 | [tx](https://explorer.solana.com/tx/4fcVTd7fV8LV4hJW6iqMr5cRjvNanwqAe93LSJeAjeZ8JmBKC9nKGZuZqrhCXaX7ksYoKd1bA7XfYChxGz2br1NQ?cluster=devnet) |
| ✅ | customer tightens the cap to 0.05 SOL / h (applies at once) | 5896 |  | [tx](https://explorer.solana.com/tx/8gknEEEPpzpbG3vyKFMqg6JC9EffT3YZx6SDQ5hXqEt1KaWMgP83Fp8FTPeExUUZGqn8q3upBdF5JAqhVxir68b?cluster=devnet) |
| ✅ | #10 pay 0.06 SOL to A: create + customer approves | 51118 |  | [tx](https://explorer.solana.com/tx/5pzSgoLEraEqUST1Z5Xh3uUpogJsDgT8v73tJrQ8TYrwmzMQi5NZqNwsxDC6KPjxakNRNvpBjr93XphuHp4LgWPJ?cluster=devnet) |
| ✅ | #10 guard review (anyone can call) | 30244 |  | [tx](https://explorer.solana.com/tx/5oB7stoUCbm3JiQoXjpVtbFUWC8vgoENzNicBkCUKcSimmhYcBLaDWNXsKkiQX3dGibb4YoyWr3nYPUqrt6q9h4Z?cluster=devnet) |
| ✅ | #10 proposal status after review |  | Approved(1796100553) (expected Approved) |  |
| ✅ | #10 execute right after tightening | 18578 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/5kodDC5sTeJrgFGo8g19UfK56N9ziLyeREPxJnet43JSKNQySa5R5XYMG8eFiJaEqGPNBciwpeeNGaU5y6r3AwcT?cluster=devnet) |

## 20. Observe mode records instead of blocking (after the loosening delay)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer switches M-CAP to Observe (loosening, waits) | 6803 |  | [tx](https://explorer.solana.com/tx/NHuJEVnAdS2nZRYqrBm1eq1FYfcxjc7ACSgjMVpG611vu3iCyqPamkumjDstgVAuW1igz2UF9mTYjonysXYYYH4?cluster=devnet) |
| ✅ | #10 execute before the change applies | 19385 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/3RUjbUpSUvYTjAfJVYbNKwQAFc2pgjSRTejnGLGKcg4ZuCTvAJkdWQRnVeaNyypLZpGCUy8ejwAVUXMuxMWaNFzr?cluster=devnet) |
| ✅ | apply_policy (anyone) | 5783 |  | [tx](https://explorer.solana.com/tx/4mvx74eA6STMKXARXxuJGBUyiYRwh67Hk2txysPAbth4fo8kC49bnKqGmB37Mbh3GY76K5YYnWGX1PFJqWNL5rz3?cluster=devnet) |
| ✅ | #10 execute in Observe mode (over cap, recorded) | 41562 |  | [tx](https://explorer.solana.com/tx/54espE14rvLfNyMNYR3o9Wr559S274tyf1UwUL784nbjCzXFaSvQQvAeDEUDB3jZsr33k4kD2EaZ7AwYjKzuavTm?cluster=devnet) |
| ✅ | payment went through; the over-cap reason is recorded in the event |  | 0.060 SOL |  |

## 21. an exit request can be cancelled

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 exit: guard out, customer back 1-of-1: config tx + customer approves | 42666 |  | [tx](https://explorer.solana.com/tx/ZL6f1yWbhKBM86BsJQjuk3YYf7oy793D9oT5G7Cv4LEcTeBRrEvuWbZDrrrAAgeKsT9ep9hzQ8txXJvbPUPi8gG?cluster=devnet) |
| ✅ | customer request_exit | 5863 |  | [tx](https://explorer.solana.com/tx/4GKAzHXCccPQEcqWQdYQsSn5H93hksKSRvvxRwv2bpmQ3jpnXvifc87UNMXWsngAsvKJQK1c29dtXmGws1Egndnr?cluster=devnet) |
| ✅ | second request_exit (expects ExitAlreadyRequested) | 4960 | {"InstructionError":[0,{"Custom":6010}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177a | [tx](https://explorer.solana.com/tx/5hFCqtuoV8Qthigjny4pamjSpA7kGddWVisKLsvHgaWAp4gFzfF9SwtMzA2WCCPW4Rqra2PP4BKDv9dpy9vnxqWj?cluster=devnet) |
| ✅ | customer cancel_exit | 5654 |  | [tx](https://explorer.solana.com/tx/5ofTZ8zL58vUH3qmiX1C6Wi9utqGw47z4J7XoKXD582okt5UkwjkgvDKv6S3djVAKZYVovGMdXwiFPSETRixjPdj?cluster=devnet) |
| ✅ | #11 exit after cancel (expects ExitNotReady) | 9256 | {"InstructionError":[0,{"Custom":6011}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/2j29SyhMt16fFW2xL2krUyyfs39utz9D3ZZ5encnvKhaFfdJMH61sxjM5vpxwsdw8PznHdoDckn4GuiFQTEGq7f6?cluster=devnet) |
