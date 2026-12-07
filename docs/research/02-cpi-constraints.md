# Squads·stake·loader-v3·LiteSVM 제약 (2026-11-27, 읽기 전용 조사)

[미확인]은 1차 출처로 확인하지 못한 항목.

## 1. Squads v4
- **로컬 테스트**: `solana program dump -um SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf squads.so` → `svm.add_program(ID, bytes)`로 올릴 수 있을 것으로 봄(LiteSVM이 구형 SBPF ELF도 로드). Squads 빌드 자체 로드 여부는 [미확인].
- `multisig_create_v2`는 ProgramConfig PDA가 필요 → mainnet 계정을 덤프해 `set_account`로 넣는다(seed는 소스 확인 필요 [미확인]).
- `testing` feature 빌드는 프로그램 ID가 바뀜.
- **SDK 호환 불가**: crates.io `squads-multisig` 2.1.0(solana 2.2), 프로그램 crate(anchor-lang 0.32, solana-program 2.2). npm `@sqds/multisig` 2.1.4는 web3.js 1.x 전용. → **명령은 직접 조립**(Anchor discriminator `sha256("global:<name>")[..8]` + borsh 인자).
- **확장점(hook) 없음**: 36개 핸들러에 pre/post execute hook이 없다. → 가드는 "Squads 볼트가 가드를 호출하는" 구조로만 끼울 수 있다.
- SECURITY.md Known Issue 1건: 멤버 105명 초과 시 proposal 생성 불가(commit 75faa1b).

## 2. Stake program
- PDA를 Staker/Withdrawer로 지정 가능. Agave CPI 차단 목록에 stake가 없어 `invoke_signed` 가능(cpi.rs@318c00ca).
- Core BPF 전환 뒤 CU: AuthorizeChecked ~10.2k, Deactivate 10.6k, Withdraw 7.3k, MoveStake 21.7k.

| 분류 | idx | instruction | 서명자 |
|---|---|---|---|
| 권한 변경(M2) | 1 | Authorize | 기존 staker/withdrawer(+lockup 중 Withdrawer 변경이면 custodian) |
| 권한 변경(M2) | 8 | AuthorizeWithSeed | base key |
| 권한 변경(M2) | 10 | AuthorizeChecked | 기존 + 새 권한자 |
| 권한 변경(M2) | 11 | AuthorizeCheckedWithSeed | base key + 새 권한자 |
| 권한 변경(M2) | 6 | SetLockup | withdrawer/custodian |
| 권한 변경(M2) | 12 | SetLockupChecked | 새 custodian(선택) |
| 자산 이동(M3·M4) | 4, 5, 3, 7, 16, 17, 2 | Withdraw, Deactivate, Split, Merge, MoveStake, MoveLamports, DelegateStake | - |

- Withdrawer가 Staker를 바꿀 수 있는지는 [미확인] → 바꿀 수 있다고 가정하고 막는다. (Kiln 공격자는 Withdrawer 권한으로 Staker를 자신에게 바꿨다: incident_evidence/kiln_2025-09)

## 3. BPF upgradeable loader (v3)
- PDA를 upgrade authority로 둘 수 있다. CPI 허용: `Upgrade`, `SetAuthority`, `Close`. 조건부: `SetAuthorityChecked`(feature `enable_bpf_loader_set_authority_checked_ix`). 나머지(Deploy, ExtendProgram 등)는 `ProgramNotSupported`.
- **프리컴파일(Ed25519 포함)로의 CPI도 차단** → M3는 Ed25519 명령을 최상위에 두고 instructions sysvar로 검사하는 방식만 가능.
- M2 대상: SetAuthority, SetAuthorityChecked, Upgrade, Close(Close는 프로그램 영구 삭제).
- Loader v4: MVP 범위 밖.

## 4. 데모용 admin 패턴과 confused deputy
- mock 프로토콜 `update_admin(new)`: `admin: Signer` + `has_one = admin`. 가드 PDA를 admin으로.
- PDA 서명 권한은 하위 CPI 전체로 이어진다 → 가드가 임의 CPI를 허용하면 대상 프로그램이 그 서명으로 다른 프로그램을 부를 수 있다(confused deputy).
- **필수**: 대상 program_id + discriminator 허용 목록 고정, 계정 목록 고정 검증(signer는 가드 PDA 하나만), 범용 "execute arbitrary ix" 금지.
- A→B→A 재진입은 런타임이 금지(자기 재귀만 허용) [미확인: 소스 재확인 안 함].
- CPI 깊이 최대 5: Squads execute(1) → 가드(2) → 대상(3) → 그 아래 여유 적음.

## 5. LiteSVM 0.18.2
- `new()`가 mainnet features·builtins·sysvars·기본 프로그램 로드. loader-v3 builtin, stake `core_bpf_stake-5.0.0.so`, Token, Token-2022, Memo, ATA, ALT.
- **Ed25519 프리컴파일은 `precompiles` feature 필요**.
- `add_program`은 `upgrade_authority_address: None`으로 만든다 → SetAuthority 테스트는 `UpgradeableLoaderState::ProgramData { slot, upgrade_authority_address: Some(guard_pda) }` 계정을 `set_account`로 직접 만든다. Upgrade 테스트는 Buffer 계정도 필요. set_account 뒤 프로그램 캐시 갱신 여부는 [미확인] → 대안: InitializeBuffer/Write/Deploy를 실제 거래로 실행.
- Clock: `set_sysvar::<Clock>()`로 `unix_timestamp` 변경(`warp_to_slot`은 slot만).
- Durable nonce: `check_message_for_nonce` 내장.

## 출처 (commit 고정)
- Squads v4 `3a39735d`: programs/squads_multisig_program/src/lib.rs, sdk/rs/Cargo.toml, programs/squads_multisig_program/Cargo.toml, SECURITY.md commit 75faa1b
- Agave `318c00ca`: program-runtime/src/cpi.rs
- Stake `135ab72a`: interface/src/instruction.rs, README.md
- LiteSVM v0.18.2 `c848c56`: crates/litesvm/src/lib.rs, crates/litesvm/src/programs/mod.rs, Cargo.toml
