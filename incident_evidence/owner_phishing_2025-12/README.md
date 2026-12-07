# Solana "owner change" phishing (SlowMist alert 2025-12-03; on-chain 2025-11-26)

Collected 2026-11-26 from public RPC. It was read-only.
- `tx/<sig>.json` is the raw `getTransaction` response.
- `tx/acct_<addr>.json` is `getAccountInfo` (current state, slot ~474.07M).
- `tx/address_sigs/` holds signature lists for the victim and two of its token accounts.

Sources:
- [S] The SlowMist article https://slowmist.medium.com/beware-of-solana-phishing-attacks-wallet-owner-permissions-may-be-altered-708bbb30518e returned HTTP 403 and was not read directly.
- [J] Its republication by JinseFinance on coinlive, https://www.coinlive.com/news/beware-of-solana-phishing-attacks-wallet-owner-permissions-may-be . It gives the victim `9w2e...`, the new owner `GKJBE...`, the flow-1 address `BaBcXD...` (~$2.38M) and the flow-2 address `7pSj1R...` (~$790K). It gives no signatures.
- [CP] https://cyberpress.org/solana-phishing-attacks/ . It gives the truncated hubs "BaBcXD…", "7pSj1R…".
- The SlowMist X post https://x.com/SlowMist_Team/status/1996528328061382860 returned HTTP 402 and was not read.
- [RPC] All signatures below were found by me from the victim address history.

## The malicious signed transactions (2025-11-26 00:41:26 UTC, same slot 382532590)

Both are co-signed by fee payer `ATNmwM5NAKAJ7pftDA2oQteHD9hvHDAn1XDQt7Rp2FjE` and victim `9w2e3kpt5XUQXLdGb51nRWZoh4JFs6FL7TdEYsvKq6Wb`. Each top-level instruction calls an unknown upgradeable program `3W2y8TuU2rKf4qvrKZAbu8Tu9najg9Bvcwfsf28aW3rs`. The dangerous operations appear **only as CPIs (inner instructions)**, not as top-level System or Token instructions.

| Signature | Decoded (inner CPIs) |
|---|---|
| `3SndVz832FtA8JZ8o3R7tFZBo1wgV2wfZw26J5qvqNGMEptRWmYgLfkNf5Zuke8LWbnmfC38NkuarKXF1dhkapaX` | 6 x 3W2y8 -> `spl-token.approve` amount `18446744073709551615` (u64 max), delegate ATNmwM5, on victim token accounts `7M7xpNEjShmaf7mGZ8jG26SQU2b51AU6QPkqhJ4Mubim`, `BZRK9RHAJZtv4TzjwMKidpRkecgRooAfAZquJwaJDSw3`, `4ucao14Ra8a5XKhhU3jz3VCSVyodxUzPDpS52EbrsFUw`, `4Rg9f6pp9t7yxphPaF7Qd2PnV6yowgqnUMctZvu7sEds`, `GydZmiUKAQQ7esYMHXYLFoAZ3JYS5LqvUvQnyRV1YtP5`, `7M4JWjJbB8wajqPvWUsTYrYRSRxCWY3z4CQGB5YHrWJr` |
| **`524t8LW1PFWd4DLYDgvtKxCX6HmxLFy2Ho9YSGzuo9mX4iiGDhtBTejx7z7bK4C9RocL8hfeuKF1QaYMnK3itMVJ`** | 2 x approve (u64 max, delegate ATNmwM5) on `9raCHKN2KJVVKRRR592aR9v4CMi4G3YDAK8jgXVmuDf2`, `73DebrhoSuebjF5zWJk9ErsRb8jTKgHGi912Y7jHPzmt`; then **inner[4.0] `system.assign` account `9w2e...` owner -> `GKJBELftW5Rjg24wP88NRaKGsEBtrPLgMiv3DhbJwbzQ`** |

Neither tx changes any balance except the fee paid by ATNmwM5. A wallet simulation would therefore show no asset change, which matches SlowMist's description.
- Owner change: `system.assign` (via CPI).
- Token permissions: `Approve` to an attacker delegate, not `SetAuthority`. No `SetAuthority` was seen in these txs.

## Exploitation, 18 seconds later (2025-11-26 00:41:44, slot 382532637)

| Signature | Decoded |
|---|---|
| `LgkZNLikbKmMyoSMYkfLxgtAM1CqAjoe5MvkWydDP2XTQyocqd7EMxMaEtGqvpRkqTFZrjMfU6mHiARxDX78rwk` | Signer `AzFiF4NEcaZJzao28Hm4vYtKttqfUh31qFq3oSmZVj31` invokes the **new owner program GKJBE**. It debits 1.7727 SOL from the now program-owned victim account (no victim signature needed) and splits it 1.3295 to `BaBcXDgbPgn85XtEQK7TZV8kZuFpT4iWVAs4QJoyNSmd` and 0.4432 to `7pSj1RxHf77G3XeisvnNAtbyx5AFjYPcChswWhZe9bM8` (a 75/25 split). |
| `2vuHKrN6ytyRsWx5UL9V1SaZXPbx5A7ksSgidUd4E25rAcVPHwG9QN6ikK83pFRQHoVdMwsAbq63t9HcM6QTLhn5` | Signers AzFiF4 + **delegate ATNmwM5**. `transferChecked` of the victim's whole balance of mint `E7NgL19JbN8BhUDgWjkH8MtnbhJoaGaWJqosxZZepump` (615,270.43; 75% to BaBcXD, 25% to 7pSj1R) and of CASH `CASHx9KJUStyftLFWGvEVf59SGeG9sh5FfcnZMVPCASH` (244.29). |
| `43hKFav4NgnPHPJgwqhfkzUq4JRUzmBqBTAJuu6MCVmzaXs1yyFjUg8AqyCCUksVj3h1ua8HFc5uvHbKhcQtbeKd` | Same pattern. JitoSOL `J1toso1uCk3RLmjorhTtrVwY9HJ7X8V9yYac6Y7kGCPn`: 11,877.81 + 3,959.27 (about 15,837 JitoSOL) from `7M7x...` to BaBcXD / 7pSj1R, plus mint `FfixAeHevSKBZWoXPTbLk4U4X9piqvzGKvQaFo3cpump` from `4uca...`. |
| `2c6UyPaLuMmMpiRAsqUeBn7yXxrfKMK8Zbfqhzzd1gmYM28V1Mv51nPbrC4UAVHbZUEY4Y7BjUH6W13U24HPFK8U` | 2025-11-27 10:55. AzFiF4 invokes GKJBE again on the victim account (a later sweep). |

The current account state (`acct_9w2e...json`) shows the victim wallet `owner = GKJBELftW5Rjg24wP88NRaKGsEBtrPLgMiv3DhbJwbzQ`, space 0, 0.001 SOL. `GKJBE...` and `3W2y8...` are both executable BPF-upgradeable programs (`acct_*.json`).

Context, not saved as evidence (raw JSON kept in the scratchpad):
- On 2025-11-26 17:42 and 2025-11-27 02:26, the victim key co-signs with `fgR5PJFPF1ga3EvFuXrCFcdUkzZ1C6fsok1nj87fgeV` to withdraw Kamino positions and move tokens out:
  - `4EWXsP4uwGjVW9vtZD8ksY9vFvext8737Uzj9pNQpiEJwn4StkEUQCQFf5uVBHy1L9F9oKnhBZii4MwTJgc8KVjn`
  - `3PiwKXohCHo6BiRPbHqH7KT2tA6hpAWcdvuhcKyrZCA6JWuBn4X6Zh6ojbkgqzn9WuxvGAfBAunRvsDvMhGWDGpt`
- This plausibly matches the reported "~$2M rescued with DeFi protocol help", but the attribution of `fgR5...` is unverified. SlowMist lists "fgR5PJF…" without a stated role.

Explorer links use the form `https://solscan.io/tx/<sig>` and `https://solscan.io/account/<addr>`.

## Addresses

| Address | Role | Source | Confidence |
|---|---|---|---|
| `9w2e3kpt5XUQXLdGb51nRWZoh4JFs6FL7TdEYsvKq6Wb` | victim wallet | J | confirmed (owner changed on-chain) |
| `GKJBELftW5Rjg24wP88NRaKGsEBtrPLgMiv3DhbJwbzQ` | new owner (attacker program) | J | confirmed by assign CPI + account state |
| `3W2y8TuU2rKf4qvrKZAbu8Tu9najg9Bvcwfsf28aW3rs` | wrapper program that performed the approve/assign CPIs | RPC | confirmed |
| `ATNmwM5NAKAJ7pftDA2oQteHD9hvHDAn1XDQt7Rp2FjE` | phishing tx fee payer and unlimited token delegate | RPC | confirmed |
| `AzFiF4NEcaZJzao28Hm4vYtKttqfUh31qFq3oSmZVj31` | drain executor | RPC | confirmed |
| `BaBcXDgbPgn85XtEQK7TZV8kZuFpT4iWVAs4QJoyNSmd` | flow-1 hub (75%) | J, CP | confirmed as recipient |
| `7pSj1RxHf77G3XeisvnNAtbyx5AFjYPcChswWhZe9bM8` | flow-2 hub (25%) | J, CP | confirmed as recipient |

## Gaps

- The phishing front-end and the exact dApp prompt are not known.
- The programs `3W2y8...` and `GKJBE...` were not disassembled or dumped. Only their CPIs and state are evidenced.
- The full token drain list was not enumerated. Two drain txs were decoded.
- SlowMist's original article and X post were not read directly (403/402). The victim and owner addresses come from the JinseFinance republication and were then confirmed on-chain.
