# KOVA live scenes — devnet extra cases — 개발 모드(대기 단축)

chain: devnet · steps 58 · pass 58 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [14. hidden instruction bundled with a normal payment] multisig C36pMTHuqX7YZLohfJwu1L8opMstiwqhNgdMysovQafP / vault 34RTDrQZbprWwL5br2kLtBGt6e8TBBLH6UawUFDbShUQ / guard PDA GjfZymUJ2oi2bHwz7NYAeBLQpNMUcxeYEbsZGqeY1WJ5

## 13. install is refused unless the guard is really required

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig: customer also has Execute (could run proposals alone) | 15496 |  | [tx](https://explorer.solana.com/tx/YwjSknXAKR8mYuWE6dDH5CaARQ79hKUP76EbZFtohhmp2TkpV8cXMFU46ExUfmjuJFtxwpKoQ8kYgMaRWdHFU2Q?cluster=devnet) |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 19074 | {"InstructionError":[0,{"Custom":6000}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/2p3riVa4JnketTJiwmMdGweQrBLjXVb4GG5qzoxhzxMYt26qRs5r79tm4VSNNqdXedyH8M1sCvyAD4Krt27yJVVY?cluster=devnet) |
| ✅ | Squads multisig: threshold 1 (customer alone reaches it) | 16996 |  | [tx](https://explorer.solana.com/tx/2wXxybQSeMeYVEmKCAKdsuCx2ZTnF5EEgqcopCzRTuhkhZoFxFNT5KiZUWMTj2XxYBBaVYJxF86WSP1VD3p8dYfe?cluster=devnet) |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 19152 | {"InstructionError":[0,{"Custom":6000}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/2j1FRfS9h6qvS8wbphsKSiEtSLgeAqkLLDDJcBJ1v2T19aVaBGmACo7XNbu4Wu2ceA8DFvYTcoGTetwqsUV63SCa?cluster=devnet) |

## 14. hidden instruction bundled with a normal payment

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  | [tx](https://explorer.solana.com/tx/3ky2Lu61vpx9b4p1sUvweQ9JwWoWnubdHsJVcbK9s5JyaWWZYfDtDrMnji6BoSq5kVtVBa1HY3e6ruR2D3ZUBcnh?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19215 |  | [tx](https://explorer.solana.com/tx/5P45saq8RfNpQ3dDYVSP9WWyCgFG7bG1Adsr74gWdbBn2QcrN7wsVM8W2Az9TK4ueD8YBH9rxc6oAZRWXHe1nbPQ?cluster=devnet) |
| ✅ | #1 pay 0.01 SOL + stake Authorize in one proposal: create + customer approves | 50098 |  | [tx](https://explorer.solana.com/tx/4xRia9fheHtA2jFXeVFrwLDJMcU7FY1WHdK9FudkXt2tQ5kG2Z4C8qTEabNB7BcqrhqVzEKkvDqibrEYiqVUDBmM?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 38962 |  | [tx](https://explorer.solana.com/tx/45qvycCpMbUZbyABHRLy5F54ndb5YZ8g5bLEc2rqNa6PN8Lqeu3Y1j3bsMqRgi9FivcFBcfcJEUChKgr6udZ24LX?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Rejected(1796478980) (expected Rejected) |  |
| ✅ | #1 execute the rejected proposal (expects NotApproved) | 16134 | {"InstructionError":[0,{"Custom":6007}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/4jXUpHKBbYyykDLqgGU4SHZkvjCWzima5UE6EoKQw2F6dkgGWZL5G785LMSF9aSYnXq4mNTYzkT8c1L1bGmMU1de?cluster=devnet) |

## 15. fail-closed: calls the guard cannot interpret are rejected

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #2 unknown program (Memo) signed by the vault: create + customer approves | 45247 |  | [tx](https://explorer.solana.com/tx/PENTJpv3vBpaWyspahNQx8RXBt42L9ZH2ySamofLDCvCaaEs6bY3p2WcdSbyi2W3LosLcVxnAnoer5gJZ3fbVtS?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 38077 |  | [tx](https://explorer.solana.com/tx/2KjKEbSHPfnq7DQd5YQkEbtfKMH938PTZWg5o4gaczYP5tmYUPRpFxLBb2Jp7gV6MMDiz3FfvQRK3v1KfJDHTYka?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1796478985) (expected Rejected) |  |
| ✅ | #3 vault calls the KOVA guard itself: create + customer approves | 55897 |  | [tx](https://explorer.solana.com/tx/27eFZihef38DVRpsADViXR9L2ZFsAsP95QA9ofmwPV1BDbye4AFCMkBoXckFDrdaFgQMGSu62ECKQk6CyL8Z8d4K?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 41170 |  | [tx](https://explorer.solana.com/tx/P7dB1pbivjssyobaw7jCjQcwugKQYuuWJD4yGJyXUdYEYTyNTbuqFLAzv6apbf6AHGjr27FGcDbz7UCEGyAg6R3?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1796478988) (expected Rejected) |  |
| ✅ | #4 vault calls Squads (votes on a proposal): create + customer approves | 46925 |  | [tx](https://explorer.solana.com/tx/5wvbbiPCAPf3hY7PB5NHUtND8ugVbxenBh15fHMoqzgYBPncVPTcu3VveENxQ5jd3skKes48BA1yJxS8kGGgfxKu?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 38174 |  | [tx](https://explorer.solana.com/tx/26LFDNVgnP58ajN7H5tZP2EWMxnf3BpRGeJPSc34vmEQFLRGxv9zxgDFP6yFM3uVEfyNsHmHH5EBegxSHKJVMVvR?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1796478991) (expected Rejected) |  |

## 16. config: guard removal outside the exit path, spending limit (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 remove guard + threshold 1 (normal path): config tx + customer approves | 37220 |  | [tx](https://explorer.solana.com/tx/5fgsrQwpAMhYaLHwkbyByTHGeijQ72KyHH5SR4aqjoaTBw4U1wxaHobG46pyitpRgNKaesWFDW679QjCbWHvV1vJ?cluster=devnet) |
| ✅ | #5 review on a guard-removal proposal (expects UseExitPath) | 18082 | {"InstructionError":[0,{"Custom":6013}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177d | [tx](https://explorer.solana.com/tx/4cXqqDVBehGXjd3JW6GzHnLt8X29pnVyE8ysJVBsL1ZqrD9A97VryJSXTbfS35N6vbHN3GYvB6Sp8nziW4arJxjp?cluster=devnet) |
| ✅ | #5 still Active, nothing executable |  | Active(1796478993) |  |
| ✅ | #6 add a 1 SOL spending limit (bypasses votes): config tx + customer approves | 43289 |  | [tx](https://explorer.solana.com/tx/c2M3zVCcid26WrkfMetu3ywoTpudWThiTnPVQFN7DQbxxsdA2WmMtGfJ6sMFups1Ek7bta17JjudTfAERbAcajR?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 37904 |  | [tx](https://explorer.solana.com/tx/2Rrz4bYBgyZFpBjxuBkuGUoQx2kfpN3QToUDwJvZH7bjUkqKm5FiXjD1CAkwo8T5aAJ3RV7nGoxWFpMwFVJUTeVc?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Rejected(1796478997) (expected Rejected) |  |

## 17. execute without a guard review

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.01 SOL to A: create + customer approves | 48106 |  | [tx](https://explorer.solana.com/tx/4uFcbQnMfWYz6uzJJ5XZFXMZBZ1VGMujetvF2zLVi43P12hJow3smBPrhtYykPyHJ4ucF5WtNsghm2g7wa1evKtU?cluster=devnet) |
| ✅ | #7 execute before review (no review record) | 8374 | {"InstructionError":[0,{"Custom":3012}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0xbc4 | [tx](https://explorer.solana.com/tx/2y9Ja7ahGmtbF2GzyAD9TSmqtKqV4FdhtoeCqG2n3Yki4se4uRFFC79x34juMynBm1jj7C5XRTcyUiCtTHZ3T9yA?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 41515 |  | [tx](https://explorer.solana.com/tx/4DGAhiWcw8kJE2nKfcAJR5DUn7RvPRusmURgzhoeKetqQDBjCifHQN6jSPJE8rJ6hDtkrGn9eQt82BqqvG5kaoTP?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1796479002) (expected Approved) |  |
| ✅ | #7 execute after review | 73930 |  | [tx](https://explorer.solana.com/tx/2ZYp3YCLhegxJVCyGNazMCbW4KSPG3MqsHNNf6TAWyus5SdYs2CD5BJHQpYm18DkM6rfgHq1K7mMqRHThFDavQZo?cluster=devnet) |

## 18. proof misuse: other proposal, expired, too long-lived (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #8 pay 0.25 SOL to A (proposal X): create + customer approves | 46606 |  | [tx](https://explorer.solana.com/tx/YsMWoor3AuMrqeH62CKoTuCcMjkVjjBG75dL5sGQWvX21rHrVeG855jLNo9soBmSFZxd8ZN2u1zYoQfK31rVZW5?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 40015 |  | [tx](https://explorer.solana.com/tx/4Z8prapu1cgaqrpj3V33Pqq3FTCr6og8EgEdedbS5iFcaECDVnmuQqkou21g3r1sx36iaTnJzBtZygGSXGwZz4n4?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1796479007) (expected Approved) |  |
| ✅ | #9 pay 0.25 SOL to A (proposal Y): create + customer approves | 55606 |  | [tx](https://explorer.solana.com/tx/5i5dK5FcJFQdGbME9Sd3F6ESPmXaDNTmB5J1mofztuxqBVkHn9iaeTPCPnaEpRaartDpCsDRjnzJSUQtK1R8tsW7?cluster=devnet) |
| ✅ | #9 guard review (anyone can call) | 40015 |  | [tx](https://explorer.solana.com/tx/54G4q3AZzG8GGi7W9o7e74qKTJoWmkorWUaBJ3Zdsj3G4bamjgKQ7U7eYHivmJZhCF7hzyPzr9zpiaYD1gv6KpVL?cluster=devnet) |
| ✅ | #9 proposal status after review |  | Approved(1796479010) (expected Approved) |  |
| ✅ | #9 execute with the proof issued for #8 | 42816 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/5ZNXXcML1TiotPq9fC9XVM2K4zXawDmkU6dLy5WbYvBQNxMQuPgYtDgmk1NwfgmZNXqhTaszmWx1ZjiDiYpG8mYe?cluster=devnet) |
| ✅ | #9 execute with an expired proof | 39343 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/pmaGXVc22oHcy6peiTH1nePq8B91BNpfXkRx9NVdTzwSQb8ydDCyjxpj6AvDbT6ryXFRw5fAQBRzCX9Z2XASmFw?cluster=devnet) |
| ✅ | #9 execute with a proof valid for 1 h (max 10 min) | 39356 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/4H12frH2FeunS1AGpoP6R2ceeeGwaoVr4RNoCt5VbJK8P1xxRrtqwfbUrGadVevHxXXWyvXjjkVQdJ13Leu52qWC?cluster=devnet) |
| ✅ | #9 execute with its own fresh proof | 64455 |  | [tx](https://explorer.solana.com/tx/4XkdSqpDzWPupQQZQVRx2eVDfKr3eNA6PU3RKWdMAUFiVyPqi4r2FVTa38ypU5wZtXxiD8wttZ7qmrJw7VMx1iFe?cluster=devnet) |

## 19. policy authority: only the customer, never below floors, tightening is instant

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | attacker key calls set_policy (expects has_one violation) | 6979 | {"InstructionError":[0,{"Custom":2001}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 | [tx](https://explorer.solana.com/tx/wd2Bcv3jcoZpcTPyPbWEGPTAHx5PQLp9V4wh2J3SWz7SRqEqcAaA9ZWs8XhuUjJ92Q6ooYZUCJKvBpX5A45pRyy?cluster=devnet) |
| ✅ | attacker key calls request_exit (not a customer member; expects NotCustomer) | 10568 | {"InstructionError":[0,{"Custom":6014}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e | [tx](https://explorer.solana.com/tx/3UEHc9m3fqfWECJdN1Gk3Q4exDfvJPoTqTuuvp5Zfw9hEQqD3wtLU48Dq68sGKxL2Yhgiqy7gBS9D6UCtScqEcVP?cluster=devnet) |
| ✅ | customer sets delay 9 s (below the 10 s floor) | 7299 | {"InstructionError":[0,{"Custom":6001}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1771 | [tx](https://explorer.solana.com/tx/5fdyd8RpRMrnXvkU82omEvzxVAjt3AAHCgYdEHAbU6ervjtjdKogHALuzyTpPTu2ahAQe12kQXEmA9UgqQGLRi1r?cluster=devnet) |
| ✅ | customer tightens the cap to 0.05 SOL / h (applies at once) | 12365 |  | [tx](https://explorer.solana.com/tx/2TUNNWsK4V8C4ESPDE44Nv3e5BjMrafA8L8jCP1U3NmiUmnDH13tU4hK2zSR5iQE68sDsQiNJZQ5BzJxGRtJccF6?cluster=devnet) |
| ✅ | #10 pay 0.06 SOL to A: create + customer approves | 45118 |  | [tx](https://explorer.solana.com/tx/43f6H8ZG28TRyZDPS5LHNKSQCgaibXnyhieDEyuHeqoHZTSV2KSw6qFxSQJA8NZmVjpzJHnkERjGJHutWUvGUHFG?cluster=devnet) |
| ✅ | #10 guard review (anyone can call) | 41515 |  | [tx](https://explorer.solana.com/tx/3X2BMLWEmGcVQZBee6MfjVvCu65Zx2SxdwHZfq3DwKCz4gaJK86hZLfuAXtfKn4WoojvLqcHrTze2rSSM8ZDyGax?cluster=devnet) |
| ✅ | #10 proposal status after review |  | Approved(1796479026) (expected Approved) |  |
| ✅ | #10 execute right after tightening | 39548 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/44fsULxVXbWUHgtzHBSTf4K19XSEwkLyzsvr1rwsyXWZ245ktMEEzLhC9Ts8tZrDDRypavgHst72sT4QXfDTQ1u9?cluster=devnet) |

## 20. Observe mode records instead of blocking (after the loosening delay)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer switches M-CAP to Observe (loosening, waits) | 12919 |  | [tx](https://explorer.solana.com/tx/2bdm43o31AdXCsDifDsgU1fZE9NkCrzpUzx5N7cqiYLVSrzXV5TmseJwBZq5eStriucpWdTyKJY5Usjp8t7rrRNo?cluster=devnet) |
| ✅ | #10 execute before the change applies | 40453 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/3mjkm8HNJ6akqkd5fehHz88BqEtk5o99WtjcmQzfVT4Ek8u9duBpZuuhqMDQx8hmYCKJR1cjZt9PY1P1JRGTVEZT?cluster=devnet) |
| ✅ | apply_policy (anyone) | 11749 |  | [tx](https://explorer.solana.com/tx/3872hTsLU3nMCNZEp1o4MJnzuRABGPsYNmirHYwjQZ3j1zJp6TQuhKBdfioo7JYxXMVgexCgLSDpXHv1XxpGKdYC?cluster=devnet) |
| ✅ | #10 execute in Observe mode (over cap, recorded) | 62724 |  | [tx](https://explorer.solana.com/tx/dtYQtNs2Jn3trcUvteWsSqoVtVNhqkbpEnUA8WwD7ci3nXQG4h7GD82oCrfa6Hb1bFrGoBghUpXV5bEcbJiJyB8?cluster=devnet) |
| ✅ | payment went through; the over-cap reason is recorded in the event |  | 0.060 SOL |  |

## 21. an exit request can be cancelled

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 exit: guard out, customer back 1-of-1: config tx + customer approves | 42666 |  | [tx](https://explorer.solana.com/tx/2MnobrLqka1CeoPcD6PJRWsDqv4xFq9FnHeHELepquQGsWbzkVo42bpnjTKB2Bgk8AxwCXeTLjMNgjS7kkezdExv?cluster=devnet) |
| ✅ | customer request_exit | 15730 |  | [tx](https://explorer.solana.com/tx/4Lx48kTWgPwEVVBvhGPRD2iverhkvckprjmaThge8Y5aEpmhoCWUcp4AE8eagUFUUmENvwtBb9hubNLTH6LjJt7S?cluster=devnet) |
| ✅ | second request_exit (expects ExitAlreadyRequested) | 10703 | {"InstructionError":[0,{"Custom":6010}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177a | [tx](https://explorer.solana.com/tx/3eMojBBe3X5NyUbFXRJo9TuCWwcBfjFT4wfCHBMvwx1vx2VFx1fhYcce8U39rc2G3Rgt4BkHjutoNF8PiVp5TqmX?cluster=devnet) |
| ✅ | customer cancel_exit | 15410 |  | [tx](https://explorer.solana.com/tx/5d9fBFiHB8thU5P9PYMtZ2uw1PKeeoe3U7cwsejJpqh4s9d5wawihsS9zaqEFiexrbHTtwae9cBYtDRSSgyCCHYP?cluster=devnet) |
| ✅ | #11 exit after cancel (expects ExitNotReady) | 11161 | {"InstructionError":[0,{"Custom":6011}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/3iUEBk5pmKYzJD7hBmt6xhLAWUg6L7dsmyi95CNZ6Gc715cS9CkwEJesCxXoCE6VAnM8SnrZd1SxndvkSe2E7my3?cluster=devnet) |
