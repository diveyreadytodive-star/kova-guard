# KOVA 12-13 address book scenes D1-D2 — devnet dev-74kJ — 개발 모드(대기 단축)

chain: devnet · steps 59 · pass 59 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [] payer balance at start 16.362 SOL
- [] deployed guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX programdata bytes after the 45-byte header: sha256 9b6cb58d9709f7c0
- [D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0] multisig 2oV1c1sgQAX5XzuumYCDn7EJuJEpXyvSWD4h6wwYRFvb / vault 7Xb8vaQfuMmmdmW8LtTdpo62pkXrm1eUXV52Lyrjzidk / guard PDA 6acgf8c2XP6S48SSab7xedu3T33zUYhWKViUvARDMm9e
- [D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0] #1 before: 0.25 SOL to a new address X with the attester proof (cap 0.15): after review Approved(1797134029)
- [D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0] #2 after: 0.25 SOL to a new address Y without proof: after review Approved(1797134037)
- [D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0] #4 0.001 SOL to a new address Z: after review Approved(1797134049)
- [D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0] #5 0.001 SOL to the payer (never paid by this vault): after review Approved(1797134053)
- [D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0] #6 0.24 SOL back to the registered payer: after review Approved(1797134188)
- [D2. address book: register a destination (wait, cancel, apply), then pay it; other addresses stay refused] multisig H1MwwtAghz6xsJxESWA3EwMdrB9xhM4nrxBH2cho1MDJ / vault Gj44DNSRiJGB3sjxcbayFLkxVF3tdqH4DbMH6PunWEiW / guard PDA MvJzYVWWqaKVWTghbtnefXD7iUWuq4YGP7mvAJmcXr5
- [D2. address book: register a destination (wait, cancel, apply), then pay it; other addresses stay refused] #1 0.01 SOL to the payer while its registration waits: after review Approved(1797134209)
- [D2. address book: register a destination (wait, cancel, apply), then pay it; other addresses stay refused] #2 0.05 SOL to the registered payer: after review Approved(1797134342)
- [D2. address book: register a destination (wait, cancel, apply), then pay it; other addresses stay refused] #3 0.25 SOL to the registered payer with the attester proof: after review Approved(1797134347)
- [D2. address book: register a destination (wait, cancel, apply), then pay it; other addresses stay refused] #4 0.001 SOL to an unregistered address: after review Approved(1797134352)
- [reclaim 1. close the review records of finished proposals (rent back to the payer)] reclaim: 4 records closed, rent 3110600 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim: config + book rent 0 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim total: payer 16287412207 → 16290502807 lamports (+3090600 lamports, fees included)
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] payer balance at the end 16.291 SOL

## D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 23338 |  | [tx](https://explorer.solana.com/tx/3tCS9NNmuM92SBDaN4VGFZhqn6UAMPc4rqg7vegKJpYxv4ebHoVeKFrfG4enjmkZBU7TgCmxmL8ZvM7j2LhAk5Nr?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 30680 |  | [tx](https://explorer.solana.com/tx/4HJP5NWDVXZTAmzyQK79tB8BPqGPU5dCqdWHrfFXj5PbuJ8CEEDAvmuHsJr6vpAcyqbq4vLofvxZeDgChEqES1Ec?cluster=devnet) |
| ✅ | #1 before: 0.25 SOL to a new address X with the attester proof (cap 0.15): create + customer approves | 54106 |  | [tx](https://explorer.solana.com/tx/3kGZRjgZQs6D9a2LR6jiSb4XDjQ86aTGYgpmJL75Jftix6MdAJ3hcvDNc3hoz3wNNwksxMYjggQAk6SZgjeWvVSy?cluster=devnet) |
| ✅ | (observed) #1 guard review | 41328 | landed  | [tx](https://explorer.solana.com/tx/JUoqE2n5A2mgWkGwLjQcCxje59prLdaorZ4eqXaxXpAJtDFStJYPhwFmvZKhffDi7uv4kmwgXoHyYx8doTbWrbA?cluster=devnet) |
| ✅ | (observed) #1 execute with the attester proof (before: 0.25 SOL to a new address X with the attester proof (cap 0.15)) | 82349 | landed  | [tx](https://explorer.solana.com/tx/Py4s4C9RpuVHKAABMW7ZvW95Su1Jqhegv5DYytgPNw8SDLP6QNjDUQXia6AP5P3aiZfzWJANA7zAsHi7jd3mTVD?cluster=devnet) |
| ✅ | (observed) AovRRY… hands 0.25 SOL back to the payer | 150 | landed  | [tx](https://explorer.solana.com/tx/4veRzk5YSUrswuCHrXm4rWX7G4GpwRHj98FwTigVADe3hfdo41JBjLSg2Gv4kbYAYtTfE3riirJztxFvcV127TJ2?cluster=devnet) |
| ✅ | (observed) policy key: set_policy(new-destination cap 0) | 14693 | landed  | [tx](https://explorer.solana.com/tx/gFCL93YYyDJYqtTaj5c3rtVBMqV737ongcBi7rLVPf886DubboWC8TKgCqJ9Prd49MFEam1yAMguDRBtvhe94rj?cluster=devnet) |
| ✅ | D1: new-destination cap 0 is a tightening and applies at once |  | set_policy ok true / cap now Some(0) / waiting policy Some(false) |  |
| ✅ | #2 after: 0.25 SOL to a new address Y without proof: create + customer approves | 49606 |  | [tx](https://explorer.solana.com/tx/42dA7sb6Yts8M7ZJCcdyXVcCtUAcGuHRvUvvzttei725q4HqmuxqzJ53JydLQsDEVRDTJBmySySJY2SG3GH43odj?cluster=devnet) |
| ✅ | (observed) #2 guard review | 45828 | landed  | [tx](https://explorer.solana.com/tx/k1fnLAidvZ4J9jwoUt3QyE5yCUWH9Mp8mjHxnomgtFZb7wzaxjWtgG68pBkkmoLbq7q3VTCwBvbd92gBfe3xMbp?cluster=devnet) |
| ✅ | (observed) #2 execute (after: 0.25 SOL to a new address Y without proof) | 44657 | landed kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/3C6397rf1Q1B5Li5vd61uMUfRzdFvoTpSph8py8n6cXofj4vWydRX6PGJ5yC8kAxkuczcwwui3mkdHreWCVaAqY6?cluster=devnet) |
| ✅ | #3 after: 0.25 SOL to a new address Y, the attester signed (was fooled): create + customer approves | 52606 |  | [tx](https://explorer.solana.com/tx/645ELPcEp1ynyPXF7SWCSEUkNW8kwwqYXVkXFPcHVSzauS6czemB9egEX62bkNkmxGz3Fx5mAMKudQTAR943RdKj?cluster=devnet) |
| ✅ | (observed) #3 guard review | 42828 | landed  | [tx](https://explorer.solana.com/tx/47WjPEHAnpin4SrkuP8XhJfoVZvr8HSskyNKviH3Kbhm39zHctUYBAnyVmASDQhaQgWyHfq7LJdE5xkofPrwsY77?cluster=devnet) |
| ✅ | (observed) #3 execute with the attester proof | 47431 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/kfJXHJVRXHqghct8RcrTHJSNoJPUzfQFDEFQNaCqjV9qYMQTHuBQiLaxtUAWzrGufwvUacNUdRTTvXvR9DpNay3?cluster=devnet) |
| ✅ | D1: after the change a proven payment to a new address is refused (reason 12 NewDestCapExceeded), nothing moves |  | before (cap 0.15): proven 0.25 SOL landed true, X got 250000000 lamports // after (cap 0): without proof: reason Some(9) / with proof: landed false, reason Some(12) / vault 260000000 → 260000000 lamports, Y holds 0 |  |
| ✅ | #4 0.001 SOL to a new address Z: create + customer approves | 54106 |  | [tx](https://explorer.solana.com/tx/2aneWpbRtutDdV2fsBD84mXp2ftGorHTBDehy2uFNcipBDADdMTsg3RDXYYzkAnFJeMsY2hm85QhYJpNrx5yMuQc?cluster=devnet) |
| ✅ | (observed) #4 guard review | 44328 | landed  | [tx](https://explorer.solana.com/tx/32EmSSsaZD2YKxQLHyMQMMcMiZPTHdRN6y1yeXzYFQHBxLsrCDtDRPWqRMcs2BQZxrGNYdxH3iB8nKtx3Ms4UEen?cluster=devnet) |
| ✅ | (observed) #4 execute (0.001 SOL to a new address Z) | 45315 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/2SQBMbBjNAea8mKwq6kgSFA2A9zkHRMxZuBaRMdbjrkMj9ZLjMeX1tiqYjaNq386aj3ECgNYXXgsie2K4b22ms7L?cluster=devnet) |
| ✅ | #5 0.001 SOL to the payer (never paid by this vault): create + customer approves | 52606 |  | [tx](https://explorer.solana.com/tx/2hKKXHtpgocTBXXudUS1yDsRKx1WAzBGmv5tLrcPEHen1X4ywQa4zbVFUR9rFne5KwknE4xPwxbXUn25eWkLpsg5?cluster=devnet) |
| ✅ | (observed) #5 guard review | 42828 | landed  | [tx](https://explorer.solana.com/tx/epTA2ZrMkZ3VfoUrSBZNPT51ixXkfcRgLj8SZqScg9veuFhCaVG1RkexUpjdpwpM5uFzqvoFTJhUnSfkKfHF9kt?cluster=devnet) |
| ✅ | (observed) #5 execute (0.001 SOL to the payer (never paid by this vault)) | 45053 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/3bh7o3yrkC4bZSPwaWHhsMqr7rCuP8BKHBJeRCF77Wa4961whnF3faJKPqDbmenqUsZd7kwF9CzmAMv51ZbRuiwc?cluster=devnet) |
| ✅ | D1 C: an unregistered address is refused however small the amount (reason 12) |  | 0.001 SOL to Z: reason Some(12) / 0.001 SOL to the payer: reason Some(12) |  |
| ✅ | (observed) policy key: propose_change(register the payer as a withdrawal destination) | 14036 | landed  | [tx](https://explorer.solana.com/tx/4XUdXkwMXeLefj51QeN5C2jTF5gmDiUDPamaTEvciaWBRvkeKoDN95fNo55FyWerM54ZHmhDfpjpc6ybHopqt3c2?cluster=devnet) |
| ✅ | (observed) apply_change(destination) right away (expects HoldNotElapsed 6009) | 8000 | failed: {"InstructionError":[0,{"Custom":6009}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/66zujZRdeGWuYgS3SwABB2M7BRvY3zUCQxBKFPN84hJnfYGc6nDuTJFaddXLjycp9o4WqwDZ7FbFDfTGVd4q4VMv?cluster=devnet) |
| ✅ | D1 register: the destination waits the loosening wait (120 s) and cannot be applied early |  | propose ok true / waiting Some(("4VG6wXfgJLJFFgxrLPSZzRfZqTqAgSzGcCSJwehUaP9T", 1797134177)) (read at 1797134056, eta - now = Some(121)) / early apply error Some(6009) |  |
| ✅ | (observed) apply_change(destination) after the wait (anyone) | 27035 | landed  | [tx](https://explorer.solana.com/tx/3JFagBg54c9wqNyvDrDuHjsjQGDdeDJbq9AFgcJPkUoeL2uvu9EWaV8f3SjaDQ1C8qELXX4K8LJrBmVGqxx99nX2?cluster=devnet) |
| ✅ | #6 0.24 SOL back to the registered payer: create + customer approves | 54106 |  | [tx](https://explorer.solana.com/tx/rsT5p9WbtdLknYYfhR6jXGTzntfszK6vD112A7HoWoqEzoB29zpNYtzcVr4fz8XvxZMw5yqXXn4wcMbyBK9nZB1?cluster=devnet) |
| ✅ | (observed) #6 guard review | 42828 | landed  | [tx](https://explorer.solana.com/tx/2NZuXeXXZ69oDNcMxbAqwGjZtqwycfgrgQmqyV8vZdNSV5pcYWXkpJeZSocYkEN5UHTwWp4CZ1aKt1GAkQy5ohfc?cluster=devnet) |
| ✅ | (observed) #6 execute with the attester proof (0.24 SOL back to the registered payer) | 58948 | landed  | [tx](https://explorer.solana.com/tx/4fmYtgTMYHxVGzRyd3bLaY4qJxgwutTged5vAYKV2qJoQgRw9JCSoAPjjyq7bPtNKng8c6MPaYNMa4TDEjd47raH?cluster=devnet) |
| ✅ | D1 register: after the wait the payer is registered and this vault pays it back |  | apply ok true / payment landed true (reason None) / payer 16075165907 → 16312460332 lamports |  |

## D2. address book: register a destination (wait, cancel, apply), then pay it; other addresses stay refused

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/21s6zcELq9jEzP86QpzBHDdySRB37T25QUDrFe8ykEhPk6FmPWoQFa64S48MoM7FiR8jFF6QYDNW9rdM7S3vYLy8?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 29180 |  | [tx](https://explorer.solana.com/tx/rWVx8w4LvGHAR7Z2SHVz5WvcAA1m5H6MQJCQmAE4H7cSSpCa8hUJmp4Y1pKrq1s7qzThY7uKAnDGFZ5f6LoaZBa?cluster=devnet) |
| ✅ | (observed) policy key: propose_change(register Y) | 14036 | landed  | [tx](https://explorer.solana.com/tx/QW49w4xBSPCPPDnvXSEW4MWSaPoG93KkMG7n2UpfYSprfTW3oDCupRNpEF5gRt8g9ajc7FmMugw5F9s7sXgs7tT?cluster=devnet) |
| ✅ | (observed) propose_change(add a protocol) while Y waits (expects PendingSlotBusy 6027) | 8371 | failed: {"InstructionError":[0,{"Custom":6027}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x178b | [tx](https://explorer.solana.com/tx/3q6f6kAsqMRUWww7Gw2o5Cj8ULCiBpVybj6j7SLTpK4L8J8xx1hxtNc6CVQ4EuP93doKNwcZiKtk1qxwYC8Df1yD?cluster=devnet) |
| ✅ | (observed) policy key: cancel_change(destination) | 12909 | landed  | [tx](https://explorer.solana.com/tx/Uep4PfhWzL5qCbvLB21UHWtHfGoGLbhsAFEBeCG8uGeAxPqy8iJvzYmqVD5xE5a27nyu7T7RXR7u5QwUWKqhFHw?cluster=devnet) |
| ✅ | (observed) apply_change(destination) after the cancel (expects NoPending) | 7487 | failed: {"InstructionError":[0,{"Custom":6008}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1778 | [tx](https://explorer.solana.com/tx/2TAHCZh7LtDzdfKHCUmBTJG2grUynsxsKi4T61KLi9ZfTkKzCK68btZQg967cRL7XgUtcTAKhhreCUs2gySDuAu1?cluster=devnet) |
| ✅ | D2 cancel: a waiting destination is cancelled by the policy key and cannot be applied; it holds the slot meanwhile |  | propose ok true / waiting Y true / protocol meanwhile error Some(6027) / cancel ok true / waiting after cancel false / apply after cancel error Some(6008) |  |
| ✅ | (observed) policy key: propose_change(register the payer) | 14036 | landed  | [tx](https://explorer.solana.com/tx/3aF3c2mD6p3JNdKk6WD5DudMdeejfoPSCnk69VKkcSn5PXYVUNp2cY1bV1XZ8ZyeVt3Twijh82kFsV5WMPCZyRVv?cluster=devnet) |
| ✅ | (observed) apply_change(destination) right away (expects HoldNotElapsed 6009) | 8000 | failed: {"InstructionError":[0,{"Custom":6009}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/4ez5QuMGkQUVHFcD3oUrTr2Kx291d46a2pP4bUCPCYHY7MH6zC3U3daWQgXXWwj83zwFUFSrmKFDAWpjppRyZ6aW?cluster=devnet) |
| ✅ | #1 0.01 SOL to the payer while its registration waits: create + customer approves | 45106 |  | [tx](https://explorer.solana.com/tx/24AN7nxb4fFEn4uEqy33uscthsWzMFVeYMhHMi8ubHpxRBhqy774jyebfihnxJLrg6tbRLoJ7uYgP9vtU3bHfo7A?cluster=devnet) |
| ✅ | (observed) #1 guard review | 41899 | landed  | [tx](https://explorer.solana.com/tx/666uZAjpoj57a6J8awjKEMbwji7PKuJboddTvfTfkLKaVUtt7H1KdrfAgGsJ1QSsnb2iE9zei1vMMhyWWdKrNRRY?cluster=devnet) |
| ✅ | (observed) #1 execute (0.01 SOL to the payer while its registration waits) | 45467 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/4Af9Pfk1P99VvfS5LHTrNvQa6sVwVHCXBqVBX8fjWkPPGjB78EoB16WDG8SCbrkGyvrnTqjLbdbxUGGtPK6zZKL1?cluster=devnet) |
| ✅ | (observed) apply_change(destination) without the book account (expects BookMismatch 6028) | 7935 | failed: {"InstructionError":[0,{"Custom":6028}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x178c | [tx](https://explorer.solana.com/tx/cQNjNtgAuZGQZkMDE9TcKadxnui73KC5xmdyKREmhokhs6PqDxxgv6uPhHURCTeZrynrK6Mtkh6Vbv8cGbD9x4e?cluster=devnet) |
| ✅ | (observed) apply_change(destination) with the book (anyone) | 27035 | landed  | [tx](https://explorer.solana.com/tx/4uSeEPHBy5TL4Y6GqYtg9YxJh53DBVbkJtF3vAZP6BqemZNYLEyYTj39ijrN9AqD2U3pgLHGbec24g9zumWn4JnJ?cluster=devnet) |
| ✅ | D2 apply: after the wait (120 s) anyone applies it; the payer is a known SOL destination at once |  | propose ok true / eta - now Some(124) / early error Some(6009) / payment while waiting reason Some(12) / without book error Some(6028) / apply ok true / book entry (time, kind) Some((0, 1)) |  |
| ✅ | #2 0.05 SOL to the registered payer: create + customer approves | 48106 |  | [tx](https://explorer.solana.com/tx/55k7Wfx7Ptqcb8Ppi7CUMMT3JZuZDG6CU6DH141zgNFvUTS8wMDSjsdAqM4yvZUm73pMnE4VtX2bTytAVY8py44W?cluster=devnet) |
| ✅ | (observed) #2 guard review | 41330 | landed  | [tx](https://explorer.solana.com/tx/4JsJFwccnX7gPMoCvnFAvqbpfeGWejP7ZQoYAbK5DE2q4xM8tWAMK4cDpcLSg3vAzE9AEupJTuJfGaZ4ejpcinbA?cluster=devnet) |
| ✅ | (observed) #2 execute (0.05 SOL to the registered payer) | 56755 | landed  | [tx](https://explorer.solana.com/tx/4VLfsu1mnzcXohDv7KANoUDL9uQFL4wZcFqWPusKuY4d6mkNDDtAsmaJ9eahMeMEe3xGRaGDe6dfdBG634n3y7Zx?cluster=devnet) |
| ✅ | #3 0.25 SOL to the registered payer with the attester proof: create + customer approves | 49606 |  | [tx](https://explorer.solana.com/tx/5XwFbkVXqYUuqaCVkLCt2R2YXdQCuj7hTHTkfyiV6QuqmRcwDMyn9a5UNqQfszZFRjhEVq1JPRHgV43uX2VQSpZJ?cluster=devnet) |
| ✅ | (observed) #3 guard review | 42830 | landed  | [tx](https://explorer.solana.com/tx/24Cz3ERDaMgqTj93A66y8eBxFNVNYtTWxVqZL2341BTzbnZCTTVqBNyRUUjgMCsZxwwoE97RxtNVN6B3bZsgKx8x?cluster=devnet) |
| ✅ | (observed) #3 execute with the attester proof (0.25 SOL to the registered payer with the attester proof) | 58926 | landed  | [tx](https://explorer.solana.com/tx/i9gWgtZmZBoLDYSRf3dZ7Lp75kx7gv85HmAhEb2kqys3bc8G1AbYPfMzceq2RaajopttPdiJwJFdUmp4NNarj7p?cluster=devnet) |
| ✅ | #4 0.001 SOL to an unregistered address: create + customer approves | 46606 |  | [tx](https://explorer.solana.com/tx/5kfqHYXqFUbFgXfCKvZJGCZHdLSBfSTvQVCv3EmBKaUCP6pfuaEgCUzNh2kBbhhgA8tKLeGnUsEKWMbf7rXhzDkm?cluster=devnet) |
| ✅ | (observed) #4 guard review | 41330 | landed  | [tx](https://explorer.solana.com/tx/3f8EXf1LApvng4RRFtD5Du2Dcfp3GHsUstgg7E3A5ghuSorCR5196V25JuyXU9ZcWJvrjSUvkKcmiLeoW4tZrV6k?cluster=devnet) |
| ✅ | (observed) #4 execute (0.001 SOL to an unregistered address) | 45350 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/C6Xix7ZWyATT35U58mLMmTTGkjwE1iVXoQxVnoP4oFV7XcxuC2muZqgY81Dr8xVdQGmrVaqpgDLkvTSYwmepmfH?cluster=devnet) |
| ✅ | D2 pay: the registered destination is paid (proof rules unchanged); an unregistered one is still refused |  | 0.05 SOL landed true / unregistered 0.001 SOL reason Some(12) / 0.25 SOL with proof landed true / payer balance 15995518932 → 16287412207 lamports (fees of this run included) |  |

## reclaim 1. close the review records of finished proposals (rent back to the payer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) FcGrRR… #1 (Executed(1797134031)) close_record | 17032 | landed  | [tx](https://explorer.solana.com/tx/7NoZvL8fBdECErVVRDC4ajsYNxwMERCApNEG2AngY349jYNrVsG1aUFZTcMLB6s63xQpXxZC8W72VPPqNq4kE1A?cluster=devnet) |
| ✅ | (observed) FcGrRR… #6 (Executed(1797134190)) close_record | 15532 | landed  | [tx](https://explorer.solana.com/tx/5ikcqXC4mHWtW38BwMNJT64xZdgYN1jSKXb1s7xq42S4ShQnFJWSimhSK66tRPrvBzFMXjDdaLgz1joiNENYZ1dF?cluster=devnet) |
| ✅ | (observed) RNuBc4… #2 (Executed(1797134344)) close_record | 17032 | landed  | [tx](https://explorer.solana.com/tx/5q8gx6GaKCPTXbHSCVoTcHVfM78q4vnyuhBRpwfYJtPc8T7fBxeLze5KRYRVgDZBzkbviicZdbaENjBCBSrp94Vv?cluster=devnet) |
| ✅ | (observed) RNuBc4… #3 (Executed(1797134349)) close_record | 15532 | landed  | [tx](https://explorer.solana.com/tx/2ZyfyjzbC6eqkAa6biEuDferUVJn2qaeBoVsjT2sascji6TGHm2brqqJgmFtyM9PkyA9P71UhkH5jvkJTHJp6c8j?cluster=devnet) |
