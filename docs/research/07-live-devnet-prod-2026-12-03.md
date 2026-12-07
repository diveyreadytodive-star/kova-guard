# KOVA live scenes — devnet phase 1 (둘째 프로그램, 운영 하한)

chain: devnet · steps 60 · pass 60 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ

- [0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard] multisig DiY2dfSosMqifH1qaokk6ZHptpEPUksKsRuxikx9pKbM / vault 8PfaCCyhj6dVuAarLG7rzDwA8EBkrsBjaaGyvwSxRN11 / guard PDA Cvt1QcZLncxWTSSUz3P4DL7P5KSfR7XHQLhT7N4VXPv4
- [4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later] approval for #4 signed now, before the proposal exists
- [11. exit, phase 1: request and early attempts] exit proposals: bad #12, good #13
- [11. exit, phase 1: request and early attempts] phase 2 (exit) can run after unix 1796344026

## 0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/3kuyTJBrndt8Xwt6Bft5fY4w3DuYJVU9amaUmnEwTwvjPbMqGat3TjqR4MLriaq6HjdPsp495xWPM62tdzKUKoaF?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B) | 21731 |  | [tx](https://explorer.solana.com/tx/2ZFfq6aj1Q24zsT5gE3FRA2t9pCFVhnagJWo4eX6D5dFUaB8u3Ut2MCLcmnrWjbtGqPPinhqHv9BXmCUWqBKeHPk?cluster=devnet) |

## 1. normal payment (0.05 SOL) passes review and execute

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #1 pay 0.05 SOL to A: create + customer approves | 51286 |  | [tx](https://explorer.solana.com/tx/bVDBGSQyLx8vHaPpA3QtdAnJiQZ98Ju4RtjbsiCi6XbHBcCE4J1BAi7iSVPYdXdyvnKQWwmnmpJZ4U5LPYiHHQf?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 31895 |  | [tx](https://explorer.solana.com/tx/2XSoy844hYUq4LtS1n56x3WfJWdEw24r37S4abdqPt3UYJnUkUqD3xN48gS1sjmWKopVS5z7aQXVkteANMqoUyoe?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1796257388) (expected Approved) |  |
| ✅ | #1 guard execute | 66580 |  | [tx](https://explorer.solana.com/tx/3tvQ6P4GEVFUQqPL8r9rQKwVoymiNk5G6af7MAQsXUToU6z8H395sEAqUH3gBVfahPMhZztCbT8Stcdr7y2fXNFu?cluster=devnet) |
| ✅ | A received 0.05 SOL |  | 0.050 SOL |  |

## 2. Kiln-type: stake withdraw authority change hidden in an approved proposal (M-AUTH)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | real stake account, staker + withdrawer = vault | 7906 |  | [tx](https://explorer.solana.com/tx/4fu1AioZ24PR99sfr39Zjb96Fv12qmvrSe96coLe5nc321WLjL7F3pRjrkCH4yoSwnw3RSQ5ByX5YUeGeQuDeD5g?cluster=devnet) |
| ✅ | #2 stake Authorize(withdrawer → attacker): create + customer approves | 47197 |  | [tx](https://explorer.solana.com/tx/5f7TWSv8hZuPFmK15dXUadASSmg7Eknjt3wsxnV93qW3kQwguLwFt41kDAF7rFvQKX8huEKKMun34ZeneJDE8BLm?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 31804 |  | [tx](https://explorer.solana.com/tx/4WR339K1f9LNntRW4huAeMohpqgZhzPUp1JRMR3L92MpGgoDDfgU2cUBvjDbfoW6v6ZALxLa2v9LYkirFyad9fVv?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1796257395) (expected Rejected) |  |

## 3. owner phishing: system Assign of the vault to another program (M-OWNER)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #3 system Assign(vault → attacker program): create + customer approves | 45561 |  | [tx](https://explorer.solana.com/tx/5UBLF9xGJS3Pk45uPe1rCNFMyFjzuc3DNWTXtWkpSi6qHfqaFuv3bKEc227itUVrpysdT6JkaReU8khCWaxM4eTP?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 36190 |  | [tx](https://explorer.solana.com/tx/562Lq28uWbTveLRS54mnVgH2gGBByRhkmBHNbcLzuQ6gHZMJRTFAJGpNSXwGQ4wBiLC5ZXgvbN8nmjdVAeAvwihD?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1796257398) (expected Rejected) |  |

## 4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | durable nonce account (authority = payer) | 300 |  | [tx](https://explorer.solana.com/tx/Jkkfn3kBm53gz6oe3EB2wPvzvarSkyARjBkyQeraR3cRQrYPQnjiHm2jj7bG1d26UxD6RHHx4zSbQ1aoSLVxTSw?cluster=devnet) |
| ✅ | #4 upgrade authority → attacker (created without approval): create | 38871 |  | [tx](https://explorer.solana.com/tx/45NHkXkMndbue9oXzH3ihaFvBrLFmZz5rFvQwmQzPdQPzAyqYMfJZxvc5nyix96n29C5728iQgAMu4462gXBzitj?cluster=devnet) |
| ✅ | #4 pre-signed approval submitted later (lands) | 8424 |  | [tx](https://explorer.solana.com/tx/4do29aAdaxqT4vUyduDvWAGuUsWswCXF1Ft37VWe4nG85ehLZMKS62eMUw8D1z9ZRs1kA7yd4qufQtbUwHqM5EBC?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 31782 |  | [tx](https://explorer.solana.com/tx/3KtFT6m14bJq23XNMNoDqjzU4RpCLDyB6CwNSqt8q6z9heoprzEjELZjpvPbJpupvZhk3wrJVNQKNKA5PYjxFYTj?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1796257410) (expected Rejected) |  |

## 5. config change adding an executor (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 add attacker with Execute: config tx + customer approves | 41358 |  | [tx](https://explorer.solana.com/tx/3117m5wRikGQ9DiM5LZck7kW3psmiMURKWKtFgCd2DVvxGxnviro38KGFuv8drZCcWnueY3X8ZLTqm8MFXihb3NE?cluster=devnet) |
| ✅ | #5 guard review (anyone can call) | 35684 |  | [tx](https://explorer.solana.com/tx/62DrfFKTVPxu17enDnqmuvkFoxqbKPD4hHccunbWu63iVrNaMXCTzK1oGr8Vq8XcCGHrJbL2pwUWj919spTq2N5A?cluster=devnet) |
| ✅ | #5 proposal status after review |  | Rejected(1796257414) (expected Rejected) |  |

## 6. Binance-type: plain transfer to a new address without attester proof (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.3 SOL to a new address: create + customer approves | 45286 |  | [tx](https://explorer.solana.com/tx/3ae6pq1wanFyEKSWSjzYGEwa26iKU21exjZYjG3qj3DTDU2XesvZvVE8bLsdAgs4PAKf5U3RJywp6Ttbzq7TTAkH?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 33395 |  | [tx](https://explorer.solana.com/tx/4gVfRiAGjinSmbgoM62gntDzyQiBK9aqZuB1vzoBarhbEzMsmovnSTAsisbMciTYLqZEnTgYeYhFDVg26fmr1sx2?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Approved(1796257417) (expected Approved) |  |
| ✅ | #6 guard execute, no proof | 32365 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/4GXHfVToRuSJHxUHDs6WqSccP63sB9BEw1QRGJcnHVP2h8Ky4v3bdnHomNBEUj35jddxawzxtF66R2LC7kPLKkx8?cluster=devnet) |
| ✅ | thief got nothing, vault unchanged |  | thief 0.000 SOL / vault 0.950 SOL → 0.950 SOL |  |

## 7. bypass: the customer member calls Squads execute directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 direct vault_transaction_execute by customer | 16021 | {"InstructionError":[0,{"Custom":6004}]} Program SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf failed: custom program error: 0x1774 | [tx](https://explorer.solana.com/tx/3TLJDk1Bn4Ji5m8XxA1V8VhC67jBm4EMUWbxBhH8U8UsMsMNvMwtGwfoNJn87wi7FCHC1kptssu4mu63GxSTSR28?cluster=devnet) |

## 8. large payment with a valid attester proof passes (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.25 SOL to A (known): create + customer approves | 54286 |  | [tx](https://explorer.solana.com/tx/gTdeL6F2bFBoBbTKVSVTgkKKrzgNF3pfp6jWpZiAQRYwUuLzgccQP9MsLFxoJqeoLpyr2eCYPRNNb9HfsyLDQFA?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 31895 |  | [tx](https://explorer.solana.com/tx/2bBcAbE1xbbcRnE8Fv3cPAz7jSSX63wCVJPX6SQRxZN2kZsMC12MBfWur6SL6dADdeqHs5agUWrG6yKoE8R1CuSW?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1796257424) (expected Approved) |  |
| ✅ | #7 execute with a proof signed by the wrong key | 24381 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/36ucLCwb1drK8mABwCCnsv5oorS6kV9L9KsGimn3BSmXGpw58oAevaeLumV9YDmt6ShBYu3xsqwFJnLjKcJNwqKN?cluster=devnet) |
| ✅ | #7 execute with attester proof | 45948 |  | [tx](https://explorer.solana.com/tx/4yed4Y7HGH1Mcehrx6esYaNergLEjZD1ZNvNtdEsURAHSCq1j78ehPqMNGSG2X8w4n3CuuNpBEqK18mbnwSmer9p?cluster=devnet) |
| ✅ | A received 0.25 SOL |  | 0.250 SOL |  |

## 9. rolling caps: new-destination cap and total cap (M-CAP)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #8 pay 0.08 SOL to new B: create + customer approves | 46786 |  | [tx](https://explorer.solana.com/tx/43iFgtz86FECbrKdkJCvrVBoUJJ6KpFPdNxJ44feHXnvCUqtoiQGGze1pFoWe3CRGCyJVKCcaN5Lz7GrcJZ6Jiek?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 31895 |  | [tx](https://explorer.solana.com/tx/2CnwbRrDwgk9m2Eq5XiUPanVogFVpAD5V1Z8iaJSSYf76uvLUouybTCzSgJMyH657naQCwz18f29GhHpNV9W3fcV?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1796257432) (expected Approved) |  |
| ✅ | #8 execute (new-dest total 0.13 ≤ 0.15) | 66505 |  | [tx](https://explorer.solana.com/tx/NAbQ7wDYiDZRsvRxPoDcvCbZ6Lhwf4CDteaQWHhJHnvrPX2RarimAXXJ2HSvHEx3AwoLwFBL8aAvyj6fBvHBKiE?cluster=devnet) |
| ✅ | #9 pay 0.05 SOL to new C: create + customer approves | 46786 |  | [tx](https://explorer.solana.com/tx/3s1mjJn99vMQkRafTEmjQzewPyCQzsDi8Cfuyv2Y7BrtsqvKnuy1UYMouT7gxmRt1cM5FYAYVbbUAEXA58xryQpu?cluster=devnet) |
| ✅ | #9 guard review (anyone can call) | 33395 |  | [tx](https://explorer.solana.com/tx/3txLPTc2AoJ7HiiPSe4dc631oB8UuYkC2WFNWF5ZyGt6XyCUB8wHprNWLewh3MV8zRAFwXDnkdQ4sZPEdfo1QS42?cluster=devnet) |
| ✅ | #9 proposal status after review |  | Approved(1796257437) (expected Approved) |  |
| ✅ | #9 execute (new-dest total would be 0.18 > 0.15) | 32500 | kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/hLyaW69xozSNYxMMGCduJNJWuYxZqL2aHVE5dePu7aUs4Cu3dvzNT13rgA16dmRMxaTaZpJ9w8aE16QDAmASo2Z?cluster=devnet) |
| ✅ | #10 pay 0.190 SOL to A (known): create + customer approves | 45298 |  | [tx](https://explorer.solana.com/tx/4JESrnw1pB6uwj9GRCz1oWjRSYC1L7hzedwdMC7V9dsq8xSdN3kGF1ZpWoUpurkfYnKTVKuRCirbg5Fe4dgpM1Eb?cluster=devnet) |
| ✅ | #10 guard review (anyone can call) | 31895 |  | [tx](https://explorer.solana.com/tx/3xZZZW2HfKCViaGAhzCH4s83LoNwHaLK2iYyR7nL6dHUCPpBnzDwUztRVX8gB74cFpfDypMUzcH889gNY4iYWtC7?cluster=devnet) |
| ✅ | #10 proposal status after review |  | Approved(1796257441) (expected Approved) |  |
| ✅ | #10 execute (window total 570 / 500 mSOL) | 20986 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/3krPzakbFdCSDbawbxoHAtiPYuWvdu1P7Jg5o1LEDAyvHKvmrMKcdz7k9ZZ87FpYGWuMqAZ6m6r2KSN9DfHndNPe?cluster=devnet) |

## 10. loosening the policy waits; Delay mode holds, then releases

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer set_policy(auth response Reject → Delay) = loosening | 8441 |  | [tx](https://explorer.solana.com/tx/3qyR1DVKxEFbHPeumKtJEk4GBcj47oovxC88N3jK9co8RrZ79KiJvdUt7LDtJ4iRALtCxP3uqXYzzs9T7DdQzDGa?cluster=devnet) |
| ✅ | apply_policy right away (expects HoldNotElapsed) | 5470 | {"InstructionError":[0,{"Custom":6009}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/wEFDqnupEMqwuzDteQDj5GXG8d9irU9WMJhkD8uvSVFYVegkPqqrKsUXMBZidTBKBsPBc5eWErn5gtNUZ7aQXDk?cluster=devnet) |
| ✅ | apply_policy after the delay | 7264 |  | [tx](https://explorer.solana.com/tx/5XUThtRmb1CTqXryuXATTde9vhcrmMbtjAFArTXG7weJD59uDPDwMUY9FAZuSSfKUnBRF9P1m4uFCQSQkRjD5UYU?cluster=devnet) |
| ✅ | #11 stake Authorize(withdrawer → new key), now in Delay mode: create + customer approves | 51709 |  | [tx](https://explorer.solana.com/tx/2MSDCAXJZp7gFbfEzx5Eu3GwNWirhH8N89o3X5LNrhXjxuyRzbF5oLtcoU1UMZ63k2McgDzwvLr39cWChcx7wAyg?cluster=devnet) |
| ✅ | #11 guard review (anyone can call) | 31796 |  | [tx](https://explorer.solana.com/tx/3V9MgmkF5sucAMYUYh7dCT4yQpRskgopm9oxCRgFr6iXTpHscjrJafrsPxx5ESXJyjR9PpmXu8TLnZZATtH9SVgV?cluster=devnet) |
| ✅ | #11 proposal status after review |  | Approved(1796257517) (expected Approved) |  |
| ✅ | #11 execute immediately (expects hold) | 18974 | kova: execute blocked, reason 13 | [tx](https://explorer.solana.com/tx/2h5UBWfDH9pW9XvCmzH52aFw34Hve2n4RZS4JdTQvNKEirj71M1sE2Vkjyhhyv3gmFKvWbND7vLzNU2hkgBhD587?cluster=devnet) |
| ✅ | #11 execute after the hold | 54787 |  | [tx](https://explorer.solana.com/tx/2q1gq97NLzXemSuM8dKWdLsj5VJCqubP4HkajBgQGkeEHYair9tCwQXocXx2FjshE6UtMp8SigB1dqRGrndqRzXq?cluster=devnet) |
| ✅ | stake withdrawer changed only after the hold |  | BmGke7o9VE5ouJiUXwLmt64Ym7bSNCDq6rmXMn44bzk2 |  |

## 11. exit, phase 1: request and early attempts

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #12 bad exit shape (guard out, nobody can execute): config tx + customer approves | 47240 |  | [tx](https://explorer.solana.com/tx/5qQNbBavYKwesJtZMxAG1hj9xhd3s42je8y8h4MJSCAcsjE8tTeYsdLN71oip9LDmqJ6QHfZo2KT33UkeerfgYX5?cluster=devnet) |
| ✅ | #13 exit: guard out, customer back 1-of-1: config tx + customer approves | 51846 |  | [tx](https://explorer.solana.com/tx/643Efejy8eHvss3eypvb8Uygd7awG8GHaGoeFbbrrUMa5gDqU93JXnsGgtB2UNGKqBAmAYo2xsxxnYLyEja7FXMW?cluster=devnet) |
| ✅ | #13 exit before any request (expects ExitNotReady) | 9650 | {"InstructionError":[0,{"Custom":6011}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/4ZSVsnMghLLZXy3psVAP3v8joM29jnkbTHSFA4hFzstdrX7R3Mxze1Ts4UntMK8TFA94imfeBnwvzvFkgEqXHvws?cluster=devnet) |
| ✅ | customer request_exit (86400 s exit clock starts, event emitted) | 7331 |  | [tx](https://explorer.solana.com/tx/2YV12mjXwzYSmHNTRbHSNbhi8qpxWMQiy3gfSF1ZrKDidvzsgDVXbmjfjaz2VVYefMs5SVDtgcmK5TdzqGsVXQUw?cluster=devnet) |
| ✅ | #13 exit right after the request (expects ExitNotReady) | 9652 | {"InstructionError":[0,{"Custom":6011}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/53E2iYjku7uYTqYKoAAFYPja5dgYNB8cYs7b8KGGcEUoFzVzHXF2EUiVUYeThxKhLTz1NgiXJ2psKc8Kyd8tokhm?cluster=devnet) |
