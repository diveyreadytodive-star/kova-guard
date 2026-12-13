# KOVA 12-13 address book scenes D1-D2 — devnet prod-AQvb (둘째 프로그램, 운영 하한)

chain: devnet · steps 26 · pass 25 · fail 1

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ

- [] payer balance at start 16.957 SOL
- [] deployed guard AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ programdata bytes after the 45-byte header: sha256 1bd4ac28b888c4db
- [D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0] multisig 9nvw5wEDbkA7MtWCHjLDd3QfiJ7a7sVd3WdgsfN7emsP / vault 3aapLPZgxPaWXpjgfuwQwZumxDu7hWJQCPLCSsrMZ4xC / guard PDA 4sr9FLgvd1XF4nes7thq4pi4bm7NvWZFZz2FTKuyFdPs
- [D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0] #1 before: 0.25 SOL to a new address X with the attester proof (cap 0.15): after review Approved(1797133739)
- [D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0] #2 after: 0.25 SOL to a new address Y without proof: after review Approved(1797133748)
- [D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0] #4 0.001 SOL to a new address Z: after review Approved(1797133760)
- [D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0] #5 0.001 SOL to the payer (never paid by this vault): after review Approved(1797133764)
- [D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0] D1: 운영 하한 devnet에서는 등록 적용에 86400초가 필요해 대기 상태로 두었다. 적용 가능 시각 뒤 누구나 apply_change(3)를 부르면 이 금고가 지불자에게 남은 SOL을 돌려줄 수 있다
- [D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0] D2: 운영 하한 devnet에서는 24시간 대기가 필요해 건너뛰었다(개발 모드 74kJ…와 로컬에서 확인). 운영 하한의 대기 시각은 D1에서 확인했다
- [reclaim 1. close the review records of finished proposals (rent back to the payer)] reclaim: 1 records closed, rent 777650 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim: config + book rent 0 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim total: payer 16670585832 → 16671358482 lamports (+772650 lamports, fees included)
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] payer balance at the end 16.671 SOL

## D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/5i6z6u6iU4HiMjTYTmt8R7Li446E5yyYJbfnBUQD88QSXGrYDnedEr4qVxnbnvteRX1i8pBP2HMd2MCztRMrKKoy?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 29077 |  | [tx](https://explorer.solana.com/tx/2kSfPyAUyJVCLKyhWKgzuh54EdCkoCzbRVgK7RsrHJ5sXQDkPhwaDMh3FkcQR1XTzdCF3uQdjxhKa68Mn2bEPXa?cluster=devnet) |
| ✅ | #1 before: 0.25 SOL to a new address X with the attester proof (cap 0.15): create + customer approves | 48106 |  | [tx](https://explorer.solana.com/tx/2WwXkcoh8U2eTbaMVgr3hgCJmicUmFTv8MHhSjN3raxRy5ypt2vpjbVU8dFaeAFYmSZgFtAeHiLSgd331QZL7XE4?cluster=devnet) |
| ✅ | (observed) #1 guard review | 41330 | landed  | [tx](https://explorer.solana.com/tx/5165uHbn7Fbck9p5LUDZot6Z5mFhG8de6r8HfLRpHcZ857u84CT468nmJ5ky2iMeNqAhc8vx4WZhMAdL2shGH8Gp?cluster=devnet) |
| ✅ | (observed) #1 execute with the attester proof (before: 0.25 SOL to a new address X with the attester proof (cap 0.15)) | 82097 | landed  | [tx](https://explorer.solana.com/tx/4NwCmJ829RmzoMPfQuzDu26spLZyvhMvXwJm6UmBrnjEmrqwvQh9ZzKzgwkQC5xVpNQ7Pd1oB2W8LpJp5GHVEYUB?cluster=devnet) |
| ✅ | (observed) 4RSEYF… hands 0.25 SOL back to the payer | 150 | landed  | [tx](https://explorer.solana.com/tx/4WVuAh2XwXaAxrpHqJFutcHetF8aM7Dw3WQnZamwNP4miv7iTkwQSkLeGRWuWvZAd5sYKf6WKGKdqjgvF7MaZp6w?cluster=devnet) |
| ✅ | (observed) policy key: set_policy(new-destination cap 0) | 14693 | landed  | [tx](https://explorer.solana.com/tx/4HdEkWp4Xuwn3yxDs3YLLUrhjAXxfNeQpSzrEcBouXGJ7gFhhA39RzrAbBjLM6EDNVYKfW4ifeS4rTUBgVQXHLhL?cluster=devnet) |
| ✅ | D1: new-destination cap 0 is a tightening and applies at once |  | set_policy ok true / cap now Some(0) / waiting policy Some(false) |  |
| ✅ | #2 after: 0.25 SOL to a new address Y without proof: create + customer approves | 52606 |  | [tx](https://explorer.solana.com/tx/3kWDvP4sZCXs1HSkHhrHQJqZb9ktKE4E38dNXwZG27csWW45ocyRf22yyLd4R3erZGf74Z3EQiwxiBNDx9KEYJYt?cluster=devnet) |
| ✅ | (observed) #2 guard review | 44330 | landed  | [tx](https://explorer.solana.com/tx/4hyANqDTCyX3owXYvqdvg5PFSvsHJXjHpyuyssjd5ut9WK3iP4gjeQCbP348GDfRCfvtgJoj8jfcxMfDA47LM9jK?cluster=devnet) |
| ✅ | (observed) #2 execute (after: 0.25 SOL to a new address Y without proof) | 44346 | landed kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/5cD9g9jWp4WrMddegbYGpJ1HimpUH1xPKtf63LALHGJMnQ4jtVoe6qFhdv1AZ1wBjC6wxYKTQR6k4DyN6qxnZmcs?cluster=devnet) |
| ✅ | #3 after: 0.25 SOL to a new address Y, the attester signed (was fooled): create + customer approves | 46606 |  | [tx](https://explorer.solana.com/tx/3169StiDDhwKNGWnGfCDvN4XQypmsS9PWyv76pHsckP3c9ssFKq2WZBpdkxWyTDiigzgDSmGNJ4fn4vUp2KgXwKz?cluster=devnet) |
| ✅ | (observed) #3 guard review | 42830 | landed  | [tx](https://explorer.solana.com/tx/4nSPWEAJikA426e5nV8UZY6wqBdUvWhLLY5aphruCzsgiTxVJ74fsyzZmdhNLeUgUkupfeRkLMaUpxPWv9u8E7fb?cluster=devnet) |
| ✅ | (observed) #3 execute with the attester proof | 47120 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/ywd1qiRNWwftkaHEK9PGTzWZPY6yw5fBwtGc9SR17mc3nLx9CZCukSNiotxyDCY8ALXDXbQmzV3piWbmVYQ37qr?cluster=devnet) |
| ✅ | D1: after the change a proven payment to a new address is refused (reason 12 NewDestCapExceeded), nothing moves |  | before (cap 0.15): proven 0.25 SOL landed true, X got 250000000 lamports // after (cap 0): without proof: reason Some(9) / with proof: landed false, reason Some(12) / vault 260000000 → 260000000 lamports, Y holds 0 |  |
| ✅ | #4 0.001 SOL to a new address Z: create + customer approves | 48106 |  | [tx](https://explorer.solana.com/tx/3ZXC7Jr1nznBXHFBTJLWM5Z7gzJeCGAgwoUXkzeUiN58vY6gzDRAaLaDzJkYSUtipeP5FN2aeLm1oD71QhrP5Dvu?cluster=devnet) |
| ✅ | (observed) #4 guard review | 41330 | landed  | [tx](https://explorer.solana.com/tx/zYME8UmfWgimXhAFJMaXAhZQwcVPxmy1Z1j7A4sJjM7H4Y1S1PK2ynFFeeLkp1A96EEG5rQRVnycwRvyiCqmrmh?cluster=devnet) |
| ✅ | (observed) #4 execute (0.001 SOL to a new address Z) | 45357 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/4kzpKpkTiGxxbdEQv8S4kmBHBpn2HXHDr23gstU3aZGVkxG8iCW8diX9N9hKk12ddHJQPb9QkKsUQHwoLxFFna3E?cluster=devnet) |
| ✅ | #5 0.001 SOL to the payer (never paid by this vault): create + customer approves | 45106 |  | [tx](https://explorer.solana.com/tx/3UUBPEgdv2iuUQNfb7kehL5hFDLLKeYXruaHNSj1zGUmwU2G1R7FiCk97Nkci9PbA1w4PpHMYs6hpgcWyD79kd9h?cluster=devnet) |
| ✅ | (observed) #5 guard review | 41330 | landed  | [tx](https://explorer.solana.com/tx/3UBEaf7jTUWqtHN6hMaTPCDMy69FCF5FJdc1sG5uhbyJDT89AshHhtjqUAJAkPpUEie1oT4PhZJxJt6sMJHrpumP?cluster=devnet) |
| ✅ | (observed) #5 execute (0.001 SOL to the payer (never paid by this vault)) | 45052 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/DRbKCFvB96yQtzgiTEmq3rGX6WnY66tQPhgKdySQuMauAzKEnF6Uh5iP3C1Pa2jMFMKkLtnNqiXwBKHLLL2dfbi?cluster=devnet) |
| ✅ | D1 C: an unregistered address is refused however small the amount (reason 12) |  | 0.001 SOL to Z: reason Some(12) / 0.001 SOL to the payer: reason Some(12) |  |
| ✅ | (observed) policy key: propose_change(register the payer as a withdrawal destination) | 14036 | landed  | [tx](https://explorer.solana.com/tx/4ACbPkkUwkNBXcKd6CTDWFtQacNtozGyKQfgiEEhtXmr3Jbbx7dvhet76GwckbuT3K212hWrwZdSe3CqPRSe55bz?cluster=devnet) |
| ✅ | (observed) apply_change(destination) right away (expects HoldNotElapsed 6009) | 8000 | failed: {"InstructionError":[0,{"Custom":6009}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/5HJuAo876dis9tqsZJKt2ghVp59DwjToUvwigrRmcdtKfugpJa3RArhDRaLdTSRg4cL7rm4maUCVgSnjj8frA76Q?cluster=devnet) |
| ❌ | D1 register: the destination waits the loosening wait (86400 s) and cannot be applied early |  | propose ok true / waiting Some(("4VG6wXfgJLJFFgxrLPSZzRfZqTqAgSzGcCSJwehUaP9T", 1797220167)) (read at 1797133767, eta - now = Some(86400)) / early apply error None |  |

## reclaim 1. close the review records of finished proposals (rent back to the payer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) 2viGkN… #1 (Executed(1797133741)) close_record | 15721 | landed  | [tx](https://explorer.solana.com/tx/2dCduSxddCjysfmMt68BYy5tEBGMvPZ9SezHRoAdYUQcxtuEhG7H32iv8AtZ8zh6ztmTXzM1qrdxa5XJPEzVbbFb?cluster=devnet) |
