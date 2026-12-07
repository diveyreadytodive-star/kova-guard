# Step Finance: treasury stake-authority takeover (2026-01-31 to 2026-02-02, ~261,932 SOL)

Collected 2026-11-26 from public RPC (`getTransaction` jsonParsed and `getSignaturesForAddress`). It was read-only.
- `tx/<sig>.json` is the raw RPC response.
- `tx/address_sigs/` holds the signature history of the stake account `6G53...`, the attacker `LEP1...` and the treasury key `3KNZ...`.

Sources:
- [R] https://alpha.rekt.news/step-finance-rekt. It gives the attacker wallet, the unstake and withdraw signatures, and the secondary wallet.
- [RPC] Means found by me on-chain, starting from [R].
- Not fetched: https://x.com/StepFinance_/status/2018379876642804213 (X returns HTTP 402 to unauthenticated fetch) and the CertiK alert (on X). Rekt quotes CertiK as saying "stake authorization was moved to a fresh wallet". The on-chain data below confirms that.

## Key transactions (all raw JSON saved, all confirmed by tx data)

| Time (UTC) | Signature | Signer(s) | Decoded | Source |
|---|---|---|---|---|
| 2026-01-15 13:02:44 | `64hnja6HQ3NYtjjZJVm1tvgVHwq55YGGp78otJSsC4edPmq1ChnbYmH9K6WQnWyiwsnGUQom2KJ78EuqrKPeZCR2` | `3KNZ9i1dLNNqpBTKEkTgUQs6TNCd3bzuy6HwfoXACaRs`, `6G53...` | Context, legitimate. createAccount `6G53` + stake.split of 261,227.81 SOL from `J8Yw1v9xbU1hMgvM4sj2KxexNP7LieSh88CXCqKPKCbh` into `6G53`, then a Marinade (`MarBmsSgKXdrN1egZf5sqe1TMai9K1rChYNDJgjq7aD`) deposit of the J8Yw remainder. This shows 3KNZ was staker and withdrawer of the treasury stake. | RPC |
| **2026-01-31 03:55:16** | **`2w8sgATZwcmRMHEsG3nutmZJrskVkp74LAwTTEyxSMBJhnZ7Ux4ticeYAYnTb6K44m1XYziPvqonSkZeukAAFadZ`** | `3KNZ...` only | **[0] stake.authorize Staker: 3KNZ -> `LEP1uHXcWbFEPwQgkeFzdhW2ykgZY6e9Dz8Yro6SdNu` on stake account `6G53KAWtQnZSSN6HUxnBs3yYsK1aCuJRbrcPbWGY71LL`. [1] stake.authorize Withdrawer: 3KNZ -> LEP1 on the same account.** This is the malicious takeover. There are no other instructions and no balance change except the fee. | RPC |
| 2026-01-31 03:56:11 | `dFdpigmsi27P5iiesAxWsy2GuuwjpeNKEQ9YorgCBvk2GxMeDYqvhtWmrXjik1J9N3WvBRY7nfcJjGUZrp8nyEU` | 3KNZ | system.transfer 0.1 SOL 3KNZ -> LEP1 (gas funding the attacker wallet from the compromised key) | RPC |
| 2026-01-31 03:56:50 | `2NJ7DJERyTpFrT4ZQKC4c92r1RNkcFgLmVEaoYJHuj5yuKJU4rhm4HstgrcZcKCPsT8U6GUWbzK1txrGQTKpPbWG` | 3KNZ | system.transfer 0.1 SOL 3KNZ -> LEP1 | RPC |
| 2026-01-31 08:20:38 | `5EeXqPQci3ZnbFGWPJf622cLqLGnMuNcAr1rDGCizKRFt9owawCzovNpBC4xNh7A4a5p7Qkvsg8nPaYmw3MiYCvF` | LEP1 | stake.deactivate `6G53` (stakeAuthority = LEP1). This is the "unstake". | R |
| 2026-01-31 13:50:43 | `oqzT3fHa7pQWRnEtaSiL6Pwaq2qhzD1j73aVzwVwAPhqfxZ1oqMtJgyzz5SUGnAPvBz32Fwxc47S66upKirmWV6` | `A8p4uL7A7GBUPXs277ooaE8z1yQfNjVqTm2yTpXebjLm` | 0.01 SOL to LEP1 from an unknown third party | RPC |
| 2026-02-01 05:57:04 / 06:27:11 | `5s4YZ5uqcKBYSokaaYksvpGnaaMB55Yyy3CH3DhqHkG521YFX2YN2t5Vrs4Wo6pSU5S9Y55HPHtHBRjJLFaBG2Up`, `5jrVXhVVUpihXVqjmuUCxh34qjiP8zgD1G6rhNQVGk2bcxgrg5RtstNnGrCrw8q9JHA6JpiRR8c36bTLwBZuYnZ` | `653pnYtpZGMvFytHWsF6yB1DpjBRgHBjswg3pnPfmpsG` | 1-lamport pings to LEP1 and 6G53 (third party, likely address-poisoning or tagging noise) | RPC |
| **2026-02-02 00:59:13** | **`4Ly35PsVTBNPVibpDRww6FC43pU5Tuw6UtaKECzcLKXtWTPyyvw1dw8LoNRLBDMgQUP81nN69mhiAEDJvzL8X317`** | LEP1 | **stake.withdraw 261,932.409943347 SOL `6G53` -> LEP1 (withdrawAuthority = LEP1)** | R |
| 2026-02-02 01:14:49 | `29mbdLjFCxy9YKyKTWFjfx4Zu3sZwjsTauDnTk1SJSEStm2hTuFjtEkZfQgEUrNd1DajaVSPZ2YDDxpJE1FX3yb5` | LEP1 | system.transfer 261,932.6198 SOL LEP1 -> `7raxiejD8hDUH1wyYWFDPrEuHiLUjJ4RiZi2z1u2udNh` | RPC (7rax address from R) |

Numbers:
- The stake account balance before withdrawal was 261,854.49 SOL on 2026-02-01, matching Rekt's "261,854 unstaked".
- 261,932.41 SOL was withdrawn after epoch rewards, matching Rekt's "261,932".

Explorer links:
- `https://solscan.io/tx/<sig>` for each signature.
- Accounts: https://solscan.io/account/LEP1uHXcWbFEPwQgkeFzdhW2ykgZY6e9Dz8Yro6SdNu , https://solscan.io/account/6G53KAWtQnZSSN6HUxnBs3yYsK1aCuJRbrcPbWGY71LL , https://solscan.io/account/3KNZ9i1dLNNqpBTKEkTgUQs6TNCd3bzuy6HwfoXACaRs , https://solscan.io/account/7raxiejD8hDUH1wyYWFDPrEuHiLUjJ4RiZi2z1u2udNh

## Addresses

| Address | Role | Source | Confidence |
|---|---|---|---|
| `3KNZ9i1dLNNqpBTKEkTgUQs6TNCd3bzuy6HwfoXACaRs` | Step treasury key: original staker and withdrawer of 6G53, signer of the authorize tx | RPC | Confirmed as the authority. "Step treasury, compromised exec device key" is an inference that matches Step's statement. |
| `6G53KAWtQnZSSN6HUxnBs3yYsK1aCuJRbrcPbWGY71LL` | victim treasury stake account | RPC | confirmed |
| `LEP1uHXcWbFEPwQgkeFzdhW2ykgZY6e9Dz8Yro6SdNu` | attacker, new staker and withdrawer | R | confirmed |
| `7raxiejD8hDUH1wyYWFDPrEuHiLUjJ4RiZi2z1u2udNh` | secondary attacker wallet (holds the funds) | R | confirmed as recipient |
| `J8Yw1v9xbU1hMgvM4sj2KxexNP7LieSh88CXCqKPKCbh` | parent stake account (context) | RPC | confirmed |

## Observations and gaps

- **The pattern differs from Kiln.** The takeover tx contains only 2 `authorize` instructions (Staker and Withdrawer) signed by the single treasury key. Nothing was hidden inside a benign op. This is consistent with direct key or device compromise rather than a tampered payload.
- `3KNZ...` stays very active after 03:55 UTC on 01-31: hundreds of txs on 01-31 04:07 to 08:27 and on 02-01 to 02-02. I decoded two samples:
  - `5TqT4ab32nJWCinGjHDkkkNSDnJjUkSzrPQeoth4NguqdP2GpNh74fyn438MZB8T8DjDjrsCtfaDoHtHafW5aei3`
  - `57smSttPghpLMmbHFm6KkpTQ3KNerT8mNfWCNJPzFyzDWtseaXTDs5iMjopxbmonW6nuteLcyts9eYcTtHWcxfwD`
- Those samples are position unwinds on DefiTuna (`tuna4uSQZncNeeiAMKbstuxA9CUkHH6HmC64wgmnogD`) and Fusion, with proceeds staying in 3KNZ's own token accounts.
- I could not determine whether the attacker or Step's response team did those unwinds, so they are **not** saved as evidence. Their raw JSON is only in the scratchpad.
- The CertiK alert and the Step X post text were not retrieved, because X blocks unauthenticated fetch.
- Other Step wallets ("fee wallets" per Rekt) were not identified.
