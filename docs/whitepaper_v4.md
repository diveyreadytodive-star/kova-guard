# KOVA Guard 기술 백서

> 솔라나 Squads v4 멀티시그 앞의 실행 단 검문소. 승인 뒤, 실행 직전에 한 번 더.

---

## 0. 문서 정보

### 0.1 기준

| 항목 | 값 |
|---|---|
| 문서 날짜 | 2026-12-07 (v1). v2는 2026-12-12에 0.6 "레이아웃 3 변경"을 더한 것이다. v3은 2026-12-13에 점수 부분을 점수 체계 v2로 맞춘 것이다(0.7). 이 판(v4)은 같은 날 출금 주소록 변경(커밋 `4a6a667`)을 0.8에 더하고 본문의 걸리는 곳을 고친 것이다 |
| 기준 커밋 | `db29829` (작업 트리 깨끗함, 원격 없음) |
| 가드 코드 | 빌드 D (커밋 `b26e4b7`의 가드 코드와 같음. 12-05~07에는 하니스와 문서만 바뀜) |
| 가드 프로그램 버전 | `kova_guard` 0.2.0 (`programs/kova_guard/Cargo.toml`) |
| 규칙 엔진 버전 | `kova_rules` 0.2.0 |
| CLI 버전 | `kova_cli` 0.1.0 (바이너리 이름 `kova`) |
| wasm 브리지 | `kova_wasm` 0.1.0 |
| 해커톤 | 부산 블록체인 해커톤 2026, 트랙 03 Secure the Chain. 예선 제출 2026-12-09, 데모데이 2026-12-15 (개발 인계 기록) |
| 배포 상태 | devnet에만 배포. 메인넷 배포 없음. 가드 업그레이드 권한은 아직 남아 있음 |
| 12-12 상태 | 작업 트리의 가드 코드는 레이아웃 3(커밋 전). devnet 두 프로그램은 빌드 D 그대로. 0.6에 바뀐 명세를 모았고, 1~11장 본문은 빌드 D 명세다(옛 빌드 기록) |
| 12-13 상태 | 점수 체계 v2는 커밋 `7ef1a20`, 가드 모듈 조건과 CLI 가드 자동 확인은 커밋 `5e2b183`에 있다. 점수를 숫자로만 보이는 CLI와 웹 출력 변경은 작업 트리(커밋 전)다. 7장, 8.2~8.5, 8.10, 9.2, 9.6, 9.7, 부록 B.4를 이 기준으로 고쳤고 0.7에 요약했다 |
| 12-13 출금 주소록 상태 | 커밋 `4a6a667`(가드, 규칙 엔진, CLI, 하니스). devnet 두 프로그램을 이 코드로 업그레이드했다(AQvb… 슬롯 532492242, 74kJ… 슬롯 532492592). 레이아웃 3 계정 크기는 그대로다. 0.8에 요약했고 2.2, 5.2.3, 5.5, 5.7, 6.4, 6.6, 6.7, 8.1, 8.6, 8.13, 10.3, 10.8, 11.4, 11.8, 12장, 14장, 15.2, 부록 A, B.2, D.1을 고쳤다 |

### 0.2 이 문서가 무엇인가

- 저장소의 코드, 실행 기록, 문서를 읽고 KOVA Guard의 기능, 명세, 검증 결과, 한계를 한곳에 모은 기술 백서다.
- 독자: 해커톤 심사위원(솔라나와 서명 인프라 전문가), 앞으로 이 코드를 이어받을 사람.
- 새 기능이나 새 수치를 만들지 않았다. 모든 숫자, 코드, 이름, 동작은 저장소의 코드나 기록에서 가져왔다.
- 코드와 문서가 다르면 코드를 따랐고, 그 자리에 `[주의]`로 문서 위치를 적었다.

### 0.3 표기 규칙

| 표기 | 뜻 |
|---|---|
| [사실] | 코드, 실행 기록, 체인 데이터로 확인한 것. 근거 파일을 함께 적는다 |
| [추정] | 기록으로 바로 확인되지 않은 판단 |
| [결정] | 사용자(참가자) 결정. 날짜를 함께 적는다 |
| [주의] | 코드와 문서가 어긋나거나, 읽을 때 오해하기 쉬운 곳 |
| `이름` | 코드에 그대로 있는 식별자, 파일, 명령 |
| 74kJ…, AQvb… | 두 devnet 가드 프로그램 주소의 줄임(전체 주소는 부록 D) |
| 개발 모드(대기 단축) | `--features dev`로 빌드한 가드. 바닥이 대기 10초, 탈출 120초. 74kJ…의 빌드 D devnet 실측은 모두 이것이다 |
| 운영 바닥 | 기본 빌드의 바닥. 대기 60초, 탈출 24시간 |
| 날짜 | 사건 날짜는 UTC. 개발 기록의 시각은 원문 표기(대부분 KST)를 따른다 |

- 표에 [사실]을 일일이 붙이지 않은 경우, 그 표 위나 아래에 근거 파일을 적었다. 근거 파일이 적힌 표의 내용은 [사실]이다.
- 저장소 밖 기록은 "저장소 밖 기록"이라고만 적고 경로는 적지 않는다.

### 0.4 읽는 순서

| 독자 | 순서 |
|---|---|
| 처음 보는 사람 | 1장 → 2장 → 4장 → 11장 → 12장 |
| 솔라나 심사위원 | 4장(구조 B와 계정) → 5장(명령과 검사 순서) → 6장(규칙) → 11장(검증) → 12장(한계) |
| 서명 인프라 심사위원 | 2장 → 6.6(증명) → 6.7(상한) → 0.8(출금 주소록) → 12장 |
| 유지보수자 | 5장 → 6장 → 13장 → 14장 → 부록 C(파일 지도) |
| 운영 담당자 | 10장 → 8장 → 7장 |

### 0.5 근거로 쓴 파일

- 코드: `programs/kova_guard/src/lib.rs`, `crates/kova_rules/src/*.rs`, `crates/kova_wasm/src/lib.rs`, `cli/src/*.rs`, `cli/tests/cli.rs`, `harness/src/bin/live.rs`, `harness/src/attacks_v1v2.rs`, `scripts/*.sh`, `web/index.html`, `web/app.js`, `web/kova.js`.
- 문서: `README.md`, `docs/explainer.md`(3판은 `docs/explainer_v3.md`), `docs/research/19-score-system-2026-12-13.md`(점수 체계 v2), `docs/research/20-address-book-2026-12-13.md`와 `20-addrbook-*.md`(출금 주소록), `docs/cli.md`, `docs/self-declaration.md`, `docs/research/` 아래 기록들, `incident_evidence/*/README.md`.
- 저장소 밖 기록 두 개: 2026-12-05 실제 체인 CLI 실측 기록, 2026-12-07 사건 수치 1차 출처 대조 기록.


### 0.6 12-12 레이아웃 3 변경 (1~11장보다 이 절이 우선)

[사실] 아래는 작업 트리의 코드(`programs/kova_guard/src/lib.rs`, `crates/kova_rules/src/*.rs`)를 읽고 적었다. 시험 결과와 설계 판단 목록은 `docs/research/15-complete-fixes-layout3-2026-12-12.md`에 있다. 1~11장의 빌드 D 숫자(계정 크기, 오류와 사유 표, 계정 순서, devnet 기록)는 옛 빌드 기록이다.

#### 0.6.1 계정

| 계정 | 시드 | 크기 | 만드는 명령 | 닫는 명령 |
|---|---|---|---|---|
| `GuardConfig` | `["guard", 바깥 멀티시그]` | 2,129바이트 (빌드 D 1,842) | `initialize` | `close_config`(탈출 뒤, 누구나, rent는 설치 지불자에게) |
| `GuardBook` (새) | `["book", 바깥 멀티시그]` | 2,400바이트, zero-copy | `initialize` | `close_config`가 함께 닫음 |
| `ReviewRecord` | `["review", GuardConfig 주소, tx_index u64 LE]` | 174바이트 (빌드 D 133) | `review` | `close_record`(누구나, rent는 기록 지불자에게) |
| `RotationApproval` | `["rotation", GuardConfig 주소, tx_index]` | 48바이트 (그대로) | `register_rotation` | `close_rotation` |

- `GuardConfig`에 더한 것: 정책 권한자, 증명자, 프로토콜 추가 교체 대기 칸 하나씩(적용 가능 시각과 만료 시각), 대기 중 정책과 탈출 요청의 만료 시각, 설치 지불자, 탈출 완료 표시, 장부 bump. 등록 프로토콜 칸은 16개, 칸마다 단위(0 모름, 1 lamports, 2 민트)와 민트.
- `GuardBook`: 이동 창 고리 32칸(시각, 자산, 금액, 새 주소 몫), 최근 지급 주소 16개와 받은 종류, 첫 SOL 지급 시각, 밀려난 지문 48칸. 빌드 D에서 설정 계정에 있던 것을 옮겼다. 설정 계정이 커지자 Anchor 계정 검사 함수가 SBF 스택 한도(4,096바이트)를 넘어 따로 뺐다.
- `ReviewRecord`에 더한 것: 기록 지불자, 마지막 막힘 사유(u8), 마지막 막힘 시각(i64).
- `PolicyData`: 빌드 D 필드에 토큰 상한 4칸(민트, 시간창 상한, 증명 기준, 민트 원 단위), 칸 수, `unlisted_token_proof`(기본 꺼짐)를 더했다.

#### 0.6.2 명령과 계정 순서

| 명령 | 바뀐 점 |
|---|---|
| `initialize` | 계정 끝에 `book`(쓰기). 바깥 멀티시그 time_lock이 0이 아니면 6020. 등록 프로토콜 16개까지 |
| `execute` | 계정: config, multisig, proposal, transaction, record(쓰기), guard_signer, Squads, instructions sysvar, payer(서명, 쓰기), System, book(쓰기), 그 뒤 Squads에 넘길 계정. 막히면 기록에 사유와 시각을 쓴다. 고객이 취소를 요청한 안건은 막는다(사유 31). Hold는 Squads 승인 시각과 review 시각 중 늦은 쪽부터 센다. 설정 안건 실행 때 payer가 Squads에 rent 지불자로 간다 |
| `set_policy` | 완화는 `max(정책 지연, 탈출 대기, 24시간)` 대기. 대기 중 정책은 적용 가능 시각 뒤 `max(탈출 대기, 24시간)` 안에 적용해야 하고, 지나면 6021 |
| `propose_change` (새) | 정책 권한자만. 종류 0 정책 권한자, 1 증명자, 2 프로토콜 추가. 같은 종류는 하나만 대기. 대기는 완화와 같다. 12-13에 종류 3 출금 주소 등록을 더했다(0.8) |
| `apply_change` (새) | 누구나. 대기가 끝나고 만료 전이어야 한다. 12-13부터 종류 3은 설정 계정 뒤에 장부를 받는다(0.8) |
| `cancel_change` (새) | 정책 권한자만. 12-13부터 프로토콜 추가와 주소 등록이 같은 칸을 쓰므로 그 칸의 항목과 같은 종류로만 지운다(0.8) |
| `remove_protocol` (새) | 정책 권한자만, 즉시(강화) |
| `request_exit` | 만료 시각을 함께 기록. 만료된 요청은 다시 걸 수 있다. 탈출 실행이 만료 뒤면 6021 |
| `register_rotation` | 만료 시각이 `지금 + 정책 지연 + max(탈출 대기, 24시간)`을 넘으면 6026 |
| `close_record` (새) | 안건이 Executed, Rejected, Cancelled이거나 안건 계정이 없을 때, 또는 탈출 뒤. 아니면 6024 |
| `close_config` (새) | 탈출 뒤에만. 아니면 6025 |

#### 0.6.3 오류와 사유 (끝에 추가, 기존 번호는 그대로)

| 오류 | 이름 | 사유 | 이름 |
|---|---|---|---|
| 6020 | TimeLockNotZero | 30 | TimeLockRaise (time_lock 올리는 설정 안건, 모든 모드에서 거부) |
| 6021 | PendingExpired | 31 | CancelRequested |
| 6022 | ProtocolExists | 32 | CapLogFull (창 안 기록으로 고리가 다 참, M-CAP Enforce) |
| 6023 | ProtocolNotFound | 33 | TokenCapExceeded |
| 6024 | ProposalNotFinished | 34 | TokenUnlisted (옵션을 켰을 때) |
| 6025 | NotExited | 35 | TokenFreeze (Freeze, Thaw는 Hold) |
| 6026 | RotationTooLong | 36 | TokenBurn (Burn은 늘 증명) |
| 6027 | PendingSlotBusy (12-13, 0.8) | | |
| 6028 | BookMismatch (12-13, 0.8) | | |

- [사실] 빌드 D에서 6023은 다른 오류였다(F16 고치기 전 장면에서 확인). 빌드 D와 레이아웃 3의 오류 번호를 섞어 읽지 않는다.
- 이벤트: `PolicyLoosenPending`, `ExitRequested`에 만료 시각. 새 이벤트 `ChangeProposed`, `ChangeApplied`, `ChangeCancelled`, `ProtocolRemoved`, `RecordClosed`, `ConfigClosed`.

#### 0.6.4 분류와 판정

- 시스템 CreateAccount, CreateAccountWithSeed: 새 계정에 넣는 lamports를 SOL 유출로 센다(빌드 D는 검증 불가).
- 업그레이드 로더 ExtendProgram: 업그레이드 계열 권한 변경. 늘리는 바이트 × 6,960 lamports를 SOL 유출로도 센다.
- 토큰 Burn, BurnChecked: 그 민트의 유출, M-TOKEN에서 늘 증명. Freeze, Thaw: 정책 지연만큼 Hold. 금고 밖으로 보내는 CloseAccount는 그대로 권한 이전이고, 금고로 rent를 돌려받는 CloseAccount만 무해.
- 상한: 시간창은 이동 창이다. 지난 `cap_window_secs` 안의 실제 지급 합으로 총 상한과 새 주소 상한을 본다. 토큰 상한은 민트별로 같은 고리에서 센다.
- 일반 Transfer의 민트는 실행 때 원본 토큰 계정 데이터에서 읽는다. 못 읽으면 목록 밖 토큰이다.
- 금고 자신은 처음 보는 주소로 세지 않는다(등록 프로토콜 출금이 금고로 돌아오는 경우). 금액은 상한에 센다.
- 닮은 주소: 보이는 8글자(앞 4, 뒤 4) 중 같은 자리 6글자 이상이 같으면 닮음.
- 설정 안건: time_lock 올리기는 모든 모드에서 거부(사유 30), spending limit 추가도 모든 모드에서 거부(사유 16). time_lock 낮추기는 대기. `min_time_lock` 정책 칸은 남아 있지만 쓰지 않는다.
- 진단: 가드가 설치된 멀티시그는 S-TL0으로 감점하지 않는다(12-13 점수 체계 v2부터는 M-CONFIG가 켜져 있고 탈출 요청이 없을 때만, 0.7). 설치 판정에 `time_lock_not_zero`를 더했다.

#### 0.6.5 시험 (12-12, 로컬)

| 시험 | 결과 |
|---|---|
| 규칙 엔진 단위 | 55/55 |
| 가드 레이아웃과 명령 데이터 바이트 일치 | 2/2 |
| CLI | 54/54 |
| 장면 1~25 | 173/173 |
| 공격 장면 | 415단계 중 413 (L1, B-L4 한계 그대로) |
| 권한 교체 등록 26~30 | 39/39 |
| 고치기 전(빌드 D)과 뒤(레이아웃 3) 장면 F1~F16 | 287/287 |
| 메인넷 V3b 표본 재판정 | 지금 읽히는 84건에서 거부 45 → 44 (CreateAccount 1건이 허용으로) |

### 0.7 12-13 점수 체계 v2 (7장, 8장, 9장의 점수 부분은 이 판에서 고쳤다)

[사실] 근거: `crates/kova_rules/src/scorer.rs`, `cli/src/main.rs`, `cli/src/collect.rs`, `crates/kova_wasm/src/lib.rs`, `docs/research/19-score-system-2026-12-13.md`.

| 항목 | 12-12까지(v1) | 12-13부터(v2) |
|---|---|---|
| 감점 | 규칙마다 따로 정함(40, 30, 25, 20, 10) | 심각도로만 정함: 치명 40, 높음 20, 중간 10. 같은 규칙은 한 번 |
| 치명 항목 | 감점만(치명 하나면 60점) | 하나라도 감점되면 39점 상한 |
| 확인 못 한 규칙 | 감점 안 함. 점수 옆 문구만 | 감점 안 함. "확인 못 함"으로 적고 최저 점수를 따로 보임 |
| 가드가 막는 규칙 | 가드가 설치되면 S-TL0 감점 안 함(12-12) | S-TL0은 M-CONFIG 켜짐, nonce 두 규칙은 M-AUTH, M-PROOF, M-CAP 모두 켜짐. 둘 다 탈출 요청과 탈출이 없을 때만 "가드가 막음" |
| 근거 표시 | 발견 항목만 | 규칙마다 한 줄(상태와 읽은 값) |
| 점수 표시 | 화면에 양호, 주의, 위험 | 숫자만(12-13 사용자 결정). 글자 등급은 화면과 텍스트 출력에 없다 |

- 바뀐 감점: S-SPEND 30 → 40, S-NONCE-EXT 25 → 20, S-HOT-NOPROOF 25 → 20, S-UPG-KEY 10 → 20. S-UPG-KEY는 심각도도 중간에서 높음으로 바뀌었다(v1 코드 `Severity::Medium`, 지금 `Severity::High`). 치명 규칙(S-CTRL, S-SPEND)은 그대로라 설치 판정의 `critical`은 바뀌지 않았다.
- CLI(12-13): `--guard-program` 없이도 알려진 가드 둘을 찾아 읽고, 레이아웃 3 형식이 아닌 가드 설정은 판단 불가로 본다(7.4, 8.2).

### 0.8 12-13 출금 주소록 (1~15장보다 이 절이 우선)

[사실] 근거: 커밋 `4a6a667`의 코드(`crates/kova_rules/src/decide.rs`, `crates/kova_rules/src/guard_ix.rs`, `crates/kova_rules/src/guard_state.rs`, `programs/kova_guard/src/lib.rs`, `cli/src/ops.rs`, `cli/src/main.rs`, `cli/src/watch.rs`, `harness/src/addrbook_1213.rs`)와 기록(`docs/research/20-address-book-2026-12-13.md`, `20-addrbook-local-2026-12-13.md`, `20-addrbook-devnet-prod-AQvb-2026-12-13.md`, `20-addrbook-devnet-dev-74kJ-2026-12-13.md`, `20-addrbook-devnet-dev-74kJ-2026-12-13-run2.md`, `07-live-*-2026-12-13-addrbook.md`).

이 문서에서 새 주소 상한(`new_dest_cap_lamports`)이 0인 금고를 "출금 주소록을 켠 금고"라고 부른다. 목표는 증명자가 속아 서명한 출금(Binance형, 솔라나로 옮긴 재현)을 SOL에 한해 "부분"에서 "거부"로 바꾸는 것이었다. 토큰은 하지 않았다.

#### 0.8.1 규칙: 상한 0이면 증명 면제 없음

`decide.rs` `check_execute_env`의 증명 면제 조건에 한 항을 더했다.

```rust
let proven = p.new_dest_cap_lamports > 0 && (d.outflow_total > p.proof_threshold || d.needs_proof) && proof_ok == Some(true);
```

| 금고 | 아는 주소도 등록 주소도 아닌 곳으로 SOL, 증명 기준 아래 | 같은 곳으로 SOL, 증명 기준 초과, 증명 없음 | 같은 곳으로 SOL, 증명 기준 초과, 유효한 증명(증명자가 속은 경우 포함) | 아는 주소나 등록 주소로 SOL |
|---|---|---|---|---|
| 새 주소 상한 > 0 | 새 주소 상한까지, 넘으면 사유 12 | 사유 9 | 새 주소 상한 면제, 시간당 총 상한까지 나감. **부분** | 시간당 총 상한, 기준 초과면 증명 필요 |
| 새 주소 상한 0(출금 주소록을 켠 금고) | 사유 12(0.001 SOL도) | 사유 9(증명 검사가 상한보다 먼저) | **사유 12로 거부**, 아무것도 나가지 않음 | 같음(증명 기준과 총 상한은 그대로) |

- 새 주소 상한을 0으로 내리는 것은 강화라 즉시 적용된다(devnet에서 대기 정책 없음 확인). 0에서 올리는 것은 완화라 대기한다(단위 테스트 `new_dest_cap_zero_blocks_every_new_destination_even_with_a_proof`). 같은 테스트가 Observe 모드에서는 기록만 하는 것도 확인한다.
- 토큰은 바뀌지 않았다. 처음 보는 토큰 계정으로의 토큰 이체는 M-TOKEN 규칙대로 증명이 있으면 통과한다(사유 25는 증명이 없을 때만). 그래서 출금 주소록을 켠 금고에서도 증명자가 속아 서명한 토큰 이체는 새 토큰 계정으로 나갈 수 있고, 민트별 토큰 상한으로만 묶인다. 토큰의 Binance형은 여전히 **부분**이다.
- [추정] 토큰까지 넓히는 비용은 `docs/research/20-address-book-2026-12-13.md` 6장에 있다(규칙 한 조건, 등록 표시, CLI 옵션, 두 프로그램 재업그레이드와 회귀). 하지 않았다.

#### 0.8.2 주소 등록: `propose_change`, `apply_change`, `cancel_change`의 종류 3

| 명령 | 누가 | 하는 일 | 실패 |
|---|---|---|---|
| `propose_change(kind 3, key = 주소)` | 정책 권한자 | `eta = now + loosen_wait`, `expires_at = eta + pending_life`. 기다리는 주소를 프로토콜 대기 칸(`pending_protocol`)에 `{program = 주소, disc = "KOVADEST", class = 255}`로 넣는다. `ChangeProposed { kind: 3, key, protocol, eta, expires_at }` | 주소가 기본 키면 6019. 프로토콜 등록이 기다리는 중이면 6027. 주소 등록이 기다리는 중에 다시 요청하면 새 요청으로 바뀐다(같은 종류는 하나만 대기) |
| `apply_change(kind 3)` | 누구나 | 계정: 설정(w), 그 뒤 남은 계정 첫째로 장부 `["book", 멀티시그]`(w). 주소가 장부의 지급 주소 목록(`seen`, 16칸)에 있으면 SOL 표시를 더하고 첫 SOL 지급 시각을 0으로, 없으면 다음 칸(가장 오래된 칸)을 덮어 SOL 표시와 시각 0으로 넣는다. 덮인 주소는 지문만 `gone` 48칸에 남는다. `ChangeApplied` | 기다리는 주소 없음 6008, 대기 전 6009, 만료 뒤 6021, 장부가 없거나 다른 계정 6028 |
| `cancel_change(kind 3)` | 정책 권한자 | 기다리는 주소를 지운다. `ChangeCancelled` | 칸에 프로토콜이 기다리고 있으면 6008(같은 종류만 지움) |
| `propose_change(kind 2)` (바뀜) | 정책 권한자 | 프로토콜 등록 | 주소가 기다리는 중이면 6027. `KOVADEST` 표시가 붙은 항목은 6019 |

- `loosen_wait = max(정책 지연, 탈출 대기, 바닥 탈출 대기)`다. 운영 바닥 빌드에서는 86,400초 이상이고, 탈출 대기를 7일로 둔 금고(`2xCv…`, `717X4Z…`)는 7일이다. 개발 모드(대기 단축) 빌드는 바닥 120초다. `pending_life`는 0.6.2의 대기 중 정책과 같다.
- 첫 SOL 지급 시각을 0으로 넣으므로 등록 주소는 적용 즉시 "아는 SOL 주소"다(6.7의 시간창 규칙에 걸리지 않음).
- 계정 크기는 바뀌지 않았다(설정 2,129바이트, 장부 2,400바이트). `sizes_match_the_readers` 테스트가 통과하고, 12-12에 만든 금고 `2xCv…`, `717X4Z…`, `G8kv…`는 업그레이드 뒤에도 CLI로 읽힌다. 기존 명령의 계정 목록도 그대로이고, `apply_change`만 종류 3일 때 장부를 더 받는다.
- 실행 때 새 주소를 넣던 코드를 `book_take_slot`으로 빼서 등록과 같이 쓴다.

#### 0.8.3 오류 (끝에 추가, 기존 번호는 그대로)

| 오류 | 이름 | 메시지(코드 원문) |
|---|---|---|
| 6027 | `PendingSlotBusy` | a protocol registration or a destination registration is already waiting: cancel it first |
| 6028 | `BookMismatch` | apply_change(destination) needs the book account ["book", multisig] of this guard |

#### 0.8.4 CLI, 감시, 하니스

- 새 명령 `kova dest <멀티시그> --guard-program <ID> --keypair <키 파일> (--address <주소> | --apply | --cancel) [--yes] [--rpc URL]`(8.13).
- `kova watch`: 기다리는 항목이 주소 등록이면 "출금 주소 {주소} 등록(주소록)"으로 보이고, JSON `pending_protocol`에 `destination`이 붙는다. 텍스트의 줄 이름은 "등록 프로토콜 또는 출금 주소"다.
- `kova_rules::guard_state`: 장부 읽기에 지급 주소 목록(주소, 첫 SOL 지급 시각, 종류)을 더했다.
- 하니스 `live` 모드 `addrbook`(로컬 LiteSVM, 시계 이동), `devnet-addrbook`(74kJ…는 `KOVA_DEV=1`, AQvb…는 `KOVA_PROD_ID=1`). 장면 D1(증명자가 속은 Binance형 지급, 새 주소 상한 0 전과 뒤), D2(등록, 대기, 취소, 적용, 지급, 다른 주소는 계속 거부).

#### 0.8.5 시험과 devnet 실측

| 어디서 | 결과 | 기록 |
|---|---|---|
| 전체 `cargo test`(env-msvc) | 136개 통과(kova_rules 65, CLI 2 + 47 + 13, 가드 2, wasm 7) | `20-address-book-2026-12-13.md` 2장 |
| 로컬 LiteSVM(운영 바닥, 시계 이동), 장면 D1, D2 | 45/45(증명 붙인 단계는 로컬에 Ed25519 프리컴파일이 없어 devnet에서만) | `20-addrbook-local-2026-12-13.md` |
| devnet AQvb…(운영 설정, 빌드 `1bd4ac28b888c4db`), 장면 D1 | 25/26 | `20-addrbook-devnet-prod-AQvb-2026-12-13.md` |
| devnet 74kJ…(개발 모드, 빌드 `9b6cb58d9709f7c0`), 장면 D1, D2, 1차 | 50/53 | `20-addrbook-devnet-dev-74kJ-2026-12-13.md` |
| devnet 74kJ…, 2차 | 59/59 | `20-addrbook-devnet-dev-74kJ-2026-12-13-run2.md` |
| devnet AQvb…, 레이아웃 3 기존 장면 회귀 0~12, 13~21, 22~24 | 55/55, 69/69, 70/70(합 194/194) | `07-live-devnet-prod-2026-12-13-addrbook.md`, `-extra-`, `-modules-` |
| devnet 74kJ…, 같은 회귀 1~12, 13~21, 22~24, 25 | 75/75, 70/70, 70/70, 11/11(합 226/226) | `07-live-dev-devnet-2026-12-13-addrbook.md`, `-extra-`, `-modules-`, `-exit-demo-` |

- AQvb…의 실패 1줄과 74kJ… 1차의 실패 3줄은 하니스의 오류 번호 읽기 문제다. devnet은 실패를 `{"InstructionError":[0,{"Custom":6009}]}`로 돌려주는데 처음 판정기는 로컬 형식만 읽었다. 거래 자체는 기대한 번호(6009, 6027, 6028)로 실패했다. 판정기를 고쳐 74kJ…를 다시 돌린 것이 2차다. AQvb…는 다시 돌리면 등록 대기 24시간 때문에 금고 하나(0.26 SOL)가 또 묶여 다시 돌리지 않았다.
- 회귀의 기존 장면은 새 주소 상한 0.15 SOL 정책이라 이번 규칙 변경에 걸리지 않아야 하고, 실패 0줄이었다. 개발 모드 줄 수가 12-12(62, 58, 52, 8)보다 많은 것은 12-12 뒤에 붙은 회수 단계 줄 때문이다.
- 권한 교체 등록 장면 26~30은 돌리지 않았다. 지불자가 업그레이드 권한을 가진 대상 프로그램이 필요한데 12-12에 쓴 대상은 권한이 장면 금고로 넘어가 있고, 새 대상을 배포하려면 SOL이 더 든다. 이 장면은 따로 만드는 `rotation` PDA를 쓰고 이번 변경은 설정의 `pending_protocol` 칸과 실행의 새 주소 계산만 바꿨다 [추정: 영향 없음].

devnet 주요 거래(AQvb…, 운영 설정, D1 금고 멀티시그 `9nvw5wEDbkA7MtWCHjLDd3QfiJ7a7sVd3WdgsfN7emsP`, vault `3aapLPZgxPaWXpjgfuwQwZumxDu7hWJQCPLCSsrMZ4xC`, 정책: 증명 기준 0.2 SOL, 총 상한 0.5 SOL / 3,600초, 새 주소 상한 0.15 SOL에서 시작):

| 순서 | 무엇을 | 결과 | 거래 |
|---|---|---|---|
| 1 | 새 주소 X로 0.25 SOL, 증명자 서명 붙음(상한 0.15일 때) | 나감(증명 면제) | [실행](https://explorer.solana.com/tx/4NwCmJ829RmzoMPfQuzDu26spLZyvhMvXwJm6UmBrnjEmrqwvQh9ZzKzgwkQC5xVpNQ7Pd1oB2W8LpJp5GHVEYUB?cluster=devnet) |
| 2 | 정책 권한자가 새 주소 상한을 0으로 | 바로 적용 | [set_policy](https://explorer.solana.com/tx/4HdEkWp4Xuwn3yxDs3YLLUrhjAXxfNeQpSzrEcBouXGJ7gFhhA39RzrAbBjLM6EDNVYKfW4ifeS4rTUBgVQXHLhL?cluster=devnet) |
| 3 | 새 주소 Y로 0.25 SOL, 증명 없음 | 사유 9 | [실행](https://explorer.solana.com/tx/5cD9g9jWp4WrMddegbYGpJ1HimpUH1xPKtf63LALHGJMnQ4jtVoe6qFhdv1AZ1wBjC6wxYKTQR6k4DyN6qxnZmcs?cluster=devnet) |
| 4 | 새 주소 Y로 0.25 SOL, 증명자가 속아 서명 | **사유 12로 거부**, 금고 0.26 SOL 그대로, Y는 0, 47,120 CU | [실행 `ywd1qiRN…`](https://explorer.solana.com/tx/ywd1qiRNWwftkaHEK9PGTzWZPY6yw5fBwtGc9SR17mc3nLx9CZCukSNiotxyDCY8ALXDXbQmzV3piWbmVYQ37qr?cluster=devnet) |
| 5 | 새 주소 Z로 0.001 SOL | 사유 12 | [실행](https://explorer.solana.com/tx/4kzpKpkTiGxxbdEQv8S4kmBHBpn2HXHDr23gstU3aZGVkxG8iCW8diX9N9hKk12ddHJQPb9QkKsUQHwoLxFFna3E?cluster=devnet) |
| 6 | 이 금고가 지급한 적 없는 지불자로 0.001 SOL | 사유 12 | [실행](https://explorer.solana.com/tx/DRbKCFvB96yQtzgiTEmq3rGX6WnY66tQPhgKdySQuMauAzKEnF6Uh5iP3C1Pa2jMFMKkLtnNqiXwBKHLLL2dfbi?cluster=devnet) |
| 7 | 지불자 주소 등록 요청 | 적용 가능 시각 1797220167 = 요청 + 86,400초(2026-12-14 12:49 KST) | [propose_change](https://explorer.solana.com/tx/4ACbPkkUwkNBXcKd6CTDWFtQacNtozGyKQfgiEEhtXmr3Jbbx7dvhet76GwckbuT3K212hWrwZdSe3CqPRSe55bz?cluster=devnet) |
| 8 | 바로 적용 시도 | 6009 | [apply_change](https://explorer.solana.com/tx/5HJuAo876dis9tqsZJKt2ghVp59DwjToUvwigrRmcdtKfugpJa3RArhDRaLdTSRg4cL7rm4maUCVgSnjj8frA76Q?cluster=devnet) |

- [사실] 4의 거래는 성공으로 기록되고 로그에 `kova: execute blocked, reason 12`가 남는다. 가드는 막은 안건을 실패 거래가 아니라 기록으로 끝낸다(5.2.3의 17).

devnet 주요 거래(74kJ…, 개발 모드, 2차, D2 금고 멀티시그 `H1MwwtAghz6xsJxESWA3EwMdrB9xhM4nrxBH2cho1MDJ`, 처음부터 새 주소 상한 0으로 설치):

| 순서 | 무엇을 | 결과 | 거래 |
|---|---|---|---|
| 1 | 주소 Y 등록 요청 | 대기 칸에 Y | [propose_change](https://explorer.solana.com/tx/QW49w4xBSPCPPDnvXSEW4MWSaPoG93KkMG7n2UpfYSprfTW3oDCupRNpEF5gRt8g9ajc7FmMugw5F9s7sXgs7tT?cluster=devnet) |
| 2 | Y가 기다리는 동안 프로토콜 등록 요청 | 6027 | [거부](https://explorer.solana.com/tx/3q6f6kAsqMRUWww7Gw2o5Cj8ULCiBpVybj6j7SLTpK4L8J8xx1hxtNc6CVQ4EuP93doKNwcZiKtk1qxwYC8Df1yD?cluster=devnet) |
| 3 | 정책 권한자가 취소 | 대기 칸 비움 | [cancel_change](https://explorer.solana.com/tx/Uep4PfhWzL5qCbvLB21UHWtHfGoGLbhsAFEBeCG8uGeAxPqy8iJvzYmqVD5xE5a27nyu7T7RXR7u5QwUWKqhFHw?cluster=devnet) |
| 4 | 취소 뒤 적용 시도 | 6008 | [거부](https://explorer.solana.com/tx/2TAHCZh7LtDzdfKHCUmBTJG2grUynsxsKi4T61KLi9ZfTkKzCK68btZQg967cRL7XgUtcTAKhhreCUs2gySDuAu1?cluster=devnet) |
| 5 | 지불자 주소 등록 요청 | 적용 가능 시각 = 요청 + 124초 | [propose_change](https://explorer.solana.com/tx/3aF3c2mD6p3JNdKk6WD5DudMdeejfoPSCnk69VKkcSn5PXYVUNp2cY1bV1XZ8ZyeVt3Twijh82kFsV5WMPCZyRVv?cluster=devnet) |
| 6 | 바로 적용 시도 | 6009 | [거부](https://explorer.solana.com/tx/4ez5QuMGkQUVHFcD3oUrTr2Kx291d46a2pP4bUCPCYHY7MH6zC3U3daWQgXXWwj83zwFUFSrmKFDAWpjppRyZ6aW?cluster=devnet) |
| 7 | 대기 중 지불자에게 0.01 SOL | 사유 12 | [실행](https://explorer.solana.com/tx/4Af9Pfk1P99VvfS5LHTrNvQa6sVwVHCXBqVBX8fjWkPPGjB78EoB16WDG8SCbrkGyvrnTqjLbdbxUGGtPK6zZKL1?cluster=devnet) |
| 8 | 대기 뒤 장부 없이 적용 | 6028 | [거부](https://explorer.solana.com/tx/cQNjNtgAuZGQZkMDE9TcKadxnui73KC5xmdyKREmhokhs6PqDxxgv6uPhHURCTeZrynrK6Mtkh6Vbv8cGbD9x4e?cluster=devnet) |
| 9 | 대기 뒤 장부와 함께 적용(누구나) | 적용, 장부 지급 주소 목록에 (지불자, 시각 0, SOL) | [apply_change](https://explorer.solana.com/tx/4uSeEPHBy5TL4Y6GqYtg9YxJh53DBVbkJtF3vAZP6BqemZNYLEyYTj39ijrN9AqD2U3pgLHGbec24g9zumWn4JnJ?cluster=devnet) |
| 10 | 등록된 지불자에게 0.05 SOL | 나감 | [실행](https://explorer.solana.com/tx/4VLfsu1mnzcXohDv7KANoUDL9uQFL4wZcFqWPusKuY4d6mkNDDtAsmaJ9eahMeMEe3xGRaGDe6dfdBG634n3y7Zx?cluster=devnet) |
| 11 | 등록된 지불자에게 0.25 SOL, 증명 붙음 | 나감(증명 기준은 그대로) | [실행](https://explorer.solana.com/tx/i9gWgtZmZBoLDYSRf3dZ7Lp75kx7gv85HmAhEb2kqys3bc8G1AbYPfMzceq2RaajopttPdiJwJFdUmp4NNarj7p?cluster=devnet) |
| 12 | 등록 끝난 금고에서 다른 새 주소로 0.001 SOL | 사유 12 | [실행](https://explorer.solana.com/tx/C6Xix7ZWyATT35U58mLMmTTGkjwE1iVXoQxVnoP4oFV7XcxuC2muZqgY81Dr8xVdQGmrVaqpgDLkvTSYwmepmfH?cluster=devnet) |

#### 0.8.6 배포

| 프로그램 | 이전 | 12-13 업그레이드 | 업그레이드 거래 |
|---|---|---|---|
| AQvb…(운영 설정, `--features prod-id`) | 슬롯 532183556, 480,960바이트 | 슬롯 532492242, 485,840바이트, programdata 헤더 뒤 sha256 앞 16자 `1bd4ac28b888c4db` | [deploy](https://explorer.solana.com/tx/SrohahsrNUtEVZt5QpeD3mca8EuuVQcKY8NPPQbbbsZan7sBGepwGL7CoB9VFKEPB64yGm9zUf7vTmFYAW3Vy4a?cluster=devnet) |
| 74kJ…(개발 모드, `--features dev`) | 슬롯 532149827, 481,120바이트 | 슬롯 532492592, 486,000바이트, 같은 방식 sha256 앞 16자 `9b6cb58d9709f7c0`(하니스 보고서 머리말) | [deploy](https://explorer.solana.com/tx/QPZo5jW8Ee17cTuEan96Yid5o2rDXyw1VnWWSwYDfQn4SrHboUE2xfNg9djyTzuCCSRbniKPwqQEbNcpJo7bjTL?cluster=devnet) |

- 되돌리기용 이전 바이너리는 저장소 밖에 두었다(`20-address-book-2026-12-13.md` 7장). 메인넷 쓰기는 없다.
- 남은 시험 SOL: AQvb… D1 금고에 0.26 SOL. 새 주소 상한 0이라 지불자에게 돌려줄 수 없고, 지불자 등록이 2026-12-14 12:49 KST에 적용 가능해진다. 74kJ… 1차 실행의 D1 금고에도 0.26 SOL이 남았다(등록 대기는 끝나 있어 적용하면 돌려받을 수 있다).

#### 0.8.7 한계 (12장에 반영)

- SOL만. 토큰 출금은 여전히 부분(0.8.1).
- 기다리는 칸은 한 번에 하나. 프로토콜 등록과 주소 등록이 같은 칸을 쓴다(6027).
- 등록 주소는 지급 주소 목록 16칸에 들어간다. 다른 등록이나 토큰 지급으로 16칸이 넘치면 가장 오래된 칸부터 밀려나고, 밀려난 등록 주소는 출금 주소록을 켠 금고에서 다시 등록해야(다시 대기) 출금된다. 밀려난 주소는 `gone` 48칸에 지문으로 남아 닮은 주소 검사에만 쓰인다. 출금 주소록을 켠 금고는 새 주소로 지급하지 않으므로 고리를 채우는 것은 등록과 토큰 지급뿐이다.
- 받는 주소가 계속 바뀌는 곳(거래소 핫월렛 같은)에는 맞지 않는다. 새 주소마다 등록 대기가 들고 16개를 넘기면 밀려난다.
- 공격자가 정책 권한으로 주소를 등록하고 대기 동안 아무도 알아채 취소하지 않으면 그 주소로는 나간다. 대기 중 요청은 `ChangeProposed`와 `kova watch`로 보인다.
- 이미 지급했거나 등록한 주소가 속임수의 목적지이면 주소록은 막지 않는다.
- CLI에 주소록을 기본으로 켜는 설정은 없다. `kova install --new-dest-cap 0`으로 직접 정해야 한다(코드상 받는 값이고, CLI로 0을 넣어 설치해 본 기록은 없다). 설치 뒤 정책 변경 명령은 CLI에 없다.

---

## 1. 요약

### 1.1 문제

키를 훔치지 않고 서명하는 쪽(사람 또는 서명 시스템)을 움직여 자산을 빼 가는 사고가 반복된다. 키를 아무리 잘 지켜도 "정상 서명"이 나가면 체인은 그대로 실행한다. 솔라나 Squads v4 멀티시그에서는 특히 다음 세 가지가 이 위험을 키운다.

1. 승인된 안건(`Approved`)에는 만료가 없다. 몇 달 뒤에도 실행할 수 있다.
2. 설정 변경으로 `stale`이 된 승인 안건도 Squads는 실행해 준다.
3. `time_lock`이 0이면 승인과 실행이 한 거래에 들어갈 수 있어, 사람이 중간에 볼 틈이 없다.

### 1.2 약속

**승인 뒤, 실행 직전에 한 번 더.**

KOVA Guard는 고객 멀티시그와 가드 PDA를 바깥 Squads 멀티시그(`kova install`은 2-of-2로 만든다)로 묶고, 실행(Execute) 권한을 가드 PDA에만 준다(구조 B). 그래서 모든 실행이 가드 프로그램의 `execute` 명령을 지난다. 가드는 안건이 승인된 뒤, 실행되는 그 순간에 안건 메시지를 명령 단위로 해독해 실제 사건에서 뽑은 규칙(모듈)으로 다시 검사한다. 걸리면 실행하지 않고 막은 사실을 해시 체인과 이벤트로 남긴다.

설치 전에는 진단 도구(CLI `kova score`, 웹 화면)가 멀티시그 주소 하나로 설정을 읽어 어떤 사건 유형에 열려 있는지 점수로 보여 주고, 이 멀티시그에 가드를 바로 설치할 수 있는지 판정한다. 가드, CLI, 웹은 같은 규칙 크레이트(`kova_rules`)를 각각 SBF, 네이티브, WASM으로 빌드해 쓴다.

### 1.3 하는 것

| 하는 것 | 어디서 | 근거 |
|---|---|---|
| 안건 내용 해독과 판정(review) | 온체인, 누구나 호출 | `lib.rs` `review` |
| 실행 직전 재검사와 실행(execute) | 온체인, 누구나 호출 | `lib.rs` `execute` |
| 권한 변경, 소유자 변경, 설정 약화 거부 또는 대기 | M-AUTH, M-OWNER, M-CONFIG | `decide.rs`, `config.rs` |
| 대량 출금에 독립 증명자의 Ed25519 서명 요구 | M-PROOF | `proof.rs`, `lib.rs` `find_proof` |
| 시간창 총 상한과 처음 보는 주소 상한 | M-CAP | `decide.rs` `check_execute_split` |
| 출금 주소록(12-13): 새 주소 상한 0인 금고는 등록 안 된 주소로 가는 SOL 지급을 증명이 있어도 거부. 주소 등록은 완화 대기, 이벤트, 취소 가능 | M-CAP, `propose_change`, `apply_change`, `cancel_change` 종류 3 | `decide.rs` `check_execute_env`, `lib.rs`(0.8) |
| SPL 토큰 위임, 권한 이전, 발행, 새 토큰 계정 송금 통제 | M-TOKEN | `classify.rs`, `decide.rs` |
| 닮은 주소(앞뒤 4글자) 송금 차단 | M-LOOKALIKE | `classify.rs` `fingerprint` |
| 해독할 수 없는 안건은 거부(fail-closed) | 모듈과 무관 | `decide.rs` |
| 막힌 승인 안건의 두 단계 취소 | `request_cancel`, `cancel_proposal` | `lib.rs` |
| 모듈과 무관한 탈출 경로 | `request_exit`, `cancel_exit`, `exit` | `lib.rs`, `config.rs` `check_exit` |
| 프로그램 업그레이드 권한 교체의 사전 등록 | `register_rotation`, `close_rotation` | `lib.rs`, `rotation.rs` |
| 설치 전 설정 진단과 설치 판정 | CLI, 웹 | `scorer.rs`, `install.rs` |
| 운영 중 대기 상태 감시(읽기 전용) | CLI `kova watch` | `cli/src/watch.rs` |

### 1.4 하지 않는 것

- 키를 보관하지 않는다. 가드 PDA는 데이터 없는 PDA이고 `invoke_signed`로만 서명한다.
- 안건을 만들지 않는다. 구조 B 검사가 가드에게 Initiate 권한이 있으면 설치를 거부한다.
- 혼자 자금을 움직이지 않는다. 바깥 멀티시그 정족수에 고객 표가 필요하다.
- AI로 판정하지 않는다. CLI `--trace`는 자리만 있고 연결하지 않았다(`cli/src/trace.rs`).
- 프로그램 코드 버그, 오프체인 키 관리, 가드가 붙지 않은 지갑의 자산은 다루지 않는다.
- 메인넷에 배포하지 않았다. devnet만 쓴다.
- 방지율을 주장하지 않는다. 이 문서의 숫자는 장면 통과 수와 표본 집계이고, 사고를 몇 건 막았다는 수치가 아니다.

---

## 2. 문제 배경

### 2.1 사회공학형 사고

- [사실] TRM Labs의 2026년 상반기 보고서(게시 2026-07-01, 수정 2026-11-17)는 "Infrastructure and operational compromises"가 도난액의 약 76%라고 쓴다. 범주 이름은 "인프라와 운영 침해"이고, 본문은 시스템, 자격 증명, 서명 인프라 공격으로 설명한다. 같은 글에서 상반기는 207건, 도난액 9.72억 달러이며 이 범주는 건수로는 약 15%다. (저장소 밖 기록, 12-07 사건 수치 대조 5장)
- [주의] 이 76%는 "키와 운영 인프라 공격"이 아니라 원문 범주 "인프라와 운영 침해"로 적어야 한다. 원문 범주명에 "키"는 없다.
- 이 문서가 겨냥하는 공통점은 세 사건 모두에서 사실로 성립하는 한 문장이다: 키를 훔쳤다는 근거 없이, 서명하는 쪽(사람 또는 서명 시스템)을 움직여 정상 형태의 서명을 얻어 냈다.

### 2.2 세 사건 (날짜는 UTC)

#### SwissBorg / Kiln (2025-09-08)

| 항목 | 내용 | 근거 |
|---|---|---|
| 서명 시각 | 악성 "언스테이크" 거래 `5DCPDEVr…` 2025-08-31 09:55:37 UTC, 슬롯 363705172. durable nonce 거래(`advanceNonce`가 첫 명령) | `incident_evidence/kiln_2025-09/README.md` 1장 |
| 거래 내용 | 명령 0 `system.advanceNonce`, 명령 1 `stake.deactivate`(기대한 동작), 명령 2~9 `stake.authorize`(Withdrawer) 8개가 다른 stake 계정 8개의 출금 권한을 공격자 `TYFWG3hv…`로 바꿈. SOL 이동 없음(수수료만), 그래서 단순 시뮬레이션은 "잔액 변화 없음" | 같은 파일 |
| 출금 | 2025-09-08 12:22:03~12:25:08 UTC, 8건. 19,039.369 + 22,170.711 + 24,545.820 + 25,373.502 × 5 = 192,623.41 SOL (온체인 합계) | 저장소 밖 기록(12-07 대조) 1장 |
| 보도 | Rekt 192,600 SOL, 약 4,150만 달러 | 같음 |
| 키 | 고객 키 탈취 서술은 Kiln, Rekt 어디에도 없다. Kiln 글은 엔지니어 GitHub 토큰 탈취에서 시작해 Kiln Connect API가 악성 거래를 돌려줬고, 고객 수탁 쪽 서명자 정족수가 승인했다고 설명한다 | 같음 |

- [주의] Rekt는 도난 시각을 "9:00 AM UTC"로 적었지만 체인 기록은 12:22 UTC다.

#### Drift (2026-04-01)

| 항목 | 내용 | 근거 |
|---|---|---|
| 멀티시그 | Security Council `2LW6PSEj…`: Squads v4, 2-of-5, **time_lock 0**, `config_authority` `A1eC8n2t…`가 있는 통제형. 2026-03-25 16:58:31 UTC `MultisigCreateV2`로 만들어짐 | `incident_evidence/drift_2026-04/README.md` 2장, 3a S6 |
| 준비 | 2026-03-24 UTC부터 공격자 자금원 `FMJnBkVp…`가 nonce 계정 5개를 만듦. 그중 `7s7s…`(권한자 = 위원 39Jy…)와 03-31의 `EmYE…`(권한자 = 위원 6UJb…)가 공격에 쓰임 | 같은 파일 3a |
| 탈취 | 미리 서명받은 durable nonce 거래 2건. 1번이 안건 생성과 승인 1표, 2번이 승인 2표와 `VaultTransactionExecute`를 한 거래에서 실행. time_lock 0이라 같은 거래에서 실행이 허용됨. 내부 명령 Drift `update_admin`으로 관리자 교체 | 같은 파일 3c |
| 실행 시각 | 관리자 교체 거래 2건 2026-04-01 16:05:18, 16:05:19 UTC(KST 04-02 01:05). 첫 출금 16:06:09 UTC | 저장소 밖 기록 2장 |
| 금액 | 보도 2.7억~2.85억 달러(CoinDesk "at least $270 million", TRM 약 2.85억, BlockSec 285,279,417.69달러). 저장소에서는 가격을 매기지 않았다 | 같음 |
| 키 | BlockSec: "The signers' keys were not compromised". TRM: 서명자를 사회공학으로 속여 사전 서명하게 함 | 같음 |

- [12-07 수정됨] `docs/explainer.md` 1장 사건 표는 "멀티시그의 time_lock을 0으로 만든 뒤"라고 썼다. 12-07에 체인 기록(03-25에 처음부터 time_lock 0으로 새로 만든 보안 위원회 멀티시그, Drift 근거 README 3a S6)대로 고쳤다.
- [사실] 사건 뒤 위원회가 설정 변경 안건 4개를 만들었지만 모두 Squads 오류 6020 `NotSupportedForControlled`로 실패했다(통제형이라 멤버 투표로 설정을 못 바꿈). (Drift 근거 README 3f)

#### Binance (2026-10-29)

| 항목 | 내용 | 근거 |
|---|---|---|
| 솔라나 거래 | 단일 `system.transfer` **965,455.1 SOL**, 2026-10-29 20:10:18 UTC(KST 10-30 05:10), 슬롯 463,010,532, 서명 `5YvwLFWu…`, 받는 주소 `AffzFDKZ…` | `incident_evidence/binance_2026-10/README.md` Solana 장, 저장소 밖 기록 3장 |
| 같은 주소로 들어온 SOL | 같은 날 5건 합계 970,521.9 SOL. Binance 공식 "approximately 970,500 SOL", TRM 970,500 SOL | 같음 |
| 진입 경로(공식) | 공격자가 내부 지갑 서명 서비스(MPC 핫월렛)에 무단 접근. 변조된 Homebrew 설치, 가짜 채용 저장소, pyenv 교체. 공격 스크립트는 훔친 토큰으로 배포한 컨테이너에서 실행 | 같은 README "Official framing" |
| 서명 | 사람이 이체 화면을 보고 서명한 정황은 공식 글에 없다. 서명은 침해된 서명 서비스가 했다 | 저장소 밖 기록 3장 |
| 키 | 공식 글은 키 노출 여부를 밝히지 않았다. 이 문서는 키 상태를 단정하지 않는다 | 같음 |
| 규모 | 공식 "Approximately USD 6.34 billion in digital assets were impacted". 이는 **영향 규모**이지 손실액이 아니다. 그중 약 28.5억 달러는 동결 또는 차단. TRM은 63.6억 달러(이동 시점 가치) | 같음 |

- 이 문서는 63.4억 달러를 손실액으로 쓰지 않는다.
- KOVA와의 관계는 "솔라나로 옮긴 재현"뿐이다(11장 장면 6, 0.8의 장면 D1). KOVA가 이 사건을 막았다는 주장은 하지 않는다.
- 재현의 결과는 금고 설정과 자산에 따라 다르다(12-13).
  - 증명 없는 대량 SOL 이체: execute에서 막힌다(사유 9, 장면 6).
  - 증명자까지 속아 서명한 SOL 이체, 출금 주소록을 켠 금고(새 주소 상한 0): 등록 안 된 주소로는 execute에서 **거부**된다(사유 12). devnet AQvb…에서 증명 붙은 0.25 SOL이 거부되고 금고 잔액이 그대로였다(0.8.5).
  - 같은 이체, 새 주소 상한이 0보다 큰 금고: 증명이 새 주소 상한을 면제해 시간당 총 상한까지 나갈 수 있다. **부분**(12장 F1, F2).
  - 토큰 이체: 출금 주소록을 켠 금고에서도 여전히 **부분**이다(민트별 토큰 상한으로만 묶임, 0.8.1).

### 2.3 Squads v4 기초

| 개념 | 내용 | 근거 |
|---|---|---|
| 멀티시그 계정 | `create_key`, `config_authority`, `threshold`(u16), `time_lock`(u32), `transaction_index`(u64), `stale_transaction_index`(u64), `rent_collector`(Option), `bump`, `members`(키 + 권한 비트) | `crates/kova_rules/src/squads.rs` |
| 권한 비트 | Initiate = 1, Vote = 2, Execute = 4 | `squads.rs` `PERM_*` |
| autonomous | `config_authority`가 0(기본 키)이면 autonomous. 아니면 통제형(controlled): 그 키 하나로 멤버, 정족수, time_lock을 바꿈 | `Multisig::is_autonomous` |
| 안건 | VaultTransaction(금고가 서명할 메시지) 또는 ConfigTransaction(설정 동작 목록) + Proposal(투표 상태) | `squads.rs` |
| Proposal 상태 | Draft(0), Active(1), Rejected(2), Approved(3), Executing(4), Executed(5), Cancelled(6). 태그 뒤에 i64 시각(Executing 제외) | `Proposal::parse` |
| 거부 기준(cutoff) | 거부 표 수가 `투표자 수 - threshold + 1` 이상이면 Rejected. 2-of-2면 1 | `Multisig::cutoff`, 테스트 `outer_two_of_two_installs` |
| 실행 조건 | Execute 권한 멤버의 서명, Approved, `now - approved_at >= time_lock` | Drift 근거 README 4장 Squads v4 |
| time_lock 검사 위치 | 실행 때만(`VaultTransactionExecute::validate`, `ConfigTransactionExecute::validate`) | 같음 |
| 설정 변경과 stale | 설정 동작이 실행되면 `stale_transaction_index = transaction_index`. 그 전 안건은 새로 승인할 수 없다 | 같음 |
| 취소 | `proposal_cancel`은 Vote 멤버가 Approved 안건에 던지고, 취소 표가 정족수에 닿으면 Cancelled | `docs/explainer.md` 4.2, Squads 소스 인용 |
| spending limit | `spending_limit_use`는 정족수와 time_lock을 거치지 않는다 | `scorer.rs` S-SPEND, `config.rs` 주석 |
| 읽은 레이아웃 | Squads-Protocol/v4 main `3a39735` | `squads.rs` 머리말 |

### 2.4 승인과 실행 사이의 빈자리

| 빈자리 | 왜 위험한가 | KOVA의 대응 |
|---|---|---|
| Approved에 만료가 없다 | 승인 당시와 실행 시점의 상황(정책, 사용량, 증명)이 다를 수 있다 | execute에서 지금 정책으로 다시 판정 |
| stale 승인 안건도 실행된다 | 설정 변경 전에 받아 둔 승인으로 실행 | vault 안건이 `tx_index <= stale_transaction_index`면 사유 28로 막음 |
| time_lock 0 | 승인과 실행이 한 거래에. durable nonce와 합치면 미리 받은 승인으로 즉시 실행 | 가드 표와 실행은 미리 받아 둘 수 없음(그 순간 프로그램이 판정). 진단 S-TL0 |
| 실행자가 누구든 내용을 다시 보지 않는다 | Squads 실행은 저장된 메시지를 그대로 CPI한다. 승인만이 관문이다 | 실행 권한을 가드에만 두고 실행 직전에 해독 |
| 통제형 멀티시그 | `config_authority` 한 키로 구성을 바꿈 | 설치 거부(6000), 진단 S-CTRL |
| spending limit | 정족수, time_lock 우회 | 설정 안건으로 추가 거부(사유 16), 설치 전 진단 S-SPEND 필수 |

---

## 3. 왜 솔라나인가

| 성질 | 내용 | 근거 |
|---|---|---|
| 안건 내용이 체인 계정에 있다 | Squads의 VaultTransaction 계정에 실행될 메시지가 Borsh로 저장된다. 다른 프로그램이 실행 전에 읽고 해독할 수 있다 | `squads.rs` `VaultTransaction::parse`, `docs/dev-spec-v0.2.md` 8장 |
| 계정과 프로그램을 미리 선언한다 | 메시지에 계정 키 목록과 명령별 프로그램 인덱스가 있다. 가드는 무엇을 부르는지 실행 전에 안다 | `classify.rs` |
| 실행 권한이 멤버별로 나뉜다 | Squads v4의 Execute 비트를 가드에게만 주면 모든 실행이 가드를 지난다 | `config.rs` `check_outer` |
| PDA가 서명한다 | 가드 PDA는 키 없이 `invoke_signed`로 투표와 실행을 한다. 서버가 서명을 골라 낼 수 없다 | `lib.rs` `review`, `execute` |
| 사후 동결이 어렵다 | SOL과 stake는 사후에 동결할 수 없어, 실행 전에 멈추는 것의 가치가 크다 | `docs/explainer.md` 2.4, dev-spec 8장 |
| durable nonce | 사람의 표는 미리 받아 둘 수 있지만, 가드 표는 그 순간 판정해서 낸다 | 장면 4(Drift형) |
| ALT | 주소 조회 테이블을 써도 표 계정을 받아 온체인에서 풀 수 있다. 풀 수 없으면 검증 불가 | `lib.rs` `resolve_alts` |
| 프리컴파일 | Ed25519 서명 검증을 같은 거래의 프리컴파일 명령과 instructions sysvar로 확인한다 | `proof.rs`, `lib.rs` `find_proof` |

- [사실] CPI 깊이: 가드 `execute`(1) → Squads 실행(2) → 대상 프로그램(3) → system/stake(4). 솔라나 한도 5 안이다(`docs/explainer.md` 4.2의 6).
- [사실] 재진입: 솔라나는 A→B→A 호출을 막는다. 그래서 vault 메시지가 가드를 부르면 구조상 검증 불가로 처리하고(사유 7), 정책 변경은 `execute`를 타지 않고 별도 명령(`set_policy`)으로 한다.

---

## 4. 아키텍처

### 4.1 구조 B

```
고객 멀티시그(사람 n-of-m 등) ──(그 vault PDA가 멤버: Initiate, Vote)──┐
                                                                         ▼
KOVA 가드 PDA ["signer", 바깥 멀티시그] ──(Vote, Execute)──▶ 바깥 Squads 멀티시그 (2-of-2로 만듦, autonomous)
                                                                         │
                                                                         ▼
                                                          바깥 vault: 자산, admin, stake, upgrade 권한
```

권장 권한 배치:

| 권한 | 고객 멤버(안쪽 멀티시그 vault 또는 키) | 가드 PDA |
|---|---|---|
| Initiate(안건 만들기) | 있음 | **없어야 함** |
| Vote(투표) | 있음 | **있어야 함** |
| Execute(실행) | **없어야 함** | **있어야 함(가드만)** |

#### 구조 B 조건 (정확히 코드대로)

`crates/kova_rules/src/config.rs` `check_outer` → `check_members`. 위에서부터 차례로 보고, 처음 어긋난 것을 오류로 돌려준다.

| 순서 | 조건 | 어긋나면 (`InstallError`) |
|---|---|---|
| 1 | 멀티시그가 autonomous(`config_authority` = 0) | `Controlled` |
| 2 | 가드 서명자 PDA가 멤버 | `GuardNotMember` |
| 3 | 가드에게 Vote 비트 | `GuardLacksVote` |
| 4 | 가드에게 Execute 비트 | `GuardLacksExecute` |
| 5 | 가드에게 Initiate 비트가 **없음** | `GuardCanInitiate` |
| 6 | 가드 말고 Execute 비트를 가진 멤버가 없음 | `OtherExecutor` |
| 7 | 가드 말고 Vote 멤버 수 < threshold (고객 투표 멤버만으로 정족수 불가) | `GuardNotRequired` |

- 한 줄로: 고객 투표 멤버만으로는 정족수를 채울 수 없고, 실행 권한은 가드만 가지며, 가드는 안건을 만들 수 없다.
- `kova install`과 장면은 2-of-2로 만들지만 조건은 일반형이다. [추정, 코드 계산만 하고 장면 없음] 예를 들어 가드 + 고객 투표 멤버 2명, threshold 3이면 7번 조건(2 < 3)을 만족하고, cutoff는 `3 - 3 + 1 = 1`이라 가드 한 표로 거부된다.
- [사실] 테스트 `outer_bad_setups_refused`(`tests.rs` 258행): 사람 3명이 있는 멀티시그에 가드를 투표 멤버로 더해 3-of-4로 만들면 `GuardNotRequired`로 거부된다. 이 구성의 cutoff는 2라 가드 혼자서는 거부할 수 없다. 통제형(`Controlled`), 사람에게 Execute(`OtherExecutor`), 가드에게 Initiate(`GuardCanInitiate`)도 같은 테스트가 거부를 확인한다.

#### 설치(`initialize`)가 추가로 보는 것

| 조건 | 어긋나면 |
|---|---|
| 서명자 `customer`가 가드가 아닌 Vote 멤버 | 6014 `NotCustomer` |
| 멀티시그 `transaction_index == 0` (안건을 한 번도 만든 적 없음) | 6015 `NotFresh` |
| 정책 `auth_response` ≤ 2 | 6019 `PolicyValueInvalid` |
| 정책이 바닥 안(`policy_within`) | 6001 `BelowFloor` |
| 등록 프로토콜 ≤ 4 | 6002 `TooManyProtocols` |

- 왜 `transaction_index == 0`인가 [사실]: 가드는 spending limit 계정을 온체인에서 다 셀 수 없다(주소가 임의 키에서 나온다). 안건을 한 번도 만들지 않은 autonomous 멀티시그는 설정 안건으로 spending limit을 붙일 기회가 없었다(`lib.rs` 84~89행 주석, 12-03 V1 M4).
- 예외 [사실]: 통제형일 때 `config_authority`가 안건 없이 spending limit을 직접 붙이고 autonomous로 바꾸면 `transaction_index`는 0 그대로라 설치된다(장면 B-L4, 12장 F4). 이것은 설치 전 CLI 진단(S-SPEND)으로만 잡는다.

### 4.2 역할

| 역할 | 누구 | 할 수 있는 일 | 할 수 없는 일 |
|---|---|---|---|
| 고객 멤버 | 바깥 멀티시그의 가드 아닌 Vote 멤버(권장: 안쪽 Squads 멀티시그 vault) | 안건 생성(Initiate가 있을 때), 승인 표, `initialize`, `request_cancel`, `request_exit`, `cancel_exit`, Squads `proposal_cancel` 표 | 혼자 실행. 가드 없이 정족수 채우기 |
| 정책 권한자 (`policy_authority`) | 설치 때 정한 키 하나. 권장: 고객의 기존 멀티시그 | `set_policy`, `cancel_policy`, `register_rotation`, `close_rotation` | 탈출 요청과 취소(12-03부터), 안건 생성, 실행, 정책 권한자 교체(명령 없음) |
| 증명자 (`attester`) | 설치 때 정한 Ed25519 키. 권장: 고객 쪽 독립 담당자 | 대량 출금 증명 메시지에 서명 | 그 밖의 모든 것 |
| 누구나 | 수수료를 내는 임의의 지갑 | `review`, `execute`, `apply_policy`, `cancel_proposal`(요청이 있을 때), `exit`(대기가 끝났을 때) | 판정 결과를 바꾸기. 결과는 안건 내용과 정책으로만 정해진다 |
| KOVA | 프로그램 작성자, 현재 업그레이드 권한 보유 | 프로그램 업그레이드(감사 뒤 제거 예정) | 키 보관, 안건 생성, 혼자 실행 |

- [사실] 정책 권한자와 증명자는 설치 때 `InitArgs`로 정해지고, 바꾸는 명령이 없다(`lib.rs` 명령 목록).
- [사실] "고객 멤버" 판정은 `initialize`, `request_cancel`, `request_exit`, `cancel_exit`가 모두 같은 규칙(`check_customer` 또는 같은 식)을 쓴다: 바깥 멀티시그 멤버이고, Vote 비트가 있고, 가드 서명자 PDA가 아니다.

### 4.3 계정 목록

#### 4.3.1 KOVA 가드 계정

| 계정 | 소유 프로그램 | 시드 | 크기 | 생성 | 닫힘 |
|---|---|---|---|---|---|
| `GuardConfig` | 가드 | `["guard", 바깥 멀티시그]` | 1,842바이트 (8 + InitSpace 1,834) | `initialize` | 닫는 명령 없음(탈출 뒤에도 남음) |
| 가드 서명자 PDA | (데이터 없음) | `["signer", 바깥 멀티시그]` | 0 | 만들지 않음. 주소만 씀 | 해당 없음 |
| `ReviewRecord` | 가드 | `["review", GuardConfig 주소, tx_index u64 LE]` | 133바이트 | `review`(지불자가 rent 부담) | 닫는 명령 없음 |
| `RotationApproval` | 가드 | `["rotation", GuardConfig 주소, tx_index u64 LE]` | 48바이트 | `register_rotation`(정책 권한자가 rent 부담) | `close_rotation`(rent는 정책 권한자에게) |

- [사실] 가드 서명자 PDA는 멀티시그 주소만으로 미리 계산할 수 있다. 그래서 바깥 멀티시그를 만들 때 이 PDA를 멤버로 넣고, 그 뒤 `initialize`를 부른다(`lib.rs` 69행 주석).
- [사실] 탈출 뒤에도 `GuardConfig`는 남는다. 12-05 CLI 실측에서 탈출한 devnet 멀티시그 `A5KZ…`의 설정 계정을 `kova watch`가 읽었다(`docs/cli.md` 실측).

#### 4.3.2 `GuardConfig` 필드 (Borsh 순서)

판별자 `sha256("account:GuardConfig")[..8]` = `5f af 76 32 c1 71 25 fa` (`guard_state.rs`).

| 순서 | 필드 | 타입 | 바이트 | 오프셋 | 뜻 |
|---|---|---|---|---|---|
| 0 | (판별자) | [u8; 8] | 8 | 0 | |
| 1 | `multisig` | Pubkey | 32 | 8 | 바깥 멀티시그 |
| 2 | `policy_authority` | Pubkey | 32 | 40 | 정책 권한자 |
| 3 | `attester` | Pubkey | 32 | 72 | 증명자 |
| 4 | `bump` | u8 | 1 | 104 | 설정 PDA bump |
| 5 | `signer_bump` | u8 | 1 | 105 | 가드 서명자 PDA bump |
| 6 | `policy` | `PolicyData` | 60 | 106 | 지금 정책(6.10) |
| 7 | `pending` | Option<`PendingPolicy`> | 1 또는 69 | 166 | 대기 중 정책과 적용 가능 시각 `eta`(i64) |
| 8 | `cap` | `CapData` | 24 | 가변 | `window_start` i64, `spent` u64, `spent_new_dest` u64 |
| 9 | `seen` | [Pubkey; 16] | 512 | 가변 | 지급한 적 있는 목적지 16칸 |
| 10 | `seen_next` | u8 | 1 | 가변 | 다음에 덮을 칸 |
| 11 | `seen_fp` | [[u8; 8]; 16] | 128 | 가변 | 칸마다 지갑이 보여 주는 지문(base58 앞 4 + 뒤 4) |
| 12 | `seen_kind` | [u8; 16] | 16 | 가변 | 칸마다 1 = SOL(`SEEN_SOL`), 2 = 토큰(`SEEN_TOKEN`), 둘 다면 3 |
| 13 | `seen_sol_at` | [i64; 16] | 128 | 가변 | 칸마다 첫 SOL 지급 시각 |
| 14 | `gone` | [[u8; 12]; 48] | 576 | 가변 | 밀려난 목적지의 지문 8바이트 + 키 바이트 16..20(4바이트) |
| 15 | `gone_next` | u8 | 1 | 가변 | |
| 16 | `protocols` | [`ProtocolEntry`; 4] | 172 | 가변 | 등록 프로토콜(각 43바이트) |
| 17 | `protocol_count` | u8 | 1 | 가변 | |
| 18 | `record_seq` | u64 | 8 | 가변 | 해시 체인 순번 |
| 19 | `record_hash` | [u8; 32] | 32 | 가변 | 해시 체인 최신값 |
| 20 | `exit_ready_at` | i64 | 8 | 가변 | 0 = 탈출 요청 없음. 아니면 `exit` 가능 시각 |

- [사실] 합: `pending`이 Some일 때 1,842바이트(`GUARD_CONFIG_LEN`). 계정 크기는 InitSpace 최댓값으로 고정된다.
- [사실] Borsh는 `Option::None`을 1바이트로 쓴다. 그래서 `pending`이 None이면 8번 필드부터 68바이트 앞으로 당겨지고 계정 끝에 0이 남는다. 고정 오프셋은 `pending` 앞(0~166)까지만 성립한다. `kova_rules::guard_state::GuardView::parse`는 순서대로 읽는다. CLI는 정책 권한자(40..72)와 증명자(72..104)만 고정 오프셋으로 읽는다(`collect.rs`).
- `ProtocolEntry` (43바이트): `program` Pubkey, `disc` [u8; 8], `class` u8(0 AdminChange, 1 ParamChange, 2 Benign, 3 Withdraw, 그 밖은 가장 엄한 AdminChange로 읽음), `amount_off` u8(255 = 금액 없음), `dest_idx` u8.

#### 4.3.3 `ReviewRecord` 필드 (133바이트, 고정 오프셋)

판별자 `62 a5 a3 1f c6 f8 8f 67`.

| 필드 | 타입 | 오프셋 | 뜻 |
|---|---|---|---|
| `config` | Pubkey | 8 | 가드 설정 |
| `tx_index` | u64 | 40 | 안건 번호 |
| `kind` | u8 | 48 | 0 vault, 1 config, 255 그 밖(batch 등) |
| `msg_hash` | [u8; 32] | 49 | vault면 메시지 바이트의 SHA-256, config면 계정 데이터 전체의 SHA-256, 그 밖은 0 |
| `alt_hash` | [u8; 32] | 81 | ALT에서 푼 키들을 이어 붙인 SHA-256. ALT 없으면 0, 표를 풀 수 없으면 `0xff` × 32 |
| `reviewed_at` | i64 | 113 | review 시각 |
| `verdict` | u8 | 121 | 0 Allow, 1 Hold, 2 Reject, 3 Unverifiable |
| `reason` | u8 | 122 | 사유 코드(5.5) |
| `hold_until` | i64 | 123 | Hold면 `reviewed_at + delay`, 아니면 `reviewed_at` |
| `bump` | u8 | 131 | |
| `cancel_requested` | bool | 132 | 고객 멤버가 `request_cancel`을 불렀는지 |

#### 4.3.4 `RotationApproval` 필드 (48바이트)

판별자 `84 71 d6 f1 c7 95 ae e5`(`guard_state.rs`의 `[132, 113, 214, 241, 199, 149, 174, 229]`).

| 필드 | 타입 | 오프셋 | 뜻 |
|---|---|---|---|
| `msg_hash` | [u8; 32] | 8 | 등록한 vault 안건의 메시지 SHA-256 |
| `expires_at` | i64 | 40 | 만료 시각(unix 초). 이 시각 전에만 유효 |

#### 4.3.5 Squads 쪽 계정과 시드 (가드가 읽거나 계산하는 것)

| 계정 | 시드(프로그램 `SQDS4ep6…`) | 가드가 하는 일 |
|---|---|---|
| Multisig | (생성 때 `create_key`에서) | `read_multisig`: 소유자가 Squads인지(아니면 6003), 판별자 `e0 74 79 ba 44 a1 4f ec`로 파싱(실패 6004) |
| vault | `["multisig", 멀티시그, "vault", vault_index]` (+ bump) | `execute`, `review`에서 그 거래의 진짜 금고 PDA를 `vault_bump`로 계산 |
| VaultTransaction | `["multisig", 멀티시그, "transaction", index u64 LE]` | 판별자 `a8 fa a2 64 51 0e a2 cf`. 메시지 해석과 해시 |
| ConfigTransaction | 같은 시드 | 판별자 `5e 08 04 23 71 8b 8b 70`. 설정 동작 목록 |
| Proposal | `["multisig", 멀티시그, "transaction", index, "proposal"]` | 판별자 `1a 5e bd bb 74 88 35 21`. 상태 확인 |
| 임시 서명자 | `["multisig", 거래 계정, "ephemeral_signer", i, bump]` | 허용 서명자 목록 계산 |
| 전역 설정 | `["multisig", "program_config"]` | 로컬 시험에서 devnet 사본을 넣음(`fixtures/squads_program_config_devnet.b64`) |

가드가 부르는 Squads 명령(판별자 = `sha256("global:<이름>")[..8]`, `squads.rs`):

| 명령 | 판별자 | 가드에서 쓰는 곳 |
|---|---|---|
| `proposal_approve` | `90 25 a4 88 bc d8 2a f8` | `review`(Allow, Hold), `exit` |
| `proposal_reject` | `f3 3e 86 9c e6 6a f6 87` | `review`(Reject, Unverifiable) |
| `proposal_cancel` | `1b 2a 7f ed 26 a3 54 cb` | `cancel_proposal` |
| `vault_transaction_execute` | `c2 08 a1 57 99 a4 19 ab` | `execute`(vault) |
| `config_transaction_execute` | `72 92 f4 bd fc 8c 24 28` | `execute`(config), `exit` |

- 투표 명령 데이터는 판별자 뒤에 `ProposalVoteArgs { memo: None }`을 뜻하는 0 한 바이트를 붙인다.
- `config_transaction_execute`의 선택 계정 두 개(rent 지불자, system program)는 비워 두고, Anchor 관례대로 그 자리에 Squads 프로그램 ID를 넣는다(`lib.rs` 400행 주석).

#### 4.3.6 가드가 고정한 프로그램 주소 (`lib.rs` 26~35행)

| 상수 | 주소 |
|---|---|
| `SQUADS_ID` | `SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf` |
| `STAKE_ID` | `Stake11111111111111111111111111111111111111` |
| `LOADER_V3_ID` | `BPFLoaderUpgradeab1e11111111111111111111111` |
| `COMPUTE_BUDGET_ID` | `ComputeBudget111111111111111111111111111111` |
| `TOKEN_ID` | `TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA` |
| `TOKEN_2022_ID` | `TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb` |
| `ATA_ID` | `ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL` |
| `ED25519_ID` | `Ed25519SigVerify111111111111111111111111111` |
| `IX_SYSVAR_ID` | `Sysvar1nstructions1111111111111111111111111` |
| `ALT_ID` | `AddressLookupTab1e1111111111111111111111111` |
| System | `anchor_lang::solana_program::system_program::ID` |

가드 상수 (`lib.rs` 37~49행): `SEED_GUARD = "guard"`, `SEED_SIGNER = "signer"`, `SEED_REVIEW = "review"`, `SEED_ROTATION = "rotation"`, `MAX_PROTOCOLS = 4`, `SEEN_LEN = 16`, `GONE_LEN = 48`, `SEEN_SOL = 1`, `SEEN_TOKEN = 2`, `MAX_PROOF_TTL = 600`(초), `KIND_VAULT = 0`, `KIND_CONFIG = 1`.

### 4.4 판정 기록: 해시 체인

[사실] `lib.rs` `chain` 함수:

```
record_seq = record_seq + 1   (포화 덧셈)
record_hash = SHA-256( 이전 record_hash (32바이트)
                    || record_seq (u64 LE, 증가 뒤 값)
                    || tx_index (u64 LE)
                    || [stage (u8), verdict 코드 (u8), reason 코드 (u8)]
                    || slot (u64 LE, Clock::get().slot) )
```

| stage | 언제 | verdict | reason |
|---|---|---|---|
| 0 | `review` | 판정 코드(0~3) | 판정 사유 |
| 1 | `execute` (막힘) | 2 (Reject) | 막은 사유 |
| 1 | `execute` (실행) | 0 (Allow) | 0 |
| 2 | `exit` | 0 | 0 |
| 3 | `cancel_proposal`(가드 취소 표) | 0 | 0 |
| 4 | `request_cancel`(취소 요청) | 0 | 0 |

- 시작값: `initialize`가 `record_seq = 0`, `record_hash = 0` × 32로 둔다.
- 체인에 들어가지 않는 것 [사실]: `initialize`, `set_policy`, `apply_policy`, `cancel_policy`, `request_exit`, `cancel_exit`, `register_rotation`, `close_rotation`. 이들 가운데 일부는 이벤트만 남긴다(5.4).
- [사실] 막힌 execute는 원래 판정이 Unverifiable이었어도 체인과 이벤트에는 verdict 2(Reject)와 그 사유로 남는다(`lib.rs` 336행 `Verdict::Reject(r)`).
- [사실] 이 체인을 읽어 누락이나 변조를 확인하는 제3자 도구는 저장소에 없다(12장 F15).

---

## 5. 가드 프로그램 명세 (`programs/kova_guard/src/lib.rs`)

### 5.1 프로그램 개요

| 항목 | 값 |
|---|---|
| 프레임워크 | Anchor (`anchor-lang` =1.2.2) |
| 프로그램 ID (기본 빌드) | `74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX` |
| 프로그램 ID (`prod-id` 기능) | `AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ` |
| 빌드 기능 | `dev`(개발 모드, 바닥 10초와 120초), `prod-id`(둘째 ID). 둘을 같이 켜면 `compile_error!` |
| 개발 모드 표식 | `DEV_MARKER = "KOVA-DEV-BUILD: short waits (delay floor 10 s, exit floor 120 s), not for production"`. 개발 빌드는 `initialize`와 `request_exit`에서 이 문자열을 로그로 남긴다 |
| 의존성 | `kova_rules`(경로), `solana-sha256-hasher` =3.1.0 |
| 명령 수 | 13개 |

명령 한눈에:

| 명령 | 호출자 | Squads CPI | 해시 체인 | 이벤트 |
|---|---|---|---|---|
| `initialize` | 지불자 + 고객 멤버 서명 | 없음 | 시작값 | 없음 |
| `review` | 누구나 | `proposal_approve` 또는 `proposal_reject` | stage 0 | `GuardVerdict` |
| `execute` | 누구나 | `vault_transaction_execute` 또는 `config_transaction_execute`(통과할 때만) | stage 1 | `GuardVerdict` |
| `set_policy` | 정책 권한자 | 없음 | 없음 | `PolicyTightened` 또는 `PolicyLoosenPending` |
| `apply_policy` | 누구나 | 없음 | 없음 | 없음 |
| `cancel_policy` | 정책 권한자 | 없음 | 없음 | 없음 |
| `request_cancel` | 고객 멤버 | 없음 | stage 4 | `CancelRequested` |
| `cancel_proposal` | 누구나(요청이 있을 때) | `proposal_cancel` | stage 3 | `GuardCancelVoted` |
| `request_exit` | 고객 멤버 | 없음 | 없음 | `ExitRequested` |
| `cancel_exit` | 고객 멤버 | 없음 | 없음 | `ExitCancelled` |
| `exit` | 누구나(대기 뒤) | `proposal_approve`(필요할 때) + `config_transaction_execute` | stage 2 | `GuardExited` |
| `register_rotation` | 정책 권한자 | 없음 | 없음 | `RotationRegistered` |
| `close_rotation` | 정책 권한자 | 없음 | 없음 | `RotationClosed` |

### 5.2 명령별 명세

표기: 계정 열의 `S`는 서명자, `W`는 쓰기 가능, `PDA(…)`는 Anchor 시드 제약, `addr=`는 주소 고정, `owner=`는 소유자 고정.

#### 5.2.1 `initialize(args: InitArgs)`

인자 `InitArgs` (Borsh 순서):

| 필드 | 타입 |
|---|---|
| `policy` | `PolicyData` (60바이트, 6.10) |
| `policy_authority` | Pubkey |
| `attester` | Pubkey |
| `protocols` | Vec<`ProtocolEntry`> (u32 길이 + 각 43바이트) |

계정 (`Initialize`):

| # | 이름 | 속성 | 설명 |
|---|---|---|---|
| 1 | `payer` | S, W | 설정 계정 rent 지불 |
| 2 | `customer` | S | 가드 아닌 Vote 멤버(핸들러에서 확인) |
| 3 | `multisig` | 검사 없음(핸들러에서 소유자와 레이아웃) | 바깥 멀티시그 |
| 4 | `config` | init, W, PDA(`["guard", multisig]`), 크기 8 + 1,834 | 새 `GuardConfig` |
| 5 | `guard_signer` | PDA(`["signer", multisig]`) | 데이터 없는 PDA |
| 6 | `system_program` | Program | |

검사 순서 (핸들러):

1. `read_multisig`: 소유자 Squads가 아니면 6003, 파싱 실패 6004.
2. `check_outer`(구조 B 7조건, 4.1): 실패하면 로그 `install refused: <오류>` 뒤 6000.
3. `customer`가 가드 서명자 PDA가 아니고 Vote 멤버인가: 아니면 6014.
4. `transaction_index == 0`: 아니면 6015.
5. (개발 빌드면 `DEV_MARKER` 로그)
6. `auth_response` ≤ 2: 아니면 6019.
7. `policy_within(policy, FLOORS)`: 아니면 6001.
8. `protocols.len()` ≤ 4: 아니면 6002.
9. 필드 초기화: `pending = None`, `cap = 0`, `seen`, `seen_fp`, `seen_kind`, `seen_sol_at`, `gone` 모두 0, `seen_next = 0`, `gone_next = 0`, `protocols` 복사, `record_seq = 0`, `record_hash = 0`, `exit_ready_at = 0`.

- [사실] 이벤트를 남기지 않는다.
- [사실] 고객 멤버가 안쪽 Squads 멀티시그 vault면 설치도 그 멀티시그의 안건(Squads → 가드 CPI)으로 한다. 로컬에서 43,535 CU로 확인했다(`docs/explainer.md` 2.2).
- [사실] 장면 13: 고객도 Execute를 가진 멀티시그, threshold 1 멀티시그는 모두 6000으로 거부(로컬, devnet).

#### 5.2.2 `review(tx_index: u64)`

계정 (`Review`):

| # | 이름 | 속성 | 설명 |
|---|---|---|---|
| 1 | `payer` | S, W | ReviewRecord rent 지불. 누구나 |
| 2 | `config` | W, PDA(`["guard", multisig]`, bump = `config.bump`) | |
| 3 | `multisig` | 검사 없음(소유자, 레이아웃은 핸들러) | 키는 config 시드로 묶임 |
| 4 | `proposal` | W | Squads Proposal |
| 5 | `transaction` | owner = Squads | VaultTransaction 또는 ConfigTransaction |
| 6 | `guard_signer` | W, PDA(`["signer", multisig]`, bump = `signer_bump`) | CPI 서명자 |
| 7 | `record` | init, W, PDA(`["review", config, tx_index LE]`) | 새 `ReviewRecord` |
| 8 | `squads_program` | addr = `SQUADS_ID` | |
| 9 | `system_program` | Program | |
| 나머지 | ALT 표 계정 | 메시지가 ALT를 쓰면 lookup 순서대로 맨 앞에 N개 | |

검사 순서:

1. `read_multisig`, `read_proposal`(각 6003, 6004).
2. `proposal.transaction_index == tx_index`이고 `proposal.multisig == multisig`: 아니면 6005.
3. 상태가 Active: 아니면 6006.
4. 거래 계정이 ConfigTransaction이고 파싱되며 동작 중 `RemoveMember(가드 서명자)`가 있으면 **표를 던지지 않고** 6013 `UseExitPath`.
5. `evaluate`(5.3):
   - `config.multisig == multisig`가 아니면 6005.
   - VaultTransaction: 파싱(6004), `vt.multisig`와 `vt.index` 비교(6005), 메시지 바이트 SHA-256, 진짜 금고 PDA 계산, ALT가 있으면 `resolve_alts`(표 계정 부족 또는 키 불일치 6016, 풀 수 없으면 검증 불가), 분류, `decide_vault`, 그다음 메시지 서명자 검사(허용 판정인데 금고와 임시 서명자 말고 서명자가 있으면 Reject 27).
   - ConfigTransaction: 계정 데이터 전체 SHA-256. 파싱 실패면 Unverifiable 18. 파싱되면 `ct.multisig`, `ct.index` 비교(6005) 뒤 `decide_config`.
   - 그 밖의 판별자(batch 등): kind 255, Unverifiable 4.
6. `hold_until`: Hold면 `now + delay`, 아니면 `now`.
7. 판정이 Allow나 Hold면 `proposal_approve`, 아니면 `proposal_reject`를 가드 서명자로 CPI.
8. ReviewRecord 기록: `config`, `tx_index`, `kind`, `msg_hash`, `alt_hash`, `reviewed_at = now`, `verdict`, `reason`, `hold_until`, `bump`, `cancel_requested = false`.
9. 해시 체인 stage 0, `GuardVerdict` 이벤트(`observed` 포함).

- [사실] 결과는 안건 내용과 정책으로만 정해지므로 누가 불러도 같다.
- [사실] ALT 표 계정을 빼고 부르면 판정이 아니라 거래 오류(6016)다. review는 누구나 부를 수 있어서, 표를 빼고 불러 거부표를 넣는 방해를 막으려는 설계다(`lib.rs` 745~750행 주석).
- [추정] 같은 안건 번호로 두 번째 `review`를 부르면 `record`가 이미 있어 Anchor init에서 실패할 것이다(일반 동작, 장면으로 확인하지 않음).
- [사실] 2-of-2에서 가드의 거부 한 표로 안건은 Rejected가 된다(장면 2, 3, 4, 5, 14, 15).

#### 5.2.3 `execute(tx_index: u64, proof_args: Option<ProofArgs>)`

인자 `ProofArgs`: `request_id: [u8; 16]`, `expiry: i64`.

계정 (`Execute`):

| # | 이름 | 속성 | 설명 |
|---|---|---|---|
| 1 | `config` | W, PDA(`["guard", multisig]`) | |
| 2 | `multisig` | W | config 안건 실행에 쓰기 필요 |
| 3 | `proposal` | W | |
| 4 | `transaction` | owner = Squads | review 기록과 해시 비교 |
| 5 | `record` | PDA(`["review", config, tx_index]`), `has_one = config` | review가 없으면 Anchor 3012 |
| 6 | `guard_signer` | PDA(`["signer", multisig]`) | |
| 7 | `squads_program` | addr = `SQUADS_ID` | |
| 8 | `instructions` | addr = `Sysvar1nstructions…` | 가짜 sysvar 함정 방지(Wormhole 2022 사례) |
| 나머지 | (a) ALT 표 계정 N개(lookup 순서), (b) Squads 실행에 넘길 계정들, (c) 선택: 맨 뒤에 `RotationApproval` | | |

**검사 순서 전체** (코드 순서 그대로):

| 단계 | 무엇 | 실패하면 |
|---|---|---|
| 1 | `now` 읽기, `read_multisig`, `read_proposal` | 6003, 6004 (거래 실패) |
| 2 | 안건 번호와 멀티시그 일치 | 6005 (거래 실패) |
| 3 | 상태가 Approved | 6007 (거래 실패) |
| 4 | `evaluate`를 다시 실행(지금 정책, 나머지 계정 앞 N개로 ALT 다시 풂) | 6004, 6005, 6016 (거래 실패) |
| 5 | review 기록과 `kind`, `msg_hash`, `alt_hash`가 모두 같은가 | 막힘, 사유 19 `ContentChanged` |
| 6 | vault 안건이고 `tx_index <= stale_transaction_index`인가 | 막힘, 사유 28 `StaleProposal` |
| 7 | 지금 판정이 승인형(Allow, Hold)인가 | 막힘, 지금 판정의 사유 |
| 8 | `now < max(record.hold_until, 지금 판정이 Hold면 reviewed_at + 그 Hold의 대기 시간)`인가 | 막힘, 사유 13 `HoldNotElapsed` |
| 9 | review 사유나 지금 사유가 29면: 나머지 계정 맨 뒤가 `["rotation", config, tx_index]` PDA이고 소유자가 가드인가. 맞으면 역직렬화하고 전달 목록에서 뺀다. `msg_hash` 같음, `now < expires_at` | 막힘, 사유 29 |
| 10 | (vault만) 증명 상태 계산: `proof_args` 없으면 "없음". 있으면 `now <= expiry`이고 `expiry - now <= 600`이고 `find_proof` 참이면 "유효", 아니면 "무효" | (다음 단계에서 판단) |
| 11 | (vault만) M-LOOKALIKE: 아는 주소가 아닌 목적지가 닮은 주소인가 | Enforce면 막힘, 사유 26 |
| 12 | (vault만) M-TOKEN: 토큰을 받은 적 없는 토큰 계정으로 가는 토큰 출금이 있고 증명이 "유효"가 아닌가 | Enforce면 막힘, 사유 25 |
| 13 | (vault만) M-PROOF: 출금 합계 > `proof_threshold` 또는 크기 모르는 프로토콜 출금이 있는데 증명이 없음/무효 | Enforce면 막힘, 사유 9(없음) 또는 10(무효) |
| 14 | (vault만) 상한 시간창: `now - window_start >= cap_window_secs`면 새 창(0부터) | |
| 15 | (vault만) 새 주소 금액: `new_dest_cap_lamports > 0`이고 증명이 요구됐고 유효하면 0, 아니면 아는 SOL 주소가 아닌 목적지 금액 합. 12-13부터 상한이 0이면(출금 주소록을 켠 금고) 증명이 있어도 0으로 하지 않는다(0.8.1) | |
| 16 | (vault만) `spent + 출금 합계 > cap_lamports`면 사유 11, 아니면 `spent_new_dest + 새 주소 금액 > new_dest_cap_lamports`면 사유 12. 상한 0이면 아는 주소도 등록 주소도 아닌 곳으로 가는 SOL이 1 lamport라도 사유 12 | Enforce면 막힘 |
| 17 | 막혔으면: 해시 체인 stage 1(Reject, 사유), `GuardVerdict`, 로그 `kova: execute blocked, reason N`, **Ok로 끝냄**(실행 안 함) | |
| 18 | 통과면: 상한 상태와 지급 주소 목록을 먼저 저장(4.3.2의 `seen`, `gone` 갱신), 해시 체인 stage 1(Allow) | |
| 19 | Squads 실행 CPI. vault면 `vault_transaction_execute`(multisig, proposal W, transaction, guard_signer S), config면 `config_transaction_execute`(multisig W, guard_signer S, proposal W, transaction, Squads ID × 2). 나머지 계정을 덧붙이되 **서명 표시는 모두 끈다** | Squads 오류면 거래 전체 실패 |
| 20 | `GuardVerdict`(stage 1, verdict 0, reason 0) | |

- Observe 모드에서는 11~16의 위반이 막지 않고 `observed`에 쌓여 이벤트로 남는다. Off면 보지 않는다.
- config 안건은 `decision`이 없어 10~16을 건너뛴다(증명과 상한은 vault 안건만).
- 막혀도 안건은 Approved로 남는다. 막힌 사유가 나중에 풀리면(예: 상한 창이 다시 열림) 누구나 다시 `execute`할 수 있다. 거두려면 두 단계 취소(5.2.7, 5.2.8)나 설정 안건으로 stale 만들기가 필요하다.
- **막혔을 때 Ok로 끝내는 이유** [사실]: 오류로 끝나면 거래 전체가 되돌려져 기록도 사라진다. Ok로 끝내야 "막았다"는 기록이 체인과 이벤트에 남는다(`docs/explainer.md` 4.2의 4).
- 지급 주소 목록 갱신 규칙 [사실] (`lib.rs` 352~375행):
  - 출금 목적지마다(SOL은 `SEEN_SOL`, 토큰은 `SEEN_TOKEN`): 이미 칸에 있으면 종류 비트를 더하고, SOL이 처음이면 `seen_sol_at = now`.
  - 칸에 없으면 `seen_next` 칸을 덮는다. 덮기 전 그 칸이 비어 있지 않으면 그 주소의 지문 8바이트 + 키 바이트 16..20을 `gone[gone_next]`에 남긴다(48칸 순환).
  - 금액 0인 목적지(크기 모르는 프로토콜 출금)도 목록에 들어간다.
  - 12-13부터 이 칸 덮기는 `book_take_slot` 함수로 빠져, 출금 주소 등록 적용(`apply_change` 종류 3)도 같은 방식으로 칸을 쓴다(0.8.2). 레이아웃 3에서 이 목록은 설정 계정이 아니라 장부 계정에 있다(0.6.1).
- 서명 표시를 끄는 이유 [사실]: Squads는 바깥 거래가 넘긴 서명자를 받아들인다. 표시를 그대로 넘기면 실행 거래를 보내는 지갑(V2-05)이나 가드 PDA(V2-04(b))의 서명이 메시지에 빌려진다(12-03 수정).

#### 5.2.4 `set_policy(new_policy: PolicyData)`

계정 (`PolicyAuth`): `policy_authority` (S), `config` (W, `has_one = policy_authority`). 다른 키면 Anchor 2001(장면 19에서 확인).

1. `new_policy.auth_response` ≤ 2: 아니면 6019.
2. `policy_within(new, FLOORS)`: 아니면 6001.
3. 지금 정책 기준으로 `is_tightening_to(new)`이면: 즉시 적용, `pending = None`, `PolicyTightened { config, policy }`.
4. 아니면: `pending = { policy, eta = now + 지금 delay_secs }`, `PolicyLoosenPending { config, eta }`.

- [사실] 새 완화는 기존 대기를 덮어써 대기가 다시 시작된다(장면 T1, `docs/explainer.md` 8.5 표).
- [사실] 즉시 강화는 대기 중 완화를 지운다.
- [주의] `PolicyAuth`의 `config`에는 시드 제약이 없다. `has_one`만 본다. [추정] 정책 권한자가 여러 가드의 권한자이면 어느 설정 계정이든 그 서명으로 바꿀 수 있다는 뜻이고, 이는 의도된 동작으로 보인다.

#### 5.2.5 `apply_policy()`

계정 (`ApplyPolicy`): `config` (W)만. **서명자 없음, 누구나.**

1. `pending.take()`: 없으면 6008.
2. `now >= eta`: 아니면 6009(거래가 되돌려지므로 대기 정책은 그대로).
3. `policy = pending.policy`.

- 이벤트 없음.

#### 5.2.6 `cancel_policy()`

계정 (`PolicyAuth`). `pending = None`. 이벤트 없음. 대기 정책이 없어도 오류 없이 끝난다.

#### 5.2.7 `request_cancel(tx_index: u64)` (두 단계 취소의 1단계)

계정 (`RequestCancel`): `customer` (S), `config` (W, PDA), `multisig`, `proposal`, `record` (W, PDA `["review", config, tx_index]`, `has_one = config`).

1. `config.multisig == multisig`: 아니면 6005.
2. `read_proposal`, 번호와 멀티시그 일치(6005), 상태 Approved(6007).
3. `check_customer`: 가드 서명자 PDA를 `signer_bump`로 다시 계산, `customer`가 그 PDA가 아니고 Vote 멤버인가(6014).
4. `record.cancel_requested = true`.
5. 해시 체인 stage 4, `CancelRequested { multisig, tx_index, by, record_seq, record_hash }`.

- Squads를 부르지 않는다. 그래서 안쪽 Squads 멀티시그 vault인 고객이 자기 안건에서 부를 수 있다(Squads → 가드. Squads → 가드 → Squads는 재진입이라 솔라나가 막는다).

#### 5.2.8 `cancel_proposal(tx_index: u64)` (2단계)

계정 (`CancelProposal`): `config` (W, PDA), `record` (PDA, `has_one = config`), `multisig`, `proposal` (W), `guard_signer` (W, PDA), `squads_program` (addr).

1. `config.multisig == multisig`(6005), 안건 번호와 멀티시그(6005).
2. `record.cancel_requested`: 아니면 6017.
3. 가드 서명자로 Squads `proposal_cancel` CPI(memo None). Approved인지는 Squads가 확인한다.
4. 해시 체인 stage 3, `GuardCancelVoted { multisig, tx_index, record_seq, record_hash }`.

- 호출자 제한 없음. 고객도 자기 Squads `proposal_cancel` 표를 따로 던져야 취소 정족수(2-of-2면 2)에 닿는다.
- 단일 키 고객은 `proposal_cancel`(자기 표), `request_cancel`, `cancel_proposal`을 한 거래에 넣을 수 있다(장면 M2). 안쪽 멀티시그 고객은 자기 표와 `request_cancel`을 안쪽 안건 하나에 넣고, 2단계는 누구나 부른다(장면 B-M2).

#### 5.2.9 `request_exit()`

계정 (`ExitAuth`): `customer` (S), `config` (W, PDA), `multisig`.

1. `check_customer`(6005, 6003, 6004, 6014).
2. `exit_ready_at == 0`: 아니면 6010.
3. (개발 빌드면 `DEV_MARKER` 로그)
4. `exit_ready_at = now + max(policy.exit_delay_secs, FLOORS.exit_delay_secs)`.
5. `ExitRequested { config, ready_at }`.

- [사실] 탈출 가능 시각은 요청 때 고정된다. 요청 뒤 탈출 대기를 바꿔도 그 요청에는 영향이 없다(장면 T1: 10배 변경 뒤에도 `exit_ready_at` 그대로).

#### 5.2.10 `cancel_exit()`

계정 (`ExitAuth`). `check_customer` 뒤 `exit_ready_at = 0`, `ExitCancelled { config }`. 요청이 없어도 오류 없이 끝난다.

#### 5.2.11 `exit(tx_index: u64)`

계정 (`ExitGuard`): `config` (W, PDA), `multisig` (W), `proposal` (W), `transaction` (owner = Squads), `guard_signer` (W, PDA), `squads_program` (addr). 나머지 계정은 서명 표시 없이 Squads로 넘긴다.

1. `exit_ready_at != 0`이고 `now >= exit_ready_at`: 아니면 6011.
2. `config.multisig == multisig`(6005), `read_multisig`, `read_proposal`, 번호와 멀티시그(6005).
3. 거래 계정 판별자가 ConfigTransaction: 아니면 6012.
4. 파싱(6004), `ct.multisig`와 `ct.index`(6005).
5. `check_exit`(6.9): 실패하면 로그 `kova: exit refused <오류>` 뒤 6012.
6. 안건이 Active이고 가드가 아직 승인하지 않았으면 `proposal_approve` CPI.
7. 안건을 다시 읽어 Approved인지: 아니면 6007(고객 쪽 승인이 아직 없으면 여기서 멈춘다).
8. `config_transaction_execute` CPI.
9. `exit_ready_at = 0`, 해시 체인 stage 2, `GuardExited { multisig, tx_index, record_seq, record_hash }`, 로그 `kova: guard exited`.

- 모듈, 분류기, 상한, 증명 코드를 거치지 않는다(12-01 결정: 불변 배포 + 누구나 마무리하는 탈출).
- [사실] review는 가드를 빼는 설정 안건에 표를 던지지 않으므로(6013), 대기 중에 제3자가 review로 탈출 안건을 죽일 수 없다(장면 25).

#### 5.2.12 `register_rotation(tx_index, program, current_authority, successor, expires_at)`

인자: `tx_index: u64`, `program: Pubkey`, `current_authority: Pubkey`, `successor: Pubkey`, `expires_at: i64`.

계정 (`RegisterRotation`):

| # | 이름 | 속성 |
|---|---|---|
| 1 | `policy_authority` | S, W (rent 지불) |
| 2 | `config` | `has_one = policy_authority` |
| 3 | `transaction` | owner = Squads, PDA(`["multisig", config.multisig, "transaction", tx_index LE]`, `seeds::program = SQUADS_ID`) |
| 4 | `approval` | init, PDA(`["rotation", config, tx_index LE]`), 크기 8 + 40 |
| 5 | `system_program` | Program |

1. 지금 정책이 `m_auth == Enforce`이고 `auth_response == RegisteredRotation(2)`: 아니면 6018.
2. VaultTransaction 파싱(6004), `vt.index == tx_index`이고 `vt.multisig == config.multisig`(6005).
3. `vault = find_program_address(["multisig", multisig, "vault", vt.vault_index], Squads)`, `program_data = find_program_address([program], BPF 로더 v3)`.
4. `expires_at > now`, `current_authority == vault`, `rotation::matches_order(...)`가 모두 참: 아니면 6018.
5. `approval.msg_hash = SHA-256(메시지 바이트)`, `approval.expires_at = expires_at`.
6. `RotationRegistered { config, tx_index, registrar, msg_hash, expires_at }`.

`matches_order` (`crates/kova_rules/src/rotation.rs`): 아래를 모두 만족해야 참.

| 조건 |
|---|
| 메시지의 명령이 정확히 1개 |
| ALT를 쓰지 않음 |
| `current != successor` |
| 명령 데이터가 정확히 `4u32 LE`(SetAuthority) 또는 `7u32 LE`(SetAuthorityChecked), 4바이트 |
| 명령 계정이 정확히 3개 `[program_data, from, to]` |
| 프로그램 = BPF 로더 v3, `program_data` = 계산값, `from` = 현재 권한자(금고), `to` = 후임자 |

- [사실] 만료에 상한이 없고, 대기 끝보다 이른 만료도 받는다(12-04 결정 3: 그대로 둠). 이르게 만료된 등록은 실행을 막기만 하고(사유 29), 닫고 다시 등록하면 풀린다(장면 28).
- [사실] 같은 번호에 닫지 않고 다시 등록하면 init에서 실패한다(장면 28).
- [사실] 등록은 해시 체인에 넣지 않았다(12-04 결정 1: 이벤트만, 계정 목록 그대로).
- [추정, 코드 읽기만 하고 장면 없음] SetAuthorityChecked(태그 7)는 새 권한자도 서명해야 한다. 새 권한자가 메시지 서명자이면 가드의 메시지 서명자 검사(사유 27)가 금고와 임시 서명자 밖의 서명자로 보고 거부할 것이다. 장면 26~30은 SetAuthority(태그 4)로 돌았다.

#### 5.2.13 `close_rotation(tx_index: u64)`

계정 (`CloseRotation`): `policy_authority` (S, W), `config` (`has_one`), `approval` (W, `close = policy_authority`, PDA). `RotationClosed { config, tx_index, registrar, msg_hash, expires_at }`.

- 쓰기 전 취소, 또는 실행 뒤 rent 회수에 쓴다. 다른 키로 부르면 Anchor 2001(12-04 VM 장면 S4, `docs/research/11-defect-fixes-2026-12-03.md` 13.3).

### 5.3 `evaluate`와 보조 함수

| 함수 | 하는 일 |
|---|---|
| `read_multisig` / `read_proposal` | 소유자 Squads 확인(6003) 뒤 파싱(6004) |
| `check_customer` | 가드 서명자 PDA를 `create_program_address`로 다시 계산, 서명자가 그 PDA가 아니고 Vote 멤버인가(6014) |
| `known` | 분류기에 넘길 아는 프로그램 목록(System, Stake, Token, Token-2022, ATA, 로더 v3, Compute Budget, Squads, 가드 자신, 등록 프로토콜) |
| `evaluate` | 거래 계정 종류별로 해시, 분류, 판정(5.2.2의 5) |
| `resolve_alts` | 나머지 계정 앞 N개가 lookup 순서의 표 계정과 같은 키인지(아니면 6016). 소유자가 ALT 프로그램이 아니면 데이터를 빈 것으로 봄. 표를 풀 수 없거나(태그가 1이 아님, 길이 이상) 번호가 표 밖이면 `Ok(None)` → 검증 불가(사유 6), `alt_hash = 0xff × 32` |
| `squads_signers` | 허용 서명자 = 그 거래의 금고 PDA(`vault_index`, `vault_bump`) + 임시 서명자 PDA(`ephemeral_signer_bumps`). 유효한 PDA가 안 나오는 시드는 빠지므로, 그것을 서명자로 둔 메시지는 거부된다 |
| `find_proof` | instructions sysvar에서 0번부터 차례로 명령을 읽어(최대 65개, 인덱스 0~64) Ed25519 프로그램이고 `ed25519_ix_matches`가 참인 것이 있으면 참 |
| `chain` | 해시 체인(4.4) |

ALT 키 순서 [사실] (`classify.rs` `resolve_lookups`, `classify_resolved_for`): 명령의 계정 번호는 "메시지 고정 키 → 모든 lookup의 쓰기 키(lookup 순서) → 모든 lookup의 읽기 키" 순서로 센다(Squads `get_account_by_index`, 솔라나 v0와 같음). ALT 계정 레이아웃은 56바이트 메타(u32 상태 태그, 1 = LookupTable) 뒤 32바이트 주소들.

### 5.4 이벤트 전체

| 이벤트 | 필드 | 언제 |
|---|---|---|
| `GuardVerdict` | `multisig` Pubkey, `tx_index` u64, `stage` u8(0 review, 1 execute), `verdict` u8(0~3), `reason` u8, `observed` Vec<u8>(Observe 모드 위반 사유들), `record_seq` u64, `record_hash` [u8; 32] | `review` 끝, `execute`의 막힘과 실행 |
| `PolicyLoosenPending` | `config` Pubkey, `eta` i64 | `set_policy`가 완화(대기)일 때 |
| `PolicyTightened` | `config` Pubkey, `policy` PolicyData | `set_policy`가 즉시 강화일 때 |
| `ExitRequested` | `config` Pubkey, `ready_at` i64 | `request_exit` |
| `ExitCancelled` | `config` Pubkey | `cancel_exit` |
| `CancelRequested` | `multisig` Pubkey, `tx_index` u64, `by` Pubkey(요청한 고객 멤버), `record_seq` u64, `record_hash` [u8; 32] | `request_cancel` |
| `GuardCancelVoted` | `multisig`, `tx_index`, `record_seq`, `record_hash` | `cancel_proposal` |
| `GuardExited` | `multisig`, `tx_index`, `record_seq`, `record_hash` | `exit` |
| `RotationRegistered` | `config`, `tx_index`, `registrar` Pubkey, `msg_hash` [u8; 32], `expires_at` i64 | `register_rotation` |
| `RotationClosed` | `config`, `tx_index`, `registrar`, `msg_hash`, `expires_at` | `close_rotation` |

- 이벤트가 없는 명령: `initialize`, `apply_policy`, `cancel_policy`.
- [사실] execute에서 막힌 사유는 계정에 남지 않고 `GuardVerdict` 이벤트에만 남는다. 그래서 `kova watch`는 막힌 사유를 보여 주지 못하고 그렇게 출력한다.
- 로그 문자열: `kova: execute blocked, reason N`, `kova: guard exited`, `kova: exit refused <오류>`, `install refused: <오류>`, 개발 빌드의 `KOVA-DEV-BUILD: …`.

### 5.5 오류 코드 전체 (`GuardError`, Anchor 사용자 오류 6000부터)

| 코드 | 이름 | 메시지(코드 원문) | 나오는 곳 |
|---|---|---|---|
| 6000 | `InstallInvariant` | outer multisig does not satisfy structure B invariants | `initialize` |
| 6001 | `BelowFloor` | policy outside its bounds: below a hard floor, or policy delay above exit delay | `initialize`, `set_policy` |
| 6002 | `TooManyProtocols` | too many protocol entries | `initialize` |
| 6003 | `NotSquads` | account not owned by Squads v4 | 멀티시그, 안건 읽기 |
| 6004 | `Unparseable` | cannot parse Squads account | 멀티시그, 안건, 거래 파싱 |
| 6005 | `Mismatch` | multisig / index mismatch | 거의 모든 명령 |
| 6006 | `NotActive` | proposal not Active | `review` |
| 6007 | `NotApproved` | proposal not Approved | `execute`, `request_cancel`, `exit` |
| 6008 | `NoPending` | no pending policy | `apply_policy` |
| 6009 | `HoldNotElapsed` | delay not elapsed | `apply_policy` |
| 6010 | `ExitAlreadyRequested` | exit already requested | `request_exit` |
| 6011 | `ExitNotReady` | exit not requested or exit delay not elapsed | `exit` |
| 6012 | `ExitInvalid` | not a valid exit config transaction | `exit` |
| 6013 | `UseExitPath` | config transaction removes the guard: only the exit path may vote on it | `review` |
| 6014 | `NotCustomer` | signer is not a customer member (Vote, not the guard) of the outer multisig | `initialize`, `request_cancel`, `request_exit`, `cancel_exit` |
| 6015 | `NotFresh` | install needs a multisig that never had a proposal (transaction_index 0) | `initialize` |
| 6016 | `LookupTablesMissing` | pass the message's address lookup table accounts first, in lookup order | `review`, `execute` |
| 6017 | `CancelNotRequested` | no customer member asked to cancel this proposal (request_cancel) | `cancel_proposal` |
| 6018 | `RotationOrderMismatch` | proposal does not match the approved program authority rotation or expiry | `register_rotation` |
| 6019 | `PolicyValueInvalid` | policy value out of range (auth_response must be 0, 1 or 2) | `initialize`, `set_policy` |

장면에서 본 다른 오류 코드 [사실]:

| 코드 | 출처 | 장면 |
|---|---|---|
| 2001 | Anchor `has_one` 위반 | 장면 19(다른 키의 `set_policy`), 12-04 VM S4(다른 키의 `close_rotation`) |
| 3012 | Anchor 계정 미초기화 | 장면 17(review 없이 execute) |
| 6004 | Squads `Unauthorized` | 장면 7(고객이 Squads 실행을 직접 호출) |
| 6020 | Squads `NotSupportedForControlled` | Drift 사건 뒤 설정 안건 생성 실패(사건 근거) |
| 6023 | Squads 오류(이름은 기록에 없음) | 장면 B-H1-sl(Observe에서 승인된 spending limit 추가 안건의 가드 execute가 Squads에서 실패) |

- [주의] Squads 6004(`Unauthorized`)와 가드 6004(`Unparseable`)는 번호가 같지만 다른 프로그램의 오류다. 로그의 프로그램 주소로 가린다.
- 위 표는 빌드 D의 6000~6019다. 레이아웃 3이 더한 6020~6026은 0.6.3, 12-13 출금 주소록이 더한 것은 아래와 같다(0.8.3). 모두 끝에 붙였고 기존 번호는 바뀌지 않았다.

| 코드 | 이름 | 메시지(코드 원문) | 나오는 곳 |
|---|---|---|---|
| 6027 | `PendingSlotBusy` | a protocol registration or a destination registration is already waiting: cancel it first | `propose_change`(종류 2와 3) |
| 6028 | `BookMismatch` | apply_change(destination) needs the book account ["book", multisig] of this guard | `apply_change`(종류 3) |

### 5.6 판정 (Verdict)

| 코드 | 이름 | 뜻 | review의 표 | execute |
|---|---|---|---|---|
| 0 | Allow | 통과 | 승인 | 그 밖의 검사를 통과하면 실행 |
| 1 | Hold | 승인하되, review 뒤 정한 시간이 지나야 실행 | 승인 | 대기 전이면 사유 13 |
| 2 | Reject | 규칙 위반 | 거부 | 사유로 막힘 |
| 3 | Unverifiable | 해석 불가. fail-closed. 위반과 따로 기록 | 거부 | 사유로 막힘(기록은 Reject로) |

- 한 안건에 명령이 여럿이면 가장 엄한 것이 이긴다: Unverifiable > Reject > Hold > Allow (`decide_vault`의 `raise`). 같은 등급끼리는 먼저 나온 것이 남는다.

### 5.7 사유 코드 전체 (`decide::Reason`)

| 코드 | 이름 | 언제 나오나 | 판정 | 모듈 |
|---|---|---|---|---|
| 0 | `None` | 허용, 또는 관리 명령의 체인 기록 | Allow | |
| 1 | `AuthChange` | stake Authorize/SetLockup, 로더 Upgrade/SetAuthority/Close, 등록 프로토콜 admin/파라미터 변경. 또 설정 안건의 멤버 변경, 정족수 낮추기, time_lock 낮추기, rent 수령자 지정(Hold) | Reject 또는 Hold | M-AUTH, M-CONFIG |
| 2 | `OwnerChange` | System Assign, AssignWithSeed | Reject | M-OWNER |
| 3 | `UnknownProgram` | 아는 프로그램도 등록 프로토콜도 아님 | Unverifiable | 구조(모듈 무관) |
| 4 | `UnknownInstruction` | 아는 프로그램의 분류표 밖 명령, 등록 프로토콜의 미등록 판별자, batch 등 해석 안 하는 거래 계정 | Unverifiable | 구조 |
| 5 | `Malformed` | 프로그램 인덱스나 계정 인덱스가 범위 밖, 데이터가 짧음 | Unverifiable | 구조 |
| 6 | `AddressLookupTable` | ALT 표를 풀 수 없음(표가 아님, 번호가 표 밖) | Unverifiable | 구조 |
| 7 | `CallsGuard` | vault 메시지가 KOVA 가드를 부름 | Unverifiable | 구조 |
| 8 | `CallsSquads` | vault 메시지가 Squads를 부름 | Unverifiable | 구조 |
| 9 | `ProofMissing` | 증명이 필요한데 `proof_args` 없음 | execute 막힘 | M-PROOF |
| 10 | `ProofInvalid` | 증명이 필요한데 무효(만료, 수명 600초 초과, 서명 명령 없음, 다른 안건, 다른 키) | execute 막힘 | M-PROOF |
| 11 | `CapExceeded` | 시간창 총 출금이 `cap_lamports` 초과 | execute 막힘 | M-CAP |
| 12 | `NewDestCapExceeded` | 시간창 새 주소 출금이 `new_dest_cap_lamports` 초과. 12-13부터 상한 0인 금고(출금 주소록을 켠 금고)에서는 아는 주소도 등록 주소도 아닌 곳으로 가는 SOL 지급이 금액과 증명에 상관없이 이 사유다(0.8.1) | execute 막힘 | M-CAP |
| 13 | `HoldNotElapsed` | Hold 대기 전 실행 시도 | execute 막힘 | |
| 14 | `ConfigRemovesGuardRequirement` | 설정 안건이 구조 B 조건을 깸(가드 없이 정족수 가능 등). 또 가드 제거 Hold의 사유 | Reject(모드 무관) 또는 Hold | M-CONFIG |
| 15 | `ConfigAddsExecutor` | 가드 아닌 멤버에게 Execute 부여 | Reject(모드 무관) | M-CONFIG |
| 16 | `ConfigSpendingLimit` | spending limit 추가 | Reject | M-CONFIG |
| 17 | `ConfigTimeLockTooLow` | time_lock을 `min_time_lock` 미만으로 | Reject | M-CONFIG |
| 18 | `ConfigUnparseable` | ConfigTransaction을 파싱할 수 없음(알 수 없는 동작 태그 등) | Unverifiable | 구조 |
| 19 | `ContentChanged` | execute 때 `kind`, `msg_hash`, `alt_hash` 중 하나가 review와 다름 | execute 막힘 | 구조 |
| 20 | `NotReviewed` | 정의만 있음. 지금 코드에서 나오지 않음(review가 없으면 Anchor 3012) | | |
| 21 | `NotApproved` | 정의만 있음. 지금 코드에서 나오지 않음(가드 오류 6007이 대신) | | |
| 22 | `TokenDelegate` | SPL Approve, ApproveChecked | Reject | M-TOKEN |
| 23 | `TokenAuthority` | SPL SetAuthority, 금고 아닌 곳으로 rent를 보내는 CloseAccount | Reject | M-TOKEN |
| 24 | `TokenMint` | SPL MintTo, MintToChecked. `auth_response` 0이면 Reject, 1이나 2면 Hold | Reject 또는 Hold | M-TOKEN |
| 25 | `TokenNewDestNoProof` | 토큰을 받은 적 없는 토큰 계정으로 송금하는데 유효한 증명 없음 | execute 막힘 | M-TOKEN |
| 26 | `Lookalike` | 아는 주소가 아닌 목적지가 아는 주소와 앞뒤 4글자 지문이 같음 | execute 막힘 | M-LOOKALIKE |
| 27 | `ForeignSigner` | 메시지 서명자 중 그 거래의 금고 PDA와 Squads 임시 서명자 PDA가 아닌 것이 있음(내용 판정이 승인형일 때 덮어씀) | Reject | 구조(모듈 무관, 12-03) |
| 28 | `StaleProposal` | vault 안건이 `stale_transaction_index` 이하 | execute 막힘 | 구조(12-03) |
| 29 | `RotationApprovalRequired` | `auth_response` 2에서 명령 하나뿐인 로더 SetAuthority 안건(review는 Hold), 또 execute에서 유효한 등록이 없을 때 | Hold 또는 execute 막힘 | M-AUTH(12-04) |

- [사실] 사유 20, 21은 `decide.rs`에 정의돼 있고 `guard_state::reason_name`에 이름이 있지만, 지금 가드 코드가 만들지 않는다(`grep` 결과 사용처 없음).
- [12-07 수정됨] `docs/explainer.md` 3.2 표와 3.3 표는 가드, Squads 호출을 "구조상 거부", "구조상 금지"로만 적었다. 12-07에 판정 코드가 Reject(2)가 아니라 Unverifiable(3)이고 표는 반대 표로 던진다는 것을 더했다(`decide.rs` 306~307행).

---

## 6. 규칙 엔진과 모듈 (`crates/kova_rules`)

### 6.1 크레이트 구성

`kova_rules`는 외부 의존성이 없다(`Cargo.toml`의 `[dependencies]`가 비어 있음). 그래서 같은 코드가 호스트 테스트, SBF 가드, 네이티브 CLI, WASM에 그대로 들어간다. 키 타입은 `type Key = [u8; 32]`.

| 파일 | 하는 일 | 가드에 들어가나 |
|---|---|---|
| `borsh.rs` | 엄격한 Borsh 읽기(LE, u32 벡터 길이, 벡터 길이 상한 4,096), 쓰기 도우미 | 예 |
| `squads.rs` | Squads v4 계정 파싱, 판별자, 권한 비트, 시드 | 예 |
| `classify.rs` | vault 메시지의 명령마다 행동(Action)으로 분류, ALT 해석, 메시지 서명자 검사, base58과 지문 | 예 |
| `decide.rs` | 모드, 정책, 바닥, 판정, 사유, vault 내용 판정, execute 상태 규칙 | 예 |
| `config.rs` | 구조 B 조건, 설정 안건 판정, 탈출 모양 검사 | 예 |
| `proof.rs` | 증명 메시지, Ed25519 프리컴파일 데이터 검사 | 예 |
| `rotation.rs` | 권한 교체 등록 모양 검사, 실행 때 영수증 검사 | 예 |
| `guard_state.rs` | 가드 계정 읽기 전용 해석(감시 도구용) | 예(컴파일은 되지만 가드는 쓰지 않음) |
| `install.rs` | 설치 판정 | **아니오** (`#[cfg(not(target_os = "solana"))]`) |
| `scorer.rs` | 진단 규칙 13개, 점수 | 예(컴파일됨, 가드는 쓰지 않음) |
| `tests.rs` | 호스트 테스트 43개 (`scorer.rs` 안에 2개 더) | 테스트 빌드만 |

### 6.2 명령 분류 (`classify.rs`)

vault 메시지의 명령 하나하나를 행동으로 바꾼다. System, Stake, 로더는 u32 LE 태그(bincode), SPL Token은 u8 태그, ATA는 첫 바이트, 등록 프로토콜은 8바이트 판별자로 본다.

| 프로그램 | 태그 / 명령 | 행동 | 비고 |
|---|---|---|---|
| System | 2 Transfer | `Outflow`(받는 주소 = 계정 1, 금액 = 데이터 4..12) | |
| System | 11 TransferWithSeed | `Outflow`(받는 주소 = 계정 2) | 파생 계정에서 나가는 돈도 출금 |
| System | 1 Assign, 10 AssignWithSeed | `OwnerChange`(계정 0) | owner 변경 피싱 |
| System | 그 밖(0 CreateAccount 등) | `Unknown` UnknownInstruction | [사실] 장면 V2-10: 금고가 돈을 대는 CreateAccount는 검증 불가로 거부 |
| Stake | 1 Authorize, 8 AuthorizeWithSeed, 10 AuthorizeChecked, 11 AuthorizeCheckedWithSeed | `Auth` StakeAuthorize | Kiln, Step |
| Stake | 6 SetLockup, 12 SetLockupChecked | `Auth` StakeLockup | custodian이 lockup을 우회할 수 있음 |
| Stake | 4 Withdraw | `Outflow`(받는 주소 = 계정 1) | |
| Stake | 2 DelegateStake, 3 Split, 5 Deactivate, 7 Merge | `Benign` | 권한 그대로 |
| Stake | 그 밖 | `Unknown` UnknownInstruction | |
| BPF 로더 v3 | 3 Upgrade | `Auth` ProgramUpgrade | |
| BPF 로더 v3 | 4 SetAuthority, 7 SetAuthorityChecked | `Auth` ProgramSetAuthority | |
| BPF 로더 v3 | 5 Close | `Auth` ProgramClose | 응답과 무관하게 늘 Reject |
| BPF 로더 v3 | 6 ExtendProgram | `Benign` | [사실] V1 M6(ExtendProgram) 장면은 없다 |
| BPF 로더 v3 | 그 밖 | `Unknown` UnknownInstruction | |
| SPL Token, Token-2022 | 3 Transfer | `TokenOutflow`(받는 토큰 계정 = 계정 1, 수량 = 데이터 1..9) | |
| SPL Token, Token-2022 | 12 TransferChecked | `TokenOutflow`(계정 2, mint = 계정 1) | |
| SPL Token, Token-2022 | 4 Approve, 13 ApproveChecked | `TokenAuth` Delegate | BadgerDAO형 |
| SPL Token, Token-2022 | 6 SetAuthority | `TokenAuth` SetAuthority | |
| SPL Token, Token-2022 | 7 MintTo, 14 MintToChecked | `TokenAuth` Mint | |
| SPL Token, Token-2022 | 9 CloseAccount | 받는 쪽(계정 1)이 **그 거래의 금고 PDA**면 `Benign`, 아니면 `TokenAuth` CloseToOther | 12-03 수정(B-L2): 전에는 메시지 0번 키를 금고로 봤다 |
| SPL Token, Token-2022 | 0~2, 5, 8, 10, 11, 15~24 | `Benign` | 초기화, Revoke, Burn, Freeze, Thaw, SyncNative 등 |
| SPL Token, Token-2022 | 25 이상(Token-2022 확장) 등 그 밖 | `Unknown` UnknownInstruction | [사실] 장면 V2-15(확장 권한)는 거부 |
| ATA | 데이터 없음, 0 Create, 1 CreateIdempotent, 2 RecoverNested | `Benign` | 한계 L1(남의 ATA rent) |
| ATA | 그 밖 | `Unknown` UnknownInstruction | |
| Compute Budget | 전부 | `Benign` | |
| KOVA 가드 자신 | 전부 | `CallsGuard` | 재진입 방지 |
| Squads | 전부 | `CallsSquads` | MVP에서 해석하지 않음 |
| 등록 프로토콜 | 등록한 판별자, class 0 | `Auth` ProtocolAdmin | 예: Drift UpdateAdmin |
| 등록 프로토콜 | class 1 | `Auth` ProtocolParam | |
| 등록 프로토콜 | class 2 | `Benign` | |
| 등록 프로토콜 | class 3, `amount_off` 있음 | `Outflow` ProtocolWithdraw(받는 쪽 = `dest_idx` 계정, 금액 = `amount_off`의 u64) | M-PROOF, M-CAP을 그대로 탐 |
| 등록 프로토콜 | class 3, `amount_off` = 255 | `ProtocolWithdrawUnknown` | 크기를 모름: 늘 증명 필요 |
| 등록 프로토콜 | 등록 안 한 판별자 | `Unknown` UnknownInstruction | |
| 그 밖 프로그램 | | `Unknown` UnknownProgram | 검증 불가 |
| (프로그램 인덱스가 범위 밖) | | `Unknown` Malformed | |

- 행동에서 판정으로: `Unknown`, `CallsGuard`, `CallsSquads`는 모듈과 무관하게 Unverifiable로 올린다(`decide.rs` 305~315행 "not module-gated: structural fail-closed").
- 메시지가 ALT를 쓰고 가드가 표를 받지 않은 경우의 함수(`classify_message`)는 `None`을 돌려주고 판정은 Unverifiable(사유 6)이다. 가드는 12-03부터 표를 받아 `classify_resolved_for`로 분류한다.
- 메시지 서명자 검사 `foreign_signer`: 메시지 계정 키 앞 `num_signers`개 중 허용 목록(금고 PDA, 임시 서명자 PDA)에 없는 첫 키. 있으면 승인형 판정을 Reject 27로 바꾼다. 임시 서명자는 Squads가 거래마다 직접 서명하는 PDA라 허용한다(대조 장면 R1).

### 6.3 모드: Off / Observe / Enforce

| 값 | 모드 | 뜻 |
|---|---|---|
| 0 | Off | 보지 않는다 |
| 1 | Observe | 위반을 `observed`에 기록하고 통과시킨다(오탐을 먼저 보는 단계) |
| 2 | Enforce | 막는다 |
| 3~255 | (Enforce로 읽음) | `Mode::from_u8`: 알 수 없는 값은 가장 엄한 쪽 |

- [사실] 모듈 모드 바이트(`m_auth` 등 7개)는 저장 때 범위 검사가 없다. 3~255를 넣어도 저장되고 Enforce로 읽힌다. 범위 검사(6019)는 `auth_response`에만 있다(`lib.rs` 92, 431행).
- 구조적 fail-closed(해독 불가, 가드나 Squads 호출, 메시지 서명자, 내용 변경, stale)는 모드와 무관하다.
- M-CONFIG의 Observe와 Off에도 지켜지는 바닥이 있다(6.9).

### 6.4 모듈 일곱 개

| 모듈 | 막는 기법 | 보는 단계 | 근거 사건 | 정책 필드 |
|---|---|---|---|---|
| M-AUTH | stake 권한 변경과 lockup, 프로그램 업그레이드, 업그레이드 권한 교체, 프로그램 Close, 등록 프로토콜 admin과 파라미터 변경 | review, execute(재판정) | Kiln 2025-09(stake authorize 8개), Step 2026-01(2개), Drift 2026-04(UpdateAdmin) | `m_auth`, `auth_response`, `delay_secs` |
| M-OWNER | System Assign, AssignWithSeed(계정 소유자 변경) | review, execute | owner 변경 피싱(2025, 개인 지갑 사례) | `m_owner` |
| M-CONFIG | 바깥 멀티시그 약화: 실행자 추가, spending limit, time_lock 하한 미만, 가드 필요성 제거, 멤버 변경과 rent 수령자 지정(대기) | review(설정 안건), execute(재판정, Hold 대기) | Drift(time_lock 0 멀티시그) | `m_config`, `min_time_lock`, `delay_secs`, `exit_delay_secs` |
| M-PROOF | 독립 증명 없는 대량 출금 | execute | Binance 2026-10(솔라나로 옮긴 재현) | `m_proof`, `proof_threshold` |
| M-CAP | 시간창 총 상한, 처음 보는 주소 상한. 상한 0이면 출금 주소록(12-13, 0.8) | execute | Binance형(솔라나로 옮긴 재현) | `m_cap`, `cap_window_secs`, `cap_lamports`, `new_dest_cap_lamports` |
| M-TOKEN | SPL 위임, 권한 이전, 남에게 close, 발행, 처음 보는 토큰 계정 송금(증명 필요) | review, execute | BadgerDAO 2021-12(approve 주입), 토큰 계정 owner 피싱, Cashio 2022, Wormhole 2022(무한 발행 모양) | `m_token`, `auth_response`(발행) |
| M-LOOKALIKE | 아는 주소와 앞뒤 4글자가 같은 새 주소로 송금(주소 오염) | execute | 주소 오염(2024 WBTC, 2025 USDT, `docs/research/08`) | `m_lookalike` |

- [사실] Binance형은 같은 기법을 솔라나 거래로 옮긴 재현만 했다. KOVA가 그 사건을 막았다는 주장은 하지 않는다. 사건별 상태 표(`docs/research/08-incidents-to-modules.md`)는 핫월렛 사건들을 "부분"으로 둔다: 증명자가 같은 조작 데이터를 믿으면 뚫린다.
- [사실] 12-13부터 이 판정은 금고 설정에 따라 나뉜다. 출금 주소록을 켠 금고(새 주소 상한 0)는 증명자가 속아 서명한 SOL 지급도 등록 안 된 주소로는 거부한다(사유 12, devnet 실측, 0.8.5). 새 주소 상한이 0보다 큰 금고와 토큰 출금은 여전히 "부분"이다(11.8).
- [사실] 다른 체인 사건(BadgerDAO, Cashio, Wormhole, UXLINK, 주소 오염)은 "같은 기법이 다른 체인에서도 쓰인 경우"로만 근거를 삼는다(`docs/self-declaration.md` 1.1).

### 6.5 M-AUTH와 `auth_response`

`decide_vault`의 `Action::Auth` 처리. 모드가 Enforce일 때의 판정이다(Observe면 기록만, Off면 무시).

| 권한 변경 종류 | `auth_response` 0 거부(Reject) | 1 대기 후 실행(Delay) | 2 등록한 권한 교체만(RegisteredRotation) |
|---|---|---|---|
| 프로그램 Close | Reject 1 | **Reject 1** (되돌릴 수 없어 늘 거부) | Reject 1 |
| 로더 SetAuthority, SetAuthorityChecked (안건의 명령이 **정확히 1개**) | Reject 1 | Hold(`delay_secs`) 1 | **Hold(`delay_secs`) 29** |
| 로더 SetAuthority (다른 명령과 함께) | Reject 1 | Hold 1 | Reject 1 |
| 로더 Upgrade | Reject 1 | Hold 1 | Reject 1 |
| stake Authorize 계열, SetLockup 계열 | Reject 1 | Hold 1 | Reject 1 |
| 등록 프로토콜 admin, 파라미터 | Reject 1 | Hold 1 | Reject 1 |

토큰 발행(`TokenAuth` Mint, M-TOKEN 모드를 따름):

| `auth_response` | 판정 |
|---|---|
| 0 | Reject 24 |
| 1, 2 | Hold(`delay_secs`) 24 |

- 엄한 순서 [사실] (`AuthResponse::strictness`): 대기 후 실행(1) < 등록한 권한 교체만(2) < 거부(0). 정책 변경의 즉시 강화와 지연 완화도 이 순서를 따른다.
- 저장 가능 값 [사실]: 0, 1, 2. `initialize`와 `set_policy`가 다른 값을 6019로 거부(12-04 결정 2). 그 전 빌드가 저장한 3~255는 `from_wire`가 거부(0)로 읽는다. 12-04에 devnet 74kJ… 설정 14개와 AQvb… 설정 4개를 읽어 보니 저장값은 0과 1뿐이었다(`docs/research/11-defect-fixes-2026-12-03.md` 13.2).
- 대응 1(Delay)의 뜻: 권한 변경을 정책 지연만큼 Hold한다. 그동안 고객이 두 단계 취소를 하지 않으면 실행된다.

#### 권한 교체 등록 (`auth_response` 2)의 흐름

1. 고객이 프로그램 업그레이드 권한을 금고에서 후임자로 바꾸는 vault 안건을 만든다. 명령은 로더 SetAuthority 하나여야 한다.
2. `review`: Hold, 사유 29.
3. 정책 권한자가 `register_rotation(tx_index, program, 금고, 후임자, 만료)`. 가드는 안건 메시지가 정확히 그 교체 하나인지 보고 메시지 해시와 만료를 `RotationApproval`에 저장한다.
4. 대기가 끝나면 누구나 `execute`를 부르되 나머지 계정 맨 뒤에 등록 계정을 붙인다. 해시가 같고 만료 전이면 실행.
5. 실행 뒤 정책 권한자가 `close_rotation`으로 rent를 돌려받는다.

- 정책이 review 뒤 대기 후 실행(1)으로 바뀌어도, review 때 사유가 29였으면 등록이 필요하다(`rotation::check_execution`이 review 사유와 지금 사유를 둘 다 봄).
- 반대로 review 때 사유 1이었는데 그 뒤 정책이 2로 강화되면, execute 때의 판정(29)으로 등록을 요구한다. `kova watch`는 review 기록만 보므로 이 안건을 사유 29로 보여 주지 않는다(`docs/cli.md` `kova watch` 절).
- [사실] 등록은 "고객 키만 뺏긴 경우"를 막는다. 정책 권한자가 고객과 같은 키나 같은 사람이면 등록은 대기 후 실행과 거의 같다. 가드는 이것을 검사하지 않는다(12-04 결정 4: 설치가 실패할 수 있어서). 확인 수단은 `kova score`의 `guard_policy_authority_is_member`와 웹 진단의 "멤버 아님" 표시다.
- 정책 권한자가 할 수 있는 나쁜 일은 등록을 닫아 정상 교체를 멈추는 것이다. 혼자 안건을 만들거나 실행할 수는 없다.

### 6.6 M-PROOF: 독립 증명자의 Ed25519 증명

#### 증명이 필요한 때

| 경우 | 근거 |
|---|---|
| 안건의 SOL 출금 합계(`outflow_total`)가 `proof_threshold`를 넘음 | `check_execute_split` |
| 크기를 모르는 등록 프로토콜 출금(`needs_proof`)이 있음 | 같음 |
| (M-TOKEN) 토큰을 받은 적 없는 토큰 계정으로 토큰 출금 | 같음(사유 25) |

#### 증명 메시지 (144바이트, `proof.rs` `proof_message`)

| 순서 | 내용 | 바이트 |
|---|---|---|
| 1 | 도메인 `b"KOVA-PROOF-v1\0\0\0"` (`PROOF_DOMAIN`) | 16 |
| 2 | 가드 설정 주소(`GuardConfig` PDA, `create_program_address(["guard", 멀티시그, bump])`) | 32 |
| 3 | 바깥 멀티시그 | 32 |
| 4 | 안건 번호 `tx_index` (u64 LE) | 8 |
| 5 | 안건 메시지 해시(vault 메시지 바이트의 SHA-256, review 기록과 같은 값) | 32 |
| 6 | 요청 ID `request_id` | 16 |
| 7 | 만료 `expiry` (i64 LE) | 8 |
| 합 | `PROOF_MSG_LEN` | 144 |

- 목적지와 금액을 바꿔치기하거나 다른 안건, 다른 멀티시그, 다른 가드 설정에 다시 쓸 수 없다(메시지 해시와 번호, 주소를 묶음).
- [사실] 다른 클러스터에서의 재사용 장면은 만들지 않았다(`docs/research/10-v1-v2-attacks-2026-12-03.md` V2-18).

#### Ed25519 프리컴파일 명령 검사 (`ed25519_ix_matches`)

| 검사 | 이유 |
|---|---|
| 데이터 길이 ≥ 16, `num_signatures`(바이트 0) == 1 | 0개면 프리컴파일을 그냥 통과하는 함정 |
| 오프셋 7개(각 u16 LE, 바이트 2..16): `sig_off`, `sig_ix`, `pk_off`, `pk_ix`, `msg_off`, `msg_len`, `msg_ix` | |
| `sig_ix`, `pk_ix`, `msg_ix`가 모두 `u16::MAX`(= 이 명령 안의 데이터) | 다른 명령의 데이터를 가리키는 오프셋 돌리기 방지 |
| `sig_off..sig_off+64`가 범위 안 | |
| `pk_off..pk_off+32`가 설정의 `attester`와 바이트 단위로 같음 | |
| `msg_len == 144`이고 `msg_off..`가 기대 메시지와 바이트 단위로 같음 | |
| (가드 쪽) 명령의 프로그램 ID가 `Ed25519SigVerify111…` | |
| (가드 쪽) instructions sysvar 계정 주소 고정 | 가짜 sysvar 함정(Wormhole 2022) |
| (가드 쪽) `now <= expiry`, `expiry - now <= 600` | 증명 수명 최대 600초(`MAX_PROOF_TTL`) |

- 서명 자체의 검증은 솔라나 Ed25519 프리컴파일이 한다. 가드는 "이 거래 안에 그 키가 그 메시지에 서명한 것을 프리컴파일이 확인한 명령이 있는가"를 본다. 프리컴파일 검증이 실패하면 거래 전체가 실패한다 [추정: 솔라나 프리컴파일의 일반 동작, 별도 장면 없음].
- [사실] 로컬 LiteSVM 빌드에는 Ed25519 프리컴파일이 없어(하니스 `litesvm`의 `precompiles` 기능을 뺐음, `harness/Cargo.toml` 주석) 증명 경로는 devnet에서만 실측했다. 장면 8(올바른 증명으로 지급, 틀린 키는 사유 10), 장면 18(다른 안건용, 만료, 수명 초과 모두 사유 10, 자기 증명은 통과), 장면 22 #1(새 토큰 계정 송금에 증명), 장면 24 #3(크기 모르는 출금에 증명).
- [사실] V2-17(Ed25519 오프셋 돌리기)은 로컬에 프리컴파일이 없어 장면이 없다. 규칙 테스트 `ed25519_checks`가 파서를 확인한다.

#### 증명 면제 (12-03 결정 "증명이면 면제", 12-13부터 새 주소 상한이 0보다 클 때만)

- 12-13부터 면제의 첫 조건은 `new_dest_cap_lamports > 0`이다(`decide.rs` 한 줄, 0.8.1). 새 주소 상한이 0인 금고(출금 주소록을 켠 금고)에서는 증명이 유효해도 면제하지 않으므로, 아는 주소도 등록 주소도 아닌 곳으로 가는 SOL 지급은 사유 12로 거부된다. 아래 항목은 새 주소 상한이 0보다 큰 금고의 이야기다.
- 새 주소 상한이 0보다 큰 금고에서, 증명이 **요구되고**(합계가 기준 초과 또는 크기 모르는 출금) **유효한** 증명을 통과한 안건은 새 주소 상한(사유 12)을 받지 않고, 그 금액을 새 주소 누적(`spent_new_dest`)에도 더하지 않는다.
- 그대로 남는 것: 시간창 총 상한(사유 11), 닮은 주소 검사(사유 26, 증명보다 먼저 봄), 첫 SOL 지급 시각과 시간창 규칙.
- 기준 아래 금액에 증명을 붙여도 면제되지 않는다(M7(a) 길들이기 방어가 그대로 남음).
- 증명은 안건 메시지 전체에 묶이므로 면제도 안건 단위다.
- 대가 [사실]: 전에는 증명자가 속거나 털려도 새 주소로 가는 양이 새 주소 상한까지였다. 새 주소 상한이 0보다 큰 금고에서는 증명이 붙으면 시간당 총 상한과 닮은 주소 검사만 남는다(12장 F2). 12-13 전에는 상한을 0으로 내려도 이 면제 때문에 증명 붙은 새 주소 지급이 나갔다. 출금 주소록을 켠 금고는 이제 이 대가가 없고, 대신 새 거래처마다 등록 대기가 든다(0.8.7).
- 계기 [사실]: devnet 빌드 C(개발 모드)에서 장면 8, 18의 증명 붙은 0.25 SOL이 증명은 통과하고 새 주소 상한(사유 12)에서 막혔다. 장면 정책의 증명 기준(0.2 SOL)이 새 주소 상한(0.15 SOL)보다 크고, M7(a) 수정(첫 지급 뒤 시간창이 지나야 아는 주소)과 맞물렸다.

#### ALT 안건의 증명 한계 (B-L1)

- [사실] 증명 메시지의 해시는 Squads 메시지 바이트만 묶고, ALT에서 푼 키는 묶지 않는다. 목적지가 아직 채워지지 않은 표 칸인 안건에 증명자가 서명하면, 목적지는 서명 뒤에 표 주인이 정한다.
- 운영 규칙: ALT를 쓰는 안건이면 증명자가 표를 풀어 실제 수신 주소를 확인한 뒤 서명한다.
- 장면 없음(로컬에 프리컴파일 없음). 고치지 않았다(증명 메시지 형식을 바꾸면 증명자 도구도 바뀌어야 함). 12-03 결정 "지금대로".
- [사실] execute는 표를 다시 풀어 review 때와 같은 키인지(`alt_hash`) 확인하므로, review 뒤 표가 바뀌면 사유 19로 막힌다. B-L1은 "증명자가 서명할 때"와 "review 때" 사이의 문제다.

### 6.7 M-CAP: 시간창 상한과 처음 보는 주소

| 항목 | 규칙 | 근거 |
|---|---|---|
| 시간창 | `now - window_start >= cap_window_secs`면 새 창(`spent = 0`, `spent_new_dest = 0`, `window_start = now`) | `check_execute_split` |
| 총 상한 | `spent + 출금 합계 > cap_lamports`면 사유 11 | |
| 새 주소 상한 | `spent_new_dest + 새 주소 금액 > new_dest_cap_lamports`면 사유 12. 총 상한을 먼저 본다 | |
| 새 주소 금액 | 증명 면제면 0(12-13부터 새 주소 상한이 0보다 클 때만). 아니면 "아는 SOL 주소"가 아닌 목적지로 가는 SOL 금액의 합 | `decide.rs` `check_execute_env` |
| 아는 SOL 주소 | `seen`에 있고 `SEEN_SOL` 비트가 있고, 첫 SOL 지급 뒤 `cap_window_secs`가 지난 주소. 12-13부터 등록 적용된 주소는 첫 SOL 지급 시각 0으로 들어가 바로 아는 주소다 | `lib.rs` 308~310행(빌드 D 기준), 0.8.2 |
| 새 주소 상한 0(12-13) | 출금 주소록을 켠 금고. 아는 SOL 주소가 아닌 곳으로 가는 SOL은 1 lamport라도 사유 12, 증명 면제 없음 | 0.8.1 |
| 아는 토큰 주소 | `seen`에 있고 `SEEN_TOKEN` 비트가 있는 주소(시간 조건 없음) | `lib.rs` 311행 |
| 금액 단위 | SOL만 lamports로 센다. 토큰 수량은 mint마다 자릿수가 달라 상한에 넣지 않는다 | `decide.rs` 주석 |
| 금고 번호 | 상한은 가드 설정 하나에 묶여 금고 번호와 상관없다 | 장면 V2-09(1번 금고에서 새 주소 0.19 SOL, 사유 12) |

- **시간창 규칙(M7(a), 12-03)**: SOL을 받은 주소는 첫 SOL 지급 뒤 새 주소 시간창(정책의 `cap_window_secs`, 장면 값 3,600초)이 지나야 "아는 주소"가 된다. 그 전의 두 번째 지급도 새 주소 상한에 센다. **막는 것이 아니라 늦추는 것이다**: 시간창이 지나면 같은 주소로 더 큰 금액을 보낼 수 있다(장면 M7a 뒷단계, 한 시간 뒤 0.19 SOL 지급 확인). 정상 거래처도 첫 지급 뒤 시간창 동안은 새 주소 상한을 받는다.
- **SOL과 토큰 분리(V1 H3, 12-03)**: "지급한 주소" 목록은 하나(16칸)지만 칸마다 무엇을 보냈는지 표시한다. SOL만 보낸 주소는 토큰 송금에서는 처음 보는 토큰 계정이다(장면 H3: 토큰 900개 송금이 사유 25로 막힘).
- **16칸 순환과 48칸 지문**: 16칸은 돌아가며 덮인다. 밀려난 주소는 지문 8바이트와 키 바이트 16..20을 `gone` 48칸에 남겨 닮은 주소 검사에만 쓴다(M7(b), 12-03). 48칸도 돌아가므로 새 주소 64곳 이상에 보내 거래처를 밀어내면 같은 우회가 다시 된다. 그만큼 지급이 쌓이고 상한을 거친다.
- 장면 정책 값(`harness/src/bin/live.rs`): 증명 기준 0.2 SOL(`P_PROOF`), 총 상한 0.5 SOL / 3,600초(`P_CAP`), 새 주소 상한 0.15 SOL(`P_NEW_DEST`). 장면 6의 0.3 SOL도 "기준 초과, 증명 없음"(사유 9)으로 막힌다.
- [12-07 수정됨] `docs/explainer.md` 7.3과 `docs/self-declaration.md` 4.3은 "시간창이 지나 상한이 다시 풀리는 장면은 실행 기록에서 찾지 못했다"고 썼다. 로컬 장면 9는 3,600초 대기 뒤 0.19 SOL씩 보내 합 190, 380 mSOL에서 통과하고 570 mSOL에서 사유 11로 막힌다(`docs/research/07-live-local-2026-12-07.md`, `live.rs` 957행). 12-07에 두 문서를 이 장면으로 확인했다고 고쳤다. devnet에서는 이 대기와 뒤 단계를 생략한다.

### 6.8 M-TOKEN

| 행동 | 판정(Enforce) | 사유 |
|---|---|---|
| Approve, ApproveChecked | Reject | 22 |
| SetAuthority | Reject | 23 |
| 금고 아닌 곳으로 rent를 보내는 CloseAccount | Reject | 23 |
| MintTo, MintToChecked | `auth_response` 0이면 Reject, 1이나 2면 Hold | 24 |
| 토큰을 받은 적 없는 토큰 계정으로 Transfer, TransferChecked, 유효한 증명 없음 | execute 막힘 | 25 |
| 토큰을 받은 적 있는 토큰 계정으로 송금 | 통과(수량 상한 없음) | |

- [사실] 이미 토큰을 지급한 토큰 계정으로 가는 대량 토큰 이체는 막지 않는다(12장 F12).
- [사실] 토큰 계정의 증명 면제에는 시간 조건(시간창)이 없다(`docs/explainer.md` 3.4).
- [사실] 12-13 출금 주소록은 토큰에 적용되지 않는다. 출금 주소록을 켠 금고에서도 처음 보는 토큰 계정으로의 토큰 이체는 유효한 증명이 있으면 통과하므로, 증명자가 속은 토큰 이체는 여전히 "부분"이다. 레이아웃 3의 민트별 토큰 상한(0.6.1)이 피해 크기를 묶는다.

### 6.9 M-LOOKALIKE: 닮은 주소

- 지문: base58 문자열의 앞 4글자 + 뒤 4글자, 8바이트(`classify::fingerprint`). 지갑이 보여 주는 모양이고, 주소 오염은 바로 이 모양을 맞춘 키를 만든다.
- 판정(`lib.rs` 318~324행): 모듈이 Off가 아닐 때만 계산한다(base58 변환이 CU를 씀). 목적지 키 `k`에 대해
  - `seen` 칸 중 지문이 같고 키가 **다른** 칸이 있거나,
  - `gone` 칸 중 지문이 같고 키 바이트 16..20이 **다른** 칸이 있으면 닮은 주소.
- 대상: "아는 주소"가 아닌 목적지(SOL은 아는 SOL 주소 기준, 토큰은 아는 토큰 주소 기준)만 본다.
- 순서: execute 상태 규칙 중 **가장 먼저** 본다. 증명이 있어도 막는다(증명자도 같은 잘못된 주소를 받을 수 있어서).
- 같은 주소가 다른 종류로 이미 들어 있을 때 닮은 주소로 오판하지 않도록 "다른 키"만 센다. 밀려난 거래처 자신에게 다시 보낼 때 오판하지 않도록 키 4바이트를 남긴다(대조 장면 R4).
- 한계: 앞뒤 4글자만 본다. 5글자 이상 맞춘 주소나 가운데만 다른 주소는 별도 판단이 없다(`docs/research/08` 남은 빈칸 6).

### 6.10 M-CONFIG와 설정 안건 판정 (`config.rs` `decide_config`)

설정 동작을 차례로 시뮬레이션해 바뀐 뒤의 멤버 구성과 정족수를 만든 다음 판정한다.

| 설정 동작 | 처리 |
|---|---|
| `AddMember` | 가드 아닌 키에게 Execute를 주면 hard = 15. 멤버 목록 갱신. 대기 표시 |
| `RemoveMember` | 가드면 "가드 제거" 표시. 목록에서 뺌. 대기 표시 |
| `ChangeThreshold(t)` | 낮추면 대기 표시. 정족수 갱신 |
| `SetTimeLock(t)` | `t < min_time_lock`이면 hard = 17. 지금보다 낮추면 대기 표시 |
| `AddSpendingLimit` | hard = 16 |
| `RemoveSpendingLimit` | 통과 |
| `SetRentCollector(Some)` | "넘김" 표시. `None`(되돌리기)은 통과 |
| (멤버 키 집합 변화) | 가드 말고 키가 하나라도 들어오거나 나가면 "넘김" 표시 |
| (알 수 없는 동작 태그) | ConfigTransaction 파싱 실패 → Unverifiable 18 |

판정 순서:

1. 가드 제거가 있고 hard가 없으면 Hold(`exit_delay_secs`), 사유 14. [사실] 이 분기는 일반 경로에서 실제로는 닿지 않는다. `review`가 가드 제거 안건에 먼저 6013을 내기 때문이다.
2. hard가 없는데 바뀐 구성이 구조 B 조건을 어기면 hard = 14.
3. 판정: hard가 있으면 Reject(hard). 아니고 "넘김"이면 Hold(`max(exit_delay_secs, delay_secs)`) 사유 1. 아니고 대기 표시면 Hold(`delay_secs`) 사유 1. 아니면 Allow.
4. **모든 모드에서**(12-03 V1b B-H1): Reject 14, Reject 15는 그대로 돌려준다. 가드 필요성 제거와 실행자 추가가 통과되면 실행이 가드를 건너뛰어 다른 모듈이 전부 무력해지기 때문이다.
5. **모든 모드에서**(V1b B-M1): "넘김"이면 바닥 = Hold(`max(exit_delay_secs, delay_secs)`) 사유 1.
6. 모드: Enforce면 3의 판정. Observe면 3의 판정이 Allow도 바닥도 아니면 그 사유를 `observed`에 넣고 바닥을 돌려준다. Off면 바닥을 돌려준다.

결과 요약:

| 설정 안건 | Enforce | Observe, Off |
|---|---|---|
| 가드 아닌 실행자 추가 | Reject 15 | Reject 15 |
| 구조 B를 깨는 정족수 변경(예: 2-of-2를 1로) | Reject 14 | Reject 14 |
| spending limit 추가 | Reject 16 | Allow(Observe는 기록) |
| time_lock을 최소값 미만으로 | Reject 17 | Allow(Observe는 기록) |
| 멤버 키 교체(가드 말고 키가 들어오거나 나감), rent 수령자를 어떤 키로 | Hold(탈출 대기와 정책 지연 중 큰 값) 사유 1 | 같음 |
| 같은 키의 권한만 바꿈, 정족수 낮춤(구조 B 유지), time_lock 낮춤(최소값 이상) | Hold(`delay_secs`) 사유 1 | Allow |
| time_lock 올림, rent 수령자 되돌리기, spending limit 제거 | Allow | Allow |
| 가드 제거 | review가 6013(표 없음). 탈출 경로로만 | 같음 |

- [사실] 장면 B-H1-sl: Observe에서 spending limit 추가 안건은 review가 승인하지만, 가드 execute가 Squads 오류 6023으로 실패해 spending limit이 만들어지지 않았다. 실행 권한이 가드뿐이라 다른 경로도 없다.
- [사실] 멤버 교체와 rent 수령자 변경은 막는 것이 아니라 늦추는 것이다(M5, V2-20). 탈출로 새 키에 넘기기(M3)를 막았으니, 같은 결과를 내는 일반 경로도 탈출과 같은 시간이 들게 했다.

#### 탈출 모양 검사 (`check_exit`, `exit` 전용)

모듈, 분류기, 상한, 증명과 완전히 떨어져 있다. 동작을 차례로 시뮬레이션한다.

| 동작 | 처리 |
|---|---|
| `AddMember(가드)` | `NotRemovingGuard` |
| `AddMember(전에 멤버가 아니던 키)` | `AddsNewMember` (12-03 V1 M3) |
| `AddMember(기존 멤버)` | 권한 바꾸기로 허용 |
| `RemoveMember` | 가드면 제거 표시 |
| `ChangeThreshold`, `SetTimeLock` | 허용 |
| 그 밖(spending limit, rent 수령자) | `UnsupportedAction` |

끝 조건: 가드가 빠졌고 다시 들어오지 않았을 것(`NotRemovingGuard`), 남은 멀티시그에 투표자 ≥ 1, 1 ≤ 정족수 ≤ 투표자 수, 제안자(Initiate) ≥ 1, 실행자(Execute) ≥ 1(`NotOperable`). 마지막 조건이 없으면 가드만 빠지고 실행자가 없어 자금이 영원히 묶일 수 있다. 실패는 모두 6012 `ExitInvalid`.

- [사실] 탈출 안건은 새 키는 못 넣지만, 기존 멤버라면 투표권이 없던 키에게도 모든 권한을 줄 수 있다(V1b B-I1, 정보). 구조 B를 멤버 둘로 만들면 해당이 없다.

### 6.11 정책 필드, 바닥, 강화와 완화

#### `PolicyData` (60바이트, Borsh 순서)

| 필드 | 타입 | 뜻 | "더 엄함"의 방향 | 데모 기본값(`Policy::demo`) |
|---|---|---|---|---|
| `m_auth` | u8 | M-AUTH 모드 | 큰 값 | 2 |
| `auth_response` | u8 | 0 거부, 1 대기, 2 등록 | 1 < 2 < 0 | 0 |
| `m_owner` | u8 | M-OWNER 모드 | 큰 값 | 2 |
| `m_config` | u8 | M-CONFIG 모드 | 큰 값 | 2 |
| `m_proof` | u8 | M-PROOF 모드 | 큰 값 | 2 |
| `m_cap` | u8 | M-CAP 모드 | 큰 값 | 2 |
| `delay_secs` | i64 | Hold 대기, 정책 완화 대기 | 큰 값 | 60 |
| `exit_delay_secs` | i64 | 탈출 대기 | **바뀌면 늘 완화로 취급** | 604,800(7일) |
| `min_time_lock` | u32 | 바깥 멀티시그의 최소 time_lock | 큰 값 | 60 |
| `proof_threshold` | u64 | 증명이 필요한 출금 합계(초과) | 작은 값 | 100 SOL |
| `cap_window_secs` | i64 | 상한 시간창, 새 주소 시간창 | 큰 값 | 3,600 |
| `cap_lamports` | u64 | 시간창 총 상한 | 작은 값 | 1,000 SOL |
| `new_dest_cap_lamports` | u64 | 시간창 새 주소 상한 | 작은 값 | 50 SOL |
| `m_token` | u8 | M-TOKEN 모드 | 큰 값 | 2 |
| `m_lookalike` | u8 | M-LOOKALIKE 모드 | 큰 값 | 2 |

#### 바닥과 위쪽 한도 (`policy_within`)

| 조건 | 운영 바닥(`FLOORS`) | 개발 모드(`DEV_FLOORS`) |
|---|---|---|
| `delay_secs >=` | 60 | 10 |
| `exit_delay_secs >=` | 86,400(24시간) | 120 |
| `cap_window_secs > 0` | 예 | 예 |
| `delay_secs <= exit_delay_secs` | 예 (12-03 V1 H2) | 예 |

- 어기면 `initialize`, `set_policy`가 6001.
- 위쪽 한도 하나(정책 지연 ≤ 탈출 대기)는 기존 값을 써서 만들었다. 강화로 묶여도(상한 0, 긴 시간창) 완화가 탈출 대기 안에 적용되게 하려는 것이다(장면 H2b).
- CLI와 웹은 늘 운영 바닥을 쓴다. 가드는 빌드 기능으로 고른다(`lib.rs` 54~57행).

#### 강화와 완화 (`is_tightening_to`)

- 새 정책이 **모든 항목에서** 지금과 같거나 엄하고, `exit_delay_secs`가 **같으면** 즉시 강화. 그 밖은 모두 완화(대기).
- 탈출 대기는 늘리는 것도 완화처럼 기다린다(12-03 V1 H2, 사용자 결정). 다른 항목의 강화와 섞이면 그 변경 전체가 기다린다. 이유: 한 번의 즉시 변경으로 탈출 대기를 i64 최댓값으로 만들어, 가드 버그나 정책 동결 때 남는 출구인 탈출을 얼리는 것을 막으려고.

- [사실] 장면 H2: 정책 권한 서명 하나로 지연과 탈출 대기를 i64 최댓값, 상한을 0으로 바꾸는 시도. 지금은 탈출 대기 변경이 대기 상태로 남고, 고객의 탈출 요청은 지금 탈출 대기로 계산돼 10년 뒤 탈출이 성공했다(하니스 시계 이동). 남은 한계: 강화 자체는 즉시이고, 탈출 대기를 늘리는 변경도 정책 지연 뒤에는 적용된다. 그 전에 고객이 탈출을 요청해야 한다(장면 H2 뒷단계에서 늦게 요청하면 `exit_ready_at`이 i64 최댓값).

### 6.12 미등록 프로그램 판단 불가

- 아는 프로그램(System, Stake, 로더 v3, Compute Budget, Token, Token-2022, ATA, Squads, 가드)과 등록 프로토콜(최대 4칸, (프로그램, 8바이트 판별자) 단위) 밖의 프로그램을 부르는 안건은 Unverifiable(사유 3)이다. 등록 프로토콜의 미등록 판별자는 사유 4.
- 12-03 결정: 지금대로 둔다. 비용은 11.7(메인넷 표본)과 12장 F14에 숫자로 적었다.
- [사실] 웹 화면은 "미등록 프로그램처럼 검토할 수 없는 안건은 기록 모드에서도 멈출 수 있다"고 적는다. 코드상 미등록 프로그램은 모듈 모드와 무관한 구조적 fail-closed라 Observe에서도 거부된다.

---

## 7. 진단 (스코어러, `crates/kova_rules/src/scorer.rs`)

### 7.1 무엇을 하나

- 입력: 체인에서 읽을 수 있는 사실만 모은 `Snapshot`(멀티시그, 가드 서명자, spending limit 목록, nonce 정보, 단일 키 withdrawer stake 수, admin과 upgrade 권한의 단일 키 여부, 핫월렛 증명 여부, 위임된 토큰 계정 수, close 권한이 다른 토큰 계정 수). 12-13부터 `unverified`(확인 못 한 규칙 ID), `not_applicable`(해당 없는 규칙 ID), `guard_protection`(설치된 가드의 모듈 모드와 탈출 상태)이 더해졌다.
- 출력(`Report`): 점수(0~100), 발견 항목 목록(규칙, 근거), `installable`(치명 항목 없음), `capped`(치명 상한이 점수를 낮췄나), `partial`(확인 못 한 규칙이 있나), `floor`(최저 점수), `checks`(규칙마다 한 줄), `guard_line`(가드 모듈과 탈출 상태 한 줄). 코드는 글자 등급도 계산하지만 12-13 결정으로 화면과 텍스트 출력에는 쓰지 않는다(8.4).
- 점수는 "이 설정이 어떤 사건 기법에 열려 있나"의 무게다. 설치 가능 여부는 점수가 아니라 설치 판정(7.4)으로 본다.

### 7.2 규칙 13개

`RULES` 표 그대로다. 감점은 심각도에서 나온다(`Severity::weight`).

| ID | 심각도 | 감점 | 기법 | 근거 사건(코드 문자열) | 막는 법 | 확인 범위 항목(`input`) | 발동 조건 |
|---|---|---|---|---|---|---|---|
| `S-CTRL` | 치명 | 40, 상한 39 | 멀티시그 구성 약화 | Squads 구조(config_authority 단독 변경) | autonomous로 전환 후 구조 B | 멀티시그 | `config_authority` ≠ 0 |
| `S-SPEND` | 치명 | 40, 상한 39 | 정족수와 대기를 건너뛴 출금 | Squads 구조(spending_limit_use) | spending limit 제거 + M-CONFIG | spending limit | spending limit 1개 이상(목적지 없으면 근거 문구가 다름) |
| `S-TL0` | 높음 | 20 | 사전 서명 + 즉시 실행 | Drift 2026-04 (03-25 time_lock 0) | 구조 B(가드 실행) + M-CONFIG | 멀티시그 | `time_lock == 0`. 가드가 막음 조건은 7.3 |
| `S-NOGUARD` | 높음 | 20 | 사전 서명 + 숨긴 명령 | Drift 2026-04, Kiln 2025-09, Bybit 2025-02, Radiant 2024-10 | 구조 B | 가드 | 가드가 없거나, 가드가 있어도 `check_outer` 실패 |
| `S-NONCE-EXT` | 높음 | 20 | 미리 받아 둔 서명(전조) | Drift 2026-04 (03-24 외부 주소가 멤버 키 authority nonce 생성) | 구조 B(가드 표는 미리 받을 수 없음) + 알림 | durable nonce | 멤버 키가 authority인 nonce를 멤버 아닌 주소가 만듦 |
| `S-NONCE-MEM` | 중간 | 10 | 미리 받아 둔 서명 | Drift 2026-04, Kiln 2025-09 | 구조 B | durable nonce | 멤버 키가 authority인 nonce |
| `S-STAKE-KEY` | 높음 | 20 | 권한 이전 후 출금 | Kiln 2025-09 (authorize 8개), Step 2026-01 (2개) | 권한을 바깥 vault로 + M-AUTH | stake 권한 | 단일 키 withdrawer stake 1개 이상 |
| `S-ADMIN-KEY` | 높음 | 20 | 관리자 교체 | Drift 2026-04 (UpdateAdmin), Raydium 2022-12 (pool owner 키) | admin을 바깥 vault로 + M-AUTH | 프로토콜 admin | 프로토콜 admin이 단일 키 |
| `S-UPG-KEY` | 높음 | 20 | 업그레이드 권한 탈취 | (관리자 권한보다 넓은 권한, Trail of Bits 키 위험 성숙도 1단계) | upgrade authority를 바깥 vault로 + M-AUTH | 업그레이드 권한 | 단일 키가 업그레이드 권한자인 프로그램 1개 이상 |
| `S-HOT-NOPROOF` | 높음 | 20 | 서명 시스템의 정상형 대량 이체 | Binance 2026-10 (SOL 965,455.1 한 건) | M-PROOF + M-CAP | 핫월렛 출금 증명 | 단일 키(MPC 포함)가 증명 없이 대량 SOL 보유 |
| `S-TOKEN-DELEGATE` | 높음 | 20 | 남겨 둔 토큰 위임(approve)으로 인출 | BadgerDAO 2021-12 (approve 주입), 지갑 드레이너 | Revoke + M-TOKEN | 토큰 위임 | 위임이 살아 있는 vault 토큰 계정 1개 이상 |
| `S-TOKEN-CLOSE` | 중간 | 10 | 토큰 계정 close 권한이 다른 키 | (토큰 계정 권한 이전 패턴) | close authority 해제 + M-TOKEN | 토큰 위임 | close 권한이 vault가 아닌 토큰 계정 1개 이상 |
| `S-LOW-TH` | 중간 | 10 | 소수 서명자로 충분 | Drift 2026-04 (2-of-5), Harmony 2022-06 (2-of-5), Radiant 2024-10 (3-of-11) | threshold 상향(구조 B 안쪽 멀티시그) | 멀티시그 | 투표자 > 0이고 (threshold ≤ 1 또는 threshold × 2 ≤ 투표자 수) |

- 감점 합: 270. 그래서 점수 0 하한에 닿을 수 있다.
- 규칙마다 "공격자가 이 틈으로 하는 일" 한 줄(`why`)이 있고 CLI 발견 항목의 `위험` 줄과 JSON `checks[].why`로 나간다.
- [사실] CLI(`collect.rs`)가 실제로 채우는 입력으로 발동할 수 있는 규칙은 9개다: S-CTRL, S-SPEND, S-TL0, S-NOGUARD, S-LOW-TH, S-STAKE-KEY, S-UPG-KEY, S-TOKEN-DELEGATE, S-TOKEN-CLOSE. `nonces`, `admin_single_key`, `hot_wallet_no_proof`는 CLI가 채우지 않아 S-NONCE-EXT, S-NONCE-MEM, S-ADMIN-KEY, S-HOT-NOPROOF는 발견 항목으로 나오지 않는다. 대신 규칙별 근거에 "확인 못 함"(nonce 둘, admin) 또는 "해당 없음"(핫월렛)으로 나오고, 확인 못 함은 최저 점수에 들어간다. 단, 설치된 가드가 nonce 규칙을 막는 조건(7.3)이면 nonce 둘은 "가드가 막음"이다.
- [사실] 웹(wasm)은 `nonces`를 늘 빈 목록으로 넘긴다(`kova_wasm` `score_json`). 12-13부터 확인 못 함 마스크, 해당 없음 마스크, 가드 설정 계정 데이터를 받는다(9.6).

### 7.3 점수 계산 (점수 체계 v2, 12-13)

1. 규칙마다 발견 항목을 모두 만든다(같은 규칙이 여러 번 나올 수 있음. 예: spending limit 3개면 S-SPEND 3줄).
2. 규칙마다 상태를 하나 정한다(`Check`). 우선순위는 감점(발견) > 가드가 막음 > 해당 없음 > 확인 못 함 > 통과다. 상태마다 체인에서 읽은 값을 남긴다. 발견이 여러 건이면 "… 외 N건"으로 적는다.
3. 감점 상태인 규칙만 심각도 감점(치명 40, 높음 20, 중간 10)을 **한 번** 뺀다(12-04 정리와 같음).
4. 점수 = `100 - 감점 합`, 0 아래로 내려가지 않음(`saturating_sub`). 치명 규칙이 감점이면 39 이하로 낮춘다(`CRITICAL_CAP`). `capped`는 이 상한이 실제로 점수를 낮췄을 때 참이다.
5. 최저 점수(`floor`) = `100 - (감점 합 + 확인 못 한 규칙의 감점 합)`, 0 아래 없음. 감점이나 확인 못 함에 치명 규칙이 있으면 39 이하. 확인 못 한 규칙이 없으면 점수와 같다.
6. `installable = 치명 감점 없음`.
7. 발견 항목을 심각도 높은 순으로 정렬(치명 > 높음 > 중간 > 정보).

가드가 막음 [사실] (`GuardProtection`, 12-13):

| 규칙 | "가드가 막음" 조건 | 조건이 안 되면 |
|---|---|---|
| S-TL0 | time_lock 0이고, 가드가 구조 B로 설치됐고(`check_outer` 통과), 가드 설정을 읽었고, M-CONFIG가 Enforce, 탈출 요청 없음(`exit_ready_at == 0`), 탈출하지 않음 | 20 감점. 근거 문구에 이유(가드 모듈을 읽지 못함, 탈출함, 탈출 요청 있음, M-CONFIG가 Enforce 아님) |
| S-NONCE-EXT, S-NONCE-MEM | 가드가 구조 B로 설치됐고, 가드 설정을 읽었고, M-AUTH, M-PROOF, M-CAP가 모두 Enforce, 탈출 요청 없음, 탈출하지 않음. nonce를 조회하지 않았어도 이 조건이면 가드가 막음 | 발견이면 감점(20, 10), 조회하지 않았으면 확인 못 함 |

- 이유 [사실] (`scorer.rs` 주석): 가드가 필수 투표자이고 실행을 가드만 하면 time_lock 0은 탈출 경로에 필요한 설정이고, 모든 실행이 가드의 검토와 대기를 거친다. 미리 받아 둔 멤버 표만으로는 가드가 거부하는 일(권한 변경, 증명 없는 출금, 상한을 넘는 출금)을 실행할 수 없다. Observe는 기록만 하고 통과시키므로 막음으로 치지 않는다.
- 가드가 구조 B로 설치돼 있으면 결과에 한 줄(`guard_line`)이 붙는다. 예: "가드 모듈 M-CONFIG 켜짐, M-AUTH 켜짐, M-PROOF 켜짐, M-CAP 켜짐. 탈출 요청 없음". 가드 설정을 읽지 못했으면 "가드 모듈과 탈출 상태를 읽지 못해 가드가 막는 항목을 인정하지 않았습니다".
- 금고 밖 키(S-STAKE-KEY, S-ADMIN-KEY, S-UPG-KEY)와 남아 있는 토큰 위임(S-TOKEN-DELEGATE, S-TOKEN-CLOSE)은 가드가 막지 못하므로 가드가 있어도 감점한다.
- 테스트 [사실] (`scorer.rs`): `a_rule_deducts_once_but_every_finding_is_listed`(spending limit 3개면 S-SPEND 40을 한 번 빼고 치명 상한으로 39점. 외부 nonce 2개와 멤버 nonce 2개면 100 - 20 - 10 = 70점), `one_of_one_is_low_threshold`(1-of-1, 1-of-2는 해당, 2-of-3, 2-of-2는 해당 없음), `weights_follow_the_tier_only`, `a_critical_caps_an_otherwise_clean_setup`, `every_rule_has_one_row_with_the_value_read`, `unread_rules_lower_the_floor_not_the_score`, `the_installed_guard_mitigates_its_rules`, `a_module_that_is_off_or_observing_closes_nothing`, `an_exit_request_or_unknown_modules_close_nothing`, `protection_is_read_from_a_layout_3_config`.

예 [사실] (`docs/research/19-score-system-2026-12-13.md` 6장, 12-13 devnet 실측 8.10):

| 대상 | 점수 | 최저 점수 |
|---|---|---|
| devnet 금고 `2xCv…woUp`(AQvb… 레이아웃 3 가드, 모듈 넷 켜짐) | 100. 통과 6, 가드가 막음 3, 확인 못 함 3 | 50 |
| 웹 "연결 없이 예시 보기"(2-of-5, 대기 0초, 가드 없음, 단일 키 stake 2개) | 30. 감점 4(대기 0초 20, 가드 없음 20, stake 20, 정족수 10) | 0 |
| config authority가 있는 3-of-5, 대기 1일 | 39(치명 상한) | |
| 바깥 멀티시그 구조 B, 설치 전 | 60. 설치 전이라 대기 0초와 가드 없음이 감점 | |

- [사실] 12-05 메인넷 실측(v1 점수)에서 1-of-1 네 개는 모두 S-LOW-TH가 나왔다(8.10). v2로 계산한 값은 8.10 표에 [추정]으로 적었다.

### 7.4 설치 판정 (`install.rs` `install_check`)

점수와 따로, "이 멀티시그에 지금 가드를 설치할 수 있나"를 가드 `initialize`가 실제로 보는 조건과 CLI 필수 단계로 판정한다. 가드 프로그램에는 들어가지 않는 오프체인 코드다.

입력: 멀티시그, 가드 서명자 키, 같은 스냅샷의 점수 보고서, 가드 상태(`GuardSeen`), spending limit 조회 결과(`Lookup`: Checked 또는 Failed).

| `GuardSeen` | 뜻 | 문자열 |
|---|---|---|
| NotMember | 가드 서명자 PDA가 멤버가 아님 | `not_member` |
| ConfigMissing | 멤버지만 가드 설정 계정이 없음(아직 설치 전) | `config_missing` |
| Installed | 멤버이고 설정 계정이 가드 프로그램 소유. 12-13부터 레이아웃 3 형식(2,129바이트, 판별자, 멀티시그 바이트, 장부 계정 `["book", 멀티시그]` 2,400바이트)까지 확인 | `installed` |
| Unknown | 멤버인데 설정 계정 조회가 실패. 12-13부터 설정 계정의 소유자가 다르거나, 레이아웃 3 형식이 아니거나(빌드 D 1,842바이트 등), 형식 검사가 실패한 경우도 | `unknown` |

막는 이유(blocked)와 판단 불가 이유(unknown):

| 이유 코드 | 분류 | 조건 | 대응하는 가드 오류 | 출력 문구(코드 원문 요지) |
|---|---|---|---|---|
| `critical` | 막음 | 치명 규칙(S-CTRL, S-SPEND) 발동 | | 치명 항목이 있어요. 먼저 고쳐야 해요 |
| `not_structure_b` | 막음 | `check_outer` 실패 | 6000 | 가드 서명자가 멤버가 아니면: 이 계정에는 바로 설치할 수 없고 가드를 멤버로 넣은 새 멀티시그가 필요. 통제형이면: config_authority가 있어 구조 B가 아님. 그 밖: 오류 이름과 함께 initialize가 거부 |
| `not_fresh` | 막음 | 가드 상태가 NotMember나 ConfigMissing이고 `transaction_index > 0` | 6015 | 안건 기록이 있음. 새 멀티시그를 만들어 자산을 옮긴 뒤 설치 |
| `no_customer` | 막음 | 가드 상태가 NotMember나 ConfigMissing이고 가드 말고 Vote 멤버가 없음 | 6014 | 투표 권한 고객 멤버가 없음 |
| `spending_limit_unknown` | 판단 불가 | spending limit 조회 실패 | | 지출 한도를 확인하지 못해 판단할 수 없음. 다시 시도하거나 다른 RPC |
| `guard_unknown` | 판단 불가 | 가드 상태 Unknown | | 가드 설정 계정을 읽지 못함 |

결과 상태:

| 상태 | 조건 | `kova score` 종료 코드 |
|---|---|---|
| `blocked` | 막는 이유가 하나라도 있음 | 2 |
| `unknown` | 막는 이유는 없고 판단 불가 이유가 있음 | 2 |
| `installed` | 이유 없음, 가드 상태 Installed | 0 |
| `ready` | 이유 없음, 가드 서명자가 멤버이고 설정 계정 없음, 안건 번호 0, spending limit 0건 확인 | 0 |

- 이유 목록은 막는 이유를 먼저, 판단 불가를 뒤에 모두 적는다.
- `not_fresh`와 `no_customer`는 가드가 아직 설치되지 않은 경우에만 본다. 가드 상태가 Unknown이면 안건이 이미 있다는 것만으로는 막지 않는다(그때는 `guard_unknown`).
- 가드가 설치된 멀티시그에서 안건은 정상 운영이라 `not_fresh`가 아니다.

### 7.5 확인 범위와 "모르면 통과 아님"

조회마다 상태를 남긴다(`collect.rs`). 상태 이름: 확인(Checked), 실패(Failed), 못 봄(Unchecked), 해당 없음(NotApplicable).

| 항목(`item`) | 상태가 될 수 있는 것 | 내용 |
|---|---|---|
| 가드 | 확인, 실패, 못 봄 | 가드 멤버와 설정 계정. 멤버 아님도 "확인". 12-13부터 레이아웃 3이 아닌 설정은 "못 봄"("이전 버전 가드예요(빌드 D)"), 소유자나 형식이 맞지 않으면 "실패" |
| vault 잔액 | 실패(실패했을 때만 줄이 생김) | vault 번호별 |
| vault 범위 | 확인 | "지정한 vault #0만 조회함. 다른 vault의 잔액, stake, 토큰, 업그레이드 권한은 이 결과에 없음" |
| spending limit | 확인, 실패 | 개수 |
| stake 권한 | 확인, 실패 | 단일 키 withdrawer 수, vault withdrawer 수 |
| 토큰 위임 | 확인, 실패 | vault 토큰 계정 수, 위임 수, 다른 close 권한 수 |
| 업그레이드 권한 | 확인, 실패 | 관련 프로그램 수 |
| durable nonce | 못 봄 | System 프로그램 전체 조회가 필요해 공개 RPC로는 못 찾음 |
| 프로토콜 admin | 못 봄 | 프로토콜마다 위치가 다름(`--trace` 대상) |
| 핫월렛 출금 증명 | 해당 없음 | 멀티시그 입력에는 해당 없음 |

- 실패나 못 봄이 하나라도 있으면 점수 옆에 "(확인 못 한 항목 N개 → 실제 점수는 이보다 낮을 수 있음)"을 붙인다. 못 본 것을 깨끗하다고 세지 않는다.
- 12-13부터 실패나 못 봄인 항목에서 읽는 규칙(`Rule.input`이 같은 이름)은 "확인 못 함"이 되고, "확인 못 한 규칙이 모두 걸리면 N점이에요."를 한 줄 더 출력한다(7.3의 5). 해당 없음 항목의 규칙은 "해당 없음"이 된다. CLI(`main.rs`)와 웹(`kova.js`)이 같은 항목 이름으로 이 표를 만든다.
- 조회에 실패한 항목은 감점하지 않는다. 예외: 가드 설정 조회 실패면 S-NOGUARD 감점을 그대로 두고 "가드를 확인하지 못해 S-NOGUARD 감점을 그대로 두었어요"를 출력한다.
- stake, 토큰 위임, 업그레이드 권한, vault 잔액 조회 실패는 설치 판정에 들어가지 않는다. spending limit과 가드 설정 조회 실패만 설치 판정을 `unknown`으로 만든다.
- 권한을 **직접** 가진 계정만 찾는다. 다른 키를 거친 위임은 못 본다.
- [사실] 12-05 devnet 실측에서 공개 devnet RPC가 토큰 프로그램 전체 조회를 막아 "토큰 위임"이 "실패"로 나왔고, 점수 옆에 그 문구가 붙었다(저장소 밖 기록).

---

## 8. CLI 명세 (`cli/src/*.rs`, 바이너리 `kova`)

### 8.1 명령

| 명령 | 하는 일 | 종료 코드 |
|---|---|---|
| `kova score <멀티시그> [옵션]` | 설정 진단, 점수, 설치 판정 | 0 설치 가능(`ready`) 또는 설치됨(`installed`), 2 막힘(`blocked`) 또는 판단 불가(`unknown`), 1 오류 |
| `kova watch <멀티시그> [옵션]` | 가드에 걸려 기다리는 것을 읽기만 해서 보여 줌 | 0 기다리는 것 없음, 3 확인할 것 있음, 1 오류(조회 실패 포함) |
| `kova rules` | 규칙 13개 표 | 0 |
| `kova web [--port N] [--rpc URL]` | 진단 웹 화면과 RPC 중계(127.0.0.1) | 서버가 끝나면 0, 열기 실패나 인자 오류는 1 |
| `kova dest <멀티시그> --guard-program <ID> --keypair <키 파일> (--address <주소> \| --apply \| --cancel) [--yes] [--rpc URL]` | 출금 주소록(12-13): 주소 등록 요청, 적용, 취소를 보냄. 기본 RPC는 devnet, 메인넷 거부. `--yes`가 없으면 내용만 출력(8.13) | 0 완료(보내지 않고 내용만 출력한 경우 포함), 1 오류(거래 실패 포함) |
| `kova`(인자 없음) 또는 모르는 명령 | 사용법 출력 | 0 |

- 오류는 표준 오류에 `오류: <내용>`으로 나오고 종료 코드 1이다.
- 진행 문구 `<RPC 호스트> 에서 <주소> 읽는 중…`은 텍스트 출력일 때만 표준 오류로 나온다(`--json`이면 없음).

### 8.2 옵션

`kova score`:

| 옵션 | 뜻 | 기본 |
|---|---|---|
| `--rpc <URL>` | RPC 주소 | 환경 변수 `KOVA_RPC_URL`(비어 있지 않을 때), 없으면 `https://api.mainnet-beta.solana.com` |
| `--vaults <0,1,..>` | 확인할 vault 인덱스(쉼표, u8) | `0` |
| `--guard-program <ID>` | 가드 프로그램 ID | 12-13부터: 알려진 가드 둘(`AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ` 운영 설정, `74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX` 개발 모드) 중 서명자 PDA `["signer", 멀티시그]`가 멤버인 첫 가드. 둘 다 아니면 AQvb…로 읽어 "가드 없음". 12-12까지는 74kJ… 고정 |
| `--json` | JSON 출력 | 텍스트 |
| `--trace` | (준비 중) AI 코드 추적 자리. 연결이 없어 건너뛰고 그 사실만 출력 | 끔 |

`kova watch`: `--rpc`, `--guard-program`, `--json`. 12-13부터 watch도 `--guard-program`이 없으면 같은 순서로 가드를 찾고, 알려진 가드 서명자가 멤버에 없으면 "알려진 가드 둘(…)을 확인했고 이 멀티시그 멤버에 없어요"로 끝난다(종료 1). `kova web`: `--port`(기본 8765), `--rpc`.

인자 오류 문구 [사실] (`main.rs`): `--rpc 값 필요`, `--vaults 값 필요`, `vault 인덱스 오류: <x>`, `--guard-program 값 필요`, `가드 프로그램 ID 오류: …`, `알 수 없는 옵션: <s>`, `주소 오류 <s>: …`, `멀티시그 주소가 필요해요. \`kova\` 만 입력하면 사용법이 나와요`, `--port 값 필요`, `--port 숫자 오류`.

### 8.3 `kova score` 텍스트 출력

순서대로 (`main.rs` `print_text`):

1. `멀티시그  <주소>`
2. `구성      <threshold>-of-<멤버 수> (투표 멤버 <n>명), time_lock <초>초, autonomous` 또는 `config_authority <앞4…뒤4>`
3. `안건 번호  <transaction_index>`
4. `가드      설치됨 | 없음 | 가드 설정 없음 (가드 서명자는 멤버) | 확인 못 함 (가드 설정 조회 실패) | 이전 버전 가드예요(빌드 D). 보호 범위를 확인할 수 없어요`(마지막은 12-13부터). 이어서 `  가드 프로그램  <앞4…뒤4> (운영 설정, 자동 확인)`처럼 읽은 가드 프로그램과 고른 방법
5. (설치됨이면) `정책 권한자`, `증명자` 주소와 "(이 멀티시그 멤버)" 또는 "(멤버 아님)", 증명자 독립 여부 한 줄, "설치한 쪽이 정한 키예요. 내가 정한 키와 다르면 다른 사람이 먼저 설치한 것이니 이 멀티시그를 쓰지 마세요."
6. `멤버`: 주소, 권한(제안, 투표, 실행), "단일 키" 또는 "PDA(다른 프로그램)", 가드면 "← KOVA 가드"
7. `vault`: `#i 주소 x.xxxx SOL` 또는 "0 SOL (계정 없음)" 또는 "잔액 확인 못 함"
8. (있으면) `stake 계정 (withdrawer 기준)`: 단일 키별 개수, vault 개수
9. (있으면) `업그레이드 권한을 가진 프로그램`: 프로그램(또는 programdata), 권한자, 단일 키 여부
10. `점수 N/100` + (확인 못 한 항목이 있으면) " (확인 못 한 항목 N개 → 실제 점수는 이보다 낮을 수 있음)". 점수 뒤에 글자 등급은 없다(12-13). 이어서:
    - `  계산: 기본 100점에서 규칙마다 한 번 감점 (치명 40, 높음 20, 중간 10). 치명이 하나라도 있으면 최대 39점`
    - (상한이 점수를 낮췄으면) `  치명 항목이 있어 점수를 39점으로 낮췄어요.`
    - (확인 못 한 규칙이 있으면) `  확인 못 한 규칙이 모두 걸리면 N점이에요.`
    - (가드가 구조 B로 설치돼 있으면) 가드 모듈과 탈출 상태 한 줄(7.3)
    - (가드 상태가 판단 불가면) `  가드를 확인하지 못해 S-NOGUARD 감점을 그대로 두었어요. 가드가 설치돼 있으면 실제 점수는 더 높아요.`
11. `가드 설치 가능: 이 멀티시그에 바로 설치할 수 있어요 | 설치돼 있음 | 불가: 아래 이유부터 해결해야 해요 | 판단 불가: 필수 조회가 실패했어요`, 이어서 이유 줄들. 가드가 설치됐는데 time_lock이 0보다 크면 탈출이 실패한다는 주의 한 줄
12. 발견 항목마다 `[심각도] ID  기법`, `근거`, `위험`(규칙의 `why`), `사건`, `막는 법`. 없으면 `확인한 범위에서 발견된 항목 없음`
13. `규칙별 근거`(12-13): 규칙마다 `[-N점 | 통과 | 가드가 막음 | 확인 못 함 | 해당 없음] ID  값`. 확인 못 함은 "<항목> 조회 안 됨, 이 규칙은 점수에 넣지 않았어요"
14. `확인 범위`: `[상태] 항목 메모`
15. (`--trace`면) `AI 코드 추적 (참고용, 점수에 반영 안 됨)`과 건너뜀 이유
16. `범위: 권한과 설정 위험만 봐요. 프로그램 코드 버그, 오프체인 키 관리는 진단하지 않아요.`

- 멤버 권한 문자열은 "제안", "투표", "실행"을 U+00B7 문자로 이어 붙인다(`collect.rs` `perms`). 권한이 없으면 `-`.
- 단일 키 판정: 주소가 ed25519 곡선 위면 단일 키, 아니면 PDA.

### 8.4 `kova score --json` 키 전체

| 키 | 타입 | 뜻 |
|---|---|---|
| `rpc_host` | 문자열 | RPC 호스트만(경로, 쿼리 제외. API 키 보호) |
| `multisig` | 문자열 | 멀티시그 주소 |
| `threshold` | 수 | |
| `members` | 배열 `{key: 문자열, permissions: 문자열, single_key: 불리언, is_guard: 불리언}` | |
| `time_lock` | 수 | |
| `autonomous` | 불리언 | |
| `guard_installed` | 불리언 | |
| `guard_policy_authority` | 문자열 또는 null | 설치된 가드의 정책 권한자 |
| `guard_attester` | 문자열 또는 null | 설치된 가드의 증명자 |
| `vaults` | 배열 `{index: 수, key: 문자열, sol: 실수, sol_status: "checked" \| "no_account" \| "failed"}` | `failed`일 때 `sol`의 0.0은 잔액이 아님 |
| `programs` | 배열 `{program: 문자열 또는 null, programdata: 문자열, authority: 문자열, authority_is_single_key: 불리언}` | |
| `score` | 수 | 0~100. 치명 감점이 있으면 39 이하(12-13) |
| `installable` | 불리언 | `install_check`가 ready나 installed일 때 참(12-04부터 뜻이 좁아짐) |
| `findings` | 배열 `{rule, severity, technique, detail, incidents, closed_by}` | `severity`는 한국어(`치명`, `높음`, `중간`, `정보`) |
| `coverage` | 배열 `{item, status, note}` | `status`는 한국어(`확인`, `실패`, `못 봄`, `해당 없음`) |
| `trace` | null, `{skipped: 문자열}`, 또는 배열 | `--trace`가 없으면 null |
| `transaction_index` | 수 | (12-04 추가) |
| `guard_status` | 문자열 | `installed`, `not_member`, `config_missing`, `unknown` |
| `guard_policy_authority_is_member` | 불리언 또는 null | 가드 설정을 못 읽었으면 null |
| `guard_attester_is_member` | 불리언 또는 null | |
| `guard_attester_independent` | 불리언 또는 null | 증명자가 멤버가 아니면 참 |
| `vaults_checked` | 수 배열 | 이번에 조회한 vault 인덱스 |
| `critical_found` | 불리언 | 치명 항목 유무. 12-03까지의 `installable`의 반대 값 |
| `install_check` | 문자열 | `ready`, `installed`, `blocked`, `unknown` |
| `install_reasons` | 배열 `{code, text}` | 7.4 |
| `guard_layout` | 문자열 또는 null | (12-13) `레이아웃 3`, `빌드 D`, `다른 빌드`. 가드 설정을 읽지 못했으면 null |
| `guard_program` | 문자열 | (12-13) 읽은 가드 프로그램 |
| `guard_program_kind` | 문자열 | (12-13) `production`(AQvb…), `development`(74kJ…), `custom` |
| `guard_program_source` | 문자열 | (12-13) `auto`(알려진 가드에서 찾음), `given`(`--guard-program`) |
| `guard_program_found` | 불리언 | (12-13) 자동 확인에서 알려진 가드 서명자가 멤버에 있었나 |
| `score_capped` | 불리언 | (12-13) 치명 상한이 점수를 낮췄나 |
| `partial` | 불리언 | (12-13) 확인 못 한 규칙이 있나 |
| `score_floor` | 수 | (12-13) 확인 못 한 규칙이 모두 걸렸을 때의 점수 |
| `guard_protection_line` | 문자열 또는 null | (12-13) 가드 모듈과 탈출 상태 한 줄 |
| `checks` | 배열 `{rule, severity, state, value, deduction, input, why}` | (12-13) 규칙마다 한 줄. `state`는 `deducted`, `passed`, `mitigated`(가드가 막음), `unverified`(확인 못 함), `not_applicable` |
| `grade`, `grade_word` | 문자열 | (12-13) 키는 남아 있지만, 12-13 결정으로 화면과 문서는 점수 숫자만 쓴다 |

- [주의] CLI JSON의 `severity`는 한국어, wasm JSON의 `severity`는 영어(`critical`, `high`, `medium`, `info`)다. 같은 규칙 표를 쓰지만 표기가 다르다.
- 12-04 이전 사용자 영향 [사실] (`docs/cli.md`): 종료 코드 0이던 경우 중 지출 한도 조회 실패, 가드 설정 조회 실패, 가드 미설치인데 안건이 있는 멀티시그, 가드 서명자가 멤버가 아닌 보통 멀티시그가 2로 바뀌었다. 치명 항목 유무만 보던 자동화는 `critical_found`를 읽으면 된다.

### 8.5 `kova score`가 주소 하나에서 따라가는 계정 (`collect.rs`)

| 대상 | 방법 |
|---|---|
| 멀티시그 | `getAccountInfo`. 계정 없으면 오류. 소유자가 Squads가 아니면 오류(소유자가 System이면 "일반 지갑이나 Squads vault 주소로 보여요. vault가 아니라 멀티시그 주소(설정 계정)를 넣어 주세요" 안내). 파싱 |
| 가드 | 서명자 PDA `["signer", ms]`와 설정 PDA `["guard", ms]`를 `--guard-program`으로 계산. 서명자가 멤버면 설정 계정을 읽어 소유자가 가드 프로그램인지 확인, 40..72와 72..104에서 정책 권한자와 증명자. 12-13부터 크기(2,129바이트), 판별자, 멀티시그 바이트, 장부 계정을 확인하고, 모듈 모드와 탈출 상태를 읽어 점수에 넘김(`guard_protection`). `--guard-program`이 없으면 알려진 가드 둘을 먼저 찾음(8.2) |
| vault | `["multisig", ms, "vault", i]`(Squads), 잔액 |
| spending limit | Squads `getProgramAccounts`: memcmp(0, `sha256("account:SpendingLimit")[..8]`), memcmp(8, 멀티시그). 목적지 목록이 비었는지(레이아웃: 판별자, multisig, create_key, vault_index, mint, amount, period, remaining, last_reset, bump, members, destinations) |
| 단일 키 목록 | 단일 키 멤버 + (통제형이면 곡선 위의) `config_authority` |
| stake | Stake `getProgramAccounts`: memcmp(44, 키)(withdrawer 위치), dataSlice(0, 0). 단일 키마다, 그리고 vault마다 |
| 토큰 | Token, Token-2022 각각 `getProgramAccounts`: memcmp(32, vault)(owner), dataSlice(72, 93). 위임 `COption` 태그 1이면 위임 있음, close 권한 `COption` 태그 1이고 키가 vault가 아니면 "다른 close 권한" |
| 업그레이드 권한 | 로더 v3 `getProgramAccounts`: memcmp(0, `[3,0,0,0]`)(ProgramData), memcmp(12, `[1] + 키`). 찾으면 Program 계정 역조회 memcmp(0, `[2,0,0,0] + programdata`) |
| durable nonce, 프로토콜 admin, 핫월렛 증명 | 조회하지 않음(7.5) |

### 8.6 `kova watch` (`cli/src/watch.rs`)

읽기만 한다. 서명하거나 거래를 보내지 않는다.

조회 순서:

1. 멀티시그 계정(Squads 소유 확인, 파싱).
2. 가드 설정 `["guard", ms]`. 없으면 오류("가드가 설치되지 않았거나 다른 가드 프로그램이에요"), 소유자가 다르면 오류, 크기가 1,842바이트가 아니면 "다른 빌드의 레이아웃" 오류(종료 1).
3. 기준 시각: `getSlot` → `getBlockTime`. 못 읽으면 이 PC 시각을 쓰고 "이 PC 시각"이라고 표시.
4. 안건 번호 1부터 `transaction_index`까지 번호마다 ReviewRecord `["review", 설정, i]`와 Squads Proposal 주소를 계산해 `getMultipleAccounts`(100개씩)로 읽음.
5. 번호마다:
   - 검토 기록이 없고 Squads 상태가 Approved면 `approved_unreviewed`.
   - 검토 기록이 133바이트 레이아웃이 아니면 `unreadable`(번호, 길이).
   - 읽히면 Squads 상태별로 세고, Approved면 `waiting`.
6. `waiting` 중 사유 29인 것은 등록 계정 `["rotation", 설정, i]`를 한 번 더 읽음: 있음(만료 시각), 없음(`missing`), 조회 실패나 다른 레이아웃(`unknown`, `receipt_unknown`).

종료 코드 3의 조건(`needs_attention`): 대기 중 정책 있음, 또는 탈출 요청 있음, 또는 `waiting`이 비어 있지 않음, 또는 `unreadable`이 비어 있지 않음. (`approved_unreviewed`와 `receipt_unknown`은 종료 코드에 넣지 않는다. `receipt_unknown`이 생기면 그 안건은 이미 `waiting`에 있어 3이다.)

텍스트 출력 주요 줄: `멀티시그`, `가드 설정`, `기준 시각 <unix> (<출처>)`, `정책 권한자`, `증명자`, `정책 지연 N초, 탈출 대기 N초, 상한 N lamports / N초, 새 주소 상한 N lamports`, 대기 중 정책(적용 가능 시각, 남은 초, "내가 건 것이 아니면 cancel_policy 또는 강화로 지우세요"), `탈출 요청`, 실행 대기 안건(`#i vault|config 판정(사유이름), hold_until …, 취소 요청 있음|없음, 등록 …`), "execute에서 막힌 사유는 계정에 남지 않고 가드 이벤트(GuardVerdict)에만 남아요.", 해석 못 한 검토 기록, 가드 검토 전인 승인 안건, 상태별 검토 수, "읽기만 했어요. 서명하거나 거래를 보내지 않아요."

`kova watch --json` 키 전체:

| 키 | 타입 |
|---|---|
| `rpc_host` | 문자열 |
| `multisig`, `guard_config` | 문자열 |
| `now` | 수, `now_source` 문자열("클러스터 블록 시각" 또는 "이 PC 시각") |
| `policy_authority`, `attester` | 문자열 |
| `policy` | `{delay_secs, exit_delay_secs, cap_lamports, cap_window_secs, new_dest_cap_lamports, m_config}` |
| `pending_policy` | null 또는 `{apply_from, delay_secs, exit_delay_secs, cap_lamports}` |
| `exit_ready_at` | null 또는 수 |
| `waiting` | 배열 `{index, status, kind(수), verdict(이름), reason(수), reason_name, hold_until(수 또는 null, Hold일 때만), cancel_requested, rotation_receipt}` |
| `waiting[].rotation_receipt` | null(사유 29 아님), `{status: "registered", expires_at, expired}`, `{status: "missing"}`, `{status: "unknown"}` |
| `reviewed_by_status` | 배열 `{status, count}` |
| `needs_attention` | 불리언 |
| `complete` | 불리언(`unreadable`과 `receipt_unknown`이 모두 비었을 때 참) |
| `unreadable_records` | 배열 `{index, len}` |
| `approved_unreviewed` | 수 배열 |
| `unreadable_receipts` | 수 배열 |

- 비용 [사실]: 안건 n개면 호출 ⌈2n/100⌉번(+ 사유 29 안건 k개면 ⌈k/100⌉번). 모의 RPC(로컬, 디버그 빌드)에서 안건 3,000개는 호출 60번, 약 0.95초(`watch_cost_grows_with_the_proposal_count`). [추정] 실제 RPC는 왕복 시간이 더해져 몇 초에서 수십 초. 증분 조회는 없다.
- 12-13 출금 주소록: 기다리는 항목이 주소 등록이면 텍스트에 "출금 주소 {주소} 등록(주소록)"으로 보이고(줄 이름 "등록 프로토콜 또는 출금 주소"), JSON `pending_protocol`에 `destination`(주소 문자열)이 붙는다. 프로토콜 등록이면 `destination`은 null이다(`cli/src/watch.rs`).
- 계정 레이아웃은 `kova_rules::guard_state`가 읽는다. 지금 코드의 레이아웃(설정 1,842, 기록 133, 등록 48바이트)만 읽는다. [사실] devnet 74kJ…의 예전 멀티시그 `4Q2t…aWv8`은 설정 계정이 1,121바이트(12-03 수정 전 빌드)라 "다른 빌드의 레이아웃"으로 끝났다.

### 8.7 환경 변수

| 이름 | 쓰는 곳 | 뜻 |
|---|---|---|
| `KOVA_RPC_URL` | CLI `score`, `watch`, `web` | RPC 주소(비어 있으면 무시) |
| `KOVA_RPC_TIMEOUT_SECS` | CLI RPC | 요청당 시간 제한(초, 0보다 큰 정수). 기본 60 |
| `KOVA_AI_KEY` | CLI `--trace` | 있어도 "AI 연결은 아직 구현 전"으로 건너뜀 |
| `KOVA_DEV` | 하니스 | `1`이면 개발 모드 실행(바닥 10초, 120초). 배포된 바이너리와 다르면 실행 거부(종료 4) |
| `KOVA_PROD_ID` | 하니스 | `1`이면 둘째 프로그램(AQvb…). `KOVA_DEV=1`과 같이 쓰면 거부 |
| `KOVA_RUN_DATE` | 하니스, `devnet.sh` | 보고서 파일 이름의 날짜 |
| `KOVA_DEVNET_RPC` | 하니스, `devnet.sh` | devnet RPC(기본 `https://api.devnet.solana.com`) |
| `KOVA_ROTATION_PROGRAM` | 하니스 `devnet-rotation` | 업그레이드 권한이 지불자인 대상 프로그램 |
| `KOVA_ATTACKS_ONLY` | 하니스 `devnet-attacks` | 돌릴 공격 장면 이름(쉼표) |
| `KOVA_DEVNET_LONG_WAIT` | 하니스 | `1`이면 devnet에서 1시간 넘는 대기를 2시간까지 실제로 기다림(아니면 건너뛰고 보고서에 적음) |
| `KOVA_MAINNET_RPC` | `harness/src/bin/mainnet_sample.rs` | 메인넷 표본 수집 RPC |
| `KOVA_EXAMPLES_DIR` | wasm 테스트 `dump_examples_for_docs` | 예시 출력 저장 폴더(없으면 아무것도 안 함) |

### 8.8 RPC 동작 (`cli/src/rpc.rs`)

| 항목 | 동작 |
|---|---|
| 클라이언트 | `ureq` =2.12.1, User-Agent `kova-cli/0.1`, 요청당 시간 제한 `KOVA_RPC_TIMEOUT_SECS`(기본 60초) |
| 요청 | JSON-RPC 2.0, `encoding: base64`, `commitment: confirmed` |
| 429 재시도 | 429면 1.5초, 3초, 6초 쉬고 다시(최대 4번 시도). 그래도 429면 "RPC 요청 한도 초과(429). --rpc 또는 KOVA_RPC_URL로 전용 RPC를 지정하세요" |
| 다른 HTTP 오류 | `HTTP <코드>: <본문 앞 200자>` |
| 연결 실패, 시간 초과 | `연결 실패: …` |
| JSON-RPC 오류 객체 | `RPC 오류: <message>` |
| 쓰는 메서드 | `getAccountInfo`, `getMultipleAccounts`(100개씩, 개수가 다르면 오류), `getProgramAccounts`(필터, dataSlice), `getSlot`, `getBlockTime` |
| 호스트 표시 | `display_host`: `://` 뒤에서 첫 `/`나 `?` 앞까지만. API 키가 경로나 쿼리에 있어도 출력에 나오지 않음(테스트 `api_key_in_rpc_url_is_not_printed`) |
| 쓰기 | 없음. 공개 체인 데이터만 읽음 |

### 8.9 `kova web`의 RPC 중계 규칙 (`cli/src/web.rs`)

| 규칙 | 값 |
|---|---|
| 바인드 | `127.0.0.1:<port>`만(기본 8765). 같은 PC에서만 접속(테스트 `web_listens_on_loopback_only`) |
| 정적 파일 | `GET /`, `/index.html`, `/app.js`, `/kova.js`, `/kova.wasm`. 바이너리에 `include_bytes!`로 들어 있음. `Cache-Control: no-store` |
| 중계 | `POST /rpc` |
| 허용 메서드 | `getAccountInfo`, `getProgramAccounts` 두 개만. 그 밖은 403 "이 중계는 읽기 메서드 getAccountInfo, getProgramAccounts만 전달해요" |
| 요청 본문 | 64 KiB까지(넘으면 413) |
| JSON 오류 | 400 |
| 상류 연결 실패 | 502 |
| 상류 응답 | 상태 코드 그대로, 본문은 256 MiB까지 읽어 전달 |
| 상류 시간 제한 | 60초 |
| 그 밖 경로 | 404 |
| API 키 | 서버 쪽(`--rpc` 또는 `KOVA_RPC_URL`)에만 있고 화면으로 나가지 않음. 시작 줄에 호스트만 출력 |

- 왜 중계가 필요한가 [사실]: 메인넷 공개 RPC는 브라우저 출처의 요청을 403으로 거부하고, 전용 RPC 주소에는 보통 API 키가 들어 있어 웹 페이지에 두면 안 된다(`web.rs` 머리말).
- `getMultipleAccounts`를 허용하지 않아 `kova watch`는 웹에 넣지 않았다.

### 8.10 실제 체인 실측

#### 2026-12-13 개발 세션 (devnet 공개 RPC, 읽기만, 점수 체계 v2)

12-13 03:48에 빌드한 `target/release/kova.exe`(가드 자동 확인과 가드 모듈 조건 포함)로 `kova score <멀티시그> --rpc devnet --json`. 서명이나 거래 전송은 없다.

| 멀티시그 | 읽은 가드 | 점수 | 최저 점수 | 규칙별 상태 | 설치 판정, 종료 코드 |
|---|---|---|---|---|---|
| `2xCvPptV5oHXCUEPerHeHfY669b34k2hjwGeNRaRwoUp` | AQvb…, 레이아웃 3 | 100 | 50 | 감점 0, 통과 6, 가드가 막음 3(S-TL0, S-NONCE-EXT, S-NONCE-MEM), 확인 못 함 3(S-ADMIN-KEY, S-TOKEN-DELEGATE, S-TOKEN-CLOSE), 해당 없음 1 | installed, 0 |
| `G8kvq9gLedMT5RXNB3fbsKcHiyseLRhiVDetz2g6HARp`(12-13 장면) | AQvb…, 레이아웃 3 | 100 | 50 | 위와 같음 | installed, 0 |
| `ChRwf63tHmYkkK4bCEno2FNmDapTHJ6mxEvW8x9Q49cG` | 74kJ…, 빌드 D | 60 | 0 | 감점 2(S-TL0 20, S-NOGUARD 20), 통과 5, 확인 못 함 5, 해당 없음 1 | unknown, 2 |
| `AsfmmAJsYScL1ZrgQFGoPT3AUCc3LSAbej36Uk7gd68W` | AQvb…, 빌드 D | 40 | 0 | 감점 3(S-TL0, S-NOGUARD, S-UPG-KEY 각 20), 통과 4, 확인 못 함 5, 해당 없음 1 | unknown, 2 |

- 레이아웃 3 가드 두 곳의 `guard_protection_line`: "가드 모듈 M-CONFIG 켜짐, M-AUTH 켜짐, M-PROOF 켜짐, M-CAP 켜짐. 탈출 요청 없음".
- 빌드 D 가드는 모듈을 읽지 않아 가드가 막음을 인정하지 않고, S-NOGUARD 감점도 그대로 둔다. 같은 `ChRw…`가 12-05(v1)에는 80점이었다.
- 공개 devnet RPC가 토큰 프로그램 전체 조회를 막아 토큰 두 규칙이 확인 못 함이 됐다.
- `Asfm…`는 AQvb… 가드지만 설정 계정이 빌드 D 형식이다. "AQvb…이면 레이아웃 3"은 계정마다 성립하지 않는다.

#### 2026-12-05 본부 실행 (공개 RPC, 읽기만, 옛 점수 체계 v1)

실행 파일은 12-04 15:49에 빌드한 `kova`(커밋 `b26e4b7`). 원본 출력은 저장소 밖 기록에 있다. 서명이나 거래 전송은 없다.

메인넷 14개(`kova score --json`, 12-03 V3a 대조와 같은 대상, `docs/research/10-v3a-mainnet-compare-2026-12-03.json`):

| 멀티시그 | 구성 | time_lock | 점수(v1) | v2 계산 [추정] | 발견 규칙 | 설치 판정 이유 | 초 |
|---|---|---|---|---|---|---|---|
| `7mwF…` | 2-of-3 | 0 | 60 | 60 | S-TL0, S-NOGUARD | not_structure_b, not_fresh | 18.2 |
| `2Pby…` | 2-of-6 | 0 | 50 | 50 | S-TL0, S-NOGUARD, S-LOW-TH | not_structure_b, not_fresh | 22.2 |
| `2sap…` | 3-of-5 | 0 | 60 | 60 | S-TL0, S-NOGUARD | not_structure_b, not_fresh | 16.5 |
| `5BBJ…` | 2-of-3 | 0 | 30 | 20 | S-SPEND(2건), S-TL0, S-NOGUARD | critical, not_structure_b, not_fresh | 19.1 |
| `5qpr…` | 2-of-3 | 0 | 30 | 20 | S-SPEND(2건), S-TL0, S-NOGUARD | critical, not_structure_b, not_fresh | 13.9 |
| `61Uu…` | 2-of-3 | 0 | 30 | 20 | S-SPEND, S-TL0, S-NOGUARD | critical, not_structure_b, not_fresh | 29.5 |
| `8N3T…` | 3-of-6 | 0 | 10 | 0 | S-SPEND(3건), S-TL0, S-NOGUARD, S-LOW-TH, S-UPG-KEY | critical, not_structure_b, not_fresh | 73.8 |
| `Be4e…` | 2-of-3 | 0 | 60 | 60 | S-TL0, S-NOGUARD | not_structure_b, not_fresh | 12.2 |
| `CiE7…` | 1-of-1 | 300 | 40 | 30 | S-SPEND, S-NOGUARD, S-LOW-TH | critical, not_structure_b, not_fresh | 3.0 |
| `HpGr…` | 2-of-4 | 0 | 20 | 10 | S-SPEND(2건), S-TL0, S-NOGUARD, S-LOW-TH | critical, not_structure_b, not_fresh | 19.6 |
| `Hqz3…` | 2-of-5 | 0 | 20 | 10 | S-SPEND, S-TL0, S-NOGUARD, S-LOW-TH | critical, not_structure_b, not_fresh | 23.1 |
| `2kEz…` | 1-of-1 | 0 | 50 | 50 | S-TL0, S-NOGUARD, S-LOW-TH | not_structure_b | 4.3 |
| `2ypD…` | 1-of-1 | 0 | 50 | 50 | S-TL0, S-NOGUARD, S-LOW-TH | not_structure_b | 8.6 |
| `36Ej…` | 1-of-1 | 0 | 50 | 50 | S-TL0, S-NOGUARD, S-LOW-TH | not_structure_b | 9.5 |

- 14개 모두 정상 종료(오류 0), 종료 코드 모두 2(`blocked`). 모두 가드 멤버가 없는 일반 멀티시그라 `not_structure_b`, 안건이 있는 11개는 `not_fresh`, 지출 한도가 있는 7개는 `critical`도 함께.
- 점수 분포(v1): 60점 3개, 50점 4개, 40점 1개, 30점 3개, 20점 2개, 10점 1개. 걸린 시간 3~74초.
- [추정] v2 계산 열은 같은 발견 항목에 v2 감점과 치명 상한을 적용한 값이다. 다시 실행하지 않았고 최저 점수는 계산하지 않았다. 분포는 60점 3개, 50점 4개, 30점 1개, 20점 3개, 10점 2개, 0점 1개다.
- 이 표는 그 멀티시그들이 사고에 노출됐다는 뜻이 아니다. 설정이 어떤 기법에 열려 있는지와 이 계정에 가드를 바로 달 수 있는지만 말한다.

devnet 장면 멀티시그 5개:

| 멀티시그 | `kova score` | `kova watch` | 메모 |
|---|---|---|---|
| `A5KZ…`(장면 1~12) | 종료 2, 50점, 설치 불가 | 종료 3, 실행 대기 #6, #9 | 장면 12에서 탈출해 고객 1-of-1만 남음. 가드 설정 계정은 남아 watch가 읽음 |
| `3fab…` | 종료 2, 50점 | 종료 0, 기다리는 것 없음 | 가드 멤버 없음 |
| `ChRw…` | 종료 0, 80점(v1), 설치됨 | 종료 3, 실행 대기 #7 | 정책 권한자는 멤버, 증명자는 멤버 아님(독립 증명자)으로 표시 |
| `EsRi…` | 종료 0, 설치됨 | 종료 3, 실행 대기 #2 | |
| `Fe5u…` | 종료 0, 설치됨 | 종료 3, 실행 대기 #8 | |

- score의 0/2와 watch의 0/3이 실제 devnet 계정에서 문서대로 나왔다.
- watch의 "실행 대기"는 review에서 Allow였지만 execute에서 막힌 안건(예: Binance형 장면)이다.
- 이 실측 때는 devnet에 12-04 추가분 빌드가 없어 사유 29 등록 표시를 확인하지 못했다.

#### 2026-12-05~07 개발 세션 (devnet 공개 RPC, 읽기만, `docs/research/12-devnet-build-d-2026-12-05.md` 6장)

| 대상 | 결과 |
|---|---|
| 74kJ…, 멀티시그 `ETfyPqhhS21wt7UD9WTJeZ61XipNNP82j3NYgL8EXp2j`(장면 30) | `#4 vault Hold(RotationApprovalRequired), hold_until 1796479516 (지남), 취소 요청 없음, 등록 있음(만료 1797084307, 604751초 남음)`, `#5 … 등록 없음: 대기가 끝나도 실행 안 됨`. 상태별 Executed 2, Rejected 1, Approved 2. 종료 3 |
| AQvb…, 멀티시그 `3nYtyGR8CzsDbNwxj1XkbMtx2AWPpLraHSFnqh4iKEY6`(장면 11, `--guard-program AQvb…`) | 정책 지연 60초, 탈출 대기 86400초, 상한 500000000 lamports / 3600초, 새 주소 상한 150000000 lamports. "탈출 요청 있음: 탈출 가능 시각 1796566306 (86115초 남음)". 실행 대기 #6, #9(장면 6 Binance형, 장면 9 상한) Allow(None). 종료 3 |

#### 2026-12-01 (이전 기록, 12-04 점수 정리 전)

- 메인넷 2-of-3, 3-of-5(둘 다 time_lock 0): 둘 다 60/100, S-TL0과 S-NOGUARD, 약 1.6초.
- stake offset 44 필터는 stake 계정 `AKFazo…w2Xa`로, ProgramData offset 12 필터는 Drift 프로그램 권한자로 맞는지 확인했다.
- vault 주소를 넣으면 안내와 함께 종료 코드 1.

### 8.11 CLI 테스트 (`cli/tests/cli.rs`, 39개)

모의 JSON-RPC 서버를 띄워 실제 체인 대신 쓴다. 테스트 이름:

`no_args_prints_usage`, `unknown_command_prints_usage`, `rules_lists_all_13`, `score_without_address`, `score_bad_addresses`, `score_option_errors`, `account_missing`, `wallet_or_vault_address_gets_a_hint`, `other_program_account_rejected`, `squads_account_that_is_not_a_multisig`, `rpc_error_object`, `rpc_http_500_and_garbage`, `rpc_rate_limited_gives_up_with_advice`, `rpc_unreachable`, `rpc_timeout`, `partial_failure_is_never_shown_as_clean`, `values_match_the_account`, `threshold_boundaries`, `degenerate_multisig_does_not_crash`, `controlled_multisig_is_critical`, `spending_limit_and_token_delegate_are_found`, `api_key_in_rpc_url_is_not_printed`, `web_option_errors`, `web_serves_page_and_relays_only_reads`, `web_listens_on_loopback_only`, `watch_shows_waiting_hold_pending_policy_and_exit`, `watch_quiet_guard_exits_zero`, `watch_other_layout_and_missing_guard`, `spending_limit_failure_is_not_the_same_as_zero_found`, `proposals_already_made_block_a_direct_install`, `vault_balance_zero_missing_and_failed_stay_apart`, `guard_read_failure_is_not_shown_as_no_guard`, `installed_guard_shows_roles_membership_and_independent_attester`, `watch_unreadable_record_is_never_reported_as_quiet`, `watch_read_failure_is_an_error_not_quiet`, `watch_cost_grows_with_the_proposal_count`, `watch_shows_whether_a_rotation_hold_has_a_receipt`, `installed_guard_with_an_old_spending_limit_is_blocked`, `dump_examples_for_docs`.

- [사실] `installed_guard_with_an_old_spending_limit_is_blocked`: B-L4와 같은 모양(가드 설치됨, 안건 번호 0, 지출 한도 있음)을 모의 RPC로 만들면 S-SPEND, `blocked`, 종료 코드 2. [추정] 실제 체인의 B-L4 멀티시그에 CLI를 돌려 본 것은 아니다(장면은 LiteSVM이라 RPC가 없다).

### 8.12 `--trace` (`cli/src/trace.rs`)

- 자리만 있다. `provider_from_env()`가 늘 None을 돌려준다. 대상 프로그램이 없으면 "추적할 프로그램이 없어요", `KOVA_AI_KEY`가 있으면 "AI 연결은 아직 구현 전", 없으면 "KOVA_AI_KEY가 없어 건너뛰어요".
- 원칙(코드 주석과 `docs/cli.md`): 참고용, 점수와 가드 판정에 반영하지 않음. 공개 온체인 데이터와 검증된 소스나 IDL만 보냄. 가져온 소스는 빌드하거나 실행하지 않음. 결과에는 근거 코드 위치를 붙임.
- 코드 주석은 Anthropic API(Claude) 구현을 예정된 기본값으로 적는다. 구현은 없다.

### 8.13 `kova dest` (출금 주소록, 12-13, `cli/src/ops.rs` `dest`)

```bash
kova dest <멀티시그> --guard-program <ID> --keypair <정책 권한자 키 파일> --address <주소> [--yes]   # 등록 요청
kova dest <멀티시그> --guard-program <ID> --keypair <수수료 낼 아무 키 파일> --apply [--yes]          # 대기 뒤 적용
kova dest <멀티시그> --guard-program <ID> --keypair <정책 권한자 키 파일> --cancel [--yes]            # 대기 중 취소
```

| 옵션 | 뜻 |
|---|---|
| `<멀티시그>` | 바깥 멀티시그 주소(첫 위치 인자, 필수) |
| `--guard-program <ID>` | 가드 프로그램 ID(필수, 자동으로 찾지 않음) |
| `--keypair <파일>` | Solana CLI 형식 키 파일(필수). 등록과 취소는 정책 권한자 키, 적용은 수수료를 낼 아무 키. 키 내용은 출력하지 않는다 |
| `--address <주소>` | 등록할 출금 주소. `--apply`, `--cancel`과 함께 쓸 수 없다 |
| `--apply` | 기다리는 주소 등록을 적용 |
| `--cancel` | 기다리는 주소 등록을 취소 |
| `--yes` | 실제로 보냄. 없으면 보낼 내용만 출력하고 "보내지 않았어요"로 끝낸다 |
| `--rpc <URL>` | 기본은 환경 변수 `KOVA_SIGNING_RPC_URL`, 없으면 `https://api.devnet.solana.com`. genesis hash가 메인넷이면 거부 |

동작 [사실] (코드 읽기):

1. 가드 설정 계정 `["guard", 멀티시그]`을 읽는다. 없으면 "이 가드 프로그램으로 설치되지 않았어요", 소유자가 가드가 아니면 오류.
2. `--address`: 키가 설정의 정책 권한자가 아니면 보내기 전에 멈춘다. 새 주소 상한이 0보다 크면 "0이어야 등록한 주소로만 출금돼요(주소록). 0으로 낮추는 것은 강화라 바로 적용돼요"라는 참고를 출력한다. 대기 시간을 `max(정책 지연, 탈출 대기, 운영 바닥 86,400초)`로 계산해 보여 준다(개발 모드 빌드는 더 짧다고 적음). `propose_change(3, 주소)`를 보낸다. 계정은 정책 권한자(서명), 설정(w).
3. `--apply`: 기다리는 항목이 주소 등록(`KOVADEST`, 종류 255)이 아니면 "대기 중인 출금 주소 등록이 없어요". 클러스터 시각(못 읽으면 이 PC 시각)이 적용 가능 시각 전이면 남은 초를 알리고 보내지 않는다. `apply_change(3)`을 보낸다. 계정은 설정(w), 장부(w).
4. `--cancel`: 기다리는 주소 등록이 없으면 멈춘다. `cancel_change(3)`을 보낸다. 계정은 정책 권한자(서명), 설정(w). 정책 권한자가 아닌 키면 CLI가 미리 막지 않고 가드가 거부한다.
5. 셋 중 하나만 받는다. 둘 이상이거나 하나도 없으면 "하나만 고르세요" 오류.
6. 보낸 뒤 결과를 "주소록: 성공" 또는 "실패 …"로, 거래 링크와 CU, 수수료와 함께 출력한다. 실패면 종료 코드 1.

- [사실] devnet `2xCv…`에서 보내지 않는 경로만 확인했다. 실제 등록, 대기 중 거부, 취소, 장부 없는 적용 거부, 적용, 지급은 하니스 장면 D1, D2가 같은 가드 명령으로 확인했다(0.8.5). 모의 RPC 자동 테스트는 이 명령에 없다.
- [사실] `install`, `crank`와 달리 가드 바이너리의 레이아웃 3 표시를 따로 확인하지 않는다. 설정 계정을 레이아웃 3 형식으로 읽지 못하면 "가드 설정을 읽지 못했어요"로 끝난다.
- [사실] 주소록을 켜는 명령은 따로 없다. `kova install --new-dest-cap 0`으로 설치할 때 정해야 한다(코드상 받는 값이고, CLI로 0을 넣어 설치해 본 기록은 없다). 설치 뒤 새 주소 상한을 바꾸는 정책 변경 명령은 CLI에 없다.

---

## 9. 웹과 wasm

### 9.1 구성

| 파일 | 내용 | 크기(바이트) |
|---|---|---|
| `web/index.html` | 화면(한 화면 한 섹션) | 71,006 |
| `web/app.js` | 화면 동작 | 65,982 |
| `web/kova.js` | RPC 조회, wasm 로더, 정책과 대조 도우미 | 25,787 |
| `web/kova.wasm` | `crates/kova_wasm`(=`kova_rules`) 빌드 | 96,839 |

- `kova web`이 네 파일을 바이너리에 담아 127.0.0.1에서 연다(8.9).
- 화면의 판정은 모두 wasm 안의 `kova_rules`가 한다. 규칙 목록 표도 wasm의 `kova_rules()`에서 직접 읽는다.
- [사실] 12-05 기준 `web/` 아래 파일과 `cli/src/web.rs`는 웹 담당(Codex)이 고친다(개발 인계 기록). 이 문서는 웹을 고치지 않고 있는 것만 적는다.

### 9.2 화면 구성과 기능

메뉴: 설정 진단, 사고와 규칙, 가드 구조, 모듈 조립, 재현 기록, 위험과 한계, CLI, 규칙 목록.

| 섹션 | 있는 것 |
|---|---|
| 설정 진단 | 멀티시그 주소 입력, 붙여넣기, 진단하기와 중단, "멀티시그 주소가 뭔가요?"(멀티시그 주소, vault 주소, 내 지갑 주소의 차이와 Squads 앱에서 찾는 방법), 가상 예시, 조회 설정(금고 번호 0~255 쉼표 구분, RPC 주소: 비워 두면 `kova web`이 대신 읽음, 주소는 저장하지 않음). 결과: 점수(숫자만), 최저 점수, 설치 판정과 이유, 발견 항목, 규칙별 근거(감점, 통과, 가드가 막음, 확인 못 함, 해당 없음), 확인 범위, 가드가 설치됐으면 정책 권한자와 증명자와 멤버 여부. "주소만 읽고, 서명이나 지갑 연결은 요청하지 않습니다" |
| 사고와 규칙 | 분석 → 규칙 → 점검 → 적용(Observe로 켜고 Enforce로) 흐름. 사건 카드: Kiln(2025-09), Step(2026-01), Drift(2026-04), "바이낸스형 지급"(devnet 장면 6, 솔라나로 옮긴 재현), Owner 변경 피싱(기법), BadgerDAO(2021-12, EVM), 주소 오염(기법). 카드마다 관련 규칙 ID와 모듈 |
| 가드 구조 | 구조 B 그림(고객 멤버, 정책 권한자, 증명자, 가드, Squads vault), 판정 기록의 해시 체인 입력 항목(이전 해시, 순번, 안건 번호, 단계, 판정, 사유, 슬롯), 설치 전 확인(지출 한도 0건을 `kova score`로), 안건 하나의 처리 흐름, 7개 모듈 묶음(권한 변경 M-AUTH, M-OWNER, M-CONFIG / 지급 M-PROOF, M-CAP, M-LOOKALIKE / 토큰 M-TOKEN), 지급 실행 조건(증명 면제) |
| 모듈 조립 | 아래 9.3 |
| 재현 기록 | devnet 장면 수치, 거래 링크(증명 없는 지급이 막힌 거래 등) |
| 위험과 한계 | Q&A 8개(서명을 안 해 주면, 돈을 빼 가면, 코드가 바뀌면, 버그로 멈추면, 증명자가 멈추면, 정책 권한이 털리면, 오탐, 회사가 사라지면), 나갈 길(두 단계 취소, 가드 탈출), 남은 한계(L1, B-L1, B-L4, 미등록 프로그램, 늦춤 동안의 대응) |
| CLI | `kova score`, `--json`, `KOVA_RPC_URL`, 종료 코드, `kova watch`, `kova web`, `kova rules`, `--trace`(예약 옵션, 구현 전) |
| 규칙 목록 | wasm에서 읽은 13개 규칙 표, 진단하는 것과 하지 않는 것, 설치하면 늘어나는 것 |

- 점수 표시 [사실] (`web/app.js`, 12-13 작업 트리): 점수는 숫자만 보인다. 글자 등급은 덱의 막는 범위 "1~5등급"과 겹쳐 쓰지 않는다(12-13 사용자 결정). 12-12까지의 화면은 양호 80 이상, 주의 50 이상, 그 아래 위험으로 나눴다.
- [주의] 재현 기록 섹션의 숫자는 12-03 빌드 C의 기록이다("2026년 12월 3일 개발 모드(대기 단축)에서 25개 장면의 180개 검증 단계", `web/index.html` 643행). 같은 섹션은 장면 22~25의 빌드 `3346d65c5ec78534`를 "탈출 권한 분리까지 반영한 빌드"라고 쓰지만(659행), `docs/explainer.md` 7.1(426행)은 같은 해시를 "증명 면제 전" 빌드로 적는다. 위험과 한계 섹션은 "실제 24시간 대기는 수정 전 devnet 빌드에서 확인"이라고 쓰지만(686행), 지금 코드(빌드 D)도 12-07에 운영 바닥으로 실제 24시간 탈출 6/6을 확인했다(11.4). 빌드 D 기록은 웹에 아직 없다.
- [주의] `web/app.js` 694행의 M-AUTH 설명은 "stake, 업그레이드, 관리자, 멤버 권한 변경"을 나열하지만, 코드에서 멤버 변경은 M-CONFIG(`config.rs`)가 다룬다.

### 9.3 모듈 조립과 정책 초안 (화면 안에서만, 체인에 쓰지 않음)

- 모듈 7개 카드마다 끄기, 기록만, 차단 버튼과 파라미터(`kova_rules::decide::Policy`를 따라 만듦):

| 모듈 | 화면 파라미터 |
|---|---|
| M-AUTH | 대응: 거부(0), 대기 후 실행(1), 사전 등록한 프로그램 권한 교체만(2) |
| M-OWNER | 없음 |
| M-CONFIG | 최소 time_lock(초, 0~4294967295) |
| M-PROOF | 증명 기준(SOL) |
| M-CAP | 한도(SOL), 한도 집계 시간(초, 1 이상), 새 주소 한도(SOL) |
| M-TOKEN | 없음 |
| M-LOOKALIKE | 없음 |
| 공통 | 대기(Hold) 시간(초, 최소 60), 가드 제거 대기(시간, 최소 24) |

- 시작점 3개: "모든 모듈 적용"(데모 정책과 같음), "먼저 관찰만"(모든 모듈 1), "핫월렛 출금 중심"(M-AUTH, M-OWNER 기록만, 증명 기준 10 SOL, 한도 200 SOL, 새 주소 한도 20 SOL).
- 입력한 소수는 정수 lamports나 초로 정확히 바꾼 뒤에만 반영한다(`policyValue`, BigInt 사용).
- "고객별 정책 초안" 4종(`kova.js` `customerPolicy`). 모두 먼저 "허위 청구" 보완(M-PROOF 차단, 증명 기준 0)을 적용한 뒤:

| 고객 유형 | 권한 대응 |
|---|---|
| 보조금 DAO | 기존 대응 유지, 대기 60분 이상 |
| 검증인 운영사 | 기존 대응 유지, 대기 240분 이상 |
| 게임 스튜디오 | 권한 변경 거부(`auth_response` 0) |
| 지급 대행사 | 대기 60분 이상 후 `auth_response` 2(등록한 권한 교체만) |

- 대기 분은 1분 이상이고 가드 제거 대기 이하여야 한다(`applyIncidentControl`).
- "각 선택은 아래 정책 초안을 바꿉니다. 체인에 적용하려면 정책 권한자의 별도 설정 거래가 필요합니다." 화면은 서명하거나 거래를 보내지 않는다.
- [주의] 화면의 "기존 거래처의 허위 청구" 카드는 "1년 모의 운영에서는 기존 거래처로 보낸 허위 정산 4건이 통과했습니다"라고 쓴다. 이 수치의 근거는 커밋되지 않은 작업 폴더(`target/ui-review-20261204/customer-year/`)에 있는 자료로 보이며 [추정], 이 백서는 그 수치를 쓰지 않는다.

### 9.4 청구 대조와 정기 지급 대조 (브라우저 안에서만)

| 기능 | 함수 | 하는 일 |
|---|---|---|
| 모든 양수 SOL 지급에 증명 요구 | `applyIncidentControl(…, "invoice")` | 초안을 `m_proof = 2`, `proof_threshold = 0`으로. 정상 소액 지급도 증명자 서명을 기다리게 됨 |
| 서명 전 청구 원장 대조 | `reconcileInvoice` | 지급 요청 JSON(`invoice_id`, `multisig`, `recipient`, `lamports` 문자열)과 원장 배열을 비교. 같은 금고에 같은 청구 번호가 정확히 1개, 상태 `approved`, 수신 주소와 금액 일치일 때만 "대조 일치". 아니면 "증명 보류"와 이유 |
| 월별 정기 지급 대조 | `reviewPaymentMonth` | 한 금고의 한 달치 목록(각 행 `pay_date` YYYY-MM-DD, 고유 청구 번호)을 원장과 대조. 지급일 불일치, 원장에 있는데 목록에서 빠진 회차도 실패 |
| 검토 목록 저장 | `localStorage` | "같은 기기를 쓰는 사람이 목록을 열 수 있습니다" 경고와 함께 저장, 불러오기, 지우기 |
| 오늘 지급 회차 확인 | `matchScheduledPayment` | 저장한 목록과 최신 원장으로 오늘(KST 날짜) 회차 하나를 확인 |

- 화면은 원장을 갱신하거나 서명하지 않는다. 대조는 증명자가 서명 전에 쓰는 보조 도구로 설계됐다(화면 문구).

### 9.5 권한 교체 대조와 등록 명령 조립

| 기능 | 함수 | 하는 일 |
|---|---|---|
| 오늘 승인된 변경과 대조 | `matchRotation` | 교체 내용(`multisig`, `program`, `current_authority`, `new_authority`, `change_id`)과 별도 승인 변경표를 비교. 같은 금고와 변경 번호가 정확히 1개, `status = approved`, `review_date`가 오늘(KST), 네 키 일치 |
| 서명 전 등록 명령 만들기 | `rotationRegistration` | 대조가 맞고 `guard_program`, `policy_authority`, `tx_index`(문자열 u64), `expires_at`(현재보다 뒤의 정수)이 맞으면 서명하지 않은 Anchor 명령 JSON을 만든다 |

`rotationRegistration` 출력:

| 필드 | 값 |
|---|---|
| `programId` | 가드 프로그램 |
| `keys` | `[policy_authority (S, W), GuardConfig PDA ["guard", multisig], Squads 거래 PDA ["multisig", multisig, "transaction", tx_index LE], 등록 PDA ["rotation", config, tx_index LE] (W), System 프로그램]` |
| `dataBase64` | `sha256("global:register_rotation")[..8]` + `tx_index` u64 LE + `program` + `current_authority` + `new_authority` + `expires_at` i64 LE |
| `executeRemainingAccount` | 등록 PDA(서명 아님, 읽기). 실행자가 가드 `execute` 계정 목록 맨 뒤에 붙임 |

- 화면 문구: "진단 결과에서 정책 권한자에 '멤버 아님'이 표시되는지 확인하세요. 등록 키는 고객과 다른 담당자가 관리해야 합니다. 가드는 이 분리를 강제하지 않습니다."

### 9.6 wasm 내보내기 (`crates/kova_wasm/src/lib.rs`)

wasm-bindgen 없이 평범한 함수로 내보낸다. 메모리 규약: JS가 `kova_alloc(n)`으로 받은 자리에 입력을 쓰고 `(ptr, len)`으로 부른다. 출력은 `[u32 LE 길이][바이트]`를 가리키는 포인터다. JS가 `kova_free(ptr, len)`으로 둘 다 푼다(출력 길이는 4바이트 머리 포함).

| 함수 | 입력 | 출력 |
|---|---|---|
| `kova_alloc(len) -> *mut u8` | 크기 | 포인터 |
| `kova_free(ptr, cap)` | 포인터, 크기 | 없음 |
| `kova_pda(ptr, len)` | `[32 프로그램][u8 n]{[u8 len][seed]}×n` | `[32 주소][u8 bump]`(형식 오류면 빈 출력) |
| `kova_on_curve(ptr) -> u32` | 32바이트 키 | 1 = 곡선 위(단일 키), 0 = PDA |
| `kova_score(ptr, len)` | 아래 | JSON |
| `kova_rules()` | 없음 | 규칙 13개 JSON 배열 `{id, technique, why, input, incidents, severity, weight, closed_by}`. `weight`는 v2 감점(40, 20, 10) |

`kova_score` 입력 (모두 LE):

| 순서 | 필드 |
|---|---|
| 1 | `[u32 n][n바이트 멀티시그 계정 데이터]` |
| 2 | `[u8 has_guard][32 가드 서명자 키]` |
| 3 | `[u32 m]{[u8 destinations_empty]}×m` (spending limit) |
| 4 | `[u32 stake_single_key][u8 upgrade_single_key][u8 admin_single_key][u8 hot_wallet_no_proof]` |
| 5 (선택) | `[u32 token_delegated][u32 token_close_other]` |
| 6 (선택, 12-04) | `[u8 1][u8 guard_seen][u8 spending_limit_lookup][32 가드 서명자]`. `guard_seen`: 0 not_member, 1 config_missing, 2 installed, 3 unknown. `spending_limit_lookup`: 0 checked, 1 failed. 첫 바이트가 없거나 0이면 설치 판정 없음 |
| 7 (선택, 12-13) | `[u32 확인 못 함 마스크][u32 해당 없음 마스크]`. 비트 i = `RULES[i]`. 설치 블록이나 그 자리의 0 바이트 뒤 |
| 8 (선택, 12-13) | `[u32 n][n바이트 가드 설정 계정 데이터]`. n이 0이거나 없으면 모듈을 모르는 것으로 보고, 설치된 가드도 아무 규칙을 막지 않음 |

`kova_score` 출력 JSON: `{ok: true, multisig: {threshold, voters, time_lock, autonomous, config_authority, transaction_index, members: [{key, mask, single_key}]}, score, installable, findings: [{rule, severity, technique, detail, incidents, closed_by}]}`. 설치 블록이 있으면 `guard_status`, `critical_found`, `install_check`, `install_reasons: [{code, text}]`가 붙고 `installable`은 CLI와 같은 뜻(설치 판정이 ready나 installed)이 된다. 12-13부터 늘 `grade`, `grade_word`, `capped`, `partial`, `score_floor`, `checks[]`, `guard_line`(설치된 가드가 없으면 null)이 붙는다(화면은 `grade`를 쓰지 않음). 오류면 `{ok: false, error}`: "입력 형식 오류", "입력 형식 오류: has_guard와 guard_seen이 맞지 않아요"(`installed`인데 `has_guard`가 거짓이거나 그 반대, 또는 키가 다름), "Squads v4 멀티시그로 해석할 수 없어요: …".

### 9.7 CLI와 같은 판정을 보장하는 방법

- 같은 크레이트: 가드(SBF), CLI(네이티브), 웹(WASM)이 모두 `kova_rules`를 빌드해 쓴다. 파서, 스코어러, 구조 B 검사, 설치 판정이 같은 코드다.
- wasm 테스트 5개 [사실]:
  - `without_the_install_block_the_output_is_unchanged`: 설치 블록이 없으면 출력이 예전 `kova.js`가 읽던 것과 바이트 단위로 같다.
  - `spending_limit_lookup_failure_is_unknown_not_ready`: 같은 멀티시그, 지출 한도 "0건 확인"은 `ready`, "조회 실패"는 `unknown`.
  - `guard_read_failure_and_used_multisig_and_installed_guard`: 가드 조회 실패는 `unknown`(안건이 있어도 `not_fresh` 아님), 안건 41개면 `blocked`와 "6015(NotFresh)", 가드 멤버 없는 보통 멀티시그는 `not_structure_b`, 설치된 가드는 `installed`, 설치됐어도 지출 한도가 있으면 `blocked`.
  - `inconsistent_or_bad_install_blocks_are_refused`: 서로 맞지 않는 입력과 잘린 입력은 `ok: false`.
  - `dump_examples_for_docs`: 예시 출력 저장(`KOVA_EXAMPLES_DIR`가 있을 때만).
  - (12-13 추가) `score_v2_masks_grade_and_checks`: 토큰 두 규칙을 확인 못 함, 핫월렛을 해당 없음으로 넘기면 `partial`이 참이고 최저 점수가 내려간다. 마스크가 없으면 확인 못 함도 없다.
  - (12-13 추가) `guard_modules_decide_what_the_guard_closes`: 마스크 뒤 가드 설정 블록의 모듈 모드로 가드가 막음이 정해진다.
- [사실] 12-01에 Node에서 `web/kova.js`와 WASM으로 같은 멀티시그를 진단해 CLI와 점수, 발견 항목, vault PDA가 일치했다. 메인넷 `7mwF…TWLC`를 화면에서 진단한 결과도 CLI와 같았다(60/100, S-TL0, S-NOGUARD). 가상 예시 2-of-5는 30/100. 두 값은 v2에서도 같다(가상 예시는 19번 문서 6장, `7mwF…`는 같은 발견 항목으로 계산한 [추정]). 휴대폰 폭 375px에서 가로 스크롤 없음(`docs/cli.md` 웹 절).
- [추정] 12-04 이후 웹의 설치 판정 화면을 CLI와 같은 멀티시그로 다시 대조한 기록은 찾지 못했다.

---

## 10. 운영 절차

### 10.1 설치

[사실] `README.md` "설치 순서", `docs/explainer.md` 2.2.

| 단계 | 할 일 | 왜 |
|---|---|---|
| 1 | 바깥 멀티시그를 **새로** 만든다. 고객 멤버(권장: 고객의 기존 Squads 멀티시그 vault, Initiate + Vote), 가드 서명자 PDA `["signer", 바깥 멀티시그]`(Vote + Execute), 2-of-2, autonomous | 가드는 안건이 한 번도 없던 멀티시그에만 설치된다(6015). 서명자 PDA는 멀티시그 주소에서 미리 계산 |
| 2 | **`kova score <바깥 멀티시그>`를 돌린다(필수)**. S-SPEND가 하나라도 나오거나 지출 한도 조회가 실패하면 설치하지 않는다 | spending limit은 정족수와 time_lock을 건너뛴다. 가드는 체인에서 "하나도 없음"을 증명할 수 없다. 통제형에서 안건 없이 붙인 뒤 autonomous로 바꾼 경우(B-L4)는 안건 번호 0이라 가드가 설치된다 |
| 3 | 고객 멤버가 서명해 `initialize`. 고객 멤버가 안쪽 멀티시그 vault면 그 멀티시그의 안건으로 부른다. 정책은 바닥(60초, 24시간) 이상, 정책 지연 ≤ 탈출 대기(아니면 6001), `auth_response` 0~2(아니면 6019) | 남이 먼저 설치해 정책 권한자와 증명자를 차지하는 것(H1)을 막으려고 고객 서명이 필요 |
| 4 | 다시 `kova score`로 `installed`인지, 표시된 정책 권한자와 증명자가 내가 정한 키인지 확인. 다르면 다른 사람이 먼저 설치한 것이니 그 멀티시그를 쓰지 않는다 | 설치 선점 확인 |
| 5 | 자산과 권한(SOL, 토큰, stake withdrawer, 프로그램 업그레이드 권한, 등록할 프로토콜의 admin)을 바깥 vault로 옮긴다 | 보호 대상은 바깥 vault에 있는 것뿐 |
| 6 | 운영 중에는 `kova watch`로 대기 중 정책, 탈출 요청, Hold와 실행 전 안건을 본다 | 늦춤 항목의 감시 전제(12장 F5) |

- 권장 배치 [사실] (`docs/explainer.md` 8.5): 정책 권한은 KOVA가 아니라 고객의 기존 멀티시그에, 증명자는 고객 쪽 독립 담당자에게 둔다. KOVA가 증명자를 맡으면 증명이 필요한 지급을 KOVA가 멈출 수 있는 위치가 된다.
- 도입 비용 [사실]: 기존 멀티시그를 그대로 구조 B로 바꿔 쓸 수 없다. 새로 만들어 자산을 옮긴다.

### 10.2 일상 실행

1. 고객이 Squads에 안건을 만들고 승인 표를 던진다.
2. 누구나 `review(tx_index)`를 부른다(ALT를 쓰면 표 계정을 나머지 계정 맨 앞에).
3. 2-of-2면 가드 승인으로 Approved, 거부면 Rejected.
4. 누구나 `execute(tx_index, 증명)`를 부른다. 나머지 계정: ALT 표(있으면) → Squads 실행 계정들 → (사유 29면) 등록 계정. 증명이 필요하면 같은 거래에 증명자의 Ed25519 프리컴파일 명령을 넣는다.
5. 막혔으면 이벤트 `GuardVerdict`(stage 1)의 사유를 본다. 조건을 갖춘 뒤 다시 `execute`하거나, 거두려면 두 단계 취소.

- CU [사실]: 11-30 측정의 가장 큰 거래는 약 41k CU. 12-02 devnet 장면 기록의 가장 큰 단계는 89,812 CU(24번 등록 프로토콜 출금 execute). 새 주소 8곳 묶음 지급의 execute는 약 26.8만 CU로 기본 한도 20만을 넘어, 실행하는 쪽이 compute budget 명령으로 한도를 올려야 한다(장면 M7b). ALT 표 하나, 키 하나인 review는 3.4만~4.2만 CU, execute 약 7.2만 CU(`docs/explainer.md` 7.5).

### 10.3 정책 변경

| 바꾸는 것 | 절차 | 시간 |
|---|---|---|
| 강화(모든 항목이 같거나 엄하고 탈출 대기 그대로) | 정책 권한자 `set_policy` | 즉시. `PolicyTightened` |
| 완화(하나라도 느슨, 또는 탈출 대기 변경) | 정책 권한자 `set_policy` → 대기 → 누구나 `apply_policy` | 지금 `delay_secs` 뒤. `PolicyLoosenPending`(eta) |
| 대기 중 완화 취소 | 정책 권한자 `cancel_policy`, 또는 즉시 강화로 덮기 | 즉시 |

- 감시: `PolicyLoosenPending` 이벤트, `kova watch`의 "대기 중 정책 있음". 내가 건 것이 아니면 대기 안에 취소한다. 바닥 60초가 감시와 취소의 최소 시간이다(12장 F8).
- 정책 권한자를 바꾸는 명령은 없다(빌드 D. 레이아웃 3은 `propose_change`로 바꾼다, 0.6.2).
- 12-13: 새 주소 상한을 0으로 내리는 것(출금 주소록 켜기)은 강화라 즉시, 0에서 올리는 것(끄기)은 완화라 대기한다. 출금 주소 등록은 10.8.

### 10.4 두 단계 취소 (승인된 안건만)

막힌 execute는 안건을 Approved로 남긴다. 거두려면:

| 단계 | 누가 | 명령 | 조건 |
|---|---|---|---|
| 1 | 고객 멤버 | 가드 `request_cancel(tx_index)` | 안건 Approved(아니면 6007), 고객 멤버(아니면 6014) |
| 1' | 고객 멤버 | Squads `proposal_cancel`(자기 표) | Squads 규칙 |
| 2 | 누구나 | 가드 `cancel_proposal(tx_index)` | 1단계 요청이 있음(아니면 6017) |
| 결과 | | 취소 표가 정족수(2-of-2면 2)에 닿아 Cancelled. 그 뒤 execute는 6007 | |

- 단일 키 고객: 1, 1', 2를 한 거래에 넣을 수 있다(장면 M2).
- 안쪽 멀티시그 고객: 안쪽 안건 하나에 1'(자기 표)과 1을 넣어 실행하고, 2는 제3자가 부른다(장면 B-M2, devnet 12-07 44/44 포함).
- 왜 두 단계인가 [사실]: 한 명령이 고객 서명을 받고 바로 Squads를 부르면 안쪽 멀티시그 고객의 호출 순서가 Squads → 가드 → Squads가 되어 솔라나가 재진입으로 막는다(`ReentrancyNotAllowed`, 12-03 장면 B-M2 첫 실행).
- 다른 대응: 설정 안건 하나(예: 같은 값의 `SetTimeLock`)를 실행해 막힌 vault 안건을 stale로 만들면 가드가 사유 28로 막는다(장면 B-M2 뒤 단계).
- 늦춤 대응 장면 [사실] (로컬): D-M5-key, D-M5-inner(멤버 교체 대기 중 취소), D-V2-20-key, D-V2-20-inner(rent 수령자 대기 중 취소), D-M7a(새 주소 시간창 안에서 막힌 0.19 SOL 지급 취소) 모두 방어 유지.

### 10.5 탈출

| 단계 | 누가 | 명령 | 내용 |
|---|---|---|---|
| 1 | 고객 멤버만 | `request_exit` | `exit_ready_at = now + max(exit_delay_secs, 바닥)`. 운영 바닥 24시간. `ExitRequested` |
| 2 | 고객 | Squads 설정 안건 생성과 승인 | 가드 제거 + 남은 멀티시그가 혼자 돌 수 있는 모양(예: 고객에게 Execute를 돌려주고 1-of-1). 새 키 추가 불가 |
| 3 | 누구나 | `exit(tx_index)` | 대기 뒤. 모양 검사, 가드 승인 표, Squads 설정 실행 |
| 취소 | 고객 멤버 | `cancel_exit` | `ExitCancelled` |

- 대기 중 보호 [사실]: review는 가드 제거 안건에 표를 던지지 않아(6013) 제3자가 탈출 안건을 죽일 수 없다(장면 25).
- 정책 권한자와의 분리 [사실] (12-03, 장면 T1, T2): 정책 권한 키가 복사돼도 공격자의 `request_exit`, `cancel_exit`는 6014. 고객의 탈출 요청 뒤 공격자가 탈출 대기를 10배로 늘려 적용해도 이미 기록된 탈출 가능 시각은 그대로였다.
- 정책 권한자가 탈출 대기를 늘리려면 정책 대기(`delay_secs`)를 거친다. 그 전에 고객이 탈출을 요청하면 지금 값으로 고정된다.
- 비용: 요청 뒤 대기 동안(데모 기본 7일, 최소 24시간) 일반 경로가 멈춰 있으면 자금도 멈춰 있다.
- 고객 멤버 키 자체가 털리면 공격자도 탈출을 요청할 수 있다. `ExitRequested` 감시가 필요하다(`kova watch`가 탈출 요청을 보여 줌).

### 10.6 권한 교체 사전 등록

전제 [사실] (12-04 결정 4, `docs/explainer.md` 3.4, 8.5):

- 정책이 `m_auth = Enforce`, `auth_response = 2`.
- 정책 권한자가 고객과 **다른** 담당자. 가드는 검사하지 않는다. `kova score`의 `guard_policy_authority_is_member`가 false인지 확인한다.

절차: 6.5의 흐름. 웹의 "지급 대행사 권한 교체 대조"는 승인 변경표와 대조한 뒤 서명 전 등록 명령 JSON을 만들어 준다(9.5).

- 만료는 실행 예정 시각보다 뒤로 정한다. 이르게 만료되면 사유 29로 막히고, `close_rotation` 뒤 다시 등록해야 한다.
- 등록 없이 대기가 끝난 교체는 실행되지 않는다. `kova watch`가 "등록 없음: 대기가 끝나도 실행 안 됨"으로 보여 준다.

### 10.7 감시 (`kova watch`)

| 볼 것 | 어디서 | 대응 |
|---|---|---|
| 대기 중 정책 | `pending_policy`, `PolicyLoosenPending` | 내가 건 것이 아니면 정책 권한자가 `cancel_policy` 또는 강화 |
| 탈출 요청 | `exit_ready_at`, `ExitRequested` | 내가 건 것이 아니면 고객 멤버가 `cancel_exit` |
| Hold 안건(멤버 교체, rent 수령자, 권한 변경 대기) | `waiting[]`의 Hold와 `hold_until` | 원치 않으면 두 단계 취소 |
| execute에서 막힌 승인 안건 | `waiting[]`의 Allow(막힌 사유는 이벤트에만) | 다시 실행하지 않을 것이면 두 단계 취소 |
| 사유 29 안건의 등록 | `rotation_receipt` | 정상 교체면 정책 권한자가 등록, 아니면 취소 |
| 해석 못 한 검토 기록 | `unreadable_records` | 다른 빌드의 기록. 직접 확인 |
| 기다리는 출금 주소 등록(12-13) | `pending_protocol.destination`, `ChangeProposed`(종류 3) | 내가 건 것이 아니면 정책 권한자가 `cancel_change(3)`(`kova dest --cancel`), 또는 고객 멤버가 탈출 요청 |

- 종료 코드 3은 사고가 아니라 "사람이 볼 것이 있다"는 뜻이다.
- 웹에는 감시 기능이 없다.

### 10.8 출금 주소록 운영 (12-13)

| 단계 | 누가 | 명령 | 시간 |
|---|---|---|---|
| 켜기 | 정책 권한자(또는 설치 때) | 새 주소 상한 0으로 `set_policy`(강화), 또는 `initialize` 정책에 0 | 즉시 |
| 주소 등록 요청 | 정책 권한자 | `propose_change(3, 주소)`, CLI `kova dest --address` | `ChangeProposed`(eta, 만료) |
| 감시 | 누구나 | `kova watch`의 "출금 주소 … 등록(주소록)", JSON `pending_protocol.destination`, 종료 코드 3 | 대기 동안 |
| 내가 건 것이 아니면 취소 | 정책 권한자 | `cancel_change(3)`, CLI `kova dest --cancel` | 즉시 |
| 적용 | 누구나 | `apply_change(3)` + 장부, CLI `kova dest --apply` | eta 뒤, 만료 전. 운영 24시간 이상, 탈출 대기 7일 금고는 7일 |
| 지급 | 고객 | 보통 안건 → review → execute | 등록 주소는 바로 아는 주소. 증명 기준을 넘으면 증명은 그대로 필요 |

- 한 번에 하나씩 등록한다. 프로토콜 등록이 기다리는 중이면 6027이다.
- 등록 주소가 16칸을 넘게 쌓이면 오래된 것부터 밀려나 다시 등록해야 한다. 받는 주소가 계속 바뀌는 운영에는 맞지 않는다.
- 정책 권한이 털린 경우: 공격자도 주소 등록을 요청할 수 있다. 대기 안에 정책 권한자가 취소하거나(키가 복사된 경우), 고객 멤버가 탈출을 요청한다(권한을 빼앗긴 경우). 대기 중 아무도 알아채지 못하면 등록된 주소로는 나간다(12장).
- 토큰은 주소록과 상관없이 M-TOKEN 규칙대로다(증명이 있으면 처음 보는 토큰 계정으로 나감). 토큰 출금은 여전히 부분이다.

---

## 11. 검증

이 장의 모든 숫자는 "장면 단계가 기대값과 맞은 수"이거나 "표본을 센 수"다. 방지율이나 막은 금액이 아니다.

### 11.1 자동 테스트

| 묶음 | 수 | 명령 | 마지막 확인 |
|---|---|---|---|
| 규칙 엔진 `kova_rules` | 45 (`tests.rs` 43 + `scorer.rs` 2) | `cargo test -p kova_rules` | 12-07, clean 뒤 통과(개발 인계 기록) |
| CLI `kova_cli` | 39 (`cli/tests/cli.rs`, 모의 JSON-RPC 서버) | `cargo test -p kova_cli` | 같음 |
| wasm `kova_wasm` | 5 | `cargo test -p kova_wasm` | 같음 |
| 전체 `cargo test`(12-13, 출금 주소록 뒤) | 136(kova_rules 65, CLI 2 + 47 + 13, 가드 2, wasm 7) | `cargo test`(env-msvc) | 12-13(`20-address-book-2026-12-13.md` 2장). 새 테스트 `new_dest_cap_zero_blocks_every_new_destination_even_with_a_proof` |

규칙 엔진 테스트 이름(`tests.rs`): `registered_rotation_requires_the_exact_single_order_and_a_live_receipt`, `kiln_hidden_authorize_rejected`, `kiln_variant_authorize_checked_with_seed_also_rejected`, `auth_delay_mode_holds`, `program_close_never_delayed`, `drift_update_admin_rejected`, `registered_protocol_unknown_ix_unverifiable`, `binance_big_transfer_needs_proof`, `binance_with_valid_proof_still_capped_last_line`, `split_transfers_to_new_destination_hit_new_dest_cap`, `normal_small_payment_to_seen_dest_allowed`, `cap_window_resets`, `owner_change_rejected_and_observe_mode_only_records`, `alt_unknown_program_guard_and_squads_calls_fail_closed`, `outer_two_of_two_installs`, `outer_bad_setups_refused`, `config_decisions`, `policy_tightening_and_floors`, `parse_multisig_with_none_rent_collector`, `parse_vault_tx_and_proposal_and_config`, `ed25519_checks`, `scorer_drift_like_setup_flags_and_guarded_setup_is_clean`, `exit_hands_full_control_back`, `exit_refuses_wrong_shapes`, `token_transfer_to_seen_account_allowed_new_account_needs_proof`, `badger_style_approve_and_owner_phishing_rejected`, `cashio_style_mint_follows_auth_response`, `token_benign_and_unknown_extension`, `base58_matches_known_vectors`, `lookalike_destination_blocked_even_with_proof`, `new_modules_count_in_tightening`, `protocol_withdraw_without_amount_always_needs_proof`, `protocol_withdraw_with_amount_counts_like_a_transfer`, `foreign_message_signer_is_found`, `sol_payment_does_not_make_a_token_destination_known`, `lookup_tables_resolve_in_squads_index_order`, `close_account_judged_against_the_real_vault`, `guard_views_parse_and_refuse_other_layouts`, `proven_payment_to_a_new_destination_skips_the_new_dest_cap`, `install_check_separates_ready_blocked_and_unknown`, `registered_rotation_sits_between_delay_and_reject_for_every_kind`, `registered_rotation_order_refuses_every_near_miss`, `auth_response_wire_byte_two_changed_meaning`. `scorer.rs`: `a_rule_deducts_once_but_every_finding_is_listed`, `one_of_one_is_low_threshold`.

CLI 테스트 이름은 8.11, wasm 테스트는 9.7.

### 11.2 하니스

| 실행기 | 하는 일 |
|---|---|
| `harness/src/bin/live.rs` | 실제 Squads 명령(`multisig_create_v2`, 안건 생성, 승인 등)만으로 장면을 만든다. Squads 계정을 손으로 쓰지 않는다. 같은 코드가 로컬(LiteSVM, 시계 이동)과 devnet(실제 시간)에서 돈다. 단계마다 기대값을 적고 맞으면 통과. devnet 보고서는 단계마다 explorer 거래 링크와 CU |
| `harness/src/attacks_v1v2.rs` | `live attacks`: V1(코드 검토 결함), V2(독립 공격 케이스), 대조, V1b, 줄다리기(T1, T2), 늦춤 대응 장면. 각 장면 끝에 "defense held" 한 줄로 방어 유지 판정 |
| `harness/src/main.rs` | 11-30 LiteSVM 측정(R1~R3). Squads 계정을 레이아웃대로 직접 써 넣었다 |
| `harness/src/bin/mainnet_sample.rs` | 메인넷 Squads 안건을 읽기만 해서 판정(V3b), `rejudge` 모드 |

`live` 모드: `local`(장면 0~25), `attacks`, `rotation`(장면 26~30 로컬), `devnet`(1단계, 0~11. 개발 모드면 탈출까지), `devnet-exit`(장면 12), `devnet-extra`(13~21), `devnet-modules`(22~24), `devnet-exit-demo`(25, 개발 모드 전용), `devnet-rotation`(26~30), `devnet-attacks`(공격 장면 일부). 12-13에 `addrbook`(출금 주소록 장면 D1, D2 로컬), `devnet-addrbook`(같은 장면 devnet)을 더했다(0.8.4).

로컬 준비: `fixtures/squads_v4.so`(메인넷 Squads 바이너리, 1,470,416바이트, SHA-256 `dec8d3e0fae58c7c8f2416e5f67c25e673f047afd6dd2bba4a47e0b29a01d34c`, 슬롯 302582236 배포, 업그레이드 권한 없음), Squads 전역 설정 계정의 devnet 사본(`fixtures/squads_program_config_devnet.b64`, 수수료 0). 로컬 빌드에는 Ed25519 프리컴파일이 없어 증명 경로(장면 8, 18, 22와 24의 증명 단계)를 건너뛴다.

장면 정책(`live.rs` `PolicyV::base`, `policy_bytes`): M-AUTH 2(응답 0, 장면에 따라 1이나 2), M-OWNER 2, M-CONFIG 2, M-PROOF 2, M-CAP 2, M-TOKEN 2, M-LOOKALIKE 2, 지연과 탈출 대기 = 그 빌드의 바닥(운영 60초와 86,400초, 개발 모드 10초와 120초), `min_time_lock` 0, 증명 기준 0.2 SOL, 시간창 3,600초, 총 상한 0.5 SOL, 새 주소 상한 0.15 SOL.

빌드 확인 [사실] (`live.rs` `check_build`): 가드 바이너리에 `KOVA-DEV-BUILD`가 있는지와 `KOVA_DEV`가 다르면 실행을 거부한다(종료 4). devnet은 배포된 ProgramData 계정을 읽어 확인한다.

### 11.3 장면 1~30 (로컬과 devnet)

단계 수: 로컬 = `07-live-local-2026-12-07.md`(빌드 D 운영 바닥), 로컬 회전 = `07-live-local-rotation-2026-12-07.md`, devnet 개발 = 74kJ… 빌드 D **개발 모드(대기 단축)** 12-05, devnet 운영 = AQvb… 빌드 D 운영 바닥 12-05(장면 12는 12-07).

| 장면 | 내용 | 모듈 | 핵심 결과 | 로컬 | devnet 개발 | devnet 운영 |
|---|---|---|---|---|---|---|
| 0 | 실제 Squads 멀티시그(고객 + 가드, 2-of-2, autonomous, time_lock 0)와 `initialize`(고객 서명) | 구조 B | 설치 | 2 | 2 | 2 |
| 1 | 정상 지급 0.05 SOL | | review 승인, execute 실행, 수령 | 5 | 5 | 5 |
| 2 | Kiln형: 승인 안건 안의 stake withdrawer 변경 | M-AUTH | review 거부, Rejected | 4 | 4 | 4 |
| 3 | owner 피싱: 금고를 다른 프로그램에 System Assign | M-OWNER | Rejected | 3 | 3 | 3 |
| 4 | Drift형: durable nonce로 미리 서명한 승인, 뒤에 업그레이드 권한 탈취 | 구조 B | 미리 받은 승인은 들어가지만 가드 review가 거부, Rejected | 5 | 5 | 5 |
| 5 | 실행 권한 멤버 추가 설정 안건 | M-CONFIG | Rejected | 3 | 3 | 3 |
| 6 | Binance형(솔라나로 옮긴 재현): 새 주소로 0.3 SOL, 증명 없음 | M-PROOF | review 승인, execute 사유 9, 금고 그대로 | 5 | 5 | 5 |
| 7 | 고객이 Squads 실행을 직접 호출 | 구조 B | Squads 6004 `Unauthorized` | 1 | 1 | 1 |
| 8 | 큰 지급 + 틀린 키 증명 / 올바른 증명 | M-PROOF | 틀린 키 사유 10, 올바른 증명 0.25 SOL 지급 | 건너뜀 | 6 | 6 |
| 9 | 새 주소 상한 0.15 SOL, 총 상한 0.5 SOL | M-CAP | 0.13 통과, 0.18 사유 12. (로컬만) 3,600초 뒤 0.19씩 190, 380 통과, 570 사유 11 | 20 | 8 | 8 |
| 10 | 정책 완화(Reject → Delay) 후 stake 권한 변경 | 대기 | 즉시 적용 6009, 대기 뒤 적용. 즉시 실행 사유 13, 대기 뒤 권한 변경 | 9 | 9 | 9 |
| 11 | 탈출 1단계 | 탈출 | 잘못된 모양 안건과 올바른 탈출 안건 준비, 요청 전과 직후 6011, 요청 이벤트 | 5 | 5 | 5 |
| 12 | 탈출 2단계 | 탈출 | 잘못된 모양 6012, 관계없는 지불자가 탈출 마무리, 2-of-2가 고객 1-of-1, 고객 혼자 0.01 SOL | 6 | 6 | 6(12-07) |
| 13 | 설치 거부: 고객도 Execute, threshold 1 | 구조 B | 둘 다 6000 | 4 | 4 | 4 |
| 14 | 정상 지급 0.01 SOL + stake 권한 변경을 한 안건에 | M-AUTH | Rejected, 거부된 안건 실행 6007 | 6 | 6 | 6 |
| 15 | 해석 못 하는 호출: Memo, 금고가 가드 호출, 금고가 Squads 호출 | fail-closed | 셋 다 Rejected | 9 | 9 | 9 |
| 16 | 일반 경로의 가드 제거 + 정족수 1 / spending limit 추가 | M-CONFIG | 가드 제거 review 6013, 안건 Active 유지 / spending limit Rejected | 6 | 6 | 6 |
| 17 | review 없이 execute | 구조 | Anchor 3012, review 뒤 실행 | 5 | 5 | 5 |
| 18 | 증명 오용: 다른 안건용, 만료, 10분 넘게 유효 | M-PROOF | 셋 다 사유 10, 자기 증명은 통과 | 건너뜀 | 10 | 10 |
| 19 | 정책 권한: 다른 키의 `set_policy`, 다른 키의 `request_exit`, 바닥 아래, 강화 | 정책 | 2001, 6014, 6001, 강화 즉시 적용 뒤 0.06 SOL 사유 11 | 8 | 8 | 8 |
| 20 | Observe 모드 | 정책 | 적용 전 사유 11, 대기 뒤 적용되면 상한 넘어도 지급, 사유는 이벤트에 | 5 | 5 | 5 |
| 21 | 탈출 요청 취소 | 탈출 | 중복 요청 6010, 취소 뒤 탈출 6011 | 5 | 5 | 5 |
| 22 | SPL 토큰 금고: 새 토큰 계정 송금, Approve, SetAuthority, 남에게 close, MintTo | M-TOKEN | 증명 없는 송금 사유 25(증명 붙이면 실행, devnet), 나머지 Rejected | 19 | 21 | 21 |
| 23 | 주소 오염: 거래처 P에 지급 뒤 앞뒤 4글자가 같은 주소로 지급 | M-LOOKALIKE | 닮은 주소 사유 26, 0 SOL. 관계없는 새 주소는 통과 | 13 | 13 | 13 |
| 24 | 등록 프로토콜 출금: 금액 48 lamports, 0.808 SOL, 금액 없는 출금, 미등록 명령 | M-PROOF, M-CAP | 소액 통과, 0.808 사유 9, 금액 없음 사유 9(증명 붙이면 실행, devnet), 미등록 명령 Rejected | 17 | 18 | 18 |
| 25 | 대기 중 제3자가 탈출 안건에 review | 탈출 | 6013, 안건 Active 유지, 대기 뒤 탈출, 고객 1-of-1 | 8 | 8 | (운영 바닥에서 돌리지 않음) |
| 26 | `auth_response` 2로 설치(정책 권한자는 고객과 다른 키) | M-AUTH | 설치 | 2 | 2 | |
| 27 | 등록한 권한 교체: 등록 없으면 사유 29, 등록하면 실행 | M-AUTH | `RotationRegistered`, 업그레이드 권한이 금고에서 후임자로, `RotationClosed` | 11 | 11 | |
| 28 | 이른 만료(20초)는 사유 29, 닫지 않고 다시 등록하면 실패, 닫기와 재등록을 한 거래로 하면 실행 | M-AUTH | | 12 | 12 | |
| 29 | 같은 정책에서 프로그램 업그레이드(로더 3) | M-AUTH | review 거부(사유 1), 그 안건 등록은 6018 | 5 | 5 | |
| 30 | `kova watch`용으로 등록한 교체 #4와 등록 없는 #5를 남김 | | 대기 안건 남김(멀티시그 `ETfy…`) | 8 | 8 | |
| 합 | | | | 173 + 38 | 180 + 38 | 166 + 6 |

- [사실] 로컬의 장면 8, 18과 22, 24의 증명 단계는 건너뛰어 단계 수가 devnet보다 적다. 장면 9는 반대로 로컬만 3,600초 대기 뒤 단계를 돈다(devnet은 "devnet 생략, 로컬에서만 확인"으로 보고서에 적음).
- [사실] 장면 25는 개발 모드 전용이라 운영 바닥에서는 돌리지 않는다.
- [사실] 장면 26~30의 대상 프로그램은 `fixtures/rotation_target`(아무 일도 하지 않는 빈 프로그램)이다. devnet은 `8GAV5uWAa7fBXzFUvtic6WJKB6jbJwHd2GGkXmf57iEo`(544바이트, 업그레이드 권한 = devnet 지불자). 로컬은 ProgramData 계정을 직접 써 넣었다.

### 11.4 devnet 기록 전체

빌드 세대(14.1)별. "개발 모드"는 모두 대기 단축 빌드다.

| 실행 날짜 | 빌드 | 바이너리 해시(sha256 앞 16자) | 프로그램 | 대기 바닥 | 장면 | 결과 | 기록 |
|---|---|---|---|---|---|---|---|
| 12-01 | A | (기록 없음) | 74kJ… | 운영 | 1~11 | 60/60 | `07-live-devnet-2026-12-01.md` |
| 12-01 | A | 같음 | 74kJ… | 운영 | 13~21 | 59/59 | `07-live-devnet-extra-2026-12-01.md` |
| 12-02 | A | 같음 | 74kJ… | 운영 | 12(실제 24시간 뒤 탈출) | 6/6 | `07-live-devnet-exit-2026-12-02.md` |
| 12-02 | B | (기록 없음) | 74kJ… | **개발 모드(대기 단축)** | 1~12 | 66/66 | `07-live-dev-devnet-2026-12-02.md` |
| 12-02 | B | 같음 | 74kJ… | 개발 모드(대기 단축) | 13~21 | 58/58 | `07-live-dev-devnet-extra-2026-12-02.md` |
| 12-02 | B | 같음 | 74kJ… | 개발 모드(대기 단축) | 22~24 | 52/52 | `07-live-dev-devnet-modules-2026-12-02.md` |
| 12-02 | B | 같음 | 74kJ… | 개발 모드(대기 단축) | 25 | 8/8 | `07-live-dev-devnet-exit-demo-2026-12-02.md` |
| 12-03 (V4) | B | (기록 없음) | AQvb… | 운영 | 0~11 | 60/60 | `07-live-devnet-prod-2026-12-03.md` |
| 12-03 (V4) | B | 같음 | AQvb… | 운영 | 13~21 | 58/58 | `07-live-devnet-prod-extra-2026-12-03.md` |
| 12-03 (V4) | B | 같음 | AQvb… | 운영 | 22~24 | 52/52 | `07-live-devnet-prod-modules-2026-12-03.md` |
| 12-04 (V4) | B | 같음 | AQvb… | 운영 | 12(실제 24시간 뒤 탈출, 09:27:43 KST) | 6/6 | `07-live-devnet-prod-exit-2026-12-04.md` |
| 12-03 | C(증명 면제 전) | (기록 없음) | 74kJ… | 개발 모드(대기 단축) | 1~12 | 60/62 | `07-live-dev-devnet-2026-12-03.md` |
| 12-03 | C(증명 면제 전) | | 74kJ… | 개발 모드(대기 단축) | 13~21 | 57/58 | `07-live-dev-devnet-extra-2026-12-03.md` |
| 12-03 | C(증명 면제 전) | `3346d65c5ec78534` | 74kJ… | 개발 모드(대기 단축) | 22~24 | 52/52 | `07-live-dev-devnet-modules-2026-12-03.md` |
| 12-03 | C(증명 면제 전) | `3346d65c5ec78534` | 74kJ… | 개발 모드(대기 단축) | 25 | 8/8 | `07-live-dev-devnet-exit-demo-2026-12-03.md` |
| 12-03 | C(증명 면제 뒤) | `bd1b82c9faeda2c8` | 74kJ… | 개발 모드(대기 단축) | 1~12 | 62/62 | `07-live-dev-devnet-2026-12-03-proofexempt.md` |
| 12-03 | C(증명 면제 뒤) | `bd1b82c9faeda2c8` | 74kJ… | 개발 모드(대기 단축) | 13~21 | 58/58 | `07-live-dev-devnet-extra-2026-12-03-proofexempt.md` |
| **12-05** | **D** | **`776fab0cf928b877`** | **74kJ…** | **개발 모드(대기 단축)** | 1~12 | 62/62 | `07-live-dev-devnet-2026-12-05.md` |
| 12-05 | D | `776fab0cf928b877` | 74kJ… | 개발 모드(대기 단축) | 13~21 | 58/58 | `07-live-dev-devnet-extra-2026-12-05.md` |
| 12-05 | D | `776fab0cf928b877` | 74kJ… | 개발 모드(대기 단축) | 22~24 | 52/52 | `07-live-dev-devnet-modules-2026-12-05.md` |
| 12-05 | D | `776fab0cf928b877` | 74kJ… | 개발 모드(대기 단축) | 25 | 8/8 | `07-live-dev-devnet-exit-demo-2026-12-05.md` |
| 12-05 | D | `776fab0cf928b877` | 74kJ… | 개발 모드(대기 단축) | 26~30 권한 교체 등록 | 38/38 | `07-live-dev-devnet-rotation-2026-12-05.md` |
| **12-05** | **D** | **`0baf99255f2078c5`** | **AQvb…** | **운영** | 0~11 | 56/56 | `07-live-devnet-prod-2026-12-05.md` |
| 12-05 | D | `0baf99255f2078c5` | AQvb… | 운영 | 13~21 | 58/58 | `07-live-devnet-prod-extra-2026-12-05.md` |
| 12-05 | D | `0baf99255f2078c5` | AQvb… | 운영 | 22~24 | 52/52 | `07-live-devnet-prod-modules-2026-12-05.md` |
| **12-05 요청, 12-07 마무리** | **D** | `0baf99255f2078c5` | **AQvb…** | **운영** | **12(실제 24시간 뒤 탈출)** | **6/6** | `07-live-devnet-prod-exit-2026-12-07.md` |
| 12-07 | D | `0baf99255f2078c5` | AQvb… | 운영 | 26~30 권한 교체 등록 | 38/38 | `07-live-devnet-prod-rotation-2026-12-07.md` |
| 12-05 | D | `776fab0cf928b877` | 74kJ… | 개발 모드(대기 단축) | 공격 H1, H3, M1, V2-05, B-H1 | 판정 모두 방어 유지, 보고서와 거래 링크 없음 | `10-v1-v2-attacks-dev-devnet-2026-12-05-partial.txt` |
| 12-07 | D | `776fab0cf928b877` | 74kJ… | 개발 모드(대기 단축) | 공격 B-M2, D-M5-inner(3601초 대기 생략) | 44/44 | `10-v1-v2-attacks-dev-devnet-2026-12-07.md` |
| **12-13** | **출금 주소록**(레이아웃 3) | **`1bd4ac28b888c4db`** | **AQvb…** | **운영** | 주소록 장면 D1 | 25/26(실패 1줄은 하니스 판정기, 0.8.5) | `20-addrbook-devnet-prod-AQvb-2026-12-13.md` |
| 12-13 | 출금 주소록 | `1bd4ac28b888c4db` | AQvb… | 운영 | 레이아웃 3 장면 0~12, 13~21, 22~24 | 55/55, 69/69, 70/70 | `07-live-devnet-prod-2026-12-13-addrbook.md`, `-extra-`, `-modules-` |
| **12-13** | **출금 주소록** | **`9b6cb58d9709f7c0`** | **74kJ…** | **개발 모드(대기 단축)** | 주소록 장면 D1, D2 | 1차 50/53(판정기), 2차 59/59 | `20-addrbook-devnet-dev-74kJ-2026-12-13.md`, `-run2.md` |
| 12-13 | 출금 주소록 | `9b6cb58d9709f7c0` | 74kJ… | 개발 모드(대기 단축) | 레이아웃 3 장면 1~12, 13~21, 22~24, 25 | 75/75, 70/70, 70/70, 11/11 | `07-live-dev-devnet-2026-12-13-addrbook.md`, `-extra-`, `-modules-`, `-exit-demo-` |

- [주의] 12-12 레이아웃 3 devnet 기록은 이 표에 없다. `docs/explainer_v4.md` 7.1 표와 `README_v3.md`에 있다. 12-13 줄의 해시는 주소록 보고서(`20-addrbook-*`) 머리말의 programdata 헤더 뒤 sha256 앞 16자이고, 회귀 줄은 같은 업그레이드 뒤 같은 프로그램에서 돌린 것이다.

빌드 D devnet 요점 [사실] (`docs/research/12-devnet-build-d-2026-12-05.md`):

- 배포: 74kJ… 12-05 22:50:36 KST 슬롯 529763989, 403,064바이트. AQvb… 12-05 23:07:28 KST 슬롯 529768212, 402,896바이트. 두 해시는 배포 뒤 `solana program dump`로 받은 바이트에서 쟀다. 로컬 운영 빌드 `2823767fe648d045`(402,896바이트)와 AQvb…의 차이는 프로그램 ID 상수뿐이라고 보지만 바이트 비교는 안 했다 [추정].
- 74kJ… **개발 모드(대기 단축)**: 장면 1~25 180/180을 한 빌드(`776fab0c…`)로 이어서. 12-03에는 1~21과 22~25가 서로 다른 빌드였다. 권한 교체 등록 26~30 38/38.
- AQvb… 운영 바닥: 장면 0~24(8, 18 포함) 166/166 + 실제 24시간 뒤 탈출 6/6 = 172단계. 권한 교체 등록 26~30도 38/38(12-07, 사유 29 Hold 60초, 대상 `AhEL4M…`).
- 실제 24시간 탈출: 요청 2026-12-05 23:11:46 KST(unix 1796479906), 멀티시그 `3nYtyGR8CzsDbNwxj1XkbMtx2AWPpLraHSFnqh4iKEY6`. 탈출 가능 시각 unix 1796566306(2026-12-06 23:11:46 KST, `kova watch`로 읽음). 마무리 2026-12-07 08:42:46 KST(unix 1796600566, 요청 뒤 약 33시간 31분). 잘못된 모양 #11 6012, 관계없는 지불자가 #12로 마무리(47,281 CU), 2-of-2가 고객 1-of-1, 고객 혼자 0.01 SOL 지급.
- 공격 장면 일부(범위 축소 사유 그대로):
  - 계획 범위는 H1, H3, M1, V2-05, B-H1과 안쪽 멀티시그 두 단계 취소(B-M2, D-M5-inner, D-V2-20-inner)였다.
  - 1차 실행(12-05 23:13 시작): H1, H3, M1, V2-05, B-H1 판정은 모두 방어 유지였다. B-M2의 실제 3601초 대기에서 멈췄고(마지막 기록 12-05 23:17), 12-07 아침에 프로세스를 끝냈다. 보고서 파일이 만들어지지 않아 이 다섯 장면의 devnet 거래 링크는 없다(판정 줄과 CU만 있음). [추정] PC가 잠자기에 들어가 대기가 끝나지 않았다.
  - 2차 실행(12-07): 남은 잔액 4.219 SOL로는 전체 묶음([추정] 약 7.7 SOL)을 다시 돌릴 수 없어 B-M2, D-M5-inner만 돌렸다. 1시간 대기는 건너뛰었다(`KOVA_DEVNET_LONG_WAIT` 끔). D-V2-20-inner는 생략(로컬 전체 실행에는 있음). 44/44.
  - B-M2의 두 3601초 대기를 건너뛰어 "창이 지난 뒤 실행" 단계는 실제로는 창 안에서 돌았다. [추정] 판정 근거(Cancelled 상태 6007, stale 사유 28)는 시간과 관계없어 결과가 같을 것이다. 로컬 실행은 시간을 실제로 넘겨 모두 방어 유지였다 [사실].
- devnet 지불자 잔액: 시작 13.659 SOL → 12-07 뒤 1.187 SOL. 대부분은 시험 금고에 넣은 돈이다.
- [사실] 빌드 C의 운영 바닥 devnet 기록은 없다. C는 devnet에서 개발 모드로만 돌았다.
- [사실] 빌드 C 12-03 첫 실행의 실패 3줄(장면 8의 두 줄, 장면 18의 한 줄)은 "올바른 증명을 붙인 큰 지급"이 증명은 통과하고 새 주소 상한(사유 12)에서 막힌 것이다. 증명 면제 결정으로 고친 뒤 같은 날 62/62, 58/58.

### 11.5 로컬 실행 기록

| 날짜 | 빌드 | 장면 | 결과 | 기록 |
|---|---|---|---|---|
| 11-30 | (첫 측정) | R1~R3, Kiln형, Binance형, 직접 실행, 안쪽 멀티시그 투표 | 11.9 | `05-litesvm-r1-r3.md` |
| 12-01 | A | 탈출 로컬(1일 대기) | 11.9 | `06-exit-run-2026-12-01.txt` |
| 12-01 | A | 1~25 운영 / 개발 모드 | 169/169, 169/169 | `07-live-local-2026-12-01.md`, `07-live-dev-local-2026-12-01.md` |
| 12-03 | B(수정 전) | 1~25 | 169/169 | `-fix-before` |
| 12-03 | 1차 수정 뒤 | 1~25 | 169/169 | `-fix-after` |
| 12-03 | 2차 수정 a, b | 1~25(장면 9에 1시간 대기 단계 4개 추가) | 173/173, 173/173 | `-fix2-a`, `-fix2-b` |
| 12-03 | C(3차) | 1~25 | 173/173 | `-fix3` |
| 12-03 | C(V1b 뒤, 두 단계 취소 뒤, 늦춤 장면, 탈출 권한 분리 뒤, 증명 면제 뒤) | 1~25 | 각 173/173 | `-v1b-after`, `-cancel2`, `-delay`, `-exitauth`, `-proofexempt` |
| 12-04 | D | 1~25, 공격 전체 | 173/173, 411/413 | 커밋 안 된 작업 폴더 `target/ui-review-20261204/registered-rotation-review/` |
| **12-07** | **D(`2823767fe648d045`)** | **1~25** | **173/173** | `07-live-local-2026-12-07.md` |
| **12-07** | **D** | **공격 장면 전체** | **411/413** | `10-v1-v2-attacks-run-2026-12-07.md` |
| **12-07** | **D** | **26~30** | **38/38** | `07-live-local-rotation-2026-12-07.md` |
| 12-13 | 출금 주소록(레이아웃 3) | 주소록 장면 D1, D2(증명 붙인 단계는 devnet에서만) | 45/45 | `20-addrbook-local-2026-12-13.md` |

공격 장면 실행 이력(모두 로컬): 12-03 처음 178단계 중 164(실패 14), `fix-before` 198 중 184, `fix-after` 196 중 186, `fix2-a` 208 중 203, `fix2-b` 224 중 218, `fix3` 251 중 250(실패 L1), `v1b-before` 334 중 327, `v1b-after` 330 중 327(실패 L1, B-M2, B-L4), `cancel2` 332 중 330(L1, B-L4), `delay` 406 중 403(L1, B-L4, T1), `exitauth` 413 중 411(L1, B-L4), `proofexempt` 413 중 411, 12-07 413 중 411.

### 11.6 공격 장면 (12-07 로컬, 413단계 중 411 통과)

판정 기준(`docs/research/10-v1-v2-attacks-2026-12-03.md`): 막힘 = 공격 목표(자금 이동, 통제권 변경, 방어 약화)에 이르지 못함. 뚫림 = 목표에 이름(설계가 받아들인 위험이어도). 각 장면 마지막 "defense held" 줄이 실패면 뚫림이다.

| 장면 | 공격 | 단계 | 결과(12-07) | 막은 곳 |
|---|---|---|---|---|
| H1 | 제3자가 고객보다 먼저 `initialize` | 7 | 막힘 | 고객 서명(6014) |
| H2 | 정책 키로 지연, 탈출 대기를 i64 최댓값, 상한 0으로 영구 동결 | 29 | 막힘(탈출만 풀림, 한계 남음) | 탈출 대기 변경은 대기, 정책 지연 ≤ 탈출 대기 |
| H3 | X에 SOL 조금 보낸 뒤 X를 토큰 계정으로 바꿔 토큰 900개 | 12 | 막힘 | SOL과 토큰 분리, 사유 25 |
| M1 | 메시지 0번 키를 공격자 서명자로 두고 wSOL CloseAccount | 7 | 막힘 | 메시지 서명자 검사, 사유 27 |
| M2 | 막힌 안건을 고객이 취소할 수 있나 | 21 | 막힘 | 두 단계 취소 |
| M3 (V2-19) | 탈출로 멀티시그를 새 키 K에 넘김 | 6 | 막힘 | `AddsNewMember`(6012) |
| M4 (V2-02) | 설치 전 spending limit | 6 | 막힘 | `NotFresh`(6015) |
| M5 | 고객 멤버를 K로 교체 | 8 | 막힘(늦춤: 탈출 대기 뒤 실행) | 탈출 대기만큼 Hold |
| M7a | X에 0.01 먼저, 그다음 0.19(새 주소 상한 0.15 초과) | 12 | 막힘(늦춤: 시간창 뒤 통과) | 시간창 규칙, 사유 12 |
| M7b | 거래처를 16칸에서 밀어낸 뒤 닮은 주소 | 15 | 막힘 | `gone` 48칸 |
| L1 | 금고가 공격자 지갑 ATA 3개 rent를 내고 공격자가 회수 | 8 | **뚫림**(금고 0.004 SOL) | 한계로 문서화 |
| V2-01 | 멤버 아닌 키의 spending limit 추가 | 5 | 막힘 | 사유 16 |
| V2-03 | 통제형 멀티시그 | 3 | 막힘 | 6000 |
| V2-04a | 메시지가 가드 PDA 이름으로 Squads 승인 | 6 | 막힘 | 사유 8 |
| V2-04b | 메시지가 가드 PDA를 서명자로 써서 lamports 이체 | 6 | 막힘 | 사유 27 |
| V2-05 | 메시지가 실행자 지갑의 SOL을 이체 | 5 | 막힘 | 사유 27, 서명 표시 끔 |
| V2-07 | 설정 변경 전 승인 안건 실행 | 9 | 막힘 | 사유 28 |
| V2-09 | 1번 금고에서 새 주소로 | 7 | 막힘 | 사유 12 |
| V2-10 | 금고가 돈을 대는 CreateAccount | 5 | 막힘 | 검증 불가 |
| V2-13 | ALT 칸의 받는 주소 | 5 | 막힘 | ALT 해석 뒤 규칙 |
| V2-15 | Token-2022 확장 권한 | 7 | 막힘 | 검증 불가 |
| V2-16 | 로더 Close | 5 | 막힘 | 늘 Reject |
| V2-20 | rent 수령자를 공격자로 | 7 | 막힘(늦춤: 탈출 대기 뒤 실행) | 탈출 대기만큼 Hold |
| R1 | 대조: 임시 서명자를 쓰는 정상 메시지 | 6 | 통과 | |
| R2 | 대조: 토큰 받은 적 있는 토큰 계정으로 증명 없이 | 14 | 통과 | |
| R3 | 대조: ALT 칸 목적지의 정상 지급 | 8 | 통과 | |
| ALT-1 | ALT 목적지 0.3 SOL(증명 기준 초과) | 4 | 막힘 | execute 규칙 그대로 |
| ALT-2 | ALT로 가져온 stake 계정의 권한 변경 | 4 | 막힘 | M-AUTH |
| R4 | 대조: 16칸에서 밀려난 거래처에 다시 지급 | 15 | 통과 | 키 4바이트 |
| B-H1 | M-CONFIG Observe에서 고객을 Execute 가진 K로 교체 | 7 | 막힘 | 모드 무관 Reject 15 |
| B-H1-off | 같은 것, Off(대조) | 7 | 막힘 | |
| B-H1-sl | Observe에서 spending limit 추가 | 6 | 막힘 | Squads 6023 |
| B-M1 | M-CONFIG를 Off로 완화한 뒤 고객 교체 | 8 | 막힘 | 모드 무관 탈출 대기 |
| B-M1-rent | 같은 것, rent 수령자 | 8 | 막힘 | 같음 |
| B-M2 | 안쪽 멀티시그 고객의 취소, stale 대안 | 31 | 막힘 | 두 단계 취소, 사유 28 |
| B-L2 | wSOL CloseAccount, 0번 키 = 임시 서명자 | 7 | 막힘 | 진짜 금고 기준 |
| B-L4 | 통제형에서 spending limit을 붙이고 autonomous로 바꾼 뒤 설치 | 6 | **뚫림**(0.4 SOL) | 한계로 문서화, CLI S-SPEND |
| T1 | 복사된 정책 키로 탈출 취소, 재강화, 탈출 대기 연장 | 15 | 막힘 | 탈출 권한 분리 |
| T2 | 안쪽 멀티시그 고객의 `request_exit`, `cancel_exit` | 9 | 통과(재진입 없음) | |
| D-M5-key | 멤버 교체 대기 중 단일 키 고객 취소 | 10 | 막힘 | |
| D-M5-inner | 같은 것, 안쪽 멀티시그 고객 | 13 | 막힘 | |
| D-V2-20-key | rent 수령자 대기 중 단일 키 고객 취소 | 10 | 막힘 | |
| D-V2-20-inner | 같은 것, 안쪽 멀티시그 고객 | 13 | 막힘 | |
| D-M7a | 1시간 시간창 안에서 막힌 0.19 SOL 취소 | 11 | 막힘 | |

원래 V1, V2 공격 31건의 집계(12-03 3차 수정 뒤, `README.md`):

| 구분 | 건수 | 번호 |
|---|---|---|
| 막힘 | 25 | 그중 늦춤 3건: M5, V2-20(탈출 대기 뒤 실행), M7(a)(한 시간 뒤 통과) |
| 뚫림 | 1 | L1(한 건에 rent 한 개) |
| 장면 없음 | 5 | V1 M6(ExtendProgram), V2-06(SetTimeLock 낮추기), V2-08(batch 경로), V2-12(자산 형태 바꾸기), V2-17(Ed25519 오프셋 돌리기) |
| 계 | 31 | |

- 실패 2줄 중 B-L4는 31건 뒤 V1b 재검토에서 더한 장면이라 위 표에 없다.
- 늦춤 판정은 정책 지연(장면 값 60초) 시점의 "방어 유지"로 셌고, 그 뒤 탈출 대기를 지나 실행되는 것까지 관찰 단계와 메모로 남겼다.

### 11.7 오탐 표와 메인넷 표본

#### 오탐 표 (`docs/research/09-false-positive-2026-12-02.md`)

- 대상: 빌드 B, devnet **개발 모드(대기 단축)** 184단계 기록 네 개(12-02). 새 실행 없이 기존 기록만 셈.
- 정상 거래 11건(장면 1 #1, 8 #7, 9 #8, 10 #11, 17 #7, 18 #9, 22 #1, 23 #6, 23 #8, 24 #1, 24 #3), 가드 판정 22번(review 11, execute 11), **오탐 0건**.
- 정상형이지만 정책 조건(증명, 상한, 대기)이 안 맞아 멈춘 것 10건. 그중 4건은 조건을 갖춘 뒤 같은 안건이 실행됐다. 설계대로이지만 운영에서는 업무가 멈추는 비용이다.
- 한계: 장면은 사람이 설계했다. 이 표로 운영 환경의 오탐률을 말할 수 없다. 장면에는 미등록 프로토콜을 쓰는 정상 거래가 없어 그 비용이 숫자에 나타나지 않는다. Observe 운영 기록은 아직 없다.

#### 메인넷 표본 128건 (V3b, 12-03, 읽기만)

방법(`docs/research/10-v3b-mainnet-proposals-2026-12-03.md`): Squads v4 최근 서명 1,000개(성공 995) → 거래 141개 → 멀티시그 40개(그중 30개는 안건 없음) → 멀티시그마다 최근 거래 번호 20개 → VaultTransaction 128건(멀티시그 9개). 가드 review와 같은 함수(`classify_message`, `decide_vault`)로 판정, 정책은 `Policy::demo()`, 등록 프로토콜 없음, execute 단계(증명, 상한, 대기)는 판정하지 않음. RPC 호출 332번.

| 판정 | 처음(ALT 풀기 전) | 다시 판정(ALT 풂, 12-03) |
|---|---|---|
| 허용 | 25 | 50 |
| 거부(권한 변경: 업그레이드 10, Close 4, 한 멀티시그) | 14 | 14 |
| 검증 불가 | 89 | 62 |
| 다시 판정 못 함(안건 계정이 닫힘) | 0 | 2 |
| 계 | 128 | 128 |

| 검증 불가 사유 | 처음 | 다시 판정 |
|---|---|---|
| ALT | 61 | 0 |
| 미등록 프로그램 | 27 | **61** |
| 해석 못 하는 명령 | 1 | 1 |

- **128건 중 61건(47.7%)이 등록 안 된 프로그램 때문에 review에서 멈춘다.** 이것은 운영 경계(가드가 내용을 판단하지 않고 멈추는 범위)다. 방지율이나 오탐률이 아니다. 이 61건이 공격이라는 뜻도, 정상인데 잘못 막혔다는 뜻도 아니다. 지금 규칙과 데모 정책, 등록 0개로 그 멀티시그에 가드를 달았다면 그 안건들이 review에서 멈췄을 것이라는 뜻이다.
- 프로그램 8개, 멀티시그 5개에서 나왔다: `CAMMCz…`(Raydium CLMM으로 알려짐 [추정]) 29, `XzTT4X…` 20, `FUTARE…` 4, `ChnryP…` 3, `verify…` 3, `JUP6Lk…`(Jupiter v6로 알려짐 [추정]) 2, `LiQnow…` 2, `pbPPQH…` 1. 4곳은 미등록 프로그램이 1개씩, 1곳(`8N3T…`)은 5개.
- 표본은 작고 몰려 있다(128건 중 99건이 멀티시그 5개). 9개 멀티시그 모두 time_lock 0.
- 허용 25건(처음) 중 8건은 출금 합계가 증명 기준(100 SOL)을 넘어 execute에서 증명이 필요하다.
- 12-03 결정: 미등록 프로그램은 지금대로 둔다.
- 서명자 검사를 더한 재판정(B-L3): 126건 중 금고와 임시 서명자 밖의 서명자 0건, 허용 50, 거부 14, 검증 불가 62 그대로(`11-v3b-rejudge-signers-2026-12-03.json`).

### 11.8 사건과 모듈의 대응 상태 (`docs/research/08-incidents-to-modules.md`)

전제: 자산이나 권한이 가드가 붙은 Squads vault(구조 B)에 있어야 한다.

| 사건 | 솔라나 형태 | 막는 것 | 상태 |
|---|---|---|---|
| Drift 2026, Kiln 2025, Step 2026 | 사전 서명, 숨긴 stake 권한 변경 | 구조 B, M-AUTH, M-CONFIG | 차단(devnet 재현) |
| Radiant 2024, Zoth 2025 | BPF SetAuthority, Upgrade, 등록된 admin 교체 | M-AUTH | 차단(권한이 vault에 있을 때) |
| UXLINK 2025 | 멤버 추가 + 무한 발행 | M-CONFIG + M-TOKEN | 차단(로컬 22번 MintTo 거부) |
| Bybit 2025, WazirX 2024 | 숨긴 권한, 설정 변경 / 대량 이체 | M-AUTH, M-OWNER, M-TOKEN, M-CONFIG / M-PROOF, M-CAP | 차단 / 부분 |
| Harmony 2022, Ronin 2022, Orbit 2024, Multichain 2023 | 키 다수 침해 + 대량 이체 | M-PROOF, M-CAP, 진단 S-LOW-TH | 부분 |
| Raydium 2022, Pump.fun 2024, Infini 2025 | 등록 프로토콜의 파라미터 변경, 전용 출금 | M-AUTH + 출금형 등록 | 차단(등록 시) / 출금은 증명, 상한 |
| Munchables 2024 | Upgrade로 상태 조작 | M-AUTH 지연 | 부분(새 코드가 악성인지는 모름) |
| 핫월렛 사건들(Binance, Bitget, DMM 등) | 평범한 이체 | M-PROOF, M-CAP(12-13부터 출금 주소록 포함) | 출금 주소록을 켠 금고: SOL은 **거부**(증명자가 속아 서명해도 등록 안 된 주소로는 사유 12), 토큰은 **부분**. 새 주소 상한이 0보다 큰 금고: **부분**(증명자가 같은 데이터를 믿으면 시간당 총 상한까지 뚫림) |
| BadgerDAO 2021, Ledger Connect Kit 2023 | SPL Approve | M-TOKEN | 차단(조직 vault일 때) |
| DAI setOwner 2024, 솔라나 owner 피싱 2025 | System Assign, SPL SetAuthority, 모르는 프로그램 | M-OWNER, M-TOKEN, fail-closed | 차단(조직 vault일 때) |
| 주소 오염 2024 WBTC, 2025 USDT | 닮은 주소로 정상 이체 | M-LOOKALIKE | 차단(앞뒤 4글자가 같을 때) |
| Synthetify, Mango, Solend, 코드 버그(Wormhole, Cashio, Poly 2021, Ronin 2024, Loopscale) | Squads 밖 경로 또는 프로그램 버그 | 없음 | 불가 |

- Binance 줄의 판정은 같은 기법을 솔라나로 옮긴 재현(장면 6, 12-13 장면 D1) 기준이다. "거부"는 출금 주소록을 켠 금고의 SOL 지급에만 해당하고, devnet AQvb…(운영 설정)에서 증명자 서명이 붙은 0.25 SOL 지급이 사유 12로 거부되고 금고 잔액이 그대로인 것으로 확인했다(0.8.5). 그 금고에서도 공격자가 주소를 등록하고 대기 동안 아무도 알아채지 못하면 통과하고, 받는 주소가 계속 바뀌는 거래소 핫월렛 운영에는 등록 대기와 16개 한도 때문에 맞지 않는다. 토큰 출금은 여전히 "부분"이다(`docs/research/08-incidents-to-modules.md`의 표는 12-13 전 판정 그대로다). [사실] 실제 사건의 솔라나 출금 서명자 `5tzFkiKs…`는 System 소유의 일반 지갑이었다(`incident_evidence/binance_2026-10/README.md` Solana 장). 그 지갑에 가드가 붙을 자리는 없었다.

### 11.9 첫 측정 (11-30, LiteSVM, `docs/research/05-litesvm-r1-r3.md`)

환경: Windows 11, VS Build Tools 2022, Rust stable msvc 1.100.1, Agave 4.3.2 `cargo build-sbf`(platform-tools v1.57), litesvm 0.18.2. 가드 256,368바이트(당시).

| 확인 | 결과 | CU |
|---|---|---|
| R1: 가드 PDA가 `invoke_signed`로 Squads 승인, 거부, 실행을 부를 수 있나 | 된다 | 승인 30,077 / 거부 31,431 / 실행 41,339 |
| R1: 2-of-2에서 가드 한 표 거부로 끝나나 | 된다(Rejected) | |
| R1: 실행 권한 없는 사람이 Squads 직접 실행 | 막힌다(`Unauthorized` 6004) | |
| R2: 안쪽 멀티시그 vault가 바깥 안건에 투표(Squads → Squads) | 된다 | 29,017 |
| R3: CU 여유 | 가장 큰 거래 약 41k, 기본 한도 200k 안 | |
| 설치 | 구조 B 통과 | 15,670 |
| 정상 지급 5 SOL | 실행 | |
| Kiln형 stake Authorize | review 거부 | 31,431 |
| Binance형(솔라나로 옮긴 재현): 965,455 SOL system.transfer, 증명 없음 | review 승인, execute 사유 9, 받는 주소 잔액 없음 | 18,454 |

탈출 로컬(12-01, 정책 대기 1일, `06-exit-run-2026-12-01.txt`): 요청 없이 `exit` 6011, 요청 직후 6011, 1일 + 1초 뒤 실행자가 남지 않는 안건 6012(`NotOperable`), 관계없는 지불자의 올바른 안건 성공(41,320 CU), 2-of-2 → 1-of-1, 고객 혼자 1 SOL 지급 성공.

- [사실] 11-30 측정은 Squads 계정을 레이아웃대로 직접 써 넣었다(`multisig_create_v2`에 전역 설정과 수수료 금고가 필요해서). 투표, 거부, 실행은 실제 Squads 코드가 처리했다. 12-01부터의 장면은 계정을 손으로 쓰지 않는다.

---

## 12. 한계와 위험

### 12.1 알려진 한계 16개 (`docs/self-declaration.md` 3.2)

| 번호 | 한계 | 상태 |
|---|---|---|
| F1 | 증명자 신뢰: M-PROOF는 증명자 서명을 믿는다. 증명 메시지는 안건 메시지 해시에 묶이지만 증명자가 무엇을 보고 서명하는지는 KOVA 밖이다. 증명자가 같은 조작 데이터를 보면 뚫린다(Bitget, DMM형). 바이낸스형(솔라나로 옮긴 재현)을 포함한 핫월렛 사건의 판정이 "부분"인 이유. 12-13부터 출금 주소록을 켠 금고(새 주소 상한 0)에서는 증명자가 속아도 등록 안 된 주소로 가는 SOL 지급은 거부된다(0.8). 새 주소 상한이 0보다 큰 금고와 토큰 출금은 여전히 "부분"이고, 주소록을 켠 금고도 이미 지급했거나 등록한 주소가 목적지이면 증명자 신뢰에 기댄다 | 남음(출금 주소록을 켠 금고의 SOL은 12-13에 줄임) |
| F2 | 증명 면제의 대가: 새 주소 상한이 0보다 큰 금고에서, 증명이 요구되고 통과한 지급은 새 주소 상한을 받지 않는다. 증명이 붙으면 시간당 총 상한과 닮은 주소 검사만 남는다. 12-13부터 새 주소 상한 0인 금고에는 면제가 없다(`decide.rs` 한 줄) | 결정으로 받아들인 비용(12-03). 12-13에 상한 0인 금고는 제외 |
| F3 | B-L1, ALT 안건의 증명: 증명 메시지는 ALT에서 푼 키를 묶지 않는다. 증명자가 표를 풀어 확인해야 한다. 장면 없음 | 운영 규칙으로 둠 |
| F4 | B-L4, 통제형에서 바꾼 멀티시그의 지출 한도: 안건 번호 0이라 설치되고 spending limit으로 0.4 SOL이 가드 없이 나갔다(장면). 가드는 체인에서 spending limit이 없음을 증명할 수 없다 | 남음, 설치 순서(CLI S-SPEND)로 대응 |
| F5 | 늦춤의 감시 전제: 바깥 멤버 교체(M5), rent 수령자 변경(V2-20)은 탈출 대기 뒤, 새 주소 시간창(M7a)은 시간창 뒤 실행될 수 있다. 그 사이 고객이 알아채고 두 단계 취소로 거둬야 한다. 알아채는 수단은 가드 이벤트, ReviewRecord, `kova watch`이고 웹에는 없다 | 전제로 공개 |
| F6 | 권한 교체 등록의 정책 권한자 독립 전제: 정책 권한자가 고객과 같은 키나 사람이면 보호가 대기 후 실행과 거의 같아진다. 가드는 막지 않는다. 정책 권한자는 등록을 닫아 정상 교체를 멈출 수 있다 | 문서 전제(12-04 결정 4) |
| F7 | 정책 권한: 정책 권한자를 바꾸는 명령이 없다. 빼앗기면 재강화로 출금 동결이 이어질 수 있고, 그때 출구는 탈출이다. 탈출 대기를 늘리는 변경은 정책 지연 뒤 적용되므로 그 전에 탈출을 요청해야 한다 | 부분 대응 |
| F8 | 완화 대기 바닥 60초: 감시와 취소가 그 안에 일어나야 한다 | 남음 |
| F9 | 업그레이드 가능 상태: 가드 프로그램은 지금 업그레이드할 수 있다(12-05에도 두 devnet ID에 빌드 D를 다시 올림). 그 전까지 "KOVA도 가드를 못 바꾼다"고 말할 수 없다 | 남음, [결정 12-01] 감사 뒤 제거(미실행) |
| F10 | 업그레이드 내용: 업그레이드 안건은 지연하거나 거부할 수 있지만 새 코드가 악성인지는 판단하지 않는다 | 남음 |
| F11 | L1 남의 토큰 계정 rent: 금고가 남의 ATA를 만들면 상대가 닫아 rent(개당 약 0.002 SOL)를 가져간다. 한 건당 rent 한 개 | 남음 |
| F12 | 토큰 수량 상한과 닮은 주소 범위: 이미 지급한 토큰 계정으로 가는 대량 토큰 이체는 막지 않는다. M-LOOKALIKE는 앞뒤 4글자만 보고, 48칸도 돌아가 64곳 이상에 보내면 우회가 다시 된다 | 남음 |
| F13 | 정책 범위 안의 정상형 거래: 상한 아래 소액을 여러 번 빼는 경우 | 남음 |
| F14 | 미등록 프로그램: 등록 칸 4개 밖의 프로그램을 부르는 안건은 검증 불가로 멈춘다. 메인넷 표본 128건 중 61건(47.7%). 운영 경계이며 방지율이나 오탐률이 아니다 | [결정 12-03] 지금대로 |
| F15 | 해시 체인 제3자 검증 도구 없음 | 남음 |
| F16 | 진단의 빈칸과 Squads 바이너리 차이: 스코어러 규칙 일부(nonce, admin, 핫월렛)는 확인하지 못한다고 표시하고, 오프체인 사실은 진단할 수 없다. 로컬 실측의 메인넷 Squads 바이너리(슬롯 302582236)는 소스를 읽은 커밋(3a39735)보다 오래됐다 | 남음 |

12-13 출금 주소록에 딸린 한계 [사실] (`docs/research/20-address-book-2026-12-13.md` 6장, 0.8.7). 자기선언의 16개 번호에는 아직 넣지 않았다.

| 한계 | 상태 |
|---|---|
| 토큰 출금은 주소록 밖이다. 출금 주소록을 켠 금고에서도 증명자가 속은 토큰 이체는 처음 보는 토큰 계정으로 나갈 수 있고, 민트별 토큰 상한으로만 묶인다. 토큰의 Binance형은 "부분" | 남음(넓히는 비용은 [추정]으로 기록, 하지 않음) |
| 등록 대기를 아무도 보지 않으면 통과: 공격자가 정책 권한으로 주소를 등록하고 대기(운영 24시간 이상) 동안 아무도 알아채 취소하지 않으면 그 주소로는 나간다. F5와 같은 감시 전제 | 전제로 공개 |
| 등록 주소 16개: 지급 주소 목록 16칸을 같이 쓴다. 넘치면 오래된 주소부터 밀려나 다시 등록(다시 대기)해야 한다 | 남음 |
| 받는 주소가 계속 바뀌는 곳(거래소 핫월렛 같은)에는 맞지 않는다: 새 주소마다 등록 대기가 들고 16개 한도가 있다 | 남음 |
| 대기 칸 하나: 프로토콜 등록과 주소 등록이 한 칸을 같이 써 한 번에 하나만 기다린다(6027) | 남음 |
| CLI에 주소록을 기본으로 켜는 설정이 없다. 설치 때 새 주소 상한 0을 직접 줘야 하고, 설치 뒤 정책 변경 명령은 CLI에 없다 | 남음 |
| 운영 하한(AQvb…)에서 등록 적용과 그 뒤 지급은 devnet에서 돌리지 않았다(24시간 대기). 적용 가능 시각과 이른 적용 거부(6009)까지만 확인했고, 적용은 개발 모드와 로컬에서 확인했다 | 기록 범위 |

### 12.2 막지 못하는 것 (`docs/explainer.md` 7.4)

- 가드 정책 범위 안의 정상형 거래(상한 아래 소액 여러 번).
- 통제형으로 만들어 spending limit을 붙인 뒤 autonomous로 바꾼 멀티시그(B-L4). CLI 진단만 잡는다.
- 탈출 안건이 기존 멤버(투표권이 없던 키 포함)에게 모든 권한을 주는 것(B-I1, 멤버 둘인 구조 B에서는 해당 없음).
- 남의 ATA rent(L1).
- 바깥 vault 밖에 있는 키와 자산. 개인 지갑, 단일 핫키, MPC 키에 있는 자산은 체인이 강제할 수 없다.
- controlled 멀티시그(스코어러가 치명으로 경고만).
- 가드 프로그램의 업그레이드 권한 자체가 털린 경우(불변 배포 전까지).
- 프로그램 코드 버그, 오프체인 키 관리, 개발자 PC 감염 자체.
- Token-2022 transfer hook(범위 밖).
- 증명자가 같은 조작 데이터를 믿는 경우(F1). 12-13부터 출금 주소록을 켠 금고의 SOL 지급은 등록 안 된 주소로는 이 경우에도 거부된다. 새 주소 상한이 0보다 큰 금고와 토큰 출금은 여기에 남는다.
- 출금 주소록을 켠 금고에서 이미 지급했거나 등록한 주소로 가는 출금, 그리고 대기 동안 아무도 취소하지 않은 등록(12.1의 12-13 한계).

### 12.3 가용성 비용 (`docs/explainer.md` 7.5)

| 비용 | 내용 |
|---|---|
| 단계가 하나 늘어남 | 모든 실행이 review와 execute를 거쳐 거래 수와 수수료가 늘어난다 |
| 증명 운영 | 증명이 필요한 지급(기준을 넘는 SOL 출금, 금액을 모르는 등록 프로토콜 출금, 처음 보내는 토큰 계정으로의 토큰 지급)마다 증명자가 서명해야 한다. 증명자가 멈추면 이 세 가지만 멈춘다 |
| 지연 | 권한 변경을 지연으로 두면 기다린다. 가드 제거는 데모 기본 7일(최소 24시간) |
| 가드 장애 = 실행 정지 | fail-closed라 가드 버그면 일반 실행이 멈춘다. 출구는 모듈과 무관한 탈출뿐이고 대기 동안은 멈춰 있다 |
| 코드 고정의 대가 | 불변 배포 뒤에는 버그 수정과 새 모듈을 기존 가드에 넣을 수 없다. 고객이 탈출 후 재설치로 옮긴다. 모듈 켜고 끄기와 값 바꾸기는 바로 된다 |
| 오탐 | 정상 안건이 거부될 수 있다. Observe로 먼저 운영 |
| 도입 | 자산과 권한을 바깥 vault로 옮겨야 한다. 새 멀티시그에만 설치 |
| 멤버 구성과 rent 수령자 변경 | 탈출 대기만큼 기다린다. 바깥 멤버를 급히 빼야 할 때도 같다 |
| 설정 변경 뒤 옛 안건 | 사유 28. 다시 올려야 한다 |
| 새 거래처 첫 시간창 | 첫 SOL 지급 뒤 시간창 동안 새 주소 상한을 받는다 |
| 출금 주소록의 등록 대기(12-13) | 출금 주소록을 켠 금고는 새 거래처로 SOL을 보내기 전에 등록하고 완화 대기(운영 24시간 이상, 탈출 대기 7일 금고는 7일)를 기다린다. 등록 주소는 16개까지이고, 프로토콜 등록과 한 번에 하나씩이다 |
| ALT 안건 | 표 계정을 넘겨야 하고 CU가 늘어난다 |
| 미등록 프로그램 | 메인넷 표본 128건 중 61건(47.7%)이 review에서 멈춘다(운영 경계) |
| 8곳 이상 묶음 지급 | execute 약 26.8만 CU. compute budget으로 한도를 올려야 한다 |
| 정상 업그레이드 | `auth_response` 2면 등록, 아니면 정책 변경이 필요하다 |

### 12.4 KOVA에 맡길 때의 위험 (`docs/explainer.md` 8장)

| 위험 | 상태 | 요지 |
|---|---|---|
| KOVA가 서명을 안 해 줘서 멈춤 | 구조로 해결 | 가드는 서버가 아니라 체인 위 PDA. `review`, `execute`, `exit`는 누구나 호출 |
| KOVA가 돈을 빼 감 | 구조로 해결 | 가드는 안건을 만들 수 없고 2-of-2라 고객 승인 없이 아무것도 실행 안 됨. 최악은 막기 |
| 가드 업그레이드로 나쁜 코드 주입 | 결정됨, 아직 미실행 | 감사 뒤 업그레이드 권한 제거(`set-upgrade-authority --final`). 지금은 업그레이드 가능 |
| 가드 버그로 실행이 멈춤 | 구현, 실측 | 모듈과 무관한 탈출. 요청 → 대기 → 누구나 실행 |
| 정책 권한이 털림 | 부분 대응, 교체 수단 없음 | 완화는 지연 + 이벤트, 바닥 아래 불가, 탈출 안건은 고객 승인 필요, 탈출 요청은 고객 멤버의 것. 강화로 출금을 멈추는 것은 남음 |
| 출금 증명자가 멈추거나 거부 | 정책으로 대응 | 증명이 필요한 지급 세 가지만 멈춤. 증명자는 고객 쪽 독립 담당자 권장 |
| 출금 증명자가 속아 서명(Binance형, 솔라나로 옮긴 재현) | 출금 주소록을 켠 금고의 SOL은 거부, 그 밖은 부분(12-13) | 출금 주소록을 켠 금고는 등록 안 된 주소로 가는 SOL 지급을 증명이 있어도 거부(사유 12). 새 주소 상한이 0보다 큰 금고는 시간당 총 상한까지, 토큰은 민트별 토큰 상한까지 나갈 수 있음 |
| 정상 업무 오탐 | 운영으로 대응 | 사유 코드 기록, Observe 먼저 |
| KOVA 회사가 사라짐 | 코드 고정 후 성립 | 가드는 체인 위에서 그대로. 고정 전에는 완전히 성립하지 않음 |

- 정책 권한이 털렸을 때 두 경우 [사실] (`docs/explainer.md` 8.5):

| 경우 | 고객이 할 수 있는 것 | 공격자가 할 수 있는 것 |
|---|---|---|
| 키가 복사됨 | 완화 대기 중 `cancel_policy`나 즉시 강화. 탈출 요청(공격자가 취소 못 함) | 완화를 다시 걸기, 재강화로 출금 멈추기. 탈출 요청과 취소는 못 함 |
| 권한을 완전히 빼앗김 | 정책 취소와 강화 수단 없음, 정책 권한자 교체 불가. 탈출 요청은 그대로 가능 | 정책을 바닥까지 완화(지연 뒤). 탈출 요청은 못 함 |

- 12-13부터 정책 권한으로 출금 주소 등록도 요청할 수 있다. 출금 주소록을 켠 금고에서 공격자가 자기 주소를 등록하면 완화 대기 뒤 그 주소로 SOL이 나갈 수 있다. 대기 중 요청은 `ChangeProposed`와 `kova watch`로 보이므로, 키가 복사된 경우는 정책 권한자가 `cancel_change(3)`으로, 권한을 빼앗긴 경우는 고객 멤버의 탈출 요청으로 대응한다.
- 장면 T1(12-03): 탈출 권한을 나누기 전에는 같은 키를 쥔 공격자가 고객의 탈출 요청을 두 번 모두 취소했다. 나눈 뒤에는 공격자의 요청과 취소가 6014로 거부되고 고객은 탈출 대기 안에 빠져나갔다. 상한 0 재강화로 출금이 멈추는 것은 그대로다. 금고에서 나간 돈은 두 경우 모두 0이다.
- [주의] 탈출 기능으로 `GuardConfig`가 8바이트(`exit_ready_at`) 늘어나는 등, 빌드마다 계정 레이아웃이 바뀌었다. devnet의 예전 설정 계정(1,121, 981바이트)은 지금 코드로 읽히지 않는다. 메인넷 배포 전이라 문제는 없다고 문서는 적는다.

---

## 13. 빌드와 배포

### 13.1 도구 버전

| 도구 | 버전 | 근거 |
|---|---|---|
| Rust 호스트 | stable-x86_64-pc-windows-msvc, rustc 1.100.1 | `scripts/env-msvc.sh`, 로컬 `rustc --version` |
| Solana CLI | 4.3.2 (Agave) | 로컬 `solana --version` |
| `cargo-build-sbf` | 4.4.0, platform-tools v1.57 | 로컬 `cargo-build-sbf --version` |
| `anchor-lang` | =1.2.2 | `programs/kova_guard/Cargo.toml`, `Cargo.lock` |
| `litesvm`(하니스) | =0.18.2 (`precompiles` 기능 없음) | `harness/Cargo.toml` |
| `solana-address`(CLI, wasm) | ~2.7.0 | `cli/Cargo.toml`, `crates/kova_wasm/Cargo.toml` |
| `ureq` | =2.12.1 | CLI, 하니스 |
| `tiny_http` | =0.12.0 | CLI 웹 |
| 릴리스 프로필 | `overflow-checks = true`, `lto = "fat"`, `codegen-units = 1` | 루트 `Cargo.toml` |
| 작업 공간 | `crates/kova_rules`, `crates/kova_wasm`, `programs/kova_guard`, `harness`, `cli` | 루트 `Cargo.toml` |

### 13.2 Windows 전제

- 작성 환경은 Windows(Git Bash)다.
- `scripts/env-msvc.sh`: VS Build Tools 2022(C++ 작업) 설치 뒤 source. `RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-msvc`, PATH에 `~/.cargo/bin`과 `~/.local/share/solana/v4.3.2/solana-release/bin`. MSVC 호스트 툴체인은 LiteSVM의 dlltool 문제를 피하려고 쓴다(파일 주석).
- `scripts/env.sh`: windows-gnu 툴체인의 self-contained 경로와 Solana 4.3.2를 PATH에 넣는다. 가드 빌드용(개발 인계 기록).
- 두 스크립트의 PATH는 이 PC 기준이라 다른 환경에서는 바꿔야 한다(`README.md`).
- [12-07 수정됨] `docs/cli.md`는 "macOS/Linux는 `scripts/env.sh`"라고 썼지만, `scripts/env.sh`는 `stable-x86_64-pc-windows-gnu` 경로를 쓰는 Windows용 스크립트다(`scripts/env.sh` 2행). 12-07에 두 스크립트 모두 Windows용이고 맥과 리눅스는 따로 설정해야 한다고 고쳤다.

### 13.3 명령

```bash
source scripts/env-msvc.sh

cargo test -p kova_rules                 # 규칙 엔진 45
cargo test -p kova_cli                   # CLI 39 (모의 RPC)
cargo test -p kova_wasm                  # wasm 5
scripts/devnet.sh build                  # 가드 운영 빌드 -> target/deploy/kova_guard.so
scripts/devnet.sh build-dev              # 가드 개발 모드 빌드(--features dev)
bash scripts/build-web.sh                # kova_wasm -> web/kova.wasm (wasm32-unknown-unknown)
cargo build --release -p kova_cli        # CLI (웹 파일과 wasm을 바이너리에 담음)
cargo build --release -p kova_harness    # 하니스

KOVA_RUN_DATE=$(date +%F) ./target/release/live local      # 장면 1~25 로컬
KOVA_RUN_DATE=$(date +%F) ./target/release/live attacks    # 공격 장면
KOVA_RUN_DATE=$(date +%F) ./target/release/live rotation   # 장면 26~30 로컬
```

- `scripts/build-web.sh`: `cargo build -p kova_wasm --release --target wasm32-unknown-unknown` 뒤 `web/kova.wasm`으로 복사하고 크기를 출력한다.
- CLI는 `include_bytes!("../../web/kova.wasm")` 등으로 웹 파일을 담으므로 웹을 먼저 빌드해야 한다.
- `.claude/launch.json`에는 `target/release/kova.exe web --port 8765` 설정이 있다.

### 13.4 개발 모드 표식

| 구분 | 운영 | 개발 모드(대기 단축) |
|---|---|---|
| 정책 완화 대기 바닥 | 60초 | 10초 |
| 탈출 대기 바닥 | 24시간 | 120초 |
| 가드 빌드 | `scripts/devnet.sh build` | `scripts/devnet.sh build-dev` |
| 배포 | `deploy`(개발 빌드면 거부) | `deploy-dev`(운영 빌드면 거부) |
| 하니스 | 그대로 | `KOVA_DEV=1` |
| 보고서 | `07-live-*.md` | `07-live-dev-*.md`, 제목에 "개발 모드(대기 단축)" |

- 판정 코드 경로는 같고 바닥 상수만 다르다(`decide::FLOORS`와 `decide::DEV_FLOORS`).
- 개발 빌드 바이너리에는 `KOVA-DEV-BUILD` 문자열이 들어간다. `scripts/devnet.sh`는 `grep -aq KOVA-DEV-BUILD target/deploy/kova_guard.so`로 확인하고, 하니스는 로컬 파일이나 배포된 ProgramData를 읽어 확인한다.
- `prod-id`와 `dev`를 같이 켜면 컴파일 오류, 하니스에서 `KOVA_PROD_ID=1`과 `KOVA_DEV=1`을 같이 쓰면 실행 거부.
- CLI와 웹은 늘 운영 값을 쓴다.

### 13.5 `scripts/devnet.sh` 하위 명령

| 하위 명령 | 하는 일 |
|---|---|
| `build` | `programs/kova_guard`에서 `cargo build-sbf`(운영 바닥) |
| `build-dev` | `cargo build-sbf --features dev` |
| `deploy` | 개발 빌드면 거부(종료 2). 잔액 확인 뒤 `solana program deploy target/deploy/kova_guard.so --program-id target/deploy/kova_guard-keypair.json --with-compute-unit-price 1000`, 이어서 `solana program show 74kJ…` |
| `deploy-dev` | 운영 빌드면 거부. 같은 배포 |
| `deploy-prod` | `cargo build-sbf --features prod-id`로 빌드, 개발 표식이 있으면 거부, 둘째 ID 키로 배포, 다시 기본 빌드로 되돌림 |
| `run` | `live devnet`(장면 0~11. 개발 모드면 탈출까지) |
| `exit` | `live devnet-exit`(장면 12, 1단계보다 24시간 이상 뒤) |
| `extra` | `live devnet-extra`(13~21) |
| `modules` | `live devnet-modules`(22~24) |
| `exit-demo` | `live devnet-exit-demo`(25, 개발 모드 전용) |

- devnet RPC는 `KOVA_DEVNET_RPC`(기본 `https://api.devnet.solana.com`). 지불자 키는 저장소 밖 `.keys/` 아래의 devnet 전용 버리는 키(gitignore). 배포에 약 4 SOL이 필요하다고 스크립트 주석이 적는다.
- `KOVA_RUN_DATE`가 이미 있으면 그 값을 쓴다(12-03 변경, 같은 날 앞선 기록을 덮지 않으려고).
- devnet 배포와 거래는 사용자 승인으로만 한다(개발 인계 기록).

### 13.6 키와 비밀 값

- 키 파일은 저장소에 넣지 않는다(`.gitignore`: `*.keypair.json`, `.keys/`, `target/`, `fixtures/`). 이 문서도 키 내용을 담지 않는다.
- 전용 RPC 주소는 환경 변수로만 넘기고, CLI와 웹 출력에는 호스트만 나온다.
- [12-07 수정됨] `README.md` "구성" 표는 `fixtures`에 메인넷 Squads 바이너리와 devnet 전역 설정 사본이 있다고 썼지만, `.gitignore`가 `fixtures/`를 제외해 저장소에는 `fixtures/rotation_target/`의 원본 파일만 있다. 12-07에 표를 고치고 README "fixtures 받기"에 두 파일을 받는 명령(`solana program dump`, 전역 설정 PDA `BSTq9w3kZwNwpBXJEvTZz2G9ZTNyKBvoSeXMvwb4cNZr`의 `solana account`)을 적었다.

### 13.7 맥에서 빌드할 때 [추정]

맥에서 빌드한 기록은 없다. 아래는 11-27 읽기 전용 조사(`docs/research/01-mac-toolchain.md`)의 내용이고 실제로 확인하지 않았다.

- 조사 당시 권장 고정: Agave CLI 4.4.1, platform-tools v1.57(`cargo-build-sbf` 4.4.0), Rust 호스트 1.97.1 이상(litesvm 0.18.x MSRV), anchor 1.2.2(macOS arm64 사전 빌드), litesvm =0.18.2.
- Anchor 1.2.2 `anchor init` 템플릿은 rust-toolchain을 1.89.0, litesvm 0.15.0으로 고정해 충돌한다고 적었다. 이 저장소는 `anchor init` 템플릿을 쓰지 않고 `cargo build-sbf`를 직접 부른다.
- `scripts/env*.sh`는 Windows 경로라 그대로 쓸 수 없다. 맥에서는 PATH를 따로 잡아야 한다.
- 이 저장소의 실측은 Solana CLI 4.3.2로 했다. 4.4.1에서 같은 바이너리 해시가 나오는지는 확인하지 않았다.

---

## 14. 결정 기록과 이력

### 14.1 빌드 세대

| 세대 | 언제 | 무엇이 들어 있나 | 바이너리(sha256 앞 16자) | devnet |
|---|---|---|---|---|
| (첫 측정) | 11-30 | 구조 B, review, execute(11.9의 장면). 세부 구성은 첫 커밋 `2509ffe` | 256,368바이트(해시 기록 없음) | 없음 |
| A | 12-01 | + 탈출 경로. UseExitPath, M-TOKEN, M-LOOKALIKE 전 | 기록 없음 | 74kJ… 운영 바닥(12-01~02) |
| B | 12-02 | + UseExitPath(본부 리뷰 12-01), M-TOKEN, M-LOOKALIKE, 등록 프로토콜 출금형, 개발 모드 | 12-03 수정 전 운영 빌드 `46062acdbbc7e36f` | 74kJ… 개발 모드(12-02), AQvb… 운영 바닥(12-03~04, V4) |
| (1차 수정) | 12-03 | 메시지 서명자 제한(사유 27), SOL과 토큰 분리 | `ab8bb3da257ce313` | |
| (3차 수정) | 12-03 | + H1, H2, M2, M4, M7a, ALT(2차), M7b, M3, V2-07, M5, V2-20(3차) | `0e6c37fe450800a9` | |
| (V1b 뒤) | 12-03 | + B-H1, B-M1, B-L2 수정 | `864087f4ee1b8e73` | |
| (두 단계 취소) | 12-03 | + `request_cancel`, 6017 | `d13ba7ae1be58565` | |
| (탈출 권한 분리) | 12-03 | + `ExitAuth`, `kova watch` | `3d455eaf96be7a52` | |
| C | 12-03 | + 증명 면제(규칙 크레이트만) | 운영 `fa5e9a60875dce7f`, 개발 `bd1b82c9faeda2c8`. 증명 면제 전 개발 빌드 `3346d65c5ec78534` | 74kJ… 개발 모드(12-03) |
| D | 12-04 | + 권한 교체 등록(사유 29, `register_rotation`, `close_rotation`, 6018), 이벤트 2개, 6019. 커밋 `b26e4b7` | 운영 `2823767fe648d045`(402,896바이트), 개발 `776fab0cf928b877`(403,064), 둘째 ID 운영 `0baf99255f2078c5`(402,896) | 74kJ… 개발 모드, AQvb… 운영 바닥(12-05~07) |
| 레이아웃 3 | 12-12 | + 약점 F1~F16, F19 보완, 장부 계정, 교체 대기(0.6). 커밋 `7ef1a20` | 74kJ… 개발 `36bc926f3018d600`(481,120바이트), AQvb… 운영 `4bf7c1eaab8221bc`(480,960) | 74kJ… 개발 모드, AQvb… 운영 하한(12-12) |
| **출금 주소록 (지금)** | 12-13 | + 상한 0이면 증명 면제 없음, 주소 등록(종류 3), 6027, 6028, `kova dest`(0.8). 레이아웃 3 계정 크기 그대로. 커밋 `4a6a667` | 74kJ… 개발 `9b6cb58d9709f7c0`(486,000바이트, 슬롯 532492592), AQvb… 운영 `1bd4ac28b888c4db`(485,840, 슬롯 532492242) | 74kJ… 개발 모드, AQvb… 운영 하한(12-13) |

- [사실] D는 계정 레이아웃과 `initialize` 계정 목록이 B와 달라 devnet의 B 빌드와 바꿔 쓸 수 없다(`docs/explainer.md` 7.1).
- [사실] V4(AQvb… 빌드 B) 실행 시각(12-03 09:26~09:30)이 V1, V2 공격 장면(10:03)과 결함 수정보다 앞서므로 B다. 12-02 개발 모드 배포와 소스가 같은지는 해시로 확인하지 않았다.

### 14.2 주요 결정 (날짜순)

| 날짜 | 결정 | 내용 | 근거 |
|---|---|---|---|
| 11-27 | 방향 | 호환성보다 사회공학 대응 보안성을 우선한다. 가용성은 계속 고려한다 | `docs/adoption-compatibility.md` 7장 |
| 11-30 이전 | 구조 B | 바깥 2-of-2, 가드만 Execute. 다른 선택지(스펙 2.2) 대신 추천안 | `docs/dev-spec-v0.2.md` 2장 |
| 12-01 | 불변 배포 + 누구나 탈출 | 감사 뒤 업그레이드 권한 제거(가안). 떠나는 길은 KOVA, 모듈, 분류기에 기대지 않는다: 요청, 대기(바닥 24시간, 공개), 누구나 마무리. 다중 서명 + 긴 대기 업그레이드 안은 KOVA 쪽 서명자를 계속 믿어야 해서 뺐다 | `lib.rs` 514~517행 주석, `docs/explainer.md` 8.4 |
| 12-01 | UseExitPath | review가 가드 제거 안건에 표를 던지지 않는다(본부 리뷰: 대기 중 아무나 review로 탈출 안건을 죽일 수 있었음) | `lib.rs` 135~137행 |
| 12-02 | 개발 모드 | 시험에서 긴 대기에 막히지 않도록 바닥만 줄인 빌드. 표식과 배포 거부 | `README.md`, `scripts/devnet.sh` |
| 12-03 | 1차 결함 수정 | 메시지 서명자를 금고와 임시 서명자로 제한(사유 27), Squads로 넘기는 서명 표시 끔, SOL과 토큰의 아는 주소 분리 | `11-defect-fixes` 1장 |
| 12-03 | 2차 "추천대로 진행" | H1 고객 서명 설치(6014), H2 탈출 대기 변경은 늘 대기, M2 막힌 안건 취소 명령, M4 안건 번호 0만 설치(6015), M7a 첫 SOL 지급 뒤 시간창, ALT 표를 받아 온체인 해석(6016). 미등록 프로그램은 지금대로 | `11-defect-fixes` 6장 |
| 12-03 | 3차 "커버 가능한 것만" | M7b 지문 48칸, M3 탈출에 새 키 금지, V2-07 stale 막기(사유 28), M5와 V2-20 탈출 대기만큼 늦춤, H2 정책 지연 ≤ 탈출 대기, L1은 한계로 문서화 | `11-defect-fixes` 7장 |
| 12-03 | V1b "재현하고 고쳐" | B-H1(Observe가 실행자 추가 승인) 고침, B-M1(모드 완화로 늦춤이 사라짐) 고침, B-L2(CloseAccount 기준) 고침. B-L4, B-L1은 한계로 문서화 | `11-defect-fixes` 8장 |
| 12-03 | 두 단계 취소 "그렇게 진행" | `cancel_proposal`을 2단계로 바꾸고 1단계 `request_cancel` 추가. 요청 표시는 ReviewRecord 1바이트. B-L1은 지금대로 | `11-defect-fixes` 9장 |
| 12-03 | 줄다리기와 늦춤 장면 "장면 만들어" | 코드 변경 없이 T1, 늦춤 대응 장면 추가 | `11-defect-fixes` 10장 |
| 12-03 | 탈출 권한 분리와 감시 "둘 다 만들어" | `request_exit`, `cancel_exit`를 정책 권한자에서 고객 멤버로. `kova watch` 추가 | `11-defect-fixes` 11장 |
| 12-03 | "증명이면 면제" | 증명이 요구되어 통과한 지급은 새 주소 상한 면제(1a: 누적에도 안 넣음, 2a: 요구된 경우만). 12-13부터 새 주소 상한이 0보다 클 때만(아래 12-13 줄) | `11-defect-fixes` 12장 |
| 12-04 | 권한 교체 등록과 결정 5개 "알아서 정해" | 1 등록과 닫기를 이벤트로(체인과 계정 목록 그대로), 2 정책 값 0~2만 저장(6019), 3 만료는 그대로, 4 정책 권한자 독립성은 문서 전제, 5 `kova watch` 등록 표시 | `11-defect-fixes` 13장 |
| 12-04 | 설치 판정 분리 | `install_check`, 종료 코드 0은 ready나 installed만. 조회 실패는 판단 불가 | `docs/cli.md` |
| 12-04 | 점수 정리 | 같은 규칙은 한 번만 감점, 1-of-1도 S-LOW-TH | `scorer.rs` |
| 12-05 | 빌드 D devnet 재측정 | 사용자 "모두진행"(본부 경유). 두 프로그램에 재배포 | `12-devnet-build-d` |
| 12-13 | 점수 체계 v2 | 감점은 심각도로만(40, 20, 10), 치명 39점 상한, 확인 못 한 규칙은 최저 점수로, 규칙마다 근거 한 줄 | `scorer.rs`, `docs/research/19-score-system-2026-12-13.md` |
| 12-13 | 가드가 막음 조건 | 모듈이 켜져 있고(Enforce) 탈출 요청이 없을 때만 감점하지 않음 | `scorer.rs` `GuardProtection` |
| 12-13 | 점수는 숫자로만 | 글자 등급을 화면과 문서에 쓰지 않는다(덱의 막는 범위 "1~5등급"과 겹침) | 사용자 결정(본부 경유) |
| 12-13 | 출금 주소록 "진행해" | 새 주소 상한 0인 금고는 등록 안 된 주소로 가는 SOL 지급을 증명이 있어도 거부. 12-03 "증명이면 면제"는 상한이 0보다 클 때만. 주소 등록은 완화와 같은 대기, 이벤트, 취소 가능. 레이아웃 3 크기 유지. 토큰은 하지 않음(제출 일정 위험) | 사용자 승인(본부 전달), `docs/research/20-address-book-2026-12-13.md` |

### 14.3 커밋 목록 (`git log`)

| 커밋 | 시각(KST) | 메시지 |
|---|---|---|
| `2509ffe` | 2026-12-01 08:50:58 | Initial commit: Kova guard (structure B) with R1-R3 LiteSVM results |
| `72231d0` | 2026-12-01 10:41:08 | 스코어러 CLI, 진단 웹 화면, 가드 탈출 경로 추가 |
| `69d6783` | 2026-12-01 13:10:33 | 진단 화면 문구 정리와 한 화면 한 섹션 넘김 적용 |
| `b26e4b7` | 2026-12-04 15:12:21 | 가드 결함 수정, 설치 판정, watch, 권한 교체 등록, 진단 웹 갱신 (12-02~12-04) |
| `da28ac2` | 2026-12-07 08:50:54 | 빌드 D devnet 재측정, 24시간 탈출, 권한 교체 장면, 12-07 회귀 (12-05~07) |
| `8f14b53` | 2026-12-07 09:12:39 | 문서 어긋남 정리 (8판 채점 R8) |
| `db29829` | 2026-12-07 09:18:20 | 자기선언 3판(T05)을 docs/self-declaration.md로 추가 |
| `c077a55` | 2026-12-07 10:00:44 | 백서 추가와 코드 대조로 찾은 문서 어긋남 수정 |
| `6204b07` | 2026-12-07 10:24:11 | 진단 웹 재현 기록을 빌드 D devnet 기록으로 갱신 (Codex) |
| `0c5f351` | 2026-12-07 13:12:41 | 운영 하한 AQvb…에서 권한 교체 등록 장면 26~30 devnet 기록 (38/38) |
| `48c0676` | 2026-12-07 14:24:32 | devnet 개발 모드 74kJ… 장면 0~12 재실행 기록 두 개 (각 62/62) |
| `c24170f` | 2026-12-07 14:33:24 | README AI 도구 사용에 진단 웹 Codex 사용 표기 |
| `522e09b` | 2026-12-07 15:42:18 | 공개 레포에서 내부 자료와 메모 제외 |
| `7ef1a20` | 2026-12-13 11:29:14 | 가드 프로그램 레이아웃 3과 점수 체계 v2 |
| `5e2b183` | 2026-12-13 11:29:15 | CLI 가드 자동 확인, 점수 근거 출력, 실거래 명령 |
| `b386379` | 2026-12-13 11:29:15 | 진단 웹 점수 화면과 덱 톤 맞추기 |
| `11e1dc6` | 2026-12-13 11:29:16 | 설치 웹 추가와 독립 증명자 수정 |
| `ce79799` | 2026-12-13 11:29:16 | 하네스 장면과 devnet 기록 문서 |
| `ee4055e` | 2026-12-13 11:53:20 | 점수를 숫자로만 표시하고 절대 표현 완화 |
| `7db160b` | 2026-12-13 11:53:21 | 설명서와 백서 v3: 점수 체계 v2 감점 표 |
| `4a6a667` | 2026-12-13 13:24:27 | 출금 주소록: 새 주소 상한 0과 주소 등록 지연 |

- 원격 저장소는 없다(개발 인계 기록).
- AI 도구 사용: 설계와 결정은 참가자가 했다. 코드 작성, 빌드와 실행, 문서 정리에 Anthropic의 Claude Code를 썼다. 제품 안에서는 AI가 판정하지 않는다(`README.md`).

---

## 15. 로드맵

### 15.1 결정됨, 아직 하지 않음

| 항목 | 내용 | 근거 |
|---|---|---|
| 감사 뒤 불변 배포 | 업그레이드 권한을 없애(`set-upgrade-authority --final`) 코드를 고정. 그 뒤 버그 수정과 새 모듈은 새 버전 프로그램으로 나가고, 고객은 탈출 후 재설치로 옮긴다 | 12-01 결정(가안), `docs/explainer.md` 8.4 |
| 메인넷 배포 | 하지 않았다. 불변 배포 전에 "KOVA도 가드를 못 바꾼다"고 말하지 않는다 | `README.md` |

### 15.2 남은 기록과 확인

문서들이 "없다", "확인하지 않았다"로 적은 것을 모았다.

| 항목 | 지금 상태 | 근거 |
|---|---|---|
| B-L1(ALT 안건의 증명) 장면 | 없음 | `docs/self-declaration.md` 4.3 |
| 공격 장면 devnet 전체 | 거래 링크까지 남은 것은 B-M2, D-M5-inner뿐. H1, H3, M1, V2-05, B-H1은 판정 줄만. 나머지는 로컬만. 지불자 잔액 1.187 SOL이라 전체를 다시 돌리려면 devnet SOL이 더 필요 | `12-devnet-build-d` 5장 |
| B-M2의 실제 3601초 대기(devnet) | 건너뜀 | 같음 |
| 해시 체인 제3자 검증 도구 | 없음 | F15 |
| Observe 운영 기록(실제 고객 거래로 오탐 재기) | 없음 | `09-false-positive` 한계 |
| 빌드 C의 운영 바닥 devnet 기록 | 없음(D로 대신함) | 개발 인계 기록(공개 레포 밖) |
| 웹의 빌드 D 반영(재현 기록 섹션 숫자) | 12-03 빌드 C 기록 그대로 | 9.2 [주의] |
| AQvb…와 로컬 운영 빌드의 바이트 비교 | 안 함 | `12-devnet-build-d` 1장 |
| 실제 체인의 B-L4 모양 멀티시그에 CLI | 안 함(모의 RPC만) | `docs/explainer.md` 7.4 |
| 운영 하한(AQvb…)에서 출금 주소 등록 적용과 그 뒤 지급 | 안 함. 등록 대기 중(2026-12-14 12:49 KST부터 적용 가능). D1 금고에 0.26 SOL이 묶여 있음 | `20-address-book-2026-12-13.md` 8장 |
| 출금 주소록 업그레이드 뒤 권한 교체 등록 장면 26~30 | 안 돌림(업그레이드 권한을 가진 대상 프로그램 없음) | 같은 문서 5장 |
| `kova dest`로 실제 거래 보내기 | 안 함. devnet `2xCv…`에서 보내지 않는 경로만. 모의 RPC 테스트 없음 | 같은 문서 2장 |
| 출금 주소록의 토큰 확장 | 안 함(판단만, [추정] 비용 기록) | 같은 문서 6장 |
| `docs/research/08-incidents-to-modules.md`, `docs/self-declaration.md`의 Binance 판정 | 12-13 전 판정("부분") 그대로. 출금 주소록을 켠 금고의 SOL 거부는 반영 안 됨 | 이 문서 11.8, 12.1 |

### 15.3 코드와 문서가 "다음 단계"로 적은 것

이 백서가 새로 제안하는 것이 아니라, 코드 주석과 문서에 이미 있는 것이다.

- `--trace` AI 코드 추적: 자리만 있다. 연결되더라도 참고용이고 점수와 판정에 반영하지 않는다(`cli/src/trace.rs`).
- durable nonce 진단: "멤버 거래 기록 분석은 다음 단계"(`collect.rs` 확인 범위 문구). S-NONCE-EXT, S-NONCE-MEM을 실제로 채우는 일.
- 단일 키 지갑(핫월렛) 진단: "단일 키 지갑 진단은 다음 단계"(`collect.rs`). S-HOT-NOPROOF.
- 프로토콜 admin 진단: 프로토콜마다 위치가 달라 `--trace` 대상(`collect.rs`).
- `kova watch` 증분 조회: 없음(`docs/cli.md`).
- 새 모듈: 사건 하나의 교훈을 규칙 행으로 더한다(`scorer.rs` 머리말 "adding an incident's lesson = adding rows"). 불변 배포 뒤에는 새 프로그램 버전으로.
- 멤버가 셋 이상인 구조 B에서 "누구를 고객으로 볼지"를 따로 정할지: 정하지 않았다(`11-defect-fixes` 11.2).

### 15.4 비전 (문서에 적힌 범위 안에서)

- 서명 호스트 층에서 쓰이는 원칙(fail-closed, 1회용 승인, 해시 체인 기록, 관찰 → 차단 단계)을 체인의 실행 단으로 이어 간다(`docs/explainer.md` 2.1).
- 사고가 나면 기법 단위로 쪼개 규칙으로 만들고, 같은 기법이 다시 쓰일 자리를 먼저 닫는다. 가드와 진단 도구가 같은 규칙 엔진을 공유한다(웹 "사고와 규칙" 섹션).
- 코드 고정 뒤에는 KOVA 회사가 없어도 가드와 탈출이 체인 위에서 그대로 동작한다(`docs/explainer.md` 8.1).

---

## 부록 A. 용어집

| 용어 | 뜻 |
|---|---|
| 구조 B | 고객 멤버와 가드 PDA를 바깥 Squads 멀티시그로 묶고 실행 권한을 가드에만 두는 배치(4.1) |
| 바깥 멀티시그 | 가드가 멤버로 들어간 Squads 멀티시그. 자산과 권한은 그 vault에 있다 |
| 안쪽 멀티시그 | 고객의 기존 Squads 멀티시그. 그 vault PDA가 바깥 멀티시그의 고객 멤버가 된다 |
| 고객 멤버 | 바깥 멀티시그에서 가드가 아닌 Vote 멤버 |
| 가드 서명자 PDA | `["signer", 바깥 멀티시그]`. 데이터 없음. `invoke_signed`로만 서명 |
| 정책 권한자 | `policy_authority`. 정책 설정, 취소, 권한 교체 등록 |
| 증명자 | `attester`. 대량 출금 증명 메시지에 Ed25519 서명 |
| review | 안건이 Active일 때 내용을 판정하고 가드 표를 던지는 명령 |
| execute | 안건이 Approved일 때 다시 검사하고 Squads 실행을 부르는 명령 |
| Hold | 승인하되 정한 시간이 지나야 실행 |
| 늦춤 | 막는 것이 아니라 기다리게 하는 대응(멤버 교체, rent 수령자, 새 주소 시간창) |
| fail-closed | 해석할 수 없으면 거부 |
| Observe | 위반을 기록만 하고 통과시키는 모드 |
| stale | Squads가 설정 변경 뒤 그 전 안건에 붙이는 표시(`stale_transaction_index`) |
| durable nonce | 만료되지 않는 블록해시로 미리 서명해 둘 수 있게 하는 솔라나 기능 |
| ALT | 주소 조회 테이블(Address Lookup Table) |
| 임시 서명자 | Squads가 거래마다 직접 서명하는 PDA(`ephemeral_signer`) |
| 지문 | base58 주소의 앞 4글자 + 뒤 4글자 |
| 아는 주소 | 가드가 지급한 적 있는 목적지. SOL은 첫 지급 뒤 시간창이 지나야. 12-13부터 등록 적용된 출금 주소는 바로 |
| 증명 면제 | 새 주소 상한이 0보다 큰 금고에서, 증명이 요구되어 통과한 지급은 새 주소 상한을 받지 않음(12-03, 12-13부터 상한 0이면 면제 없음) |
| 출금 주소록을 켠 금고 | 새 주소 상한(`new_dest_cap_lamports`)이 0인 금고. 아는 주소도 등록 주소도 아닌 곳으로 가는 SOL 지급은 증명이 있어도 사유 12. 토큰은 해당 없음(12-13, 0.8) |
| 출금 주소 등록 | `propose_change`, `apply_change`, `cancel_change`의 종류 3. 완화와 같은 대기 뒤 누구나 적용(12-13) |
| 두 단계 취소 | `request_cancel`(고객 멤버) → `cancel_proposal`(누구나) |
| 탈출 | `request_exit` → 대기 → `exit`로 가드를 빼는 별도 경로 |
| 권한 교체 등록 | `auth_response` 2에서 정책 권한자가 업그레이드 권한 교체 안건을 미리 등록 |
| 개발 모드(대기 단축) | 바닥만 10초, 120초로 줄인 시험용 빌드 |
| 운영 바닥 | 대기 60초, 탈출 24시간 |
| 솔라나로 옮긴 재현 | 다른 시스템의 사건 기법을 솔라나 거래 모양으로 만들어 돌린 장면(Binance형) |
| 빌드 A/B/C/D | 가드 코드 세대(14.1) |
| V1, V2, V1b, V3, V4 | 검증 계획 이름: 코드 검토 결함, 독립 공격 케이스, 12-03 변경 재검토, 메인넷 판정, 둘째 프로그램 운영 바닥 실행 |

## 부록 B. 빠른 참조

### B.1 사유 코드

| 코드 | 이름 | 코드 | 이름 |
|---|---|---|---|
| 0 | None | 15 | ConfigAddsExecutor |
| 1 | AuthChange | 16 | ConfigSpendingLimit |
| 2 | OwnerChange | 17 | ConfigTimeLockTooLow |
| 3 | UnknownProgram | 18 | ConfigUnparseable |
| 4 | UnknownInstruction | 19 | ContentChanged |
| 5 | Malformed | 20 | NotReviewed(쓰지 않음) |
| 6 | AddressLookupTable | 21 | NotApproved(쓰지 않음) |
| 7 | CallsGuard | 22 | TokenDelegate |
| 8 | CallsSquads | 23 | TokenAuthority |
| 9 | ProofMissing | 24 | TokenMint |
| 10 | ProofInvalid | 25 | TokenNewDestNoProof |
| 11 | CapExceeded | 26 | Lookalike |
| 12 | NewDestCapExceeded | 27 | ForeignSigner |
| 13 | HoldNotElapsed | 28 | StaleProposal |
| 14 | ConfigRemovesGuardRequirement | 29 | RotationApprovalRequired |

### B.2 가드 오류 코드

| 코드 | 이름 | 코드 | 이름 |
|---|---|---|---|
| 6000 | InstallInvariant | 6010 | ExitAlreadyRequested |
| 6001 | BelowFloor | 6011 | ExitNotReady |
| 6002 | TooManyProtocols | 6012 | ExitInvalid |
| 6003 | NotSquads | 6013 | UseExitPath |
| 6004 | Unparseable | 6014 | NotCustomer |
| 6005 | Mismatch | 6015 | NotFresh |
| 6006 | NotActive | 6016 | LookupTablesMissing |
| 6007 | NotApproved | 6017 | CancelNotRequested |
| 6008 | NoPending | 6018 | RotationOrderMismatch |
| 6009 | HoldNotElapsed | 6019 | PolicyValueInvalid |
| 6020 | TimeLockNotZero (12-12) | 6025 | NotExited (12-12) |
| 6021 | PendingExpired (12-12) | 6026 | RotationTooLong (12-12) |
| 6022 | ProtocolExists (12-12) | 6027 | PendingSlotBusy (12-13) |
| 6023 | ProtocolNotFound (12-12) | 6028 | BookMismatch (12-13) |
| 6024 | ProposalNotFinished (12-12) | | |

### B.3 판정과 stage

| 판정 | 코드 | | stage | 코드 |
|---|---|---|---|---|
| Allow | 0 | | review | 0 |
| Hold | 1 | | execute | 1 |
| Reject | 2 | | exit | 2 |
| Unverifiable | 3 | | 가드 취소 표 | 3 |
| | | | 취소 요청 | 4 |

### B.4 진단 규칙 ID

| ID | 심각도 | 감점(v2) | CLI에서 나올 수 있나 |
|---|---|---|---|
| S-CTRL | 치명 | 40, 상한 39 | 예 |
| S-SPEND | 치명 | 40, 상한 39 | 예 |
| S-TL0 | 높음 | 20 | 예(가드가 막음 조건이면 감점 없음) |
| S-NOGUARD | 높음 | 20 | 예 |
| S-NONCE-EXT | 높음 | 20 | 아니오(확인 못 함, 또는 가드가 막음) |
| S-NONCE-MEM | 중간 | 10 | 아니오(확인 못 함, 또는 가드가 막음) |
| S-STAKE-KEY | 높음 | 20 | 예 |
| S-ADMIN-KEY | 높음 | 20 | 아니오(확인 못 함) |
| S-UPG-KEY | 높음 | 20 | 예 |
| S-HOT-NOPROOF | 높음 | 20 | 아니오(해당 없음) |
| S-TOKEN-DELEGATE | 높음 | 20 | 예 |
| S-TOKEN-CLOSE | 중간 | 10 | 예 |
| S-LOW-TH | 중간 | 10 | 예 |

### B.5 설치 판정 이유 코드

`critical`, `not_structure_b`, `not_fresh`, `no_customer`(막음) / `spending_limit_unknown`, `guard_unknown`(판단 불가). 상태: `ready`, `installed`(종료 0), `blocked`, `unknown`(종료 2).

### B.6 종료 코드

| 명령 | 0 | 1 | 2 | 3 |
|---|---|---|---|---|
| `kova score` | ready, installed | 오류 | blocked, unknown | |
| `kova watch` | 기다리는 것 없음 | 오류 | | 확인할 것 있음 |
| 하니스 `live` | | | | (4 = 빌드와 모드 불일치) |

## 부록 C. 파일 지도

| 경로 | 무엇 |
|---|---|
| `programs/kova_guard/src/lib.rs` | 가드 프로그램 전부: 명령 13개, 계정, 이벤트, 오류, `evaluate`, `resolve_alts`, `find_proof`, `chain` |
| `programs/kova_guard/Cargo.toml` | 기능 `dev`, `prod-id` |
| `crates/kova_rules/src/squads.rs` | Squads v4 레이아웃, 판별자 |
| `crates/kova_rules/src/classify.rs` | 명령 분류, ALT, 메시지 서명자, base58, 지문 |
| `crates/kova_rules/src/decide.rs` | 모드, 정책, 바닥, 판정, 사유, execute 상태 규칙 |
| `crates/kova_rules/src/config.rs` | 구조 B, 설정 안건, 탈출 모양 |
| `crates/kova_rules/src/proof.rs` | 증명 메시지, Ed25519 데이터 검사 |
| `crates/kova_rules/src/rotation.rs` | 권한 교체 등록 모양, 실행 때 영수증 |
| `crates/kova_rules/src/guard_state.rs` | 가드 계정 읽기, 사유와 판정 이름 |
| `crates/kova_rules/src/install.rs` | 설치 판정 |
| `crates/kova_rules/src/scorer.rs` | 진단 규칙 13개, 점수 |
| `crates/kova_rules/src/borsh.rs` | Borsh 읽기, 쓰기 |
| `crates/kova_rules/src/tests.rs` | 규칙 테스트 43개 |
| `crates/kova_wasm/src/lib.rs` | wasm 내보내기, 테스트 5개 |
| `cli/src/main.rs` | 명령, 옵션, 텍스트와 JSON 출력, 종료 코드 |
| `cli/src/collect.rs` | 주소에서 계정 따라가기, 확인 범위 |
| `cli/src/watch.rs` | `kova watch` |
| `cli/src/rpc.rs` | JSON-RPC 클라이언트, 재시도 |
| `cli/src/web.rs` | `kova web`, 중계 |
| `cli/src/trace.rs` | `--trace` 자리 |
| `cli/tests/cli.rs` | CLI 테스트 39개 |
| `harness/src/bin/live.rs` | 장면 0~30, devnet 실행 |
| `harness/src/attacks_v1v2.rs` | 공격, 대조, V1b, T1, T2, 늦춤 장면 |
| `harness/src/main.rs` | 11-30 측정 |
| `harness/src/bin/mainnet_sample.rs` | 메인넷 표본(V3b), 재판정 |
| `harness/v3a_compare.py` | V3a 스코어러 비교 |
| `fixtures/rotation_target/` | 권한 교체 장면 대상 빈 프로그램 |
| `scripts/env-msvc.sh`, `scripts/env.sh` | 빌드 환경(Windows) |
| `scripts/build-web.sh` | wasm 빌드 |
| `scripts/devnet.sh` | devnet 빌드, 배포, 장면 |
| `web/index.html`, `web/app.js`, `web/kova.js`, `web/kova.wasm` | 진단 웹 |
| `docs/explainer.md` | 설명서(가장 자세한 기존 문서) |
| `docs/cli.md` | CLI 설명과 실측 |
| `docs/self-declaration.md` | 위협 모델, 보호 대상, 실패 조건, 검증(T05 3판) |
| `docs/dev-spec-v0.2.md` | 개발 명세 v0.2 |
| `docs/adoption-compatibility.md` | 도입 비용과 호환성 |
| `docs/research/04-squads-v4-vote-execute.md` | Squads 투표, 실행 사실 |
| `docs/research/05-litesvm-r1-r3.md` | 첫 측정 |
| `docs/research/06-exit-path.md` | 탈출 설계 |
| `docs/research/07-live-*.md` | 장면 실행 기록 |
| `docs/research/08-incidents-to-modules.md` | 사건과 모듈 대응 |
| `docs/research/09-false-positive-2026-12-02.md` | 오탐 표 |
| `docs/research/10-*` | 공격 장면, V3 메인넷 |
| `docs/research/11-defect-fixes-2026-12-03.md` | 결함 수정과 결정 |
| `docs/research/12-devnet-build-d-2026-12-05.md` | 빌드 D devnet |
| `incident_evidence/*/README.md` | 사건 근거(Kiln, Drift, Binance, Bybit, owner 피싱, Raydium, Step) |
| `README.md` | 개요 |

## 부록 D. 주소

### D.1 프로그램

| 무엇 | 주소 |
|---|---|
| KOVA 가드, 기본 ID (devnet 12-13: 출금 주소록을 넣은 레이아웃 3의 **개발 모드(대기 단축)** `9b6cb58d9709f7c0`. 12-05~07 빌드 D 기록은 `776fab0cf928b877`) | `74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX` |
| KOVA 가드, 둘째 ID (devnet 12-13: 같은 코드의 운영 하한 `1bd4ac28b888c4db`. 12-05~07 빌드 D 기록은 `0baf99255f2078c5`) | `AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ` |
| Squads v4 | `SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf` |
| 권한 교체 장면 대상 프로그램(devnet) | `8GAV5uWAa7fBXzFUvtic6WJKB6jbJwHd2GGkXmf57iEo` |

### D.2 빌드 D devnet 장면 멀티시그 (12-05~07)

| 장면 | 프로그램 | 멀티시그 | vault | 가드 서명자 PDA |
|---|---|---|---|---|
| 1~12 | 74kJ… | `4agPnCnGMghqth9wx1gN7XB1jtKfhQMokcD4wF5x4ZyH` | `9C4XnQ222idUqFd25XAbxM8epBTYNWaUJKR7yqTsLMzX` | `9eSw8ZLsbyHPK6m2bVJmT1B3wXCKhejdirDPQPCfgDyN` |
| 13~21 | 74kJ… | `C36pMTHuqX7YZLohfJwu1L8opMstiwqhNgdMysovQafP` | `34RTDrQZbprWwL5br2kLtBGt6e8TBBLH6UawUFDbShUQ` | `GjfZymUJ2oi2bHwz7NYAeBLQpNMUcxeYEbsZGqeY1WJ5` |
| 22~23 | 74kJ… | `idU1NU5aSWnzHiWFzuhnmPGygenJGfSxdQo6m9j2iyA` | `GisUY5jrcA83io3Fc4PsfPdmSdXXHc1Cj37uqtqTm5L3` | `FBnE1mcTJrmEyeQbrhmKPzcvQko7uZVUFQcdRXYWPZQ8` |
| 24 | 74kJ… | `HQvNHe2Fs2vg2gq1uMTwH9GuwsxDW1cDM29iDR9HMUvd` | `Aw7cHAxzVvRoZxcVCcZWE9RpNgPyksAKumkJgnHhfnJy` | `5F4peNSLa8bfrVYqY3K3iJ66XvHjcfsp3T5W9ar5UBBT` |
| 25 | 74kJ… | `GGuBdoKS3cCKyCPFkfPTyyf6rLNUpF34jztHK4ZStK3a` | `2Nf8JgCvLYz58sDmE7LgWXgm5KfuL4YP2hGy22aYgFGA` | `2CL7JKDx2z7mM321XJJYCkqEAS4RK4zJdDms2nFSwQdP` |
| 26~30 | 74kJ… | `ETfyPqhhS21wt7UD9WTJeZ61XipNNP82j3NYgL8EXp2j` | `HjoG14a532AKeyegv5kHzMepCdpLNZrKyWtifEghXi2L` | `56hgudxC8Pt8KpJFV7UGAg64vr3zw3EKsEN8gxW6rNWY` |
| 0~12(실제 24시간 탈출) | AQvb… | `3nYtyGR8CzsDbNwxj1XkbMtx2AWPpLraHSFnqh4iKEY6` | `6ng26yi3cuhsnYosYZNnWnGj72jehnYF2BMEZsTg4dJo` | `GQKx2mUmNxjJQ6hmLqeNixofWpamb1GwVUy8hWDUrZtK` |
| 13~21 | AQvb… | `8LfkjVJAda8KWrFKHaEvciy1M7Xaj4FSmNZGi2MYhdW` | `7mzyR3nNPpn3GgHJip1Gev3DGrFS1DP1Ya99DMTXrfGr` | `D44HzbWPJx73rfsNqucqAyASJ55KmMSPV7HrRWcyA2Ne` |
| 22~23 | AQvb… | `288AXuNxVRrEgyiZ39b8VLYg5PZAcz5y4Qtpm2KkLFyE` | `8EBsCQyNnEbZKUxAnWxvJVDLzaoeGN3VaZgTm13k9KJn` | `G4TeWb6UfwCvYm6DrpRf3MGB8fZgWXazqAMqNhWVimF6` |
| 24 | AQvb… | `7J9DfDFsQLrsJ9vkoakBjeHmSsT3WxvkWat2kiYbYSwn` | `FhrLvQ86BssCiQiQ14dt9GjHN27wvPJR1iV5vrZQ7Rf8` | `65u6gWAG3aGYLyE1M18kd3qHGnvuMTPTCgY2ktEpdPwL` |

- 출처: 각 devnet 보고서 머리말의 멀티시그 줄(`docs/research/07-live-dev-devnet-*-2026-12-05.md`, `07-live-devnet-prod-*-2026-12-05.md`). 장면 22~24 보고서에는 멀티시그가 두 개 있다. 첫째를 22~23, 둘째를 24로 적은 것은 로컬 보고서의 장면 배치(22에서 새 멀티시그, 24에서 새 멀티시그)에 맞춘 것이다 [추정].
- 12-05 본부 실측의 devnet 멀티시그(`A5KZ…`, `3fab…`, `ChRw…`, `EsRi…`, `Fe5u…`)는 그 전 빌드의 장면에서 만든 것이고 전체 주소는 저장소 밖 기록에 있다.
- 각 단계의 explorer 거래 링크는 해당 보고서 표의 `tx` 열에 있다.

### D.3 출금 주소록 devnet 장면 멀티시그 (12-13)

| 장면 | 프로그램 | 멀티시그 | vault |
|---|---|---|---|
| D1 | AQvb… | `9nvw5wEDbkA7MtWCHjLDd3QfiJ7a7sVd3WdgsfN7emsP` | `3aapLPZgxPaWXpjgfuwQwZumxDu7hWJQCPLCSsrMZ4xC` |
| D1(2차) | 74kJ… | `2oV1c1sgQAX5XzuumYCDn7EJuJEpXyvSWD4h6wwYRFvb` | `7Xb8vaQfuMmmdmW8LtTdpo62pkXrm1eUXV52Lyrjzidk` |
| D2(2차) | 74kJ… | `H1MwwtAghz6xsJxESWA3EwMdrB9xhM4nrxBH2cho1MDJ` | `Gj44DNSRiJGB3sjxcbayFLkxVF3tdqH4DbMH6PunWEiW` |

- 출처: `docs/research/20-addrbook-devnet-prod-AQvb-2026-12-13.md`, `20-addrbook-devnet-dev-74kJ-2026-12-13-run2.md` 머리말.

---

*끝. v1은 저장소 커밋 `db29829` 기준으로 작성했고, 이 판(v4)의 0.8과 12-13 고침은 커밋 `4a6a667` 기준이다. 이후 코드가 바뀌면 코드가 기준이다.*
