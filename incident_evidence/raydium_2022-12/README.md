# Raydium AMM v4: compromised Pool Owner key, `SetParams` + `WithdrawPnl` drain (2022-12-16)

Collected 2026-11-26 from public RPC. It was read-only.
- `tx/<sig>.json` is the raw `getTransaction` response.
- `tx/address_sigs/` holds 2 pages (2 x 1000) of `getSignaturesForAddress` for the owner key `HggGr...`.
- `code/raydium_amm_admin_handlers_excerpt.rs` holds verbatim excerpts, with the commit and URL in its header.

Sources:
- [C] https://www.certik.com/blog/raydium-protocol-exploit-incident-analysis. It gives tx `3iyVof...`, the attacker `AgJddDJ...`, the owner `HggGr...`, the AMM authority `5Q544...`, and a truncated example "5gjJdnF".
- [H] https://hackmd.io/@prastut/BkbKKIll2. It gives the same tx and addresses.
- [M] The Raydium post-mortem https://raydium.medium.com/detailed-post-mortem-and-next-steps-d6d6dd461c3e returned HTTP 403 and was not read. A search-result summary of it says `withdrawPNL` and "need take" values were abused.
- [RPC] Means found or decoded by me.

## Key transactions (raw JSON saved, confirmed by tx data)

All are signed by `HggGrUeg4ReGvpPMLJMFKV69NTXL1r4wQ9Pk9Ljutwyv` (the pool owner) and call AMM v4 `675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8`. The pool `58oQChx4yWmvKdwLLZzBi4ChoCc2fqCUWBkwMihLYQo2` is the SOL/USDC AMM. Its coin vault is `DQyrAcCrDXQ7NeoqGgDCZwBvWDcYmFCjSb9JtteuvPpz` (wSOL) and its pc vault is `HLmqeL62xR1QoZ1HKKbXRrdN1p3phKpxRMb2VVopvBBz` (USDC).

### `5gjJdnFHzZzv8ar27YHvJYYHZ1ZQkinpd8dEERApm5fseVh2CDYhXJj9jHHNfhQSrtoeDzsmmRemSu7xnjnSbnay`

2022-12-16 10:11:58, slot 167192704. This is the earliest attack tx on the owner key. CertiK's truncated "5gjJdnF" matches it. Source: C (prefix) + RPC (full signature).

- [0] AMM tag 6 = **SetParams, param=19**, accounts [amm, amm_authority, owner].
  - The payload is 136 bytes = 17 u64 LE: 15 zeros, then `2732435227192` and `246918255563181`.
  - Those two values equal the pool's USDC and wSOL vault balances at that moment (2,732,435.227192 USDC; 246,918.255563181 SOL).
- [1] and [2] create the attacker's ATAs (owner `AgJddDJ...`) for wSOL `ARdLWiH5sztM3CWqu9PTyTbRqvb6MCVhZYzhC7vHHwPC` and USDC `2EonRVyLzLHpHp8mX7sU5HNPamEaSgSKwuDk4N5r9QcJ`.
- [3] AMM tag 7 = **WithdrawPnl**.
  - Log: `need_take_coin:0, need_take_pc:0` before the computation.
  - After `calc_take_pnl` the log shows `delta_x:3120906142061, delta_y:232210113581, need_take_coin:232210113581, need_take_pc:3120906141`.
  - Transfers: 232.210 SOL and 3,120.906 USDC from the vaults to the attacker ATAs.

### `3Vm4a5nUZpBkSppTEdoFCSuJ98Msk2TpRp3e2KrijjRKiXkSLBFVdvA2rZewcQuyizFmZsyECQCfFAast7E9m1xJ`

2022-12-16 12:37:51. Source: RPC.

- [0] SetParams param=19 with a 16-byte payload `4493115770, 334452592342`.
- [1] WithdrawPnl. Log: `need_take_coin:334452592342, need_take_pc:4493115770`.
- Transfers: 334.453 SOL and 4,493.116 USDC to the attacker.
- **The SetParams values are exactly the amounts withdrawn.** The attacker wrote `need_take_pnl_pc`/`need_take_pnl_coin` directly.

### `3iyVofF2PSaVFMzXaUbAwp3J19s43mRg8MuZHwFJs3bHhMCVciuSx5MWnztoXeJfjdTDu2JqWZa7p55LyEiqd8sw`

2022-12-16 14:13:59. This is the example cited by C and H.

- [0] SetParams param=19. The data decodes as `06 13 | c1072d8a00000000 | 144af94029000000`, which is u64 `2318206913` (pc) and `177183738388` (coin).
- [1] WithdrawPnl. Log: `withdrawpnl need_take_coin:177183738388, need_take_pc:2318206913`, delta 0.
- Transfers: 177.184 SOL and 2,318.207 USDC from the vaults to `ARdLWiH5...` and `2EonRVyL...` (owner `AgJddDJ...`).

### `xza6DL7GKZAPUKJm9dHwJwqBM7rVUSuHMh8e36vzo4kXksafFTRcNCNK9hUec1DhvVKzR6QuwBX1vjDX3D188E9`

2022-12-16 16:27:28. Source: RPC.

- Co-signed by `BF7WPtJLYV24s6oS4Qg7PaH9vjUGhS9xN3nFs2jn6hJt` and HggGr.
- Raydium CLMM (`CAMMCzo5YL8w4VFF8KVHrK22GGUsp5VTaW7grrKgrWqK`) `TransferRewardOwner` on `HS245zT4sjkzrhzqiNDr1WWpqbd9FDisiU61sUsf8MnV`.
- This is likely Raydium's own remediation, moving authority off the leaked key. That reading is an inference and is not attack activity.

Explorer links use the form `https://solscan.io/tx/<sig>`.

The owner key's activity on 2022-12-16 is about 1,200 txs between 10:11 and 14:xx UTC: 139 in hour 12, 333 in hour 13, 504 in hour 14, plus those before. That is consistent with C's "~1,000 transactions". Each tx is the SetParams(19) + WithdrawPnl pair. Only 3 attack samples were fetched; the full list is in `tx/address_sigs/`. Other pools hit (8 per reports) were not enumerated.

## Program code (`code/`)

- Repo: https://github.com/raydium-io/raydium-amm. Commit `b186b06df99f40a679264eb8937aa124eacaa679` (2023-12-25) is the **first public source commit, one year after the exploit**. It was fetched unauthenticated via raw.githubusercontent.com. Nothing was built or executed.
- `AmmParams` in that source stops at id 17. **param 19, which the exploit used, does not exist there.** The published `process_set_params` also requires 16 accounts and `config_feature::amm_owner` = `GThUX1Atko4tqhN2NaiTazWSeFWMuiUvfFnyJyUghFMJ`. The attack instruction passed only 3 accounts.
- So the exploited 2022 SetParams branch was removed. This is consistent with Raydium saying it upgraded the program to remove that admin control.
- `process_withdrawpnl` in the published source still emits the same `withdrawpnl need_take_coin:..., need_take_pc:...` log lines seen in the 2022 txs. It transfers `amm.state_data.need_take_pnl_coin/pc` from the vaults to the caller-supplied pnl token accounts, then zeroes them. It also checks `pnl_owner_info.is_signer && (key == amm_owner || key == amm_config.pnl_owner)`. These are the abused semantics.
- The excerpts include `AmmParams`, `StateData` (need_take fields), the `unpack` for tags 6 and 7, `process_withdrawpnl` and `process_set_params`, each with a line-anchored GitHub URL.

## Addresses

| Address | Role | Source | Confidence |
|---|---|---|---|
| `HggGrUeg4ReGvpPMLJMFKV69NTXL1r4wQ9Pk9Ljutwyv` | compromised Pool Owner / pnl owner (signer of all drain txs) | C, H | confirmed |
| `AgJddDJLt17nHyXDCpyGELxwsZZQPqfUsuwzoiqVGJwD` | attacker receiving wallet (owner of the receiving ATAs) | C, H | confirmed |
| `ARdLWiH5sztM3CWqu9PTyTbRqvb6MCVhZYzhC7vHHwPC` / `2EonRVyLzLHpHp8mX7sU5HNPamEaSgSKwuDk4N5r9QcJ` | attacker wSOL / USDC ATAs | RPC | confirmed |
| `5Q544fKrFoe6tsEbD7S8EmxGTJYAKtTVhAW5Q5pge4j1` | Raydium AMM v4 authority PDA (vault owner) | C | confirmed |
| `675kPX9MHTjS2zt1qfr1NYHuzeLXfQM9H24wFSUt1Mp8` | Raydium AMM v4 program | RPC | confirmed |
| `58oQChx4yWmvKdwLLZzBi4ChoCc2fqCUWBkwMihLYQo2` | SOL/USDC AMM pool (victim) | RPC | confirmed |
| `DQyrAcCrDXQ7NeoqGgDCZwBvWDcYmFCjSb9JtteuvPpz` / `HLmqeL62xR1QoZ1HKKbXRrdN1p3phKpxRMb2VVopvBBz` | pool coin (wSOL) / pc (USDC) vaults | RPC | confirmed |
| "5ndLnEY" (truncated), "0x70479", "0xb98ac" | other attacker accounts per C | C | report only, truncated |

## Gaps

- The deployed Dec-2022 program source with param 19 is not public, so the exact handler code that was abused is not available.
- The first tx's 136-byte payload layout is not mapped to named fields. Its last two values equal the vault balances, but which struct it wrote is unverified.
- The Raydium Medium post-mortem (403) was not read directly.
- Only 1 of the 8 pools is evidenced.
