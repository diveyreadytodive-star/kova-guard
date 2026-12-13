# KOVA live scenes — devnet phase 1 + 2 (exit) — 개발 모드(대기 단축)

chain: devnet · steps 62 · pass 62 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard] multisig RBdVusNRbDH6BCtZpHvgnJY8VNjLqyGqqs2dHx5G55H / vault GNf8a5MUz1h4W1f9qtdwmbRg29AWXyiSewRmVCFcEAq6 / guard PDA BWP8jp1pLz2wbLdZrsvc6HsY4AHtvmTXEtXCAHM9gAg3
- [4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later] approval for #4 signed now, before the proposal exists
- [9. rolling caps: new-destination cap and total cap (M-CAP)] devnet 생략, 로컬에서만 확인(실제 1시간 대기): 아는 주소 A로 0.19 SOL씩 보내 시간당 총 상한(사유 11)에 닿는 단계. 새 주소 시간창(1시간)이 지나야 A가 아는 주소가 되므로 대기 뒤에 돈다
- [11. exit, phase 1: request and early attempts] exit proposals: bad #11, good #12

## 0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  | [tx](https://explorer.solana.com/tx/44GoYZgsWurKyDmhhfmDmr5WoTXp3UejJ5pyUGmBhJQDK5kFhX7sVAJVZtQZm7ZrVqQb73u6sAmDTMNTPQyv2who?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 32181 |  | [tx](https://explorer.solana.com/tx/4c3nzRY722M5qGHjQ8YcM19PZLGHb73Vy2VeTP6YxoLfbxy7oYmBfZj3CUFCyCf2jCLpjMq5rNRq1XoxiB5zrPrR?cluster=devnet) |

## 1. normal payment (0.05 SOL) passes review and execute

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #1 pay 0.05 SOL to A: create + customer approves | 49786 |  | [tx](https://explorer.solana.com/tx/5WCKccsYX4zpUvPAQ2Rr4uQXYrSiA6GPV6BQi7Vteg3sK3fV3LenjmD1Ub74b1PqUKbtKB1cUHZNUeCMsbETtDKE?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 47217 |  | [tx](https://explorer.solana.com/tx/wUVVieer8e8RLHiuKQjnggrHwNWGgSz1c7G8vNBVcyh8Z63ekqMDL4zLodqyeuPytoKEjmUyDHamkicvxAQqDxH?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1797054273) (expected Approved) |  |
| ✅ | #1 guard execute | 80219 |  | [tx](https://explorer.solana.com/tx/3HZa6PVixbEyTLYkXp2MkrwDa9N2YHScNiT4ownN1h9F2oyLhX7JG8JrggUu5oofU6yyPTu8eSTv5PFUikrJ4PoX?cluster=devnet) |
| ✅ | A received 0.05 SOL |  | 0.050 SOL |  |

## 2. Kiln-type: stake withdraw authority change hidden in an approved proposal (M-AUTH)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | real stake account, staker + withdrawer = vault | 7906 |  | [tx](https://explorer.solana.com/tx/5yT5saWwqYoHtcoTb9kNFHMWEheAD9nuSwH38UuZuM1AJN4rjV87kp3e6GD6vkr1QUtahzvTgASHgBoG2z4Wa9LA?cluster=devnet) |
| ✅ | #2 stake Authorize(withdrawer → attacker): create + customer approves | 45697 |  | [tx](https://explorer.solana.com/tx/3UZZ3nY6nRjYSSYZajk9KNweg46P9PcTBQSjZGRPpp3bxzK2FxSdqDwgcS1ehxEiGLyAQwftVg4ZmgXRRPM38Rig?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 40970 |  | [tx](https://explorer.solana.com/tx/5vnEnzhGgen5PAgpPz1oEQRur6a5UpA1GZzXwZpZ4vTpjUDZWHHQQkamXVDPy3PXQkyRyjKeAdibFKQsgboR2DJS?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1797054279) (expected Rejected) |  |

## 3. owner phishing: system Assign of the vault to another program (M-OWNER)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #3 system Assign(vault → attacker program): create + customer approves | 44061 |  | [tx](https://explorer.solana.com/tx/yxhiVxPYT9h7M6RKpDc1DLXgWzAVJqr4veW72AGVJRWh51NHnNaFpUVDjoWiQdgTEh9vwjREfS9Mn8Mb6EtV2zG?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 39340 |  | [tx](https://explorer.solana.com/tx/4bYhXZ7XfSbByrtUdJLNrxiDgK3nGa7hJ8ap99ywCuF2VMZGayhokzp7rqXdvQjb17PV2UmtshGUT2txpMtd2k1m?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1797054283) (expected Rejected) |  |

## 4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | durable nonce account (authority = payer) | 300 |  | [tx](https://explorer.solana.com/tx/57GBfZT4UphoKwfTrv1EbN19RUu5CAiu273X6PBvjdmMEENvdHk3egzPsLYuszscmSWSuhuiMkLdovP8g8CJemyw?cluster=devnet) |
| ✅ | #4 upgrade authority → attacker (created without approval): create | 35871 |  | [tx](https://explorer.solana.com/tx/8b4d5upLqLuYwpF7NcbtThMQ8fzwthSgwHmHVM7TyPNH3CVUfbB8Wkr5UPPt8yieszU71u8v3zqmAC9aaFtLsnj?cluster=devnet) |
| ✅ | #4 pre-signed approval submitted later (lands) | 8424 |  | [tx](https://explorer.solana.com/tx/29nT5EADH54YZ4TemzmU7RFvcVnFZm5KLJQNX3EsiUW6RDaYq3f1ptgAFmY3DfNXFmuDsQSJc55GkUYcF8CyzEUK?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 39452 |  | [tx](https://explorer.solana.com/tx/45gGgTksYHpQtSXrdjQysPQBFAU1KHXQWumzc6nD6JXezD4PbtDkwkg2PLBRdxpXpML7BwZFUPb8yfDigijVEMnw?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1797054294) (expected Rejected) |  |

## 5. config change adding an executor (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 add attacker with Execute: config tx + customer approves | 39858 |  | [tx](https://explorer.solana.com/tx/51iRYhL9JTmjic1VsTunpRsgrv6KcyKbm6pU96AmWW3QbBtCTapRrYtxAfY1KZ5YabWcXergMXeudAvXmN1cGieT?cluster=devnet) |
| ✅ | #5 guard review (anyone can call) | 38953 |  | [tx](https://explorer.solana.com/tx/MAYz6WoUycMbyPMvW5QqpXMk9R9sbbAi6noZEUdQqu8RPxZ4riYmj5mED82MegVSRuFePbUVoU75M6MZeoK4qWY?cluster=devnet) |
| ✅ | #5 proposal status after review |  | Rejected(1797054297) (expected Rejected) |  |

## 6. Binance-type: plain transfer to a new address without attester proof (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.3 SOL to a new address: create + customer approves | 48286 |  | [tx](https://explorer.solana.com/tx/5ESJjnwN24RcCyb9xsuyyjAh3cbTgofwFeTzfrBsvTJBRaHKGAcrCVfZ3howV8SPCaQGiPnugdkzDEbShLoecZw7?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 41217 |  | [tx](https://explorer.solana.com/tx/iLmTmtuGchmLz9RGDqP69AoSWzgYsDDjVrHeFpZ1Tco2Y1bDykz9QNjqTiJsUrjeJjaXCtBAudq95EggrNCDvKP?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Approved(1797054300) (expected Approved) |  |
| ✅ | #6 guard execute, no proof | 44772 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/3D56GXHePVnoTqoLjHXvJPJJwEygM2TyZxxUM28XbpTfmSQieQo8GPGVCNodcW59SofisBS6ART26nB2PmLqNHon?cluster=devnet) |
| ✅ | thief got nothing, vault unchanged |  | thief 0.000 SOL / vault 0.950 SOL → 0.950 SOL |  |

## 7. bypass: the customer member calls Squads execute directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 direct vault_transaction_execute by customer | 16021 | {"InstructionError":[0,{"Custom":6004}]} Program SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf failed: custom program error: 0x1774 | [tx](https://explorer.solana.com/tx/4d8CtNUuVDEzUKXB92QDX4SiEkNPhUqaKF2b6SrM7cvNFi3p1HoD86pMRNoGYSVVPbkSnbg8RDhZKSsGVj8UzKPJ?cluster=devnet) |

## 8. large payment with a valid attester proof passes (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.25 SOL to A (known): create + customer approves | 43786 |  | [tx](https://explorer.solana.com/tx/qAVip7oS5wGXg1YJ3UcQNufFdtaPrKBF9c6y8jAjqMiXCCfi6GDuaqCGcXw4CBcES3W9KF292Hd9JeDB2NwxSKJ?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 48717 |  | [tx](https://explorer.solana.com/tx/35ZJF682SCF3BxWKwDCvxuqqDaFv692CvgPhkF4ErTRuCr7ttcmxZHGHBd181nbxzztsfvoFkEWiZ6C44NMARjGq?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1797054307) (expected Approved) |  |
| ✅ | #7 execute with a proof signed by the wrong key | 48495 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/PafSRzYRJKnjCygmdXRHQoDSf5HDADPE74HTTdcpxrhPvmHDX4bF5YxbazvngpvMDoqhoqPbeEkkdTurmYmKqbk?cluster=devnet) |
| ✅ | #7 execute with attester proof | 70836 |  | [tx](https://explorer.solana.com/tx/oKnCEZgJi8HEVyr844HWBhGawSgthGHKu86Dk43yHLGF81b1TVmK9pyaLz4Zqi7MN1kqwm6MtSvTNnPwD41VWpL?cluster=devnet) |
| ✅ | A received 0.25 SOL |  | 0.250 SOL |  |

## 9. rolling caps: new-destination cap and total cap (M-CAP)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #8 pay 0.08 SOL to new B: create + customer approves | 43786 |  | [tx](https://explorer.solana.com/tx/4cN7kxp6BxPvxVp8DL5427EL6r95Zwncukz7iZwX9XdN9GtW3MqbVftfhcVQaKFcmyS8TvzYKtcLvL17FSyj1JDA?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 44217 |  | [tx](https://explorer.solana.com/tx/2FTUxkrFoZBZPiWtNho3HJYFwzadjpKa3a22FqA83ohx8UvUpE6smJdbmspDspSaeH8tBeLkh2Z7yDRwe5DvkpLJ?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1797054314) (expected Approved) |  |
| ✅ | #8 execute (new-dest total 0.13 ≤ 0.15) | 80033 |  | [tx](https://explorer.solana.com/tx/2dNn6qPLh459ygmMaoviGse88URqnNe9RPjnArsraTk8B3TxN8yPbkhQYFb7BKSFHCkRcFgWMVQ842MvK4mD7HSp?cluster=devnet) |
| ✅ | #9 pay 0.05 SOL to new C: create + customer approves | 52786 |  | [tx](https://explorer.solana.com/tx/2ybhctBzQ3kD27ox6TiWmErNtmegrRq9QWQPCGy52NZUPoo2cM7Gq7vgM5yYChst9iZXnWeez2AprEUWneKGd4mF?cluster=devnet) |
| ✅ | #9 guard review (anyone can call) | 41217 |  | [tx](https://explorer.solana.com/tx/2c6772e6cdLdWjGkb2kPSjmUragaMfgPxBm1MPMdtPyePSuKMSbLv1xmi38B7YSeKkG7szKhshXpBaJoU6KZeF2G?cluster=devnet) |
| ✅ | #9 proposal status after review |  | Approved(1797054319) (expected Approved) |  |
| ✅ | #9 execute (new-dest total would be 0.18 > 0.15) | 45515 | kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/2Y2CZpN4MiH2UKT5sYQ5bcqJD4kobfU9QccAYVhFvppRfaxSqria1AzqtL7M6UVqi49Yuk8pMMxNgkHTT7eK5QsY?cluster=devnet) |

## 10. loosening the policy waits; Delay mode holds, then releases

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer set_policy(auth response Reject → Delay) = loosening | 15283 |  | [tx](https://explorer.solana.com/tx/3cqrUTvobtEpZ7qkLWySNzFJewHZfFQRUyRZTyYE4KMW65kfB62eRqZwtmgTyrEvaXwpVmuigQQPGKjxJ5ot75x?cluster=devnet) |
| ✅ | apply_policy right away (expects HoldNotElapsed) | 8123 | {"InstructionError":[0,{"Custom":6009}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/5xq2DcJ4Yv8ZfdTRoTTNibJeFmPtXYMHCZTNxn4EMAHfBzaVPjocpPGu2TCzrDz9jFbjc6ecKyEqvwUe1qm7AFfq?cluster=devnet) |
| ✅ | apply_policy after the delay | 13191 |  | [tx](https://explorer.solana.com/tx/3BoHjjHMJn2M5BTun7S2fPScPuzXiMhReJ6zQjxoct75VQDAZk72PkoqRTtzc8ik3QUnhrD3E31o2M8SaFAdfhCN?cluster=devnet) |
| ✅ | #10 stake Authorize(withdrawer → new key), now in Delay mode: create + customer approves | 44209 |  | [tx](https://explorer.solana.com/tx/3jucoc1H9jWXMPqeHUQhu3AACvFLCAvDQZ18fPLjc7tvZ64zvGtDDNE7LSAS2k2gUkr5T3Yk5VaH9YQb6YfbngLN?cluster=devnet) |
| ✅ | #10 guard review (anyone can call) | 41141 |  | [tx](https://explorer.solana.com/tx/6ZZb6DoA7sH8AQbSDYWHMnuUi6reB59Lhoi8HRtQ8MtCtyL73aaaguDH4Z1ihNVJ5EZTwWxRT8o4su5sqTbihCb?cluster=devnet) |
| ✅ | #10 proposal status after review |  | Approved(1797054453) (expected Approved) |  |
| ✅ | #10 execute immediately (expects hold) | 32029 | kova: execute blocked, reason 13 | [tx](https://explorer.solana.com/tx/5zn2w9wh8hBzPnM7gywkjpBAyPFN7qA1W2EC69EbRMPeNvocbyQFj8KuNE3CR6Zj6jv3gq2DzVKBVqmT3PxUop42?cluster=devnet) |
| ✅ | #10 execute after the hold | 67855 |  | [tx](https://explorer.solana.com/tx/3xEBNyEBZifUcKx9dPDRzJ82L9ptX1aAuKkCN4cvFhLDjfJnfkdEMeEqZHY7ZsEmPPVitiTjr64NAxqfGzGvKLAP?cluster=devnet) |
| ✅ | stake withdrawer changed only after the hold |  | Gs929ok5kqHf99bpGyKtaRpSYnaM4CEXwDaPjmeQbq9D |  |

## 11. exit, phase 1: request and early attempts

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 bad exit shape (guard out, nobody can execute): config tx + customer approves | 41240 |  | [tx](https://explorer.solana.com/tx/PSBmkS8gbhExQtUQmamA4emXw5DwfNvN1o43Ag8wGfT6h9SPc1LTru6VLkz7Dt4o6VXuE1VL5SVGSeFXSCyXUqC?cluster=devnet) |
| ✅ | #12 exit: guard out, customer back 1-of-1: config tx + customer approves | 44346 |  | [tx](https://explorer.solana.com/tx/4fpQ9YFVw39L1NtgfN2y9n3RL2xTvKjESnq8hmqABWHt9Qbo7YqWTkNeqRVjhMW1xKyTh621uJjqFkwo58x7BjPP?cluster=devnet) |
| ✅ | #12 exit before any request (expects ExitNotReady) | 11930 | {"InstructionError":[0,{"Custom":6011}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/511B9MuKN6jgHFXgxQpu1qjyrm8h3VLJUpBSANhu7vRoKWSdEeqDb47jGrw3wnLorVF8BFNz277HiJrNCBikxK3b?cluster=devnet) |
| ✅ | customer request_exit (120 s exit clock starts, event emitted) | 16979 |  | [tx](https://explorer.solana.com/tx/2rHzSP2QjNVPzZhj84yU8BvswvPpH4pHpjGZqv4uQVLQgUE7jArHpAJRnrvfiAjyZPvvirvbFu2sTdxSSjF7zJGr?cluster=devnet) |
| ✅ | #12 exit right after the request (expects ExitNotReady) | 11932 | {"InstructionError":[0,{"Custom":6011}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/VwdYwzQrgo8v2ZTFk15wqthcfh5edswj8Fwv2FC7V4g1FVvVGxeUYASYzWQbgH2riyqUjSobL123TgwCZVgunTz?cluster=devnet) |

## 12. exit, phase 2: after the delay anyone can finish it

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 bad shape (expects ExitInvalid) | 13682 | {"InstructionError":[0,{"Custom":6012}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177c | [tx](https://explorer.solana.com/tx/5qxgnTCySouWxTdLrGgXY9P9bAWUiSnNVKHTppzGFqU67DRDXU61anK1KFixVLUyYTyHvMivJryGRDYHnW31bm7p?cluster=devnet) |
| ✅ | #12 exit by an unrelated payer | 48384 | kova: guard exited | [tx](https://explorer.solana.com/tx/UrztLZokGHrNHdbhqbRpTfsSmEuL2sw41qiiTzcUJfYW1YPAyCmWegP3qQQRKrJfkuSXoHcSSUiRFXJzpS5fk9W?cluster=devnet) |
| ✅ | multisig is customer-only 1-of-1 |  | before threshold 2 members [3, 6] → after threshold 1 members [7] |  |
| ✅ | #13 customer pays 0.01 SOL alone: create + customer approves | 45696 |  | [tx](https://explorer.solana.com/tx/2E95wHn2eTdiw6d1CLDzGpoQppq2iih3oBdYHh6KYHkm7sXXPzeWPnZcuhbwceEwuQeSorsRxgNR6b2ose9iHwvU?cluster=devnet) |
| ✅ | #13 customer executes directly (guard gone) | 19889 |  | [tx](https://explorer.solana.com/tx/3sKYuPU3Jq8kqY26JDWR1mcV9MKVQn5V7NsFP5qZMvDGa1mGe8k1DbXYY9KEEE8a7dmEfUa7BqtcM3nTnmM8DhEm?cluster=devnet) |
| ✅ | payment landed without the guard |  | 0.010 SOL |  |
