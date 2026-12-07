# KOVA live scenes — devnet exit path and griefing (scene 25) — 개발 모드(대기 단축)

chain: devnet · steps 8 · pass 8 · fail 0

> 빌드: 세대 C(12-03 결함 수정 뒤, 탈출 권한 분리까지), 개발 모드(대기 단축) 빌드 sha256 앞 16자 `3346d65c5ec78534`, 74kJ…에 12-03 배포. 세대 구분은 `docs/explainer.md` 7.1.

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [25. griefing: a stranger calls review on a valid exit proposal during the wait] multisig 3fabXKoDXGw92h1h4bmUkwQ14ydUnHZ1vk5e8mApWQt3 / vault 7YwmbAsCc44ccKKnBP67w7eQLDiKKZT4pPbp8rFmKYY9 / guard PDA G1ixcpKsQxHdhJmtotaDwdHZ7u4dL5rE28VBFtqjZQoc

## 25. griefing: a stranger calls review on a valid exit proposal during the wait

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/XRDKj42og59s21oKZmqqeuLQE4Y41nKigzUkCoZpadUzDfHVRyUdTrFmPWU4qEKzVVuonKBsR6mpzL7dA7GZZer?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 25210 |  | [tx](https://explorer.solana.com/tx/AqM6fUfQ5TNrmfqZC5v3HXckXA53dn5AujBJa5YHXqAoKYFEvDSLTvjPjeAWn7dAsh41j3rP9DvRbvoJfgipdWb?cluster=devnet) |
| ✅ | #1 exit: guard out, customer back 1-of-1: config tx + customer approves | 39834 |  | [tx](https://explorer.solana.com/tx/59SnzKYWGNiLzpa2QWLuVQtfc84NdckHdu8Ymc1KwHxyAVEj1vAethyKNoZJy3KsoaWmZn1SZMfT54CaoJczbEKe?cluster=devnet) |
| ✅ | customer request_exit | 15725 |  | [tx](https://explorer.solana.com/tx/53xugp3S6xY5Hd4v3L4zjPESeKdB58K3bZosQ6gn6kNGBuZBxfcfdzSJJDHzcKqUkgxmNGBsBrB1C3aLhkNMNMfm?cluster=devnet) |
| ✅ | #1 stranger calls review on the exit proposal (expects UseExitPath) | 18211 | {"InstructionError":[0,{"Custom":6013}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177d | [tx](https://explorer.solana.com/tx/52jz8VPoQ7AmE52TdRxwZK38VJQL1T6cx3ju1nVTE7NwNCuJ4YiStki4Yw2bE8x1GAXDCdGSUarCZvD8Um9zde67?cluster=devnet) |
| ✅ | #1 exit proposal must stay alive (not Rejected) |  | Active(1796284247) |  |
| ✅ | #1 exit after the delay | 47279 | kova: guard exited | [tx](https://explorer.solana.com/tx/2GceQprXuMkiZGo3Y6ymUzBz9KPoRcBNPw94GyTaSsYHzmJ4PSzFkjoXtnq9KV5tRmNAXyZWao5CZrhp5pcUsy15?cluster=devnet) |
| ✅ | customer is back 1-of-1 |  | threshold 1 members 1 |  |
