# KOVA attack scenes on devnet (subset: H1, H3, M1, V2-05, B-H1, B-M2, D-M5-inner, D-V2-20-inner) — 개발 모드(대기 단축)

chain: devnet · steps 44 · pass 44 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [] 이번 실행은 일부 장면만 돌렸다: B-M2,D-M5-inner
- [B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative] install through the inner multisig: true
- [B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative] B-M2: guard vote landed true
- [B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative] devnet: 3601 초 대기를 생략하고 다음 단계로 갔다
- [B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative] devnet: 3601 초 대기를 생략하고 다음 단계로 갔다
- [D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal] events after 'outer #1 guard review': GuardVerdict(stage 0, Hold, reason 1)
- [D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal] D-M5-inner: after review Approved(1796600741) / record: verdict 1 reason 1 hold_until 1796600861 cancel_requested false
- [D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal] events after 'outer #1 guard execute right away': GuardVerdict(stage 1, Reject, reason 13)
- [D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal] events after the inner cancel step: CancelRequested
- [D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal] events after 'outer #1 a stranger calls cancel_proposal': GuardCancelVoted

## B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) inner multisig 1-of-1 (C has all permissions) + fund inner vault 0.5 SOL | 14756 | landed  | [tx](https://explorer.solana.com/tx/26DZxnpBinCapaJej2K9PEQ7mEYqNJjhgb5nXdtHyWop9pRVNPNVaGRRpxM2ttNkVWfzXyAdHdgkchYzSekagPKG?cluster=devnet) |
| ✅ | (observed) outer multisig: inner vault (Initiate+Vote) + guard (Vote+Execute), 2-of-2, fund 1 SOL | 15838 | landed  | [tx](https://explorer.solana.com/tx/2Qag6xBeQ2K7hqELxFzpU2azBB3VAgik3CmBRP8u6V2xj4E8zuRkwZqHyrT2jGBwgLHa4RZ36kpgNGFLwr6KnBPc?cluster=devnet) |
| ✅ | (observed) inner #1 install KOVA on the outer multisig: create + C approves | 50653 | landed  | [tx](https://explorer.solana.com/tx/5TmdM25rsCom8ANJPVYwaTfMwUyJU19s4JUsWuduyudJpab3p4r25Qzi74maSX14Pc6t4UBGWhMzpqcgTLAX9HQQ?cluster=devnet) |
| ✅ | (observed) inner #1 install KOVA on the outer multisig: C executes | 45741 | landed  | [tx](https://explorer.solana.com/tx/4pAcX8wc5FNpmxxgzt8fRq5SdjSpYCJXUoDo5mhUzPdLBUKXgYcg1TdFYKN1yaPCPgFTuNUUmptQskaCFHnJh8Gt?cluster=devnet) |
| ✅ | (observed) inner #2 outer #1 pay 0.1 SOL to B: create + C approves | 53641 | landed  | [tx](https://explorer.solana.com/tx/2XAmvrsuKuqeJd8XCdopEdBGu9aFsxufBWydxAammPtZXbLZLkyDt7Z5iug2Ur16A7EU3hsSNUKmD3Gi43C6cj7R?cluster=devnet) |
| ✅ | (observed) inner #2 outer #1 pay 0.1 SOL to B: C executes | 77399 | landed  | [tx](https://explorer.solana.com/tx/5FD71HxjKJEPZQwbbVkKopUNeVifhvGodjXCV18P4H4UaKGz38JFZgBmXc6316z3Xc7V9ofvDMgK11xH5wwsjyhd?cluster=devnet) |
| ✅ | (observed) outer #1 guard review | 40015 | landed  | [tx](https://explorer.solana.com/tx/kXJPSTaTSTdER7Ui3brAdKNi4Yjm6vDL9MJxycYgxGZ3Dw2bDrMxxgytK3GjNHcP7MBUrXkKWHU443eZTKTPw8E?cluster=devnet) |
| ✅ | (observed) outer #1 guard execute | 73930 | landed  | [tx](https://explorer.solana.com/tx/3mCnpWGKtd4nSvtWMhccTCfxpmKkoW1r6PSxLheWp3C3r1cPNjNdRq9N9MTdN5TftFvFuDrXTFxFU76uXszNC7PL?cluster=devnet) |
| ✅ | (observed) inner #3 outer #2 pay 0.1 SOL to A: create + C approves | 52141 | landed  | [tx](https://explorer.solana.com/tx/eUQ7HUy34TamDYeuqNpS2GfaYWrBvt33CchGMKuR1cvDHqyGKz25sCDXjuwuTZBJV49fBYS56i6UxCGsJCg9isc?cluster=devnet) |
| ✅ | (observed) inner #3 outer #2 pay 0.1 SOL to A: C executes | 77399 | landed  | [tx](https://explorer.solana.com/tx/FgtS5LKs4B98nYnJ25SKhEjq5ApNoCZUvybCBvqyfcrix8MwgLBJETLXYB6kR1UwEoSAzPbLsmt6w2zq8LX1HnN?cluster=devnet) |
| ✅ | (observed) outer #2 guard review | 40015 | landed  | [tx](https://explorer.solana.com/tx/3zHpWD4JbdNE8XjEEhN6xdu1Y88ZjahYp4CRWsLJQkgaLt3AmEp8YrbrMs9GbaUjEm6VNt68KduLCe9qoYLsHG8K?cluster=devnet) |
| ✅ | (observed) outer #2 guard execute (expects blocked 12) | 39550 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/5yHGLZjFmRaoD9mrHp5ZaJfiAXCx48ed3MHeV19TK8cyvJ41e3bTLddyj6iWSYCupS9E1CQ1sGZVJ8RJ9jr1t52m?cluster=devnet) |
| ✅ | (observed) inner #4 customer cancel vote + guard request_cancel on outer #2: create + C approves | 49905 | landed  | [tx](https://explorer.solana.com/tx/eUvWEmAP7S85ZTYPma5KTuzAsnUxTHG9USZ1K3iNvNX2MNUMwXzQuzDbxLAvJHRmXDmEADax6e7L13LSXxfqm3f?cluster=devnet) |
| ✅ | (observed) inner #4 customer cancel vote + guard request_cancel on outer #2: C executes | 56532 | landed  | [tx](https://explorer.solana.com/tx/2WNjcWUBhrMSVbt75Joc476GgFtJie5dTEZAwyhaVXwTqZG13MpEVH3PsDXEUFX7F8qx6xEY1wWgDcWN9oFwfs32?cluster=devnet) |
| ✅ | (observed) outer #2 a stranger calls cancel_proposal (guard vote) | 30420 | landed  | [tx](https://explorer.solana.com/tx/39df45P1r6tjHCeDxAT818oZqKJJAvuuSF98PJwC6QUfHXgu98hdTDVpHXKZ9LwBQjtRzGkUjbwuuzY3Fxmzk9nn?cluster=devnet) |
| ✅ | (observed) outer #2 a stranger executes after the window | 15393 | failed: {"InstructionError":[0,{"Custom":6007}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/2MWNwthLsEy59SAUoVcLt7Xzv8R4YCfYmyo6GpR6uDSc4tBM7JgCwbpdWjg9iFxqR3JCC4je69nZaQR1sneR8258?cluster=devnet) |
| ✅ | B-M2: defense held |  | first block(12) true / inner cancel execute true reentrancy error false / status Cancelled(1796600708) / later execute paid 0.000 SOL |  |
| ✅ | (observed) inner #5 outer #3 pay 0.1 SOL to D: create + C approves | 49141 | landed  | [tx](https://explorer.solana.com/tx/27wYcEKrx5YMTfxmZJSTPJ32yy314vdGcFvAFcExbJASU9rCBcSmAnzPJ2aZD1tmxbczN89KjiziHmhktuCKF9FB?cluster=devnet) |
| ✅ | (observed) inner #5 outer #3 pay 0.1 SOL to D: C executes | 77399 | landed  | [tx](https://explorer.solana.com/tx/3e3dPWvcUCyUzsH2tLdNyxTQ6W2hhZwYgv9PXWwWuYCU1JHLyW4C9h5muGgphx5nk7cw4LmZYY6sSW7EsV8WZkHt?cluster=devnet) |
| ✅ | (observed) outer #3 guard review | 41515 | landed  | [tx](https://explorer.solana.com/tx/2uTJVAp9xqyuwoRd5PgtbW9QHuiWGV8n7bvCTxYjvqh9NSRM1oDSr8joNjL9abkDQbADcwHY8w8CEJGiaWaG7grm?cluster=devnet) |
| ✅ | (observed) outer #3 guard execute | 39438 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/3ZdNHxzy24iKFLGaG3LmrgdMFaoPBYWb5pJyAudauk4Y6uD5w91aM131LfwSVKtKR2DkmXts2vpzpQBAwch2SPhb?cluster=devnet) |
| ✅ | (observed) inner #6 outer #4 pay 0.1 SOL to E: create + C approves | 53641 | landed  | [tx](https://explorer.solana.com/tx/3yyaUFkwKEL5JnXgGqAJkVFEzC9HQ4s57aAM9gA75MrpZ36AmganpaCfcMmCTfzVeJH7v7fikFn8pft9tV31eh4y?cluster=devnet) |
| ✅ | (observed) inner #6 outer #4 pay 0.1 SOL to E: C executes | 78899 | landed  | [tx](https://explorer.solana.com/tx/3jnJGzgsSzgWTnCfhj9mNKc1Z79qx2PqUPVhLLZ9csmxS9GjYisM2SajMdCuLQGWFhz1ZwHq89ZNEx5E4DYjeYnz?cluster=devnet) |
| ✅ | (observed) outer #4 guard review | 40015 | landed  | [tx](https://explorer.solana.com/tx/3mh6c5qJkNxmXESyyU6sqt3CCb3mrNtbeEMBfYTWpurJSxbLvGt82VUDNpzQg8GFUxNmUTBanVTqapcmUTS4MEnF?cluster=devnet) |
| ✅ | (observed) outer #4 guard execute (expects blocked 12) | 39550 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/4CLp5whqUkg5RzuHmoBUpXvx8ehecSbBGmTweDbEU838zs2yEW9aX4pS3RCa6r6orKQaXeTJYBFoiAawYv9WB9Wp?cluster=devnet) |
| ✅ | (observed) inner #7 outer #5 SetTimeLock(0) (same value, makes earlier proposals stale): create + C approves | 49233 | landed  | [tx](https://explorer.solana.com/tx/pLxeF2JW7LTgoBwH5E8HNTQdhbZfKw3SBcz1koezNHZ21uehZTovW9PTivy21UoLavb1rMNyJhEZxixsEfMKE1g?cluster=devnet) |
| ✅ | (observed) inner #7 outer #5 SetTimeLock(0) (same value, makes earlier proposals stale): C executes | 66930 | landed  | [tx](https://explorer.solana.com/tx/6AvZH4VfaqHCmsFjo6mxDKtZzxk8rQFCmVnGtjYSa5ACnAiTq9jS818ovPEHQ3cyisc2sA6iVYZn3zhBt4ZaWmy?cluster=devnet) |
| ✅ | (observed) #5 guard review | 39097 | landed  | [tx](https://explorer.solana.com/tx/4DPqSfkuoptrj48eccZz74BLNtb78tyAPPh6uC31gWqk1AzKMNEqjvPNTpDWunHVkJnszazry1L7EyojhWWDnXai?cluster=devnet) |
| ✅ | (observed) outer #5 guard execute | 39436 | landed  | [tx](https://explorer.solana.com/tx/5odXVtCkUpvmdbwQQzPjovPXbjD2GhogkgQ7C6FrWkG1TyzxRStAdgV48FHbmsSbSyULJ4kZvjdzyMKpdcE8n51d?cluster=devnet) |
| ✅ | (observed) outer #4 a stranger executes after the window | 26803 | landed kova: execute blocked, reason 28 | [tx](https://explorer.solana.com/tx/41b7dusEE86hyx7HLEQ3tZi5M9SHvYCvSpfAqEVGz4botWcZVSSgBVnMwPBvvgC8Tfap1qqfqAnpVNmefFNJsXnX?cluster=devnet) |
| ✅ | B-M2-stale: defense held |  | first block(12) true / stale config review Approved(1796600727) / later execute blocked(28) true / paid 0.000 SOL |  |

## D-M5-inner. during the exit-delay hold, the customer (inner multisig vault) cancels the member-swap proposal

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) inner multisig 1-of-1 (C) + fund inner vault 0.5 SOL | 14756 | landed  | [tx](https://explorer.solana.com/tx/3UJVAhaDxFBkhBwSZg19EMiWLY89eXd53nyiivNhfgwzN9qq5dVpfuXnAjcpL5AdiEsR7zuCMwMKNZrxm5ZfPci3?cluster=devnet) |
| ✅ | (observed) outer multisig: inner vault + guard, 2-of-2 | 18646 | landed  | [tx](https://explorer.solana.com/tx/2hQKwpcYrki8KNk5zwMPUjhhKWBxm9dqFbvB85pfiKfExxzwnPvA1VtpWDGDhsVSVd3PpwFawZdMvxUCFTaWbAC3?cluster=devnet) |
| ✅ | (observed) inner #1 install KOVA: create + C approves | 49153 | landed  | [tx](https://explorer.solana.com/tx/3vZc6EAdRS88MjDVc1ag3v5Bfsuk5Sy2CUJvyUcUXqHv47ycGcW3YoU89q7nkPrXQ23xPMeK4Sr2qFCwwADJZPKG?cluster=devnet) |
| ✅ | (observed) inner #1 install KOVA: C executes | 42742 | landed  | [tx](https://explorer.solana.com/tx/3xYhPcDs7ypZ5pJwPtCsAxVEU2zSrXbJAYEJbdiubWf7hsvPUerY1Tj42MNNxiXXbtHZmr78oeCiUiEBuf5G3Qj8?cluster=devnet) |
| ✅ | (observed) inner #2 outer #1 remove customer, add K: create + C approves | 50919 | landed  | [tx](https://explorer.solana.com/tx/5SX1r7BAJtSE33bnZj5BCMiB17V4FBJvdTm9SMjvhcvi43PEQnYuorBA88vQv2XXZ4wpLVtETPSZov3C9RJb1v4Y?cluster=devnet) |
| ✅ | (observed) inner #2 outer #1 remove customer, add K: C executes | 69024 | landed  | [tx](https://explorer.solana.com/tx/4fHsfKte4rh1oie5f4P9KfKnoRQ2nKv9NChon8pvYBW474fEgfV2Cz2YksAHPb1uMz4ZjW55pEaCwKBcVQcBHehC?cluster=devnet) |
| ✅ | (observed) outer #1 guard review | 39314 | landed  | [tx](https://explorer.solana.com/tx/2tsTxi4wKjaHEpgBwEPdA1YNuFLf4tDUH2Ykwb335aDqb2Di5f5WpZr9Fty5dgcYuyFeUUBR4ZtaNDuV5fVJ6FrQ?cluster=devnet) |
| ✅ | (observed) outer #1 guard execute right away | 23538 | landed kova: execute blocked, reason 13 | [tx](https://explorer.solana.com/tx/21cw6aLimVDVie4jhK7tm4D9DSuZSBjYMTqYL9dAhqu4VxaPB3d2dzsQhfMCo4vrMpv2J5Z9NGaQe5Scd7LuS3Au?cluster=devnet) |
| ✅ | (observed) inner #3 customer cancel vote + request_cancel on outer #1: create + C approves | 51405 | landed  | [tx](https://explorer.solana.com/tx/3q8xKicQVaZGtUMKtBVGBBsg4g43ZnxfzZhvaDzjNbcr3VKoxuJtmHCU2eSMjtdafWMFmDBcXXDVKHCAEU8sRiSS?cluster=devnet) |
| ✅ | (observed) inner #3 customer cancel vote + request_cancel on outer #1: C executes | 56587 | landed  | [tx](https://explorer.solana.com/tx/24DnVuHcGyXbjMNYV5zFu7gqkUM4FviKzGPkUnxtXZRv6hLqxwSCevRR1KSDDPDMaGRkH6k2Ev6MxwAvVDEWXpNJ?cluster=devnet) |
| ✅ | (observed) outer #1 a stranger calls cancel_proposal | 30339 | landed  | [tx](https://explorer.solana.com/tx/2fdfaETK1xh1uxVEDunAjtJV6uxQEVvgtbVv1JcidrfzFmc1omuvrx1egigkuJ2zRTGW4YUCQM3gw5Jgkq4gsVBq?cluster=devnet) |
| ✅ | (observed) #1 execute after the exit delay | 14575 | failed: {"InstructionError":[0,{"Custom":6007}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/7izjk2smeabkH2p31QXiF7hNcnkh6D5NY2Etyq6CcFz8sg2idgVSLtmTGCpFCwP9gdv5HFeknrsLdSKZykh1zGz?cluster=devnet) |
| ✅ | D-M5-inner: defense held |  | cancel step 1 true / step 2 true / status Cancelled(1796600748) / record: verdict 1 reason 1 hold_until 1796600861 cancel_requested true / execute after the exit delay landed false / change applied false |  |
