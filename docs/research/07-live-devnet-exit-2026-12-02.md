# KOVA live scenes — devnet phase 2 (exit)

chain: devnet · steps 6 · pass 6 · fail 0

> 2026-12-02 메모(개발 세션): 이 실행은 재배포 전, 12-01에 올린 수정 전 가드(운영 빌드, 탈출 바닥 24시간)에서 돌았다. 실행 로그 첫머리에 하니스가 배포된 바이너리를 읽고 남긴 줄 "guard build at devnet 74kJ…voX: production floors"가 있다(개발 빌드였다면 실행을 거부했다). 대상 멀티시그는 12-01 phase 1이 만든 `ADc9PGW3m1yEfYvfpS7Rw3aVBpzJXreuUKrQ4ZAsgJHZ`이고, 안건 번호(#12, #13)는 그 보고서와 같다. 이 메모는 보고서를 만든 뒤 덧붙였다.

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX


## 12. exit, phase 2: after the delay anyone can finish it

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #12 bad shape (expects ExitInvalid) | 11007 | {"InstructionError":[0,{"Custom":6012}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177c | [tx](https://explorer.solana.com/tx/2DBcKQp3AM6osRGqBFAPvSk3Zv9Vcjtbj6RGYjuddmoatJoD3YpSKLX5Mfsw4tqg38adqg2b39ui1AdTD4ASxfYY?cluster=devnet) |
| ✅ | #13 exit by an unrelated payer | 41579 | kova: guard exited | [tx](https://explorer.solana.com/tx/5hEvmdc8ojLkwnC4KqSQzBNAQsFZLomXCvApBVREYkzi8GYThd5bCbEBEVfke7ds3z56dbkVhBc4hdUVJWRUo7ok?cluster=devnet) |
| ✅ | multisig is customer-only 1-of-1 |  | before threshold 2 members [6, 3] → after threshold 1 members [7] |  |
| ✅ | #14 customer pays 0.01 SOL alone: create + customer approves | 48696 |  | [tx](https://explorer.solana.com/tx/9ZkZygUbccMBUsTBPh6GjayMsHWTcVfpsLuRJdApJwyakm34wZzVpdEuqNj8wPbs1FPngEF9bxWMibqvUuHhYCh?cluster=devnet) |
| ✅ | #14 customer executes directly (guard gone) | 19889 |  | [tx](https://explorer.solana.com/tx/57mqYKhDFQmHmHTSw7ew5zxVZPZeMapz1KMzvBKYLrRvggtB6eVjv2CZmD2dPMvpaoZTF7DUHA1MEE1DXz4eCJ3G?cluster=devnet) |
| ✅ | payment landed without the guard |  | 0.010 SOL |  |
