# Binance hot-wallet theft, 2026-10-29 (multi-chain, about $6.34B)

Collected 2026-11-26. Read-only.

**Ethereum data.** Raw JSON-RPC came from public nodes:
- eth.drpc.org, which served archive state
- ethereum-rpc.publicnode.com
- 1rpc.io

Blockscout's public v2 API (no key) supplied the attacker operator's sent-transaction list and the verified-source record. Every hash below was re-fetched by RPC.

**Solana data.** From api.mainnet-beta.solana.com.

**Safety.** All bytecode was treated as untrusted. It was only read as hex by an opcode-walk scanner (`code/*_bytecode_scan.txt`), never executed or decompiled.

**Confidence labels.**
- CHAIN: confirmed by raw chain data saved here.
- REPORT: report only.
- CHAIN+REPORT: both.

## Official framing (Binance post)

Source: https://www.binance.com/en/blog/community/3229153443759566763

- **Entry:** Unauthorized access to an internal wallet signing service (MPC hot wallets). Initial access chain: a tampered Homebrew install, a fake recruitment repo and a pyenv swap. The 29 Oct attack script ran from a container deployed with a stolen token.
- **Timeline (UTC):**
  - 20:05–20:09: 233.46M XRP
  - shortly after: about 970,500 SOL and 44.2M OP
  - then: 18,270 BTC
  - then: EIP-7702 delegation, "50 signing transactions to manipulate the account nonce"
  - 23:56: final 2,961.9 ETH
  - 30 Oct 00:10: delegation cleared on Binance14 by a 7702 authorization to the zero address
- **Addresses:** The post publishes none.
- **Cited sources:** FBI alert, SANS ISC diary 32942.

## Ethereum: what the malicious code does

Delegate contract `0x63e842b0…6fae` ("Target", Etherscan tag "Binance Hot Wallet Exploiter 24"):
- It is a sweeper meant to run *as* a wallet's code via EIP-7702.
- Every external function is gated by `msg.sender == authorizedCaller`. The authorized caller is hardcoded as `0x7C8601d4…5CA0`; it is the only PUSH20 in the bytecode.

Functions (selectors from the bytecode, names from the openchain signature DB and Etherscan's ABI):

| Function | Selector | What it does |
|---|---|---|
| `sweep(address to, address[] tokens)` | 0x8a179be4 | For `address(0)`, sends the ETH balance minus 1 ETH. For each token, sends its `balanceOf`. Failures emit `SweepItemFailed(address,uint8)`, which appears in the receipts. |
| `withdrawETH(address,uint256)` | 0x4782f779 | Sends ETH. |
| `withdrawToken(address,address,uint256)` | 0x01e33667 | Sends a token. |
| `callExecute(address target, address to, uint256 value, bytes data)` | 0x043ff9d2 | Calls `target.execute(to,value,data)`. Because the code runs as Binance14, any contract that trusts Binance14 as owner/executor obeys it. This drained a separate smart-contract wallet (`0xee7a…`, ERC-1967 proxy, called "Hot Wallet 34" per TRM via dev.to) of 823M USDC. |
| `authorizedCaller()` | 0x97dc97cb | Returns the hardcoded caller. |

Corroboration on chain:
- After the main sweep, Binance14 held exactly 1.0 ETH (167,465.2479 before, 1.0 after; the collector received 167,464.2479).
- After the 23:56 sweep it again held 1.0 ETH (2,962.91 before).
- This matches the "keep 1 ether" logic.

Source caveat: the Etherscan/Blockscout "verified" source (`code/0x63e842b0_Target_reconstructed_source.sol.txt`) is a third-party reconstruction, not the attacker's original. Its header says it was reconstructed from bytecode on 2026-10-30 and is byte-identical except for metadata. Treat function names and logic as high-confidence but not authored by the attacker. I did not recompile to verify.

Rehearsal: earlier the same day the operator did the following:
1. 02:28 UTC: deployed sweeper v1 `0x19bee294…f2bf`. It has the same sweep/withdraw functions but no `callExecute`, and the same hardcoded caller.
2. 13:51 UTC: 7702-delegated two operator-controlled EOAs to v1 and called `sweep`.
3. 15:59 UTC: deployed v2 `0x63e8…`.
4. 16:20–16:47 UTC: delegated a third EOA to v2 and tested `sweep` and `withdrawETH`.

## Addresses (Ethereum)

| Address | Role | Source | Confidence | Saved |
|---|---|---|---|---|
| `0x63e842b054bd624a465454d533c33f573e9c6fae` | **7702 delegate / sweeper v2** (attack contract) | Hypernative, dev.to (nefiswap), Etherscan tag | CHAIN+REPORT | `code/0x63e842b0_sweeper_code_latest.json`, `_at_0x1915151.json` (identical), `_bytecode_scan.txt`, `_selector_lookup_openchain.json`, `_blockscout_smart_contract.json`, `_Target_reconstructed_source.sol.txt` |
| `0x19bee294a6daab49c9e5ab69a5da6c035c70f2bf` | Sweeper v1 (rehearsal) | dev.to (thevenice, truncated) + chain | CHAIN+REPORT | `code/0x19bee294_sweeper_v1_*` |
| `0x7c8601d4645b93cea45f71e118a729332e6b5ca0` | Attacker operator EOA: deployer, type-4 sender, sweep caller, hardcoded `authorizedCaller` | Hypernative, threatlandscape, Etherscan label | CHAIN+REPORT | in tx JSON |
| `0x28C6c06298d514Db089934071355E5743bf21d60` | Binance 14 hot wallet (victim, delegated) | Binance post (name only), dev.to | CHAIN+REPORT | `code/binance14_code_*` |
| `0x5227f603c1ee34ce3c06efe6477003bdfccb2f8c` | Main collector (receives sweeps and 823M USDC) | Hypernative, threatlandscape, dev.to | CHAIN+REPORT | in receipts |
| `0xa97bf7836f8a08f9ed91d41453d371493fae8d10` | Second sweep destination (22:39 and 23:56 sweeps) | chain only | CHAIN | in tx JSON |
| `0xee7ae85f2fe2239e27d9c1e23fffe168d63b4055` | Smart-contract wallet drained via `callExecute` (ERC-1967 proxy); "Hot Wallet 34" per TRM, cited by dev.to | chain + dev.to | CHAIN (label REPORT) | `code/0xee7ae85f_hotwallet34_proxy_*` |
| `0x8532fa14acaf483729c449b8458aeddb900543d4` | Downstream forward address (also in the FBI list) | threatlandscape, dev.to (thevenice), FBI | REPORT | no |

Delegation state, read from archive by `eth_getCode` on Binance14:

| Block | Code |
|---|---|
| 26300752 | `0x` |
| 26300753 | `0xef0100 63e842b0…6fae` |
| 26301895 | `0xef0100 63e842b0…6fae` |
| 26301896 | `0x` |
| latest | `0x` |

The delegation window ran from 20:20:59 on 29 Oct to 00:10:35 on 30 Oct UTC. All CHAIN.

## Transactions (Ethereum)

| Hash | What | UTC / block | Confidence | Saved |
|---|---|---|---|---|
| `0xad99264d5532ae0dd04b2004eebda05f25657e70dacb764f7ac8d4ccd051298b` | **Type-4 set-code tx.** From the operator to Binance14. No value, empty calldata. `authorizationList` has 50 entries, all `address=0x63e8…`, chainId 1, nonces 18914775–18914824. Binance14's nonce was 18914808 at the start of the block, so one authorization matched. Tx index 138. Signer recovery (all 50 recover to Binance14) is per dev.to and was not re-done here. | 2026-10-29 20:20:59 / 26300753 | CHAIN+REPORT | `tx/0xad99264d_setcode_tx.json`, `_receipt.json`, `tx/block_0x1915151_header.json` |
| `0x53bd38b816c23e74134786c29a8c18d792777998a3b9326047b583100e88e2f3` | **Main drain**: `sweep(0x5227…, [65 tokens incl. address(0)])` called on Binance14. 167,464.25 ETH plus 63 ERC-20 Transfer events to `0x5227…` | 20:24:23 / 26300770 | CHAIN+REPORT (Hypernative) | `tx/0x53bd38b8_drain_tx.json`, `_receipt.json` |
| `0xdc102dd89dded5a83f1008906883ffb7c81ff3b7d7965d8c7277d170b5e17481` | `callExecute(0xee7a…, USDC, 0, transfer(0x5227…, 780,000,000 USDC))` | 20:41:23 / 26300855 | CHAIN | `tx/followup_sweeps/0xdc102dd8_*` |
| `0x3b9625b33788daeba68420459ae15bf05c5b3639ccfb8e92067e84b560479ca7` | `callExecute(0xee7a…, USDC, 0, transfer(0x5227…, 43,000,000 USDC))`. Together with the previous row: 823M USDC | 20:59:47 / 26300945 | CHAIN (+ TRM via dev.to for the 823M) | `tx/followup_sweeps/0x3b9625b3_*` |
| `0x31c4c9fe…a91d`, `0x55ba4dab…0556` | Re-sweeps of new deposits to `0x5227…` (23 and 14 tokens) | 21:04, 21:44 | CHAIN | `tx/followup_sweeps/` |
| `0x4a4aed833556814c16fe176fc8abc70ce124eadc73da3bcdf42a67ef44f9ad6b` | Re-sweep of 124 tokens to `0xa97b…` | 22:39:35 / 26301444 | CHAIN | `tx/followup_sweeps/0x4a4aed83_*` |
| `0x50599285…1f1f`, `0xe016ae73…af23`, `0x83320207…bda`, `0x698dac6c…39f3`, `0xac08e569…da19` | Low-gas `sweep` calls (no transfers) | 23:36–23:54 | CHAIN | `tx/followup_sweeps/` |
| `0x4395d51dc3f3c51230329efc3548f74edbced353ff3f795c517cc57fa650f89b` | Final ETH-only sweep to `0xa97b…`. Binance14 went from 2,962.91 ETH to 1.0, so about 2,961.9 ETH; this matches Binance's "23:56 final 2,961.9 ETH" | 23:56:47 / 26301828 | CHAIN+REPORT | `tx/followup_sweeps/0x4395d51d_*` |
| `0xafbf94c92a8d749988411669fa14d4f8866d9b4420b4ebd299f28e958dac7209` | **Binance's revocation**: type-4 self-tx by Binance14 with authorization to `0x000…000` (nonce 18914904). Code cleared | 2026-10-30 00:10:35 / 26301896 | CHAIN+REPORT | `tx/0xafbf94c9_clear_delegation_*` |
| `0x97408e7562eb2b28efcd24ba01609607b5749bc89448d007fa8b50ecf290329c` | Deploys sweeper v2 `0x63e8…` | 15:59:11 / 26299449 | CHAIN (+ Etherscan) | `tx/0x97408e75_sweeper_deploy_*` |
| `0x6b76e8748ba1c6bc81e674c830a0b3603db6bde04ec4bd4a2d3126c1a12706d8` | Deploys sweeper v1 `0x19be…` | 02:28:59 / 26295416 | CHAIN+REPORT | `tx/pre_attack_rehearsal/` |
| `0x16b5acc3…9dca`, `0xec5af21d…21d9` | Rehearsal type-4 txs delegating operator test EOAs `0x8378…fBc3` and `0x9C29…bB6B` to v1 | 13:51 | CHAIN | `tx/pre_attack_rehearsal/` |
| `0xb2148eb8…5782`, `0x7c5206cb…e95d` | Rehearsal type-4 txs delegating test EOA `0x43AE…04BD` to v2. The second is named in dev.to (thevenice) | 16:20, 16:25 | CHAIN+REPORT | `tx/pre_attack_rehearsal/` |

Explorer links follow the pattern `https://etherscan.io/tx/<hash>` and `https://etherscan.io/address/<addr>`.

## Solana

### Addresses

| Address | Role | Source | Confidence |
|---|---|---|---|
| `AffzFDKZbyMiU11zmVBoAqD25ugpr7xoWWyRyGigBEaU` | Attacker SOL receiving address | FBI alert (full address; the only Solana address listed); dev.to/thevenice (truncated `AffzFD...BEaU`, 970,522 SOL); Arkham/Lookonchain (via BigGo) | CHAIN+REPORT |
| `5tzFkiKscXHK5ZXCGbXZxdw7gTjjD1mBwuoFbhUvuAi9` | Sole signer and source of every inbound transfer. A System-owned wallet, still holding about 65.86 SOL. Presumed to be the Binance Solana hot wallet; Binance says "Solana hot wallets sent ~970,500 SOL". I found no public label for it | chain | CHAIN (label is inference) |

### Inbound transactions

All five are plain System Program `transfer` instructions, legacy transactions, signed by `5tzF…` alone. Raw `getTransaction` (jsonParsed) responses are in `tx/solana/<sig10>.json`.

| Signature | UTC | SOL |
|---|---|---|
| `5YvwLFWubH1ob8JCNDLbPVioC3jtEZ8Maoz5WhNAs5cc8n9V2BjTWbixt6Ny5mddAKkN2SWJUR9y5kzede3ZTqk2` | 2026-10-29 20:10:18 (slot 463010532) | 965,455.1 |
| `333sZJXN6DQPBAu9QZBw9cBrkA7KFLRVshPLcekDgag8X2dQVWRpcR9hHKfmxabtfkwFcXeD5ihmP6zqmxtMv3Rc` | 20:10:19 | 1,266.7 |
| `aLaoSjVuU8kjz5UnYxLGviQCEnT5ByStWLuBF4ghpGp62uqAwFpYyLUG5gDuLxXKMY8VBEMk18SRB89178PfxhD` | 20:26:20 | 1,266.7 |
| `3w5U9bXj8F61J3cNFwbccVzhscyqWP3NewgtxhmUmZFX9fhVDNosjBQtMi1pdpKRrdVtmGzXUDpzfEBbhQffNXap` | 20:28:16 | 1,266.7 |
| `2z7xv3JU6BCGSFkCtaovquFxn9BhfyL7WK7hmxjj2FtokMxEk1yfnVHfzDmBDQiZ2VZjr4dgwTApRuD4dZ5WhkeC` | 20:33:29 | 1,266.7 |
| **Total** | | **970,521.9** |

The total matches Lookonchain's 970,522 and Binance's "about 970,500". CHAIN.

### Mechanism visible on chain

- **No exotic mechanism.** There is no program, no delegation and no authority change. The hot wallet's own ed25519 key (or the signing service holding it) signed ordinary System transfers to the attacker.
- **Solana has no EIP-7702 analogue for this.** On chain, the theft is indistinguishable from a legitimate withdrawal except for its destination and size. The compromise lives entirely off-chain, in the signing service.
- **The pattern looks automated.** One sweep of almost the whole balance was followed by repeated identical 1,266.7 SOL transfers over about 23 minutes (20:10–20:33). This is an inference: the script likely re-swept as the wallet was refilled, or used fixed-size chunks.

### Other activity on the address

- The address has 1,926 signatures in total, as of 2026-11-26; current balance is 0.027 SOL.
- After 20:33 on 29 Oct, most transactions are third-party dust, spam-token and ATA-creation transactions signed by other keys.
- Signature lists are saved in `tx/solana/AffzFD_signatures_page*.json`.

### Outflows

These outflows were signed by `AffzFD…` itself and found by scanning the 1 Nov signatures. All are plain System transfers. Raw responses are in `tx/solana/outflows/`.

| Signature | UTC | To | SOL |
|---|---|---|---|
| `631PmagKNao2aBzHRaRqWmZUQ4tTBTwd9ESxa91wLLwzLQUS7p1K4oEaKFANa1WfoHga2zmGGqteQkGYv2EYgwGV` | 2026-11-01 09:38:28 | `Eze86Ngj2Ue4xKBbTHgXbhm22xnVF4aTxKrhUuVNDrrD` | 7 (test) |
| `66E4StZmw1pg37uxdGNTTt8gZHQBh3r6nG7ba4TtTJp2ZLSa6HfDAGewFUNE856EYzUpWzkF37T7TpBMUCPk6wkx` | 09:39:08 | `Eze86Ngj…DrrD` | 485,270 |
| `4i9jYzQtoervrw1P4YoLLtYsaBBLMonkvV4Q3BBdSh9YtzbXkFWdGHi1GLWEYnGDxFZ1DLDqFNVSzWcH49Gv9kaJ` | 10:09:37 | `7SDuVQ2SkaHBURbxzyXAr8coNcLV2ZuSLkteoRYfQ2fK` | 838.41 |
| `3joFqGpBiC8kgRbRR8njJTjmqxFYqLLDd7sAzDYDRMydifuWbT5EjdTdvA9TMoJdtVKpJ3AM5ZEBmddm2sDMK557` | 10:26:33 | `7SDuVQ2…Q2fK` | 854.92 |
| **Total** | | | **486,970.33** |

- **Match to reporting:** The total equals Lookonchain's "486,970 SOL moved within an hour on Sunday", 1 Nov 2026, via BigGo. CHAIN+REPORT.
- **Relay leg not traced:** Lookonchain says the SOL was routed through Relay Protocol into BTC. I did not trace `Eze86…` or `7SDu…` onward, so the Relay hop is REPORT only.
- **Remainder not located (gap):**
  - About 483,550 SOL left the address after 1 Nov; the balance is now 0.027 SOL.
  - Those outflow transactions were not located.
  - Only the 1 Nov signatures were scanned, because mainnet-beta rate limits allow roughly one `getTransaction` every 5–15 s.
  - Candidates are in the 30 Oct–4 Nov signature pages saved here.

## Sources

- Binance post: https://www.binance.com/en/blog/community/3229153443759566763
- Hypernative: https://www.hypernative.io/insights/blog/inside-the-largest-crypto-theft-of-all-time-the-6-3b-binance-hot-wallet-drain (sweeper address, set-code and drain hashes, function behaviour)
- dev.to (nefiswap), raw-chain analysis: https://dev.to/nefiswap/reading-the-binance-eip-7702-attack-from-raw-chain-data-2pf2
- dev.to (thevenice): https://dev.to/thevenice/how-a-53b-binance-hot-wallet-hack-worked-eip-7702-50-signatures-and-a-37-minute-race-2lea (v1, rehearsal, truncated Solana address)
- TRM Labs: https://www.trmlabs.com/resources/blog/north-korea-steals-usd-6-36-billion-from-binance-in-the-largest-hack-in-history (mechanism, 167,464 ETH / 63 tokens, 970,500 SOL; no addresses)
- threatlandscape.io: https://threatlandscape.io/blog/binance-hot-wallet-compromise-eip-7702-delegation
- FBI alert (608 EVM addresses, BTC addresses, one Solana address): https://www.fbi.gov/investigate/cyber/alerts/2026/north-korea-responsible-for-6-billion-binance-attack. Saved as `source_pages/fbi_alert_2026_binance.html` (untrusted HTML; do not open in a browser from disk). Note: the core 7702 addresses (`0x63e8…`, `0x7c86…`, `0x5227…`) are **not** in the FBI list as fetched.
- BigGo / Lookonchain (via article): https://finance.biggo.com/news/d92cae4d-001a-4a69-ad95-7142054f6dd8 (486,970 SOL moved via Relay to BTC; cluster held 970,522 SOL)
