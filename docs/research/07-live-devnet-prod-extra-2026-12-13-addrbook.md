# KOVA live scenes — devnet extra cases (둘째 프로그램, 운영 하한)

chain: devnet · steps 69 · pass 69 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ

- [14. hidden instruction bundled with a normal payment] multisig 7GYxATqENLqV34Tbr71WXTKA5ZdG9La4ovMEisL7Mcb4 / vault E95wjCdq7jHd6Pxnnza3WRjMXFAc3ZckLpNtNDaMvDJh / guard PDA 67irc56qsSqjw1bN5kGaR6VKNWA4SxsG8Vrpx3dCP4Zt
- [21. an exit request can be cancelled] devnet: 86401 초 대기를 생략하고 다음 단계로 갔다
- [reclaim 1. close the review records of finished proposals (rent back to the payer)] reclaim: 7 records closed, rent 5443550 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim: config + book rent 0 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim total: payer 15302116032 → 15304824007 lamports (+2707975 lamports, fees included)

## 13. install is refused unless the guard is really required

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig: customer also has Execute (could run proposals alone) | 15688 |  | [tx](https://explorer.solana.com/tx/8dGfpifkK9imLK7ffWaDzZu3H5QyK5uHzrSCEJHonvJNmt61RFYKK4dzp9zSiK5sXCbdYQAkHzMywTW6gEe6iph?cluster=devnet) |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 23521 | {"InstructionError":[0,{"Custom":6000}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/YBdXcRu8jb6VPMTrvy4gGorGQ2YZYMzgXPzvB5eQW5a2YcKxfUtNkAExyqfkG7uJEGwKtQRxxFQynDjx9XiavRj?cluster=devnet) |
| ✅ | Squads multisig: threshold 1 (customer alone reaches it) | 16996 |  | [tx](https://explorer.solana.com/tx/4hT6qj2RTKDwdy422Ugkdw1iHoJCw6SFjoSAjgzbQxYXAbNXjm2KGjMEFY6aFj7Wru3r4a24eomvQEALGs2fsmTZ?cluster=devnet) |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 23593 | {"InstructionError":[0,{"Custom":6000}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/LCZ9i3LboBTDsqZkWSy5yHVdpCATx1hZK1H1yp6b6oUeJcBDkH1e6ec2yi4UY1m4jBLn5A25KPtqNEtP8DMpVUh?cluster=devnet) |

## 14. hidden instruction bundled with a normal payment

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  | [tx](https://explorer.solana.com/tx/4wRpbxdnSQDS9s5tgmtoPwuKrVqgnnez6LuQEpiVKxtmTx5C6UJRdg3kDp2sD67YTX54L6GhGVs8ghiBgiAxW8Cu?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 30577 |  | [tx](https://explorer.solana.com/tx/5M4Fy31x7bE2XtkUy3eK5bXCjmJywejNZxDBTQqMQMedZjWHtUEkpyXwM2dVEAMpVkGsjCtjUTUv3VJo9WU9vuuA?cluster=devnet) |
| ✅ | #1 pay 0.01 SOL + stake Authorize in one proposal: create + customer approves | 54598 |  | [tx](https://explorer.solana.com/tx/2rarihzs4Meo5vgxv1mm7YWWAVuaa3EMW4STVmzEDa1PwbEZsFUrWRPovZFUq1ztePNpQ4r7XQx47nfuEAyVSiHw?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 40263 |  | [tx](https://explorer.solana.com/tx/5eej7v49Strva87pxF5jxb7FvNPPwaiXZ2wJ2pQWfX7SQR56DHS1jRVtmUVAEdR5Yon5CcjjyFVv6a3sMQ4vcN3r?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Rejected(1797134450) (expected Rejected) |  |
| ✅ | #1 execute the rejected proposal (expects NotApproved) | 19745 | {"InstructionError":[0,{"Custom":6007}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/5nwXW3tWyVxcoWijNnF2hJQBkVBWcu16R3NMUgpHyB46QapEsXBFQ9cyLYrXqrJq1TAxUxLHfpf56fWHyoBhR1cR?cluster=devnet) |

## 15. fail-closed: calls the guard cannot interpret are rejected

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #2 unknown program (Memo) signed by the vault: create + customer approves | 42247 |  | [tx](https://explorer.solana.com/tx/4Hy8qfotF5fgo1Cp6SE9iJVodwgb9ZvbTAcrk8kLg6RBwChmjtjexvZEpN2wzcnTgCgzuXuVyh4PzGnRoh575TJ5?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 39391 |  | [tx](https://explorer.solana.com/tx/4d6UyRFGwvEjhkiZmDArTJjLA63b35w4KB8JjcTwBeGFuP8Xe2dZuverJLA1W8QB3qHJD31wyuS2neh6VCcANVtB?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1797134454) (expected Rejected) |  |
| ✅ | #3 vault calls the KOVA guard itself: create + customer approves | 45397 |  | [tx](https://explorer.solana.com/tx/418L7yjmqRzUrGW4TS1SgXYw8BVKyjxnNF85ETNV1gBcHpVmCvSDNacp76fhMECojgAhwwttXrgXNJV3pCtxrUv5?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 39476 |  | [tx](https://explorer.solana.com/tx/4YiwfcobtAusQuK9DBsjjoaefKGsWCnVoAzbudX5wKMkQ5ninnwYMGGmKESvW9vkD1icWsmpPYC5vvxa8JixURfB?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1797134457) (expected Rejected) |  |
| ✅ | #4 vault calls Squads (votes on a proposal): create + customer approves | 51425 |  | [tx](https://explorer.solana.com/tx/37XutW1qwHiB12djoZVza3btp4CX3vEQm5YKWn2jRsSd5cqpFu5WGDNrE87eHaKZXKUVfpHukkXtf8oYRiFUKS11?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 39481 |  | [tx](https://explorer.solana.com/tx/36J6zxb6SZunqSrtLodjwKYDTA1xDa9cZTaRToh92SpvmjNjxZChujFm3nawcneZihunsGf5E77zVWTApeAn7F9Z?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1797134463) (expected Rejected) |  |

## 16. config: guard removal outside the exit path, spending limit (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 remove guard + threshold 1 (normal path): config tx + customer approves | 43220 |  | [tx](https://explorer.solana.com/tx/2dnEBrEizMVc7MHHJq8r6Ma1FrMGHgMpkzJNxEwQK3Vc4RitZ5CUuyxqcuLD2xb5xYry2tbs3y1DfhnrURHzum3o?cluster=devnet) |
| ✅ | #5 review on a guard-removal proposal (expects UseExitPath) | 18938 | {"InstructionError":[0,{"Custom":6013}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177d | [tx](https://explorer.solana.com/tx/534prK6HxZmSn8tiDKQZsoLeAoTUvNvfZpgNXJobAT8igeX39Zh3dk8iGmhbTrJQQeVK3qJEYawYamGp2ntqCNbF?cluster=devnet) |
| ✅ | #5 still Active, nothing executable |  | Active(1797134465) |  |
| ✅ | #6 add a 1 SOL spending limit (bypasses votes): config tx + customer approves | 41789 |  | [tx](https://explorer.solana.com/tx/efM9SwDeqUNYji74ECxkS5uw7bqtJGFGUnYXyR9481NhYuvmMbqon8zrq26Vf4iVrekmamoqtCE8vdeZENa2FVa?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 40719 |  | [tx](https://explorer.solana.com/tx/5zxM27TZLVSoe4tYbHQ2VNxpSwAToZB6MANDGKrVJ3grxnRqENCz6mq4sXaFLmu7cpZLSPFyXsEcGPaD9doK9Xta?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Rejected(1797134469) (expected Rejected) |  |

## 17. execute without a guard review

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.01 SOL to A: create + customer approves | 46606 |  | [tx](https://explorer.solana.com/tx/4wBVxPf2sBazLiVD1ePWHjC3AsPrmwnrjASC4MkVA9RH43g3jy1xx5syHemM7CKtEavV1jaM212CzpQ31wFx6SY3?cluster=devnet) |
| ✅ | #7 execute before review (no review record) | 9760 | {"InstructionError":[0,{"Custom":3012}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0xbc4 | [tx](https://explorer.solana.com/tx/mhiG4E4JxrNYbRm3pgTUCz8r8CvwtwYQWv9m9erapTd6FZUzsBxtw8Wmik5XVmCG5eWSrmCGCXWf6gKVAj35UqN?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 44330 |  | [tx](https://explorer.solana.com/tx/58q1es8EGTc5biLSFczZ4bnS3LLnXkTvmUzGETvWSBGdLQw3hqqAJdyEChENaYm1itiYJ7ofWRf9DEsk9Cj3bR6V?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1797134473) (expected Approved) |  |
| ✅ | #7 execute after review | 80351 |  | [tx](https://explorer.solana.com/tx/5zV6cuCfJjTVHGuAmxREXGSLkh1qGdtFpF9Tu28RUPEY7tZ1CPicBZA47dpv5aforY7EwxudkxH7ZKUhmuURDNSd?cluster=devnet) |

## 18. proof misuse: other proposal, expired, too long-lived (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #8 pay 0.25 SOL to A (proposal X): create + customer approves | 45106 |  | [tx](https://explorer.solana.com/tx/2scsVqHPUN7F2ma3tWctqXJx31MREzsBBh9etgQ9AdJygWg1JJR4DV9a1vE1SkXW6oNASe5dEcGvP1EphA8KVWDT?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 42830 |  | [tx](https://explorer.solana.com/tx/4mvPF1Qaqpf1LVWdyvQ9aCwmFhszW4pras7kKCJ4tHwNbF5AWuBrPAdXm7vhZ2XW3cvEQ1t3Hm8qWJCRSN6sognj?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1797134481) (expected Approved) |  |
| ✅ | #9 pay 0.25 SOL to A (proposal Y): create + customer approves | 49606 |  | [tx](https://explorer.solana.com/tx/67232rfNZPU6VC5W1GjX4DencNrLvpQjdqXbfLs6hK3eKYbZLAkb3Yds4Xguw9WcMd46mUm9q6M86VrWTm5XKjDx?cluster=devnet) |
| ✅ | #9 guard review (anyone can call) | 42830 |  | [tx](https://explorer.solana.com/tx/2CTCk7caPCAMLMQDdZTw1dVNMt7CKFeboc11maaDKWFV7NZcvBYcDTed3CEDWCKwhLSBndfxVnjV22fNGzdZ2wqg?cluster=devnet) |
| ✅ | #9 proposal status after review |  | Approved(1797134484) (expected Approved) |  |
| ✅ | #9 execute with the proof issued for #8 | 48506 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/25MAsn2xuzqC1hZ2AVA6y2pVLC4Xw81PLRBAtd4oFMcjBZwKvT2csv1f12Uq1r2XuGxiRU4EWnT79gAeUQgabMvp?cluster=devnet) |
| ✅ | #9 execute with an expired proof | 44775 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/CB2yvHmpftBxLDxsU7AcK6Bed8boP8bYxGykDzKe2mcEmsuw1wzF7PB8KNCWgeVEfTGkpn5hHZnoRUxSQCDY317?cluster=devnet) |
| ✅ | #9 execute with a proof valid for 1 h (max 10 min) | 44788 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/4VomveT8ojEAnYDim953rzmtdUHKg5z1UhG815j2EU9ezCPzHKFZ6dgaxuhXzjfAbvXLPBiSq8kBp4EE4tXZ5ePz?cluster=devnet) |
| ✅ | #9 execute with its own fresh proof | 70990 |  | [tx](https://explorer.solana.com/tx/5TCAGBrjKznPimxixb6iih9Fa1J4Tj82D6Dmn4PDZsw2ri6KPaPSyjHJ4QYk62N8Mw7pqSQJSmZdWgBHSJacAUwB?cluster=devnet) |

## 19. policy authority: only the customer, never below floors, tightening is instant

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | attacker key calls set_policy (expects has_one violation) | 8086 | {"InstructionError":[0,{"Custom":2001}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x7d1 | [tx](https://explorer.solana.com/tx/4iL6HKjnAWJjZXb88oZ9A31RbheU8weDtQhyrkTXPub46Wty3C8nn6FK3H1ZQni4uTWUWHfRaSmFD1w4mfGeftMv?cluster=devnet) |
| ✅ | attacker key calls request_exit (not a customer member; expects NotCustomer) | 11327 | {"InstructionError":[0,{"Custom":6014}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177e | [tx](https://explorer.solana.com/tx/MKJ1JTp2zDmkYKD4mYMohzDvt9ZcgM3gK3mqAAKHbytETAoVQfedetovH174dyjjAtsokDD9czRz8W2ZrB2cAbD?cluster=devnet) |
| ✅ | customer sets delay 59 s (below the 60 s floor) | 8654 | {"InstructionError":[0,{"Custom":6001}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1771 | [tx](https://explorer.solana.com/tx/3Cos8mvSK9C2cseZENyUqTEYyH5EtVs7GoqBuTTRnmueuLLPKVpzWjKgcmcwD39y7m6XBwgNHkS2ejuFAxXVPuCD?cluster=devnet) |
| ✅ | customer tightens the cap to 0.05 SOL / h (applies at once) | 14693 |  | [tx](https://explorer.solana.com/tx/4YTqikh4c2p3o4c8tYmH2TnLxtMrAMNeXVycgPcvFXeZSf1MnWxxeAxFnmEXiRLygnDp5bVNgpyKy7cvgHjEZExq?cluster=devnet) |
| ✅ | #10 pay 0.06 SOL to A: create + customer approves | 46618 |  | [tx](https://explorer.solana.com/tx/3xAAhirQVNHf59WL8iScKGei5qJMwRWYthhjuP5fRQQZtP8qfR34s7TDyvSKVEH9agcipnxoePM9FheMcksD48BM?cluster=devnet) |
| ✅ | #10 guard review (anyone can call) | 41330 |  | [tx](https://explorer.solana.com/tx/2R7NQW2SciULPjyD9fnq9FVc3UA2LLpnJSUwmYykQApdXdpNby2nf3YcMv8M1XcYXvAxu8G9ZtVrLeFCarGtTy4Z?cluster=devnet) |
| ✅ | #10 proposal status after review |  | Approved(1797134503) (expected Approved) |  |
| ✅ | #10 execute right after tightening | 45458 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/2a6TMALJCLG2w6c64C8V5UGerqUzjy5NtTDUnv4V7e833BANi6YDsxUUmkQtJuHChbS2xqZhZeKG7bB1p4jz94F?cluster=devnet) |

## 20. Observe mode records instead of blocking (after the loosening delay)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer switches M-CAP to Observe (loosening, waits) | 15264 |  | [tx](https://explorer.solana.com/tx/4x2zMfZ8codrrYz9ka7tj79DdxNe1VtnKNwYA1MFi6e4iJtYhiNXCXt3X2HzVwxm2WQ1bngQS1vtaKCieNrN9vH5?cluster=devnet) |
| ✅ | #10 execute before the change applies | 47346 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/589XpkCjKTvEMehV9zttX3MftePj1jfTMTGScnn1ARrdT15bpgeNxra84NwZB1nK3eHrBRgLqvexMPNKeXf5neu8?cluster=devnet) |
| ✅ | pending loosening eta is at least the exit delay (86400 s) after the request |  | eta 1797220906 = request + 86398 s, expires 1797307306 |  |
| ✅ | apply_policy before the eta (expects HoldNotElapsed) | 8124 | {"InstructionError":[0,{"Custom":6009}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/jkdpdVPi7qEoqQ75GGU5ZzrKkEdj6wEQkv4jTvWaDEkySmCwEtu1ejG83ct9J2bkQDRULQjzbiAhuVvg1NqLapi?cluster=devnet) |
| ✅ | #10 execute again, change not applied yet (cap still blocks) | 47346 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/4CYpxT6ZmepWtnPYfSF8DciRTZvKkp4prkZz8YmabmwbzPE5R1HQoUioeeY91YTJ9AhHiMbphwmyfTs9gcSpgZMX?cluster=devnet) |
| ✅ | nothing paid while the loosening waits |  | 0.000 SOL |  |

## 21. an exit request can be cancelled

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 exit: guard out, customer back 1-of-1: config tx + customer approves | 41166 |  | [tx](https://explorer.solana.com/tx/2cr6CpfqrS7GLuX19Qj7u81dqEDoxqjUuyF64McmY3PtRViU9m1GCWAEVsfb8E2PkcGRm7gXz7BE2Kyz398T2yJb?cluster=devnet) |
| ✅ | customer request_exit | 18769 |  | [tx](https://explorer.solana.com/tx/5LVVjLSJteg94jkJxzJgokdrVjXJeqmp3ejzaEZDC83EBn7kT8tSuJPjhyXni1CCkxDcTCf2nN8wJByF9VEniYFa?cluster=devnet) |
| ✅ | second request_exit (expects ExitAlreadyRequested) | 12039 | {"InstructionError":[0,{"Custom":6010}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177a | [tx](https://explorer.solana.com/tx/RWFDjm1LetQ9ty7CQvX4Aov5MDgjzD9UaLoKiMo9KBCQ2T2iDCkBpurgwSEtsUT8pnGkXdEurzTJ6Q2gugAvbt2?cluster=devnet) |
| ✅ | customer cancel_exit | 18412 |  | [tx](https://explorer.solana.com/tx/difqvWEDLih8JAitYyvHixPk8Xr6bF1GHuBEAqvkAG3UZoZeKKLUDvxwVitLpKU1BxLr5oWwYmGnz5Sb6MhtQxe?cluster=devnet) |
| ✅ | #11 exit after cancel (expects ExitNotReady) | 12498 | {"InstructionError":[0,{"Custom":6011}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/jr6x3N5xe3tBzRdFtcyaQyChi7MSqCMGZcLX88vbQniqZjuChPdDSn6p1xAgc62qbc6G1EVF8ukgWL8Fb1PV84T?cluster=devnet) |

## reclaim. the customers take the vault SOL back to the payer (normal paths only)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #12 7GYxAT… return 0.049 SOL to the payer: create + customer approves | 49618 |  | [tx](https://explorer.solana.com/tx/569kBtiH4gPXxGvydaC9pHM2cWEceNet9WRbWVU6jCgGwcWTrVjYcT2uTgTup3Cax77LGh1dhxBKdN6ppwn1PXnD?cluster=devnet) |
| ✅ | (observed) #12 guard review | 43218 | landed  | [tx](https://explorer.solana.com/tx/64AJfsqyhN3YcdimFCtHCTdorSUvy9ff7xLSUSRf79kXdmj4cFKqCqGCpguNNWPsv3WhfySutyM7C1QXvmoamK2S?cluster=devnet) |
| ✅ | (observed) #12 guard execute | 46971 | landed kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/2NvRG7WWEEJSbAAoHpJ8Z6Y6Ay4m9MLM6gaMptwhVjP1QhLLxudQ4SaYjgY5vZ1kcM97FYbi6i6QrhA79iY37zUq?cluster=devnet) |

## reclaim 1. close the review records of finished proposals (rent back to the payer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) 6vf7GU… #1 (Rejected(1797134450)) close_record | 20641 | landed  | [tx](https://explorer.solana.com/tx/2UnSTDJ2g1MjELZzo9xf524tBkZnAp3NS5aC58bK19eoDuiuLNoNi4dSwW55QHBvRudQeqGWB5DkyNEVppNYs1NX?cluster=devnet) |
| ✅ | (observed) 6vf7GU… #2 (Rejected(1797134454)) close_record | 13141 | landed  | [tx](https://explorer.solana.com/tx/4MCoJrxNdyE1dMiNMJ72R6qSdRt5i8BqJXU1mRKZLRTC1TqGXD1fkq5xMRKPaFWC7gDzWgFcFWEGaCkzH34mcvqT?cluster=devnet) |
| ✅ | (observed) 6vf7GU… #3 (Rejected(1797134457)) close_record | 14641 | landed  | [tx](https://explorer.solana.com/tx/45Dt2dGkTgkxkucKRZdfZbwXTvzcGgFtiiPVWQX6pw6Z3BBgEjptzj46cM6V6SViGJjRDx7vAZbkEAtVe7AyVpgV?cluster=devnet) |
| ✅ | (observed) 6vf7GU… #4 (Rejected(1797134463)) close_record | 20641 | landed  | [tx](https://explorer.solana.com/tx/Evph945paNMeEtxhwksK1zpGM3hXCv2R3KWy59KCwSLNtkrnxGMXv1ZgGe8vrKsu82pvT1bCYMsAvqexKDuwuM6?cluster=devnet) |
| ✅ | (observed) 6vf7GU… #6 (Rejected(1797134469)) close_record | 13141 | landed  | [tx](https://explorer.solana.com/tx/4eBRW4sWsUEG3LKVCnq3T9FQwWzJu1DZnxnMDQxDpAwzCFzq5EAztoH9qJcia99bt5D9Kcui6y9mUMfXfKFrvh98?cluster=devnet) |
| ✅ | (observed) 6vf7GU… #7 (Executed(1797134475)) close_record | 13100 | landed  | [tx](https://explorer.solana.com/tx/6WiPAkrDNZ2s5fD9zg5Kif7AT21mLNR7dkEJSkK5ngUvM7X68f4iFxbJHC32wEK5E3ZjvZoqPb7YULB3Z8wp33w?cluster=devnet) |
| ✅ | (observed) 6vf7GU… #9 (Executed(1797134494)) close_record | 14600 | landed  | [tx](https://explorer.solana.com/tx/3NcwC267HXFcDXn5gtYwvUh2q62xg6PeG9urmNqrfXBpJrx6xuU645UEp4qtgUsJHSLgzp3ZF5tN1p6YNt744o9N?cluster=devnet) |
