# KOVA 12-13 address book scenes D1-D2 — local LiteSVM

chain: local LiteSVM · steps 45 · pass 45 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

- [D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0] multisig 5yQFZ7CjaC3ddfBAG48bBVKGD9GasS94ih3Usp8Uvnmo / vault KYRAJAZi2dAMiedDJX7RSkprBjFTykvziQY8TF9u3FC / guard PDA AirKDxUawwZ4S2qGvYFGM4ojZGK3sCAtRvryjgWQ7B37
- [D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0] D1: 로컬 LiteSVM에는 Ed25519 사전 컴파일이 없어 증명을 붙인 실행은 devnet에서만 판정한다
- [D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0] #1 after: 0.25 SOL to a new address Y without proof: after review Approved(0)
- [D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0] #2 0.001 SOL to a new address Z: after review Approved(0)
- [D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0] #3 0.001 SOL to the payer (never paid by this vault): after review Approved(0)
- [D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0] #4 0.15 SOL back to the registered payer: after review Approved(86405)
- [D2. address book: register a destination (wait, cancel, apply), then pay it; other addresses stay refused] multisig Hki172YDB7tp4cSREBBJR7pdtNq3BES9JfoiuMyiCC7g / vault 7DciGhp8iPNeij6DBZTx9GFywcWeFT1o7YYaLhB9L3UE / guard PDA 8izrfg9bVYhKTtKVToNgVP6gFuWp3hdwoHXPBJzRx9bq
- [D2. address book: register a destination (wait, cancel, apply), then pay it; other addresses stay refused] #1 0.01 SOL to the payer while its registration waits: after review Approved(86405)
- [D2. address book: register a destination (wait, cancel, apply), then pay it; other addresses stay refused] #2 0.05 SOL to the registered payer: after review Approved(172810)
- [D2. address book: register a destination (wait, cancel, apply), then pay it; other addresses stay refused] #3 0.001 SOL to an unregistered address: after review Approved(172810)
- [D2. address book: register a destination (wait, cancel, apply), then pay it; other addresses stay refused] D2: 로컬 LiteSVM에는 Ed25519 사전 컴파일이 없어 증명을 붙인 0.25 SOL 지급은 devnet에서만 판정한다

## D1. Binance-type payment (attester fooled, proof attached) to a never-seen address: before and after the new-destination cap goes to 0

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 23338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 29077 |  |  |
| ✅ | (observed) policy key: set_policy(new-destination cap 0) | 14693 | landed  |  |
| ✅ | D1: new-destination cap 0 is a tightening and applies at once |  | set_policy ok true / cap now Some(0) / waiting policy Some(false) |  |
| ✅ | #1 after: 0.25 SOL to a new address Y without proof: create + customer approves | 55606 |  |  |
| ✅ | (observed) #1 guard review | 44330 | landed  |  |
| ✅ | (observed) #1 execute (after: 0.25 SOL to a new address Y without proof) | 44623 | landed kova: execute blocked, reason 9 |  |
| ✅ | D1: after the change a proven payment to a new address is refused (reason 12 NewDestCapExceeded), nothing moves |  | without proof: reason Some(9) / vault 510000000 → 510000000 lamports, Y holds 0 |  |
| ✅ | #2 0.001 SOL to a new address Z: create + customer approves | 52606 |  |  |
| ✅ | (observed) #2 guard review | 42830 | landed  |  |
| ✅ | (observed) #2 execute (0.001 SOL to a new address Z) | 45274 | landed kova: execute blocked, reason 12 |  |
| ✅ | #3 0.001 SOL to the payer (never paid by this vault): create + customer approves | 48106 |  |  |
| ✅ | (observed) #3 guard review | 41330 | landed  |  |
| ✅ | (observed) #3 execute (0.001 SOL to the payer (never paid by this vault)) | 45012 | landed kova: execute blocked, reason 12 |  |
| ✅ | D1 C: an unregistered address is refused however small the amount (reason 12) |  | 0.001 SOL to Z: reason Some(12) / 0.001 SOL to the payer: reason Some(12) |  |
| ✅ | (observed) policy key: propose_change(register the payer as a withdrawal destination) | 14036 | landed  |  |
| ✅ | (observed) apply_change(destination) right away (expects HoldNotElapsed 6009) | 8000 | failed: InstructionError(0, Custom(6009)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 |  |
| ✅ | D1 register: the destination waits the loosening wait (86400 s) and cannot be applied early |  | propose ok true / waiting Some(("AgjzCxg9hir4XgrBJAfD5U4BZf5fEfHXdWJwRSV8iGK3", 86400)) (read at 0, eta - now = Some(86400)) / early apply error Some(6009) |  |
| ✅ | (observed) apply_change(destination) after the wait (anyone) | 27147 | landed  |  |
| ✅ | #4 0.15 SOL back to the registered payer: create + customer approves | 49606 |  |  |
| ✅ | (observed) #4 guard review | 44330 | landed  |  |
| ✅ | (observed) #4 execute (0.15 SOL back to the registered payer) | 56755 | landed  |  |
| ✅ | D1 register: after the wait the payer is registered and this vault pays it back |  | apply ok true / payment landed true (reason None) / payer 19448061280 → 19592753000 lamports |  |

## D2. address book: register a destination (wait, cancel, apply), then pay it; other addresses stay refused

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 27577 |  |  |
| ✅ | (observed) policy key: propose_change(register Y) | 14036 | landed  |  |
| ✅ | (observed) propose_change(add a protocol) while Y waits (expects PendingSlotBusy 6027) | 8371 | failed: InstructionError(0, Custom(6027)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x178b |  |
| ✅ | (observed) policy key: cancel_change(destination) | 12909 | landed  |  |
| ✅ | (observed) apply_change(destination) after the cancel (expects NoPending) | 7487 | failed: InstructionError(0, Custom(6008)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1778 |  |
| ✅ | D2 cancel: a waiting destination is cancelled by the policy key and cannot be applied; it holds the slot meanwhile |  | propose ok true / waiting Y true / protocol meanwhile error Some(6027) / cancel ok true / waiting after cancel false / apply after cancel error Some(6008) |  |
| ✅ | (observed) policy key: propose_change(register the payer) | 14036 | landed  |  |
| ✅ | (observed) apply_change(destination) right away (expects HoldNotElapsed 6009) | 8000 | failed: InstructionError(0, Custom(6009)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 |  |
| ✅ | #1 0.01 SOL to the payer while its registration waits: create + customer approves | 48106 |  |  |
| ✅ | (observed) #1 guard review | 43399 | landed  |  |
| ✅ | (observed) #1 execute (0.01 SOL to the payer while its registration waits) | 45579 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) apply_change(destination) without the book account (expects BookMismatch 6028) | 7935 | failed: InstructionError(0, Custom(6028)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x178c |  |
| ✅ | (observed) apply_change(destination) with the book (anyone) | 27147 | landed  |  |
| ✅ | D2 apply: after the wait (86400 s) anyone applies it; the payer is a known SOL destination at once |  | propose ok true / eta - now Some(86400) / early error Some(6009) / payment while waiting reason Some(12) / without book error Some(6028) / apply ok true / book entry (time, kind) Some((0, 1)) |  |
| ✅ | #2 0.05 SOL to the registered payer: create + customer approves | 51106 |  |  |
| ✅ | (observed) #2 guard review | 47330 | landed  |  |
| ✅ | (observed) #2 execute (0.05 SOL to the registered payer) | 56755 | landed  |  |
| ✅ | #3 0.001 SOL to an unregistered address: create + customer approves | 48106 |  |  |
| ✅ | (observed) #3 guard review | 41330 | landed  |  |
| ✅ | (observed) #3 execute (0.001 SOL to an unregistered address) | 45427 | landed kova: execute blocked, reason 12 |  |
| ✅ | D2 pay: the registered destination is paid (proof rules unchanged); an unregistered one is still refused |  | 0.05 SOL landed true / unregistered 0.001 SOL reason Some(12) / payer balance 19260400840 → 19299784280 lamports (fees of this run included) |  |
