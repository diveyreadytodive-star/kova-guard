# KOVA live scenes — devnet M-TOKEN / M-LOOKALIKE — 개발 모드(대기 단축)

chain: devnet · steps 52 · pass 52 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)] multisig 4Q2tciJ3U1qsaC4WxCjUqUMBBqqi5QkmMo6KZr7saWv8 / vault EQYtK4P3VResJs4Fkj3FZkX7VkkqaxSc1Ct7fhxv6Vrh / guard PDA 4HPqEYQVRh7bGBSQ49BaBwfpLggp8yqCrkon4o8xV5Mb
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] P jWT9…wNbT = jWT9EtXZNJ31rw3V1tGU88uvALEtqaRPLQPsW1BwNbT
- [23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)] look-alike jWT9…wNbT = jWT9EtXZNJ31rw3V1tGU81zvALEtqaRPLQPsW1BwNbT
- [24. registered protocol withdrawal: amount read from the data, or proof every time] multisig 8hR9PUQeqGEMuZLZieCap89j2xSButMa5ZzFcE1en4dv / vault Do4NRwwG6oSSKNrhB8ozfUmo3egS77g3Q4QwenUniRyT / guard PDA 7C8UWi1zpTRcV17DpFbYdAGmFKHETkYoESEhXoHBfUWy

## 22. SPL token treasury: transfers, delegate, owner change, close, mint (M-TOKEN)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/5jZ9zHA3FAAPBX5navRroZE9rDV7hJpDD5HwSjvMRkTQZRa1p6VjnZ6WRRRr2CXXwXVF9DUpZTdwkD955cZAkgGY?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B) | 15831 |  | [tx](https://explorer.solana.com/tx/2ugbSS3XayDMsZrkjAkNmidSmEfAQNhg3ssaMRgPUoCLfERdxddXWSdprittJheMoB6XrMsdsVhGDLrEKLFYkT6R?cluster=devnet) |
| ✅ | test mint (6 decimals) + vault token account + 1,000 tokens + recipient account | 28996 |  | [tx](https://explorer.solana.com/tx/5XN4tRLfRjFkcWGmi7MaMa4Wtwt7RUWx5z5MjfofdTkT8pa9v1RznANtpV1GT8ygvbD1RH9SG2iCN8Z2aR66KuzC?cluster=devnet) |
| ✅ | #1 TransferChecked 100 tokens to a new token account: create + customer approves | 46276 |  | [tx](https://explorer.solana.com/tx/3okg3Xn5ZXy4g4oa8hXLiGaWjVJiJSPqZoYhdQeht5T4fXFwPLSeZbmv5hzJUWUXGEjGY4Xw77uvCVRbAKPKqYL4?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 33680 |  | [tx](https://explorer.solana.com/tx/5bKvJmyDBJ62DpMFwj3qsk433VWdy4UoVwmGT8Ap3NyAEF5seq2MLnKwfvmEwCa1YnPY46XCipZCPgPHFZ32mKQT?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1796192664) (expected Approved) |  |
| ✅ | #1 execute without proof (new token account) | 33313 | kova: execute blocked, reason 25 | [tx](https://explorer.solana.com/tx/5K2yaqgxhJr81ZqGit6HbwArbDGEk8awxCmiSk6DZJxeUgcFZVZBPR5ExmxLvsMM1gWCiMBdjHZYa82VpXBY5ELH?cluster=devnet) |
| ✅ | #1 execute with attester proof | 72839 |  | [tx](https://explorer.solana.com/tx/2jHLVxLZbiUGe1xGFX34bZ7fS5JCRdCxR7sq6C7mUAtd3nkZSWDvPAfDZTTQjAXHq9WxP6Bqm9xFyzBeTBpXDoB?cluster=devnet) |
| ✅ | recipient token balance |  | 100 tokens |  |
| ✅ | #2 Approve(attacker, u64::MAX) on the vault token account: create + customer approves | 45425 |  | [tx](https://explorer.solana.com/tx/4pDtcaDPv5NRBMaeQr9rpueitGvukAzhPYaCBWyBW1b7hSK5ntS4CqSEn4LPCrWhU58Cr9jWDYuXmHhaL4rTkSdi?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 33351 |  | [tx](https://explorer.solana.com/tx/2bvVm7dY77Z1knoTGR4VwNSontKTJXfQvz6K1zUYDTLYPjJSeGixT7RkRLVcqXFG2FqUDquanpHTYCUJ4KJa1ZDU?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1796192672) (expected Rejected) |  |
| ✅ | #3 SetAuthority(AccountOwner → attacker): create + customer approves | 44742 |  | [tx](https://explorer.solana.com/tx/4cav7LduKqjkf94gyR3qtUnLuhYTzuhr4zXVjtksNw9zgi5Cpqux31jBwPkToGz7374xLV3nsnycnsJXcatfMSG3?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 33308 |  | [tx](https://explorer.solana.com/tx/k3rDyM7FfEfoNZLzywKd3eVwsrCFewmgZruFQFyNwrTsZTS411MdcCeZTtgQakq4n2m4F9zyUnKJpNzfMzbGoRE?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1796192675) (expected Rejected) |  |
| ✅ | #4 CloseAccount sending rent to attacker: create + customer approves | 46819 |  | [tx](https://explorer.solana.com/tx/4LHzQh8puPUEjX6dnVtHWChPxsGwKg5yRsmttf8hRiEJQHXFebWXb36TY87sb8c4NMaZLwxZofShVmR6Twws22Fs?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 31865 |  | [tx](https://explorer.solana.com/tx/5sMkmNezsjYDCLc4m5e9SnxbeMwksh1aPJzz2RreRDwQSqiPRFpB73eNEv2HJY5eTeQVXiYgrbx5mRuEVwdN1pmX?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1796192679) (expected Rejected) |  |
| ✅ | #5 MintTo attacker (vault as mint authority, Cashio/Wormhole shape): create + customer approves | 45425 |  | [tx](https://explorer.solana.com/tx/UimqPb4sCdhRtzCe7Nn7v5bvU6ph5Zsb4vq8sZ3aFCLLwm4atDJsTjKjiyefVP2PyUtweNBYCEYHwt3k7VicfhS?cluster=devnet) |
| ✅ | #5 guard review (anyone can call) | 33355 |  | [tx](https://explorer.solana.com/tx/pbgDWDkZsCDB8yRLGAdiGypxinkVZXTphLXmYotuJBXvac8XQSGpVQrzw9eXTjR3VRYShKEFWSkjgKF7qbkma3c?cluster=devnet) |
| ✅ | #5 proposal status after review |  | Rejected(1796192682) (expected Rejected) |  |

## 23. address poisoning: payment to a look-alike of a known address (M-LOOKALIKE)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #6 pay 0.01 SOL to partner P: create + customer approves | 46606 |  | [tx](https://explorer.solana.com/tx/JmLeZVj4id6MXXGwXnWL1CeaxdQ1Ej7cTAomcycoJ99NxVYnRWK8pHYXR3bbJxtb6RjyB7HYdRm7upSfCi9RSgL?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 33506 |  | [tx](https://explorer.solana.com/tx/5g6AZgLRVHupDgj8bFBspenU1X8UnVxsVKDvvmNSNG9LbnM3mX8N13e421qusMni55RrpeZQsrKDzWx2et5XenwJ?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Approved(1796192685) (expected Approved) |  |
| ✅ | #6 execute (P becomes a known destination) | 66279 |  | [tx](https://explorer.solana.com/tx/d9nRcXD6bJadFFmVTXM6XbMjMRaXkDYW7YXaRVP9tyJdB9TFqcm4SzvCi46RQuX9LYZoF7FHqAoupdS5KEFzCEh?cluster=devnet) |
| ✅ | #7 pay 0.01 SOL to the look-alike: create + customer approves | 48106 |  | [tx](https://explorer.solana.com/tx/4yFVbZz17sxiZqFobjyyExEdAXdSngPLfsxtpNfKaeboZmt4KiU87i1fSezP6MpdC4wdeBBX4xpNcmgP53tce6us?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 32006 |  | [tx](https://explorer.solana.com/tx/2wZJFz6CbUtAgTwrmDy84GQ2d5BYdAdLqsEtqFhmetfRk59RqPrn77xXnkPDhTNyfzHhQM9y7Z8Nds8Mojh5JKqx?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1796192690) (expected Approved) |  |
| ✅ | #7 execute (looks like P, never paid) | 32100 | kova: execute blocked, reason 26 | [tx](https://explorer.solana.com/tx/33ThoeLvVoMZYsjJyS6QFHVhBG2fXXiwaQiKsmKQvAHdnDRY26p5HCySx6F7fPQtyUmCxfyCgw4uxmpBo9ECiRws?cluster=devnet) |
| ✅ | look-alike received nothing |  | 0.000 SOL |  |
| ✅ | #8 pay 0.01 SOL to an unrelated new address: create + customer approves | 51106 |  | [tx](https://explorer.solana.com/tx/57z91TBZmU7wygRzReDbpmywsz5vRoBQN3qjENQPK3rJi58CQe1DxAuMz4ALKVDxiTCne94nGeH1jPon2zwUQG5u?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 32006 |  | [tx](https://explorer.solana.com/tx/4Mza7cBD6tr5w3MaFwG7XfWVZr3ywnNG13jtQUvRWKcM1fbZxNbR6yv19ZtbHL1JVV6eBw8Zd42cM5Fa4j1vTNfT?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1796192695) (expected Approved) |  |
| ✅ | #8 execute (new but not a look-alike) | 67004 |  | [tx](https://explorer.solana.com/tx/3T8ubQGTqeE51WcgQgBezcfDdTQGTr1961RMbSUAzwKst6zqWaNFbiL7eQeZ8VzH5ZQ3gh55UgS63ZRrtFynJytd?cluster=devnet) |

## 24. registered protocol withdrawal: amount read from the data, or proof every time

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  | [tx](https://explorer.solana.com/tx/3i19H4vTtGGpLA3ucHY5nyuXdfDfucQQEuj28HV1fAJzVusmTVGryZ2A125TnjXjj1qPSe2zuwbQwsr6CKYZzQei?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B) | 20601 |  | [tx](https://explorer.solana.com/tx/2KP3ZwGjS4bC3XxyH4djcL6z9WQaUetY94uEwHULoPEk59kyYNnQ7c7wN4igpCkRZhKij73qtmrTet2cpW9PTPtj?cluster=devnet) |
| ✅ | #1 registered withdraw, amount 48 lamports: create + customer approves | 45603 |  | [tx](https://explorer.solana.com/tx/3vkwq59ENzCPGRSLB9c1RUge3BXT6RB9ELZ5mhvznPQr9o18K2kW4edJVXPcgEstN7NuH4wpeMqdUQXKZt2iFbmk?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 32134 |  | [tx](https://explorer.solana.com/tx/3gNLohHC9sBtY5v28rqCNTPLWfKt6y6oiJxG8MAZisa1uV2QfhrPs3kqyyB86AEigLX7hNp4WLPHBx3FXVDbbMhq?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Approved(1796192704) (expected Approved) |  |
| ✅ | #1 execute (small: no proof needed) | 89812 |  | [tx](https://explorer.solana.com/tx/3KRpodofBXE2JXiCgbwSYkiUFE6xWzQTNh7TMDASP6qWeDCtTevFPbPrf5tS5FtEGhdb3U3s6ohWLiLVNoJ1GyKM?cluster=devnet) |
| ✅ | #2 registered withdraw, amount 0.808 SOL: create + customer approves | 45603 |  | [tx](https://explorer.solana.com/tx/nbH6kdC4Ku2LJWJ5apjyWJWJpv3c12XNu2mgXG8MRXCfS7AQEVpGyYjtrT7HRBTckuedb7n4sDJVbQzmuJTpdwX?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 36634 |  | [tx](https://explorer.solana.com/tx/51qE6HMaD5R6fX2eLobE2V6ipDm7sHYSpCFfCdpNrAousu7rMrzMUL3uZk2fwPsdB3HGubZers2otHRj7J6LXy57?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Approved(1796192709) (expected Approved) |  |
| ✅ | #2 execute (above the 0.2 SOL proof threshold) | 20912 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/5uVEmYg8NHhJGhiok93yANhkejydsgKuBQeXeEJof8D3iETyTFFRfwx2QkGGPG4hxZdrpuYCyC8f5a3PFKN7DJfa?cluster=devnet) |
| ✅ | #3 registered WithdrawPnl-type call, no amount in the data: create + customer approves | 47043 |  | [tx](https://explorer.solana.com/tx/63fqh8XU5V2XNjKDqqN2n3WXkafVhDMLQE2ciDa5jJh9ofcEmxqu44ynZhrDgEaJ5MvdE7YCo4QjnrqTtAeGBF8L?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 32138 |  | [tx](https://explorer.solana.com/tx/4nMkbVF4gQ4jy4hxpvZEpuKfgfnrSrnZrqsvfg137VUNVsAXmrytj4svc3nUYUkqcrq2mhR3FWfmVTEP4XiAa65T?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Approved(1796192714) (expected Approved) |  |
| ✅ | #3 execute without proof (size unknown) | 20927 | kova: execute blocked, reason 9 | [tx](https://explorer.solana.com/tx/w1cy4hFnrzM2Pcypiw4sMLB8XAp1QZQrRFP9jBGU5KLpxfJeb466u12G7u5EKQYaRjBGKmVsujzhM13rSTk39qC?cluster=devnet) |
| ✅ | #3 execute with attester proof | 62480 |  | [tx](https://explorer.solana.com/tx/4p5CGpmqRijoqhnKUyLJNbtfZxUfKzD56D7Kx1NZeBoZoV1qVH6oXsQGnDmGHSAWZEWSNwwJ9eZMEnrK8r9q6Xrh?cluster=devnet) |
| ✅ | #4 same protocol, an instruction that was not registered: create + customer approves | 44043 |  | [tx](https://explorer.solana.com/tx/25KtXT2CKxAuE8479Zqazxx3kvAjeVYSsd5aGddNTi3vuN5kZvfACooDpZamPApT2YTnkgn8YuxeZWWrpdeYVmkg?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 31883 |  | [tx](https://explorer.solana.com/tx/5tkjLntPKE1nAZHcx3acC24js1kyQJSrG2Gp5dD2uxs2QM3KtWKst7SWxxrfEw7wJEwSJfXg47Gu8ac3BJ3KNMwP?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1796192724) (expected Rejected) |  |
