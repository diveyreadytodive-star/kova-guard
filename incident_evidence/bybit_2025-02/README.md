# Bybit cold-wallet theft, 2025-02-21 (Ethereum, about $1.46B)

Collected 2026-11-26. Read-only. Raw JSON-RPC responses come from public nodes: eth.drpc.org (archive state), ethereum-rpc.publicnode.com and 1rpc.io. Blockscout's public v2 API (no key) supplied the attacker EOA's sent-transaction list and contract-creation mapping. Every hash below was then re-fetched by RPC. All bytecode is untrusted data. It was only read as hex by a small opcode-walk scanner (`*_bytecode_scan.txt`), never executed or decompiled.

Confidence legend:
- **CHAIN**: confirmed by raw chain data saved here.
- **REPORT**: stated by a report, not independently verified.
- **CHAIN+REPORT**: both.

## Mechanism (from reports, checked against chain)

1. The attacker compromised a Safe{Wallet} developer machine and tampered with `_app-52c9031bfa03da47.js`, which `app.safe.global` served from Safe's AWS S3 bucket. Sources: Sygnia, Safe statement, Elastic, SlowMist.
2. The injected JS was conditional. Per Sygnia and Elastic, it activated only when the Safe was Bybit's cold wallet or one other, attacker-linked address.
3. When active, it swapped the transaction the signers saw for a hidden one: `execTransaction(to=0x9622…, value=0, data=transfer(0xbDd0…,0), operation=1 DELEGATECALL)`. Signers believed they were approving a routine transfer.
4. About two minutes after the theft, the tampered JS was restored to a clean version (Sygnia).
5. The DELEGATECALL ran `0x9622…`'s `transfer(address,uint256)` in the Safe proxy's storage context. That function does a single SSTORE of `_to` into slot 0 (Verichains pseudocode `stor0 = _to`).
6. Slot 0 of a Safe proxy is `masterCopy`, the implementation address. Overwriting it replaced the Safe v1.1.1 logic with the attacker's `0xbDd0…`.
7. The new implementation exposes `sweepETH(address)` and `sweepERC20(address,address)`, gated to the attacker EOA, which is hardcoded in its bytecode. The attacker then called these directly, with no further multisig approval, and drained 401,346.77 ETH plus stETH, mETH, cmETH and USDT.

## Addresses

| Address | What it is | Source | Confidence | Raw data saved |
|---|---|---|---|---|
| `0x1Db92e2EeBC8E0c075a02BeA49a2935BcD2dFCF4` | Bybit ETH cold wallet (Safe proxy) | Verichains, SlowMist, CertiK | CHAIN+REPORT | `code/safe_proxy_code_latest.json`, slot-0 reads |
| `0x34cfac646f301356faa8b21e94227e3583fe3f5f` | Legitimate masterCopy before the attack (Blockscout name "GnosisSafe", solc 0.5.14 = Safe v1.1.1) | Verichains; slot 0 at block 21895237 | CHAIN+REPORT | `code/safe_slot0_masterCopy_at_0x14e1845.json` |
| `0x96221423681A6d52E184D440a8eFCEbB105C7242` | Attacker "transfer" contract, the DELEGATECALL target. 172 bytes runtime, only selector `a9059cbb` `transfer(address,uint256)`, one SSTORE: it writes `_to` to slot 0 | CertiK, SlowMist, Verichains | CHAIN+REPORT | `code/0x96221423_transfer_contract_code_latest.json`, `_bytecode_scan.txt` |
| `0xbDd077f651EBe7f7b3cE16fe5F2b025BE2969516` | Malicious implementation. Exposes `sweepETH(address)` (0x1163b2b0) and `sweepERC20(address,address)` (0x582515c7) and hardcodes the attacker EOA as the only caller. Still in the Safe's slot 0 today | Sygnia, SlowMist, CertiK | CHAIN+REPORT | `code/0xbDd077f6_malicious_impl_code_latest.json`, `_bytecode_scan.txt`, `code/safe_slot0_masterCopy_at_0x14e1846.json` / `_latest.json` |
| `0x0fa09c3a328792253f8dee7116848723b72a6d2e` | Attacker EOA. Deployed both contracts, submitted the execTransaction, called the sweeps | Verichains ("hacker address") | CHAIN+REPORT | in tx JSON |
| `0x47666fab8bd0ac7003bce3f5c3585383f09486e2` | Receiving address for all sweeps | sweep calldata and Transfer logs | CHAIN | `tx/sweeps/*` |
| `0x2444c026EbE6d476e97bAeB003071bea9C13A953` | Third contract deployed by the attacker EOA on 2025-02-18 15:39 UTC. Same sweep selectors and same hardcoded EOA as `0xbDd0…`. Probably an earlier build of the implementation (inference) | chain only | CHAIN | `code/0x2444c026_unknown_deploy_code_latest.json`, `_earlier_impl_bytecode_scan.txt` |
| `0x19C6876E978D9F128147439ac4cd9EA2582cd141`, `0x509b1eDa8e9FFed34287ccE11f6dE70BFf5fEF55` | Safes the attacker EOA operated on 2025-02-18/20: execTransaction, sweepETH and sweepERC20 rehearsals. May be the "attacker-linked address" in the JS activation check; no report I could read names it | Blockscout tx list | CHAIN (role is inference) | not saved individually |

Tokens drained (symbols read by `eth_call symbol()`):
- stETH `0xae7ab965…fE84`
- mETH `0xd5F7838F…0ADfa`
- cmETH `0xE6829d9a…e8fA`
- USDT `0xdAC17F95…1ec7`

## Transactions

| Hash | What | Time (UTC) / block | Confidence | Saved |
|---|---|---|---|---|
| `0x46deef0f52e3a983b67abf4714448a41dd7ffd6d32d32da69d62081c68ad7882` | Malicious `execTransaction` (0x6a761202) on the Bybit Safe, sent by `0x0fa0…`. Decoded: to=`0x9622…`, value 0, data=`transfer(0xbdd077…,0)`, **operation=1 (DELEGATECALL)**, safeTxGas=0xb2b2. Effect: slot 0 changes from `0x34cf…` (block 21895237) to `0xbdd0…` (block 21895238) | 2025-02-21 14:13:35 / 21895238 | CHAIN+REPORT | `tx/0x46deef0f_execTransaction_tx.json`, `_receipt.json` |
| `0x25800d105db4f21908d646a7a3db849343737c5fba0bc5701f782bf0e75217c9` | `sweepERC20(USDT, 0x4766…)`: 90 USDT test sweep | 14:15:11 / 21895246 | CHAIN+REPORT (Verichains) | `tx/sweeps/0x25800d10_*` |
| `0xb61413c495fdad6114a7aa863a00b2e3c28945979a10885b12b30316ea9f072c` | `sweepETH(0x4766…)`. Safe ETH balance went from 401,346.7689 at block 21895250 to 0 at block 21895251 | 14:16:11 / 21895251 | CHAIN+REPORT | `tx/sweeps/0xb61413c4_*` |
| `0xa284a1bc4c7e0379c924c73fcea1067068635507254b03ebbbd3f4e222c1fae0` | `sweepERC20(stETH)`: 90,375.5479 stETH | 14:16:11 / 21895251 | CHAIN | `tx/sweeps/0xa284a1bc_*` |
| `0xbcf316f5835362b7f1586215173cc8b294f5499c60c029a3de6318bf25ca7b20` | `sweepERC20(mETH)`: 8,000 mETH | 14:16:11 / 21895251 | CHAIN | `tx/sweeps/0xbcf316f5_*` |
| `0x847b8403e8a4816a4de1e63db321705cdb6f998fb01ab58f653b863fda988647` | `sweepERC20(cmETH)`: 15,000 cmETH | 14:16:11 / 21895251 | CHAIN | `tx/sweeps/0x847b8403_*` |
| `0x84cd9d6cb84df9df4be638899f4a56053ed98042febd489ef3d51a3ed3652d40` | Deploys `0x9622…` | 2025-02-18 15:39:11 / 21874208 | CHAIN | `tx/deploys/0x84cd9d6c_*` |
| `0xd856376c6c3f1170af98371c43e0c4b2c7b94e1f54772222063497ec465949ff` | Deploys `0x2444…` | 2025-02-18 15:39:11 / 21874208 | CHAIN | `tx/deploys/0xd856376c_*` |
| `0xc47ac9038127cef763a1c9a33309a645c5a4fa9df1b4858634ae596ccc2aee5e` | Deploys `0xbDd0…` | 2025-02-18 18:00:35 / 21874913 | CHAIN | `tx/deploys/0xc47ac903_*` |

Explorer links follow the pattern `https://etherscan.io/tx/<hash>` and `https://etherscan.io/address/<addr>`.

## Malicious JS (Safe{Wallet} front-end)

- **File:** `https://app.safe.global/_next/static/chunks/pages/_app-52c9031bfa03da47.js`, named by Sygnia and by Elastic citing Sygnia. A cside write-up names `_app-4f0dcee809cce622.js` instead. That is unresolved, but the primary forensic report says 52c9….
- **Wayback captures:** CDX metadata only, saved in `js/wayback_cdx_app-52c9031bfa03da47.json`. Same-URL captures have different digests:
  - 2025-02-19 11:19:19: `U5AK4QNT…`
  - **2025-02-19 17:29:05**: `FSGTBQCO…`, length 1,010,322. This matches "a Feb 19 snapshot showing malicious code" (Sygnia, Elastic). Inference, not verified.
  - 2025-02-22: clean again (`66JLC44O…`)

  The archived copy would be at `https://web.archive.org/web/20250219172905js_/https://app.safe.global/_next/static/chunks/pages/_app-52c9031bfa03da47.js`.
- **No text excerpt secured.**
  - Sygnia shows the code only as an image (Figure 7).
  - The NCC Group and SlowMist pages returned HTTP 403 to the fetcher.
  - Elastic, dev.to and cside describe the logic in prose only.
  - I did not download the 1 MB archived JS, because the brief limited it to a report-quoted excerpt.
- **What the JS did, paraphrased from Sygnia and Elastic:**
  1. Checked whether the connected Safe address was Bybit's cold wallet or the attacker-linked address.
  2. If so, replaced the to/operation/data fields of the transaction being signed with hardcoded values: DELEGATECALL to `0x9622…`, data `transfer(0xbdd0…,0)`.
  3. Bypassed validation so the UI still showed the original transaction.
  4. Removed itself about two minutes after execution.

## Sources

- Verichains: https://blog.verichains.io/p/technical-analysis-of-the-bybit-hot (addresses, `stor0 = _to`)
- Sygnia: https://www.sygnia.co/blog/sygnia-investigation-bybit-hack/ (JS file, S3, timing, `0xbdd0…`)
- Elastic: https://www.elastic.co/security-labs/threat-command/bit-bybit
- CertiK: https://www.certik.com/resources/blog/bybit-incident-technical-analysis
- SlowMist: https://slowmist.medium.com/slowmist-hacker-techniques-and-questions-behind-bybits-nearly-1-5-billion-theft-09f0b59da2e2 (search snippet only; 403 on fetch)
- Selector names: `code/selector_lookup_openchain.json` (api.openchain.xyz signature DB)
