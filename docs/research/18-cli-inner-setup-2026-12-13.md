# KOVA 12-13 CLI --inner check on devnet (setup) (둘째 프로그램, 운영 하한)

chain: devnet · steps 6 · pass 6 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ


## CLI-inner setup. board 2-of-3 multisig + outer (board vault + guard) + guard installed by a board proposal

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) board multisig 2-of-3 + 0.03 SOL for rent | 18291 | landed  | [tx](https://explorer.solana.com/tx/5ocW9N2pPr4ufXkpJH5uXKeRAQm7gtJMP1YPiGzqkt5UhxngxfA94wT66Djn6m96NJUEteJnaFJnRXRDbNCoN8N3?cluster=devnet) |
| ✅ | (observed) outer multisig: board vault (Initiate+Vote) + guard (Vote+Execute), 2-of-2, vault 0.02 SOL | 15838 | landed  | [tx](https://explorer.solana.com/tx/3D3zbehTyLJaib5z1yqJ1T2vxV9dMEN8DMFAp67r3itmY8qbqmeuGrVL2CCxr9nVUqztwkFLX8TrZoFwvsr9ZYoS?cluster=devnet) |
| ✅ | (observed) inner #1 install KOVA on the outer multisig: create + member 1 approves | 49100 | landed  | [tx](https://explorer.solana.com/tx/4F3RTxUBGSgu6qPXYQd1gNYfP7do4dMEydUS97JiJ7qzjnF7NXrEBbtn7AffAXcrejHiYWx8u7JbtWCJHkGXwmQt?cluster=devnet) |
| ✅ | (observed) inner #1 member 2 approves | 9444 | landed  | [tx](https://explorer.solana.com/tx/5pm1jfzBv27szqinrcn3qTpACxFvBpjhsgWS94T7SuQxq8AUaMsnV1QF1AFFrqoHfX7Bq4j3XF3pLVoHUqpZup2o?cluster=devnet) |
| ✅ | (observed) inner #1 execute | 60920 | landed  | [tx](https://explorer.solana.com/tx/4AgpNwJheBno14bNojAkefXm34nrcf5Wd2Nkf6xnV9nvuoL6u3KcbEc6GpMnmeJWDQqN4YQwxScUsCYuUpbdCiSg?cluster=devnet) |
| ✅ | CLI-inner setup: guard installed through the board |  | board ASZTgv5q8T9jaJKeNA5Xxm2954MG8bpHjxmgJCyPKx6R / outer GeT87T6nrmCu8zh3bT7yt2nKk4F9CtXAMHWAQog64Faf |  |
