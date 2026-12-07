# SwissBorg / Kiln: hidden stake `Authorize` in an unstake tx (signed 2025-08-31, drained 2025-09-08)

Collected 2026-11-26 from public RPC `https://api.mainnet-beta.solana.com` (`getTransaction`, `jsonParsed`, `maxSupportedTransactionVersion:0`). It was read-only: no wallets, no signing.
- `tx/<signature>.json` is the raw RPC response.
- `tx/address_sigs/sigs_<address>.json` is the `getSignaturesForAddress` output (limit 1000) for the attacker and the 8 victim stake accounts.

Sources:
- [K] https://www.kiln.fi/post/re-enablement-of-kiln-services-and-security-incident-information. It gives no signatures or addresses, only the narrative: a malicious tx was returned "in addition to the expected deactivate stake", and it changed withdraw authority.
- [R] https://rekt.news/swissborg-rekt. It gives the signatures and addresses below.
- [RPC] Means discovered by me from on-chain data, starting from the [R] identifiers.

Explorer links use the form `https://solscan.io/tx/<sig>` and `https://solscan.io/account/<addr>`.

## 1. The malicious "unstake" transaction (core evidence)

| Field | Value |
|---|---|
| Signature | `5DCPDEVrnVdM4jHgxYGtuuzvSubg15sSpkBCxexfuApRAfXEmNfokiTyj6bxE52QNGVbPnwm9L3YzcEoMHHEpLV` [R] |
| Explorer | https://solscan.io/tx/5DCPDEVrnVdM4jHgxYGtuuzvSubg15sSpkBCxexfuApRAfXEmNfokiTyj6bxE52QNGVbPnwm9L3YzcEoMHHEpLV |
| Raw JSON | saved |
| Slot / time | 363705172 / 2025-08-31T09:55:37Z |
| Status | success, fee 10000 lamports, legacy message |
| Signers | `4fgh4YxwKecvwV19ZjVA4T5VKM6bj96aGYU6LNN7KJx7` (victim stake+withdraw authority, i.e. the custody key), `6WwYZH8zdqF7kELtRfo1yAnvD1wvXwTg4m1jBhUCqC68` (nonce authority) |
| Confidence | confirmed by tx data |

Decoded instruction list, in order:

| # | Program.instruction | Stake account | Authority type | Old authority (signer) | New authority |
|---|---|---|---|---|---|
| 0 | system.advanceNonce (nonce acct `6oqEpPJTomXRs71zpRAky3CYgrBQDPqubkyPLbcQYMcp`) | - | - | `6WwYZH8z...` | - |
| 1 | **stake.deactivate** (the "expected" op) | `5gq8FVBDbK3Monwqd19r9sE8bzMtUKGGxJf1AepgsoZX` | - | `4fgh4Yxw...` | - |
| 2 | **stake.authorize** | `DXxU84PWxpmToqW5GSZB5X7ucZt6gmdwkBi6ioP2fdXX` | Withdrawer | `4fgh4Yxw...` | `TYFWG3hvvxWMs2KXEk8cDuJCsXEyKs65eeqpD9P4mK1` |
| 3 | **stake.authorize** | `9kHJ9Qn9xwRjXZx6zQqNSo53tzC9wXjfLZJNJCECR3CV` | Withdrawer | `4fgh4Yxw...` | `TYFWG3hv...` |
| 4 | **stake.authorize** | `GvyfmShUFnFpgzP63ruVzHb4dVSp4X7SMzznKdUNfYD5` | Withdrawer | `4fgh4Yxw...` | `TYFWG3hv...` |
| 5 | **stake.authorize** | `77oy5fSKLHc1VHn3No8bxP1G8TqGKF2USZcAoL2tb7SY` | Withdrawer | `4fgh4Yxw...` | `TYFWG3hv...` |
| 6 | **stake.authorize** | `ALpwKn1RskbkkPcJQb157P57gxyt82WcHB4EhXActPcZ` | Withdrawer | `4fgh4Yxw...` | `TYFWG3hv...` |
| 7 | **stake.authorize** | `5mh69Tx22Z574fo6QxgBe7aE5mTxHpSPDmfikjRQe534` | Withdrawer | `4fgh4Yxw...` | `TYFWG3hv...` |
| 8 | **stake.authorize** | `BcNKASVphMrm9AWSXmYR7fw9ewB7Qau18K69wC1EZmGx` | Withdrawer | `4fgh4Yxw...` | `TYFWG3hv...` |
| 9 | **stake.authorize** | `8ELwAvLLcmSwt1k3QHwBT7Hj9pEjv2qQF3X5yu4JXUKi` | Withdrawer | `4fgh4Yxw...` | `TYFWG3hv...` |

Where the hidden instructions sit:
- The single legitimate-looking `deactivate` is instruction #1, on a different stake account (`5gq8...`).
- The 8 `authorize` (Withdrawer) instructions follow immediately as #2 to #9, on 8 other stake accounts.
- All 9 are signed by the same authority `4fgh...`.
- There are no inner instructions and no SOL moved in this tx. The only balance change is the fee. A naive simulation therefore shows "no balance change".
- The tx is a durable-nonce tx (`advanceNonce` first). It could have been signed at any time before submission. Kiln's narrative says the unstake was done 2025-08-31, which matches the on-chain time.
- Rekt describes the deactivated amount as 975.33 SOL. I did not fetch the `5gq8...` balance.

## 2. Attacker follow-up (all signed by `TYFWG3hv...` alone) [RPC]

A withdraw authority can reassign the staker. So the attacker first made itself Staker, then deactivated, then withdrew after cooldown.

| Time (UTC) | Signature | Decoded |
|---|---|---|
| 2025-09-04 16:48:50 | `2ZhKxJfgrUBwE4N9q1BuPNYonqkET3GzeaJgoCzBgQarccssSzftjUtnVJQLZc1ct7rvjcStS68CeUSva9h6GAH1` | stake.authorizeChecked Staker -> TYFW on `8ELw...` (test run) |
| 2025-09-04 16:58:46 | `4QeuDZQFWpMmJFGPdWoPvGjjRNjYgw2dwz5HwR3tu2yUSZkPXYyEzRXgBnJiYYNeD63jsrsQGtN7i4AC1wouiais` | stake.authorize Staker TYFW -> back to `4fgh...` on `8ELw...` (reverted test) |
| 2025-09-06 09:57:51 | `5bLcbELYoSCWAPWN9KzS4w96afx2BP1fMM3SU5rPmjG2gdzUa5Nmi3YhMzYwyr3mrZbSQLHsVuuNKSmePpWFqkfa` | authorizeChecked Staker -> TYFW, `8ELw` |
| 2025-09-06 09:57:58 | `3NSg81Cf4TtFQCnS7zKe4p5NKs9waGLwBgqbZVQPZRcFpS1jQ6htHxkFe21hPsKG6pE55vXH15pKm63PxcLnJBzV` | same, `BcNK` |
| 2025-09-06 09:58:08 | `qPsfCmFoJZ34FhabWuEUdK3X2oryvDKYLpefuqBBDHfKcrRiqiKVHvzQ8qgizNQEBtqg2Mb8VRAyRRYedmRZPoC` | same, `5mh6` |
| 2025-09-06 09:58:16 | `2tDCELQWT4dzHjRBzofLBMZqavKWdyti5ygJaHzcxWYvGr75VCq13J66r3PVCY7udjA5sqMLgEBc43XrNzXj2sSA` | same, `Gvyf` |
| 2025-09-06 09:58:25 | `3PtUkGH7DC4KhGt5fF4FiuPEEBNkyCgdJbAC1RwKY9VkmunaZEW5nr49rZjwi3LsXSf64kPs58RAScwdBnRGUBQ2` | same, `77oy` |
| 2025-09-06 09:58:33 | `ZyNChRHjE7NUsQhdzgqpcU2efzrkdzZvKjR1KhQ8yKAzhCq197Dg2pC4QgW3DQpKzPEgt45RfeY2p7AC44M7gKm` | same, `ALpw` |
| 2025-09-06 09:58:44 | `5KuNJWaVvMR96KWTtR7y1rrWnaTYTNkDjSgmPPUiuZLdEFSixriPMDxASeHcquvQwubiqPQNr2oA3idFp5CH1cb9` | same, `DXxU` |
| 2025-09-06 09:58:52 | `2J4vdqEuFUyNg5X3T4GPDHQqxKqUHpGDGnCWrV5NJ7sBcferuYfrZxDDUtJNKguF5hirv9mFwE4BBLgXS79cVV7i` | same, `9kHJ` |
| 2025-09-06 10:02:59 | `5pHCdNKoYCa6ZFdnD8N5hdheQThVW31DqhgtuY58ibC5K3XXUGGJe4wuEFUyHMbRgKivrwXL5TZCmeemQVxZErUZ` | stake.deactivate `8ELw` |
| 2025-09-06 10:03:36 | `3mU6xLok74RUFBAjifrD4dnZMo2f6p6rTX5hLPfbQRF4cPaLyeZEUpzRkw187sq54s7w83nTHrDVSNU52Q43Q7V8` | deactivate `BcNK` |
| 2025-09-06 10:03:45 | `4ad2qVDw35uK3yKNj9iLhGB9VsR6Uof5f32sFQXpz92PMFBdPrJYPGqb6W7qKfFPHn2qr2awBghr2ji8uddqDLNv` | deactivate `5mh6` |
| 2025-09-06 10:03:53 | `isN5w5rdWsVHqW3YcXAkkqL2AmSmQ9z3NzE7h2iX3utPK36wpZS2joyjeCyRBv2uQAXGCgx8jN8tBNMaZwQZBz2` | deactivate `Gvyf` |
| 2025-09-06 10:04:01 | `5uN92QsSzxDZxtSooBoZujDn12iE2JFxGG4a17vqkVYMtysoqmcoC9qq1izY2eotUipMQs1fyXeR7m5qJeKhKstY` | deactivate `77oy` |
| 2025-09-06 10:04:09 | `34QAYVrDpGr8GoCyxeigxxHQV6nxdwznE3KdF7HoiregNXCMTvg5LhzP4RCqwYQzeRDXHHA5GxgqLmJrheegfAEF` | deactivate `ALpw` |
| 2025-09-06 10:04:17 | `hULQue2B2AJFu171i6WsN8BUekycN7ecG84rBgX76HDDd1bZq3KHWXL6GZc7SB4a8RwXraixrQWSBPjtqGr5Lk8` | deactivate `DXxU` |
| 2025-09-06 10:04:25 | `mFMqwMTmG6qg4u8Lq96KG9mBfidrmKa2atamK6AHHhw55vPSXrUJ2Jaq4uvwVvzRPeqe6aVv9rPxeYgRHo5pdCW` | deactivate `9kHJ` |
| 2025-09-08 12:22:03 | `CfFAp2GzwxK7B9jD1QPHaCT333czvaXpRMz74HhREyKkvr55HzXeewhVteDirpLP1TKdMtUfVLYm73p26PUWZ4d` | stake.withdraw 19,039.369 SOL `8ELw` -> TYFW |
| 2025-09-08 12:23:48 | `2Cn6DzHKe5EMFjC2SnNznCotnHFg85AEUYz94QCBSrW5Z3CcgLmStKaeVoHj9Vipq9Rw96Wm5f7PeZ7uuWyZHsnL` | withdraw 22,170.711 SOL `BcNK` |
| 2025-09-08 12:23:55 | `2oSyFfaAjiGkdZhivR6KY2mB3Vhc1UUjXYoRLNQrgFCESuMMvKAD9NakbUxkRjzDi2wzxtMaRQDjBBoQFgxGt3Wf` | withdraw 24,545.820 SOL `5mh6` |
| 2025-09-08 12:24:02 | `31kHEX3wvZhnZRLJvSHgT2ftDMW2AxxfLJ4D24cY7J1jo1onqMEfcnM3goargneWqZTDGYryouddtQMk9qAvFjTT` | withdraw 25,373.502 SOL `Gvyf` |
| 2025-09-08 12:24:10 | `2EAqjHBY6m4opdBLDQ7YiTX3KHpTJiwidFCUZ7hkE1wpLt4pYDJEgqHaaZ4FBzEEAiZqe5fsq8czkTdd8gC52jMK` | withdraw 25,373.502 SOL `77oy` |
| 2025-09-08 12:24:49 | `6Ri47GRE2JCvPnrA6wcrLnFooL8RhT5x8xN5J2mFwhrMryxzxFdfXYcThxPN49JdwtTdic45yVtYyrKip5oR8MX` | withdraw 25,373.502 SOL `ALpw` |
| 2025-09-08 12:24:59 | `4S1iX5mYqUKf3t1uQ8EGfKFynfWcdfPpqmwtPkeDP1XRvHP8rqxgpQBBfijm4ojp1LBF4HY5GaPJtYgckFUvbDXF` | withdraw 25,373.502 SOL `DXxU` |
| 2025-09-08 12:25:08 | `5yVsTap9zCh23pjdfEWmbaHXPBMrss5B4NsxdjCgDL8QGQMSq7jsiSJrZ6vQDrV9sB54qzhsqdYaQxdKg6Pz4KqN` | withdraw 25,373.502 SOL `9kHJ` |

- The sum of the 8 withdrawals is about **192,623.4 SOL**, which matches the reported ~192.6k.
- After the last withdrawal, TYFW's balance is 192,624.34 SOL.
- All raw JSON is saved. Confidence: confirmed by tx data.

Unrelated noise: `5DJGPutRCPJcobpcUk4W6RSKp98mJefH5RoGPTT51xBkwLyav42VpSpTyEDmEKoPjjQL5TFVprQEx81qe3GwoLo1` (2025-09-08 20:06, failed) is a third party's 0.01 SOL "tip" spam to `BcNK` with a memo. It is saved but is not attack activity.

## 3. Laundering hops [R], all raw JSON saved and confirmed by tx data

| Signature | Decoded |
|---|---|
| `5Es6C4oT2SDXaE86P2KUCAJVfdRvfSv8oEMvtJtwsatJcFJ75BxYh4SbjBMEca6voKkc8Pc2Ja1wNE7CHmf3mUx5` | 2025-09-09 09:26:14. system.transfer 189,524.343 SOL TYFW -> `2dmoNLgfP1UjqM9ZxtTqWY1YJMHJdXnUkwTrcLhL7Xoq` |
| `2mk89MFQuqnd7dvSyM17QeeDemKmpXeL3hDroBZ6LWrvWMRyYU7RZY4k8tZ55Eg2qAEj2K3qGxBbKYntsHezf2Uk` | 2025-09-08 13:40:23. 1,000 SOL TYFW -> `6bnSQH4UtGKgo4hUXRj8MeMz2bqPP6hxSaRrBjL96QaT` ("Exploiter 2") |
| `32mNq9xgWf8gjWutB8k9KRjYGoxddRRN1pY9FWtk4feRVn5sTnomvFF94i4qMNNbBBzCF8BjmbP1Pe8TCg9qg6zG` | 2025-09-08 15:21:23. 100 SOL 6bnS -> `91XrHcYL9eAFB3G7w53X4mXV4zaaZypVe3MrPCyU43dR` |
| `26q2ZhRqaj4jq5LtGV1ZgHd5mVc49SSwnxKbUxjuhxBJucor3DA4bJrJjwYz42aWcbaQZ7HD73YBdm77BiJ4jNLf` | 2025-09-08 15:24:10. 99.987 SOL 91Xr -> `A77HErqtfN1hLLpvZ9pCtu66FEtM8BveoaKbbMoZ4RiR`. This is a durable-nonce tx co-signed by `3bLkLrRvkwHMrqyoCaDSCn6bZnpfJCVsHxcmznUwB1p5`. Rekt says the destination is a Bitget deposit; the destination's identity is from the report only. |

## Addresses

| Address | Role | Source | Confidence |
|---|---|---|---|
| `TYFWG3hvvxWMs2KXEk8cDuJCsXEyKs65eeqpD9P4mK1` | attacker ("SwissBorg Exploiter 1"), new withdraw authority | R | confirmed |
| `4fgh4YxwKecvwV19ZjVA4T5VKM6bj96aGYU6LNN7KJx7` | victim stake/withdraw authority (custody key that signed) | RPC | confirmed as signer and old authority. "SwissBorg custody" is an inference. |
| `6WwYZH8zdqF7kELtRfo1yAnvD1wvXwTg4m1jBhUCqC68` | nonce authority, co-signer of 5DCP | RPC | confirmed |
| `6oqEpPJTomXRs71zpRAky3CYgrBQDPqubkyPLbcQYMcp` | durable nonce account used by 5DCP | RPC | confirmed |
| `5gq8FVBDbK3Monwqd19r9sE8bzMtUKGGxJf1AepgsoZX` | stake account that was legitimately deactivated | RPC | confirmed |
| the 8 stake accounts listed in section 1 (#2 to #9) | victim stake accounts drained | RPC | confirmed |
| `2dmoNLgf...`, `6bnSQH4U...`, `91XrHcYL...`, `A77HErqt...` | laundering path | R | confirmed as transfers; labels from R |
| `Stake11111111111111111111111111111111111111` | Stake program | - | - |

## Gaps

- The Kiln Connect API payload itself (off-chain JSON) is not available. The tx shows what was signed, not what the API returned.
- The Sygnia forensic report is not public.
- The custody provider and quorum details are not visible on-chain. The signer key `4fgh...` is a single on-chain key, so any multisig or MPC quorum was off-chain.
