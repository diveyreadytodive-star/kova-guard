# KOVA live scenes — devnet phase 2 (exit) (둘째 프로그램, 운영 하한)

chain: devnet · steps 6 · pass 6 · fail 0

> 빌드 B(12-03 수정 전) 기록. 둘째 프로그램 AQvb…, 운영 바닥(정책 대기 60초, 탈출 대기 24시간). 12-03 09:26 V4 1단계(`07-live-devnet-prod-2026-12-03.md`)에서 요청한 탈출을 실제 24시간 뒤(12-04 09:27:43 KST 시작) 마무리한 것이다. 지금 코드(빌드 C)의 기록이 아니다.

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ


## 12. exit, phase 2: after the delay anyone can finish it

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #12 bad shape (expects ExitInvalid) | 11387 | {"InstructionError":[0,{"Custom":6012}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177c | [tx](https://explorer.solana.com/tx/4Js6KiVcYhKu2KEQiQhMbentKqGuHKUVqQ7VZRJYbrANbGMmjYkNvPEH2qJyLAqmAzZ8RqbPPE7RPfyFDsRi3qJM?cluster=devnet) |
| ✅ | #13 exit by an unrelated payer | 42785 | kova: guard exited | [tx](https://explorer.solana.com/tx/4rtpWdegxYfe7PYwXG5jqN7Geud8cLKoMDo4gauHMqGpe1XBPshnuamgxEo8Zfaa7d4Kyj7uWrArTAkshLqcGUkv?cluster=devnet) |
| ✅ | multisig is customer-only 1-of-1 |  | before threshold 2 members [3, 6] → after threshold 1 members [7] |  |
| ✅ | #14 customer pays 0.01 SOL alone: create + customer approves | 42696 |  | [tx](https://explorer.solana.com/tx/3fpYRN3DdNEMbG2x41dQtnAGSBC9g5XoQCKidj58STuFb7FhoydR9ffPkrTS2UrbzK9pzxHTtdBcgCLHMbhJ66mC?cluster=devnet) |
| ✅ | #14 customer executes directly (guard gone) | 19889 |  | [tx](https://explorer.solana.com/tx/4XrH4qnUokh86vXWQ5DszYTfphe1Hv62ZhF66o9FZHUftAowVRyPLPd7PL7f7wbThhYXvvfMDmFr4eRdiRZfYjZa?cluster=devnet) |
| ✅ | payment landed without the guard |  | 0.010 SOL |  |
