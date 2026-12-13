# KOVA live scenes — devnet exit path and griefing (scene 25) — 개발 모드(대기 단축)

chain: devnet · steps 8 · pass 8 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [25. griefing: a stranger calls review on a valid exit proposal during the wait] multisig EKquUPauW8dTcoWV8bTRvDgpR349pYPTBHiDkeHMRKnt / vault 3ovq7BtPFY7i7Pr2HPxGaR9atuCeBJ7W6hqF8ZSY4Hma / guard PDA 9azPmz5x2LcbVmxbvuEVX3daR9Nokcd3ud3fYHhUnnKA

## 25. griefing: a stranger calls review on a valid exit proposal during the wait

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  | [tx](https://explorer.solana.com/tx/4zfPGWfQQw8oXrS1PkqfnNGMr9hPS9FY65uybyD8DAbTEV3uJqYvq2BMTgvnb4aCNLxU4heYeWnBmq9seAgLxmNg?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27680 |  | [tx](https://explorer.solana.com/tx/aggSeyJUBUaQ8sWhfkspnA5RjWNGq5S24KPunDUVxAgYeptqRuf7ifLFd1NCXdM42cd1sJdGXuXRmyvPYwuyvYD?cluster=devnet) |
| ✅ | #1 exit: guard out, customer back 1-of-1: config tx + customer approves | 42654 |  | [tx](https://explorer.solana.com/tx/5ZgxRYWNd3qrYeGZpDpSSgKaXs42cowtP8QSEaeKwHCeQfb6bDuFNCML36UDXCKRCApXm7gK9YE1ug4BWJFL5eLr?cluster=devnet) |
| ✅ | customer request_exit | 16985 |  | [tx](https://explorer.solana.com/tx/N6H26CT4T3s6MDYkU61hVRYXJzjduJFtwupxRHj5ba3vzaBRyEDDXMPnsQRpGEH57KCDNYYs33qZkUcGg7FxNaV?cluster=devnet) |
| ✅ | #1 stranger calls review on the exit proposal (expects UseExitPath) | 22081 | {"InstructionError":[0,{"Custom":6013}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177d | [tx](https://explorer.solana.com/tx/3CMQKkgFK8kz1wLyFY92XSHnLiAePbb9mxtpqerQArv5GGCxUnt6Pzdayivn5TmPwv2Pbc3A1CiKeTLYV4P1iUL2?cluster=devnet) |
| ✅ | #1 exit proposal must stay alive (not Rejected) |  | Active(1797056341) |  |
| ✅ | #1 exit after the delay | 48654 | kova: guard exited | [tx](https://explorer.solana.com/tx/4K4BW3oJ3qCdgkd4X972eoAjcCV1tX9sTKpWyCTMaJhQhkXXsBR1DahubEEEZvz3mkN2wbRp3BTeKkLzG8oR36eg?cluster=devnet) |
| ✅ | customer is back 1-of-1 |  | threshold 1 members 1 |  |
