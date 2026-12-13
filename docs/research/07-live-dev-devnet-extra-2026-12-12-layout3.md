# KOVA live scenes — devnet extra cases — 개발 모드(대기 단축)

chain: devnet · steps 58 · pass 58 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [14. hidden instruction bundled with a normal payment] multisig A7XJtw4cLJpsALcopETgRYnGffrXKfJfM6JG5CJNWZRh / vault FuKBxrp38cB4e2X93vVycSzP2BMa85Ytnmtsc7CYeJEh / guard PDA Be3PuJmrUHqvKm4dUxH9uTQJcyZh672k8k7FmiQLbEcL

## 13. install is refused unless the guard is really required

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig: customer also has Execute (could run proposals alone) | 19996 |  | [tx](https://explorer.solana.com/tx/2nYaDvAsax2eLe111y2bhgupxYzYNthneGnsGuVYCyXTegVXQGDoAJkYsZNLESUWCRkEKT3sj7t4FWaoTJt7CKc?cluster=devnet) |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 28015 | {"InstructionError":[0,{"Custom":6000}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/66CHUm4a2yZQNtM4eHB9Mx323nmm24ch3Ccpqma4YTB3aC74hgbvkaTvWN4nbc1bPbDbGHTY93rUN1KUxTm96kYk?cluster=devnet) |
| ✅ | Squads multisig: threshold 1 (customer alone reaches it) | 17188 |  | [tx](https://explorer.solana.com/tx/5HAxzNLjqGiZRUSU2KwkBP8UEQ5XBHP6mQMXycaAevD1rAP1ZP73iWn4TKQJsQpDbgYT1Jbk4SJZgZxi1WwDUGgW?cluster=devnet) |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 20587 | {"InstructionError":[0,{"Custom":6000}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/449iADSVbdKohDoxDwns4yFcE7g9jRTcFxjoSZxZnTpHGbuJXv9Ekyh44krvBYpBWYFsNytadmwXCnfNuC7tjY2y?cluster=devnet) |

## 14. hidden instruction bundled with a normal payment

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/4F2yPo7CU6FbB5fh5fPjpDKMGNx9aAweiyVpvThPBiEc38GbABH6MLSAF7Rq6MRa2hKz5kCgBnQ2u2PppBWMXVJg?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27681 |  | [tx](https://explorer.solana.com/tx/2RsKgGxMSMnSRAStEmdnbwgZuWaADH3oUpmN42mfaYPX8BEbGmNCkC6FMir1AJborcBuL286FETpo4Yq71PGLP2F?cluster=devnet) |
| ✅ | #1 pay 0.01 SOL + stake Authorize in one proposal: create + customer approves | 50278 |  | [tx](https://explorer.solana.com/tx/28LFe376iBMXUqVACDE3uynERe3FSrTMnqbMtXhyXExYukjF9UJsUdvYmhAKPKAZpsdE2N99qUuSNjQRGKMz2pF1?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 40204 |  | [tx](https://explorer.solana.com/tx/ahcXzk9P1AoN5CZ3e9GZpDePv8mYbCgnJB997LfXawKsjbQDmfDEPXuPCpbGWmdg9zcagSJ85h6dAEbBTynuhXf?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Rejected(1797054651) (expected Rejected) |  |
| ✅ | #1 execute the rejected proposal (expects NotApproved) | 19747 | {"InstructionError":[0,{"Custom":6007}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/4wGMwQtutgjamZKzDDm8P54yEpybdPV4vRRtbfPkJsH3Pm89cTuBQBHpzKEXWj2cRyY41sJr41zkLy3oi2zMyv1p?cluster=devnet) |

## 15. fail-closed: calls the guard cannot interpret are rejected

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #2 unknown program (Memo) signed by the vault: create + customer approves | 52927 |  | [tx](https://explorer.solana.com/tx/4sZo3gRhGnSLFUVnaPT6a9pTkA2GZvX16EL6snYuGmPsMFhSAMGF7ieLbYRJUraw4G7giSws1RvfJ1Sq23HyY981?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 39330 |  | [tx](https://explorer.solana.com/tx/5BMTYYNTe9QGvpgTos5rebyKuDCuWs3W7VqR13rtoFkkNEvXt8waG1whrtbiWRbtteWE5D2a4hsSczT36qmUyCcb?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1797054655) (expected Rejected) |  |
| ✅ | #3 vault calls the KOVA guard itself: create + customer approves | 50077 |  | [tx](https://explorer.solana.com/tx/2BKLLCUaJ8GALXJ7jKLgx9cE9BnigQam43ZJ9SH6JzmbmbDm1doxFM9cp9AHNy5XAp3BLPXQYrmi5UHWBauuF5QR?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 42415 |  | [tx](https://explorer.solana.com/tx/MqypPkZwuSqqgT11zRthsWjTZMaQxGPCzXLvm9YyQT8uaBZh2tkpbS3ckhtLRP7UckZfZrAEkBVZn5NYG6MQ7Xd?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1797054659) (expected Rejected) |  |
| ✅ | #4 vault calls Squads (votes on a proposal): create + customer approves | 47105 |  | [tx](https://explorer.solana.com/tx/3b5nJhdYjPeaHFwScRVaHXM6egybsCwyKZ82wSQPmkM9NJA3mPWR7XPhcZuvdUwMGDofPvbyoef7ME9E5E3kKYxx?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 40920 |  | [tx](https://explorer.solana.com/tx/225HaXurzrhF2eamLmEeaoMHoupVfF98HqwhfEzeDPu7tpLs3gPW1ZRYmVHQ1DuimsAhf3JRRwbm9wka6oyqCGha?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1797054662) (expected Rejected) |  |

## 16. config: guard removal outside the exit path, spending limit (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 remove guard + threshold 1 (normal path): config tx + customer approves | 40400 |  | [tx](https://explorer.solana.com/tx/nWskfcWScbjUrRXb48nTxNBhS5iwVbivLMXqrYE82TDkf8Abo53LhQMzYfekQqZCJ9KUPPXWFexEpHbp89RrYB2?cluster=devnet) |
| ✅ | #5 review on a guard-removal proposal (expects UseExitPath) | 20436 | {"InstructionError":[0,{"Custom":6013}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177d | [tx](https://explorer.solana.com/tx/QQaC9sgVXSBDj8Yo5Ba6EBoA7cxp9F8ba7y4rRknEZvchgXyEoUSLTuSbbnTJXHvYDQYBFi4dHZuddcnoqwFwSq?cluster=devnet) |
| ✅ | #5 still Active, nothing executable |  | Active(1797054663) |  |
| ✅ | #6 add a 1 SOL spending limit (bypasses votes): config tx + customer approves | 38969 |  | [tx](https://explorer.solana.com/tx/5tLdhj5hwE3CediTTabFT87WEttBitJyDL2ebRfukzxPmz6CXe1WcYefPoFH3PpP8B8vnRJ4dFcQShgGZAsc2gHE?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 40658 |  | [tx](https://explorer.solana.com/tx/55RtD2iTbGScteN8U82t6hZJ593Ss8APqGAzVd9NVS1dDYTp7DTFTvTLEqBigBpEeFzrGtJgGNiudAiP2ezSM2g1?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Rejected(1797054668) (expected Rejected) |  |

## 17. execute without a guard review

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.01 SOL to A: create + customer approves | 51286 |  | [tx](https://explorer.solana.com/tx/SFADYaUFL31fpNwhQx6t3cdXV29ZFCVtsmgyv4gv36TMTYxfsUjRaMLUygU3HkWB2v51uj9z3RNDQQpJwbheAdE?cluster=devnet) |
| ✅ | #7 execute before review (no review record) | 9760 | {"InstructionError":[0,{"Custom":3012}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0xbc4 | [tx](https://explorer.solana.com/tx/24E1aNLKrycumHsgBkdd8QncwKdiVEo8TjThRSwazic6XFCNsvgC4uSUSpf6mEzgFzJc6dGarPLZwaFtirHKKXr3?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 42717 |  | [tx](https://explorer.solana.com/tx/4bXmPd3yvWhXh6XF5n9UZEB3UhPK8HhagwuqLTtx3gDD4AURYcrHnBRUJDPwV1XtfUHxDkeq6RaEBnghfZ7FeS1R?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1797054673) (expected Approved) |  |
| ✅ | #7 execute after review | 80079 |  | [tx](https://explorer.solana.com/tx/3uM69GnVcbP2BQnCGzamEB6e4itqYX58WAqpoVCPKbme1nmTxMphXE3DgAF9QhSbA9SP5obaDn5Hphk8rAzd3cvi?cluster=devnet) |

## 18. proof misuse: other proposal, expired, too long-lived (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #8 pay 0.25 SOL to A (proposal X): create + customer approves | 49786 |  | [tx](https://explorer.solana.com/tx/2w3oAVnoVaGUjoVCjqv2mfi9whXAa7SJ7zh8M4vxNv1BB7MeqbFkq1M1qoCA6QfxnuJ6wCKhcy2PtqeVfVGnTfLT?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 44217 |  | [tx](https://explorer.solana.com/tx/128xkVfjphdidAzTij3vKvW3ssYPpgkXcinekgo2rTSaq8bnPXgnXviQjwXCEof4bu95VNRK5fGw3J7bS7m8rLyK?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1797054678) (expected Approved) |  |
| ✅ | #9 pay 0.25 SOL to A (proposal Y): create + customer approves | 57286 |  | [tx](https://explorer.solana.com/tx/4tzzM4S2BnZZzrirWNj577uiEsEPmbC6aT8sVVbbGzooEE2N7iWBcNAtphnJMHBTuX2ZVyQU3HgLcLMX8SU7BJ5p?cluster=devnet) |
| ✅ | #9 guard review (anyone can call) | 41217 |  | [tx](https://explorer.solana.com/tx/38h8Yge7K4NRtgw5862St74XUKC5T65Mms1aRGPn65TWniWPr1bDEAyD4Yj7gbQ1DZYaEWgAVLwAsR7Ycr2K3qsZ?cluster=devnet) |
| ✅ | #9 proposal status after review |  | Approved(1797054681) (expected Approved) |  |
| ✅ | #9 execute with the proof issued for #8 | 48467 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/sGf41TDBeudznx9UQhVgoXeDd1gGKkshoi14W2opgKwwPryCkQEKMri5sXdMQkMbqhxkAgETPp4bTM1K74zoj5T?cluster=devnet) |
| ✅ | #9 execute with an expired proof | 44736 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/3vonANEnaVbPevj9S98wjM75r4pB3wmwEGngU67a7LDUEfT8e3m4HphXFLZLcsM662rQu1yCg23s8ZtWyA4hSaSq?cluster=devnet) |
| ✅ | #9 execute with a proof valid for 1 h (max 10 min) | 44749 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/2AiNg5ZeZWM4R6vtjrDXiwtwfWN2T33Ry7C93FqHKbQofRB4KoDmYAFYbBACu91xgsWby2VTq3vxSo8nmPRrWkub?cluster=devnet) |
| ✅ | #9 execute with its own fresh proof | 70766 |  | [tx](https://explorer.solana.com/tx/PJn9PDPbMgUwggLk2JrtrW4ooLfyiKf7tLMnkGH8DMHkJHmgCYwY9Lh51aB1rtqofLonaLVb8BAqgY4rfUmTtvm?cluster=devnet) |

## 19. policy authority: only the customer, never below floors, tightening is instant

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | attacker key calls set_policy (expects has_one violation) | 8086 | {"InstructionError":[0,{"Custom":2001}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 | [tx](https://explorer.solana.com/tx/4oYbUi4hkqZ95f4MHxsfV6UWT9TEYobSnSHCohC9xAQf6UrV8WW5qanARzvZXRUmvMxuGRHj5NwT7CSBE56JcZQg?cluster=devnet) |
| ✅ | attacker key calls request_exit (not a customer member; expects NotCustomer) | 11329 | {"InstructionError":[0,{"Custom":6014}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e | [tx](https://explorer.solana.com/tx/eJA6MgjzLvWk4YUdDpqE9iVEQdqmU8sMcVJbDUSjBe1JoP7JNPtsTtUxFB9dximRPPfruMQEAy6aucDW9dgd8zH?cluster=devnet) |
| ✅ | customer sets delay 9 s (below the 10 s floor) | 8654 | {"InstructionError":[0,{"Custom":6001}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1771 | [tx](https://explorer.solana.com/tx/shkhkMpib1CZDTUxP4SigUizuJuqN2uFRAJGdxF2YXtDjyVH5h4aFbnJkBUgkiZSaZa3WfpWQmJTP9AAfeo4auZ?cluster=devnet) |
| ✅ | customer tightens the cap to 0.05 SOL / h (applies at once) | 14693 |  | [tx](https://explorer.solana.com/tx/2pHDLdgptgSoqkaXTcvAKGw7ZtnFbmU3VH2yeWC8LGmySsv61nVWffPZxcre5McUcwBnnEp2Fc65R5PKVCq5otte?cluster=devnet) |
| ✅ | #10 pay 0.06 SOL to A: create + customer approves | 45298 |  | [tx](https://explorer.solana.com/tx/2KEb6XynhJYuRUW7d2KrUNW7hF8pCCdwdoSEJA7DvNeZQYqriwTbK21Y8xFapruxtTuDptqoQ6Sd3n8im29qXnpQ?cluster=devnet) |
| ✅ | #10 guard review (anyone can call) | 44217 |  | [tx](https://explorer.solana.com/tx/4CUo87vg2J7CZHjafkk3LwxzjdYX4BtFC3oesaN8tCR21fPqaLJ2AJZ7YH2JorK4msiwMKZeSexG2kpZTFa6EKXx?cluster=devnet) |
| ✅ | #10 proposal status after review |  | Approved(1797054698) (expected Approved) |  |
| ✅ | #10 execute right after tightening | 45413 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/5mfGDirXSNPFUtqCCqtHHrunAoz2vKPSm1tMwDrqHHmZhG1LvXnS4sqwqT6DzWXw1WHrN7LboQDEs95Kag3jwtwN?cluster=devnet) |

## 20. Observe mode records instead of blocking (after the loosening delay)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer switches M-CAP to Observe (loosening, waits) | 15264 |  | [tx](https://explorer.solana.com/tx/2mysgzuTjLUUYM5RsEZ5CYsCFjurEzvLcKetQChZV2jA8zroCkb31moNmJJGNEHf11TKdg7UrosF4qNCDz6eBzSY?cluster=devnet) |
| ✅ | #10 execute before the change applies | 47301 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/4oJmbjJQe6g4vBZTTArFzGkXbcKqVzbawxRnh41WHKm8RiTdvvdWE8cjahqgg6cQHDW1Vd3kbEziTtDRjJ8WYRa?cluster=devnet) |
| ✅ | apply_policy (anyone) | 13191 |  | [tx](https://explorer.solana.com/tx/53er7zT2qaXXox54Prmj4mBohKjd8BURfeCc3TwCsyPNvwHef6JmnHPWnjHAtNGy29hqvkD16a4XDTNoujEcHnLJ?cluster=devnet) |
| ✅ | #10 execute in Observe mode (over cap, recorded) | 69069 |  | [tx](https://explorer.solana.com/tx/4ZMfcjrewFAJEXVGGBtCQzrCej6S2HnsKwjA9ewe34pP8gEwgdxEykYLV5Dg6cFwCZ9gxYFaqHufQZDBvMZzUCd5?cluster=devnet) |
| ✅ | payment went through; the over-cap reason is recorded in the event |  | 0.060 SOL |  |

## 21. an exit request can be cancelled

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 exit: guard out, customer back 1-of-1: config tx + customer approves | 42846 |  | [tx](https://explorer.solana.com/tx/ELoWohSYGNiNNfrqUghUvkkPUV5JMqcrTBbmkj7WJzBicbqLbFEzvEw4kxyUXZuFLFKwfPczomafBh1gw5s8iVy?cluster=devnet) |
| ✅ | customer request_exit | 16979 |  | [tx](https://explorer.solana.com/tx/5gruk3z2VKYMK4owSQ5WKeVvS7M5phQHSDhgbr4nFFRGZ78vD3PdTfUzoSSopinaGmFhN34PmP67v5ybwGgJcVLb?cluster=devnet) |
| ✅ | second request_exit (expects ExitAlreadyRequested) | 11466 | {"InstructionError":[0,{"Custom":6010}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177a | [tx](https://explorer.solana.com/tx/3J8NoXwh3mt6yv88eafXczfZDVQtcMjNZLZQK2qith8GPzWBe6mnnZnsQvjVB9HgrH3Dy69TsEuVSgX7BRzfyqj4?cluster=devnet) |
| ✅ | customer cancel_exit | 16519 |  | [tx](https://explorer.solana.com/tx/2f9ER3BpqETVP3QkTtrr5W4BjEcfPmC9GMHvXp76YGLRogi1KwWpr947cUtYP11dE23BoEqXargX1Ut3goBVu7vG?cluster=devnet) |
| ✅ | #11 exit after cancel (expects ExitNotReady) | 11930 | {"InstructionError":[0,{"Custom":6011}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/3hZrtVQyTCsQAdkyfLTdJDcpqUjzDHy6tT7znZEvQmeReGm9PEwCJCpT2apXMFyBxgrJYMrnejV6R8HDmbNTLos2?cluster=devnet) |
