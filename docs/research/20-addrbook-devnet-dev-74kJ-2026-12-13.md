# KOVA 12-13 address book scenes D1-D2 — devnet dev-74kJ — 개발 모드(대기 단축)

chain: devnet · steps 53 · pass 50 · fail 3

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [] payer balance at start 16.671 SOL
- [] deployed guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX programdata bytes after the 45-byte header: sha256 9b6cb58d9709f7c0
- [D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0] multisig 3TiX7E7LfMU2NE3U4hqZ8ZxDsPnna2KVPjTU3g5x3k5R / vault GTPYoHioNrjw8NJXmfGuseVkNS2nZ9aMRg7piSEAwukb / guard PDA 5YrWzeTgYWS1mNo7AuYC7omybC55Ryumi1HvaeDZLb5f
- [D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0] #1 before: 0.25 SOL to a new address X with the attester proof (cap 0.15): after review Approved(1797133781)
- [D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0] #2 after: 0.25 SOL to a new address Y without proof: after review Approved(1797133790)
- [D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0] #4 0.001 SOL to a new address Z: after review Approved(1797133800)
- [D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0] #5 0.001 SOL to the payer (never paid by this vault): after review Approved(1797133805)
- [D2. address book: register a destination (wait, cancel, apply), then pay it; other addresses stay refused] multisig 6cdjc3pdbyxC2bJ4UpTPiJDVdcdzbWwMvbwFEkRX339b / vault 3mKA1E2ks7Nb6GzX2A2zpzqF7jJYQUoqQ6LrDSH9eCYF / guard PDA 8RjMn4sNR1x6RddmkhtSZacqKySb4wd1K46dHWgLgrUV
- [D2. address book: register a destination (wait, cancel, apply), then pay it; other addresses stay refused] #1 0.01 SOL to the payer while its registration waits: after review Approved(1797133826)
- [D2. address book: register a destination (wait, cancel, apply), then pay it; other addresses stay refused] #2 0.05 SOL to the registered payer: after review Approved(1797133959)
- [D2. address book: register a destination (wait, cancel, apply), then pay it; other addresses stay refused] #3 0.25 SOL to the registered payer with the attester proof: after review Approved(1797133964)
- [D2. address book: register a destination (wait, cancel, apply), then pay it; other addresses stay refused] #4 0.001 SOL to an unregistered address: after review Approved(1797133969)
- [reclaim 1. close the review records of finished proposals (rent back to the payer)] reclaim: 3 records closed, rent 2332950 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim: config + book rent 0 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim total: payer 16359581657 → 16361899607 lamports (+2317950 lamports, fees included)
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] payer balance at the end 16.362 SOL

## D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  | [tx](https://explorer.solana.com/tx/oodNSZLUBDxduVZSAJd83cxBgu9k5PTpM3Mxi6r7FtvajJ54aoR96i9srmsnXgoZgXPzTECCxJjHVExewquNRvW?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27681 |  | [tx](https://explorer.solana.com/tx/4kBArwHVsFSG1MDz3gJXaSwKzgiePApsqvisu481s5NZ8jiDCsiwTsNEW7s75oeDk5Kznr1BqNFxxFQTanTot7wV?cluster=devnet) |
| ✅ | #1 before: 0.25 SOL to a new address X with the attester proof (cap 0.15): create + customer approves | 45286 |  | [tx](https://explorer.solana.com/tx/4SyCkiU3dcdDRZ26EmuqZ2uQDfzibsyQ9VGyFUM8L1ab4BwicqcmsRANoCPA1i5uhmcRCfm4Ecpd8hPoE1ismFug?cluster=devnet) |
| ✅ | (observed) #1 guard review | 41217 | landed  | [tx](https://explorer.solana.com/tx/inv3pJgaPUfgbyuKnv2pVohyX1ESQBmmQXyijoZhoxWPWaV9bFonaCiW8Naf2dVRKMjZ3iVAeshAR17ZFKSYBR8?cluster=devnet) |
| ✅ | (observed) #1 execute with the attester proof (before: 0.25 SOL to a new address X with the attester proof (cap 0.15)) | 82177 | landed  | [tx](https://explorer.solana.com/tx/2F7f2WBdwcVkiesnykdY1RGhpqpspc5FLNvvArEYSvqJ9MZpw63RuNdHefUaEztf3Q5Ckx1edNMDcCrWoe6YxTR7?cluster=devnet) |
| ✅ | (observed) 6whNnq… hands 0.25 SOL back to the payer | 150 | landed  | [tx](https://explorer.solana.com/tx/2saRSmtLJzFL69yHSWf25Hh3buqJ9ExUZJZqYCy1DqnVi2VDrsHbnndNVi4VsjtnUBke6BBpmYoFPcoo62SwjzMd?cluster=devnet) |
| ✅ | (observed) policy key: set_policy(new-destination cap 0) | 14693 | landed  | [tx](https://explorer.solana.com/tx/3CVexwKG2nN9PdfS4GM7HiEGCDviNsnpf7AUyv6LhPCFTnfHM3sNghssYKRvEbkH7XPwn28Svwo3XWJGobTS8Git?cluster=devnet) |
| ✅ | D1: new-destination cap 0 is a tightening and applies at once |  | set_policy ok true / cap now Some(0) / waiting policy Some(false) |  |
| ✅ | #2 after: 0.25 SOL to a new address Y without proof: create + customer approves | 45286 |  | [tx](https://explorer.solana.com/tx/T5pfqLx89dmihruJEAfnz6i542nu3GZnzZ5rDfY1xxpX2aQ7WjfufpWBbYVz8j4rmKLSWuoxmt4yPihZmQX9CTP?cluster=devnet) |
| ✅ | (observed) #2 guard review | 42717 | landed  | [tx](https://explorer.solana.com/tx/2CoCPmmkAnE77wXTJbauY9Ac6f5TQ1YmtRPUMN2oA53vGyi98R86vi9K9ujZHHCSEKkLqNxbiGmQW5FeABBjGT1h?cluster=devnet) |
| ✅ | (observed) #2 execute (after: 0.25 SOL to a new address Y without proof) | 44615 | landed kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/2ziDGJ9nNdKip2AQmoTe51CSwpz5ZmnN6d7SRu1qN1XqHbrjd5YBp3AfMB1XfMjpy3ZpEYKec6wiakadeUNh7Bfw?cluster=devnet) |
| ✅ | #3 after: 0.25 SOL to a new address Y, the attester signed (was fooled): create + customer approves | 51286 |  | [tx](https://explorer.solana.com/tx/3CZTukTw1RA3DgZVHVsVP41gMbEwaesR4t9XNhchp1FwsPeDKq1yUMb5jGqoCRsNpnuPdyurKDEWYFLfQnYvh8sD?cluster=devnet) |
| ✅ | (observed) #3 guard review | 42717 | landed  | [tx](https://explorer.solana.com/tx/5v6J3Z1RLKgyrNuTHJfRbTH21v5MSZncBKKLa2LGPCxPZLE1iDjuGmqzENH7P8Zaz3BH6yJFqNpX4wAeqoUvvAHt?cluster=devnet) |
| ✅ | (observed) #3 execute with the attester proof | 47389 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/b9NDPTVkUdx66w8qexkxsbnfwKEjpf4eh8GWnoNfatvjRSHqP7RRRicvWJaQmYozPWQeDHa3gF1omF5MVuWKBGQ?cluster=devnet) |
| ✅ | D1: after the change a proven payment to a new address is refused (reason 12 NewDestCapExceeded), nothing moves |  | before (cap 0.15): proven 0.25 SOL landed true, X got 250000000 lamports // after (cap 0): without proof: reason Some(9) / with proof: landed false, reason Some(12) / vault 260000000 → 260000000 lamports, Y holds 0 |  |
| ✅ | #4 0.001 SOL to a new address Z: create + customer approves | 46786 |  | [tx](https://explorer.solana.com/tx/4AHPQCS5awKegWQcXdWbzrk1nvffxLwDrqG8xFMfNNNQWvUo8UZ9Fv8iCAniKgsp86bBgVAw1nY68ZG3HpDbyw2J?cluster=devnet) |
| ✅ | (observed) #4 guard review | 42717 | landed  | [tx](https://explorer.solana.com/tx/3xawEdD3C9kys97pqkRwj8obUqXCSN1KzoZEi5KkShh2QPjqk9bPNEsPmtDniCFdemRuPk2qTsXsccKbS1YEXpER?cluster=devnet) |
| ✅ | (observed) #4 execute (0.001 SOL to a new address Z) | 45329 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/5NxbKpm3FFLFz6VUBecbakYk5WQVX5PbThQnRdvGVCzh6EHWy2tNdrxWxTpcqdCB8B4XPj78xEcHbSeK9oh6d5v2?cluster=devnet) |
| ✅ | #5 0.001 SOL to the payer (never paid by this vault): create + customer approves | 49786 |  | [tx](https://explorer.solana.com/tx/5bqRaeYpj9WNx4WZdNmAgLsZoBL4kSFnVAZXhm4DAWK496sqnsB5ARXU9fqDMJd137jjPQVBcx6igoNfscMBN389?cluster=devnet) |
| ✅ | (observed) #5 guard review | 42717 | landed  | [tx](https://explorer.solana.com/tx/4RXtS4AfittTxbGVxoYXqFC3m1poU9rNFBXpFSezFNaFiBGMeRBnqwY9KBEssrkZDUadzsGDfKWhzswzksRHX7oD?cluster=devnet) |
| ✅ | (observed) #5 execute (0.001 SOL to the payer (never paid by this vault)) | 45053 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/52TnmG5cZjuVQ7egnDncUCN39rLZ2qR69NknCrsH1ynrYPQZidJDVtv7JRU2fmrohraxhaYAncSSsTgBrs7sJr81?cluster=devnet) |
| ✅ | D1 C: an unregistered address is refused however small the amount (reason 12) |  | 0.001 SOL to Z: reason Some(12) / 0.001 SOL to the payer: reason Some(12) |  |
| ✅ | (observed) policy key: propose_change(register the payer as a withdrawal destination) | 14036 | landed  | [tx](https://explorer.solana.com/tx/4sSV159Yf2CnESkCTuS794BChBXM2qaXrcz3x1kpJ9pygZPjMC6J98BrstDxHjAKcc5BrvPRUCdmv81L3nCEZxnr?cluster=devnet) |
| ✅ | (observed) apply_change(destination) right away (expects HoldNotElapsed 6009) | 8000 | failed: {"InstructionError":[0,{"Custom":6009}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/4EFRJzdKdz4adjyT83osfJAKhKLswDUDbEyqK2cnzyEDyprmB8ApQZSL8uNRAyido91U8qhT6rCTc7jd8aKYT24q?cluster=devnet) |
| ❌ | D1 register: the destination waits the loosening wait (120 s) and cannot be applied early |  | propose ok true / waiting Some(("4VG6wXfgJLJFFgxrLPSZzRfZqTqAgSzGcCSJwehUaP9T", 1797133928)) (read at 1797133807, eta - now = Some(121)) / early apply error None |  |

## D2. address book: register a destination (wait, cancel, apply), then pay it; other addresses stay refused

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/33eudorweMVD6JYtAiteM4zQbwXCEjWT5pSRy4jpzceNGKsRvG7KUH3kkSfYfQmEvZSpeLzho5jZQ9gCNFw4X2nQ?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27680 |  | [tx](https://explorer.solana.com/tx/5oiCo4SmJtxHDxNRRPNBeFuUAxQW5AP6NaRiKbLFCFkLhGnnSmQrYRGUgc54ZMxj5srT3XR2PpSTi5tVS9kHxBRr?cluster=devnet) |
| ✅ | (observed) policy key: propose_change(register Y) | 14036 | landed  | [tx](https://explorer.solana.com/tx/Fa5W8nVo212HYSFukcdHxpfC4JEmkx2QatHrkKxe45cctiKyXHgY5YBitwXR5nvGW6SQx24iyRuYke2cMyb8Fs1?cluster=devnet) |
| ✅ | (observed) propose_change(add a protocol) while Y waits (expects PendingSlotBusy 6027) | 8371 | failed: {"InstructionError":[0,{"Custom":6027}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x178b | [tx](https://explorer.solana.com/tx/RxzPuUmnfZMy9mDAcbfJKxyJTGriqbdAFr5eS7cuS2oTP8nwvvJ3mHiMQVNKENxC9Ggn5c937bPbomfy3zmmV2P?cluster=devnet) |
| ✅ | (observed) policy key: cancel_change(destination) | 12909 | landed  | [tx](https://explorer.solana.com/tx/3LJ5EWbEZ7ueNqXWmESXLRcFs9oCTjfASc8Z3vFV3yvEFjK4Ctj1gFakHh1KLwSWh1cQ1Xk28tFHwYaSixUFeecc?cluster=devnet) |
| ✅ | (observed) apply_change(destination) after the cancel (expects NoPending) | 7487 | failed: {"InstructionError":[0,{"Custom":6008}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1778 | [tx](https://explorer.solana.com/tx/4rhWsaDEsVyuz6oAn2UCXnRbnyHrG5McoQ1esv6ZYmoJe5UZPPAvN2vCQYwKrAdyXEKvrt3gc1SjL9wcoQcfwifx?cluster=devnet) |
| ❌ | D2 cancel: a waiting destination is cancelled by the policy key and cannot be applied; it holds the slot meanwhile |  | propose ok true / waiting Y true / protocol meanwhile error None / cancel ok true / waiting after cancel false / apply after cancel error None |  |
| ✅ | (observed) policy key: propose_change(register the payer) | 14036 | landed  | [tx](https://explorer.solana.com/tx/4PC9aXyQ4RyNcQChdABfJ2ZD24x9q8d79zAJbVVpfZCg2ALdyZtfeF9Axxbeh9s1vQ8QD6SC3X7UMLX4n3QdZUet?cluster=devnet) |
| ✅ | (observed) apply_change(destination) right away (expects HoldNotElapsed 6009) | 8000 | failed: {"InstructionError":[0,{"Custom":6009}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/5F255ifXf4DStPiViiKrWW1mQR96ony3woXB5pFwEcfuEExe3gqmkpiba45LmKLS2958wFPFnuaGLaySrH5LC6eH?cluster=devnet) |
| ✅ | #1 0.01 SOL to the payer while its registration waits: create + customer approves | 51106 |  | [tx](https://explorer.solana.com/tx/KyonBMooET2XCQ2rCmk3aSSZLMFjk5QEYPLNwy9M5GbUk34HNfBzYppNQzntJMGZcED6MSU1SveVksCkUvUbgEz?cluster=devnet) |
| ✅ | (observed) #1 guard review | 41897 | landed  | [tx](https://explorer.solana.com/tx/5UgXpdiZQ4WnrYAQZCmbabUN1UvJr1WkP4axjL7QUkyN61FpUdhRB3V1UtZ6iowg27bzT57wdNt7BTz6P3QRtBc?cluster=devnet) |
| ✅ | (observed) #1 execute (0.01 SOL to the payer while its registration waits) | 45467 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/2fq3ZYbAEZd2bYYduaw6MJwyVQZpAvYENtkynZ6JR4fEFYnD72x4jvsJivxiue6LTHvxt6NcXP1ubYLq41mktYJi?cluster=devnet) |
| ✅ | (observed) apply_change(destination) without the book account (expects BookMismatch 6028) | 7935 | failed: {"InstructionError":[0,{"Custom":6028}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x178c | [tx](https://explorer.solana.com/tx/52zWty9EQ9JN2RJ8LtvmPD3D39U9dEbE8P36JDABzvGtRCwKrus2BwThBC2PhqVAGkyo7wjb2eN1mffqxUaUFJgD?cluster=devnet) |
| ✅ | (observed) apply_change(destination) with the book (anyone) | 27035 | landed  | [tx](https://explorer.solana.com/tx/5hAh1NkhKGkLXXZAQVc6YTQBoi3JeTmm4WkD6s5LBJ6iqFgnda5dzWbthh69CDoReBuqKWviayzhTJ2pWTgs9xaF?cluster=devnet) |
| ❌ | D2 apply: after the wait (120 s) anyone applies it; the payer is a known SOL destination at once |  | propose ok true / eta - now Some(121) / early error None / payment while waiting reason Some(12) / without book error None / apply ok true / book entry (time, kind) Some((0, 1)) |  |
| ✅ | #2 0.05 SOL to the registered payer: create + customer approves | 48106 |  | [tx](https://explorer.solana.com/tx/4PNbTv9GrjcwKsjgYsoWYx2rwEewJM6ibKvSDrD84H1tbptTM5YKjvenUL234baQYNztVgh21cmH4iEKfqYqzyXT?cluster=devnet) |
| ✅ | (observed) #2 guard review | 41328 | landed  | [tx](https://explorer.solana.com/tx/5byWiZ3RE4PheQHGUeJ9MXpKPm3anhnei4Bj9degr5xDoivCyR4WxfT8qKbm5GQt7SgwGJivfK7gsVUDaBLs56Cs?cluster=devnet) |
| ✅ | (observed) #2 execute (0.05 SOL to the registered payer) | 56755 | landed  | [tx](https://explorer.solana.com/tx/4oybwpSAcLKz66sUmHybSgNQsvNDBdQWLUD9v9AUNZv358vb1aje5x1ZoEyUferHxeCcztWc8pcqRDViB3C2BupB?cluster=devnet) |
| ✅ | #3 0.25 SOL to the registered payer with the attester proof: create + customer approves | 46606 |  | [tx](https://explorer.solana.com/tx/4S5c1CM8RoTKBenZ6wYrSDTXB7SEdNkyPWWu7CpnbPnL3UMp8m3neFY8UAgiGQxhZdApmsy5m1hPVWjutfSj7hd9?cluster=devnet) |
| ✅ | (observed) #3 guard review | 50328 | landed  | [tx](https://explorer.solana.com/tx/275Mez2XxHzBJLMgFcrChQ1adkRk3KaVcexcSXU7qGHkruy1GFTuoqV2LEduQYU6xeYSKKJDwjZXBsFdRJwiW3tX?cluster=devnet) |
| ✅ | (observed) #3 execute with the attester proof (0.25 SOL to the registered payer with the attester proof) | 58926 | landed  | [tx](https://explorer.solana.com/tx/2PJubBbg7tDZnCbMbSqoQxGzcSpHoSa76QF5MWiCjfFfUs3MHXVp8zzL2yyREvDkMZeCoV9vACAa2hAWdBH39yrn?cluster=devnet) |
| ✅ | #4 0.001 SOL to an unregistered address: create + customer approves | 46606 |  | [tx](https://explorer.solana.com/tx/51UFrNJa4K7MSdX4HeBgfhY3rAJ67pvfJxfeNGN39VTxWUDHR57PATJFKvPN22kJNxWSrgCJsdBgavCUKMrdv8km?cluster=devnet) |
| ✅ | (observed) #4 guard review | 42828 | landed  | [tx](https://explorer.solana.com/tx/61on868UYzEVGkcDXYEXxCe2uu7byu3wMTofUiYH8pJQce63D8FYYpVSJCKHbhNbuBU4EKvmA6URt33gdYYtzXoe?cluster=devnet) |
| ✅ | (observed) #4 execute (0.001 SOL to an unregistered address) | 45434 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/65AeSZspF7M5Ubakorqoyq2CDnFV6rwgBLc1yBwQ1UKC9uTMHf6pdDLYp2AH3YiVJUdyyzE21K5i9L4ohr5beTSJ?cluster=devnet) |
| ✅ | D2 pay: the registered destination is paid (proof rules unchanged); an unregistered one is still refused |  | 0.05 SOL landed true / unregistered 0.001 SOL reason Some(12) / 0.25 SOL with proof landed true / payer balance 16067688382 → 16359581657 lamports (fees of this run included) |  |

## reclaim 1. close the review records of finished proposals (rent back to the payer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) CuxCSd… #1 (Executed(1797133783)) close_record | 12721 | landed  | [tx](https://explorer.solana.com/tx/292TNqseLWVw2ZL2uLYqxUx1yKCAaHHZagADkxL7PJDw6uzXR5ACTGbzcXkbNVLemCyxYeKhWrHMnAKRnLDMGVtt?cluster=devnet) |
| ✅ | (observed) 7cfMPW… #2 (Executed(1797133961)) close_record | 14032 | landed  | [tx](https://explorer.solana.com/tx/4CQXUQxbcXdyAyUVavTEXz1jcrPMHJR79GB3nKiB8jxBdD5kJ81ek88hXzc3eaqEpffHMYNHojiHEbvnhEDe8YVj?cluster=devnet) |
| ✅ | (observed) 7cfMPW… #3 (Executed(1797133966)) close_record | 12532 | landed  | [tx](https://explorer.solana.com/tx/66XgSQVAEWxjgRksmV7eBG9Q8g7QMhWbXafEPFQ4UGnHjzdXVCAzAwpxtRmXiXRKKB2f4SyC4j1zhdSvsDAsJp9w?cluster=devnet) |
