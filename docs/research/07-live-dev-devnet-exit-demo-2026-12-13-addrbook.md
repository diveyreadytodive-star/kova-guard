# KOVA live scenes — devnet exit path and griefing (scene 25) — 개발 모드(대기 단축)

chain: devnet · steps 11 · pass 11 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [25. griefing: a stranger calls review on a valid exit proposal during the wait] multisig EJUGoEz5QbAeR9a3FZewUSbSwLz1NZBJ3Qaj7uYAsgLu / vault HKVmHhS6ctXQuXb5RD8EgCpnCTdvzLh8fqwxStdR2nL3 / guard PDA 6dwEHkB1UvvX8nB8937eiMtcdGy7SP5hoYzMcmAvQaTi
- [reclaim 1. close the review records of finished proposals (rent back to the payer)] reclaim: 0 records closed, rent 0 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim: config + book rent 12321375 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim total: payer 14277237407 → 14337878057 lamports (+60640650 lamports, fees included)

## 25. griefing: a stranger calls review on a valid exit proposal during the wait

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  | [tx](https://explorer.solana.com/tx/4JjM5Ldt8BCdxcPLsZ7Kj9EVr4SSFQBe2pCveJefpDBo4iwPUrcEYZVstfcjKwSZRhBJGSsSmupXKsWEFygo6wsH?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 32180 |  | [tx](https://explorer.solana.com/tx/5ZbykoVffk4vYunQNXuJekcdmoDdRmJmMT5WFqfBqWgGHiZpQCkvw67SFNW6yw8DGuzbq7DBW19KXR7sDUZqJNHB?cluster=devnet) |
| ✅ | #1 exit: guard out, customer back 1-of-1: config tx + customer approves | 47154 |  | [tx](https://explorer.solana.com/tx/2yusyheu3jXzCG7ipCLJwJ1kdPzBcbWZeLLqcd2o5sS1TCrcSHzA3gxrU1DxvbfXHApkUEEaT1pbc1izfxSpsZVK?cluster=devnet) |
| ✅ | customer request_exit | 16985 |  | [tx](https://explorer.solana.com/tx/4aLgweqXWyRNJzgtKoeNk4b9UYVXAtP9YsjgHd5Cgi5cJRTZGVUMv2iSEHKVjehUbHr2gnsBG1PkBzwEKdcNzpi7?cluster=devnet) |
| ✅ | #1 stranger calls review on the exit proposal (expects UseExitPath) | 19083 | {"InstructionError":[0,{"Custom":6013}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177d | [tx](https://explorer.solana.com/tx/215Ryy83AFFcYvuZR57pi6T2qWTgtqV3ch3H5uLBBCjsHEoUYsMsJ997ZT3K5BoE9gDuhjvjgGDcyy3Fr3TrXsEH?cluster=devnet) |
| ✅ | #1 exit proposal must stay alive (not Rejected) |  | Active(1797135506) |  |
| ✅ | #1 exit after the delay | 48654 | kova: guard exited | [tx](https://explorer.solana.com/tx/23D5rLEkN7XNtF59xryax9DZNjtHAErBDyYUyWr69Dtvi39M2XoWuDLNkzgzypX5JxbEgMrb3c5X2rt85cDMSzWA?cluster=devnet) |
| ✅ | customer is back 1-of-1 |  | threshold 1 members 1 |  |

## reclaim. the customers take the vault SOL back to the payer (normal paths only)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #2 EJUGoE… return 0.05 SOL to the payer: create + customer approves | 47184 |  | [tx](https://explorer.solana.com/tx/3xpr3NSmDyTYzL3DU4jDNTKJQdt9Bv7ASDo4UhodGYAE8NKEKCLhnoHbRcQbRjG4Rv4LsHuybFurDPg6uWqMUQ5m?cluster=devnet) |
| ✅ | (observed) #2 customer executes at Squads (guard gone after the exit) | 19888 | landed  | [tx](https://explorer.solana.com/tx/4yPzY1pGGbc6DPWDU1NChiDCZncCVrXmNAFuXNWTFvfJiAWBrobvPrFh5kuRo8MawdiMEmfNFd4zdufrKVBqDYGd?cluster=devnet) |

## reclaim 2. close the config and book of guards that exited (rent back to the install payer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) EJUGoE… close_config after the exit | 9803 | landed  | [tx](https://explorer.solana.com/tx/2UZkd5bPEwWKLQLyhVyH5FWu4qGMePfw9M2sXopRE2uRg7n1pxrG2bkG44pwvB429hs9xKeNAaGWpjExFmWhUxx6?cluster=devnet) |
