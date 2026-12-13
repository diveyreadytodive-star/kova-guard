# KOVA 12-12 devnet reclaim from a saved customer file (둘째 프로그램, 운영 하한)

chain: devnet · steps 12 · pass 12 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ

- [reclaim 1. close the review records of finished proposals (rent back to the payer)] reclaim: 9 records closed, rent 6998850 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim: config + book rent 0 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim total: payer 19225915240 → 19350168515 lamports (+124253275 lamports, fees included)

## reclaim. the customers take the vault SOL back to the payer (normal paths only)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #13 4HbSZd… return 0.12 SOL to the payer: create + customer approves | 49798 |  | [tx](https://explorer.solana.com/tx/2NGQdtcH9u3p5pPAkmfcEijQ4LxbPXCsWKLkadDhYEggCkget3dDDf6VyEM8s1aLafKHZofUdLvE8eETdwyYZda8?cluster=devnet) |
| ✅ | (observed) #13 guard review | 43105 | landed  | [tx](https://explorer.solana.com/tx/2YQqG518Vfqq6RozMaVzKbzUx8c9thD4WRvbwPvtnKuuyPzCcy9JRGGpLubauoyCGwsEe6uYFWz763qLwT4Wjg94?cluster=devnet) |
| ✅ | (observed) #13 guard execute | 81893 | landed  | [tx](https://explorer.solana.com/tx/oKQx4fGcw3Qp3xYoVMKZrQxomHVa6QRgU47wnrYWDXx4YeAvDzVFbjbnuBqgwGqyMNh6byNREESH2DLXfAJGHUi?cluster=devnet) |

## reclaim 1. close the review records of finished proposals (rent back to the payer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) J75Nuy… #1 (Executed(1797059511)) close_record | 13100 | landed  | [tx](https://explorer.solana.com/tx/bfEyiGR8rkgPwnR9VxmQbrqF6ksMUF4SeQdTu5oxsa52nSminDHWHkjKLtP1W4kFimApT8GeExG9Nt6z4zjiCaa?cluster=devnet) |
| ✅ | (observed) J75Nuy… #2 (Rejected(1797059591)) close_record | 19141 | landed  | [tx](https://explorer.solana.com/tx/5i9zqnKTi2zYnhN8Jsf4UCQStcGegRzCdCWFDf5w5Tz1GRQ1JsFkoTk7ydxvugTnRYTxCYeRKuWVY61ASCkXcKzZ?cluster=devnet) |
| ✅ | (observed) J75Nuy… #3 (Rejected(1797059605)) close_record | 14641 | landed  | [tx](https://explorer.solana.com/tx/VbaFH8ZEcJipjepzLg4RrxMXFDoFB1GbfSzLY7xcqijJP6Nov5y72srQKXybPiP7qY6FfJ4zX5pZbxJKYXAQ4E9?cluster=devnet) |
| ✅ | (observed) J75Nuy… #4 (Rejected(1797059955)) close_record | 13141 | landed  | [tx](https://explorer.solana.com/tx/3Hfdn8M18bghnfdttqrHBCKTRZsKTZuXUjwEjyjsadePdhEeBjoGDExQYwgSoqRGbMVtikt7ob4ZfF1ZunxA4vXe?cluster=devnet) |
| ✅ | (observed) J75Nuy… #5 (Rejected(1797059958)) close_record | 13141 | landed  | [tx](https://explorer.solana.com/tx/3nbMh916prdigNJEDjNX2ntJ2ufCekrvsqDhbFYKU2VeajNDKXLAw1z1PB595qF1J4YRHmJCLiFxG8ufLZK2qENT?cluster=devnet) |
| ✅ | (observed) J75Nuy… #7 (Executed(1797060314)) close_record | 16100 | landed  | [tx](https://explorer.solana.com/tx/3NVfWwea1LvVEnVTDvQns8cRMCQbXccSbEkaEGUJeJVAMk6M3rvbRWgAznBCfkXWJfhsbws7m77fSPAY9fcXZzyL?cluster=devnet) |
| ✅ | (observed) J75Nuy… #8 (Executed(1797060354)) close_record | 13100 | landed  | [tx](https://explorer.solana.com/tx/2ne9VbSLM8S1LzHJoEdcS4sR1PsB9h72EaPF8jk5w7CzSvk9pjfmggsNJuJRTRk9Rb2xiaLRZnEptbXG76cm5e6s?cluster=devnet) |
| ✅ | (observed) J75Nuy… #10 (Rejected(1797060441)) close_record | 16141 | landed  | [tx](https://explorer.solana.com/tx/2VspXzrZgv33QieaKY3eZnypGAhtsD4wSTQJ7ZnZmxaeVrKi2FZdw5E5w224QbK3o9o2AXVj8Cr5Q8Y2AQUr8qcH?cluster=devnet) |
| ✅ | (observed) J75Nuy… #13 (Executed(1797074134)) close_record | 16100 | landed  | [tx](https://explorer.solana.com/tx/4mqjZ5hRi3NQuQ5WmvrMZ5onR3EXVeRvgpuV65aDmXy9ruWs3YnNqfMBexLGRoj4CQpi3fS98nzoqKPgYmjHrJn3?cluster=devnet) |
