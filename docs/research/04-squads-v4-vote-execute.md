# 04. Squads v4 투표·거부·실행 규칙 (소스 확인)

- 확인: 2026-11-30, 개발 세션(서브에이전트가 GitHub 소스를 웹으로 읽음, 클론·실행 없음)
- 대상: `Squads-Protocol/v4` `main` 커밋 3a39735(2026-11-09), crate 2.1.0. 태그는 `release-0.1.0`(2023-08)뿐이고 GitHub Release는 없다.
- 경로 기준: `programs/squads_multisig_program/src/`
- 주의: 인용은 웹 요약기를 거쳤다. 핵심 줄(아래 ★)은 맥 착수 때 원본으로 다시 대조한다.

## 1. 투표 (approve / reject / cancel)

- 파일 `instructions/proposal_vote.rs`, 계정 구조체 `ProposalVote`
- ★ `member`는 `Signer<'info>`뿐이다. 검사는 `member_has_permission(member, Vote)`와 "Active이고 stale 아님"이다.
- 이 파일과 `vault_transaction_execute.rs`에서는 stack height, instructions sysvar, `is_on_curve`, 최상위 호출 전용 같은 검사를 찾지 못했다.
- 결론: **Vote 권한을 가진 멤버로 등록된 PDA는 `invoke_signed`로 투표할 수 있어 보인다.** 프로그램 전체(lib.rs, utils)를 다 본 것은 아니다. 그래서 LiteSVM 실측이 필요하다(아래 7장).

## 2. 거부 규칙

- ★ `state/multisig.rs` `cutoff()` = Vote 권한 멤버 수 − threshold + 1
- `state/proposal.rs` `reject()`: 거부 표 수가 cutoff 이상이면 Rejected가 된다.
- **N-of-N이면 cutoff는 1이다. 한 표의 거부로 바로 Rejected가 된다.**
- 2-of-3에 가드를 넣어 3-of-4로 만들어도 cutoff는 2다. 그래서 가드 한 표로는 못 막는다(본부 검토 B와 같다).

## 3. 타임락과 실행

- ★ time_lock은 **Approved가 된 시각부터** 잰다. `approve()`가 `Approved { timestamp }`를 기록한다.
- `vault_transaction_execute`의 조건은 `now - timestamp >= time_lock`이다.
- ★ **실행은 누구나 할 수 없다.** Execute 권한을 가진 멤버가 서명해야 한다.
- Approved에는 만료가 없다. 승인 후 몇 달이 지나도 실행할 수 있다.
- 승인된 vault 안건은 stale이 되어도 실행할 수 있다.
- 멤버는 Approved 안건을 cancel할 수 있다(stale이어도 된다).

## 4. Controlled 멀티시그 (config_authority 설정)

- `instructions/multisig_config.rs`
  - 대상 명령: add/remove member, change threshold, set time_lock, set config_authority, set rent collector
  - 조건은 `config_authority` 서명뿐이다. **안건도 투표도 없다.**
- spending limit 추가도 같은 조건이다. 제거는 같다고 추정했고 읽지 않았다.
- `config_transaction_create`는 controlled 멀티시그를 막는다(`NotSupportedForControlled`). 즉 controlled 멀티시그에서는 **authority 혼자만 설정을 바꾼다.**
- → 가드가 멤버여도 controlled 멀티시그에서는 아무것도 못 막는다. **스코어링 최고 위험 항목.**

## 5. Spending limit

- `spending_limit_use.rs`를 쓰려면 `spending_limit.members`에 든 사람이 서명해야 한다.
  - 이 목록은 멀티시그 멤버 목록과 따로 관리된다.
  - 멤버를 지워도 이 목록에서는 빠지지 않는다.
- threshold, time_lock, 안건을 모두 거치지 않는다.
- 제한은 mint, 금액, 기간(또는 1회), 목적지, vault_index로 건다. **목적지 목록이 비어 있으면 아무 주소로나 보낼 수 있다.**
- → 가드를 우회하는 경로다. 스코어링 항목으로 둔다. 가드형 구조에서는 spending limit이 0개여야 한다.

## 6. Stale

- `invalidate_prior_transactions()`가 호출되는 경우
  - 멤버 추가·삭제, threshold 변경, time_lock 변경, config_authority 변경
  - spending limit 변경과 rent collector 변경은 해당하지 않는다
- 효과: 아직 Active인 안건은 투표할 수 없다. config 안건은 실행할 수 없다.
- **이미 승인된 vault·batch 안건은 그대로 실행할 수 있다.**

## 7. VaultTransaction 읽기

- `state/vault_transaction.rs`: Anchor account다. 8바이트 discriminator 뒤에 Borsh로 저장된다.
- 필드 순서
  1. `multisig`
  2. `creator`
  3. `index`
  4. `bump`
  5. `vault_index`
  6. `vault_bump`
  7. `ephemeral_signer_bumps: Vec<u8>`
  8. `message`
- `message`의 구조
  - `num_signers`, `num_writable_signers`, `num_writable_non_signers`
  - `account_keys: Vec<Pubkey>`
  - `instructions: Vec<{program_id_index, account_indexes, data}>`
  - `address_table_lookups`
- 다른 프로그램이 역직렬화할 수 있다. 버전 간 레이아웃 보장은 **미확인**이다.
- ALT(address_table_lookups)를 쓰는 안건은 가드가 키를 다 풀 수 없다. MVP에서는 **ALT가 있으면 거부**한다(fail-closed).

## 8. Batch와 config 안건

- 둘 다 같은 Proposal과 투표 흐름을 탄다.
- config 실행: Execute 권한, Approved, time_lock, stale 아님이 모두 필요하다.
- batch 실행: Execute 권한, Approved, time_lock이 필요하고 stale 검사는 없다. 한 호출에 안쪽 거래 하나씩 실행된다.

## 9. 설계에 주는 결론 (스펙 v0.2 4장 근거)

| 사실 | 설계 영향 |
|---|---|
| PDA 투표 막는 검사 못 찾음 | 가드 PDA를 멤버로 넣는 구조가 가능해 보임. **LiteSVM 실측 1순위** |
| cutoff = 투표자 − threshold + 1 | 가드가 "필수"가 되려면 가드 없이 threshold를 못 채우는 구조여야 함 → 바깥 2-of-2 |
| 실행에 Execute 권한 필요 | **Execute 권한을 가드만 가지면 모든 실행이 가드를 거친다 → 실행 시점 재검사 가능** |
| Approved 만료 없음, stale 무시 | 승인 시점 판정만으로는 부족. 실행 시점 재검사가 필요한 이유 |
| controlled면 authority 단독 변경 | 바깥 멀티시그는 autonomous(config_authority = 기본값) 필수. 스코어링 치명 |
| spending limit은 전부 우회 | 바깥 멀티시그 spending limit 0개 필수. 스코어링 항목 |
| VaultTransaction은 Borsh, 읽을 수 있음 | 가드가 안건 내용을 해독해 모듈 규칙 적용 가능. ALT 있으면 거부 |
