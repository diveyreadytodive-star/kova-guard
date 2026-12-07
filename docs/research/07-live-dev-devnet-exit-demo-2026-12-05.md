# KOVA live scenes — devnet exit path and griefing (scene 25) — 개발 모드(대기 단축)

chain: devnet · steps 8 · pass 8 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [25. griefing: a stranger calls review on a valid exit proposal during the wait] multisig GGuBdoKS3cCKyCPFkfPTyyf6rLNUpF34jztHK4ZStK3a / vault 2Nf8JgCvLYz58sDmE7LgWXgm5KfuL4YP2hGy22aYgFGA / guard PDA 2CL7JKDx2z7mM321XJJYCkqEAS4RK4zJdDms2nFSwQdP

## 25. griefing: a stranger calls review on a valid exit proposal during the wait

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/4yMeoJdmVA9yFfX8GgsRWkAHQ5NdMErbxYjPvatNmkaJpWmC2Q9dG5FMnHiT6a1YU2Vjj6TpHEgUKqURnFutsfF2?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20715 |  | [tx](https://explorer.solana.com/tx/25cC5B9EgqpXbzBNZ8bueUUbjiLqXPFsJ8sXhuxzwFWAn4Bh6BaN3Q3VZFExWaZxPJ7GGQd82HmqUPUHyyHKiZPC?cluster=devnet) |
| ✅ | #1 exit: guard out, customer back 1-of-1: config tx + customer approves | 42654 |  | [tx](https://explorer.solana.com/tx/tLtE48f2Ps6x2Tm3xvrQBdikG4DmhpNqXXpzN5XReVV1PM3sbPHX9qv76W681FfBBAxP2vWomwkpfQVFoqFx2q8?cluster=devnet) |
| ✅ | customer request_exit | 15730 |  | [tx](https://explorer.solana.com/tx/4JANcM43bHhX6LmBkRqgJpZqKVnL6y8B5JvZfXkDq6hswYF65dg3LNLH7EGS5tFRpY8Km5T8CnMAWBxRmieg139X?cluster=devnet) |
| ✅ | #1 stranger calls review on the exit proposal (expects UseExitPath) | 21227 | {"InstructionError":[0,{"Custom":6013}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177d | [tx](https://explorer.solana.com/tx/3rAT29KZ8xoBeFCXJf4MFndLTqHMV8mSuRoq5TBwRMbdBmwjVXvxU5r6FjXANQJp1q2LmaWYMp63cyHnKTvRsing?cluster=devnet) |
| ✅ | #1 exit proposal must stay alive (not Rejected) |  | Active(1796479256) |  |
| ✅ | #1 exit after the delay | 47551 | kova: guard exited | [tx](https://explorer.solana.com/tx/3D78g6ZN4FpC8BSX23ri5U5tWLtN5giskFpvftyNWUXJ3bAot57sSBQWb11YHtvoGGv5F76D4u6vq7b3uNCfXETg?cluster=devnet) |
| ✅ | customer is back 1-of-1 |  | threshold 1 members 1 |  |
