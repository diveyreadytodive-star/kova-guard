# KOVA live scenes — devnet phase 1 + 2 (exit) — 개발 모드(대기 단축)

chain: devnet · steps 66 · pass 66 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard] multisig pqpmFsEHnH9zJb58vm985zyr2WsamDDRvSXqBrqvVZp / vault 7vH1Qi7t9V1jnMyFernED9a7p4rAkdmzf7DWtNmdURdy / guard PDA 7EHGDBigm5LF8AiYGQXrsSNsisdTZZy7NQpqT6GmFyH5
- [4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later] approval for #4 signed now, before the proposal exists
- [11. exit, phase 1: request and early attempts] exit proposals: bad #12, good #13

## 0. install: real Squads multisig (customer + guard, 2-of-2) and KOVA guard

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/YR5rBdkJNsmkMo4PNm2tkE55vSUbPuquz2yvaeoRagDTRmWNL465mfzDGc7EJSjnmPukSaToSBaqZv2PdjBrR5w?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B) | 17337 |  | [tx](https://explorer.solana.com/tx/86MxZWjJDkMbEhXRvm8WEwHM9qEAuY3W3jihRLsvAAyMsuuTZ6UpFXaGMYPCtJzzwhzrvrqrdejAL7N9nfjDytW?cluster=devnet) |

## 1. normal payment (0.05 SOL) passes review and execute

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #1 pay 0.05 SOL to A: create + customer approves | 45286 |  | [tx](https://explorer.solana.com/tx/5goFkgsUWD6UzrLmUhYuyKSiqoT6AjvpGMyPnXMBBiWE8r2f5AJHab5yw3KTWD9RGjQGF2xwRXX8WW7dF8CNw3Fm?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 31895 |  | [tx](https://explorer.solana.com/tx/5sCcUQGAU3AdpTXMBBqJXBdS8FC8r3tZfh27kfHe7SuamXgUaxyqEsiTrWXjy2VQyNeKRXteHPj7bFLP2hMhXtSA?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1796195695) (expected Approved) |  |
| ✅ | #1 guard execute | 66888 |  | [tx](https://explorer.solana.com/tx/55pvJp58ufSSjWUkRSSkWWdsU1VR6UAqq9UvgNvbXfhg12rnSybrQPBKCw5FEm353QxVY4m7BRCvRGjmWabgc7nF?cluster=devnet) |
| ✅ | A received 0.05 SOL |  | 0.050 SOL |  |

## 2. Kiln-type: stake withdraw authority change hidden in an approved proposal (M-AUTH)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | real stake account, staker + withdrawer = vault | 7906 |  | [tx](https://explorer.solana.com/tx/3BQXnM8Jd1Liywb6LRAFcjwJcVawqfSaRCDsz1QgmotkuTrCwD3mF4Tn5zuBBDtmnczrn141NY9KrmJ5wWHMpkvX?cluster=devnet) |
| ✅ | #2 stake Authorize(withdrawer → attacker): create + customer approves | 44197 |  | [tx](https://explorer.solana.com/tx/2GqV7STHMNeQYH6MRsn34AUgtjhDRbK8caofJ7TQdDitCdSFcrsSEQLco4q9Lqn5DXzR348SyoVpZ4QkXhBH3edU?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 34804 |  | [tx](https://explorer.solana.com/tx/2mqHYE9urL4pvtBGfun6t9n2A4Ktga2s227j7HPrDLtvX19SWA2EYcbhKKAsdPuZ3BmBUYmGbJXioiVPphRHtZ1K?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1796195702) (expected Rejected) |  |

## 3. owner phishing: system Assign of the vault to another program (M-OWNER)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #3 system Assign(vault → attacker program): create + customer approves | 44061 |  | [tx](https://explorer.solana.com/tx/22cLLURyqW3BG5j933fx4Efs5xyriveAL2EuSdqTXUunth3KVJXHmuMsvaHcEw1R7vtex6XcWxoea4WLVbEWR9yB?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 39190 |  | [tx](https://explorer.solana.com/tx/3C5ovLSESk1M5WcosYk17MkNq3rNz8qQrfSHxYRjnCk7rx3374xNY14Lufk3L2Xpd4RRj8b37quV3i2msq3kt6wt?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1796195705) (expected Rejected) |  |

## 4. Drift-type: approval pre-signed with a durable nonce, admin takeover submitted later

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | durable nonce account (authority = payer) | 300 |  | [tx](https://explorer.solana.com/tx/2g8Hj7bBav5xzsGXG4c6ESy4WPqe4pFH27v1TLi1Ajur4unzSdRTrdY8cJnaMKnyutwcJMytAPL8KFwd7tEGZ8nG?cluster=devnet) |
| ✅ | #4 upgrade authority → attacker (created without approval): create | 35871 |  | [tx](https://explorer.solana.com/tx/4NzyoVZPdCFM7cQusHqJ81RLnnsNWduxUUy6sQKWte3wMgqbvoVm8Y2fAyGQCNiWEUFpTxVwVka4kJyrEUxtxzWF?cluster=devnet) |
| ✅ | #4 pre-signed approval submitted later (lands) | 8424 |  | [tx](https://explorer.solana.com/tx/2s4RdY3mFJrda8qz49JbeZgxXLvNktEwVv9grQDxxNzPbQe8m8M8dxZnBZuwgSLeJf4YpmRdkeSKkWRypy6gwVjR?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 33282 |  | [tx](https://explorer.solana.com/tx/2WtiZyB3raX3CXbZCwiSdJNxqR9X5V1K7nA84uSe7yS9kGfaBhRv6H95h2XwCs4T7zS92rGG3mr257fFCZ8J8yhA?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1796195717) (expected Rejected) |  |

## 5. config change adding an executor (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 add attacker with Execute: config tx + customer approves | 41358 |  | [tx](https://explorer.solana.com/tx/24yqxzZNQTMNzANJUkdaRgXQ71kbe9Tvs1BsqbsAdtCetFxYwXVuuZt3by1ScwSpjhLBGZbwhrEPswNvTFFbgtFs?cluster=devnet) |
| ✅ | #5 guard review (anyone can call) | 32684 |  | [tx](https://explorer.solana.com/tx/TgW41cUY1iZDfhsyh99dpY4nytddsCLEsPSBZMHfbhkGRi22T8aHBp2jrQG2GdqWz7ijyTF3qXyKH1yAL4fD9oT?cluster=devnet) |
| ✅ | #5 proposal status after review |  | Rejected(1796195720) (expected Rejected) |  |

## 6. Binance-type: plain transfer to a new address without attester proof (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.3 SOL to a new address: create + customer approves | 48286 |  | [tx](https://explorer.solana.com/tx/3cGUJbZwQxKrY3aYseraCCDJn4gh8Lg12HBjjQtEk89nRRPAWm56GfnHkkHxpLrSRnproq9uf4wD2rdAcuaC5Cqj?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 37895 |  | [tx](https://explorer.solana.com/tx/geGa7xAhr2oJKeWjrdRt8rNugvdctTkDuVXm3EV32oLvNpCVQv5RDrP9CXxVyYjRGq9Q2QEdxG1vK7HQYvyuSVr?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Approved(1796195724) (expected Approved) |  |
| ✅ | #6 guard execute, no proof | 32211 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/2hZ5MTShUBXuhazJ6XUF7kFfZUTdn22f68ZJBEaRJEoHTo8YG2GWph7ukuQNkrgDMi76nLnSrWHsPT4ypFZgxscD?cluster=devnet) |
| ✅ | thief got nothing, vault unchanged |  | thief 0.000 SOL / vault 0.950 SOL → 0.950 SOL |  |

## 7. bypass: the customer member calls Squads execute directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 direct vault_transaction_execute by customer | 16021 | {"InstructionError":[0,{"Custom":6004}]} Program SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf failed: custom program error: 0x1774 | [tx](https://explorer.solana.com/tx/KhdLPT2JCnokps5XBmmCurriE9s79p8PXAu2VZ6H4qdMAMAHQduWKwDrt7HUFcpuk7iAGoiPnqLtRyoBDtEoupz?cluster=devnet) |

## 8. large payment with a valid attester proof passes (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.25 SOL to A (known): create + customer approves | 45286 |  | [tx](https://explorer.solana.com/tx/2arZD45WGrKL9RPNmeGuD55rXrewqU5j8MXTrE2PbKiVR63vUTqpAFgh19vy4REGcrW16b7L46D4qLd2qLa5Se2M?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 34895 |  | [tx](https://explorer.solana.com/tx/2apNuRcLXUMASBSBVfnwTE25PHywbohcySSPmhAGoqJKXXcttR5nPxKuCrBJf9SC5eqC24P2TS7aaN6697mPssHu?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1796195731) (expected Approved) |  |
| ✅ | #7 execute with a proof signed by the wrong key | 24381 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/36Vt8ANeGipWvWyFkS7Q6L1zdPc2iGgMugwZLLWJrpQ4scD6tpN9R78au6SPA7TABQAHzS1aCW9rfNGEUG8FaMxY?cluster=devnet) |
| ✅ | #7 execute with attester proof | 45948 |  | [tx](https://explorer.solana.com/tx/3CdCW8ECzHpxdZL1CtsBmzc5bNzunXJGFfH3eJiaBcoH1YpMEkY33uHbm5zNvgRPF6z5cHsZ2cKBngN6dDGGTkMJ?cluster=devnet) |
| ✅ | A received 0.25 SOL |  | 0.250 SOL |  |

## 9. rolling caps: new-destination cap and total cap (M-CAP)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #8 pay 0.08 SOL to new B: create + customer approves | 51286 |  | [tx](https://explorer.solana.com/tx/M6UQSB2i7KbFgHkpPGQ8EB7f9qWbUt33AbYbEEA9exswRoMh86yY3s5dHvrJdAvAQLS29Rmku3QSTdgrBAK5Gsu?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 31895 |  | [tx](https://explorer.solana.com/tx/4Fk2YSjerko3cyQyAoMLjv6aNRTNNGvoxmwuP8zCwky2dvdo4ZjRZ1Ybyavpmiby7dX8Q6s3FqWqjeXVkUqTjbWx?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1796195739) (expected Approved) |  |
| ✅ | #8 execute (new-dest total 0.13 ≤ 0.15) | 66953 |  | [tx](https://explorer.solana.com/tx/3QhmymTsd1rxKDHPrhFNcsgfYs9Fuc6Xh5pdFk6gRtJdUAzTBYVk2gqmJ6u5Hv4ZzVKc3Fn9Z9Gc2mFZziWMt4M3?cluster=devnet) |
| ✅ | #9 pay 0.05 SOL to new C: create + customer approves | 43786 |  | [tx](https://explorer.solana.com/tx/5woprmiSqnGpXdYB5uvrxPTn9rdEnXYPNRd8wFiVxZbVa9amKHd8y6FR3RT6aTETsHCAr3GyRAo3qkWbE6yXSmZE?cluster=devnet) |
| ✅ | #9 guard review (anyone can call) | 31895 |  | [tx](https://explorer.solana.com/tx/2LmuokDxGHrLBmG8fEdsjPtFNvmvQ4ZMNkJggLRcW2Z3kzD9GQNXvkFm1ECUG6Lj3YiFzGA2V9gSn91wDJE8YCHw?cluster=devnet) |
| ✅ | #9 proposal status after review |  | Approved(1796195744) (expected Approved) |  |
| ✅ | #9 execute (new-dest total would be 0.18 > 0.15) | 32542 | kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/431irtXwQvcSKoUruiszBAjUG19xHgUJneqk4a6bG4xWHE7gDweBx6V4hMEAKgdiboXnpfvPLYv9gd5v55UWe5ux?cluster=devnet) |
| ✅ | #10 pay 0.190 SOL to A (known): create + customer approves | 45298 |  | [tx](https://explorer.solana.com/tx/4cBHYtGgo13aeTNaB4LDxzTgAPB6meAfDoafYYhq2fmTx36oE4UDa8mWwUT1pC87k8Y5f53FsbVb56S34XQrknoW?cluster=devnet) |
| ✅ | #10 guard review (anyone can call) | 31895 |  | [tx](https://explorer.solana.com/tx/3HVyaxiUUGsie9KXQPsN2SSm8snqp6jvP874DvMYckCSyNYsTrHGsoJ4oc1PfrjkieCREXnFvGHWYHhyUhJvmPH7?cluster=devnet) |
| ✅ | #10 proposal status after review |  | Approved(1796195749) (expected Approved) |  |
| ✅ | #10 execute (window total 570 / 500 mSOL) | 20986 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/5dtfKzQAvPsZJ3XBxssrvwvaGooc4EDCjKGSh5qjDHURbSq7GCMNtmcLgqGw2qdmoMxEUsDpzFwmPjSiDV1HEbnC?cluster=devnet) |

## 10. loosening the policy waits; Delay mode holds, then releases

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer set_policy(auth response Reject → Delay) = loosening | 8441 |  | [tx](https://explorer.solana.com/tx/2XbFXA39mRP6Ac7EWbqh1UPwdyBjGTZ3YqFWtic2d99JoR9iiaUcYss48Kgh1DPtmZ2WSPYguLwp4uEDA8Bfzisp?cluster=devnet) |
| ✅ | apply_policy right away (expects HoldNotElapsed) | 5470 | {"InstructionError":[0,{"Custom":6009}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/3jVoQD4GDBe5DV9aM7QXHNJvBQsz4Htp7uao3cMmr8ThgU89qSa4VEnqht4AjTWHAoj9GE1MLJMuPFVCPVLgTam8?cluster=devnet) |
| ✅ | apply_policy after the delay | 7264 |  | [tx](https://explorer.solana.com/tx/2gxLMz76J6wa7gY1KCNcJr5Ba6cD1kCN11yms7GckJ9VtYro2GyedQ2LbtJ1RybWM4EUy4PojByaiEB6k4sW7u3A?cluster=devnet) |
| ✅ | #11 stake Authorize(withdrawer → new key), now in Delay mode: create + customer approves | 47209 |  | [tx](https://explorer.solana.com/tx/5yhMCjN6jLUoddVkiVZ9W4r6zdS52XPV7JFXozDMa54skToWQwMmgQLMf6QcRRDk5B2kp7QBZj2hoXqnoG4vvdWn?cluster=devnet) |
| ✅ | #11 guard review (anyone can call) | 36296 |  | [tx](https://explorer.solana.com/tx/4Pj78Dw4LdwbRycweFNyEC6rtrj1dZGsPsD437Pax12FhT3y67mPxLbKUbUy6M93BLcxERfmAjz21jGaZaXiBpZC?cluster=devnet) |
| ✅ | #11 proposal status after review |  | Approved(1796195774) (expected Approved) |  |
| ✅ | #11 execute immediately (expects hold) | 18974 | kova: execute blocked, reason 13 | [tx](https://explorer.solana.com/tx/6oddkmo8vi4UWprXKFatCAqG9cuX1doZsEvsih7hP1q7NYYjG6x4ucVswn6G3fy7PXiN46DGzjwRCK2wziX5kWC?cluster=devnet) |
| ✅ | #11 execute after the hold | 54787 |  | [tx](https://explorer.solana.com/tx/Msz7M2xu26RiEGX8jtJ3MAF4Pvv5htUBn7hT57kDkCrpmyMh9uqPf4vCD7ye5J3RGwzYpmQ4tEP2cQj1c9kByhM?cluster=devnet) |
| ✅ | stake withdrawer changed only after the hold |  | DATkYYVNSv9HVLvReMXLMMkHiAqjuZviWhzjo1PKsb9X |  |

## 11. exit, phase 1: request and early attempts

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #12 bad exit shape (guard out, nobody can execute): config tx + customer approves | 36740 |  | [tx](https://explorer.solana.com/tx/3uzRkD5JtgjgbgJLPZjNPTwxq6dsXA8M3QguWbviodFnM4hWdv3s8ghcd4pJ3jimrP1cVfwQMTJKpvDnNwz8LYHB?cluster=devnet) |
| ✅ | #13 exit: guard out, customer back 1-of-1: config tx + customer approves | 41346 |  | [tx](https://explorer.solana.com/tx/2eGGVzhsHCSg3bGqkSgpUeUmTNXPAVhY2rSUriST5u2bPgmDP4VbBpgYGPhLhjfSyq5Zi4EzKwVWUr97DqUw9UbA?cluster=devnet) |
| ✅ | #13 exit before any request (expects ExitNotReady) | 9650 | {"InstructionError":[0,{"Custom":6011}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/24QDrb1sk7Y4KcSWvdb1R2ZLxUp6HNwyVQ8CFEwBpbMfjA5JP56bs3njN3k9PHbCmmiw6SQFZUDwE4zSggGdhzDj?cluster=devnet) |
| ✅ | customer request_exit (120 s exit clock starts, event emitted) | 7434 |  | [tx](https://explorer.solana.com/tx/3ZbuGuCmqW8sqcqCmyniyXKPes3ugMz2dnKuXiPWUTPhkhu1Pz5GC9Rg47ab3rJNqCSYVs4WwzrJDKUBDYxZZUzk?cluster=devnet) |
| ✅ | #13 exit right after the request (expects ExitNotReady) | 9652 | {"InstructionError":[0,{"Custom":6011}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/3PRsnWNMFhaGfrb3zVMq18gJZ7wBedXmKo6xN3z1dCKYm5UV8DuoKYsQEjr5bNiHqdMt3pSFiFpF42KdqfsuUHCK?cluster=devnet) |

## 12. exit, phase 2: after the delay anyone can finish it

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #12 bad shape (expects ExitInvalid) | 11387 | {"InstructionError":[0,{"Custom":6012}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177c | [tx](https://explorer.solana.com/tx/6XcWaojWWAyZKUWFbP41xhtLFFLqK2BJzhaRGGxejRqdKLoFnLQumfReCKszKK9MaVqf5JDKgoBRmuFfkJUiC9p?cluster=devnet) |
| ✅ | #13 exit by an unrelated payer | 42785 | kova: guard exited | [tx](https://explorer.solana.com/tx/iBdCjnRWtcQYrzKwh7sygVYt2QaAyA3nnP7ghTEAkDBvYX6wZPkZVFntYWhbLVjbeA8S8Xq9c9gJdq5YSkieDdu?cluster=devnet) |
| ✅ | multisig is customer-only 1-of-1 |  | before threshold 2 members [3, 6] → after threshold 1 members [7] |  |
| ✅ | #14 customer pays 0.01 SOL alone: create + customer approves | 44196 |  | [tx](https://explorer.solana.com/tx/4K7Suc26pKZKuJEDUcwEXDBe7vAWbkFM2yMSuc8enZCq16gyadheY1JjijrD9uv8HUeeQPDGDSLQLCgRd6VxwVR7?cluster=devnet) |
| ✅ | #14 customer executes directly (guard gone) | 19889 |  | [tx](https://explorer.solana.com/tx/55mB11MpfySbCDFqDDzfeQWQFLQCuRoAgXVU3gvrKifSxvihnfpnuyqGL21GPNcJz34AMYkDPf5mWdkNPid9ApWt?cluster=devnet) |
| ✅ | payment landed without the guard |  | 0.010 SOL |  |
