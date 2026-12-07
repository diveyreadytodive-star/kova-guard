# KOVA live scenes — devnet phase 2 (exit) (둘째 프로그램, 운영 하한)

chain: devnet · steps 6 · pass 6 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ


## 12. exit, phase 2: after the delay anyone can finish it

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 bad shape (expects ExitInvalid) | 12911 | {"InstructionError":[0,{"Custom":6012}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177c | [tx](https://explorer.solana.com/tx/jfyXTN7mzmTsyHBzShVx7VsbsUVCvf1DS67QNMafgFsh99aHYHLW1qkwYDRkatiDPkwi2WkHvAbBvbTpqn59Nuk?cluster=devnet) |
| ✅ | #12 exit by an unrelated payer | 47281 | kova: guard exited | [tx](https://explorer.solana.com/tx/4UH7VraYXdA1AkZKF36qdhBLj5BggQWAvBrbf7gpAirL9TUZmQwgxpttL8KpHYwTdSSzSSZF4E5NaEgFKbE3p5Fq?cluster=devnet) |
| ✅ | multisig is customer-only 1-of-1 |  | before threshold 2 members [3, 6] → after threshold 1 members [7] |  |
| ✅ | #13 customer pays 0.01 SOL alone: create + customer approves | 42696 |  | [tx](https://explorer.solana.com/tx/2unbkM3DNALvvy2pLK8ynm9fEBu5MVFFKQURxRcJEcXQBZMxCByxGSpN8fYXVM87BFqmpq4dgQJ59HrHyyhFnRyF?cluster=devnet) |
| ✅ | #13 customer executes directly (guard gone) | 19889 |  | [tx](https://explorer.solana.com/tx/5zH6SUHyPeAohVceZud8ketuPzPc6mVSDxJE62faD21QGkHXmuuhLnPKCdsW8dYJ1WAEfT5A1qjEY8m5Sqq3MSyF?cluster=devnet) |
| ✅ | payment landed without the guard |  | 0.010 SOL |  |
