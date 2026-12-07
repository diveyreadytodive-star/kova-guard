# KOVA live scenes — devnet extra cases — 개발 모드(대기 단축)

chain: devnet · steps 58 · pass 57 · fail 1

> 빌드: 세대 C(12-03 결함 수정 뒤, 탈출 권한 분리까지), 개발 모드(대기 단축) 빌드 sha256 앞 16자 `3346d65c5ec78534`, 74kJ…에 12-03 배포. 세대 구분은 `docs/explainer.md` 7.1.

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [14. hidden instruction bundled with a normal payment] multisig DL3YZCwL9VUCKHTLWLQxzyhAaKGpBcBoEViAri9FZ5QY / vault ALtLjfPKSyCbEg241yPCuGWPQamFWpjYTxCKsDW8pWzM / guard PDA CzXEyZtFZRS6WGMjDMuX3tGTL92HsShmNy4Vz5BUstia

## 13. install is refused unless the guard is really required

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig: customer also has Execute (could run proposals alone) | 15688 |  | [tx](https://explorer.solana.com/tx/MVs7ViQTx84YutX1Y2oPYXSSiw5Xcu4AMWsDYDNTpAGPwLJzCa62HhyUvG5qdbbaGkpy4e8EBpAmWLbAWycnJxp?cluster=devnet) |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 20577 | {"InstructionError":[0,{"Custom":6000}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/4EiqhASgJMt5LfcDPNkUaVAAohi71RWYYPKjoUdEf5KAY5QVLnyBAdQbpQjbMdfVC1iPkNidB3vL1QA6PNvywt7o?cluster=devnet) |
| ✅ | Squads multisig: threshold 1 (customer alone reaches it) | 15496 |  | [tx](https://explorer.solana.com/tx/3dVi7BdjcwV61BFHNqQYG9zU9mVzn2mwn35YroWC8ZX67gDWvxrcozk91FdP5T92rquccXBSSzhesVp5wocyxgTx?cluster=devnet) |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 16149 | {"InstructionError":[0,{"Custom":6000}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/4Het77HvBzPxMTkntcmxiWEQAd5A8W86vvrTHw3xAKAh4GkgLwtfVUiDsBa9qD7yAiT5K9zwvtGMVrRhL1JqWJuu?cluster=devnet) |

## 14. hidden instruction bundled with a normal payment

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  | [tx](https://explorer.solana.com/tx/41H7RXnNW6p84fntN7oDzqnJNk6VstzQH3JRfzcJ3Jj7hw1DWPm1PNMhgYq8SNp3aA6UeadHQzaKb1HRhcPVuFCs?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20709 |  | [tx](https://explorer.solana.com/tx/2conwyDwGTFxaE95zaevhLvASwHJ4CqjE5rkd2CcRLgwVicJY2RU24SswjdPBFF5298BvHfwCfEmrfZJnA3WkWGB?cluster=devnet) |
| ✅ | #1 pay 0.01 SOL + stake Authorize in one proposal: create + customer approves | 51598 |  | [tx](https://explorer.solana.com/tx/3sAVzpUMb2LbLFr3xNvp23guqTUGWo2rQw8GEuGvyFdJPZ98bYXjB7GfSbPwcReuc1uyqzWGjGyUVrgbZpunZ2NH?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 38927 |  | [tx](https://explorer.solana.com/tx/4rHtLAHGf39GA4fqwjKpiyGGeRMEoU2K9881n1BdEjzfmEdGjCYzkZEybrqrrMoooRQ9xt9bWYYKDKVuDt6JQLbg?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Rejected(1796283879) (expected Rejected) |  |
| ✅ | #1 execute the rejected proposal (expects NotApproved) | 16131 | {"InstructionError":[0,{"Custom":6007}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/og1C85xpR2ZDGWqgAUk9MzW455SrAeRFmZyGwrqN3r1cSPH6JPehny7JeHjHBtT8jqWrdrMiWDkw3j7MX3CFDWd?cluster=devnet) |

## 15. fail-closed: calls the guard cannot interpret are rejected

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #2 unknown program (Memo) signed by the vault: create + customer approves | 48247 |  | [tx](https://explorer.solana.com/tx/4GsZn43ALKEB6f5ckSN2j2bnVvfyZRb1SfAZ6vec6XWMhfmGPSPwUUniLbNT4T9YPMSzcKT35yGphNZjcZuJsBHb?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 39550 |  | [tx](https://explorer.solana.com/tx/2edusR4A4xr6RgtHVrk9xEWYKYPep2C6kP9kMmNijiJGcs5bCDQJTE8MKJeq6hmJ94SM8bE5C41B8B839DoEP5eM?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1796283884) (expected Rejected) |  |
| ✅ | #3 vault calls the KOVA guard itself: create + customer approves | 48397 |  | [tx](https://explorer.solana.com/tx/4i8w874J9yki7G93hheHrgEkpnHrQWf88q99tJpHLmj1s5XgvskPyitQNjQFyCajXDAtYT3Lp42UQGhXJWPrMdwG?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 38142 |  | [tx](https://explorer.solana.com/tx/3roJszAcL1wi3BBvf2yR4GrzvMQtodv7co9CS7G4d6EWadk3qYuKuTX7HTj2bn8HcgmFF7Qt87zcmTUER7q2xw28?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1796283888) (expected Rejected) |  |
| ✅ | #4 vault calls Squads (votes on a proposal): create + customer approves | 46925 |  | [tx](https://explorer.solana.com/tx/vdbdxwu24Z1cro8pLQt7BhNccqkLSCDLtNTR4MnxoMTLKSsk8kXv7D3RxazhwozR2kXVT4214Ffpi6qEyYqUhnR?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 39646 |  | [tx](https://explorer.solana.com/tx/56j7TH7AbD8iLF7pkbKWh2JcmxBJBq5AFmqkCa4wdCf5sUvawDwXTozrrGj7F2n3FAHTF4J3kcqSexXcJHw1tHVr?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1796283891) (expected Rejected) |  |

## 16. config: guard removal outside the exit path, spending limit (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 remove guard + threshold 1 (normal path): config tx + customer approves | 37220 |  | [tx](https://explorer.solana.com/tx/3bXW3FifLoNukuoESSHa1THe8asswC3fWHyV4gFWuTrKRe6NRawhectSnHzDRPEBPfXqyMssg1XgRkynyS9sAxaJ?cluster=devnet) |
| ✅ | #5 review on a guard-removal proposal (expects UseExitPath) | 19566 | {"InstructionError":[0,{"Custom":6013}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177d | [tx](https://explorer.solana.com/tx/5BDwMKzyKvF7sCe1knEwYwchAgnMmeK7VFvfpAUBhAvojPv94qFvSAJuy3EG3L8qYtYLhkEpKpYkCrN4mmQrJbYT?cluster=devnet) |
| ✅ | #5 still Active, nothing executable |  | Active(1796283893) |  |
| ✅ | #6 add a 1 SOL spending limit (bypasses votes): config tx + customer approves | 40289 |  | [tx](https://explorer.solana.com/tx/2NSmVgMScxfzpmb3ZRi8us9L6FfzYNLTbHJKGuwTLQfiAze7yd2iVJw7d2VR3UgejC7LmxoehMnYCpoF7Gkqe1Cd?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 39390 |  | [tx](https://explorer.solana.com/tx/2b4ztZPNioKYjX65gKiDC2eFFZs9HJ3v1HuXTFxnTm4yhRzdokcP7w3AQ7U6q2pAMBvaydgF5WD53W8PFntZ13xj?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Rejected(1796283898) (expected Rejected) |  |

## 17. execute without a guard review

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.01 SOL to A: create + customer approves | 60106 |  | [tx](https://explorer.solana.com/tx/37eDefFzHgHVkY1QJwkXhXVBnV7ETuAFnuFK3FAQChJtZByB4vM7eDLXM4AL1YJdz67UpPRYnHtkMZDtVv2pkC58?cluster=devnet) |
| ✅ | #7 execute before review (no review record) | 8370 | {"InstructionError":[0,{"Custom":3012}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0xbc4 | [tx](https://explorer.solana.com/tx/5MKebF93ozswexfJ9NX3YaU4fSxqitf5Cfhfvm7meSGNzAYrJnyV8cxD7h8ojfrQKXunev9T1adKQrPJM2pJmJca?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 42986 |  | [tx](https://explorer.solana.com/tx/2WnEfjnW6eY8L2JwqqizAv49H9EGoWUYJ9upwScdsTGd5kNsc8Dt4Wv6RXDTss3SkcoH4x6Wvaa6eNrxN8ys5aiK?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1796283902) (expected Approved) |  |
| ✅ | #7 execute after review | 73879 |  | [tx](https://explorer.solana.com/tx/4SsXuP8Vr38HNkTCnguJpux3YDFneaix41wy7suE5Khzn8tourSK8GczVwYEFKE9xYKB2bT1hSfqsCwgb2xfEKa?cluster=devnet) |

## 18. proof misuse: other proposal, expired, too long-lived (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #8 pay 0.25 SOL to A (proposal X): create + customer approves | 46606 |  | [tx](https://explorer.solana.com/tx/5E7ue11FTj7jWy1xJHyRa1LjkHQ56pg8Z4Ai6DpeRFqLH4NKayzo1k1TFMzkaK8dg67qDrYDLaHgxXvBQcepiBub?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 39986 |  | [tx](https://explorer.solana.com/tx/2aqG2ocyjwiVttJ5Qan2Cz868Ha5Pz5Ytt7UuMn3cS6WKbZhpKAWZGj79Exj9qVJiRpyasTmCFBjU2HScxA4BuAL?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1796283907) (expected Approved) |  |
| ✅ | #9 pay 0.25 SOL to A (proposal Y): create + customer approves | 54106 |  | [tx](https://explorer.solana.com/tx/2V9gcZudWnKc5Y7cb8aXmzgqHZJF2gg6wVfJhwiG82mqPZfWyFCtDW6r4cqcDwBUosahYNPK4zza1MUQs9bvzytd?cluster=devnet) |
| ✅ | #9 guard review (anyone can call) | 41486 |  | [tx](https://explorer.solana.com/tx/587MSPaWV1jS3AeKBvBzKb5Uw6wpsi3iHEU6jp3aDnos9is9kgQSa2xjqieCmjzyK7haX3cayNfnKWHU9v9RXqfx?cluster=devnet) |
| ✅ | #9 proposal status after review |  | Approved(1796283911) (expected Approved) |  |
| ✅ | #9 execute with the proof issued for #8 | 42763 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/4L1D7aSnisVmQMzqhodUqt5MTGQhnVCrLmUfRm5nNgJysNAotNxPKQSaLUkEj7QedwCh9MK9p6RDHHqdpz5aScpw?cluster=devnet) |
| ✅ | #9 execute with an expired proof | 39292 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/5PRKtAL957JXGB8uSLHz2hfw8wYk2SuwUH9zW7mGqaNtStMx9v58KouYfhy4pNdFGkeLcQeDzguwDUeKP466yJ47?cluster=devnet) |
| ✅ | #9 execute with a proof valid for 1 h (max 10 min) | 39303 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/WL8Rxbqyy2epJx7nmCBoPXsBSEZwFbDaoSZJvmuw2G5Tyb58uR5CxmStgQ5FywcJHebEGLpt1c78Akyo1ug1GTX?cluster=devnet) |
| ❌ | #9 execute with its own fresh proof | 41616 | kova: execute blocked, reason 12 | [tx](https://explorer.solana.com/tx/2Ueb6VracDt5keQbWa4ctzw2xakGqyq5BmVYtRXiVTjbFHcsxznwDAMTi9jew9vRBaFhdJSFvKW8G57XbxCQY5ep?cluster=devnet) |

> 메모(12-03, 본부 지시로 실패 그대로 기록): 증명은 통과했고(사유 10이 아님), 새 주소 상한(사유 12)에서 막혔다. M7a 수정(첫 지급 뒤 1시간이 지나야 아는 주소)과, 증명 기준(0.2 SOL)이 새 주소 상한(0.15 SOL)보다 큰 장면 정책이 맞물린 결과다. 12-02 빌드 B에서는 통과했다. 코드와 정책은 고치지 않았다.

## 19. policy authority: only the customer, never below floors, tightening is instant

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | attacker key calls set_policy (expects has_one violation) | 6979 | {"InstructionError":[0,{"Custom":2001}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 | [tx](https://explorer.solana.com/tx/64A6JWVcfiMVw2crBSjPnKNr7gdLEUjBTfV24KGh36ER3s64oiDTF4RCLcsPkpxirFdTA2NKqng9YP3TDo8gUFeg?cluster=devnet) |
| ✅ | attacker key calls request_exit (not a customer member; expects NotCustomer) | 10564 | {"InstructionError":[0,{"Custom":6014}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e | [tx](https://explorer.solana.com/tx/3JByb4HAVfDwPKJpAWddUTiQS2jdDEDuo8PeHBCTjrxBFD7u2orQv8Exp7UZ1LmqQKbUsaEcZH6ovZ13RxqggRsE?cluster=devnet) |
| ✅ | customer sets delay 9 s (below the 10 s floor) | 7314 | {"InstructionError":[0,{"Custom":6001}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1771 | [tx](https://explorer.solana.com/tx/4wjDjJwjSYzeZBKJ2JbZMpX7xDyYWVDJsSAqrW4qAqb7QNpTJcAdBZpC5qaY9BRUoUTFp6K8Dia3UNAyKWEa8e6c?cluster=devnet) |
| ✅ | customer tightens the cap to 0.05 SOL / h (applies at once) | 12335 |  | [tx](https://explorer.solana.com/tx/3KbnHV3LdifkUQQpb3dEJtozphBVksip1iidUmpEr6tq6MTXK5qo1A4RQbdFmk7WnodumevB6vEBbvkYSDJH6Vp?cluster=devnet) |
| ✅ | #10 pay 0.06 SOL to A: create + customer approves | 48118 |  | [tx](https://explorer.solana.com/tx/3ap3Hd7FsbBFCZ48LFmLGCXMZrcA4P6woG1t3Joq7VmrTevUxwLpHDQor7LmS6KPnosXVn741K6v4wfwiQPysk3v?cluster=devnet) |
| ✅ | #10 guard review (anyone can call) | 41486 |  | [tx](https://explorer.solana.com/tx/3miCoY7fKDrFuqR3G2dtRquPaBQ2yts5eNJBBJqNQbddAAdkjocECXtmYwPeWfjgNyAys5CkRho9GLfD2LVTeVc3?cluster=devnet) |
| ✅ | #10 proposal status after review |  | Approved(1796283928) (expected Approved) |  |
| ✅ | #10 execute right after tightening | 39497 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/54q76Zwizshge2bTBygi2YJdfAzVPduKYAjdQqNSaDoB6DQfzVkJKhNHoXmpjLnro18wo7KHJPFKEL87YAdm1QbY?cluster=devnet) |

## 20. Observe mode records instead of blocking (after the loosening delay)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer switches M-CAP to Observe (loosening, waits) | 12918 |  | [tx](https://explorer.solana.com/tx/4Yoqht9Vqvwmq3TckVCi2u6C3Lx7WSrzDCBhbKD2Q8DEBJeLhvPjyoDuuKtNkjrnsqs8vMrA7fkfx97TvzmqMG3K?cluster=devnet) |
| ✅ | #10 execute before the change applies | 40402 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/4GP8guEeK8cmgPZnPa8anAoTSE46pFB8PTAN6m256dRUVQdZaNVcWajUmZYCWBhB8zg8AnMHL7h5hcETLcvi8z13?cluster=devnet) |
| ✅ | apply_policy (anyone) | 11762 |  | [tx](https://explorer.solana.com/tx/gxNGD2xN2NSTFx3WbgjtAxMbSTW56A6aehF9FBsVsSm7rut5stWvbghCzifhVcNKoDTPZKPPAnAs1fSd5aesSk3?cluster=devnet) |
| ✅ | #10 execute in Observe mode (over cap, recorded) | 62674 |  | [tx](https://explorer.solana.com/tx/4FSYF1VYrDDv8kryEhQoTeoRxJuafX6RgmQXNrtGD6RSQ1V2y7TTc3j1QhpNxgtp2jazRpB14o2vZT6Ts6RzzCDA?cluster=devnet) |
| ✅ | payment went through; the over-cap reason is recorded in the event |  | 0.060 SOL |  |

## 21. an exit request can be cancelled

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 exit: guard out, customer back 1-of-1: config tx + customer approves | 42666 |  | [tx](https://explorer.solana.com/tx/5a4Ye7KJJXi2Pj5m4CifJ2JrNcTCX9fjikrACg4CXTKhCnjeztaGZv2S4byAKRfQWjGKPwmVTdzyxyYdj3ae2dBb?cluster=devnet) |
| ✅ | customer request_exit | 15730 |  | [tx](https://explorer.solana.com/tx/2RcRE8NEBB6UAn5Jdus6eSdVgmowaqMpyAVq7WZJuUkFYuDMt2mBdtz27t3TSz8QoHE6djwcXErBLGv3AjPvhaPW?cluster=devnet) |
| ✅ | second request_exit (expects ExitAlreadyRequested) | 10703 | {"InstructionError":[0,{"Custom":6010}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177a | [tx](https://explorer.solana.com/tx/56nNtPekNopchMWXuzw2sVqxMKsaaWb5e7pZ3RErMgWCMLnSE1v1hPiYV9V5Luaq8LoazG4zthQqQQoxaNV6sFp6?cluster=devnet) |
| ✅ | customer cancel_exit | 15410 |  | [tx](https://explorer.solana.com/tx/33hdYJ257xciCTukxX9idQB8Cmv2j1FmaokWnmqDbrjsTJY3eHUkUBJ65sz649bNnSLzn85tsoPaqzWkME7dex6c?cluster=devnet) |
| ✅ | #11 exit after cancel (expects ExitNotReady) | 11159 | {"InstructionError":[0,{"Custom":6011}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/5qF9z828zfHJZ54Zi8CjBEsNbPKStZQnnQmCbYvnAL2f1faqEFLm1geNVqQgCzZFMKSkMPxTMoUy9NA2FzuNNoYm?cluster=devnet) |
