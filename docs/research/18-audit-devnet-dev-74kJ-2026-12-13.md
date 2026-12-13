# KOVA 12-13 audit scenes A1-A10 — devnet dev-74kJ — 개발 모드(대기 단축)

chain: devnet · steps 209 · pass 209 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [] payer balance at start 17.732 SOL
- [] deployed guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX programdata bytes after the 45-byte header: sha256 36bc926f3018d600
- [A1. one proposal, several payments: the guard adds them up, and a blocked proposal pays nothing] multisig 94E9JWrpqLAf5ZVwwngma5giDcQe9f6KrXKYCxZN5C1g / vault 7oetv6ekLXF3BANawu8sbQzqH9uCr9drBzN5o1d585Cq / guard PDA EdV2tr4YwF4magPmC3rVKkwVZuFHmtMfShSzJNoeVNnw
- [A2. outer multisig shapes: 2-of-3 and 3-of-5 with the guard are refused, 3-of-3 and 5-of-5 work] 2-of-3 (2 people + guard): initialize refused ({"InstructionError":[0,{"Custom":6000}]})
- [A2. outer multisig shapes: 2-of-3 and 3-of-5 with the guard are refused, 3-of-3 and 5-of-5 work] 3-of-5 (4 people + guard): initialize refused ({"InstructionError":[0,{"Custom":6000}]})
- [A2. outer multisig shapes: 2-of-3 and 3-of-5 with the guard are refused, 3-of-3 and 5-of-5 work] 3-of-3 (2 people + guard): initialize accepted / one person missing: status Active(1797094038), execute ok false / everyone: landed true
- [A2. outer multisig shapes: 2-of-3 and 3-of-5 with the guard are refused, 3-of-3 and 5-of-5 work] 5-of-5 (4 people + guard): initialize accepted / one person missing: status Active(1797094052), execute ok false / everyone: landed true
- [A4 SPL Token. token payments: a new token account needs the proof, the token cap (100 per window) holds at the boundary] multisig AozhqagKUq6n2DRX3exBLFRKVuFcfQttwv1qqcnvTmyL / vault 8UJkPfeVr2csVNvkQN2un3EQM79dU2wpZRiSaPA7uiJc / guard PDA EQe69WWUG7eYARHN8fS6JNuDrwit2ZEcEaVfCmRwc6Ba
- [A4 Token-2022. token payments: a new token account needs the proof, the token cap (100 per window) holds at the boundary] multisig 45XDrfVhyE9RJjzEnm3FcE9T5uBxzkf1yTEeHMsDrSRh / vault Hz2pwxPoeESgiFBEbjw8WJ15Rvj7XJ71uNEbSZ2HtAvU / guard PDA 6wgpe7odQgSjSgnVKtMcwpeHFeaLA8a1faypP6XCaVC6
- [A5. SOL boundaries: total cap, new-destination cap and proof threshold, exactly at and 1 lamport over] multisig 7B2HaAKzmdw4ETZBgq7NakP2ewYzCs9xoT3djtzPBYxE / vault 7do49pUJpeeUNevevz4ZbdvbZMjt9eV3BiMg3pLXBiuF / guard PDA 2sDpb7R5uKpv6cjxesQZxEbWjwMqaUFuhL3SV8ewQdkJ
- [A5. SOL boundaries: total cap, new-destination cap and proof threshold, exactly at and 1 lamport over] multisig FcRf6PrfgN4iNmHgzee2nM5FLEaRLwMmz1DXXc5L4167 / vault F7BQ9JxPuo9tmWoyB7bevXGcr9M3uB9f49CM4JDFYqi3 / guard PDA 8ibDNZAfaCWsJKMUhpMCTSbtdWuan41dEow3gYaZ3Zax
- [A6. the same proposal executed twice: again later, and twice in one transaction] multisig HMis3H634abNqw26jwx4kCkPQw4UERg6DMBwXJ2nfGmj / vault 3bwATuknotnTJCYZyRSv6LvyFzEKmes56Y5YpFD3F6tj / guard PDA 3iqHQhaP4MvandSFG4UQaGwv4abPsDFADxZx5X6nsD32
- [A7. an approved payment left waiting while a config change runs: it becomes stale and cannot pay] multisig BZdXKW5mJgCgHsURYB81fN9DMwDtbQV3ip456ZfDPNAt / vault 2vuD22jYjWqCv9tj3MrEoGU9bFuRxUKcQVF2g2xpUiPB / guard PDA BChJK8Pe19b4Ug9AWRdN54bWs6jM4UxAUB943oXgaFrD
- [A8. another vault's guard accounts slipped into review and execute] multisig GQnUkWQM9h66wS5rtsnwx5o1VXuSd3vp9BjT97LdTkgh / vault EoKL7r83PMrihrJcvbQMEYKYXvC6VWSskX4DnTv5daXP / guard PDA 75GGozmBiL8SWx85UR3bmiXVy5cRnTGSbPXsiQiL7Bbd
- [A8. another vault's guard accounts slipped into review and execute] multisig 2TRmzY2cg5K8x2CoGDZk6UV48VwdJ5sAM2wKsENiNNyf / vault 65AiehKw4hy3wPQMeXsfBxMv7bQX9ihqf28MpADbCLc1 / guard PDA SbKSRJBjAty9QD3THD3CQFM1tPmJSXy9H47SPxMB9L6
- [A9. a stranger pays the fees and the record rent: review and execute still work; a rent payer that does not sign is refused] multisig F4dTyYqZ5ptpYUeFufK8GRwoeM72Hm6hREi4sRkHnj8A / vault 9J2kqT59pXqMcLM5ukonxFSd4pjukxnkVm8rpJuszhvg / guard PDA 472QuEmSn7jdhXcx8JgsuKKE3ssAC8qN2E7BazAbwAid
- [A10. exit requested, cancelled, the wait passes (exit refused), requested again, a stranger finishes it] multisig 3xes4Hd285gSyin28yiVMhqx3aKTVmhevCNKTnx5FaYY / vault 6oohR9YYwUAW1hDcj1S8Toe7P1sJwPCWrXGambp9x4qu / guard PDA 3qF8FXbkdNyJCqJGBM6mcGJW9i9fwEHjDtiQXT4Shvpf
- [reclaim 1. close the review records of finished proposals (rent back to the payer)] reclaim: 17 records closed, rent 13220050 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim: config + book rent 12321375 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim total: payer 17248014541 → 17148030166 lamports (-99984375 lamports, fees included)
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] payer balance at the end 17.148 SOL

## A1. one proposal, several payments: the guard adds them up, and a blocked proposal pays nothing

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/22NrfynnUEKVbkugSFVBNdVwssunjGYQgVPx3EMJ2QQ53erQmCRWxYzZhrgVofSHvfYLQ3Gb54hgCaDBoYPFLPaX?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 32181 |  | [tx](https://explorer.solana.com/tx/2kdhEUZmnqLzDxRnjFWG23DfnDd9QiXTU9ZED43a6qPjsHViUri7FkFK5ZZUNCCK7E33XZiqqXX9NSFfefRjkoUS?cluster=devnet) |
| ✅ | #1 4 payments of 0.04 SOL to 4 new addresses (sum 0.16 > new-destination cap 0.15): create + customer approves | 54734 |  | [tx](https://explorer.solana.com/tx/3TAGGgxxWe8YFBJ5LAoYbmba6jNgDbZLQrEPF2jybCdiNP6vXKE8Ym5AUs7wgtoAs3zDMYy7e8WmGPWzYjUBh6xQ?cluster=devnet) |
| ✅ | (observed) #1 guard review | 45916 | landed  | [tx](https://explorer.solana.com/tx/22SKViJvLGFspM3NrvP29bNK3wf1edCLyAZcCS9S7FpENjKSPUVU4zLrwy5jRSxupYsHWMn1WBx4G5pZv92vCbPS?cluster=devnet) |
| ✅ | (observed) #1 execute | 83580 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/4CGac3DuRiwdv2dgBQ4k3PRf91XckoddtUdVfTuHN5ovgijKmrSBHLQobn8aM9tHdW7nnoJabUukafS69NRwxGHN?cluster=devnet) |
| ✅ | #2 3 payments of 0.05 SOL to 3 new addresses (sum 0.15 = the cap): create + customer approves | 52442 |  | [tx](https://explorer.solana.com/tx/kNn1L66pNYEbbMQjYNH6RXXaZnhsspv26BuGdqBAefHbftvCsUzqhVPxpHU1cMA1Vf5XUDaj93Msg66TZcfQKWF?cluster=devnet) |
| ✅ | (observed) #2 guard review | 46846 | landed  | [tx](https://explorer.solana.com/tx/5H4ZaiSaB5fjaASUpSyWhbhvV4qcByoFUEseahTw3UmeJ7mNbEpb5AdPhZqqeaqiN5JdzyfrjjE2UnJLrrFmd585?cluster=devnet) |
| ✅ | (observed) #2 execute | 137441 | landed  | [tx](https://explorer.solana.com/tx/5joUd6r7D9S7ZM2RGHGVwhRLTDReQgtKFRTmNaWeYCJVuw9YxwSYYcJji8hvhRuPdcNmEuBVdTNCnBzaQGPZrT8c?cluster=devnet) |
| ✅ | (observed) 2KqMKM… hands 0.05 SOL back to the payer | 150 | landed  | [tx](https://explorer.solana.com/tx/4EsPAN484Sj5tPa2KScY7xS4MurtNwxCKmzAWRcztM9yvze92v1tbMvvKNe7iXAdVx7YseCshT4o7Qzh8JfHDsaZ?cluster=devnet) |
| ✅ | (observed) DwosuC… hands 0.05 SOL back to the payer | 150 | landed  | [tx](https://explorer.solana.com/tx/62JkAJz6fWu8RRvfw4Uu1ZYDVuAAz2DwUAS8XBBPETxMsA2n8s2GADN6UpGxPAqwvFeza8CsboXTYuRD1rW4WC2h?cluster=devnet) |
| ✅ | (observed) 8g4k9D… hands 0.05 SOL back to the payer | 150 | landed  | [tx](https://explorer.solana.com/tx/2HNDfLyutapQGBYTK44yqW2oRQxUSJRu5rzkRnZCznKfbrLmKRxyvWbtvRAw6cv2fLS3Urf6bgpa5HAL4rWHm498?cluster=devnet) |
| ✅ | A1: amounts across instructions are summed; the blocked proposal moved nothing; exactly the cap passes |  | 0.16 split in 4: review Approved(1797094015), landed false, reason Some(12), paid 0 / 0.15 split in 3: review Approved(1797094020), landed true, paid 150000000 lamports |  |

## A2. outer multisig shapes: 2-of-3 and 3-of-5 with the guard are refused, 3-of-3 and 5-of-5 work

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) Squads multisig 2-of-3 (2 people + guard) | 16833 | landed  | [tx](https://explorer.solana.com/tx/3nFhiekRByWTPhYR8CeRbo1MfoMv3hjvrdd8dxCQAd7sbvtWedi9HVwNuLuMHds5aRuf9S9qpCaLXLX5JqEAZ7gn?cluster=devnet) |
| ✅ | (observed) KOVA initialize on 2-of-3 (2 people + guard) | 25157 | failed: {"InstructionError":[0,{"Custom":6000}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/5mRjH43sXpq7AyR7zqTRhsNgjDxn7QjY3AP3RszRsUDXJ7jVjjyHfQtva9d5LKMdrAxVTjmTDA6VpQkEYxUTt9F4?cluster=devnet) |
| ✅ | A2 2-of-3 (2 people + guard): refused (InstallInvariant 6000) |  | 2-of-3 (2 people + guard): initialize refused ({"InstructionError":[0,{"Custom":6000}]}) |  |
| ✅ | (observed) Squads multisig 3-of-5 (4 people + guard) | 21673 | landed  | [tx](https://explorer.solana.com/tx/5sbDS45pPemRDZ74vLu1UGjbeT9DiZCCsTU8XgZYAHa1Kpzgr1YcusPD7L5vzcbF2EWkMdpcR2NqMGYRX2B48h85?cluster=devnet) |
| ✅ | (observed) KOVA initialize on 3-of-5 (4 people + guard) | 22321 | failed: {"InstructionError":[0,{"Custom":6000}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/2j9mDK3dLGNm2JNPpVDehiTogJyGMcxQz9YRbG56MVmA2re8UCW9yMuWzSVPaQ5F9GhCsgGB8XLcVFvJwCiUTwFj?cluster=devnet) |
| ✅ | A2 3-of-5 (4 people + guard): refused (InstallInvariant 6000) |  | 3-of-5 (4 people + guard): initialize refused ({"InstructionError":[0,{"Custom":6000}]}) |  |
| ✅ | (observed) Squads multisig 3-of-3 (2 people + guard) | 16791 | landed  | [tx](https://explorer.solana.com/tx/5rmhywSD4A4Uw2T3t9GnTLUWDobq38wCoKihzjXcCEbJVdtbykpWREua2ADvxbgnNJMRfNxegb9cPRTvYdY6cX1m?cluster=devnet) |
| ✅ | (observed) KOVA initialize on 3-of-3 (2 people + guard) | 29250 | landed  | [tx](https://explorer.solana.com/tx/D8zXRDLAM9ZQG6yxQTQ12LUZ9RKbjrUizb8ffxEQwGWJZCSxAVYcoLXuZrSonsJi92BzY5hCnwC8GS43kniDFSW?cluster=devnet) |
| ✅ | #1 pay 0.01 SOL to the payer: create + customer approves | 55306 |  | [tx](https://explorer.solana.com/tx/2Av3U1zbFz3FHF2VCDy7aNNr9iBvMPrGGb19zjTfit89FtmTaR66q7w2NKcxovGhaDccdCVw7PjUK2PxrCRuvecZ?cluster=devnet) |
| ✅ | (observed) #1 guard review | 45944 | landed  | [tx](https://explorer.solana.com/tx/4KD2ExDvQfaCW2TBBdd9VC17Dow1yjgTvVc9c2tmHbbMssdBAmi6t5HncEc9Ubo55u2KKX2BKVp665wWRVCoPcJP?cluster=devnet) |
| ✅ | (observed) #1 execute with one person missing | 18741 | failed: {"InstructionError":[0,{"Custom":6007}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/6fKeizzU98vEN4grcqoeKmajaUHvbaht46x1wNX1a6HZBktpUWwmMLE4tAmFaF91CixNmQgRqJYQLurrqxE5JZG?cluster=devnet) |
| ✅ | (observed) #1 the last person approves | 9881 | landed  | [tx](https://explorer.solana.com/tx/4qCXo8ivf2EEKcVxk2N5BddEc65mUsvpk46fm9VUi19bE7NPc34n9ZMdfgsjK6VkwcmwYktkKo47g1Pn6G7muaeX?cluster=devnet) |
| ✅ | (observed) #1 execute with everyone | 80642 | landed  | [tx](https://explorer.solana.com/tx/5Wq536EJf2WjzM7APBgWEuby9P3HT4fitt7uJWwecLeX55FLgbvnV1FtSKVFo5HUHCfYhgoQr3aaKkUZYxfsZgii?cluster=devnet) |
| ✅ | A2 3-of-3 (2 people + guard): accepted and needs every person plus the guard |  | 3-of-3 (2 people + guard): initialize accepted / one person missing: status Active(1797094038), execute ok false / everyone: landed true |  |
| ✅ | (observed) Squads multisig 5-of-5 (4 people + guard) | 20593 | landed  | [tx](https://explorer.solana.com/tx/5LJTPc28avvCxZKNd5rvDQKuoX8TsCEqCHbPcGvL3MAVBF1m6VLVq3ZYC5iNL8nzr97DLLJjMnbd1Pkwrj1hoCHj?cluster=devnet) |
| ✅ | (observed) KOVA initialize on 5-of-5 (4 people + guard) | 33895 | landed  | [tx](https://explorer.solana.com/tx/5jWXZwqzkh1CgfnGeVvayasZJTtApKU7hiB7JPdvjFNMKvowqwv3jfizfQibQoQwxGcGRpANu9YnAf9sAxXvyt4e?cluster=devnet) |
| ✅ | #1 pay 0.01 SOL to the payer: create + customer approves | 47206 |  | [tx](https://explorer.solana.com/tx/5uAWVwJyzTJ1dZDeShvM864HmdEUGfnRYPUTdnpZjdG8Kg5U8H8urX2eV7mM4Vek9E4ffhK8fuQip7ddSmsvXswA?cluster=devnet) |
| ✅ | (observed) #1 5bLTMy… approves | 9911 | landed  | [tx](https://explorer.solana.com/tx/5frrv31DkaFiMorjpUSrZMVKxKyq88uyTbbDVELgQPsbrRqnBBdDC5PRqsWU8FMeJH6P3o89BpLpgyeNcbrnqC3S?cluster=devnet) |
| ✅ | (observed) #1 D3rBTP… approves | 10299 | landed  | [tx](https://explorer.solana.com/tx/4iutg4MhbXb4DqFruxpZg35G3A5dSuiS16Kd3Jy2drCFbjeKQNg1Weae1vKRmXg1tASQGcEc4DjqhutDS6bQCBR6?cluster=devnet) |
| ✅ | (observed) #1 guard review | 43324 | landed  | [tx](https://explorer.solana.com/tx/5iWehMRfwe19ZX34RS2ySe5xHBwne77Rxh3TiV46yBaheoTsrwwctQjL3kDdKXG2mGxNbUQ9brA5gPQz2k88TQtU?cluster=devnet) |
| ✅ | (observed) #1 execute with one person missing | 18911 | failed: {"InstructionError":[0,{"Custom":6007}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/3h9yFxPscdXCyRrNQAQukfpqUTPgA5fsvnAS4jEUzc4KnbDJ6En57qC7eTU3LJKwAc6vQGojRx6kMrudMpjSs659?cluster=devnet) |
| ✅ | (observed) #1 the last person approves | 11458 | landed  | [tx](https://explorer.solana.com/tx/ZTeitaX11SN9zSNK9gi2X86QuhcFTzGguW9GqomES9psSG3Vrhpt4VQw4Mdgr2DyAHoVA3ErRMzkThg6e5iQz8D?cluster=devnet) |
| ✅ | (observed) #1 execute with everyone | 82374 | landed  | [tx](https://explorer.solana.com/tx/2s3S2mnkkU26aoixSpDSUae2YZgghPEnsrfC9qcJjaWapWaFqXKaCssehyJn4jNgMith7p7qyhsXUvxyrsCG3RRV?cluster=devnet) |
| ✅ | A2 5-of-5 (4 people + guard): accepted and needs every person plus the guard |  | 5-of-5 (4 people + guard): initialize accepted / one person missing: status Active(1797094052), execute ok false / everyone: landed true |  |

## A3 2-of-3. customer = an inner 2-of-3 multisig vault: install, pay, and fewer than 2 members cannot act

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) inner multisig 2-of-3 + 0.03 SOL for rent | 18210 | landed  | [tx](https://explorer.solana.com/tx/2kccZSJ8m1htUU2dvFsj8gnm6t81ALC7MoUCS7av5E6XM2FRJXMwtejJP36GeuVZysM56De78Xsa2CU9mqhBCw5p?cluster=devnet) |
| ✅ | (observed) outer multisig: inner vault (Initiate+Vote) + guard (Vote+Execute), 2-of-2, vault 0.01 SOL | 15838 | landed  | [tx](https://explorer.solana.com/tx/21d6XvEgGijLaBPMLfHg3x2N2bAnvyBhNh7bokmWG9Eojqd4aMA348BYwb3eudVTBGXtgvsBRC8nQ151UHrt1fnp?cluster=devnet) |
| ✅ | (observed) inner #1 install KOVA on the outer multisig (inner vault pays the rent): create + member 1 approves | 50600 | landed  | [tx](https://explorer.solana.com/tx/4Uoz3YPWosWTRTAjbq8f71ipYHyDBf5cEYQ9kK3jEzjHmWKtR8Xb91yDcEZWBWQbyrJPJcEchtzeBgGrMgrXqkQ8?cluster=devnet) |
| ✅ | (observed) inner #1 execute with 1 of 2 approvals | 18491 | failed: {"InstructionError":[0,{"Custom":6008}]} Program SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf failed: custom program error: 0x1778 | [tx](https://explorer.solana.com/tx/5cM4YYmdBc4YxwPjMJsagWvS4zCD8ZefeBnSbnDi5YUFwbrynM1hqWGYYUAuuhrJuZF4cHQdQsWr5Mc4NqDghCDF?cluster=devnet) |
| ✅ | (observed) inner #1 member 2 approves | 9493 | landed  | [tx](https://explorer.solana.com/tx/2SmwyuTs6hZuRHAT9ckwM9Dx2WQdVrdKxWX2nLZ3FvD2dJRhh1Nnc3Bvgi5Jx7R2D2vY4eMU8RE4PraBoxfK6Tm2?cluster=devnet) |
| ✅ | (observed) inner #1 execute | 55023 | landed  | [tx](https://explorer.solana.com/tx/56nKj3HZQMHh71DJuV4Gvg1iAAFAYeR8zzugaD4ErCCbqgK4TkMngVx5B124sVbQCkjhZ8pkKkSWYjEMpVm8kdpd?cluster=devnet) |
| ✅ | (observed) inner #2 outer #1 pay 0.01 SOL to the payer: create + approve: create + member 1 approves | 54263 | landed  | [tx](https://explorer.solana.com/tx/4XDwwvzDbMgmfyMMQKXx9JUtBm5BbmTR5LL6R3J3zPUcKNpjxamgpM2moPBX1F4aEuoyJ8fS3mgF6W81dSLGSoaT?cluster=devnet) |
| ✅ | (observed) inner #2 member 2 approves | 9493 | landed  | [tx](https://explorer.solana.com/tx/5E7w19vr2bvfmW2x7w8gbW74F3kHHJ3ZDny15uCAup36iU9bGt4ov3x4BHknPWHbCRCgcmYE1gcpQK9euTiM9GQL?cluster=devnet) |
| ✅ | (observed) inner #2 execute | 76997 | landed  | [tx](https://explorer.solana.com/tx/2nbb6QX3ExWYt4YVPPxSY3Xx4G4gtPwsQfG9EGrzr7BEqm1JAx5sQpjXJBgLhUwnfjfVcd3uKYQQKirMF3MWMcF5?cluster=devnet) |
| ✅ | (observed) outer #1 guard review | 41328 | landed  | [tx](https://explorer.solana.com/tx/32CMgXpcPm2MY6yNcbMbC6cZxkifQG9BvKZtTSusPbPtYP7AyM7Yf3eBnai6ahAsFjZhiVXxSpJEMbZ3R1DFewnQ?cluster=devnet) |
| ✅ | (observed) outer #1 guard execute | 79807 | landed  | [tx](https://explorer.solana.com/tx/R44s3EhtTCdQtPJdznKFPJ2cjdP1z2HhfhfuVnT42VyZ75j2yXw3W5J6C1axGQLhhHLXiC4KsRRTcxSdnFHR8rr?cluster=devnet) |
| ✅ | (observed) inner #3 return the inner vault's 0.0157757 SOL to the payer: create + member 1 approves | 52306 | landed  | [tx](https://explorer.solana.com/tx/SzSmGUjt9HKyCChZpoiEUQrg2rJRzY4Ga57nSWkQ9h8YAc8eKu2yfKYyvujThx6WHjcpy4ndfBxjAGfEyxYQSvZ?cluster=devnet) |
| ✅ | (observed) inner #3 member 2 approves | 9493 | landed  | [tx](https://explorer.solana.com/tx/2FjVyznbDFh3JU7zD3LA7FDLntEypy6S5i8tXpZ4yaWDTdg2jq5UZE7u9RWJL5JAcYP9sos348iQeQDmb4rZvtha?cluster=devnet) |
| ✅ | (observed) inner #3 execute | 20986 | landed  | [tx](https://explorer.solana.com/tx/5DsCWYW49V1Qrc24NVd1bQ7jGJb53HmbnQLk3ruNHFs2tPXuPHs8DuUYZT13jKxw5vgh6LbVBh3EPoKHGSgktC45?cluster=devnet) |
| ✅ | A3 2-of-3: the inner quorum installs and pays through the guard; 1 approvals cannot |  | install true / 1 approvals execute refused true / outer proposal true / after review Approved(1797094078) / guard execute landed true |  |

## A3 3-of-5. customer = an inner 3-of-5 multisig vault: install, pay, and fewer than 3 members cannot act

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) inner multisig 3-of-5 + 0.03 SOL for rent | 19030 | landed  | [tx](https://explorer.solana.com/tx/2Zhzqc2D2h2N9UG1YsVokjnv7HVd5U7ehhSc3LqBuPi9aYBTWEU79LRmJDApuXwWuXJASwxcAHWZe1vcySEKTn1i?cluster=devnet) |
| ✅ | (observed) outer multisig: inner vault (Initiate+Vote) + guard (Vote+Execute), 2-of-2, vault 0.01 SOL | 17146 | landed  | [tx](https://explorer.solana.com/tx/2pGhbRrNkucTxuqL9EseLZyKRngw2NHHtptL7zXL4HtnMpkwtxYoW8iGQZmYz7rH8W1C1QgtNLfCyf9gL4bG9kKt?cluster=devnet) |
| ✅ | (observed) inner #1 install KOVA on the outer multisig (inner vault pays the rent): create + member 1 approves | 65000 | landed  | [tx](https://explorer.solana.com/tx/49qQBULJHqtPPrbSmvs7eVatjf5ZK5JxRw2HNfaq2tSHz9bNx86Y6ddKwLE78XzmjpMBQi1oQDknxbRF2vppK5Gs?cluster=devnet) |
| ✅ | (observed) inner #1 member 2 approves | 9971 | landed  | [tx](https://explorer.solana.com/tx/57VHqrVYpjChqVULiEs6qcsSAtWeTzbFYK5Ae7LGHDuvT7ieTo8cWA9JfJUwkyy9iMwy5rwCURWdj5VqxrEVB7qR?cluster=devnet) |
| ✅ | (observed) inner #1 execute with 2 of 3 approvals | 19533 | failed: {"InstructionError":[0,{"Custom":6008}]} Program SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf failed: custom program error: 0x1778 | [tx](https://explorer.solana.com/tx/5SqE5HnDQKKqzGBfFKFnB9Dbhqn8qz7mT2nG1sjBtTXmsNdwQij3NjHpXZASy4kQFoXpjv8TJHT7zbKJ7fRQhZV8?cluster=devnet) |
| ✅ | (observed) inner #1 member 3 approves | 10577 | landed  | [tx](https://explorer.solana.com/tx/ptuevcSQyH3RFkQzu5aPZZ4mbgm2STWPLJyDYf7Y6cQLfbFKWqpXAiEjkKbuB83SRcDbgmUnVTZ72hvfXLoYBj7?cluster=devnet) |
| ✅ | (observed) inner #1 execute | 57622 | landed  | [tx](https://explorer.solana.com/tx/4dd9fDAfusFjJaXqyqcG4reLUJHAjeS8guU7MjTmtRs5PwU8gPoS1Hn8WM6pBnP4gCwtft4uJK4Zv874avZ19sJh?cluster=devnet) |
| ✅ | (observed) inner #2 outer #1 pay 0.01 SOL to the payer: create + approve: create + member 1 approves | 53663 | landed  | [tx](https://explorer.solana.com/tx/3Zv4vVvMpt7KuQRckgaioojm34KLLDtVD5UdUGu62TjYfMFvR3ZdnGNniACwx7y7HuMscTEJvYxfRWn5YB8XFNao?cluster=devnet) |
| ✅ | (observed) inner #2 member 2 approves | 9971 | landed  | [tx](https://explorer.solana.com/tx/PPFScPe949aWa6KofAMrGRA2uMeyNrzQdyVu67ovfqSAFC25ZXTNVW5Da4auBuCRDD4NqsSDz26EiubhKDQ24qe?cluster=devnet) |
| ✅ | (observed) inner #2 member 3 approves | 10577 | landed  | [tx](https://explorer.solana.com/tx/4dPWkf6M8wsHvxdnRfLDn3T1xkY1i5SGyJ9m7wihp1b8aV8WMScGCZvT17HrQAtBRxTwvGvcwyeQC2br1Sz935N4?cluster=devnet) |
| ✅ | (observed) inner #2 execute | 76775 | landed  | [tx](https://explorer.solana.com/tx/kQuZa2J18gtMHN2QG3koTCesh8rX6P4TFRu8rAgPpjjk8AiTgRJTx5sih7mpqhK51v6sN6QgvJY1Wu8GEhxne8A?cluster=devnet) |
| ✅ | (observed) outer #1 guard review | 41219 | landed  | [tx](https://explorer.solana.com/tx/38B9e5v9d7EpiMt3a2Z4MhpRnnavhdDm2mfBVAgssJXcTgjfjfF749xGSgbUTQVkSRRcwuss3Hxshu23LXqgut6i?cluster=devnet) |
| ✅ | (observed) outer #1 guard execute | 79747 | landed  | [tx](https://explorer.solana.com/tx/UG8gpK7LU8J2nwPzhMQv3EbuY6QSSDHw2ZHaJ9fbL9C43DR2EJSddeQuc4KKibb85HELm1GBXaVhL2qbPJn6B4x?cluster=devnet) |
| ✅ | (observed) inner #3 return the inner vault's 0.0157757 SOL to the payer: create + member 1 approves | 51706 | landed  | [tx](https://explorer.solana.com/tx/3EQ5MBHjpgd7Rx3NWJ9EcEVmKt5vQf9qU8Kgd25WcFRsJ1KpsVUGbtodKcj5JKwVA9epAntPUdirc4XgybUigNYB?cluster=devnet) |
| ✅ | (observed) inner #3 member 2 approves | 9971 | landed  | [tx](https://explorer.solana.com/tx/4e6fGDa8NTQGHseUF7Y7XMsSyvT6K5ULFziFfc1zXHW5sV8nqa3W5kUhoTQGX9Kjv14ECyr4tHpkGqKNnwx8mVBk?cluster=devnet) |
| ✅ | (observed) inner #3 member 3 approves | 10577 | landed  | [tx](https://explorer.solana.com/tx/4JitepiFJqtV6P5cnKfikHrTyEKQoeMR4J4YqjkqXH3usLdLX6vpBgmmw8tbnSgXidj2CqJUnJqwERc42ACUt3Lg?cluster=devnet) |
| ✅ | (observed) inner #3 execute | 22084 | landed  | [tx](https://explorer.solana.com/tx/3DzKxRit1GvxW7pFbTS3muN5ZinZaJnNZGxdcS3vv3y41AGXGSos6F7SAekNPSwoNotuD9HL1HMu6z71vwGLbTLp?cluster=devnet) |
| ✅ | A3 3-of-5: the inner quorum installs and pays through the guard; 2 approvals cannot |  | install true / 2 approvals execute refused true / outer proposal true / after review Approved(1797094106) / guard execute landed true |  |

## A4 SPL Token. token payments: a new token account needs the proof, the token cap (100 per window) holds at the boundary

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/4TW43S71VncD3kXbQMp6cBDQJo9C1g1WdqUo9F77feTXDFoLMAtWgAdA2EkGfopD9vbou8bw6X3BMmy5ZzZRXrHT?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26257 |  | [tx](https://explorer.solana.com/tx/2qo6HdYip1inUjs2vU4tujy5wAuPycwdYLAmTnwFCky5B74xgvzxuiCnyNVRun53UsgFyuEVbQvHQp3fmFkwtFV7?cluster=devnet) |
| ✅ | (observed) SPL Token mint (6 decimals) + vault token account + payer token account + 1,000 tokens to the vault | 31895 | landed  | [tx](https://explorer.solana.com/tx/59Mt8Lm2WjrivwmbADgudJmNSDFHqwGZB1mhpB9MopuqsF2t1bnUG2nGGqeDUWtSH3ZLVmtEoR5wowrN6iHCXHMb?cluster=devnet) |
| ✅ | #1 TransferChecked 100 tokens (= the cap) to a new token account: create + customer approves | 52456 |  | [tx](https://explorer.solana.com/tx/5hrgbzyyvtMYHA4B4s7f86cQwK828n9X5UhF4XWXUCqgmrWfRDkS5uRFQwEuBaB5KUxhfj5UyUJUxNevJwnWw5zj?cluster=devnet) |
| ✅ | (observed) #1 guard review | 41691 | landed  | [tx](https://explorer.solana.com/tx/3uk5vn5Q5wf3psMvHMHRne6BtjVN55A6avof6PXxsAA9ggH2wYiyA2W2HjJxbLNjEbQbNn2Nt15QfDR1xKu4GT6t?cluster=devnet) |
| ✅ | (observed) #1 execute without proof | 45913 | landed kova: execute blocked, reason 25 | [tx](https://explorer.solana.com/tx/2Njd9z2wAX2ZrryBDqW9CUx2Jzb3yv5beS9ZVkqydFSpYd5hyCWC7MWS9ZYobHuptTv5d93522jQ84ndhTQrsTop?cluster=devnet) |
| ✅ | (observed) #1 execute with the attester proof | 87015 | landed  | [tx](https://explorer.solana.com/tx/4b22en2uhVd9E3UHDRcEcMF8dQr9Qsm5KCjVQQdaiAR1iW9wdCYKTNaQJq4TEXoreo8Hf2ZUy3UdkAHyQbEKZJG4?cluster=devnet) |
| ✅ | #2 TransferChecked 0.000001 token more to the same (now known) account: create + customer approves | 46456 |  | [tx](https://explorer.solana.com/tx/3nA7pedrfs9aeuPMK1Yo3NnB7vNgGCH7RamarVh2uKiSNJc5Un6ps7G2BDJ192dmDC9v6GLsAH7jEbvCkEmtH6BV?cluster=devnet) |
| ✅ | (observed) #2 guard review | 47691 | landed  | [tx](https://explorer.solana.com/tx/3mJ9ePxrK1oWuKuVFgQpny2zpmhnZZxZhCBJBKiKraPgjAcc7uxd5MWPy2WcvcJ7d4q3FStXxeDsBkBeUYheGDGF?cluster=devnet) |
| ✅ | (observed) #2 execute | 35101 | landed kova: execute blocked, reason 33 | [tx](https://explorer.solana.com/tx/2qas89xQtQcY6HiibzvCWrRQ7JFzp9gTesncCMiLUEn1U2N84unM643xd438sFa77JMSKqSTnyUXSXY1VqXF7joa?cluster=devnet) |
| ✅ | A4 SPL Token: new account needs the proof (25), exactly the cap passes, one unit over is blocked (33) |  | review Approved(1797094122) / no proof: reason Some(25) / with proof landed true, payer holds 100 tokens / +1 unit: review Approved(1797094129), reason Some(33), payer holds 100 |  |

## A4 Token-2022. token payments: a new token account needs the proof, the token cap (100 per window) holds at the boundary

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/2UPgiBycnr6Z7HNhACx66HgDRjJukCVHBxHPiFziQcYhYHXdL1BM5h4TKNnryuMsTsU3nT8qfYkmjD7bMtD6SM8n?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27756 |  | [tx](https://explorer.solana.com/tx/4kgGe69JeoNLcj124nsh6u91Snwwht3gCFRhq2LF6TfwQrtxA1TQF3EFRTFqpMEkEVFU4EUqFe63kktXYRzcrWqY?cluster=devnet) |
| ✅ | (observed) Token-2022 mint (6 decimals) + vault token account + payer token account + 1,000 tokens to the vault | 38971 | landed  | [tx](https://explorer.solana.com/tx/3vjRNfKAWojT4br21J8j1QzbkQ3e6VTuTxLKEU5q6AQXsWAwBkRiHgYBXzoDHBTtSqUKH7xdgvvnGwWemazNPyRY?cluster=devnet) |
| ✅ | #1 TransferChecked 100 tokens (= the cap) to a new token account: create + customer approves | 46276 |  | [tx](https://explorer.solana.com/tx/esN1dLKXXGcwUXXLFQjePd8u2KTSuir7rJJfJmr4AEfm7oFPD2ssLUQXut93yyMZTq8bxzNYH34L88KTpAfd6kv?cluster=devnet) |
| ✅ | (observed) #1 guard review | 41807 | landed  | [tx](https://explorer.solana.com/tx/Kj4KUynyiUPC1oJwKnvgMEqFMfuYpXwycFsLvN2bH5p1HHVb8tXrKnM6BDWJmjPrmnzgZ13a4Y6zMmJNvrxvhKz?cluster=devnet) |
| ✅ | (observed) #1 execute without proof | 45818 | landed kova: execute blocked, reason 25 | [tx](https://explorer.solana.com/tx/4dJ6DwJNGsKkcBWZnSMEjD4ma2Ayu2AL55GbaBBNVmWPxfzz5BDQFkadF2oQs7T4Pb1cyJsyVWF4ySVEGbEhRPW5?cluster=devnet) |
| ✅ | (observed) #1 execute with the attester proof | 88807 | landed  | [tx](https://explorer.solana.com/tx/4ZxzPqPRfZkLtsaoewaigKJFuyPnPq2ifvBE6QT97Ttr9mRzrSG7T1Hjhq8QkWhsdTDy2nFqEFeGqrjdGWi7javM?cluster=devnet) |
| ✅ | #2 TransferChecked 0.000001 token more to the same (now known) account: create + customer approves | 55276 |  | [tx](https://explorer.solana.com/tx/3hmtNikZQuYEjqR3LgjXpVCJqoGcSDRy2CvenHbKRh7XF2eZGFcPj89zu7yhiYr894CNyXosgst1HiGgPDnmAQeY?cluster=devnet) |
| ✅ | (observed) #2 guard review | 43307 | landed  | [tx](https://explorer.solana.com/tx/4V4v6ptYBWwLL3gopNqXAZVppY5rzDtxFUk6Vs1Em3pg6xW86uAHaWA3aan9vAm79XvtjTB6Rq9uuL8WqmNchgc9?cluster=devnet) |
| ✅ | (observed) #2 execute | 35104 | landed kova: execute blocked, reason 33 | [tx](https://explorer.solana.com/tx/2dw8DoSfrvqk8w9c8hjpWD3sy1gL95hdUEX9pey9LmhadJXNz2adfV4wqq7gS3t3dqrNB1Emdd6X4cDSVgiTXLWM?cluster=devnet) |
| ✅ | A4 Token-2022: new account needs the proof (25), exactly the cap passes, one unit over is blocked (33) |  | review Approved(1797094139) / no proof: reason Some(25) / with proof landed true, payer holds 100 tokens / +1 unit: review Approved(1797094147), reason Some(33), payer holds 100 |  |

## A5. SOL boundaries: total cap, new-destination cap and proof threshold, exactly at and 1 lamport over

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/4iwD8uoeNLqKuoU2jNwgSKnsJCYVDGVANJY1FfEQ4KB2Hk49WL25QFoSrRWomNnDVZbUYcaonJr3QeQuED7bZuQX?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 29180 |  | [tx](https://explorer.solana.com/tx/To4nVGQM2WUjwQABQksJo15BHGonjBGz6YWjnAv1SdoWdAiDHetN76QgkLUjWz9BGA3T6LH5sR2V7mTeKkwF1tA?cluster=devnet) |
| ✅ | #1 pay exactly 0.06 SOL (= total cap 0.06): create + customer approves | 45106 |  | [tx](https://explorer.solana.com/tx/5UbgU31nuupGCUeCQMZqKAErkRyFsYkuqUGcXYmf4bXDvriPYKctPAy9QUHZRVs6d61aseZfNWydgPfDaYJwxAkt?cluster=devnet) |
| ✅ | (observed) #1 guard review | 41330 | landed  | [tx](https://explorer.solana.com/tx/2HwhdeZ63osoxS7h6DVoP6re9wc5fmkoLcj7ENHvZpTAHgA6vwYMhFS8EiwLXyCvVgc15hAyhib1Gg9QnXUJnyF8?cluster=devnet) |
| ✅ | (observed) #1 execute | 79807 | landed  | [tx](https://explorer.solana.com/tx/S2zWKTq5sugwKrvCoF2SWR2FnJr7yAjYP8oeWz1zpFjGv9jqHb6KHHKUr5t4udRsokQYpz9fjXoTKg287qoA1Mr?cluster=devnet) |
| ✅ | #2 pay 1 lamport more: create + customer approves | 43606 |  | [tx](https://explorer.solana.com/tx/5nPpSnNmEzFYSewgtXip1oXrG5uHZiWwebHhKEBPoAa3ipYaxeP3kMGFiH2uQPqHtaLZADMwH7vchswBhJA496m8?cluster=devnet) |
| ✅ | (observed) #2 guard review | 41330 | landed  | [tx](https://explorer.solana.com/tx/5yCxf5euaB2zccQ9MU87h6BvUYHE6M5UHh8pJTg8wqvbeH4CmFs11vVsC3KdMj3HYTvcAo28G3viVCWDvP3LpnuY?cluster=devnet) |
| ✅ | (observed) #2 execute | 45115 | landed kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/3bMt4hLfdDHmhByiajp2T55H8vt6BKXGWUiewBtpLnnCEPmAu9DCFEavYevebN1PdHsvHmg2T9RZBb6yt5qKEMjC?cluster=devnet) |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/2ZZUCCyQ2gWKfjYJj8UnFDSWJ3zRFVY1YygyMaZSjyYctMg5z7vXR3nx1L17CEhtGYQMkG7yS779UZp6SPLPSGpW?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27680 |  | [tx](https://explorer.solana.com/tx/PnVEXqiRs7jWneKRUMmxdNF6zH7SG6ZMdbaYb5Jk7bu9bJQ4EmTKY41BuNe8yxuBZpKMnQ1hFRxJYCDyxaCZ7Ty?cluster=devnet) |
| ✅ | #1 pay exactly 0.15 SOL to a new address (= new-destination cap): create + customer approves | 46606 |  | [tx](https://explorer.solana.com/tx/3KaYEh3o2A9JSWq628EysWRKBWeR6YAkbBGzvbZDZezDZQXbv6wBibRaEFsuWeD611DoeF9jXLFMKYGcfJBziKzR?cluster=devnet) |
| ✅ | (observed) #1 guard review | 42828 | landed  | [tx](https://explorer.solana.com/tx/5vpycjNZJuez8JKLHh6Wezf8FExsqYnBLjVTF5AYzdC8NmdnGaoV6PbyAFmihRFCyYyeaA5HyzpGpQtKteckg2sd?cluster=devnet) |
| ✅ | (observed) #1 execute | 79807 | landed  | [tx](https://explorer.solana.com/tx/3nN8tBFSPtPoXCcxKRduJh2r1JHw6RpaP4ixjsm1xfdBbrzAA4jEjZgjuJ13rQBixQotwC7aLxh4cw6zS5mYHCqg?cluster=devnet) |
| ✅ | #2 pay 1 lamport to another new address: create + customer approves | 46606 |  | [tx](https://explorer.solana.com/tx/2AxafukfNMm2YKrsbpW8fZAbDctYeHZnMvSdXFqcLtJoh5N5v44kPEQ5CzMnk9qfnfZXonoUhixVSpjS6pZp9F3d?cluster=devnet) |
| ✅ | (observed) #2 guard review | 41328 | landed  | [tx](https://explorer.solana.com/tx/5ULXiWdZE7YkzeSU3kHGLhK8djqjKQVcbg4Hy6uo6z2c765kj6vBkArLYxHnped2ULc12XkBrqUwBQcBjFEqYBAe?cluster=devnet) |
| ✅ | (observed) #2 execute | 45367 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/2eWyeZB1Y592giBcswHtS9Hi6RzdStwuKZgukrVqwd1NECwYxuzkJNU7b1HGA8tQLQjuMuFd37DMvS4tTDhSyVk8?cluster=devnet) |
| ✅ | #3 pay exactly 0.2 SOL (= proof threshold) without proof: create + customer approves | 49606 |  | [tx](https://explorer.solana.com/tx/p593PyVYy4wVpBc7pdVqFj66LdyNbqSwsfHXqxzEaExp2NixaJqFAFDgVkW38vbs68NHk8bEsUZ6EfB9Ta8r241?cluster=devnet) |
| ✅ | (observed) #3 guard review | 51828 | landed  | [tx](https://explorer.solana.com/tx/49RP9jkzLnwTi1ewunApSbZkmpK8Xn1LsemGytkkTC3kQcZq3rDQ2rDe3mnpNiQauZJYHnUovYKvQTx7768Prc31?cluster=devnet) |
| ✅ | (observed) #3 execute | 45119 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/2HeaPBmibkQtYDTaGTxLZfmMjRJ3SdGUfE3P3Y9fzcipVkNgKwKaTXcUZJmawU9rfS9dCPHzzJB5oYRUfcKBV9by?cluster=devnet) |
| ✅ | #4 pay 0.2 SOL + 1 lamport without proof: create + customer approves | 49606 |  | [tx](https://explorer.solana.com/tx/4DpotRW5o8azqA6LZznNrGoqCRBnWLrJcGUUJ11zib64u1aMQPUn3th8ZV3ZoaoBSeoCz7GXWW8T527J6CrdLepT?cluster=devnet) |
| ✅ | (observed) #4 guard review | 42828 | landed  | [tx](https://explorer.solana.com/tx/2U5wKLHi7re6tXdcprsPWxArLwavFYs5uJPcNsJsKuPXuxsLz1eqJBQUaSptQagasCJKRvDK4XUrymWFmUmVuXtU?cluster=devnet) |
| ✅ | (observed) #4 execute | 44437 | landed kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/22Rrf5WFnBSMHTkkemMGuB1UBMbLtKpsPvvTnEocu5rMA5H5J45XFQv65sfcSv9PGjYzZWbM5m1LUVBXg9seGKmY?cluster=devnet) |
| ✅ | (observed) #4 execute with the attester proof (proof exempts the new-destination cap) | 70564 | landed  | [tx](https://explorer.solana.com/tx/3igd7r8xdNWTTtYRJpXrsA8SCy3NWBseeUfyephpQjF2ZTpKefF8HHMsvWRCbFm6dX5MKFzoVFPt4dWDPhMLWdfW?cluster=devnet) |
| ✅ | A5: at the cap passes, 1 lamport over is blocked; 0.2 SOL needs no proof, 0.2 SOL + 1 does |  | total cap: at true / over reason Some(11) // new-destination cap: at true / over reason Some(12) // proof: exactly 0.2 reason Some(12) (no proof asked, new-destination cap stops it) / +1 lamport reason Some(9) / with proof landed true |  |

## A6. the same proposal executed twice: again later, and twice in one transaction

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/2xY2Mm12QpmiM1qV2C7YkJtHLnPqXU1BC9KLtdwDhWxSszQXsuAnKnYus7zRN7wLBynpAxZS9CHgiWPiRyZSoCCz?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 30680 |  | [tx](https://explorer.solana.com/tx/39FqXtjrr9AK6Y2XHFTPqQ7bXX7qpEcq4ECTV4caQug2Nwhp1WbTAia5iB8urpxUWuyHd8mFogNkEXNPzccjGNTL?cluster=devnet) |
| ✅ | #1 pay 0.01 SOL to the payer: create + customer approves | 45106 |  | [tx](https://explorer.solana.com/tx/2CvgsHy4LGrfs22KKJ9Mtgj9wjorx51aGNAGD17iDt4pnuPrGEYLvfTbt8RPD3Pn1XcxL2ESrZAk2EHdVjnCrTeB?cluster=devnet) |
| ✅ | (observed) #1 guard review | 44328 | landed  | [tx](https://explorer.solana.com/tx/38Q98KvDtXgwx3ccaFp25kWVVErVDm4MGAki8fppF6v9ogcir9AHNL3MaKodw5hGpJiEfN4MEmWqKceGQjMWnzxv?cluster=devnet) |
| ✅ | (observed) #1 execute | 79807 | landed  | [tx](https://explorer.solana.com/tx/2pEHGH5FiHG4bGWRNJETuJdpRXNNcG8eKjs34UHeTmqcGaye5ZDAakB2Lx5BMqE6qw4QsMNxXz6DetHdFstu7iWi?cluster=devnet) |
| ✅ | (observed) #1 execute again | 18696 | failed: {"InstructionError":[0,{"Custom":6007}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/2puAFhuWffV6NLakqp3edFFZHzwXf4YU5sWDsJEiiTh2SPn15ReZkLjTrq9BXVUyJhJvqRqsdfYpFppsbK2VgVvR?cluster=devnet) |
| ✅ | (observed) #1 review again after it ran | 13638 | failed: {"InstructionError":[0,{"Custom":0}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x0 | [tx](https://explorer.solana.com/tx/5SDvg6MdqNadH8vugtL2rcL4vkq4ajY49kbwhok67nYMi1Up8LQoaDthApiFna5h3fZVBbSRUSMHPd7rg5w9X5gu?cluster=devnet) |
| ✅ | #2 pay 0.01 SOL to the payer: create + customer approves | 54106 |  | [tx](https://explorer.solana.com/tx/2vARkFKaXUy2V52GX2ZWBFCDhE231to3HovFV6dHPyQoU82y6nvzXTh7QpCgATqSmDdZHdd7My5zfhvjWMGshKdS?cluster=devnet) |
| ✅ | (observed) #2 guard review | 44328 | landed  | [tx](https://explorer.solana.com/tx/2nr1qPNwZa3szwCfZ63N72ThUGKFvMnghGmibKEchjqkeS9bdcihh94p31ybCRM7iJ58HscW6ZKffhdKCgaFpGfv?cluster=devnet) |
| ✅ | (observed) #2 execute twice in one transaction | 87320 | failed: {"InstructionError":[1,{"Custom":6007}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/33ePpZ9sfCQfq2NBFigAytjZV6jNdSHrNLRo5zBtRYD7ci3gb2pNw32Bu4s18L7P1AY7kGBco3JXcH5vTNu1MegW?cluster=devnet) |
| ✅ | (observed) #2 execute once | 68624 | landed  | [tx](https://explorer.solana.com/tx/4RmTq1MUxYuJZf2HaDudhV6jjBxDncWFwEibjyXziPwSQiotEWSBTfDePRFnvNgPDHog9fefR1CVnbw2f93wkXLd?cluster=devnet) |
| ✅ | A6: a proposal pays once; a second execute fails, two in one transaction revert together |  | first true / again ok false / review again ok false / vault paid 10000000 / twice in one tx ok false (vault unchanged true) / once after it true |  |

## A7. an approved payment left waiting while a config change runs: it becomes stale and cannot pay

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 24838 |  | [tx](https://explorer.solana.com/tx/4iiXs1jpepVqnjX2DfJLbBhFg9C4Ptq2EUqinM7kvCDwHZCLBuKJcG9oA8YSiPdJLSyYi97YvLk7JNMQkNCEKKYw?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 30680 |  | [tx](https://explorer.solana.com/tx/iEQfSzRhxHruhboK9vUVfrGsjoUTVXfxHaZY38VGqjS1SAWjcTbJJzuae13JynC6pw21LYLbH7PWdR3psCB4TsD?cluster=devnet) |
| ✅ | #1 pay 0.01 SOL to the payer (left waiting): create + customer approves | 43606 |  | [tx](https://explorer.solana.com/tx/3ndi3mrf6MS1KF16oCkkJvHQP6xEn2nybpAHm85y5ewU4UqaCbuPK46UNxWh6xYwqNq5VSH3yE5LtSwq5Bp7C1qq?cluster=devnet) |
| ✅ | (observed) #1 guard review | 41330 | landed  | [tx](https://explorer.solana.com/tx/3n68SqVagzbjojYmR6hgZtNThMJENz6vt52CNkJCkcQaKk5W7nBgt9hWPMTiReE3MFw8TxYX4zYBSnFnebPAhBY7?cluster=devnet) |
| ✅ | #2 AddMember(K, Initiate only) (held for the exit delay): config tx + customer approves | 41178 |  | [tx](https://explorer.solana.com/tx/555HqfeFvv1JpsBHYeP6n6pqjKnXgmv2d5gcUPvYtPkq7hqbSEp9DRauAc6dydbYsWzcKXbeWUvPDVZbW867YhHr?cluster=devnet) |
| ✅ | (observed) #2 guard review | 40728 | landed  | [tx](https://explorer.solana.com/tx/25DiYffbLZXZzUouvtEaHtGxmSq4ycPdxj6C7BNYFuUh6BHf6v79m3PGmK2YQ2s5MRkuALfqX8pB7vhUYxH1Ndwq?cluster=devnet) |
| ✅ | (observed) #2 execute the config change after the hold | 48673 | landed  | [tx](https://explorer.solana.com/tx/38BgKbMhP7sQ8cDtRnn2MBa9VqkQoaWtnEGGp7o6UJvgkMUuYYHkbcsz7w2f8WHmSDf7dSYHP4PeP5jSLqNBQnyf?cluster=devnet) |
| ✅ | (observed) #1 execute the payment approved before the change | 31453 | landed kova: execute blocked, reason 28 | [tx](https://explorer.solana.com/tx/3jNrx7bP1wt6os7ddyMCtQ7fxoNqDMUktvJwL4tRPzLfsQCmfaxvGJpvpctSe2uxmk8gUWBvXEZWDmsaSdCLFYT2?cluster=devnet) |
| ✅ | #3 a new payment of 0.01 SOL after the change: create + customer approves | 47806 |  | [tx](https://explorer.solana.com/tx/56ENTuDu27nbR3NhPAVTxj85XeCKvE3y7Rb4pNRBShbTUBEwYXSxRs7XPdj3DtcKMmg31i67QwMGr8FWdCKx8ECk?cluster=devnet) |
| ✅ | (observed) #3 guard review | 43226 | landed  | [tx](https://explorer.solana.com/tx/e85fBRCvRyWhVcRmbDW6g7QD9woSJTwyF9ZxNvjTWuweNqxHRLMWDnni57XL55ExfSrp8V4QRKL6w8s4Mknu5Yh?cluster=devnet) |
| ✅ | (observed) #3 execute | 80203 | landed  | [tx](https://explorer.solana.com/tx/4Si2nDYFFrShSkZ9gKepjYAuVrKeu7igwSmDiHgrApTVDwmzSzNjukMUixUHNGoqn15gFzUDqyt9cJSDB2WqhUCU?cluster=devnet) |
| ✅ | A7: the change runs, the older approved payment does not, a new one does |  | payment review Approved(1797094229) / config review Approved(1797094234), executed true / old payment landed false (reason Some(28), ) / new payment landed true |  |

## A8. another vault's guard accounts slipped into review and execute

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/4PkzdWqBLQgYDo8sBiN4B1esAN6dJvvRPu64Z4nkfEqM1pupixAYGgR1cexMoo6Du1QRoGLP4PR87hLrRbvFTdiR?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 36681 |  | [tx](https://explorer.solana.com/tx/5DgmKbEhCgMMdvUJXG94eGwjDW8nHNdmtquDiGpNaZUVZqnnZ71wnnvEKarjHQNq7vYdbJ7aX338KC28yXkgEAkn?cluster=devnet) |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  | [tx](https://explorer.solana.com/tx/3sxAh61UPYXxx26R7zwAVD1CBMJNH6mG7ZGgQXSSBRhUQNnm3pWSoGaeW2b6JcckjGDyK6X5GSMqyQuo8Sd66tRT?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27680 |  | [tx](https://explorer.solana.com/tx/kx3hVfdtyVREmvLnx1MieoWNhDPQriEMqTwWRvtxxErbGoxW3ueWCCfMcD9RvVbWFZr5EywGT3nYAeCf8c2a2Tc?cluster=devnet) |
| ✅ | #1 vault 1: pay 0.01 SOL to the payer: create + customer approves | 55786 |  | [tx](https://explorer.solana.com/tx/3iakjerNYAa9XbqYXzZpcGPNiZfFZtGTrXgufqcnrwtXdV82LgXo9UNMxnvNtjk7GSCAbfyGYZGHRoScuQUYXcSp?cluster=devnet) |
| ✅ | (observed) #1 review with vault 2's config | 15519 | failed: {"InstructionError":[0,{"Custom":2006}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d6 | [tx](https://explorer.solana.com/tx/5ogsi9utRf8kdVu2cNKwNBjpmLVsEKHnPxtXFHRPyxrExrbNji4v3HpejSxXxHFu1iMuEdZbnLTnkDshhTss4ND9?cluster=devnet) |
| ✅ | (observed) #1 review with vault 2's guard signer | 25131 | failed: {"InstructionError":[0,{"Custom":2006}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d6 | [tx](https://explorer.solana.com/tx/QCKeMBJm3BB3ufTq5bkKha1GtTw5h3jTTamjbH2EowM3p6BXDtvJQgewfJfDyVz4RHxGMzHnv5JQcDjZWaTz8xg?cluster=devnet) |
| ✅ | (observed) #1 guard review | 48719 | landed  | [tx](https://explorer.solana.com/tx/3j7QStxMuQUvdrwnLf82VLkZk1gyzExmedUDqPif4tvfgaXo9Xm8zHFuHhhXJnsi7iMdJRxzCzALuFJiS8RThadU?cluster=devnet) |
| ✅ | (observed) #1 execute with vault 2's config, book and record | 9568 | failed: {"InstructionError":[0,{"Custom":3012}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0xbc4 | [tx](https://explorer.solana.com/tx/2Xtqt7FbmZD7SE4F5ShyfNifWbvcWk3PMBx4WJnZ8WTSB28vdA46EHPdk498thoM4jHujgDJpN6F62Bu8s8hvrNy?cluster=devnet) |
| ✅ | (observed) #1 execute with vault 2's book | 17823 | failed: {"InstructionError":[0,{"Custom":2006}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d6 | [tx](https://explorer.solana.com/tx/Fj2dfVizsRVrV47JSPt1V22ZN7mRLXVw8VMXtDC1wGfSDWssSR8gVrEaJPqwwkmvWUQAvuqB34TskDUR763NNh1?cluster=devnet) |
| ✅ | (observed) #1 execute with vault 2's guard signer | 16220 | failed: {"InstructionError":[0,{"Custom":2006}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d6 | [tx](https://explorer.solana.com/tx/wfeyCAY5fmqunSFyEQXzmToD1MAEv9W8vPhL8ksZqXqeXwink6xbn2WtusJ17cpdooUDqABnnQxhapqVfc4BDAk?cluster=devnet) |
| ✅ | (observed) #1 execute with its own accounts | 79747 | landed  | [tx](https://explorer.solana.com/tx/5wgD5SfLnhdm5MfxFxZQAfftCz6gokS9L6KRoAjdstjde112jKUaTfTtmnmcvNttwXtcDoSBJjuBVArrC6CPiBdA?cluster=devnet) |
| ✅ | A8: every mixed-in account of another vault is refused; the right accounts pay once |  | review with config 2 ok false / with signer 2 ok false / own review Approved(1797094377) / execute with config 2 ok false / book 2 ok false / signer 2 ok false / own accounts landed true / vault 2 untouched true |  |

## A9. a stranger pays the fees and the record rent: review and execute still work; a rent payer that does not sign is refused

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) fund the stranger with 0.02 SOL for fees | 150 | landed  | [tx](https://explorer.solana.com/tx/2vy2HbahThM1JjXGnthgk58UhmFBy63Cghi5J1L4JibMo2n51Mu5oJpvPrgcgCQqVb1eu4fD3jJUW6tLWB2ZmrWH?cluster=devnet) |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/4vUsxd8iuHbnvdSwZABguHu3xb9T2CoP2ZYcG9JiPpWEzxSRsst91SqAD9WTq2cjF3xaHw1ap6sVnuhAZWSfWuc9?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27681 |  | [tx](https://explorer.solana.com/tx/3jQje5jmqHw1eitaVHcv3GsUzhv2zFBRTfKqzxAUDdXsU2ivDVLtAYK2uJHxnpgn13kfwWDRfNghzdK8t5PzHm3N?cluster=devnet) |
| ✅ | #1 pay 0.01 SOL to the payer: create + customer approves | 45286 |  | [tx](https://explorer.solana.com/tx/4EDpYECDXXMKLk9UDbAVqDQdMuekMy9SPXJ6x2hwG499P12SGw4wYSrSRRPDHvL5H2bsDbEBtZJKmrkRAs1cEEEE?cluster=devnet) |
| ✅ | (observed) #1 stranger: review (fee payer and record rent payer) | 50217 | landed  | [tx](https://explorer.solana.com/tx/4Siz5u8nWyGXryfJWY7coDPzHY8qnhu2iajdatKqMiSHGuNQN7eSQZfxrY7ogQc3PuLQvREH7wg1Eu2W2aydck3A?cluster=devnet) |
| ✅ | (observed) #1 stranger: execute naming the payer as rent payer without its signature | 9847 | failed: {"InstructionError":[0,{"Custom":3010}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0xbc2 | [tx](https://explorer.solana.com/tx/4yXLMcwVmg5jb97X2hSh15oZz3zJ2wcWu8rnULUx2bPU38aqeuu7KV6VMFJQjMqP6eKNQCHv74Za5MZJDMamoW2i?cluster=devnet) |
| ✅ | (observed) #1 stranger: execute | 79939 | landed  | [tx](https://explorer.solana.com/tx/2eJhroNyUfTS24EGMwuVi9dEdmqEASYjndmP1ZiAWKZNCTYhx7ze1ikVHcKdZYF9u8odBYZCYHjbZNZhUhjM9vwM?cluster=devnet) |
| ✅ | (observed) XWbEJM… hands 0.01920735 SOL back to the payer | 150 | landed  | [tx](https://explorer.solana.com/tx/44K9MAMZvRfi9jw245pQmSjYe7An3HRYHU5xq5uRkn4f3mBshsUvsz6kZd5NWU9PBwCa2DBT7UmrQ2y83tVphLXR?cluster=devnet) |
| ✅ | A9: anyone can crank review and execute with their own fee payer; an unsigned rent payer is refused |  | review by stranger true / unsigned rent payer refused true / execute by stranger landed true / status Executed(1797094396) |  |

## A10. exit requested, cancelled, the wait passes (exit refused), requested again, a stranger finishes it

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/3j5VzvCAeJfveJSUrhB6RukqEoSdPWZu5fPkkKbw1F12JgoktJ9X65aFgQT2y51mTZgZ3t4veNmG2dkaK6H2en8E?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 29180 |  | [tx](https://explorer.solana.com/tx/3JYceeSsyseDJqr2fgARpAH6APKK3JPRTMAheiSFgSfGLd8nj5bDYVxPQc5Mcd1M1EJR5RhX5cCFvKXvEH2qYVPX?cluster=devnet) |
| ✅ | #1 exit proposal (guard out, customer 1-of-1): config tx + customer approves | 47154 |  | [tx](https://explorer.solana.com/tx/63J1hbfYLFjJ1qiw6ETYh76LL5qsU3jq5ounYfgw5PZofTfYrzSgbQk5Ta8MVynRMTDbKDxGzqzT7FMv7GFk3Ahm?cluster=devnet) |
| ✅ | (observed) customer request_exit | 16985 | landed  | [tx](https://explorer.solana.com/tx/41r8AzvQmwsvtkXW6sjjA6Qfjapj38EothKJuAfQ8aietZQYbdmMj9VxzkhcDDKkqxDgS4cakCAhC8bD9m4KXgDf?cluster=devnet) |
| ✅ | (observed) customer cancel_exit | 16524 | landed  | [tx](https://explorer.solana.com/tx/612tYrJg5NYJTAzsXF28ioffqmgZMTXXYNSjPZEdLUcv2Zj5BQWJc3qnDUUqARuJx9v9ZERkwTwJYaoi8jwC2Exc?cluster=devnet) |
| ✅ | (observed) #1 exit after the wait of the cancelled request | 11930 | failed: {"InstructionError":[0,{"Custom":6011}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/2FFfKVWgAEyzM5aJWei5X6iAkeTjFanjQnPTbgXKq8MX29ZfQmMmxdT7KiKHL9T5pL8jNnw1DPpiSZrXHxjaHe6c?cluster=devnet) |
| ✅ | (observed) customer request_exit again | 16985 | landed  | [tx](https://explorer.solana.com/tx/4icRCp8qSWEwmWWCaPmr4jsCT1nSNhpz6gw8NKkcVdCzdxsDQyWrp4bwz1yJRcLiU98gZ8TreydYn1NN8S3q6gfj?cluster=devnet) |
| ✅ | (observed) #1 exit right away | 11932 | failed: {"InstructionError":[0,{"Custom":6011}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/5mqvdfhFp3CMELh1DVK63pe287vnCCFLuc1kkSLRSk7BLixgTMMouQN5M4Z7q8MQBmRquwqVxtzBxAhqtUbTLG4e?cluster=devnet) |
| ✅ | (observed) fund a stranger with 0.01 SOL for the fee | 150 | landed  | [tx](https://explorer.solana.com/tx/5s8aL4TUEERr7VZpjLEYcW87NSgSzDdq4Vg8L4ay4VZPeyvpUavcNg1CNw9BPjZ45SkaXzoppR255HCB9YFLGyPj?cluster=devnet) |
| ✅ | (observed) #1 stranger: exit | 48654 | landed kova: guard exited | [tx](https://explorer.solana.com/tx/5AnqWZt95zdwnnsUyyn7AgEdiRQy93C8Rs8h5Di6bhJB2K7HDKdZoS9EmPGYDpDEc4UeiCwgDtxB3167UuEtZUeG?cluster=devnet) |
| ✅ | (observed) BCSs4r… hands 0.009995 SOL back to the payer | 150 | landed  | [tx](https://explorer.solana.com/tx/poS9cdd7YgSy6QQuvrL8y34UEgp538nJGLZZwJ1ZwU6Jk3jD9fL9LrgwJ7r6MWGC7BoJgDSL1UyUN1fbrBcJ3Ba?cluster=devnet) |
| ✅ | A10: a cancelled request cannot be used; a new request waits the full delay, then anyone finishes it |  | request true / cancel true / exit after cancelled wait ok false ({"InstructionError":[0,{"Custom":6011}]}) / request again true / at once ok false / stranger exit true / threshold 1, guard out true |  |

## reclaim. the customers take the vault SOL back to the payer (normal paths only)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #3 94E9JW… return 0.01 SOL to the payer: create + customer approves | 46786 |  | [tx](https://explorer.solana.com/tx/4GZsBe6Y45iyNNdctTwxficEwZetKZaBrGtrxzxXvwyQgSKB1Ae6m4TftFToKezerAc1oGKDabRvpiNSvPqeCc5g?cluster=devnet) |
| ✅ | (observed) #3 guard review | 41219 | landed  | [tx](https://explorer.solana.com/tx/4N4myLBCzar4VbaH1evA8ibhK3ZNT5Ex77BSJfZYShvY6vHxjZK1EUs8BnJarHhPfqX12J5T5ycVyFpQmWpkGFeA?cluster=devnet) |
| ✅ | (observed) #3 guard execute | 45229 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/5VRfp5A87hwpwfx9UKsrn8x7dE7CPcxxXdGJ6acDH8S3jryrmL9RQXjzYqbFqzeJr6KsQLZj37MzPv62Czm3pZyd?cluster=devnet) |
| ✅ | #4 BZdXKW… return 0.02 SOL to the payer: create + customer approves | 47806 |  | [tx](https://explorer.solana.com/tx/2udDZjfsrVEkVyzS6totq7BR8UmBbGdxdPi4zV7eky41EFPizTRE4Z5wDUq8JwQGkexbAuSE22TnmK4NB6DcD3JL?cluster=devnet) |
| ✅ | (observed) #4 guard review | 41726 | landed  | [tx](https://explorer.solana.com/tx/9TE4zG8kM68aS8D99cCy4MeAh9enmdZ4k8yqozYRNp6MpBA4uQ7AbETDzJFFrT3urVeapEowWSpHsXJwnB2eScy?cluster=devnet) |
| ✅ | (observed) #4 guard execute | 69020 | landed  | [tx](https://explorer.solana.com/tx/4BuX51qQ8HW1V7yXRbHFDLARBEQdDRf6CyhQfhwQByWtt3n4rhtd7nNLB8MYVyQvcY31J91kWwc9E4JhkWK4SQMh?cluster=devnet) |
| ✅ | #2 GQnUkW… return 0.01 SOL to the payer: create + customer approves | 45286 |  | [tx](https://explorer.solana.com/tx/33znz9VZ8bZbyab3q1WwnF2eagvZ47kbuRLLLDRF1WHFMg1s4GS6skvbXN5wNZCYpodjToqX3ye4wVAEAbqWMaZo?cluster=devnet) |
| ✅ | (observed) #2 guard review | 41219 | landed  | [tx](https://explorer.solana.com/tx/NKhDRCq8mq8apE6auSHZMsZGW6xibepKjozXYu1EVcwujVkqRjZcDrFAyBHxXMPopLYLr69rVqJweWfNZtzfCjH?cluster=devnet) |
| ✅ | (observed) #2 guard execute | 68564 | landed  | [tx](https://explorer.solana.com/tx/xJP5vnVmBZdhYVBeV2obTu7qioWPx7UkFXnUFGP9ydPp93Zq4xXKRRfafMtuqP4v5YxCbw7BQ8eXwBo4kW83duF?cluster=devnet) |
| ✅ | #1 2TRmzY… return 0.02 SOL to the payer: create + customer approves | 45106 |  | [tx](https://explorer.solana.com/tx/4P5CFo8xXUPSu6e96J6gcbSVTCNuwgmbcyjnuKmDptnhVorQsQW8UKkA34gFYMMwoG39BDfieSSHr9XohFh6K781?cluster=devnet) |
| ✅ | (observed) #1 guard review | 41330 | landed  | [tx](https://explorer.solana.com/tx/39LUsNj6J5cMhv7R4m61Cj1FHtw1kq3173R1fNsUNL6nqcq2AbXQkVkdKavvEg8VgJfjzQsJW3dFy4F2ymqFYRqH?cluster=devnet) |
| ✅ | (observed) #1 guard execute | 79807 | landed  | [tx](https://explorer.solana.com/tx/5r4GfihjjQBhftQM4yRWxS6YmB3kod6YgnTZtqPUvAsaoui5iT3Krg1oK4cSRMxuRAvLJJNtJgSfHAg9H9Ak3Rv3?cluster=devnet) |
| ✅ | #2 F4dTyY… return 0.01 SOL to the payer: create + customer approves | 51286 |  | [tx](https://explorer.solana.com/tx/2DrgPqzFjFmjsiw8x9QEHdtptB8V8kZeLj4dbxjuFpxHjUTfuXKiowBTbwrRBF1aHRTLPAFhMupKTqnwVTRyDDU?cluster=devnet) |
| ✅ | (observed) #2 guard review | 41217 | landed  | [tx](https://explorer.solana.com/tx/2rrQE12WJyiRwCvt9cDhPL7iDTwrqm2Uq4TEVFKQSJPK3A6W5L7exRVzFvh9YkoiasGn1hymUECbWEFHEy1pq4Co?cluster=devnet) |
| ✅ | (observed) #2 guard execute | 68564 | landed  | [tx](https://explorer.solana.com/tx/EgEc7MmvN6efUM1xNnqBn1bhZWtX4QJdGhnzY3BagegDrK77Qmyi3Ty7gTbYeBQDNkpNyrjbUJ3SWfn1n3wosqG?cluster=devnet) |
| ✅ | #2 3xes4H… return 0.01 SOL to the payer: create + customer approves | 45684 |  | [tx](https://explorer.solana.com/tx/5fsD4yN26BLAX6nEUpB1v4zTUssTsKF4hAKHddsowyswhQ7hhps6EB6RZ97717RePSQykLqREydwrqFyqdz5tvc?cluster=devnet) |
| ✅ | (observed) #2 customer executes at Squads (guard gone after the exit) | 19888 | landed  | [tx](https://explorer.solana.com/tx/5w86vHAkeyzKfASBCSMiuCXFpugQHhqcDwG4UCmsxUVM57HhVu95fFKGdt5KreCCBqiwg3gnecXZ2i6k1HozBTsd?cluster=devnet) |

## reclaim 1. close the review records of finished proposals (rent back to the payer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) 9Xged4… #2 (Executed(1797094022)) close_record | 14032 | landed  | [tx](https://explorer.solana.com/tx/46ztqaXBw9eTCEHymzDgW59Q2crfUkAQoy6cQS867GTykXFS5rdfcX6fGhpydsWw42WbWQDYefsc4xThCmuR926A?cluster=devnet) |
| ✅ | (observed) 23nGQE… #1 (Executed(1797094048)) close_record | 15571 | landed  | [tx](https://explorer.solana.com/tx/3puTMaTNMaRrwe9BdDYSNdpoEqksc3mKNt8wavR38dZeYM5cqYFNQgApPVhKvV7UCEFpPP3VSnxDJHS28c4QFU35?cluster=devnet) |
| ✅ | (observed) 3P6tzJ… #1 (Executed(1797094062)) close_record | 12649 | landed  | [tx](https://explorer.solana.com/tx/3wbwDvDtPFRxnVhLw5Y59zBULUfFSkJuz9wesS3oTD8vzs9TDuTYK9RW4rG1QZMYxq31faY6zFcieiwgPmrKitWc?cluster=devnet) |
| ✅ | (observed) fbCGoZ… #1 (Executed(1797094126)) close_record | 18532 | landed  | [tx](https://explorer.solana.com/tx/2vwvAW7ZvYV8Bucuy2Zoz4NuKfbkdse2HUNX7m3raNw4CWgva6PK38yZ9S7NAiGBxJXDb5cfHCLH3JFdi2tGGbQW?cluster=devnet) |
| ✅ | (observed) 8XTtku… #1 (Executed(1797094142)) close_record | 14032 | landed  | [tx](https://explorer.solana.com/tx/2vC3f3Wnebm7evVRyDgEgEj47Vvm9aX9YV7T513sHymHEQoABoqLdRKATWv638TtzVr5N1gQgEhxVvK82qiCB7u5?cluster=devnet) |
| ✅ | (observed) 9H3WX2… #1 (Executed(1797094160)) close_record | 15532 | landed  | [tx](https://explorer.solana.com/tx/2Lb4rwsEQVuhacEtrURP68fiSASVsm8PzRkvNt78Hp5nXobpC2zBhRfMaXQ1n6vcZfMu5bV56U8HJ99jQLRN5ruj?cluster=devnet) |
| ✅ | (observed) 62wwJN… #1 (Executed(1797094176)) close_record | 15532 | landed  | [tx](https://explorer.solana.com/tx/4Sh4RzEpeJZAsJmXiwHmoFfayBdVwW4nwNA1veyFXbRvJWJ6ii2hDGn7Tyw4X9h585aWsjH1sjp8ZNctbzJkSHdm?cluster=devnet) |
| ✅ | (observed) 62wwJN… #4 (Executed(1797094205)) close_record | 15532 | landed  | [tx](https://explorer.solana.com/tx/5Mvz6GfXcTZ7kMp9wNKUaebJ5VC9fMGo4NbKuSyfe65abtDM1KxWFHSktctmksoyYDi3A7d8q6LQhKBZxx8j4iLw?cluster=devnet) |
| ✅ | (observed) FZ29ff… #1 (Executed(1797094213)) close_record | 14032 | landed  | [tx](https://explorer.solana.com/tx/2MfWJbccmpUuKwDCeoiFdPnqDTDQ1zNR39u96hN8gChrmw4d5KS2j7S7rbDysw6X46Z44mKQwwZPb4o1Yfgrbp1?cluster=devnet) |
| ✅ | (observed) FZ29ff… #2 (Executed(1797094222)) close_record | 21532 | landed  | [tx](https://explorer.solana.com/tx/2PkdaQq4Cfu56fDCUbnue4Uxz14PjcXb3EwSdf1j5N277AUtdaea2Y17V62vKe6vJvrHRXyoN2C6W3HoBNA6kkJz?cluster=devnet) |
| ✅ | (observed) BPwHhN… #2 (Executed(1797094358)) close_record | 18532 | landed  | [tx](https://explorer.solana.com/tx/2HaUeS4AefB5nidC5M8fQWHQB8iLaW1UZDs8SMLrzHeMXvWYc38GGKRyrdmjkZ9yKrqn2bhE2jZrgqsm7zkzu8vx?cluster=devnet) |
| ✅ | (observed) BPwHhN… #3 (Executed(1797094365)) close_record | 18532 | landed  | [tx](https://explorer.solana.com/tx/5tHJ69WvQ653dHfQ7HrKLXNda8ts79YqGtGfscGVRjwczaWRmLeDaBtsc5NxhXWkBo2gJTTroAnPUYeFmV9NjMV7?cluster=devnet) |
| ✅ | (observed) BPwHhN… #4 (Executed(1797094685)) close_record | 18532 | landed  | [tx](https://explorer.solana.com/tx/3vUAU1h77giVnfkUsqvnpZSFot2NpN2a4UngYxAXqdkXLm7Yix33UUNDt5AtcsL1QY1DuYhkT2CRttUvj7ZsYgPH?cluster=devnet) |
| ✅ | (observed) 3YbM5Z… #1 (Executed(1797094383)) close_record | 18532 | landed  | [tx](https://explorer.solana.com/tx/3SMMcQydKP2KCp2xKx5P75eHyu1hv6QfzNwdbWgYJfuGCTjGk5CZaDdpsX1PkBb1ub7G7h8KrADyjUgV6QzRaEp6?cluster=devnet) |
| ✅ | (observed) 3YbM5Z… #2 (Executed(1797094690)) close_record | 20032 | landed  | [tx](https://explorer.solana.com/tx/3rgmujAuB38PwMwd1x2rJh7sEK4c9Yj3n39ugzsPBYs7rUHDjvtNiiRARUU1LHLURDrqaeyrycnoR3zb4vtN7wjG?cluster=devnet) |
| ✅ | (observed) H7mJ9T… #1 (Executed(1797094701)) close_record | 14032 | landed  | [tx](https://explorer.solana.com/tx/3WbUpFPJxqBByeF8mRqFNheu8D6u3aTNRgVzNwReS3uiWvGoNNKkRk2TSKVCJfG6VZ2tXeL9cTpeawBjVwjqyfAh?cluster=devnet) |
| ✅ | (observed) G9SVW9… #1 (Executed(1797094396)) close_record | 9376 | failed: {"InstructionError":[0,{"Custom":6005}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1775 | [tx](https://explorer.solana.com/tx/QzRYVjxyJbgawBzKUoCiDgus6CLTm2AYcDuYBrhpLNYCe9VQ7UhfrkRETfC5CLeknRj2et4q1dwaZvSNWYKf3CQ?cluster=devnet) |
| ✅ | (observed) G9SVW9… #2 (Executed(1797094706)) close_record | 15532 | landed  | [tx](https://explorer.solana.com/tx/4ttVBUUu3dD4RNhZrMue4k3Bufw7zQSNgvBCNJWAsmT2XJjAEXZvnvsnKdQbktQqGmKZenCSkbvqptTw85vbT1Kk?cluster=devnet) |

## reclaim 2. close the config and book of guards that exited (rent back to the install payer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) 3xes4H… close_config after the exit | 9803 | landed  | [tx](https://explorer.solana.com/tx/3CmcPZcgFKFtZSgWozwZo9zQa9xRqPynS4qA8DUypSfShHTu4QMKqfNjewn7aGH6ic7hMtvPh4CgkJRbgpiBUeqx?cluster=devnet) |
