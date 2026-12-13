# KOVA 12-13 audit scenes A1-A10 — devnet prod-AQvb (둘째 프로그램, 운영 하한)

chain: devnet · steps 176 · pass 176 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ

- [] payer balance at start 17.148 SOL
- [] deployed guard AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ programdata bytes after the 45-byte header: sha256 4bf7c1eaab8221bc
- [A1. one proposal, several payments: the guard adds them up, and a blocked proposal pays nothing] multisig 6jFj2sci83rDQsrWrK6H9ALgVpJhkRX73SfzQ58ZkVaq / vault DdXcs7s9HNQiTve8v2LuznkvNUEnbdTC8M6FHJKErkHL / guard PDA 7ZtL71nHd35XwzSsmAzs1PvibShxi13UqcTZebXnpcA9
- [A2. outer multisig shapes: 2-of-3 and 3-of-5 with the guard are refused, 3-of-3 and 5-of-5 work] 2-of-3 (2 people + guard): initialize refused ({"InstructionError":[0,{"Custom":6000}]})
- [A2. outer multisig shapes: 2-of-3 and 3-of-5 with the guard are refused, 3-of-3 and 5-of-5 work] 3-of-5 (4 people + guard): initialize refused ({"InstructionError":[0,{"Custom":6000}]})
- [A2. outer multisig shapes: 2-of-3 and 3-of-5 with the guard are refused, 3-of-3 and 5-of-5 work] 3-of-3 (2 people + guard): initialize accepted / one person missing: status Active(1797094802), execute ok false / everyone: landed true
- [A2. outer multisig shapes: 2-of-3 and 3-of-5 with the guard are refused, 3-of-3 and 5-of-5 work] 5-of-5 (4 people + guard): initialize accepted / one person missing: status Active(1797094813), execute ok false / everyone: landed true
- [A4 SPL Token. token payments: a new token account needs the proof, the token cap (100 per window) holds at the boundary] multisig FjshSAXNuSLRJ57hW2viwomqMUM9iLX5yXLV4MZxpPZG / vault 9iboSTeikBn9htrHiBBu5RgczBayx95YWTAr1Fwkfas5 / guard PDA 7pvqwc3nB95E9rQCPwq4uQuG5VgYg4vYqtAA55wGbcKs
- [A4 Token-2022. token payments: a new token account needs the proof, the token cap (100 per window) holds at the boundary] multisig BwNd3rA2oiHksV4Q4ZdQfidB7hmUDyCAywmfs9vmfFxd / vault 831FWXSpwDKxvh2SVrBpJUTCXxBevx4zfi3fHNwuf1Rp / guard PDA HCdznnBWwVP1GeePUTKj9pDoHNSqU7HfiJv5Jgd8N7uU
- [A5. SOL boundaries: total cap, new-destination cap and proof threshold, exactly at and 1 lamport over] multisig 8UHcf4nPYHB973WTnqDxdFSBSn6uhQPq6TjFNBaw2taz / vault GTkbDGNfCDcSJSpY1S3fRMSGTegyDodvbzzqLY2nkTkf / guard PDA 24C7m2845rWDEg1u3yLyziYL6Ctf9bU3S8bcRnSNCyCN
- [A5. SOL boundaries: total cap, new-destination cap and proof threshold, exactly at and 1 lamport over] multisig 61QKMUJcAECow2dz4SzovrDyT7BcWnXFFv4Uz85UcZuB / vault 9S4DKuzUGAKYkKpXQBGg8r8CCp8g9YPTeFJG6v7Nv1R5 / guard PDA 9d8vSNAEwcq6hW2QQXtYhkUdKP9pKEgGAY3hgCyKrMMg
- [A6. the same proposal executed twice: again later, and twice in one transaction] multisig 8a4ULDrMNiPoi5SWDBuBb47Zjwazp8WNJ1WS9wdyGnGU / vault AtBBb2j5zKmCSyK1Vm8T6NsUwm5skWgKfQ9Syjiz34TH / guard PDA J8Gd8EH8mdfsmaZh5Vj9qjdV8L9JMAsJofarakmt7p4K
- [A6. the same proposal executed twice: again later, and twice in one transaction] A7: 운영 하한 devnet에서는 설정 안건의 탈출 지연 대기(24시간)가 필요해 건너뛰었다
- [A8. another vault's guard accounts slipped into review and execute] multisig CvXFKc8ovGTPyDVyxm4K8Q5G4Gee7Hqf4P3kpJgb8Y3m / vault 4BF3nbykHVP182V2q7CUib9uX57BR9Z4NosoKs8Dyt6E / guard PDA 71dzpbxgsbchPvUG1ucLx3JV8pmqGzhvz8wsSPXJa9NP
- [A8. another vault's guard accounts slipped into review and execute] multisig H7sKx6zW4FzjXffDCKwTiMeGuGj8czgAw5onjXP5EKJg / vault Gc5CjaHh8E9KSM563janhHHwfxk4yqwZGoBMJtcWBDqa / guard PDA 5S3sPdLftpe8cqTLPYgq53tCrraUZadaEDMSoxGoyxRc
- [A9. a stranger pays the fees and the record rent: review and execute still work; a rent payer that does not sign is refused] multisig 8EgPidFF16zndjRT3fitDveQ8fNquKtpA3qJm7d9rFme / vault F2xeY3S3qU5VD9XtcMSTDBoAsrdVvaTj41swd2ibvV8q / guard PDA BUD6rXdkLjDC36pBZxy1RFcEYoX6A3XwWxKRB5JNXcjE
- [A9. a stranger pays the fees and the record rent: review and execute still work; a rent payer that does not sign is refused] A10: 운영 하한 devnet에서는 탈출 대기(24시간)가 필요해 건너뛰었다
- [reclaim 1. close the review records of finished proposals (rent back to the payer)] reclaim: 14 records closed, rent 10887100 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim: config + book rent 0 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim total: payer 16839537567 → 17037437842 lamports (+197900275 lamports, fees included)
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] payer balance at the end 17.037 SOL

## A1. one proposal, several payments: the guard adds them up, and a blocked proposal pays nothing

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/2822cyT4L3cHkQe1wB7DUbt6ie2RhauQeqZadpMeLEs8aGCAxrpNLd32LmSRDro9RL7aZ7SN9Rsd2dgrFsE3T1rc?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27577 |  | [tx](https://explorer.solana.com/tx/4n1dPvLCmyBhpy5yHJpHAAPgju8VbvhhEYTRtwj1S1kCh9bPqhum6xRLYoyPh9qfDcjCdCxu9qRs6Uh7hej6your?cluster=devnet) |
| ✅ | #1 4 payments of 0.04 SOL to 4 new addresses (sum 0.16 > new-destination cap 0.15): create + customer approves | 56054 |  | [tx](https://explorer.solana.com/tx/5KNxTWt14qfmoNK7CM7d3tiGsy4QSCJq8hLfrqWJekJbaxxVmtjBHAFv8P2nhpRYe5zPMFuDVQq54jLVJ7zwfZod?cluster=devnet) |
| ✅ | (observed) #1 guard review | 43027 | landed  | [tx](https://explorer.solana.com/tx/3VyyqUke4UsRHxaFJRoDHQGL3jYZii6zHTPaY5dwD6DWpLiKFkuAZyt27FY8f7x2nwz9ixfLb2H3qRr9uCevZFDb?cluster=devnet) |
| ✅ | (observed) #1 execute | 83552 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/2W3e2yEYUY3KvLFDGTmqQQfRdw998uLR2mzJ5qdU36Lix1fJGjixFbDASapMFceDoXBmSywMdVWers9ExGA8VvkY?cluster=devnet) |
| ✅ | #2 3 payments of 0.05 SOL to 3 new addresses (sum 0.15 = the cap): create + customer approves | 50762 |  | [tx](https://explorer.solana.com/tx/3imyuUBYoqm3aoXYAn4XmLfaaNdmcoY2bZ6HgkhWkXKZNP5Gt2kq3dwDeh7jE5zFTU9Ye6dPzPXvfZDdzbrVSNSc?cluster=devnet) |
| ✅ | (observed) #2 guard review | 42457 | landed  | [tx](https://explorer.solana.com/tx/2aCWstrHP1bhmcBsaN7izxTwDnNDePEVBwTYaBQ8jSgTXLqsQBiLRBWNETjsj2U7p6zDvKqYzv7ucTB2qty41e54?cluster=devnet) |
| ✅ | (observed) #2 execute | 137585 | landed  | [tx](https://explorer.solana.com/tx/4gDJTHVewQSKdqpGpxiZu6Wk8YjsVqKLdUuZ7h31hDJRxAgqcQEYs6EVNnMt7uz4n7JqLVrbkBvhPfxLzZUdp6Fp?cluster=devnet) |
| ✅ | (observed) D3JNcQ… hands 0.05 SOL back to the payer | 150 | landed  | [tx](https://explorer.solana.com/tx/5J2cJsMNc8M3JrkFyM66M8JwAg38D7ocbpyaMmQDuvSkhqwgQDzCoLQfYsrtgDCHcHgWqBUGfLMFQ36kY8Uo2sJ1?cluster=devnet) |
| ✅ | (observed) 7LvERc… hands 0.05 SOL back to the payer | 150 | landed  | [tx](https://explorer.solana.com/tx/6tLj2tBVV1oHsi7uotktKZiREgRttHQKm3YT3MqiwbF88MkHrKAJuWksDag4VfbLV62R6fRSMqJPMTPVxD3mTzz?cluster=devnet) |
| ✅ | (observed) 3WmiQu… hands 0.05 SOL back to the payer | 150 | landed  | [tx](https://explorer.solana.com/tx/22xxthtq6kbqEzihyM7p1YBJ37PJYJcLDWo9agk8qkkqq2FTWAW484eAuWGmhxuUT4Wz9eBTUSVCXKuQWbB6zoch?cluster=devnet) |
| ✅ | A1: amounts across instructions are summed; the blocked proposal moved nothing; exactly the cap passes |  | 0.16 split in 4: review Approved(1797094779), landed false, reason Some(12), paid 0 / 0.15 split in 3: review Approved(1797094784), landed true, paid 150000000 lamports |  |

## A2. outer multisig shapes: 2-of-3 and 3-of-5 with the guard are refused, 3-of-3 and 5-of-5 work

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) Squads multisig 2-of-3 (2 people + guard) | 21078 | landed  | [tx](https://explorer.solana.com/tx/55jZhzXXijPp9f9ja6yVdMTsGaBg7M6GQJgVxhoDqVuJ68mq1zg3F26iGU8nzjKZXZ53ypHAguS5yf149UUmwfJE?cluster=devnet) |
| ✅ | (observed) KOVA initialize on 2-of-3 (2 people + guard) | 20663 | failed: {"InstructionError":[0,{"Custom":6000}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/LJGDpi1EA3mdZhbysdevSnAYh1kiBzcCcN3mZFpFF3mPTA39vTue6Z2CPxU8AmgHHd6zn59LY4SEFJ2dhgEq6Gz?cluster=devnet) |
| ✅ | A2 2-of-3 (2 people + guard): refused (InstallInvariant 6000) |  | 2-of-3 (2 people + guard): initialize refused ({"InstructionError":[0,{"Custom":6000}]}) |  |
| ✅ | (observed) Squads multisig 3-of-5 (4 people + guard) | 20434 | landed  | [tx](https://explorer.solana.com/tx/5zTNeswddmCmCYEeZxL5DXCyECZi786Hmp5yvaSjco4Kccc8ZCNXpQWQmaFzQt67DBKKoYKrAMVhGY2dAsTtMUjf?cluster=devnet) |
| ✅ | (observed) KOVA initialize on 3-of-5 (4 people + guard) | 25315 | failed: {"InstructionError":[0,{"Custom":6000}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/2u83kdgBtbukNjr4ZdY2y7RpDVJsBjdWzSZpB3cXmoYLEtdKVtssmJXfodJANAewdRNg2aYuEGuDxAsEH8oqsCmx?cluster=devnet) |
| ✅ | A2 3-of-5 (4 people + guard): refused (InstallInvariant 6000) |  | 3-of-5 (4 people + guard): initialize refused ({"InstructionError":[0,{"Custom":6000}]}) |  |
| ✅ | (observed) Squads multisig 3-of-3 (2 people + guard) | 16791 | landed  | [tx](https://explorer.solana.com/tx/3r7wUB3Cg73ofnBABRe4cKNWaXRFDan8s17ugKECmBfzAcaKK5wUiPQMaCv5RYFApd3tsVH6aFyreJNyxRkivjuU?cluster=devnet) |
| ✅ | (observed) KOVA initialize on 3-of-3 (2 people + guard) | 27647 | landed  | [tx](https://explorer.solana.com/tx/3tFp7Kk976Soe5DStJnKa2KHmGawUrtYqUaXYkz1h99qgSDBDhU6zHMJC311CaXw1FPgjWX9GBmVS2qDB5h93EQp?cluster=devnet) |
| ✅ | #1 pay 0.01 SOL to the payer: create + customer approves | 56806 |  | [tx](https://explorer.solana.com/tx/3yphhsfjFuVGC16MoHHE2kRztK5JeeomVKPteWYi4a8M6jBNr8HgLAkjhAYkqhE5Z5DFvv4NRotsaPdH92mYfFwt?cluster=devnet) |
| ✅ | (observed) #1 guard review | 41446 | landed  | [tx](https://explorer.solana.com/tx/5xNnZH9rBC1UtcSzu833NebFMD6J2xdUM9xV6v9h4MGN5qGAGREmEBry4nATuj15sqeCuu7LfKvSCTYkzCKnzxvJ?cluster=devnet) |
| ✅ | (observed) #1 execute with one person missing | 18741 | failed: {"InstructionError":[0,{"Custom":6007}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/3GRwdVGh63artAwbLGJTgZGftNsjxN4NRjCu4zE9XmSh6DbQBRGUGZ6eTj1cPnnLxMHUUteEiAcZdUZWcKMDhnF2?cluster=devnet) |
| ✅ | (observed) #1 the last person approves | 9881 | landed  | [tx](https://explorer.solana.com/tx/2bpga4EmTi3TymxNoz7yuhCSKA4jtUAYfx5Pe3mp3V6BCC5yoKJUzXreepy6cEtdLoCa1Zma4jHZxfr4FAQbci1H?cluster=devnet) |
| ✅ | (observed) #1 execute with everyone | 80642 | landed  | [tx](https://explorer.solana.com/tx/5AvZUCBHZTxbSAYcS1qPy1FU1k7aBZx48GuvVCqjxxXDwmpVvcLshBkBRe2wcnHm8k1Z8vZHxRCwTy3yC3bjXcW1?cluster=devnet) |
| ✅ | A2 3-of-3 (2 people + guard): accepted and needs every person plus the guard |  | 3-of-3 (2 people + guard): initialize accepted / one person missing: status Active(1797094802), execute ok false / everyone: landed true |  |
| ✅ | (observed) Squads multisig 5-of-5 (4 people + guard) | 31030 | landed  | [tx](https://explorer.solana.com/tx/26J7Jb4HkVE7uYK2hxbSuj5axewdVKdCSkg9f2DtCseqHTRmngHXAPQuMpJWRewkxQQDsRLnbGosGa6YKBQFxw5t?cluster=devnet) |
| ✅ | (observed) KOVA initialize on 5-of-5 (4 people + guard) | 32298 | landed  | [tx](https://explorer.solana.com/tx/2sirqNfUJjpTs4mfvNVh5FwsH8QGN8P1kxdkQjTG5ZXtA4x9PASJB2k5peTmFUn3L6Q7aqWxqRqkBqTbwTKhG1Bj?cluster=devnet) |
| ✅ | #1 pay 0.01 SOL to the payer: create + customer approves | 56206 |  | [tx](https://explorer.solana.com/tx/4WPCQmmuHU5L3uvsKQMNrK1HqHkDzEAA9HdAvLF9pH8UoKBqTtBUhtWqif1S45HTDP35qWkNb73z4pn6EV6wgfaV?cluster=devnet) |
| ✅ | (observed) #1 mTiyXu… approves | 9971 | landed  | [tx](https://explorer.solana.com/tx/3yWswg9AMvkjjwqpw7cpQCvg4pmxpBJhzhkkyEnMWuKmGcMjj5FMPB46zYLi4bnNL8qZmdk7Fadv91QboTuT9RyK?cluster=devnet) |
| ✅ | (observed) #1 GZfii7… approves | 10299 | landed  | [tx](https://explorer.solana.com/tx/23SHzZ5TExjDUJnnaZJHyxLCnPVX1q8b2qH85Vvq5H9gcxg6umFFYScyPS4AjYKiRMyV1BsmJJKmEkZzKmUTnraV?cluster=devnet) |
| ✅ | (observed) #1 guard review | 44741 | landed  | [tx](https://explorer.solana.com/tx/2BgA4p3UPH5vxkVAWpk9Kvp99twfmjC3sgYwoDMdLhEuBF6e4DJPPfJfzXZrBT7d4r9WYzt3Kn3c5Kf2JeSbxVzG?cluster=devnet) |
| ✅ | (observed) #1 execute with one person missing | 18911 | failed: {"InstructionError":[0,{"Custom":6007}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/5T6ZQy9Xgo5uZUGRvrPHKeG4BqFJGPgJVAGY8S4wkRgzyX9BED4VnMXpK5CYTLToTek7Y5145k6u13GfEb9QqSxU?cluster=devnet) |
| ✅ | (observed) #1 the last person approves | 11458 | landed  | [tx](https://explorer.solana.com/tx/56ARXPWSYJPE9PEorfRJGeUY1bpsKWwZBm9gvUqX6p1xbN19Npc16oTJGEaeA1VKq8H2XzGWpXsfeAjYc1F2AouE?cluster=devnet) |
| ✅ | (observed) #1 execute with everyone | 82314 | landed  | [tx](https://explorer.solana.com/tx/3DgfKFLouQrvSCodzLsWGPnWzCUZxE6oAFqa1V5MdrsS71DEsv71mJrzsf83P2mXz14oRusoWeFpY4p41a6rkwZ4?cluster=devnet) |
| ✅ | A2 5-of-5 (4 people + guard): accepted and needs every person plus the guard |  | 5-of-5 (4 people + guard): initialize accepted / one person missing: status Active(1797094813), execute ok false / everyone: landed true |  |

## A3 2-of-3. customer = an inner 2-of-3 multisig vault: install, pay, and fewer than 2 members cannot act

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) inner multisig 2-of-3 + 0.03 SOL for rent | 22791 | landed  | [tx](https://explorer.solana.com/tx/5DxjKTz2R8XcwwhBRxRXb8DjUQspKWD6H2yxL5R9hR1jyLNdHguY6VYHuF7rxAGhAhh1cAm4Jm5TjHVWMdQjSXbu?cluster=devnet) |
| ✅ | (observed) outer multisig: inner vault (Initiate+Vote) + guard (Vote+Execute), 2-of-2, vault 0.01 SOL | 21646 | landed  | [tx](https://explorer.solana.com/tx/49dWp9UEzK1yS4svXKhqKPsVArXu9SgN5QsrFoTMooztt4yuaowxgxdWhXXGhYwKzxyCLzrwTUHsg23KPQALQFDs?cluster=devnet) |
| ✅ | (observed) inner #1 install KOVA on the outer multisig (inner vault pays the rent): create + member 1 approves | 49100 | landed  | [tx](https://explorer.solana.com/tx/e61QjTegr6DQDCSzFYBx1GcbTUHtek659anisXEsc3Nn22ghz7YSCVydZQ6Pj19ginHdfQVLPk27N293C367sSS?cluster=devnet) |
| ✅ | (observed) inner #1 execute with 1 of 2 approvals | 18491 | failed: {"InstructionError":[0,{"Custom":6008}]} Program SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf failed: custom program error: 0x1778 | [tx](https://explorer.solana.com/tx/53tC94MzmfmcNKrw8AnpyKh85Kc5vjUAeDFd4L85sovHyVy49kPcFM57R6XT1rXgLhFZq6bEMnwczLVc4SyTZj4H?cluster=devnet) |
| ✅ | (observed) inner #1 member 2 approves | 9444 | landed  | [tx](https://explorer.solana.com/tx/2Ghwawe5QvaV1QjTzeCJhqicqd9hrfUHSi6pNupLH4iDQdA7KpHNYRPpVsbqQYnEiMJgddZupKcpLy47LzQENmWN?cluster=devnet) |
| ✅ | (observed) inner #1 execute | 59421 | landed  | [tx](https://explorer.solana.com/tx/aR6A6L3ogRoLZY6w2a52NYcRSmjcweUdo2xPNwvi8UHn5C7q2G6dgJRPjp2pK38JYQdnhDFC61BnRA7EDaMhnTj?cluster=devnet) |
| ✅ | (observed) inner #2 outer #1 pay 0.01 SOL to the payer: create + approve: create + member 1 approves | 57263 | landed  | [tx](https://explorer.solana.com/tx/55Qge7SiRDkFB5UTpsMVn6gM5zuMYrpGMcyzLBstE4dSQM8aq48eDxqkc9xPXfWE5GvuJmunFb5Xkd6fVKee1a2t?cluster=devnet) |
| ✅ | (observed) inner #2 member 2 approves | 9444 | landed  | [tx](https://explorer.solana.com/tx/46MJV2hJPPqeysNzhB6QJVjSC1YHKZaTmyR1HuuGRBeBGAyA6sW2gKMtkWdFJXCKCy7JB5ucCguV1v3vZ5zFdXHL?cluster=devnet) |
| ✅ | (observed) inner #2 execute | 78677 | landed  | [tx](https://explorer.solana.com/tx/yy8xZsSAZz7YYW9VSbveXdnqJyrc38MZ7rBEenjwj7z8oshq8SE6oiaswdG8NiFDe9fo2VSmKNXBUrt8jTPTaSD?cluster=devnet) |
| ✅ | (observed) outer #1 guard review | 42719 | landed  | [tx](https://explorer.solana.com/tx/5db9P6CdEFM3cGAzuVoVsDJgQ9ZQJWn6vso5b9VNociYwKSPJrHdCEExqysrJB6EECrDybgCNt9kxJUDtxtW3cXH?cluster=devnet) |
| ✅ | (observed) outer #1 guard execute | 79747 | landed  | [tx](https://explorer.solana.com/tx/4nvmkzYqyJjd5wUZZvvnaioPnAwV8QobPtfqrZKahFSux4SkLV4Mi6sCDnqoZ6qdWNEtZifEfa8vWteMHA7Z1VK6?cluster=devnet) |
| ✅ | (observed) inner #3 return the inner vault's 0.0157757 SOL to the payer: create + member 1 approves | 46306 | landed  | [tx](https://explorer.solana.com/tx/2ZyLqPN8LwKgc7ZwKkMAxEVsRkyzHNBMBRD9ZjTPpR4xKVaz5Z6sP4yxPECWGE8xPbyWFSkb6o5S2h69tVQR2T4g?cluster=devnet) |
| ✅ | (observed) inner #3 member 2 approves | 9444 | landed  | [tx](https://explorer.solana.com/tx/3e4xdnUocMCPqQzpdpTWj6B4yxKHDsY7zDqmuwNfoMogkLGxAmLVv3VgZEZtMWREciqvQoWcRTJSrtcqjeXWWChM?cluster=devnet) |
| ✅ | (observed) inner #3 execute | 20986 | landed  | [tx](https://explorer.solana.com/tx/oTm5q8YGpACtb78YXU6DpNMGUVvTCAEiQRZgH8LdwPaGXp95iZ6GZhrJu2AMvWwnLeRcyeRhUCUFbDTBsoKsRR6?cluster=devnet) |
| ✅ | A3 2-of-3: the inner quorum installs and pays through the guard; 1 approvals cannot |  | install true / 1 approvals execute refused true / outer proposal true / after review Approved(1797094838) / guard execute landed true |  |

## A3 3-of-5. customer = an inner 3-of-5 multisig vault: install, pay, and fewer than 3 members cannot act

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) inner multisig 3-of-5 + 0.03 SOL for rent | 23752 | landed  | [tx](https://explorer.solana.com/tx/3iTX36yNxd8kRwVsvJojfECvCSzdEACUA9JStac9pcu52omsz8nwb8cfhuV8nzXqxrKet4ctdBQgb8yh1ghkEfrT?cluster=devnet) |
| ✅ | (observed) outer multisig: inner vault (Initiate+Vote) + guard (Vote+Execute), 2-of-2, vault 0.01 SOL | 17338 | landed  | [tx](https://explorer.solana.com/tx/5H9dcYFnFernuxYvwk5SG1hBUFtzX4EeX9bVvBgwNYFFNsV6NCWBi3x37KBtF1qKZycYZKNX2yXaN6smvvAsqcco?cluster=devnet) |
| ✅ | (observed) inner #1 install KOVA on the outer multisig (inner vault pays the rent): create + member 1 approves | 54500 | landed  | [tx](https://explorer.solana.com/tx/ttgEiBWEREejtJrxKyqn3LXp676cRMUnqZxnS5rZWjrAbca65X7w4mLR4PsHDG4tvWBPMEP1TAizL9FCSczHbVx?cluster=devnet) |
| ✅ | (observed) inner #1 member 2 approves | 9862 | landed  | [tx](https://explorer.solana.com/tx/5poWt2EYwog5K5diwCCJ4niNVjfMfZByZ5UidJDU8Rn8UQRtK8P8mA69mSXc36eFM4cJfR5y35yGzWgkFErtv8Co?cluster=devnet) |
| ✅ | (observed) inner #1 execute with 2 of 3 approvals | 19533 | failed: {"InstructionError":[0,{"Custom":6008}]} Program SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf failed: custom program error: 0x1778 | [tx](https://explorer.solana.com/tx/2xRRWRf7otnr1yCvgsG6f4BQ4rVKAfqmrwovMnArA7sxRetJqHqfGAsHs1ntp4q2qgeJPjq3owvWViZZJHAK5vHG?cluster=devnet) |
| ✅ | (observed) inner #1 member 3 approves | 10719 | landed  | [tx](https://explorer.solana.com/tx/WiqoidqiJRphqZw7GyPnZTbMxzuMu2G1knMsJ4ogXM9cmhPhqn2QP4irSbywAd7DcsmecvMnTxuxhhCu96DT8zk?cluster=devnet) |
| ✅ | (observed) inner #1 execute | 65018 | landed  | [tx](https://explorer.solana.com/tx/25eK6NDERYDFgqzqK3N9BEuVszVAAS4W1nFpsS8TasbUfgQCPXgQi2UjAQa4mLGsFZyusJMWtKyAwRwupfEyR1xy?cluster=devnet) |
| ✅ | (observed) inner #2 outer #1 pay 0.01 SOL to the payer: create + approve: create + member 1 approves | 56663 | landed  | [tx](https://explorer.solana.com/tx/3PCsta6LVFRawRpfo95DS9YGMEREotqKUcFhJ1tzEFQseVpUAy65aP53VYBjWyknaw1hqfXY7wM931GLGMPmAKvK?cluster=devnet) |
| ✅ | (observed) inner #2 member 2 approves | 9862 | landed  | [tx](https://explorer.solana.com/tx/5FjF66jqHhbLybBVLiUegQRyhRo2Fq747Du8mLZU74YHLQxFTzQFs64zzLQfF7R6oPmMd11uwCPhZKgPxS5w69is?cluster=devnet) |
| ✅ | (observed) inner #2 member 3 approves | 10719 | landed  | [tx](https://explorer.solana.com/tx/36oc4qRqgzjbMDnjfVaMccmrqSTr1rr2kjon1RkajPNZtHnfYf1XEZaoXQi6SzUGM6Z9ADzyepw8xfTaj3UHqaVj?cluster=devnet) |
| ✅ | (observed) inner #2 execute | 76595 | landed  | [tx](https://explorer.solana.com/tx/2o8CcHcziMXTNwAReaANRFcwHEyunD43rsVR7VmiQDTebzDGc3R9fcTveN2TrABSEiY2bszzhVgnSTn9FF4k6zPw?cluster=devnet) |
| ✅ | (observed) outer #1 guard review | 45830 | landed  | [tx](https://explorer.solana.com/tx/4VM1qBRVTqnMDTfiKzd2W4evsu3E8BMooWTQwm2xSQkbUvc7sui5veZxfWCiEHjykx5zgcyyiAiQkhFoBdwk1or8?cluster=devnet) |
| ✅ | (observed) outer #1 guard execute | 79807 | landed  | [tx](https://explorer.solana.com/tx/4Ff13FF9hZ17v9vkWFmeoaUbrgonrw79gK2eobmURJumTUbcqCWRs9Ubi79wSwCjbgXhEWSpXYJc9mcej8mGahvF?cluster=devnet) |
| ✅ | (observed) inner #3 return the inner vault's 0.0157757 SOL to the payer: create + member 1 approves | 47206 | landed  | [tx](https://explorer.solana.com/tx/5tR62SXhr9tdR8VHrztybL4SyGJJAzb3V1pihtYFaYWihAWdk1RuX9WhNGkxEk97xdbfzqWtxpL5q4FTjDLAy5Ub?cluster=devnet) |
| ✅ | (observed) inner #3 member 2 approves | 9862 | landed  | [tx](https://explorer.solana.com/tx/2nbQ2Rb4QmCk9rzjKmu1cWTzHj6b3AvjSbpbMQPNfHzn1iPmT4zS5RFuFbuqtcZCLgdkUUWBad6bEkUqiHvFY4Uh?cluster=devnet) |
| ✅ | (observed) inner #3 member 3 approves | 10719 | landed  | [tx](https://explorer.solana.com/tx/4SKb1Tftuqnr9GE3opnmi37PfQLpNF3E4ax61ju9w57gPnaHDZt5xa5KvGebzYDNgQ6Ji5KY8sMKmtLXpXQS6yBe?cluster=devnet) |
| ✅ | (observed) inner #3 execute | 22084 | landed  | [tx](https://explorer.solana.com/tx/311VFJ2eym9QRoHvYLQLdTpSPziCxMdWRrfuuuvEeEvf1PEYHEQa1SDN9Rt1hmdcsPq8oo2jLfDtPxB28VxDaDaK?cluster=devnet) |
| ✅ | A3 3-of-5: the inner quorum installs and pays through the guard; 2 approvals cannot |  | install true / 2 approvals execute refused true / outer proposal true / after review Approved(1797094862) / guard execute landed true |  |

## A4 SPL Token. token payments: a new token account needs the proof, the token cap (100 per window) holds at the boundary

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/pHuBUYJtfwUmEtbctznm2ztEPi6DzUPphBhppMQtL7HJV64rEKLptB14CPx4TAurpTdJdfKfPwTz7zeAAwF4ZH9?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 29153 |  | [tx](https://explorer.solana.com/tx/43XsbghR5bFGAKWSBuyCgLuNiDXBZ9qJCZodZvv8x2ELM7XWcx3s1Pftp6xBurnGKffbUCEBoDrDDMdF1YxzfTpW?cluster=devnet) |
| ✅ | (observed) SPL Token mint (6 decimals) + vault token account + payer token account + 1,000 tokens to the vault | 27395 | landed  | [tx](https://explorer.solana.com/tx/zb6MNhk3QUS4gvRaAheQZM8fZU1RoBmpLQg7ie4QEkZs4BbtsrrvQgEpizZp6PXKhoDRmqYhAV4RpZPxXCnHEqV?cluster=devnet) |
| ✅ | #1 TransferChecked 100 tokens (= the cap) to a new token account: create + customer approves | 52276 |  | [tx](https://explorer.solana.com/tx/3LXJqxTmurJoLKAwWYuH7pqKaV5kbSg1EzhvsDgGs3Dkr2DCvEqKG9i6rEW1giaM3ya8VxRPESq9R4E86oe1Nfrg?cluster=devnet) |
| ✅ | (observed) #1 guard review | 41802 | landed  | [tx](https://explorer.solana.com/tx/5qouwB3z5FDmTptEsfztY5rxKN6wXC9XM4ZFmoTXhXK424HiE1T2QA4SChvT7UfPts6hFkpKNHEXtU97FHc6cvDx?cluster=devnet) |
| ✅ | (observed) #1 execute without proof | 45857 | landed kova: execute blocked, reason 25 | [tx](https://explorer.solana.com/tx/48HUTba3r9einHLQyDjuGo2w3TCszS82wRgtTAZDFzbM7WDG95LeUF5fHG6fKmZYi1VuNuuccKYCvxTHACS2ZYjq?cluster=devnet) |
| ✅ | (observed) #1 execute with the attester proof | 86963 | landed  | [tx](https://explorer.solana.com/tx/23J944gtjTqjiTe6NjGxh8P26wuY62Nn5j5obcTJCdovzYmUc4AxQEGbF6T6Lgz85MyZGzDvXPDSeVyV2VMpBzCA?cluster=devnet) |
| ✅ | #2 TransferChecked 0.000001 token more to the same (now known) account: create + customer approves | 50776 |  | [tx](https://explorer.solana.com/tx/BHgPANoL9UnAwpNvRVgzu4pXaaAF9FywMThXWt3DjSHALd3KEXoarYJjGVdpJrjcmpTsR1WBBVrftkP9rXZoKQQ?cluster=devnet) |
| ✅ | (observed) #2 guard review | 41802 | landed  | [tx](https://explorer.solana.com/tx/3XAt6pCcS3aKnAf1dMKYsMqesVakE6SpcAyuoZK6quNDwF95b1rfMsWP7sMuVs9Hw2vHWjj9nSFHiAf4d6HVvChZ?cluster=devnet) |
| ✅ | (observed) #2 execute | 35101 | landed kova: execute blocked, reason 33 | [tx](https://explorer.solana.com/tx/2eqrKDU8mgCyCLdRDrnHxmZG7reRdiKZKAav5xFo287ob5sD3hEjw64dgnJDCMJxwFgQRcTY9y8zrgPx48t82N2W?cluster=devnet) |
| ✅ | A4 SPL Token: new account needs the proof (25), exactly the cap passes, one unit over is blocked (33) |  | review Approved(1797094878) / no proof: reason Some(25) / with proof landed true, payer holds 100 tokens / +1 unit: review Approved(1797094885), reason Some(33), payer holds 100 |  |

## A4 Token-2022. token payments: a new token account needs the proof, the token cap (100 per window) holds at the boundary

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/m294G1xQ8ky6xHfe8EGQjMLGaA5sgATF9hVWTAufFD1nYVX2QMRD6pAb5FHCqZccDuzXfWiWYrJUEbUvmykTjNZ?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26154 |  | [tx](https://explorer.solana.com/tx/5YRZEkmBcf7or8b23X7ptQ4BWZqSpyEzGhGASt7s38vf29vXJsHoRnPugcRTTKzpbYa8byoTjiCtoXCw5WmHiHor?cluster=devnet) |
| ✅ | (observed) Token-2022 mint (6 decimals) + vault token account + payer token account + 1,000 tokens to the vault | 37471 | landed  | [tx](https://explorer.solana.com/tx/5kahT2NtvQsqbajY29faNEQJVpYLeFZ5YQSoarDt2zhGeMBQsFowvrZWTAdoWDUF3PvRjkwTHgZdYPQvFhyVPLUK?cluster=devnet) |
| ✅ | #1 TransferChecked 100 tokens (= the cap) to a new token account: create + customer approves | 49456 |  | [tx](https://explorer.solana.com/tx/5XGTN6cwEhs1NZcchS9z8FAy38yR8M9BBk1VPTAZ1cVJkptvB4HjbBFbgtxtjsk2BwCh4vpnAZfpCVNhHQkmu7pA?cluster=devnet) |
| ✅ | (observed) #1 guard review | 41696 | landed  | [tx](https://explorer.solana.com/tx/4Y4wNHx7skUKyCY3Bft4zuANVb56e8GG8ZdJnEXyHcdUMdPP8Br31wFWJwrjpkPYLJJRG67ACUQaSk2szJoQ2aL1?cluster=devnet) |
| ✅ | (observed) #1 execute without proof | 45958 | landed kova: execute blocked, reason 25 | [tx](https://explorer.solana.com/tx/5Z8YeomC2GS95u8yHTV2tWiD1ky8GFu4Cw7KeHD8CGKJy4o2KCbRcjB1md1Fwup2pLBR1ExDLWaoMW6i2vw46M8j?cluster=devnet) |
| ✅ | (observed) #1 execute with the attester proof | 89027 | landed  | [tx](https://explorer.solana.com/tx/qHiCKfJPC8JKjtUyp6CnfxDVYNzABDaYwF4CT5WdvvfJ9zGfonQVxWU5Z321eSTqfoproBHy1yN9BzupCu69FSH?cluster=devnet) |
| ✅ | #2 TransferChecked 0.000001 token more to the same (now known) account: create + customer approves | 47956 |  | [tx](https://explorer.solana.com/tx/3zBsaMDeKUMNsHixC7JWTuqLCZ3LD1qXbF15jAWgXkV1MZYvPGEfw9NFPnxtromX1DTgoRMZJJkoZiTdPFgiLC1F?cluster=devnet) |
| ✅ | (observed) #2 guard review | 41696 | landed  | [tx](https://explorer.solana.com/tx/3qxmF1Wn1MmPjghAHVwN44MAtx6TCrxWMtvoDNNk26CefegBfhZLZanRen9M8pHp5TbNHx6WCaovtBHd2wen6Y9b?cluster=devnet) |
| ✅ | (observed) #2 execute | 35104 | landed kova: execute blocked, reason 33 | [tx](https://explorer.solana.com/tx/47cTj4YiSkMyfFFD7ExzejB7xoWxgQSAVzAQ7J2UipRVg6hbtopebGp7Yi249Fh9eKrhzU1HAtGXTHeJrNNw7PWs?cluster=devnet) |
| ✅ | A4 Token-2022: new account needs the proof (25), exactly the cap passes, one unit over is blocked (33) |  | review Approved(1797094898) / no proof: reason Some(25) / with proof landed true, payer holds 100 tokens / +1 unit: review Approved(1797094905), reason Some(33), payer holds 100 |  |

## A5. SOL boundaries: total cap, new-destination cap and proof threshold, exactly at and 1 lamport over

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/3XSv2j7kBCTJcDMpP2S1gWZJWrt2ZM2XjouV4XQpJEy8onoWqZkYt5bdUoBVsvZCgr4QuoH6UqhTJqKkEd4U6UVL?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 30577 |  | [tx](https://explorer.solana.com/tx/4s4v18PFLRQbQK1WKfK1wX9rH7t7MHSUmXfKidB48vJgwyKVBLN7u1UPnXc9WY2eV8wAQrKjszRnc4yrs9QhaLi9?cluster=devnet) |
| ✅ | #1 pay exactly 0.06 SOL (= total cap 0.06): create + customer approves | 46606 |  | [tx](https://explorer.solana.com/tx/4UvURZmNvU3SdFwQ38UGakadYzeiFVKdH4mhizU1JFMYY7b34Jg2x1yK2ivVrSHNj5VzvomFdVidyZsgoNnept4n?cluster=devnet) |
| ✅ | (observed) #1 guard review | 42828 | landed  | [tx](https://explorer.solana.com/tx/LPXs8y846bp7UVyTt6PjQe8F26UT124N3Fuc2cPztg1zsbAmPmBB5PhzBLrbvccBCFWrgPpmJBZ2g2zzbrV7UqB?cluster=devnet) |
| ✅ | (observed) #1 execute | 79807 | landed  | [tx](https://explorer.solana.com/tx/439VjGcXMMfkh3UcJCkU4mU4ZkBuzWcMRrE1tVDRz8NrDkkfWTy1aYVi6duNfTjHtGQmt4Hr2NReB3zhyH46VzLf?cluster=devnet) |
| ✅ | #2 pay 1 lamport more: create + customer approves | 45106 |  | [tx](https://explorer.solana.com/tx/tML1TKytKJ33ri1ah9qb6nZe1T1evdepfvkv8abPE6f1eUrxMAiQhHgeqvkpJ6uP3kmEWVBJnTYKt6nUpQ2JaPL?cluster=devnet) |
| ✅ | (observed) #2 guard review | 41328 | landed  | [tx](https://explorer.solana.com/tx/4CtTWeaPy2kqUBxaUXtQhFAfAZ3froawsXmLgYhVHoj7xBZATid3ouqdooU1aZdkbRUmsSQ1Con4DAiP9M115pDL?cluster=devnet) |
| ✅ | (observed) #2 execute | 45115 | landed kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/4EfLFMwwtfBzeghuBQZLXWY1vbCxPV8Ldykz2qAmGJfEhMktYgYN5qgQV1862DjVm8DzKr89FDkGULFy4QoPjvje?cluster=devnet) |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  | [tx](https://explorer.solana.com/tx/gG6iViPFGqQnToL525G2kKaeeYnVo1MC5x5KLodPJMt2p4VyyXkPGLZShT6gAbMGwBvqXyak9T4zaRVWkvhJUy8?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 32077 |  | [tx](https://explorer.solana.com/tx/Ds3eQ7gnkMrAJEKfkaMTgcr9GRinDSgojF9mVtkT6T2puDCngEyEnCxq5gwjHJ6inP1sw1yb2gVVUGUYGEm9XiX?cluster=devnet) |
| ✅ | #1 pay exactly 0.15 SOL to a new address (= new-destination cap): create + customer approves | 48106 |  | [tx](https://explorer.solana.com/tx/7tJjjeV1mbYHY5X6u4Hrfn7dPHeLWvpaSmuafctY1YFsLRccR2QeqwLzQKReTL3xgpzLnBAXUy4piXceh8UathF?cluster=devnet) |
| ✅ | (observed) #1 guard review | 42830 | landed  | [tx](https://explorer.solana.com/tx/46xZv2hfLgV5yYVsfm8SaXRuhMnL3VmGSVQHXBLTruimVbaJ3yxWkmfR2kcS3rdmGopkrTX3Dey4dPe2ipQT21xr?cluster=devnet) |
| ✅ | (observed) #1 execute | 79807 | landed  | [tx](https://explorer.solana.com/tx/XEHSfut18w68KGHibBTCWsqSSfbLxuHWKc5HPRnNdS2kpn3NdrXy271qj2hbTLAoWjkvJe588Vrq7fHXAKAx7Lt?cluster=devnet) |
| ✅ | #2 pay 1 lamport to another new address: create + customer approves | 43606 |  | [tx](https://explorer.solana.com/tx/34F6o1HXUxca5znN5XJ9VTWBvjUVdaoetmsC3N3EGqbwm6v5mGdzAWByNdDoCStsuCXg6CXRG6CQdrSaL5om68Ks?cluster=devnet) |
| ✅ | (observed) #2 guard review | 42830 | landed  | [tx](https://explorer.solana.com/tx/4c7LHe9dUTs7TgAwTay1LmTcPT7cAce7xmmeryH6nsKYX4vZuWvcQvXUXfhrmbrDusYicuEyKEJQ54HQziiY1KKN?cluster=devnet) |
| ✅ | (observed) #2 execute | 45395 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/5zpSyHQQvvpzpWp9wg72ZvYw6PrsqaobFVTFVuUb3Qc1Bros1kLje3bn1zvXqC4uWiVad1EZk2kM82pkHub5imXg?cluster=devnet) |
| ✅ | #3 pay exactly 0.2 SOL (= proof threshold) without proof: create + customer approves | 43606 |  | [tx](https://explorer.solana.com/tx/vvEGcrGd3FamM5uJTCgo6E6y8oq3YJdQLoo6ZhsHiAspQTdv7vXp7J5Tsr9RLB9t8qB63ka6yWWKab6nba47sQ7?cluster=devnet) |
| ✅ | (observed) #3 guard review | 41330 | landed  | [tx](https://explorer.solana.com/tx/4229hEGf6NxEmbB4YEZxZC11kWkGh3GDGoU1vjqJrrMgfhgGd2C2LWC4UjsmYpXMRGK8JzbDTtHLzFD3whf3dHKy?cluster=devnet) |
| ✅ | (observed) #3 execute | 45119 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/5yTL3xfvgv5niXAnErdibfrJnG2jzRujZ1nryaCe2h66Gga1dwne5aqQs8k8mqBWqUD1uWeeNbh6kTFEvSJhijbi?cluster=devnet) |
| ✅ | #4 pay 0.2 SOL + 1 lamport without proof: create + customer approves | 43606 |  | [tx](https://explorer.solana.com/tx/4uPZdYH6oCsNUzFmithJGaD7rpiAdGU8S9ApnmwAUXhJPE4NDGL1Jsiat7iE7wHiV66TrtiobTFfXKYw7a91Crha?cluster=devnet) |
| ✅ | (observed) #4 guard review | 41330 | landed  | [tx](https://explorer.solana.com/tx/YbnczZrVJyj9bYnSupn8uDnVTwdZPQMxoMpkZjeJaVivt8jViYoFfqWuXSFdgJQJrJnnLj94gmZWivhTLTn1WTy?cluster=devnet) |
| ✅ | (observed) #4 execute | 44437 | landed kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/2pNt2LNcxbAK5w888ddkXYUCGm27Wawa1aqvoF24nzNEv59zZVz5Q1B4uh1BzSrvQhxXZuG7L6dzZM2FzNK4ZRZq?cluster=devnet) |
| ✅ | (observed) #4 execute with the attester proof (proof exempts the new-destination cap) | 70564 | landed  | [tx](https://explorer.solana.com/tx/vPYrw1vaD5X4dfzGkTtU4yTrECrxiVzXviy3MVJUBLr3pKx2u7w4R9tG8Z2nFJhs3A47iYJFT8N5fKzQ9zWYwfH?cluster=devnet) |
| ✅ | A5: at the cap passes, 1 lamport over is blocked; 0.2 SOL needs no proof, 0.2 SOL + 1 does |  | total cap: at true / over reason Some(11) // new-destination cap: at true / over reason Some(12) // proof: exactly 0.2 reason Some(12) (no proof asked, new-destination cap stops it) / +1 lamport reason Some(9) / with proof landed true |  |

## A6. the same proposal executed twice: again later, and twice in one transaction

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/22dCbqLudYSeScvaRvjmMj1NRG8mEaSHLkFgHDUkLMxNZsoSVqKkcGqFSC1pmdNyk1Fg1Za2hvm9vE8nuFet7BDc?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 29078 |  | [tx](https://explorer.solana.com/tx/3eAupvzwPQKyrurgKjJPgPVLtKfLwuvaTQnefFhLKA5rMCFX4MdZccbhUeUpb3Z6tQ31hYZJgEi7PFbgWqczJwJ2?cluster=devnet) |
| ✅ | #1 pay 0.01 SOL to the payer: create + customer approves | 55786 |  | [tx](https://explorer.solana.com/tx/YrzEx2X3eRaV8iAdDXh5VpPTwcFS1YDeM1Jua4wv11MsvmnYghvPxqAhNdZ2QvoY93M63RGrAP2yS9YJggJ2cB2?cluster=devnet) |
| ✅ | (observed) #1 guard review | 42717 | landed  | [tx](https://explorer.solana.com/tx/3PrvGqQyUg8CBbSWvSKe7WjCRqsDPfc1SddQqFjaMtuHYcpZNP98aBqCGQFaoV94vp4uRFjWsRBpkiZ6TTu6qUZk?cluster=devnet) |
| ✅ | (observed) #1 execute | 79747 | landed  | [tx](https://explorer.solana.com/tx/aD9LmsqAqbdNkt9gEKJASPgAUaaxnweKkESzWvExH5YMudF6Pp31VmtiBMhEYYoGFpNphscY4ygfUtZJnPYB8Ju?cluster=devnet) |
| ✅ | (observed) #1 execute again | 18696 | failed: {"InstructionError":[0,{"Custom":6007}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/4ZjQtPViTn4irsxtfWx28hsYwS7yvDUEUH6pCxv5gyVrjbiKPQ3kZ1GAYnCCa7gVoJzctVsTqmpCeSfcLrWA4YHa?cluster=devnet) |
| ✅ | (observed) #1 review again after it ran | 12138 | failed: {"InstructionError":[0,{"Custom":0}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x0 | [tx](https://explorer.solana.com/tx/2jHLdAb1VSWGoioDxLvNTg5uM1ZxYRcRFpKYDnLGdXj2ykGXMqEbQ25QGNkcsrS8PY4kujeVqiwm8d9eFuDcoAki?cluster=devnet) |
| ✅ | #2 pay 0.01 SOL to the payer: create + customer approves | 51286 |  | [tx](https://explorer.solana.com/tx/5hAgb2doJiZtuBBLSr3vLCL7f6mUe1BxbfcViYn3fvEzi2PFVKKgkkmTg3Eq7ujv2AXWaHNAgtQ9SXqwR89eTZ7H?cluster=devnet) |
| ✅ | (observed) #2 guard review | 44217 | landed  | [tx](https://explorer.solana.com/tx/3FXyJ7vctt9PfpopgBwivT4KwdssF9fnxN6mW5uvSgvSmHJBpZRVJVspWHjpo9dMbnJRY2r2wJ6ML3x8BjkUdJ9h?cluster=devnet) |
| ✅ | (observed) #2 execute twice in one transaction | 87260 | failed: {"InstructionError":[1,{"Custom":6007}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/3fqSg3GbcQoyEKCaa5VeN7DQumyJQQB6m5yJnpEmZshbhwVouyvF7c1zLBYkA8Hf38wc4CSyjvJprjXazMkqtPRd?cluster=devnet) |
| ✅ | (observed) #2 execute once | 68564 | landed  | [tx](https://explorer.solana.com/tx/23ZT33spCMTomXoaE9pLaxCuZ1mQakfPjkdkJQ91zFcWDb5urRrVao8VNDyGHsjPkuP2cKqDup2tQTSCLBz3M7ZF?cluster=devnet) |
| ✅ | A6: a proposal pays once; a second execute fails, two in one transaction revert together |  | first true / again ok false / review again ok false / vault paid 10000000 / twice in one tx ok false (vault unchanged true) / once after it true |  |

## A8. another vault's guard accounts slipped into review and execute

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  | [tx](https://explorer.solana.com/tx/Zn9gsg53H3ey8eQKhf7ddsdeFRtfy9zuBmrYbmyhRTvfDrC8K26zQ1JjJsHcch6HEjZkMfpRnZnatqewAyk6JTD?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 32077 |  | [tx](https://explorer.solana.com/tx/7uVfZZbhExPfT3cPL44TvSNZe81cZneVng11wTz7189FnoGuWFfgSNPKcWQx4JQHGVEP5FZorTUkkyJ1Ybg6u3G?cluster=devnet) |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/5AR63Zmh4yah6WUvakSQ6kD6VM62tC9cL35am8FKCSgXxRXHpsqcWgwMfYp5xdqXvXiydCVs8VfwtAN97hKUwtRJ?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27578 |  | [tx](https://explorer.solana.com/tx/5a8PkrHgWYHxwyBvA2kvCHQQDGCiBrs3R1nzsF3RbkqRMpDEBrqPZD7u8YxvcqnrfrxJvE6LSTAAWrRVdZbR49Mp?cluster=devnet) |
| ✅ | #1 vault 1: pay 0.01 SOL to the payer: create + customer approves | 45106 |  | [tx](https://explorer.solana.com/tx/2VNcAyx8ocXBDLR2eMSCKNSdvoNWNsJ4PjMYTT5Gox4SWMAP3aCyh155q6gKESAKEvYsDE5StzWKjD7Vid7zhsNs?cluster=devnet) |
| ✅ | (observed) #1 review with vault 2's config | 15519 | failed: {"InstructionError":[0,{"Custom":2006}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x7d6 | [tx](https://explorer.solana.com/tx/5uA2i8Dt8evME3iQJJ6FsRHUoGmhzvvwTSZG5wTQpjUKzPN627p27yJXjC9U2Ypv4XeE1gdGojWVM4uc5KHUTXCF?cluster=devnet) |
| ✅ | (observed) #1 review with vault 2's guard signer | 20631 | failed: {"InstructionError":[0,{"Custom":2006}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x7d6 | [tx](https://explorer.solana.com/tx/5jLnSbQeGX7cSg63VevR4bdJ8tvoxfrJWBnpeYAprhrkyqUBK2Fq42YLci3F2uibCZsUbFtXvvhKm6rSj3Q4YrAx?cluster=devnet) |
| ✅ | (observed) #1 guard review | 44328 | landed  | [tx](https://explorer.solana.com/tx/5RrVJbyV56gxMjF66LigKtY8XuWHX12KxU1PDTp98PwF4hM7HVqD3sr1JPDKfsYPWozsc4p4gEtaXE7eLCxLedwX?cluster=devnet) |
| ✅ | (observed) #1 execute with vault 2's config, book and record | 9568 | failed: {"InstructionError":[0,{"Custom":3012}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0xbc4 | [tx](https://explorer.solana.com/tx/4Zukf1RAvHybaWKdKqk59JZEUMXcc4xoKmXRomQMKf6UjGs4FPxP2z5xThyCukVv7oAKikH4qw6wVWhNSrfTLwwY?cluster=devnet) |
| ✅ | (observed) #1 execute with vault 2's book | 17823 | failed: {"InstructionError":[0,{"Custom":2006}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x7d6 | [tx](https://explorer.solana.com/tx/4BU6ELM2AWkN5g1muCNKnnERpcCd2yWFaRVE4YuY5ZL82TQJaNFgsYQe4nY7GTLbZky4tjs7Y7JosnygLAdHmDAm?cluster=devnet) |
| ✅ | (observed) #1 execute with vault 2's guard signer | 16220 | failed: {"InstructionError":[0,{"Custom":2006}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x7d6 | [tx](https://explorer.solana.com/tx/4WDNmEGabdtPRT9sZkJ8EJaBPAHPSPGER3LfgpiYQVCLGKc9XfwhfK6bPsuWLh47PxwKBhxWkjZfCM8bqyEC9HHX?cluster=devnet) |
| ✅ | (observed) #1 execute with its own accounts | 79807 | landed  | [tx](https://explorer.solana.com/tx/5fmxQepDpiKsUkT7BkTrsDijRwewog5Lb4cuATxcLWJpJhbeBLyYSMesiVgqmxMiXANBMTHRPnbrBxx3c9A9PFEM?cluster=devnet) |
| ✅ | A8: every mixed-in account of another vault is refused; the right accounts pay once |  | review with config 2 ok false / with signer 2 ok false / own review Approved(1797094982) / execute with config 2 ok false / book 2 ok false / signer 2 ok false / own accounts landed true / vault 2 untouched true |  |

## A9. a stranger pays the fees and the record rent: review and execute still work; a rent payer that does not sign is refused

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) fund the stranger with 0.02 SOL for fees | 150 | landed  | [tx](https://explorer.solana.com/tx/22XCPj9bLsrqZYfzvxgLNTAZP3vqm8fbweb2x6bg9DHHyoHYtwTb3RuB1pEMuoPw6zpzXLHHTgWypJcPaY5kxmkB?cluster=devnet) |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  | [tx](https://explorer.solana.com/tx/2UqAefRKpxQzSt2ixxkfgWYW99Ez2SWZs2Ssqwa6pmD8EzT59tPK3XfPDoDe1wLHEoP3F6mi3QnWMtA4QKmmfB7F?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 32077 |  | [tx](https://explorer.solana.com/tx/3qsGK8pAfGhcSxNJVmkgyfgELozTVbTZRxzK12VM1EPWhqEJt5EAu7SJHeT96coiv58i9NzgRyCEFDZWxjZDTXJZ?cluster=devnet) |
| ✅ | #1 pay 0.01 SOL to the payer: create + customer approves | 51106 |  | [tx](https://explorer.solana.com/tx/28VtH8yyxUfBYniyRMubutKTGAmFuQHaWdFxp4tNMLT2wA76ra29bmyrPKFVQKGqefNkARvznnoMZSo1CmJ4TYdX?cluster=devnet) |
| ✅ | (observed) #1 stranger: review (fee payer and record rent payer) | 47330 | landed  | [tx](https://explorer.solana.com/tx/35D7grhxLvg3htRKQZnFQuC5AqqZ8aWjPd5ApTnSf8FquSreNdU6eFCrGHQxt9muE8LHVQx44NK8FZoKkgVAVvJA?cluster=devnet) |
| ✅ | (observed) #1 stranger: execute naming the payer as rent payer without its signature | 9847 | failed: {"InstructionError":[0,{"Custom":3010}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0xbc2 | [tx](https://explorer.solana.com/tx/3fVjijU8NqbqGTHFUKhDCSza5RiFGtvdfDKMbsiMrBtJhAfiWPeqHFrA3KiSawEttY3242hsCh5rkZw9m5furzFt?cluster=devnet) |
| ✅ | (observed) #1 stranger: execute | 79999 | landed  | [tx](https://explorer.solana.com/tx/3QtyTHUzCtkfFxx6XeoVJ9TnYiPsNWap3FCGEH9H5NV2QzbZQJWv3AtuN2BxTrHSqBm6sx4Tvbh8X47aQVNL7VL5?cluster=devnet) |
| ✅ | (observed) 8x2QHC… hands 0.01920735 SOL back to the payer | 150 | landed  | [tx](https://explorer.solana.com/tx/4ZZDsWJqm8bZ3k6k76uZvyAfCkGGm5vzgCAAVtYigcJo5GS3KNbZvbqvucvmLH8D7XedVUjRnMK78sNbfqgkZsNf?cluster=devnet) |
| ✅ | A9: anyone can crank review and execute with their own fee payer; an unsigned rent payer is refused |  | review by stranger true / unsigned rent payer refused true / execute by stranger landed true / status Executed(1797095002) |  |

## reclaim. the customers take the vault SOL back to the payer (normal paths only)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #3 6jFj2s… return 0.01 SOL to the payer: create + customer approves | 51106 |  | [tx](https://explorer.solana.com/tx/55gZoKkVHcLbXE5vtVAVEYMDZDzNh9tB4zwJfnmBrnMkoyF1crVKZ2X4kZvccsdwQFb5KFhNnU8z6eCxgCbWDZ6q?cluster=devnet) |
| ✅ | (observed) #3 guard review | 41330 | landed  | [tx](https://explorer.solana.com/tx/3LkiwJ13ScbfX4aXFV1GTUnca64cGMaVmRSszai4eXx37jbkDgBejRQaBjb2TKAaqW7LTEcndXwucDzBR9eqJyX?cluster=devnet) |
| ✅ | (observed) #3 guard execute | 45229 | landed kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/9437jcjsgn1TghN95sg7kSvr4ksfhbW86vQ92jUDqCUFv5LA7fmGBKDZ8xof8NC9ktAUrdzYuFCddzRQUxERVq7?cluster=devnet) |
| ✅ | #2 CvXFKc… return 0.01 SOL to the payer: create + customer approves | 46606 |  | [tx](https://explorer.solana.com/tx/5oLc2p68cvyvzUVkgV8LB3dKMjDnrkjDAL2W7pPd5gqiHtiv4RzgUsDC1jHcXRUCiXXF3xBpLMV2cdCpYPwpJYBG?cluster=devnet) |
| ✅ | (observed) #2 guard review | 42828 | landed  | [tx](https://explorer.solana.com/tx/NQ8LbmSyzrfLqet2MD5pr2Zmg4hF7ghJrPdiyLXQH8DVF8gTbu56UtaqgQ65xNMziA3Era2T5V9Xvu7HG37pi3R?cluster=devnet) |
| ✅ | (observed) #2 guard execute | 68624 | landed  | [tx](https://explorer.solana.com/tx/4iDqLkvJSTVWdW5CXNpo5gKgiyEpdPPRxvDGgvzmEeNZqNaRsRCzjivHMmpRcdyLw5U9uqDUsYuAMZ9VBomHa9bE?cluster=devnet) |
| ✅ | #1 H7sKx6… return 0.02 SOL to the payer: create + customer approves | 45286 |  | [tx](https://explorer.solana.com/tx/47S745bBGonSjGD7wPnTgurq3W6WaBChbZSe48MZKHDyqe3oD5RvBMjdQUpJr3goWme7Bezj55d5x5MrfJgJP2fZ?cluster=devnet) |
| ✅ | (observed) #1 guard review | 41217 | landed  | [tx](https://explorer.solana.com/tx/5eqjmcC37nDC4P5uqz6ZLb6t7Gc8XYFedAiSCDhHaMZgQ2nrdHBJJRGScdjr9h22XEyUqfdEwzuRM5G7W4nKArYq?cluster=devnet) |
| ✅ | (observed) #1 guard execute | 79747 | landed  | [tx](https://explorer.solana.com/tx/3UxychQt2w7EnNxWMcdTPpid4kZXP8N68Qr9m22gKA7hRj3RedECvAgBgLuvQsspPKomDwF4thaxh2D6bzg9cnvT?cluster=devnet) |
| ✅ | #2 8EgPid… return 0.01 SOL to the payer: create + customer approves | 61606 |  | [tx](https://explorer.solana.com/tx/3rXYDRGaDvJzZFfebJMjCgyHXX3VzavBB8uPWPBRu8C2jzsXbVXXbffL5JWSiVZrAxfA1dh1QNvkMYdrVmLHjsP?cluster=devnet) |
| ✅ | (observed) #2 guard review | 47330 | landed  | [tx](https://explorer.solana.com/tx/Ynfnp8whs1dhvjLq4XeZB9wr1nLeXuJ8SZzxiuvxcp7MFcoWw3nfSGtfvMgZLFFtGR1hZv56NerRCa8AJFKqQjh?cluster=devnet) |
| ✅ | (observed) #2 guard execute | 68624 | landed  | [tx](https://explorer.solana.com/tx/gKuLM46UMJXXAS5XViCWnqnkh9pJFoJvsaLagAgjLMy5ZzfYW1Ho9W1SSLgpyh2RsWvbczQfUgGd3T4AsCZG8g4?cluster=devnet) |

## reclaim 1. close the review records of finished proposals (rent back to the payer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) 3gqkSP… #2 (Executed(1797094786)) close_record | 14032 | landed  | [tx](https://explorer.solana.com/tx/5w8t4tPb1Aux371sMDL4N2bbXN2WnmMuB4UPTAytic1UH3Xz8FNydn4Gshq6QDrc6omCC1WJAX4Jj8nobdX1sCNf?cluster=devnet) |
| ✅ | (observed) 7p8RPo… #1 (Executed(1797094808)) close_record | 14071 | landed  | [tx](https://explorer.solana.com/tx/5RhPQPMNCWnjrCCMaqzMEA9jVbdnLBaoUb6EYxMyttRdx5g8e7hwT8rzw7GDc4NwWLqZKKNfzeG54zYhm9PdTAfH?cluster=devnet) |
| ✅ | (observed) HJrEE9… #1 (Executed(1797094822)) close_record | 12649 | landed  | [tx](https://explorer.solana.com/tx/T3PW9ofHUg69ozqyHdNRLnQgXENRhDSgzXGLzFW3jLGdW4ifJHs5H58Lp7CYsdDCkkDEQxzQbEmqvq5srJxK7zb?cluster=devnet) |
| ✅ | (observed) H62ejk… #1 (Executed(1797094881)) close_record | 17032 | landed  | [tx](https://explorer.solana.com/tx/2hRfqirqeTFEHi4jyGFevtkfBwBNUVxmMTMC94vhrGeqrmLAF1qMdo9huibKTrLM6DbkhsYqk3pXSfhF5su4KMPz?cluster=devnet) |
| ✅ | (observed) HquMKd… #1 (Executed(1797094902)) close_record | 15532 | landed  | [tx](https://explorer.solana.com/tx/5PA3vDaUreLKuBWzBfCwcpKJMPqNpCitmUkRcMwKyJxmhASp4WncfNj6i5Ug1TvRFhKMURbRTRQ2Bbq2XtDmLfyG?cluster=devnet) |
| ✅ | (observed) EPq3kN… #1 (Executed(1797094915)) close_record | 12532 | landed  | [tx](https://explorer.solana.com/tx/5BuKLW6GVYN5ctUzVXnVyEEX8Tgu4svdgnU31R15MaZcdjbDXES3nDUKFdc5svjkfz5jWCX1T6fUgW39FBrTm7W3?cluster=devnet) |
| ✅ | (observed) G5jvjW… #1 (Executed(1797094928)) close_record | 20032 | landed  | [tx](https://explorer.solana.com/tx/3kVo53HbQMmqVYQ5DVPVFrFgedeEex1vvMjXG4oYyBdxiUXLoSXYkpV8n2KEb7dBweW7ohXKxD87TpUgcHMKqk6u?cluster=devnet) |
| ✅ | (observed) G5jvjW… #4 (Executed(1797094945)) close_record | 17032 | landed  | [tx](https://explorer.solana.com/tx/66qoP1B3cAtkfSkYdgUKtExmwfXUpNJGNmWENvQbUCd5kDF7LVELNhKUr1hMLakBtao3gRdGek1hrsT4rei7voei?cluster=devnet) |
| ✅ | (observed) 4v75hT… #1 (Executed(1797094959)) close_record | 17032 | landed  | [tx](https://explorer.solana.com/tx/2zWLHcazKs9A9KddM4QXct7tHh8XYMTCFm1uTM2oyx5V9PZCbCVJbDuYf9rCFJq1oXpGnM961iFEoJNDos8MSBoh?cluster=devnet) |
| ✅ | (observed) 4v75hT… #2 (Executed(1797094970)) close_record | 14032 | landed  | [tx](https://explorer.solana.com/tx/3eMowtvTV2Ywngc7sCfctty1PX6KGcR9t3GpGUFjojz3XWmtk6SmQrS5vCnzuZ3KFu4jc2JYvgLbPJQbBeqxEELv?cluster=devnet) |
| ✅ | (observed) 45FQ7X… #1 (Executed(1797094988)) close_record | 18532 | landed  | [tx](https://explorer.solana.com/tx/5DGMjQ192dL1QvSBVoBV8chCYu6TgMAsufE2kTdapU1YP2q15aGAfPL48VovJKpEyZ3RaxfCn4fe6tgMMkGmobd3?cluster=devnet) |
| ✅ | (observed) 45FQ7X… #2 (Executed(1797095025)) close_record | 20032 | landed  | [tx](https://explorer.solana.com/tx/4QUcvxxTZ6dC3Xm976j3d96PrY9msQcaqBRuGMvbGb9ZuRmrWWcwpcwfv8pVLUkRdhVmUdVPCNiPhhgDCYbPoX4J?cluster=devnet) |
| ✅ | (observed) B56dJh… #1 (Executed(1797095030)) close_record | 12532 | landed  | [tx](https://explorer.solana.com/tx/3Fhnb75jaJioMDgtR2UMZ3iRb9jQKRsjZi2uT6ncW1Db4MrBfh6vipV5aSdmKVnnFLLXQzdq4zEzNHqriwVznRt7?cluster=devnet) |
| ✅ | (observed) C7NXZa… #1 (Executed(1797095002)) close_record | 12376 | failed: {"InstructionError":[0,{"Custom":6005}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1775 | [tx](https://explorer.solana.com/tx/fhnpb8LqP96S8EB851H8pTbncpN6E6rQkBe4B4VP3BJA1JDxLFxZjhoysgF2zN5JMAT6WdaKzPkBjn6mEmR345a?cluster=devnet) |
| ✅ | (observed) C7NXZa… #2 (Executed(1797095035)) close_record | 21532 | landed  | [tx](https://explorer.solana.com/tx/5fP7ZJvw4ac6biiPfGKFmH3YEttXNRn5E5zd29WHnhZRKcUi3s5dmqz8tUG1oicZMnMMkFHKTQecvyW48bm9HP7G?cluster=devnet) |
