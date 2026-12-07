# Ed25519 증명·instructions sysvar·durable nonce·CU (2026-11-27, 읽기 전용 조사)

근거: 커밋 고정 소스와 로컬 cargo 레지스트리 소스(anchor-lang 1.2.2, litesvm 0.18.2, agave-precompiles 4.3.2, solana-message 4.6.0). [미확인]은 직접 확인하지 못한 항목.

## 먼저 알아야 할 다섯 가지
1. `num_signatures == 0`인 Ed25519 명령도 프리컴파일을 **통과**한다(서명을 하나도 검증하지 않고 성공).
2. Anchor `Sysvar<'info, Instructions>`는 컴파일되지 않는다(`Instructions`는 `SysvarId`만 구현).
3. genesis hash는 온체인에서 읽을 수 없다.
4. 일반 blockhash 거래는 최대 150블록(약 60초) 유효 → 장기 사전 서명은 durable nonce로만 가능.
5. CU는 넉넉하다(추정 15–35k, 실측 필요).

## 1. Ed25519 프리컴파일
레이아웃([sdk ed25519-program L12-L101](https://github.com/anza-xyz/solana-sdk/blob/7b382f65da053cb91e7debc912aaf969a01a5859/ed25519-program/src/lib.rs#L12-L101)):
- `[0]` num_signatures(u8), `[1]` padding
- 서명마다 14바이트, 모두 u16 LE: signature_offset, signature_instruction_index, public_key_offset, public_key_instruction_index, message_data_offset, message_data_size, message_instruction_index
- index `u16::MAX` = 이 명령 자신. 표준 생성기 배치: pubkey@16, sig@48, msg@112

프리컴파일 동작([agave ed25519.rs L11-L101](https://github.com/anza-xyz/agave/blob/a203300045b405f86c9c84308b2eae76af69ac3b/precompiles/src/ed25519.rs#L11-L101)): `verify_strict` 사용, 다른 명령을 가리키는 index도 허용, num_signatures 0이면 통과.

알려진 사례:
- Relay(2025-09-22): 하드코딩 오프셋 16만 읽음 → 공격자가 그 자리에 정상 키를 두고 `public_key_offset`은 자기 키를 가리켜 우회([Asymmetric](https://asymmetric.com/wrong-offset-bypassing-signature-verification-in-relay/))
- Zealynx F-2026-0004: signature_instruction_index 미검사([링크](https://www.zealynx.io/audits/fair-casino/solana-vault-program-q1-2026/findings/F-2026-0004))
- 2025-04 정렬 버그: 프리컴파일 자체 버그([Anza](https://www.anza.xyz/blog/precompile-alignment-bug-root-cause-analysis))
- Wormhole 2022: 검사 없는 `load_instruction_at`에 가짜 sysvar

**검증기 체크리스트**
1. sysvar 계정 키 == `sysvar::instructions::ID`(`*_checked` 함수가 강제)
2. 대상 명령 program_id == `Ed25519SigVerify111111111111111111111111111`
3. 대상 명령 accounts 비어 있음(권장)
4. `data[0] == 1`
5. 세 index 모두 `u16::MAX`
6. 오프셋 고정: pk=16, sig=48, msg=112, size=MSG_LEN, `data.len() == 112 + MSG_LEN`
7. `data[16..48]` == config의 attester 키
8. `data[112..]` == 온체인 인자로 다시 만든 기대 메시지(바이트 단위)
9. 대상 명령 위치: 절대 인덱스를 인자로 받고 현재 인덱스보다 작은지 확인
10. 같은 증명으로 두 번 인출 금지: request_id 소비

## 2. Instructions sysvar와 M1
- `load_current_index_checked`, `load_instruction_at_checked`, `get_instruction_relative`는 ID가 다르면 `UnsupportedSysvar`([sdk L177-L292](https://github.com/anza-xyz/solana-sdk/blob/7b382f65da053cb91e7debc912aaf969a01a5859/instructions-sysvar/src/lib.rs#L177-L292)).
- Anchor 선언: `#[account(address = sysvar_instructions::ID)] pub ix_sysvar: UncheckedAccount<'info>` + `*_checked` 함수.
- System 명령 순서: CreateAccount=0, Assign=1, Transfer=2, CreateAccountWithSeed=3, **AdvanceNonceAccount=4** → bincode u32 LE `[4,0,0,0]`.
- AdvanceNonceAccount 계정: 0 nonce(writable), 1 RecentBlockhashes, 2 authority(signer)([system-interface L162-L169](https://github.com/anza-xyz/solana-sdk/blob/7b382f65da053cb91e7debc912aaf969a01a5859/system-interface/src/instruction.rs#L162-L169)).
- 런타임 판정: ix0이 system program, 데이터 앞 4바이트 일치, 첫 계정 writable. 뒤에 데이터가 더 있어도 nonce 거래([message 4.6.0 sanitized.rs L346](https://github.com/anza-xyz/solana-sdk/blob/43d4100035136101cbc832258c0445d0b830cf36/message/src/sanitized.rs#L346), [inline_nonce.rs L19](https://github.com/anza-xyz/solana-sdk/blob/43d4100035136101cbc832258c0445d0b830cf36/message/src/inline_nonce.rs#L19)).
- → M1은 런타임과 **똑같이** 판정: `data.get(0..4)` 비교(길이 정확히 4로 비교하면 우회됨). 허용 목록은 nonce 계정(ix0 `accounts[0]`) 기준.
- ix0 외 nonce 경로가 없다는 점은 [미확인].
- CPI로 불릴 때(Squads execute 안): sysvar는 바깥 거래의 최상위 명령 목록, current index는 바깥 최상위 명령 기준 → `get_instruction_relative(-1)` 대신 절대 인덱스 [미확인: 소스 직접 확인 안 함, 리서치 세션 「솔라나 기술 사실 검증」 1장은 확인함].

## 3. 일반 blockhash 사전 서명
- `MAX_PROCESSING_AGE = 150` 블록. 실제 슬롯 ~0.4초 기준 약 60초([clock L141-L154](https://github.com/anza-xyz/solana-sdk/blob/7b382f65da053cb91e7debc912aaf969a01a5859/clock/src/lib.rs#L141-L154)).
- 약 1분 안의 보류 제출·부분 서명·오프라인 서명은 M1 범위 밖 → M3 expiry와 M2 타임락이 보완.

## 4. CU
- 프리컴파일: SIMD-0170 builtin 기본 할당 3,000 CU([builtins-default-costs L119](https://github.com/anza-xyz/agave/blob/318c00ca5aab27ad348e19f7a0c3c3ae7f229ed6/builtins-default-costs/src/lib.rs#L119)). 블록 비용 모델 서명당 2,400 CU([block_cost_limits L10-L14](https://github.com/anza-xyz/agave/blob/318c00ca5aab27ad348e19f7a0c3c3ae7f229ed6/cost-model/src/block_cost_limits.rs#L10-L14)). 서명 수수료에 프리컴파일 서명 포함. tx CU 미터 차감 여부 [미확인].
- syscall 기본 100, sysvar 기본 100, sha256 기본 85 + 바이트당 비용([execution_budget L235-L256](https://github.com/anza-xyz/agave/blob/318c00ca5aab27ad348e19f7a0c3c3ae7f229ed6/program-runtime/src/execution_budget.rs#L235-L256)).
- CPI invoke 946 CU(SIMD-0339) + 계정 직렬화([docs](https://solana.com/docs/core/cpi/cpi-cost-model)).
- 한도: 명령당 기본 200k, 최대 1.4M.
- 추정(실측 아님): Anchor 디스패치·계정 검증 5–15k, sysvar 파싱 3–8k, request PDA init 3–5k, 이체 CPI 2–3k → 15–35k. stake CPI는 1~2만 CU 추가(02 문서).

## 5. 재사용 방지
- request_id마다 PDA `["req", guard, request_id]`. `init` 실패 = 재사용. expiry 지난 뒤에만 닫기.
- 만료: `Clock.unix_timestamp`는 스테이크 가중 중앙값이라 오차 있음 → 분 단위 창 + 마진, 필요하면 `expiry_slot` 병행.
- 도메인 분리: program_id, guard config PDA, vault, mint. genesis hash는 init 때 config에 저장하고 클러스터마다 다른 attester 키.

## 권장 메시지 형식(고정 296바이트, LE)
| 필드 | 크기 |
|---|---|
| domain = `"KOVA_GUARD_WDRv1"` | 16 |
| cluster_id(genesis hash, config 저장값) | 32 |
| program_id | 32 |
| guard_config | 32 |
| vault | 32 |
| mint(SOL이면 default) | 32 |
| destination | 32 |
| amount u64 | 8 |
| request_id | 32 |
| expiry_unix i64 | 8 |
| expiry_slot u64 | 8 |
| attester_key_version u32 | 4 |
| reserved(0) | 28 |

검증 순서: 체크리스트 1–10 → expiry → request PDA init → (필요하면 대기열 기록) → 이체 CPI.
