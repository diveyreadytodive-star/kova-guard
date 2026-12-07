# Drift Protocol exploit, 2026-04-01 (Solana): on-chain evidence pack

Collected 2026-11-26. Everything here is read-only: public JSON-RPC (`api.mainnet-beta.solana.com`), unauthenticated GitHub raw files, and public articles. Nothing was signed, built, or executed. All times are **UTC**. The reports' dates (03-23, 03-30) match the on-chain UTC times shifted to US time (for example, 2026-03-24 01:22 UTC is the evening of 03-23 in the US).

Confidence tags:
- **[TX]**: confirmed from transaction or account data saved in `tx/`.
- **[TX+inference]**: the tx data supports it, but the stated role is my interpretation.
- **[REPORT]**: from a report only. Not verified on-chain.

Explorer link pattern: `https://solscan.io/tx/<sig>` and `https://explorer.solana.com/tx/<sig>`. For accounts: `https://solscan.io/account/<addr>`.

## 1. Folder layout

| Path | What it holds |
|---|---|
| `tx/<sig>.json` | Raw `getTransaction` (jsonParsed, maxSupportedTransactionVersion 0) for every tx that touched the Security Council multisig (30 txs), plus the 2 nonce-creation txs for the nonces used in the attack |
| `tx/funder_FMJn/` | The other 4 txs of nonce funder `FMJnBkVp…`: its funding and 3 more nonce creations |
| `tx/attacker_admin_H7Pi/` | All 29 txs of the attacker's new Drift admin key `H7PiGqqU…`: funding, CVT listing, withdraw-guard raises |
| `tx/drain/` | Every tx on 04-01 (16:06 to 18:19 UTC, 62 txs) that touched CVT spot market `BY3WYn…`: CVT deposits, `Withdraw`s, and the bot liquidations. Also a few early txs by `HkGz4K…` (16:08 onward: swaps and transfers) |
| `code/drift/spot_market_admin_excerpt.rs` | Drift `update_withdraw_guard_threshold` / `AdminUpdateSpotMarket` / `InitializeSpotMarket` constraints |
| `tx/drainer_55ud/` | Full history (36 txs) of drainer authority `55udxh…`: funding, CVT receipt, Drift user init, deposits, withdrawals, laundering swaps |
| `tx/vault_AiLG_pre/` | The 3 non-multisig txs touching the vault PDA (SOL top-ups on 03-25/26) |
| `tx/account_*.json` | `getAccountInfo` snapshots: multisig state, the config_authority, and the CVT mint |
| `tx/DECODED_multisig_history.txt` | Chronological one-screen decode of every multisig and nonce-funder tx |
| `tx/DECODED_presigned_txs_and_multisig_config.txt` | Full decode of the two pre-signed txs: accounts, ixs, inner ixs, logs, Anchor discriminators, the parsed Squads `TransactionMessage`, the `MultisigCreateV2` args, and the current multisig account |
| `tx/DECODED_drain.txt` | Decode of the drain-window txs |
| `code/drift/update_admin_excerpt.rs` | Drift `update_admin` entrypoint, handler, and `AdminUpdateState` constraints, at the pre-incident commit |
| `code/squads_v4/*.rs` | Squads v4 source files: execute, approve/vote, config tx create/execute, multisig_config, multisig_create, proposal_create, vault_transaction_create, multisig/proposal state, errors |

## 2. Key addresses

| Address | What it is | Source | Conf. |
|---|---|---|---|
| `dRiftyHA39MWEi3m9aunc5MzRF1JYuBsbn6VPcn33UH` | Drift v2 program | `declare_id!` in lib.rs; invoked in 4BKBm… | [TX] |
| `5zpq7DvB6UdFFvpmBPspGPNfUGoBRRCE2HHg5u3gxcsN` | Drift `State` account. `state.admin` was rewritten here | Writable `state` in UpdateAdmin (4BKBm…) | [TX] |
| `SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf` | Squads v4 program | All multisig txs | [TX] |
| `2LW6PSEjp81xSEttWwXDB6Etb1eKdhYPbFEojYbyhx88` | **Security Council multisig** (Squads v4). threshold 2, 5 members, **time_lock 0** | `MultisigCreateV2` args + current account data | [TX] |
| `AiLGdNitMjv8n5HMS7HAdV2kaeJZZFd4jdfn5xp1PKrW` | Multisig vault PDA (vault_index 0). It was the **Drift admin before the attack** | Signer of Drift admin ixs via VaultTransactionExecute; log `admin: AiLG… -> H7Pi…` | [TX] |
| `A1eC8n2tQBHPodn8sZHsc5XWciunZy9B1VgmcHgK1xhP` | Multisig `config_authority`, which makes it a *controlled* multisig. The account is System-owned with no data (a plain keypair wallet, not a PDA). Txs date back to 2024. Under Squads rules this single key can change members, threshold and time_lock without a member vote. There is no on-chain evidence that it was used in the attack | MultisigCreateV2 args; `account_A1eC8n2t_config_authority.json` | [TX]; who holds it unknown |
| `HZscqyenkixVP2kDEnV3ZdLzHJp93V6Kk42GcFr8JvDG` | Multisig `create_key` | account state | [TX] |
| `MK6bTjdEsvrBGjbm4s2UmeBKL6yRp1UeiUoXKyAzgf2` | Creator / fee payer of MultisigCreateV2 | 3aKRMvoc… | [TX] |
| `39JyWrdbVdRqjzw9yyEjxNtTbTKcTPLdtdCgbz7C7Aq8` | Member 1 (perm 7). Signed pre-signed tx #1 and is the authority of nonce `7s7s…`. Also the rent_collector and the routine proposer of legitimate txs | multiple | [TX] |
| `6UJbu9ut5VAsFYQFgPEa5xPfoyF5bB5oi4EknFPvu924` | Member 2 (perm 7). Signed pre-signed tx #2 and is the authority of nonce `EmYE…` | multiple | [TX] |
| `13GXtbGV8mNfNLDNbVKPrTcHTpfZ4CYrXviRCZmyxQvj` | Member 3. Routine approver/executor of legitimate txs | multiple | [TX] |
| `7TxYEAKSHRuCs1QpxssoeuaewqdQzHf93EKQP7bNYYxh` | Member 4. Made the post-incident response proposals (idx 8, 9) and the failed ConfigTransactionCreate attempts | multiple | [TX] |
| `HgjySRE1j9T2NwFrGbK2hXk4Przoz31xdciedmt6CHF6` | Member 5. No observed activity | account state | [TX] |
| `7s7s6saC5LHZoLyBXLM3pCjpWaA7meyQdP8NiH9ktAeC` | **Durable nonce** (authority 39Jy…) used by pre-signed tx #1 | LJuBq… / 2HvMSg… | [TX] |
| `EmYEryTDXtuVCxrjNqJXbiwr4hfiJajd4g5P58vvhQnc` | **Durable nonce** (authority 6UJb…) used by pre-signed tx #2 | 59yWW… / 4BKBm… | [TX] |
| `41zpDnNbCMJRzUrtBd9oXfaYYDvmovsqQeFXMfC9bhgH` | Durable nonce (authority `45cZ5Fj97Va5Abipr6NN8Zf1BqZqWneSek1hU5cQRvhw`). Created by the same funder and never used | 43GonZ… | [TX]; role unknown |
| `5yLrZEm1gqGnqGmdYgwFZfecoFe9pgt37vz258NQjgkg` | Durable nonce (authority `CZRBcHAvXU6TzzjGuG4rT98UuTR7PBUeSGPZRDW5mfYW`). Same funder | 2S2Wqz… | [TX]; role unknown |
| `9n2ckqxtnB9JYcUErz9E2bbcxnGVoNjjCYZ6tr6m3RA8` | Durable nonce (authority `48cV6Mw5Y5afT8ofukvtFaMtrsCohHhsv8MfbdW8agh3`). Same funder | 2emng4… | [TX]; role unknown |
| `FMJnBkVpHj5JzN7w4XFysCwY931CYSYk1DsXzqNi7YPF` | **Attacker nonce funder.** Paid for all 5 nonce accounts. Not a multisig member | its 6 txs | [TX]; attacker role [TX+inference] |
| `FnYXwy7qEtGV4cj1Sf6tht7VDsiytFjJeF9yd4LpAjjx` | **Attacker hub wallet.** On-chain, the same key did four things: (1) funded nonce funder FMJn… (0.1 SOL, 03-24); (2) funded new-admin key H7Pi… (3 SOL, 03-31 15:05:29); (3) funded drainer 55ud… (3 SOL, 03-31 15:06:00, `63TmENaWr32ysuV3HS6K4wPMZJRhrKHnvj2AxNai8CQKPbYH4BTujFU1nu4Hjjj9yuTyZXu8dvDEeoQyjBLBLMUW`); (4) sent 55ud… its CVT (03-31 15:07:12, `5grZRbdZ2kKVRSeLgZjDrMDMozugzspeQUGmjPHVPfmgbJMWyFJ8REX7M2k5TK5FumZitw7WgDshwXsfFyeyKG7X`). Together these link nonce staging, admin key, CVT and drainer | txs in funder_FMJn/, attacker_admin_H7Pi/, drainer_55ud/ | [TX]; attacker role [TX+inference] |
| `FnYLdq313RnzTyzfCrPeMRYDoi41AJRu2yFPZfKEUNjx`, `FnY9uPFzuhD81btdYKsc7GGWqf1jhwMzqozUXRifzKjx` | Tiny transfers (10,000 / 5,000 lamports) to H7Pi… and 55ud… seconds after FnYX…'s real transfers. Same `FnY…jx` prefix and suffix as FnYX…, so most likely **address-poisoning lookalikes, not the attacker**. Later 1-lamport spam to 55ud… (from `37Zk…`, `CCyY…`, `8Hvf…`) fits the same pattern | 3ZtK1MeS…, 4D7bd9Fx… | [TX]; poisoning label [TX+inference] |
| `H7PiGqqUaanBovwKgEtreJbKmQe6dbq6VTrw6guy7ZgL` | **Attacker's new Drift admin**, set by UpdateAdmin | UpdateAdmin arg + log | [TX] |
| `J1w1U5BB9W4Tnf2NhrcnTmV5t6iZugXSkujYKadwxti8` | Malicious Proposal account (tx index 7) | 2HvMSg… | [TX] |
| `2QmMUBZYv2Ssm6ED73Gapt8cgn9u1HQbPaJtfYdDDAwc` | Malicious VaultTransaction account (tx index 7). Holds the `update_admin(H7Pi…)` message | 2HvMSg… | [TX] |
| `BY3WYnGCVckxe2aaWiGGrt78K3NVPkjdZDuE5VFVU1Cf` | New Drift spot market **#63** (the CVT market) created by H7Pi… | 4a5962… log "initializing spot market 63" | [TX]; "CVT" label [TX+inference] |
| `G84LEhbNMR1yYbHgHbnNYNSK8mpTKcazh5jcW5yMPQKo` | Mint of spot market 63 (CVT / CarbonVote per reports) | 4a5962… | [TX]; name [REPORT] |
| `FzzXwSiwovcAe3BVcc8J4VNPFGKNNsZa2qkPNVuPZnQ5` | Spot market 63 vault token account | 4a5962… | [TX] |
| `JCNCMFXo5M5qwUPg2Utu1u6YWp3MbygxqBsBeXXJfrw` | Drift signer PDA (owner of the Drift vault token accounts) | token-balance owners in drains | [TX] |
| `55udxhScWQxM7cC9d1NPBQoEDC7B38w81EWKPZsM7ZCW` | **Attacker Drift user authority (drainer).** Deposited 500M CVT and signed the first `Withdraw`s | 5V72ZK…, 2jCAE2… | [TX] |
| `HkGz4KmoZ7Zmk7HN6ndJ31UJ1qZ2qgwQxgVqQwovpZES` | **Attacker receiving wallet.** Owner of the destination token accounts of the withdrawals, then swaps and bridges | BlockSec; drain token balances | [TX] |
| `DttWaMuVvTiduZRnguLF7jNxTgiMBZ1hyAumKUiL2KRL` | Receives 100,000 lamports in every *legitimate* multisig tx (likely a client/app fee). It is **absent** from both pre-signed txs | all legitimate multisig txs | [TX]; role [TX+inference] |

| `9sG4XYicGtMKe7nSFEkRuAMKJMVb3QPSqKvxBGpb1Rbn` | Second drainer Drift authority. Deposited 100M CVT and made 6 withdrawals | drain txs | [TX] |
| `3apA2d235ZZpzNuwBbDh1tbmSmDDmKesRchzmXuvdera` | Third drainer Drift authority. Deposited 10M CVT and made 6 withdrawals | drain txs | [TX] |
| `Gew3grkVGP5k2gJpyeEukbXkYHN9RwNyKohFA4XCHMmN` | Fourth drainer Drift authority. Deposited 25M CVT and made 9 stablecoin withdrawals (16:40–17:00) | drain txs | [TX] |

Facts about the CVT mint `G84LEhbN…`, from `account_G84LEhbN_mint.json` [TX]:
- supply 749,999,997.23 (9 decimals)
- mintAuthority null, freezeAuthority null

This matches the reported "750M CVT minted". The name "CarbonVote/CVT" itself is [REPORT].

## 3. Attack sequence (signatures, slots, times are all [TX] unless tagged)

Explorer links: prefix any signature with `https://solscan.io/tx/` or `https://explorer.solana.com/tx/`. "JSON saved" means the raw getTransaction result is in `tx/` (subfolder given).

### 3a. Staging

| # | UTC time | Slot | Signature | What it does | JSON saved | Source that identified it |
|---|---|---|---|---|---|---|
| S1 | 2026-03-24 01:12:24 | 408442574 | `4ybSKQo2TByPu5GEfqDneXQSUk7ML9tyRF1pdnD2D86cfWWGzoVRC7gv3FZUazHkVgDRB6A1pfVQWXDF8ZNksMcj` | FnYX… sends 0.1 SOL to nonce funder FMJn… | yes (funder_FMJn/) | found on-chain (history of FMJn…) |
| S2 | 2026-03-24 01:16:59 | 408443280 | `43GonZECYsSAFVXUJvTuY564MX4YG8CK2Bx8v8zAkQnPs15XmiJ9t9xrucHscefRyhASHvZpWZ25zCPXYhQiesk7` | createAccount + **initializeNonce** `41zp…`, authority `45cZ…` | yes (funder_FMJn/) | on-chain |
| S3 | 2026-03-24 01:22:06 | 408444056 | `LJuBqSWpfW6GSgWi2v64B6czZfd618ZXxPLBTQt2tSgF4hHCUgfYvUuAMxeSmfL4FnS8Wt9cKNaSK9YNke7kTz1` | createAccount + **initializeNonce `7s7s…`, authority = council member 39Jy…**. Used by pre-signed tx #1 | yes | on-chain (history of 7s7s…) |
| S4 | 2026-03-24 04:21:29 | 408471504 | `2S2WqzzbbQaPnHHuG6zVSSLp7jSn8wUDYLkKvqA8XLUT3UfUVCiUWN4ukwNz1zCDTnBqYNv3ERaNDPMQZ35ZCxjJ` | initializeNonce `5yLr…`, authority `CZRB…` | yes (funder_FMJn/) | on-chain |
| S5 | 2026-03-24 04:21:59 | 408471584 | `2emng4wK82hAhaBHUCGFckEyvUcXVf7yWv8dTotvEgYqVcRiDStEUooTXzrpZyS1du5PfPKcZyTjfpdac5pyXGHw` | initializeNonce `9n2c…`, authority `48cV…` | yes (funder_FMJn/) | on-chain |
| S6 | 2026-03-25 16:58:31 | 408806252 | `3aKRMvoc6JRoZCMrefvioMdZMrCJXJ1hFj3ENvGHhDbJW2AFGWBkLZpWp1A2twbLoLjWivRQACWKbJEJRF8xoQrr` | **Squads `MultisigCreateV2` of the new Security Council `2LW6…`**: threshold 2, 5 members (all perm 7), **time_lock 0**, config_authority `A1eC…`, rent_collector 39Jy… | yes | on-chain (oldest tx of 2LW6…) |
| S7 | 2026-03-26 03:17:03 | 408900854 | `3PGYeDjeMQfiir73Ei3dK7cavabbWZNJeY1xg1x27S6maNenwEBWysK5HfUSBu9t2sYrtZmw25oBrZNGRNcaLHRw` | First Drift admin action via vault `AiLG…` (UpdatePerpMarketStatus, which requires `has_one = admin`). So `state.admin == AiLG…` by this time | yes | on-chain |
| S8 | 2026-03-31 02:35:49 | 409999217 | `59yWWZjnLeu3WP6Dqj4NW21NWHhdNwkToCbypdNrAHKmhk5C37ZDUygbuDVPSN2XqYzME88k6Ss3sBKGdrmrWrX3` | Same funder FMJn…: **initializeNonce `EmYE…`, authority = council member 6UJb…**. Used by pre-signed tx #2. This is the "March 30" nonce in the reports | yes | on-chain |
| S9 | 2026-03-31 15:05:29 | 410114055 | `iYoYSB8BFCne3SX4uBiiEE2658nteiRkwGa3W8mo977XoLQYabFGFfZVWFYqA2NuyK9pWekHsyQJx9u7SJmBHVy` | FnYX… (the wallet that funded the nonce funder) sends 3 SOL to **H7Pi…**, the future admin | yes (attacker_admin_H7Pi/) | on-chain |

Note on dates [TX]: the new multisig was created on **03-25 UTC**, and its vault was already acting as Drift admin on **03-26 03:17 UTC**. The reports date the council migration to **03-27** [REPORT: Drift timeline via CoinDesk/TRM/Range]. I found no on-chain change to `2LW6…` on 03-27; its member set at creation equals its current member set. I did not locate the Drift `UpdateAdmin` that moved the admin from the old council to `AiLG…` (see Gaps).

### 3b. Legitimate activity right before the attack

| UTC | Slot | Signature | What |
|---|---|---|---|
| 2026-04-01 15:58:44 | 410342995 | `5rvb1uJ3Qz9W78zTUkqxLRU3Q9DgMBM2CvM8rQEWhuJZ2SHC6kQYAykY9ufm3q1hjEGVeK8m8WmciQbMYDVmscVo` | 39Jy… creates and approves vault tx **index 6**: AdminWithdrawFromInsuranceFundVault |
| 2026-04-01 16:03:20 | 410343701 | `3rwkPMGwwMcWQZcGitppN4P4kvUwY8XgsnroNo7nHqidm3kh489v2jvRigs2zw9uVGAWrQDoWoigSTXbotnpnJtw` | 13GX… approves index 6 |
| 2026-04-01 16:04:16 | 410343846 | `BkUZ8nss1api3b4sFUDZAU81k2R2Y6SB4J77GF14UPrCeYGfRFaay1StPpwGTL86d1kJArWhiNi8xdAfR1AeVb6` | 13GX… executes index 6: **the legitimate insurance-fund test withdrawal** [role per Drift timeline, REPORT; the ix itself is TX] |

All three JSONs saved. Every legitimate multisig tx carries 2 ComputeBudget ixs and a 100,000-lamport transfer to `DttWaMuV…`. Neither pre-signed tx has them.

### 3c. Takeover: two pre-signed durable-nonce transactions, 4 slots apart

**Tx #1** `2HvMSgDEfKhNryYZKhjowrBY55rUx5MWtcWkG9hqxZCFBaTiahPwfynP1dxBSRk9s5UTVc8LFeS4Btvkm9pc2C4H`
- Slot 410344005, 2026-04-01 16:05:18 UTC, legacy tx, success. JSON saved.
- Identified by BlockSec and confirmed on-chain.
- Sole signer and fee payer: member **39Jy…**. recentBlockhash `Hq3V1Pfm…` is the stored nonce value.

| ix | Program | Instruction | Decoded |
|---|---|---|---|
| ix0 | System | **AdvanceNonceAccount** | nonce `7s7s…`, authority 39Jy… |
| ix1 | Squads | VaultTransactionCreate (disc `30fa4ea8d0e2dad3`) | vault_index 0. Creates tx account `2QmMUBZY…`. Log "transaction index: 7". Embedded message: 1 signer (vault `AiLG…`), keys [AiLG…, Drift State 5zpq…, Drift program]. One ix: **Drift `update_admin` (disc `a1b028d53cb8b3e4`), arg new_admin = `H7PiGqqU…`** |
| ix2 | Squads | ProposalCreate (disc `dc3c49e01e6c4f9f`) | **transaction_index = 7 (hard-coded in the signed data)**, draft = false. Creates proposal `J1w1U5BB…` |
| ix3 | Squads | ProposalApprove (disc `9025a488bcd82af8`) | 1 of 2 approvals (39Jy…) |

**Tx #2** `4BKBmAJn6TdsENij7CsVbyMVLJU1tX27nfrMM1zgKv1bs2KJy6Am2NqdA3nJm4g9C6eC64UAf5sNs974ygB9RsN1`
- Slot 410344009 (+4 slots), 2026-04-01 16:05:19 UTC, success. JSON saved.
- Identified by BlockSec and confirmed on-chain.
- Sole signer and fee payer: member **6UJb…**.

| ix | Program | Instruction | Decoded |
|---|---|---|---|
| ix0 | System | **AdvanceNonceAccount** | nonce `EmYE…`, authority 6UJb… |
| ix1 | Squads | ProposalApprove | 2nd approval, which reaches threshold 2. Status becomes Approved{timestamp} |
| ix2 | Squads | VaultTransactionExecute (disc `c208a15799a419ab`) | time_lock = 0, so it executes in the same tx. CPI with the vault PDA signing → **Drift `UpdateAdmin`** (inner ix, disc `a1b028d5…`, accounts [AiLG… (signer), State 5zpq…]). Program log: `admin: AiLGdNit… -> H7PiGqqU…` |

Inference [TX+inference]:
- Tx #1 hard-codes index 7, and `VaultTransactionCreate` derives its PDA from `multisig.transaction_index + 1`. So tx #1 could only land while the multisig's index was exactly 6.
- Index 6 was the legitimate test withdrawal (3b). That is consistent with the attacker firing 62 s after it executed. While the index sat at 5 (03-31 03:08 to 04-01 15:58), tx #1 would have failed.
- Neither member's signature alone was enough. Tx #1 (39Jy…) creates and casts approval 1 of 2. Tx #2 (6UJb…) casts approval 2 and executes. Because time_lock = 0, `VaultTransactionExecute` is allowed in the same transaction that reaches the threshold.
- The nonce `7s7s…` was initialized on 03-24 and never advanced until 04-01. Tx #1 references multisig `2LW6…`, which was created 03-25, so tx #1 was signed between 03-25 16:58 and 04-01 16:05.
- Tx #2's nonce `EmYE…` was created 03-31 02:35, so tx #2 was signed after that.

### 3d. Post-takeover admin actions by H7Pi… (all JSON saved in `attacker_admin_H7Pi/`)

| UTC | Slot | Signature | Decoded |
|---|---|---|---|
| 16:05:39 | 410344059 | `4a5962Rdqd9pkXtk9DMQ9ZYhdGb2k9gPw71GvukJgELhxbCY5gm1c1hhKdwuGefyqJ3XMvihUTDNDn3qbXnst82X` | **InitializeSpotMarket #63** (`BY3WYn…`, mint `G84LEhbN…`, vault `FzzXwSiw…`, oracle account `B6X3YojuJcfHnTTre68b2XxDPCVTfeA4N7ZJEpME2nFp` in the account list). Plus 5 × UpdateWithdrawGuardThreshold, on markets 19, 0, 27, 17, 4 (for example market 0: 25,000,000,000,000 → 500,000,000,000,000) |
| 16:06:56 → 18:05:01 | — | 22 more txs (sigs = filenames in `attacker_admin_H7Pi/`) | More UpdateWithdrawGuardThreshold raises (to 5e14 or 5e17 raw units) on other markets |
| 17:33:57, 17:36:56 | 410357573, 410358028 | `2zwpKAerW73YJjYRWzRLfMV27ZswM2nBYy5v9DsGqYdWamV4c7Ywf6LzKA6TazX9BqMRX6bgFxqaNtCd8fPzGVQy`, `2hy63PWZBZWtaz8R97zd9HrZzXshWYKGUyGfXkDgsbyUKgcHG5C9xNeeCJGrxiQFkMFS5XxkfJGViz9JMTmbSymm` | Two more InitializeSpotMarket |
| 17:37:19, 17:38:11 | 410358087, 410358214 | `5E8k4aH7eo1BM5MPrrCftSVkbN2nXPGRHUn4g72Sms8pwHPXAfF4mMbzjHTwG3cotvjW5qiUFjJXsEBLoqtbsByg`, `XR6q1aVNAvDcqZZXxxyx7xtdohQE5yLhs8jrjCKQUfuy3KrHqx828jTjL2pV9KPZPx1foSKyiPnLSNQJmKvezKY` | UpdateSpotMarketPoolId; UpdateSpotMarketStatus Initialized → Active |

Correction to the reports [TX]: TRM says the *pre-signed* transactions listed CVT and raised the limits. On-chain, the pre-signed txs only executed `UpdateAdmin`. The listing and limit changes were sent afterwards, directly by the new admin key H7Pi…, with no multisig involved. I saw no separate "oracle switch" instruction among H7Pi…'s txs. The oracle is set inside InitializeSpotMarket, but I did not decode its args.

### 3e. Drain: first deposit and withdrawals (JSON saved in `tx/drain/`; decoded in `tx/DECODED_drain.txt`)

Every withdrawal moves tokens from a Drift vault (owner = Drift signer `JCNCMFXo…`) to a token account owned by **HkGz4K…**. The exception is the 125k wSOL withdrawal, which went to 55ud…'s own account.

| UTC 04-01 | Slot | Signature | Status | Signer | Drift ix | Drift-vault delta (vault owner JCNCMFXo...) -> receiver |
|---|---|---|---|---|---|---|
| 16:06:07 | 410344130 | `5V72ZK1WejP5Mh3uryEy6BZCV6ukSAnZBFSvHTqfD4NS38xKJUuh4RV5F8D4tDbgMsB2dcTJyZf7hLxH34nCRHRE` | ok | 55udxh... | Deposit | CVT +500,000,000.0000 ->  |
| 16:06:09 | 410344135 | `2jCAE2SakEHtaZJbSCftpTGV4RKCYsN7Bd2cwu6nL4sumtmvX9PZrxLFYL4wK5vKBtfyu8S1EN2cTw2vcQPB4QfM` | ok | 55udxh... | Withdraw | JLP -41,721,062.0029 -> HkGz4K... |
| 16:06:10 | 410344139 | `5cvVsx81CNMSQ3y68oLaDPhDhqH6CJkiZDDoebZRTeNuf8UkoZ4GPnYRxt1BAidg4QtjN8bz7wqxNmJoxt8GTdBS` | ok | 55udxh... | Withdraw | USDC -51,615,648.6578 -> HkGz4K... |
| 16:06:12 | 410344144 | `2vQE6pDmHLfP7dkZLECPMELEAjxePRkm3MKhXDKA8sNBoq7uMGqT5R6UtQXbFznhVsjssj7NTX53YHWKyD5HewPt` | ok | 55udxh... | Withdraw | cbBTC -164.3490 -> HkGz4K... |
| 16:06:15 | 410344152 | `2wVxUZDtYZhx9huLf7SwNh4zxdkowwLU3DQ3kNST53fstNnA3ZWmuarrkjEw6gRNrQ7j1ERv3qt6PCuZohJh7XpQ` | ok | 55udxh... | Withdraw | USDS -4,260,548.4810 -> HkGz4K... |
| 16:06:17 | 410344156 | `5euXKK4RakPyMNatYJ2DJG6WSmSy3etcgziMtez9vNCUgfjcZ2fRqKULRcg5oF6iQz4asPm7jxEdWAi9G14kP7b2` | ok | 55udxh... | Withdraw | dSOL -45,292.2090 -> HkGz4K... |
| 16:06:19 | 410344160 | `zbw2s1ZwbRhWKhXFAUcKNLQ9aFkoDaHziEKALpBAdxGW5VtoESbUywR6WdBnhCZssKxZhq2sQaU3dVUBZKcSh5g` | ok | 55udxh... | Withdraw | WETH(Wormhole) -2,200.5937 -> HkGz4K... |
| 16:07:47 | 410344385 | `4LPicGySfnvTVpaeiQfgnPXWQpzFwnrwZuBFujfneHQzo9oo9DKoqq1ec165EdqB2X98uRpWaQT6Y9Zp5MNgrbmK` | ok | 55udxh... | Withdraw | wSOL -125,000.0000 -> 55udxh... |
| 16:08:47 | 410344542 | `3RDMRQYmDi1Zp5HpQ6AQgtm5DiGU7kyqHja2UhNRgjVy3zqy3LJBSFrzv1WewYWEiv4SgmkBMPMefoM4DeTp8omH` | ok | 9sG4XY... | Deposit | CVT +100,000,000.0000 ->  |
| 16:09:28 | 410344647 | `4B74U3NAEXPECf75aviHrDTzC7pNSzkm8Ue4XrdK13bQ3in4NZQVUzvAJJocUFPGXkk9cN3tQUunzebBobZ1N8Q7` | ok | 9sG4XY... | Withdraw | JitoSOL -33,976.5088 -> HkGz4K... |
| 16:10:11 | 410344757 | `62dSBeRAJkCwZzhh1SXEDBrNiGAtKuBeC9tUQjEaADZQGGaWRrPtBc577bUqzPxBzGMGZQN4jVQazd3jiLMbdxyZ` | ok | 9sG4XY... | Withdraw | USDT -2,198,801.4692 -> HkGz4K... |
| 16:10:48 | 410344851 | `wi5ZdTiuxFJVEMhAPmCcTGasCkueSMNVRUKrBM51eDk5S6xGntL3kpvAHcAazZ4MB8b3ZYP1g26nCU6NMd4Buuh` | ok | 9sG4XY... | Withdraw | WBTC(Wormhole) -63.4671 -> HkGz4K... |
| 16:11:29 | 410344954 | `4PQFZh27xnd17cJ2JAjibcEpi8Km9u74yXyeawmqpiebu7McrCrScJi5G9Z1bsYVwXT8B9fiPdkBNxx48GK16JBV` | ok | 9sG4XY... | Withdraw | FARTCOIN -23,365,802.8962 -> HkGz4K... |
| 16:12:18 | 410345080 | `2LHm8G7jh8qJDcbK2qqbabWUVxcL75DZ1oU8dazL5X87t2gNneXadH4fTMEJYUXaKijARcWib5Xjbvb5mP5NXntY` | ok | 9sG4XY... | Withdraw | AvZZF1YaZDziPY2RCK4oJrRVrbN3mTD9NL24hPeaZeUj -2,865,380.7958 -> HkGz4K... |
| 16:13:06 | 410345205 | `2feDLHH88kqJajWeCqFQJKXpjifes9K3irZdG7g9wGzT2b7tnKX2v8da2a2HUnKkknFaMy9nhwukWE7rL5wZZBwb` | ok | 9sG4XY... | Withdraw | mSOL -17,418.9235 -> HkGz4K... |
| 16:14:00 | 410345340 | `3oMDHSUxiECMMJqhJEtea7CyNxsogM9kWgSMu6K9svn7CaCuPDFQWWT7oE5tiARvycuWbfJrdopEdQg2Fz38KDjR` | ok | 3apA2d... | Deposit | CVT +10,000,000.0000 ->  |
| 16:15:20 | 410345546 | `2VfZFSGK7ToC4w3DuYGoEGscfRX61FnHGWD2owDEfM5oWUZ2nAfU3ndTHKVgmT9TQg515u7HmeE3iTi6oQoJmazD` | ok | 3apA2d... | Withdraw | 5oVNBeEEQvYi1cX3ir8Dx5n1P7pdxydbGF2X4TxVusJm -21,241.6156 -> HkGz4K... |
| 16:15:57 | 410345640 | `56A1HvaiVnXMrM9yiqiK6yihvyTeYrZ7sNHYoECgmgbrtP4sNADrWrFaCxZ4hbBxv7Jg7NyT4yafG67SXQMWVesF` | ok | 3apA2d... | Withdraw | bSOL -9,474.3281 -> HkGz4K... |
| 16:16:35 | 410345738 | `4jhg6MYRh2mVEoYDLFQYHK3fBDwU2bdubJ3JC77CKnWkR3DCN1jjfEw2LkCQAnVJen8yEV8ouevtCuDKnzpZruTH` | ok | 3apA2d... | Withdraw | PYTH -583,980.6895 -> HkGz4K... |
| 16:17:14 | 410345834 | `27TkMescskEKB5fSyzXWruYbCcP1J5nn4gTdAZrZaT3SixPKnq9cgUi1X6S4MsgVjHVDy8Rsn6zZXBMxfQBSqVER` | ok | 3apA2d... | Withdraw | zBTC -8.6111 -> HkGz4K... |
| 16:17:53 | 410345935 | `4avaV9DShyfPCBwoYg3etBtQ32EE688HTJidByaUzDCCLCTN8WZGouekRiTCWTnHFRJm1ppgpFEzaB397kWgfe7x` | ok | 3apA2d... | Withdraw | A1KLoBrKBde8Ty9qtNQUtq3C2ortoC3u7twggz7sEto6 -477,375.4151 -> HkGz4K... |
| 16:18:32 | 410346032 | `2XjiuiwSJkoc47NYGD6K1Wcym1rjNX9mMBzYvAWZzB6tCMGdWAe5hCwwWVXcsWK12dm5f9bv7jntJ1e4BggezYFg` | ok | 3apA2d... | Withdraw | JUP -2,622,068.0160 -> HkGz4K... |
| 16:31:24 | 410348002 | `46rDvJxUK7Cj1VoYQCgrquSMd9VQi4NmHjnAWCgxbwxmJ31kAQsavHPbpAVnYx9327Mv5YGoRtCYYJVfZGLiK1EL` | ok | 55udxh... | Deposit | CVT +100,000,000.0000 ->  |
| 16:40:26 | 410349385 | `5b1Cv1yhi6nFPMRf55Rx2TiRsaPctAqixwMPPiurCv2iUhK1dBK9wyBN38KuoRRyBdGs15eqAZMGAaCcUhmw8yCt` | ok | Gew3gr... | Deposit | CVT +20,000,000.0000 ->  |
| 16:42:36 | 410349712 | `5eQ7711sXdQZuj5FBT4WShACwA9mnjhrpm1GJjsbTDH1atCYSUMmuN79Nbes7nHb3rQBnbFEK6FpceRM1kr1VnzH` | ok | Gew3gr... | Withdraw | USDC -8,000,000.0000 -> HkGz4K... |
| 16:43:41 | 410349880 | `3eLfH7XHS4fjYutZ6fpYRTuHC8rwSXYT2pifKwsUjqTYZVT7VZeUpWRci2XmTvtX5iBC3PoMW5iyCB9rYkkDpYBh` | ok | Gew3gr... | Withdraw | USDT -1,810,917.1334 -> HkGz4K... |
| 16:46:25 | 410350293 | `3KkJ2tdoBXvGxzD8cEMqQABP9iJPDrtKLi5EXHcjvGKEiybk61AFgeCd455aA3YWCPVySJdAQ1SQ4fH5eQXE8FUG` | ok | Gew3gr... | Withdraw | USDC -700,000.0000 -> HkGz4K... |
| 16:48:16 | 410350573 | `3Z8i6syq77cNHnQwXyLactsLVxhJdYtpm9umNmXLwKfJMjyXfX8Xds97kCzoEpkefmEXtQYRPVpJAKXosLj9Qs9L` | ok | Gew3gr... | Withdraw | USDS -613,468.4986 -> HkGz4K... |
| 16:52:49 | 410351277 | `5LgPb8foTD7YNH2egvw4AfcRaPDjJwUHVYckH7S15jWWu5rHyqGtx8iQ9WZ2Y6LbjiXY2HsvzxmZzvojhLy4PTcH` | ok | Gew3gr... | Deposit | CVT +5,000,000.0000 ->  |
| 16:55:11 | 410351629 | `2tuP4dNMWuyjw1PZ4nxPBvTYFKxcyq17YmjfzU74NBd54xu8Gthbir5HBwvRyoczwNUevso7ar2gaSTVJTY9ZNF4` | ok | Gew3gr... | Withdraw | USDT -1,638,691.5484 -> HkGz4K... |
| 16:57:48 | 410352026 | `2CsPSL1g2mMzmi7hZsD3w5zdhQ3a1DrDGpwASTk69oNgPyQZMP27uEgWZentmhjEZZRvwJWirLZB1caztRJzodh2` | ok | Gew3gr... | Withdraw | USDC -100,000.0000 -> HkGz4K... |
| 16:58:39 | 410352156 | `3859fsetrJ37PijKNeBeBezhYxjYoNfG6rMixHqCSE53u63asuvnwuPz4fYvzjHkkddzeg7AisXzXnM1VWEveohC` | ok | Gew3gr... | Withdraw | USDS -300,000.0000 -> HkGz4K... |
| 16:59:17 | 410352252 | `AXLqN2e8HYREEcXxowpuFziBHZ4HC8MWoFEp8VBE6w15JJzJa1FRf96Lftza2GXDu2gW1Eov92fgG2bhCdiPTzq` | ok | Gew3gr... | Withdraw | USDS -50,000.0000 -> HkGz4K... |
| 17:00:29 | 410352440 | `3dGStctxviKjP2Tes9H1uUeKWYRA9SHaWCUYEz9wuV3JgEsEWQJcb6s1xrWgWRUPVJuxcuzdGGvRctxDKATncwS6` | ok | Gew3gr... | Withdraw | USDS -30,000.0000 -> HkGz4K... |
| 17:21:23 | 410355647 | `5CEJJKd2Jv2CebDyhMmQVc8gS4rgvJon1ZPSKue3pVnh4pWyzi3LQoWNtzyrhDqMtu2eYNe8eAaopeCHb9R4p8iu` | ok | 55udxh... | Withdraw | CVT -100,000,000.0000 -> 55udxh... |
| 17:24:22 | 410356096 | `4SQY8NynB58SxrYDMyrhj2NSAUTr1qHy9pKkuYViifvRtPMFFWBtEFGKsXjbnXbmB9hN2bgknSKVH1e86vRmVvpL` | ok | 55udxh... | Deposit | CVT +50,000,000.0000 ->  |
| 18:19:53 | 410364578 | `4x5vLBd8nTfWZ8yrsjRjxQYGpAj7RUXc2GuVQF8zJDE7FpLwJCvmD3iQR3EBiLWtBMMQGruMN3w8Xq4Ast6rXxSA` | ok | 55udxh... | Withdraw | CVT -100,000,000.0000 -> EEaX5a... |

The table above lists all CVT-market txs on 04-01 except 25 `LiquidateSpot` txs by bot `amdLor8dLQD2sTbedx8SgbKYbxWpCEtAW9iiZoz4kZX` (17:41–17:43), which appear only in DECODED_drain.txt. All JSON is saved. Explorer: `https://solscan.io/tx/<sig>`.

Summary [TX]:
- **Four attacker Drift authorities**: `55udxh…`, `9sG4XY…`, `3apA2d…`, and `Gew3grkVGP5k2gJpyeEukbXkYHN9RwNyKohFA4XCHMmN`.
- **CVT deposited**: 500M + 100M + 10M + 100M + 20M + 5M + 50M CVT, across 7 deposits.
- **Non-CVT withdrawals**: 28, from 16:06:09 to 17:00:29. The first 19 came between 16:06:09 and 16:18:32, roughly the reported "~12 minutes".
- **Destination**: every withdrawal paid to **HkGz4K…**, except the 125k wSOL one (to 55ud…).
- **First withdrawal**: `2jCAE2SakE…` at 16:06:09, 41,721,062 JLP. This matches Range's "16:06:09, 41.72M JLP" [REPORT].
- **Withdrawal count vs. reports**: reports say 31. I count 28 non-CVT plus 2 CVT withdrawals that touched this market. A withdrawal whose account list did not include market 63 would not appear in this method.
- **Mint labels**: symbols such as JLP and USDC are general-knowledge labels. Unlabeled mints are shown raw.

### 3f. After the drain: Security Council response [TX]

| UTC | Signature | What |
|---|---|---|
| 04-01 16:52:54 / 16:54:24 | `4YMLMRogVXFBGzYKcVNTVpDpr32MA7HqASjX7d56U7G35krthyBHLzGAHRvMEUE5K2zcPvbfjBf2427JX6VLARUn` / `4663UcPbUM4hR18jNnRG1iV97kd8CWnpkMxcryZrr8YHg5bboAj3JEaYCNFvn8vFhJgkCa2UUJaH678KYHfZLdHT` | 7TxY… creates index 8 and 39Jy… approves it. Never executed: the vault is no longer Drift admin, so nothing it signs can act on Drift |
| 04-01 17:02:46 / 17:07:59 | `5W8kczkJjF91Q8J2ELrQ9GaP2T9MBBkStazioWgASYNBFU1YDdgWxiTNXboma2ew2DxMVQXq2MT7oQ6Uv1y4HBsS` / `33buvnY7UPsXFkqxnKJez5t54NdRxiE8ZjovxE8iEaigthaREezKDmEdf1MEQ3YWgfNVisKmY3zzFtEieVqVeHb7` | Index 9 created and approved, same pattern |
| 04-01 20:03–20:06 | `4U4BaAu986dgSLG2pUBqmVd4ZJT8EMG3U5VN4gY76yg5DUeK2TeWujwCy85VvkexNjxysvYut4S6oxwKJvt3FCt3`, `uWMewCkjti6RZK9PT3mVXUqLKr6qZQqEghKQ4cSKMbq22QmA4KTmWjQJCJe2AqJufVaKAh9BW9UKX8e25iGetm6`, `25BkmgEMLFM8EAuXh3ExFUThdaobfiR1i3vktadAuedfMwBvH1S4TKUaGeN2WihPTDcTdZTNAQffrEvTHxiog2RS`, `5XvqRGeqv1KYrRueRgm5W3Ey3kFQabhWEJZhp7n4KRHq6BXp8TTVf1BtTM9MoicrTynBJGm3Cxde882dLyXbzeoS` | 4 × `ConfigTransactionCreate` by 7TxY… fail with Custom error **6020 = `NotSupportedForControlled`**. The multisig has a `config_authority`, so members cannot change their own config by vote. The current account still shows 2-of-5, time_lock 0, the same 5 members (as of 2026-11-26), even though Drift said it "removed the compromised wallet" [REPORT] |

## 4. Code facts

### Drift: `update_admin`
Source: `code/drift/update_admin_excerpt.rs`, pre-incident commit `27e0e0535a72b66d450968532f0f2b148bc5fef7`.

- `update_admin(ctx: Context<AdminUpdateState>, admin: Pubkey)` → `handle_update_admin`. The handler logs `admin: {old} -> {new}` (this exact log appears in 4BKBm…) and sets `state.admin = admin`. It has no other checks: no timelock, no two-step accept, and no validation of the new key.
- `AdminUpdateState` checks only two things: `admin: Signer` and `state` with `#[account(mut, has_one = admin)]`. So whoever is the current `state.admin` can hand admin to any key in one instruction.
- Once admin is held, `InitializeSpotMarket` (admin == `state.admin` or the hot wallet) and `UpdateWithdrawGuardThreshold` (`AdminUpdateSpotMarket`, `has_one = admin`) are likewise single-signer. That is how H7Pi… listed CVT and raised the withdraw guards with no multisig. Excerpts are in `code/drift/spot_market_admin_excerpt.rs`.
- Post-incident commit `e32903bec003e44a2f4387515de4e8bb3a4b4a49` ("comment out all ixs", 2026-04-01T17:36:27Z) comments `update_admin` out of lib.rs.
- Not verified: that the deployed binary matched this source commit.

### Squads v4
Source: `code/squads_v4/`, commit `3a39735d0c56249bf2ce4b16b3229d7be87ad55f` (main, 2026-11-09). This is current main, not necessarily the exact deployed build of 2026-04.

- **time_lock enforcement.** It lives only at execute time, in `VaultTransactionExecute::validate` and `ConfigTransactionExecute::validate`. The proposal must be `Approved { timestamp }` and `now - timestamp >= multisig.time_lock`, else `TimeLockNotReleased`. With time_lock = 0 this is always true, so approve and execute can share one tx. Durable nonces remove the expiry of the signed approvals themselves.
- **proposal_approve.** `ProposalVote::validate` requires a member with `Permission::Vote`, proposal `Active`, and `transaction_index > stale_transaction_index`. `Proposal::approve` sets `Approved{timestamp: now}` once `approved.len() >= threshold`.
- **vault_transaction_execute.** Requires a member with `Permission::Execute` and an Approved proposal past the time_lock. It then CPIs the stored message, signing with the vault PDA seeds (`multisig`, `vault`, `vault_index`). Nothing re-checks *what* the message does; the approvals are the only gate.
- **vault_transaction_create.** Uses `multisig.transaction_index + 1` as the PDA seed and index. This is why the pre-signed tx was bound to index 7.
- **Config changes and time_lock.** `ConfigAction::SetTimeLock` (via `config_transaction_execute`) and `multisig_set_time_lock` (controlled multisigs, `config_authority` signer only) both call `invalidate_prior_transactions()`, which sets `stale_transaction_index = transaction_index`. That makes older proposals un-approvable. `MAX_TIME_LOCK` = 3 months. `config_transaction_create` rejects controlled multisigs with `NotSupportedForControlled` (6020).
- **multisig_create_v2.** Sets threshold, members and time_lock (0 allowed), and `stale_transaction_index = 0`.

## 5. Gaps and caveats

- **The 03-27 "migration" tx was not found.** On-chain, the new council `2LW6…` was created 03-25 16:58 UTC (2-of-5, time_lock 0) and acted as Drift admin by 03-26 03:17 UTC. I did not find the Drift `UpdateAdmin` that moved admin from the old council to vault `AiLG…`. The new admin key is passed as instruction data, not as an account, so it does not appear in the vault's signature history, and scanning the very busy Drift State account on the public RPC was not feasible. I did not identify the old council multisig, or what the reported 03-27 event corresponds to on-chain.
- **Roles of nonces `41zp…`, `5yLr…`, `9n2c…` are unknown.** Their authorities (`45cZ…`, `CZRB…`, `48cV…`) are not members of `2LW6…`. They might be old-council members or attacker keys, but this is unverified. Reports say "4 nonces on 03-23: 2 tied to council members, 2 attacker-controlled" [REPORT]. On-chain, the same funder created 4 that day (one with a current member as authority) and a 5th on 03-30/31 [TX].
- **Not checked:** the CVT oracle arguments in InitializeSpotMarket, and the Raydium pool and wash trading.
- **Not traced:** laundering after HkGz4K… (CCTP, Wormhole, deBridge bridging), and the 03-11 Tornado Cash funding (Ethereum side).
- **USD figures** ($270M to $285M) are [REPORT]. I did not price the withdrawals.
- **Drift's X post** (status 2040611161121370409) returned HTTP 402 and could not be read. Its content is known here only via CoinDesk and The Block. The Range, CoinDesk, TRM and The Block articles contain no signatures or addresses. BlockSec gave the two takeover signatures and `HkGz4K…`. Everything else was found by walking on-chain history from those.
- **RPC rate limits.** The public RPC rate-limited heavily (HTTP 429). I retried with backoff, and every saved JSON was re-checked: none contains a 429 error, and all have a `result` object. The public RPC returned full data for every 2026-03/04 tx requested, including slot-level history, so there was no need to fall back to explorer links.
- **Squads source version.** The Squads source is current `main`, not a verified match of the deployed program. The error-code mapping 6020 = `NotSupportedForControlled` assumes the enum order is unchanged.

## 6. Sources
- BlockSec: https://blocksec.com/blog/drift-protocol-incident-multisig-governance-compromise-via-durable-nonce-exploitation (gave sigs 2HvMSg…, 4BKBm…, and address HkGz4K…)
- Range: https://range.org/blog/inside-the-drift-exploit-how-to-protect-your-protocol-and-multisigs-against-dprk-threat-actors (timeline; first withdrawal 16:06:09 of 41.72M JLP, which matches `2jCAE2…`)
- CoinDesk: https://www.coindesk.com/tech/2026/04/02/how-a-solana-feature-designed-for-convenience-let-an-attacker-drain-usd270-million-from-drift
- TRM Labs: https://www.trmlabs.com/resources/blog/north-korean-hackers-attack-drift-protocol-in-285-million-heist
- The Block: https://www.theblock.co/news/ecosystems/2026-04-02-drift-280m-exploit-zachxbt-circle-396183
- Drift on X: https://x.com/DriftProtocol/status/2040611161121370409 (not retrievable: HTTP 402)
