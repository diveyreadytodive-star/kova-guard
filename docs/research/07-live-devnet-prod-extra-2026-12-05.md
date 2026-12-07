# KOVA live scenes — devnet extra cases (둘째 프로그램, 운영 하한)

chain: devnet · steps 58 · pass 58 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ

- [14. hidden instruction bundled with a normal payment] multisig 8LfkjVJAda8KWrFKHaEvciy1M7Xaj4FSmNZGi2MYhdW / vault 7mzyR3nNPpn3GgHJip1Gev3DGrFS1DP1Ya99DMTXrfGr / guard PDA D44HzbWPJx73rfsNqucqAyASJ55KmMSPV7HrRWcyA2Ne
- [21. an exit request can be cancelled] devnet: 86401 초 대기를 생략하고 다음 단계로 갔다

## 13. install is refused unless the guard is really required

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig: customer also has Execute (could run proposals alone) | 20188 |  | [tx](https://explorer.solana.com/tx/65vQ3TbXwFxmuCo421xXmLXJrUfKD5UJJmLh2HXdYS2HbvmQ2mkuUm9qnFVzFAsSw7sBMQ6vMBd3Ct9kr6sTG1qu?cluster=devnet) |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 20580 | {"InstructionError":[0,{"Custom":6000}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/kA5fk4fYsbRKDohV8mfSRkSFebQxQ3hjKKjfg1seD8CViyiQEbcPTwzJ7jWPWhzQZ1buqz6RKmwm7nwV8y3k31c?cluster=devnet) |
| ✅ | Squads multisig: threshold 1 (customer alone reaches it) | 15496 |  | [tx](https://explorer.solana.com/tx/VrK1XBRcCpgFdCGuBYJ1tZWjTNF7UfRmwnUmifoXQfnPQD298pMAiMfrovpYkvtGduYDAyPwVeaq3v88LoNG6WM?cluster=devnet) |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 16152 | {"InstructionError":[0,{"Custom":6000}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/UnCq45YyyJUcT8Th7qK1ZAcbwCs4TFHFkaX12LHi2yc3FJV8LavfvPyejhQ4f5AaTf8KzLgsv5e7urfFFs1vpsK?cluster=devnet) |

## 14. hidden instruction bundled with a normal payment

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/511LthdqQdvfeFgSRf7N5dCWQP3KUwvF9GTu89Ge73816RYCFwKd73vMMJiqNabk7v7Zt9VLQKb98XPaaqXgsKcB?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22112 |  | [tx](https://explorer.solana.com/tx/56G21vtop3WNKXKRaup5JTVYegpB53EX44F2r98mVtuDHYAVRcygZEQL1MXb5E2ufmrApqCDkGwknqRdbm3XURnT?cluster=devnet) |
| ✅ | #1 pay 0.01 SOL + stake Authorize in one proposal: create + customer approves | 48778 |  | [tx](https://explorer.solana.com/tx/qRQejytXPeFPtQdhkuk2juKDYjXgcyQd5NHdgjtV6d5zpD57u5xYYnjwW7go6eDEoZY64FdENQSnF6k4Gxh5Phb?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 38903 |  | [tx](https://explorer.solana.com/tx/EKDvW5pENBPh86Ly35ShyG58xpv56njvFWMw8gdrFT4fkJh2JQXFVQ9YFrq3SMeCiSyv8NkJcv8Fhb8ux6zj8PM?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Rejected(1796479926) (expected Rejected) |  |
| ✅ | #1 execute the rejected proposal (expects NotApproved) | 16134 | {"InstructionError":[0,{"Custom":6007}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/3mcphSKXQQu83ryDokpyMiHK9AFhcyyRHm8vB558FN9oR5DymxgDvbTnHaxuKpii2uUH1StAtPAmaW3cUzvshpmn?cluster=devnet) |

## 15. fail-closed: calls the guard cannot interpret are rejected

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #2 unknown program (Memo) signed by the vault: create + customer approves | 46927 |  | [tx](https://explorer.solana.com/tx/2hTy8SsUtPpb6BwsUBfezk8eFCdgxH2w46zbd4hCGCfKtkPqy4Spr9toS8UgRKYwanoYtTzsajbinamCFLYjykBz?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 38018 |  | [tx](https://explorer.solana.com/tx/2x8j224QBt3FSxt1GZAbzHHz716FNcrxuhbjJBWgqpbc1YaNiaN9JAXbZmRgHBFxGjw5MEz9cdd1Gu6bAZi3XBCt?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1796479932) (expected Rejected) |  |
| ✅ | #3 vault calls the KOVA guard itself: create + customer approves | 45577 |  | [tx](https://explorer.solana.com/tx/2vVZ7kRovFNvf8X6YSU4PbPjfvExjvpq6PtMysSJLpJ5b3K51v9ytdxCMELXvwCYSj2Bn8NqRD7sDgMgMZ92Zx6R?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 39611 |  | [tx](https://explorer.solana.com/tx/5QhGpWr3mDvZNgRU4dwsdCKrdY6b98YgZ9JohLQLjT4cWqG9z1iArA86MDufzMrNZ2eQrGF4ikwHcc57nq8h63Gm?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1796479936) (expected Rejected) |  |
| ✅ | #4 vault calls Squads (votes on a proposal): create + customer approves | 44105 |  | [tx](https://explorer.solana.com/tx/37vtVkXVPo5NtKn3RuLGd179BVR26RLR34etFvrEHhhFxsvmNkzTu4BaYnkFLuthSP6r7C3ZpESJtnHAZgbWQenz?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 39615 |  | [tx](https://explorer.solana.com/tx/61CJyNkJjVYtZrCpc2MJdsMasizRCAnCxcFUEBfc72XRshFZu7dJX8X593NRvky3ve9otFtytZUd2R3TKdn4FDpx?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1796479939) (expected Rejected) |  |

## 16. config: guard removal outside the exit path, spending limit (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 remove guard + threshold 1 (normal path): config tx + customer approves | 37400 |  | [tx](https://explorer.solana.com/tx/46DnK1qvYiuJHyuXiHnDBgKMkZUwWyxstGGX8DaY3bbDpPhjgNCtCBc9FFRxWgqP6KEP122quwCmVxxyr4qCCmvg?cluster=devnet) |
| ✅ | #5 review on a guard-removal proposal (expects UseExitPath) | 19582 | {"InstructionError":[0,{"Custom":6013}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177d | [tx](https://explorer.solana.com/tx/5QxDUzDspnPCE3ZhnEUVjQENxJ8iYHcREYXg5q25jbuWUr7okCzi1NEZ7vFd9PWBb6K3sQQSuyqmPFSbqDaR2dCt?cluster=devnet) |
| ✅ | #5 still Active, nothing executable |  | Active(1796479941) |  |
| ✅ | #6 add a 1 SOL spending limit (bypasses votes): config tx + customer approves | 38969 |  | [tx](https://explorer.solana.com/tx/4C19vtHhrq5HfgoJjsDa1u8DKbkBHs8AAXjCTQcKZQ4d8czNqKehFYDn3LQYWfw9rS6D98ZpMdJC32AAVrU7415g?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 37843 |  | [tx](https://explorer.solana.com/tx/3AF3CXNfEnSmv987yLZ91t9wf5BzhZYSqmocLMvu37pnawwA4pfFnqxsMgVggDPsh2zYXbNbPaHWKEAbTpDc1sRc?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Rejected(1796479946) (expected Rejected) |  |

## 17. execute without a guard review

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.01 SOL to A: create + customer approves | 43786 |  | [tx](https://explorer.solana.com/tx/4etyfeVtfD3cNFxLhqFY7KLLFysf2FYVHDkXcjWaGPRkxypVddjV9pY2gRhGgbLwUeGkEtKGejbpq3er7UZozBr1?cluster=devnet) |
| ✅ | #7 execute before review (no review record) | 8374 | {"InstructionError":[0,{"Custom":3012}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0xbc4 | [tx](https://explorer.solana.com/tx/3qpPWojpWa4nXa6DDXvtQP6hwimRANou4QT61UdwEuqSkj8Jp5rtmeSSm41dhjtK1kva3SJSppQooFFEpXYu4nMG?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 42904 |  | [tx](https://explorer.solana.com/tx/58DrK18hEjQ4GGpsth6XWNJudsVMvvm5vfdR1cjqMEbE3sLBnrboQzrH4H2QAjbowxU7A44mf8fG6RXvjZqS1DNB?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1796479951) (expected Approved) |  |
| ✅ | #7 execute after review | 73674 |  | [tx](https://explorer.solana.com/tx/49CHKm97dVphVaM7ZviaKm1Avo9CGo1ZMJiXY2Bs31mYeP7DvpXAiJsS7FyN4vyHRniUZ2juR89dYG6YAN4Ve8JC?cluster=devnet) |

## 18. proof misuse: other proposal, expired, too long-lived (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #8 pay 0.25 SOL to A (proposal X): create + customer approves | 46786 |  | [tx](https://explorer.solana.com/tx/2eRq3U4yFyHMm9SK7e6cjRPYRTAXouAJ66iJ7i95LEL8Kvq3gHVehF1WAjAaiMbR8kRK3bUL5ExWga22jfhVRmHw?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 44404 |  | [tx](https://explorer.solana.com/tx/3n6h4two6t9mawyGNUFwE6HgU7SzF6bg6iLcqBbR1f41QvnSUYw2LRqRsesfUgwB7BPWfdCshytmxowvJRWXZov7?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1796479957) (expected Approved) |  |
| ✅ | #9 pay 0.25 SOL to A (proposal Y): create + customer approves | 43786 |  | [tx](https://explorer.solana.com/tx/27iA99g7jiDGHj4BLfYnq4Q1HE2zqxt2Mxt5BD9K5w1TEffu37yGP6LrPKCXFw9gSdZJNu3JNYGWS6Hn5pmhP5B3?cluster=devnet) |
| ✅ | #9 guard review (anyone can call) | 45904 |  | [tx](https://explorer.solana.com/tx/2oi3ZwGPakuXmasVzXCr8rYKDnnziPrJoBuHy4hX99SZPxHkq11uynsK85vNKDRd4bWymTs48oAEspHeuexiiN3G?cluster=devnet) |
| ✅ | #9 proposal status after review |  | Approved(1796479960) (expected Approved) |  |
| ✅ | #9 execute with the proof issued for #8 | 42718 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/bCiyZpVw5rYNE9es6VY2J1tXbEKHXvATrCUXdiSrrdnGpfNDXAfHgVgCFsrqsh2VKtrZwY98KSoCo6z8jpu7uKN?cluster=devnet) |
| ✅ | #9 execute with an expired proof | 39245 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/2WjGTPsZEtVz9N5BQzMR7wf8mHhjJbMxN77zbBeHjMKo5E8NCSr8WLGTe5znMCRHSrf179S5SbEiHx8uXfdAyhK6?cluster=devnet) |
| ✅ | #9 execute with a proof valid for 1 h (max 10 min) | 39258 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/qsJPfZ9cUoDz3mpd4SMXvqeh18GdBJm8PM1sMARRn6UBSQB9v7L2rxgbsB1RenkTL5m8DaZgW5A3TtTXVhXACFD?cluster=devnet) |
| ✅ | #9 execute with its own fresh proof | 64297 |  | [tx](https://explorer.solana.com/tx/35nFapoUetnMPjLwzZ2AxQCDu3PyfWKKYYt6YVzZM6hBWybjeNvGFJN9EnZYcvH9tMQdyMgUjZ6QJWZ51vJQFbfa?cluster=devnet) |

## 19. policy authority: only the customer, never below floors, tightening is instant

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | attacker key calls set_policy (expects has_one violation) | 6979 | {"InstructionError":[0,{"Custom":2001}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x7d1 | [tx](https://explorer.solana.com/tx/wyu4iCPqKhdVya7pJMf2q9MQdqfEJ3gFwZ9MbyT2LNijWh2ekcQCefacPD1c9DqGiVfdkZgBcWAPzZ3LTAJzse6?cluster=devnet) |
| ✅ | attacker key calls request_exit (not a customer member; expects NotCustomer) | 10568 | {"InstructionError":[0,{"Custom":6014}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177e | [tx](https://explorer.solana.com/tx/3mkpdCJc6ACjSWSVBBgZJ3EqiN6To78FuiuwaMGEVywGDNQrdNbM4NzDeUyfkkDLjuuFoYGKH3ajpYbiQPwEnJmJ?cluster=devnet) |
| ✅ | customer sets delay 59 s (below the 60 s floor) | 7299 | {"InstructionError":[0,{"Custom":6001}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1771 | [tx](https://explorer.solana.com/tx/2L5vfuKaPtocS1QP1gUmgBwEv2wqoPZUgvnpsfRFkQpDdF8igEYbrqMUZuxUGZDSGh6xj2NUzRrdJwrUnXZA77Rz?cluster=devnet) |
| ✅ | customer tightens the cap to 0.05 SOL / h (applies at once) | 12365 |  | [tx](https://explorer.solana.com/tx/5EMVdJ12kAojkDp4QSqu23QGZADaTR18MnnXarK77prNEvFFABiBst7WBUMRUmt2WJSgCfc7eAZC2Bc1Fai6jTWC?cluster=devnet) |
| ✅ | #10 pay 0.06 SOL to A: create + customer approves | 46798 |  | [tx](https://explorer.solana.com/tx/5uUrC9a5ELo7Uiuh7idrbpQpauntRmUn9xNMAYN2tMq9LNCX224mJKvycG7kxtFmZEThDRpUtxnZncUwvMBxX8Pn?cluster=devnet) |
| ✅ | #10 guard review (anyone can call) | 41404 |  | [tx](https://explorer.solana.com/tx/3C2ybuHoPDtDS6km33NhB68YPCWNbcPZcxGeLZsdqfW9dvbN6Sr2q3iwtJrWmUUuHFPH8iducwdhxtv2zZ8eS7qs?cluster=devnet) |
| ✅ | #10 proposal status after review |  | Approved(1796479980) (expected Approved) |  |
| ✅ | #10 execute right after tightening | 39450 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/3edYBk9yMfCZX6QS3M1rf97aDbmhZSH7GTKiPS6H8gfTnRL3xuamA949BsPNYmiB6ggkqh8Ff8RBw1mMECrB4tg8?cluster=devnet) |

## 20. Observe mode records instead of blocking (after the loosening delay)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer switches M-CAP to Observe (loosening, waits) | 12919 |  | [tx](https://explorer.solana.com/tx/2zgu9BdpGkkvKds91Gab396SJkiGDRBfuPYgwRPuSJUVTA52NPJYYsjGjFzwhe7xwkVztnS6TtudS6isM8ZYDWG3?cluster=devnet) |
| ✅ | #10 execute before the change applies | 40355 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/4j2hTGtucAFCzaZQB5FVg8wrjVhfMD1YLqP7keq6syUaammFC4aJjjH5M1LFZ6AU9TeAGXZ67Kjot7YWnAjDFina?cluster=devnet) |
| ✅ | apply_policy (anyone) | 11749 |  | [tx](https://explorer.solana.com/tx/5vMViXMJbL7qSUNwoUKi3evybsdRMJMMZxZQkvPUDuKCv1cchW6dBtXpg6wf3pGPjLjPMcs6SMpEkQZtHdkS5n3k?cluster=devnet) |
| ✅ | #10 execute in Observe mode (over cap, recorded) | 62566 |  | [tx](https://explorer.solana.com/tx/2cXEdMgfAmN9UuDaTe8RJ2Vg4C1vs5xoGo5QibNhutyVQcqU3g9GXTBsHDMeKgPFDD1ShGDpUGWdUkAsiUfczo7N?cluster=devnet) |
| ✅ | payment went through; the over-cap reason is recorded in the event |  | 0.060 SOL |  |

## 21. an exit request can be cancelled

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 exit: guard out, customer back 1-of-1: config tx + customer approves | 50346 |  | [tx](https://explorer.solana.com/tx/4LBYyXnqYNpp4k4a9nCMgkdjkzY73WuUCvE3VFXsxphbWKdtphN8M5oxdW3JB32Gg8sfUW124MBEihgsknvAi4pU?cluster=devnet) |
| ✅ | customer request_exit | 15621 |  | [tx](https://explorer.solana.com/tx/2z9oCgeJ1GGAXkUn8NTE57rm1aRrTxbdXvurxmP1MghtCm1EqnJ1nJA8LwSAWvEs8szJsiYuvUKZDScJphwMQaKu?cluster=devnet) |
| ✅ | second request_exit (expects ExitAlreadyRequested) | 10698 | {"InstructionError":[0,{"Custom":6010}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177a | [tx](https://explorer.solana.com/tx/pVK87atXdodWxkKp3rsJh6Qpo5Y3zEz1Uw6gjduHMZUiMaubNgdxHnTYvcZNiX4xWdgXvp5UGcqPxMqbp1roLQX?cluster=devnet) |
| ✅ | customer cancel_exit | 15405 |  | [tx](https://explorer.solana.com/tx/4RHUgifoor9nbXRoTaS68yKraK7SgcaCNRrGGq25Vi6FSBtRq38z5WSukFa6joHPhzBzbVjWpdmDTFjq4Db25RKZ?cluster=devnet) |
| ✅ | #11 exit after cancel (expects ExitNotReady) | 11161 | {"InstructionError":[0,{"Custom":6011}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/UpwZDLwTgGqtwJhmvGZAb24M8V7FbrxmiUafpWGt2JiKvc4FNs3XfwtfdJpeZVxpt54QTktfhR8YG5qqFQAD2jQ?cluster=devnet) |
