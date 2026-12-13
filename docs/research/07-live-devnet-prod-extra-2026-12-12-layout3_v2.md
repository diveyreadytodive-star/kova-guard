# KOVA live scenes — devnet extra cases (둘째 프로그램, 운영 하한)

chain: devnet · steps 69 · pass 69 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ

- [14. hidden instruction bundled with a normal payment] multisig 39piAjzsYWmdX8GuN8Lx1drLSAkmZtN6auzN4TrNX9NW / vault 6hGPaqccQKAGGysrTbzKCHhzA2dxJ2V95Qtg3jGGB6Fw / guard PDA 9RW4KP93vD33wBkAkpm83BQd32kXSRNWF1V2Taq4Tgdn
- [21. an exit request can be cancelled] devnet: 86401 초 대기를 생략하고 다음 단계로 갔다
- [reclaim 1. close the review records of finished proposals (rent back to the payer)] reclaim: 7 records closed, rent 5443550 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim: config + book rent 0 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim total: payer 18361781740 → 18364489715 lamports (+2707975 lamports, fees included)

## 13. install is refused unless the guard is really required

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig: customer also has Execute (could run proposals alone) | 17188 |  | [tx](https://explorer.solana.com/tx/2Pxmx88VBNasvQENNCXgjNHKBj8WfPC8tW29b1k5c2HjTdASPNJSjKxJz9JrNrPMKCvMUuvZ7jMCjnRcnfoxr5xo?cluster=devnet) |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 20521 | {"InstructionError":[0,{"Custom":6000}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/4nSWqPdBKvLoohgJqQvkJQetWcEdVJ8GyMXwiuFVarU6r6EH8myBeKd12xjBDunfPvP23WiVraEN9wDy5tgL8enx?cluster=devnet) |
| ✅ | Squads multisig: threshold 1 (customer alone reaches it) | 17188 |  | [tx](https://explorer.solana.com/tx/3kVjhLEkwSUTry1D74gDhs2h2hYsMQto3Kj8WQZFwhh1QhjVVHchFsTSts7eEMuExL5rASwntSxZKEgRkUW6dLJt?cluster=devnet) |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 34087 | {"InstructionError":[0,{"Custom":6000}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/8gkYF8Vf1FZ9nEs4P7vpooXso32pCMVPUeX9gk3B4RynjZqFKbDDHygKQ96FQR1pJcwsdpb2u3P5TxP47zHtvTK?cluster=devnet) |

## 14. hidden instruction bundled with a normal payment

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  | [tx](https://explorer.solana.com/tx/5cYgc1fBZumMqqGvX6Z7iJecPbUybEBuNivuQUySthXrjHaYJyDpSL9fkTxgrbuN5rMGdPXtWZPLmpkineHx6oGy?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 29078 |  | [tx](https://explorer.solana.com/tx/D6mKWBLarJPokTunRYdWAS8hBtxKsR3ZPC95bkbunHrhKxFCSaYW7UvFhtMA5dDaKBJisZR77kc9tsCbmvPCviL?cluster=devnet) |
| ✅ | #1 pay 0.01 SOL + stake Authorize in one proposal: create + customer approves | 47278 |  | [tx](https://explorer.solana.com/tx/2uJVP8JmTBAHFzaegHpPmpB8YfKY3meYn1gqWbQ4QTZWgVS6bvPpqLaRF3JVY2Vhyvi9dwyEDZogrWyk6c6xcLJx?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 40202 |  | [tx](https://explorer.solana.com/tx/2etwtiEQUDtT9CshxjrWUN1QZdWWcLN1pN8gdJQhpcsrPNLsbQkjY74AqoLpGa5HtwDDczyRsjZv6amZGjgsvqj1?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Rejected(1797074245) (expected Rejected) |  |
| ✅ | #1 execute the rejected proposal (expects NotApproved) | 19747 | {"InstructionError":[0,{"Custom":6007}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/58b8f4gceaKkikBxRnxQUBALeGKBG9iPFtNS4gcaZRreAoXk56BLAMNjZBWkpXQqFpSkQcSt8z7h9fPgQ6HL1s5i?cluster=devnet) |

## 15. fail-closed: calls the guard cannot interpret are rejected

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #2 unknown program (Memo) signed by the vault: create + customer approves | 45427 |  | [tx](https://explorer.solana.com/tx/5NyWPNNnmi962K46yP7DNiuZFepngkvu2wMKrVjP9pUoPKiZaezuk8kjav6bRUDifNnNigLJ5FR7i9VFrcP7XiFC?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 40832 |  | [tx](https://explorer.solana.com/tx/2xgreerLdMBvDKSXTn2LfS9yv4CjG2WobMuEtNV8ebp67pKsv6UDKnVSUxoWnUMSywTHoBSgynp2qXQNbrAqSzKc?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1797074249) (expected Rejected) |  |
| ✅ | #3 vault calls the KOVA guard itself: create + customer approves | 51577 |  | [tx](https://explorer.solana.com/tx/fhEbenc4fVAo7ptovFzcqy21vdEnvSPKLxD5EWGm8kLQWNfRmaDthdpKJZNmNhsbRnCJ6NeSfPKQutuS5jVYfUy?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 39417 |  | [tx](https://explorer.solana.com/tx/35Ui8AzCLSJZWVg1EKT9zCgv8xSCUvphzJcSKPcMkX66HtU8QCsUXbdctWDh7YyPNYTqBAD169hBvdSELq1yrLWV?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1797074253) (expected Rejected) |  |
| ✅ | #4 vault calls Squads (votes on a proposal): create + customer approves | 51605 |  | [tx](https://explorer.solana.com/tx/3YzR8gbT1BD6gMpEca1V82FXimpkAbjN3iMBNwAFy8tFjU2nEjkMigcPZMwUWLSt5ivDc73obxNws2cqVcNDujFs?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 39422 |  | [tx](https://explorer.solana.com/tx/4Qjf5XVEkwXcjtokCWDe9qnVDV1Vsh9kfwCi7rVmipCHW2adu4qzQrgq5vu7CfJD9g6hJxRMbS4U35gzmYntxVsa?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1797074256) (expected Rejected) |  |

## 16. config: guard removal outside the exit path, spending limit (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 remove guard + threshold 1 (normal path): config tx + customer approves | 38900 |  | [tx](https://explorer.solana.com/tx/3ckHzUdRvFxdfNqK35tYTDxkYMfqF3FFyQt8nCT8J2R8oBqK8aMPi6nqPnuQjKKBsFzqBuvDD4zWXVsuKas3WNTB?cluster=devnet) |
| ✅ | #5 review on a guard-removal proposal (expects UseExitPath) | 18936 | {"InstructionError":[0,{"Custom":6013}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177d | [tx](https://explorer.solana.com/tx/5YqirUkfTrDH8Qx75tykX49fvMALykGoCRg8H5jvZwnF8psWEfG18opeWpMMJCqvi9QmPCbQ45fG6vY2rvxFUdtx?cluster=devnet) |
| ✅ | #5 still Active, nothing executable |  | Active(1797074258) |  |
| ✅ | #6 add a 1 SOL spending limit (bypasses votes): config tx + customer approves | 38969 |  | [tx](https://explorer.solana.com/tx/57Vuwvbm8aGRc34zDfpKRGdpJnw6kr4c5JmFscvegLjUgvNfrMcZvdAYfoigYXjkScEye3XTTgzHATpozA3kXC1Q?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 40658 |  | [tx](https://explorer.solana.com/tx/4VwhkVZMRNMQHapHx6j3wCXQu7f3BfQcTiNY6zYiFdzGa9mWnWuoBsTMHn1QtofwcUg5kLMoAQskcTzdZrgfoVDm?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Rejected(1797074263) (expected Rejected) |  |

## 17. execute without a guard review

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.01 SOL to A: create + customer approves | 43786 |  | [tx](https://explorer.solana.com/tx/43gQC2xUTyYexaWhahCJJ1E1g2DMaEN2yQbYVAGRFXojoMMo91JD2gpxcYktxC6cY3rqSXxr3vZsDkLu2Q7H3nQt?cluster=devnet) |
| ✅ | #7 execute before review (no review record) | 9760 | {"InstructionError":[0,{"Custom":3012}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0xbc4 | [tx](https://explorer.solana.com/tx/5aa9ca4uKJ3baVMmQdYnJPpPfHwjcWaXC2RdFQ4yMYwACZ9HJH59p2192nDbktvNk8w4HW8q2SUn4aXJd2ApVRwv?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 44219 |  | [tx](https://explorer.solana.com/tx/ybC9Y5mAm4LDAGS1h5oCRJWAY3pzq83zVzP1mpGzdG6g7Tsa3SLqoKPQoxk4hj5pmeafF57pHyvusXHD5H6kQpS?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1797074271) (expected Approved) |  |
| ✅ | #7 execute after review | 80247 |  | [tx](https://explorer.solana.com/tx/9rBZM1TTZyoHRYZoScorbBbpTGjX8uQCXSWZHADoyhdsbxFLvPizPfKoeuth3kNyXW1Yya42eRCrJnYjSDs6coB?cluster=devnet) |

## 18. proof misuse: other proposal, expired, too long-lived (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #8 pay 0.25 SOL to A (proposal X): create + customer approves | 48286 |  | [tx](https://explorer.solana.com/tx/2jUqxvm7HsrYtN2oVQT1ZGM7Uusbvfr5zhDhDKgUzz9PCcsZ2iDg4QbZEuoAdxw8gebqMxRGWvL1jH8r9FuMiXcy?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 41219 |  | [tx](https://explorer.solana.com/tx/5Ji1NPpmUb73ypGi2QBktQo8AacSoffRUKZ44TtmNAjYiqQuAkCfNVFJfKkBDv2qXuCSyz5h4ZzfzkkNW4FTLhkB?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1797074277) (expected Approved) |  |
| ✅ | #9 pay 0.25 SOL to A (proposal Y): create + customer approves | 49786 |  | [tx](https://explorer.solana.com/tx/4oqufbrfWCLckxwZFeiv4E4pHYjPP1CzWCo42M3jCVx6LrwYV8uvSbgrRfDBBPzQiwEibrfQjTQvc8qXnUp1gYDx?cluster=devnet) |
| ✅ | #9 guard review (anyone can call) | 44219 |  | [tx](https://explorer.solana.com/tx/4JjKkJvqAdG3QgEVsHpoR4yfQdNC2cwAHuCpFaTRsGUhkj4TWFgvNMYvxT9vY1w2HUto8crBEe3r5RnG8zFha4VU?cluster=devnet) |
| ✅ | #9 proposal status after review |  | Approved(1797074282) (expected Approved) |  |
| ✅ | #9 execute with the proof issued for #8 | 48551 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/4aCQfn4h4uMUJv56xjtsaDfLnA69ZqJ3SVe7z8g36Ak5eY7Jj3uVbC23emgcY9FBHehirXi2emN2MSjrm8uDPzt5?cluster=devnet) |
| ✅ | #9 execute with an expired proof | 44820 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/2N9LYbUt6u3trxABHQjpXRgQxBY5oXmvL62KJsyWEoYDjpnpEddEqiyZLh16ugYixq2NrubFRDt7XbXc1iY1PSio?cluster=devnet) |
| ✅ | #9 execute with a proof valid for 1 h (max 10 min) | 44833 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/5dNxSN1NziY7Ky2edt5syj2dCxSLJbytLJBbHzMi8htHa2F4XwiGe7f1GJxuaTWLoeFcCrxMLdu57CNFJU8bDRmE?cluster=devnet) |
| ✅ | #9 execute with its own fresh proof | 70850 |  | [tx](https://explorer.solana.com/tx/3DkwP84dh6hwPyNGyPSr9F2UMkxsjK2qVkkMiq2xEffdQ1QBAEiWChtjSa4wDXgz12ULQeG2wSD6EPogCiJmAP7L?cluster=devnet) |

## 19. policy authority: only the customer, never below floors, tightening is instant

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | attacker key calls set_policy (expects has_one violation) | 8086 | {"InstructionError":[0,{"Custom":2001}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x7d1 | [tx](https://explorer.solana.com/tx/2uZNEs8oDGLiNLdcPUZVEFQddbvgABdATUTgm61Bs5FY8zU62UqnFCrguTJ8hExWkksVe62mpiYCmb79vHXgPoGG?cluster=devnet) |
| ✅ | attacker key calls request_exit (not a customer member; expects NotCustomer) | 11329 | {"InstructionError":[0,{"Custom":6014}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177e | [tx](https://explorer.solana.com/tx/3MyXMBwSF1jt9fPAxgarQ4jGATZjgjFSwexvkd61rcYc544mxBYiiwRYhQAmKdV8SUGhCURJhYm2YhdgBnVgobDf?cluster=devnet) |
| ✅ | customer sets delay 59 s (below the 60 s floor) | 8654 | {"InstructionError":[0,{"Custom":6001}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1771 | [tx](https://explorer.solana.com/tx/2p89XwLavgCT68LZChog1YmorVWueaFrafLVN7B51uxzja7JgGU2nskbHLRwmm6vkui789B5K3LTW9wE2bPeQk6v?cluster=devnet) |
| ✅ | customer tightens the cap to 0.05 SOL / h (applies at once) | 14693 |  | [tx](https://explorer.solana.com/tx/2ZNfkbbLNMNiNiopnWynTe6kPLTxkUCJ36PcWqYEggybPG92Yy4paqsAH8J2pNTLGfUT538ndGv4N6ggFQrWHtUE?cluster=devnet) |
| ✅ | #10 pay 0.06 SOL to A: create + customer approves | 46798 |  | [tx](https://explorer.solana.com/tx/42rt6RkNxjs8nC5SoLWMsL6PhkgcyEP4QWwncensfYp4inDVprbLTs2eL9jaQFMi5gs7WPTCugDKKjBDPfBX7Jzn?cluster=devnet) |
| ✅ | #10 guard review (anyone can call) | 54719 |  | [tx](https://explorer.solana.com/tx/2PPo6ywTq43NGcvmUxtWtybhkjmiijQEsS6ETQpGXYUEeDob8UsLUJpCp44ACev6ch7ZUGroGanUZR5Fd5zCvXvp?cluster=devnet) |
| ✅ | #10 proposal status after review |  | Approved(1797074299) (expected Approved) |  |
| ✅ | #10 execute right after tightening | 45497 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/NvUJJSC129BnsnxQTGsZXsySwyt7rUSCK95tKbukdW8QNBv9zyVpT4FKkZrLsj7QBiAKrwRHX4RiPamj4PTmwGE?cluster=devnet) |

## 20. Observe mode records instead of blocking (after the loosening delay)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer switches M-CAP to Observe (loosening, waits) | 15264 |  | [tx](https://explorer.solana.com/tx/2rehvUpA2mhVUWR2ehjFqJCqk3YARR67DfRNnPtri8UzYtVdCfYzCcyTwqSjAe4tgsX8BzhLstYM7jUvkL3ij59C?cluster=devnet) |
| ✅ | #10 execute before the change applies | 47385 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/4winRW45fYmawoSAzKmTJERU6eNU4wQKbxqCy1gdg1UwghxA8UH3sh8s4XDqKaDNUc92GbEKySvPxut1ApHjev9Q?cluster=devnet) |
| ✅ | pending loosening eta is at least the exit delay (86400 s) after the request |  | eta 1797160702 = request + 86397 s, expires 1797247102 |  |
| ✅ | apply_policy before the eta (expects HoldNotElapsed) | 8123 | {"InstructionError":[0,{"Custom":6009}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x1779 | [tx](https://explorer.solana.com/tx/5XVSRpzihEYZbRqk16C9TUfqy4jfyhU3iub8mz5LugBwUU2zQgNKztXtyokbw4q8cxdQswi5avBte3pfR4dtuPBX?cluster=devnet) |
| ✅ | #10 execute again, change not applied yet (cap still blocks) | 47385 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/mvTYS7EYwQhUA9FgmbRLKdUgeukpaT7uJtSLcUsuAk2991SijaGxN38ptySxL26Q4xZi8eQVxjgaemRanuZAvz4?cluster=devnet) |
| ✅ | nothing paid while the loosening waits |  | 0.000 SOL |  |

## 21. an exit request can be cancelled

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 exit: guard out, customer back 1-of-1: config tx + customer approves | 41346 |  | [tx](https://explorer.solana.com/tx/4YbhfeKkX87ynVHihKBMhAVfKxRgCVw8HesxnPYV5Tx4jGtoRN8Uz6RGKDrPsuY5S8zjY3DRHNe5uJpjzX9rxxf7?cluster=devnet) |
| ✅ | customer request_exit | 18764 |  | [tx](https://explorer.solana.com/tx/3wYvQhnQGwyesjF7oPSge6Mhqy3KkNRYC1gX2nArb1bHGxNQ6ZpG77egN3L81BHUELhS3uUowpGj5SPP4BCyLrDG?cluster=devnet) |
| ✅ | second request_exit (expects ExitAlreadyRequested) | 12034 | {"InstructionError":[0,{"Custom":6010}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177a | [tx](https://explorer.solana.com/tx/5s6y8jXTqmrKWzWNkoZV4DUXJTED21rgSHnWn4vreeUsFzkg6FRywsaTCEXgRRP2pttwbZQUshwRobrr9TDTLbMc?cluster=devnet) |
| ✅ | customer cancel_exit | 18407 |  | [tx](https://explorer.solana.com/tx/5xsBr1AawWGX51iPVBPyW4V1ayrFPK2GWKePwoomu3ig6twhszAvqYANzVtdoHZc8BQC2Jsie3XV6WZQ3uGDUNb7?cluster=devnet) |
| ✅ | #11 exit after cancel (expects ExitNotReady) | 12498 | {"InstructionError":[0,{"Custom":6011}]} Program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/3GkY5NT8xqSZtAVuGEeUEoVP4cMcwpsgoaoJ3sraKsGEf45QGPkz6vkqmxaNHXN4752sXvRMU7zBRzRcMi38N93x?cluster=devnet) |

## reclaim. the customers take the vault SOL back to the payer (normal paths only)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #12 39piAj… return 0.049 SOL to the payer: create + customer approves | 43798 |  | [tx](https://explorer.solana.com/tx/4Fj9egE19WFACx3kCLh5vaWZrwEnrXb3omU13PP4GbPAtH7ah3A1x9ALH1b1WtKvqC6g6Wz8axG4LZeE4Fh1eioN?cluster=devnet) |
| ✅ | (observed) #12 guard review | 43107 | landed  | [tx](https://explorer.solana.com/tx/23boe64611SP2vukCUWm8j5wUvs5H5b6XoWVF9jGZbAbTkbo1poe6v5gcThehMyj7Kx1Uf3gfziy6KfTmdmJ6ABn?cluster=devnet) |
| ✅ | (observed) #12 guard execute | 46969 | landed kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/5xPt57D7h9GFjbQR9zv5HvaWwedC47ZjQAgxWBBxrxSv2BQQ1pYL1hL8UBVsvSwq2kaPhpBtp5R6WZkpgZMNcPPf?cluster=devnet) |

## reclaim 1. close the review records of finished proposals (rent back to the payer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) Arfi1s… #1 (Rejected(1797074245)) close_record | 14641 | landed  | [tx](https://explorer.solana.com/tx/32SEN7rG7oKMPn84USQrojdiogoeWz7RA2EqReXpuJjqaFGJvQ3vhY6g4tNSqfWvVvui4xpyx1QkbjMWcz1Ry1zS?cluster=devnet) |
| ✅ | (observed) Arfi1s… #2 (Rejected(1797074249)) close_record | 14641 | landed  | [tx](https://explorer.solana.com/tx/zvfiKW8tMJoLnf91Fo3ax2JvuKkkxhcowpx5qwzteSw8opLrgTa83f85Lx31WABoi7UsD81w4jJPZS2feuoN9Xr?cluster=devnet) |
| ✅ | (observed) Arfi1s… #3 (Rejected(1797074253)) close_record | 20641 | landed  | [tx](https://explorer.solana.com/tx/hoQwLxPsaXfY7pHEByGNto4DKtimUaoipQFwZVKMR5QN3axNRNkiHmyKVTNycG9sEANmfnHHw8KnpTXAg8mud2z?cluster=devnet) |
| ✅ | (observed) Arfi1s… #4 (Rejected(1797074256)) close_record | 22141 | landed  | [tx](https://explorer.solana.com/tx/2Ypt4rnWRPkHcXWYnLjFzDZpUvRcpDSZPTCzPn89eNhBB51RkQ8KJFwDkvDRCsvBfVsvjSdTj6QKJFbnBEr3q97B?cluster=devnet) |
| ✅ | (observed) Arfi1s… #6 (Rejected(1797074263)) close_record | 14641 | landed  | [tx](https://explorer.solana.com/tx/ZcKFV1AoXUApxnYnat4uUFX8atbJvskS5jEW9XAD4hybpdefs5NVjwwE3kLcHSpJMi6T56pC79af2uNT6RtnTJE?cluster=devnet) |
| ✅ | (observed) Arfi1s… #7 (Executed(1797074272)) close_record | 14600 | landed  | [tx](https://explorer.solana.com/tx/jKhULEgciC3QMPjZY7eYeK3M4bUJ7GQzy3oHUgdVGqktSoeaoBWz4btX4UnKHtXxSYt5KGbREW361sqbMSd3q5s?cluster=devnet) |
| ✅ | (observed) Arfi1s… #9 (Executed(1797074290)) close_record | 17600 | landed  | [tx](https://explorer.solana.com/tx/25gycB7QMRAtxaCA1qk3iKhFKFsi7pHQmJNNoWs5oGJ5xsoMEgZMBhpY5WtAZxxgNyhg5PuLc3x39rRAYNEHKm67?cluster=devnet) |
