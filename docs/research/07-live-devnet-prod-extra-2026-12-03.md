# KOVA live scenes — devnet extra cases (둘째 프로그램, 운영 하한)

chain: devnet · steps 58 · pass 58 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ

- [14. hidden instruction bundled with a normal payment] multisig JDs4qgazjiX7hzLgRAeXr1oqG3Hjnaz2knWm16gXyYpR / vault CnMnqtdMhWNToDCueEEJcCW4BvUfyWDqt8PXd2uoBDM3 / guard PDA 2AcywzEuFGzP2CvZfWzw661sk8jckJRutsia2eWvEckF

## 13. install is refused unless the guard is really required

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig: customer also has Execute (could run proposals alone) | 15688 |  | [tx](https://explorer.solana.com/tx/3P5EY8QJw7SxVzMEMrSkEr2mv9kkL4p25DR8AmgnsYYxKe3TF9YLaNz2GCuNPVtaF1TzkbfTi2Pm6kAZWaYVByHK?cluster=devnet) |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 14247 | {"InstructionError":[0,{"Custom":6000}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/4iUinLUH4zsUrF3jjhwtN7LbRT3i78FjpV1vcxCQLV8zCSkAuu39ZU765QAVUxeZsU5JizwrtcbsXqv3KQvmaKSA?cluster=devnet) |
| ✅ | Squads multisig: threshold 1 (customer alone reaches it) | 15688 |  | [tx](https://explorer.solana.com/tx/3kS35ckCpVXsvHCEknsiVL1LBQmvXNNZcvQuXaNKX6LFeyAgN8m9uf8vBz5xMvkA2BicCnBsCpyuzPX67g3hZxHo?cluster=devnet) |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 20313 | {"InstructionError":[0,{"Custom":6000}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/5wDcxhDBqfAUZGLPA1VU7i9zWNepGYHW3C8tdCjtwJuVNDQ46aPm7uPdeG5tBVCPPwnyM53m9xPrw3HS6XFXyewz?cluster=devnet) |

## 14. hidden instruction bundled with a normal payment

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20338 |  | [tx](https://explorer.solana.com/tx/bW77CPJF2qSHNr7wg1eUnvngdFEkzRDNL13FFjN1NkBgbnSFSrUKNqPQcvaKyNbNg1S1fHVV7t83mYSE73wacQd?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B) | 17225 |  | [tx](https://explorer.solana.com/tx/5yQyhRgyJVx5uf7kasa2jiCVFiz21Ue5uKZv9CjWrEWUQ3Prh3BsfbfzaFKmxvMBBhjem4WWXr9s8RQmaL1DJvgN?cluster=devnet) |
| ✅ | #1 pay 0.01 SOL + stake Authorize in one proposal: create + customer approves | 54598 |  | [tx](https://explorer.solana.com/tx/3CxrEkXj2SHQK2S4zhwdjA3YiduA5dUHV9F81LCWSz3bKSreGfxHmK3XR82fpQdUQaB4nGLde3tRdG6dqeoucA9w?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 32631 |  | [tx](https://explorer.solana.com/tx/3xu68TXkCYYaw4LXwyEfNwMvhnXKVUENG9zboLUhiV86XLU3xm912PfU6x5zm4AJqSqDBWGKA2RE2pDvEFrdzgbE?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Rejected(1796257613) (expected Rejected) |  |
| ✅ | #1 execute the rejected proposal (expects NotApproved) | 14466 | {"InstructionError":[0,{"Custom":6007}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/41gVxteC75AwQEChRmkcPXJa3KNCxo8ZtL6s5WJVSWWtkY5u16wEXus4t3sGf99XUDPxrEFe25hNbysUWGqydwEZ?cluster=devnet) |

## 15. fail-closed: calls the guard cannot interpret are rejected

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #2 unknown program (Memo) signed by the vault: create + customer approves | 45247 |  | [tx](https://explorer.solana.com/tx/3mWtVPwwBDS7WTr2WBseQD4oi9Qfz2GuirgKCLokiF8dKSQ6cgbfnKJfPjoNrPCUiYt3RfC8zB8Y8LvfRJp7ha64?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 31747 |  | [tx](https://explorer.solana.com/tx/4UtYPnTfdX8QmGNBg9RfTrcXzhtcKoGsxh48RCKx96vzbw82uX62ybzxnrPgZjPYrQKWMPTZdz8uqkAkFdvq1Trc?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1796257619) (expected Rejected) |  |
| ✅ | #3 vault calls the KOVA guard itself: create + customer approves | 47572 |  | [tx](https://explorer.solana.com/tx/55icAskvcsQvbxvx1b3gcao2xUp716uSynFCJPkdoTUSJiEQL4SYoa9yA1nud7jiPo13Tu3Qho3VKCKr59HQD6ER?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 34786 |  | [tx](https://explorer.solana.com/tx/3Ej5i6b3XHZ2aHTbii9A9Asa8QSuGP63FVZzcEYB7bGSqp2qJKhxQnF2kZ36bUYgjpqdGsNVP9TMHe8YJApd95NM?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1796257623) (expected Rejected) |  |
| ✅ | #4 vault calls Squads (votes on a proposal): create + customer approves | 54425 |  | [tx](https://explorer.solana.com/tx/4s5ePwTPiPU9YQJrgpRikgRY5zSJuoABav2Xgdi2E9ZLXvJCzr55HswpAA7WdKoQHdtYrdiWU4cjaz3vyak4pM3P?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 31845 |  | [tx](https://explorer.solana.com/tx/28pYNWXa5dbYqTrBAPe3TgCfiRGvwMWQMDtKe3JHSUrzQg432c75Bncw8R1eB6bmSX5q9Q1E15XnnqxpTjnwAryD?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1796257626) (expected Rejected) |  |

## 16. config: guard removal outside the exit path, spending limit (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 remove guard + threshold 1 (normal path): config tx + customer approves | 37220 |  | [tx](https://explorer.solana.com/tx/5JexdvLgVayowMKHK3d13GpUptij7PUB3iwzYm6979PvGYiSp9GvWFgZAiJsYDJ2GZ6HnofK7osgrRPH46hvwT99?cluster=devnet) |
| ✅ | #5 review on a guard-removal proposal (expects UseExitPath) | 17941 | {"InstructionError":[0,{"Custom":6013}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177d | [tx](https://explorer.solana.com/tx/5n2gLujwodknnTPXoryHC4GFJgZWhKC3DtWQhn1Gi6gNJ8J886emnnbkrPTCQb5SmxdirQ68zUHBddoamo4j7Fzx?cluster=devnet) |
| ✅ | #5 still Active, nothing executable |  | Active(1796257627) |  |
| ✅ | #6 add a 1 SOL spending limit (bypasses votes): config tx + customer approves | 38789 |  | [tx](https://explorer.solana.com/tx/3r5PxydMr31Lb7enpNZ6rA26F5Ct1mSfRgPamQVucWjgeN4TsVLaHTcv4MdaL2bUZXEn4PryrL9W13RJJ8pKFzAB?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 34481 |  | [tx](https://explorer.solana.com/tx/4KpjvtNvZ5mGFwupSAhQtc6PqPpMWt8LgbfSPx91khKLcvueyK1WCPetsgaHTb9DFbGJvQ1z53ipo8g5fQUQ86Yi?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Rejected(1796257633) (expected Rejected) |  |

## 17. execute without a guard review

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.01 SOL to A: create + customer approves | 49606 |  | [tx](https://explorer.solana.com/tx/3iuusVDr5BxxysWgrPiubLwGwuj7KgB6TpEanszN5cK4gPASi4DqCgyjJVnb7zEZDuZqFnG12aLDUkartzZyto2Q?cluster=devnet) |
| ✅ | #7 execute before review (no review record) | 6802 | {"InstructionError":[0,{"Custom":3012}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0xbc4 | [tx](https://explorer.solana.com/tx/4fQNYubEE5fp95PM2fc2K6GTRujE72Uq8xWtVrHtt5tKJTsmApMPjrYKGWJ1rMyieKESJCJK4tcLbt3RC35dyFoZ?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 32006 |  | [tx](https://explorer.solana.com/tx/n3rB8smbVh1eXKfZiByZPA4kaYGXH2v28KpjCbjphFaeVjxxMU9S4ZCu1jGBHq8UxKWWkX6EHyHSpYAyd2oqbhx?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1796257638) (expected Approved) |  |
| ✅ | #7 execute after review | 66976 |  | [tx](https://explorer.solana.com/tx/2bncXMgkjssbGegfm3J167843zyNytjAKZb3bPYgRxY38Jms8F94csNv6rhiqskp7oDTr9K71qigDVn4DMf2YnYC?cluster=devnet) |

## 18. proof misuse: other proposal, expired, too long-lived (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #8 pay 0.25 SOL to A (proposal X): create + customer approves | 49606 |  | [tx](https://explorer.solana.com/tx/4fdDexYJZ5CEu8podvVxxHMh3ULZH5rtUCsCNRTDE6aCNQpX5AUe7i7HCZXn1t3Q23grnmzWheKDpdSHR8TwwrBB?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 33506 |  | [tx](https://explorer.solana.com/tx/4LuTzveKahLx1NANk2TxbSFMWYyqSLQMZ8rqxBZgk5UVcJ168nPrRs6bMwaXzy7etrpp3iUfNy9XeAy4ogjrpkD?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1796257643) (expected Approved) |  |
| ✅ | #9 pay 0.25 SOL to A (proposal Y): create + customer approves | 48106 |  | [tx](https://explorer.solana.com/tx/5NnXeDtCKK2AVRdjEynivRyHvfpLpAMVBEBsxC9JQmByG3y813bkXMCEHhFCuR2dwtcao8ribrddPKR4Ba6ZmPpE?cluster=devnet) |
| ✅ | #9 guard review (anyone can call) | 32006 |  | [tx](https://explorer.solana.com/tx/2PdTpkPWKbN1nqEEYo5FRmKApWEmza4fibwstYd8dVZA9k3HWU6g941oHcQ1qcGx2SWkwPVuayHAiHiHHBd4xcBN?cluster=devnet) |
| ✅ | #9 proposal status after review |  | Approved(1796257646) (expected Approved) |  |
| ✅ | #9 execute with the proof issued for #8 | 24423 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/pSoDNgXZnneBhegqigWqjubHQEPaSG4vPoVAJ5m36GRjVmcYvCBWWbCcXRnRPqe7YZHm5xgJ2Qp3WfjZ94RL7pr?cluster=devnet) |
| ✅ | #9 execute with an expired proof | 20951 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/P79JkcXY2hienM2bkMtHKHzmPbi3DXKyKR8SyLAY5dwxRDocZ6dH6h6bMETULVmkfxtYQR6bFCieMemboDa9kWV?cluster=devnet) |
| ✅ | #9 execute with a proof valid for 1 h (max 10 min) | 20963 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/44JQRW9kaVTYYK3inRd7Y963qVDi1JDS6W1ohAwLopckw88H6M6xHq66MfmeEpXx3Uc8uBA2u3ULWd99ma7KqBE8?cluster=devnet) |
| ✅ | #9 execute with its own fresh proof | 46008 |  | [tx](https://explorer.solana.com/tx/TEeuKqeCeYLtuVAcbtQkupLDvR7K2ZK6LcSUUn17vkfkxkk5i6MdE4Rz4z9nNnjU7wkGpGdaYtSHxWPF8rMQG45?cluster=devnet) |

## 19. policy authority: only the customer, never below floors, tightening is instant

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | attacker key calls set_policy (expects has_one violation) | 5386 | {"InstructionError":[0,{"Custom":2001}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x7d1 | [tx](https://explorer.solana.com/tx/4bkZpTpE3J51DUigED2G6NuoKxsvyShJDCa8ZmNim99FLkAwed3aQh9NPbrYEMoBB8DAw8ub3Yziaucnvodfg2XU?cluster=devnet) |
| ✅ | attacker key calls request_exit | 5190 | {"InstructionError":[0,{"Custom":2001}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x7d1 | [tx](https://explorer.solana.com/tx/5jPSq7LYruwgCwp2ipVeWUDyQFxczMHiPfDDdobcnicnWPnLZnisDSWDTBUghzZPHtzeBRcDTwW9QNbCAfqqdAKG?cluster=devnet) |
| ✅ | customer sets delay 59 s (below the 60 s floor) | 5628 | {"InstructionError":[0,{"Custom":6001}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1771 | [tx](https://explorer.solana.com/tx/5q41Nzg5CXPW5sni9DmmueeiaVd3oRQqD73KixwzFacr9i6gpSCmNDFTPCjTzUbtN8DP7SQ1Bk8qftVscrNxvqfH?cluster=devnet) |
| ✅ | customer tightens the cap to 0.05 SOL / h (applies at once) | 7475 |  | [tx](https://explorer.solana.com/tx/4E9YQ8axxkMn31m9Dh11y2pNHo7oF9tSUpCejpWkQAdhTAHeJYZwSVE4tyr77WWE9UsTW1jjSv2UVCNgAdnKiT1w?cluster=devnet) |
| ✅ | #10 pay 0.06 SOL to A: create + customer approves | 51118 |  | [tx](https://explorer.solana.com/tx/2YGiRS1QvXL94n1oRyk2JUBYsWuAbp16RJJbUQnba5Xy3v18jFSQpwwdrHPdGRRSP8NCHZz7Hfup5fyL26TJU4dr?cluster=devnet) |
| ✅ | #10 guard review (anyone can call) | 35006 |  | [tx](https://explorer.solana.com/tx/46ngGNj6tnFJL79mBj2GUus4Xv9184vbRunZ5nPBkHJmyBuntenYmKfS6UaSCa88g8pUogxv3rEuzgNDVQne8S6Y?cluster=devnet) |
| ✅ | #10 proposal status after review |  | Approved(1796257664) (expected Approved) |  |
| ✅ | #10 execute right after tightening | 20979 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/2V6UMnPKncNbgi7DnR6TmPcDWPHzWbGBYF4npDAXwX6scVABHgZ7VkR8o2E8i3gw7PJENmRu6uRyKeufT3eY6T9t?cluster=devnet) |

## 20. Observe mode records instead of blocking (after the loosening delay)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer switches M-CAP to Observe (loosening, waits) | 8433 |  | [tx](https://explorer.solana.com/tx/5LYeXCxArv7yMetGTY5fna9tSj3yxVZd2MUUetBZX3xiurVYjyZ9S3w4XyzigAtSF4gx8thUXVe8NxQadVgt8q3e?cluster=devnet) |
| ✅ | #10 execute before the change applies | 21881 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/zTYo3S4uwpPYDu8yJ1nBp4RBVmFWKkUFfHq2jMZ3jgUpTikiKg5g8xdLkjVRjsMNSEK9CWjaztGM1yPMA5EnLHV?cluster=devnet) |
| ✅ | apply_policy (anyone) | 7264 |  | [tx](https://explorer.solana.com/tx/52tKvMgdPR5ZjtkoCDvrtomRhr3J5YBbrCMYBuMzhfT3HEgaJVvobcBpvKz18PfKZgnen7Hao5wQiEoda6p5LVpX?cluster=devnet) |
| ✅ | #10 execute in Observe mode (over cap, recorded) | 44080 |  | [tx](https://explorer.solana.com/tx/3TSzuSNVrmcK9VAz8NajVtB9tstELDkD8Y3fGK9aVHbLWHWL57bgssrUDYkoyfsr5eoWyoHhibxBvZs8ReTfgVYV?cluster=devnet) |
| ✅ | payment went through; the over-cap reason is recorded in the event |  | 0.060 SOL |  |

## 21. an exit request can be cancelled

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 exit: guard out, customer back 1-of-1: config tx + customer approves | 41166 |  | [tx](https://explorer.solana.com/tx/5BhwETPJtVVDyR6sHgqV98TNVGr8t7dvmFL8D39AoeNtrjJeg5q3SEENeV9VP8uJXcH8d5K7LScir5FHgMtLgCyW?cluster=devnet) |
| ✅ | customer request_exit | 7331 |  | [tx](https://explorer.solana.com/tx/4YMXjkoVU2Zhe5rW3UgsgYYjDEGqYPZJc6YEvp58ximkgNuyyY6AZkE17eTg9dAE4tBmRaboHqvWFSv6MWC1U6qW?cluster=devnet) |
| ✅ | second request_exit (expects ExitAlreadyRequested) | 5354 | {"InstructionError":[0,{"Custom":6010}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177a | [tx](https://explorer.solana.com/tx/5ywkFfHSYFjBohdZWFo8o4Y9wQL23mwrjofLDMGg3dfjQwN4njfo6LRKWyiUMAFNBkTEyArLXCrz3J4q2HbCFmn5?cluster=devnet) |
| ✅ | customer cancel_exit | 7122 |  | [tx](https://explorer.solana.com/tx/26gmVK49v9QeLa2bZhRVhkZMKtJPasfSEbWjycqgVgUmFB7GCHob7A314r78EDpKL2Mv9i6h69uqgNcxQeWe54yR?cluster=devnet) |
| ✅ | #11 exit after cancel (expects ExitNotReady) | 9650 | {"InstructionError":[0,{"Custom":6011}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/2ufkdCeAqF98FF2nfkQyLkqaLpuoXVjyvPjspFSNu2uMsXPr3p7Y1WkD8ZQdPAHSr9rb7HSddeEgvoRGtSzTq1xK?cluster=devnet) |
