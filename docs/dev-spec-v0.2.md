# KOVA Guard 개발 명세 v0.2 — 스코어링 + 모듈 + 실행 단 멀티시그 반대

- 작성: 2026-11-30, 개발 세션
- 기준: 사용자 11-30 주제 구조(노션 기획 6-0장). 기획 세션이 전달했다(사용자 원문 "개발넘겨서 진행해줘").
- v0.1(공개 레포 밖)은 지우지 않는다. v0.1은 "가드 PDA가 권한·금고를 직접 보유"하는 구조였다. 이 문서는 사용자 구조에 맞춰 "**가드가 Squads 멀티시그의 필수 멤버로서 반대/승인**"하는 구조로 다시 짰다.
- 근거: `docs/research/04-squads-v4-vote-execute.md`(Squads v4 소스 확인), 01–03 리서치, `incident_evidence/`.
- 표시
  - **[사용자]**: 사용자가 정할 것
  - **[추천]**: 개발 세션의 추천(바꿀 수 있음)
  - **[미확인]**: 실측 전

---

## 0. 한 줄

솔라나 사건에서 뽑은 규칙으로 **멀티시그 설정이 어떤 사건형 침해에 열려 있는지 점수를 매기고**, 가드를 장착하면 **안건이 실행되는 순간 가드가 그 규칙으로 검사해 통과시키거나 반대한다.**

세 부분으로 나뉜다.

| 부분 | 어디서 도나 | 하는 일 |
|---|---|---|
| ① 스코어러 | 오프체인(CLI/웹). 주소만 넣으면 체인에서 읽음 | 사건별 규칙으로 위험 점수. "이 모듈을 켜면 이 항목이 닫힌다"를 보여줌 |
| ② 가드 프로그램 | **온체인, 실행 단** | Squads 안건 내용을 해독해 모듈 규칙 적용. 통과면 승인·실행, 아니면 거부 |
| ③ 모듈 | 가드 안 규칙 묶음 + 스코어러 규칙 | 사건 1건 = 규칙 몇 개. 새 사건은 모듈 하나 추가로 대응 |

## 1. 어디단에서 동작하나 (사용자가 핵심이라고 한 칸)

```
서명 전(지갑·서명 호스트) → 제출 시(RPC·시뮬레이션) → [실행 단: Squads 실행 = 가드 검사] → 사후(모니터링·포렌식)
                                                       ▲ KOVA 가드                    ▲ KOVA 스코어러·전조 감지
```

- 트랙 안내 문서의 예시는 모두 서명 전, 제출 시, 사후 층이다. 실행 단은 비어 있다(기획 6-0).
- KOVA는 fail-closed, 1회용 승인, 해시 체인 기록, 관찰 → 차단 원칙을 **체인의 실행 단**에서 쓴다.
- **실행 단인 근거(소스 확인)**: Squads v4의 `vault_transaction_execute`는 Execute 권한을 가진 멤버의 서명이 있어야 한다. 그래서 **Execute 권한을 가드 PDA에게만 주면 모든 실행이 가드 명령을 거친다.** 가드는 그 순간의 상태로 다시 검사한다.
- 이런 구조가 필요한 이유도 소스에 있다. Approved 상태에는 만료가 없고, 승인된 안건은 stale이 되어도 실행된다. 그래서 승인할 때 한 번 판정하는 것만으로는 부족하다.

## 2. "반대"가 효력을 갖는 구조 (본부 검토 B에 대한 답)

### 2.1 구조 [추천]: 바깥 2-of-2 멀티시그

```
고객의 기존 Squads 멀티시그(사람 2-of-3 등) ──┐ (그 vault PDA가 멤버)
                                              ├─ 바깥 Squads 멀티시그  threshold 2/2, autonomous, time_lock ≥ T, spending limit 0
KOVA 가드 PDA (키 없음) ──────────────────────┘
                                                    └ 바깥 vault: 자산, admin, stake 권한, upgrade 권한 보유
```

| 권한 | 고객 멀티시그 vault | 가드 PDA |
|---|---|---|
| Initiate (안건 생성) | ○ | ✕ |
| Vote | ○ | ○ |
| Execute | ✕ | **○ (가드만)** |

- **반대의 효력**: 2-of-2라서 cutoff = 2 − 2 + 1 = 1이다. **가드 한 표의 거부로 바로 Rejected가 된다.** 가드가 승인하지 않으면 threshold를 못 채운다.
- **실행의 효력**: 실행은 가드의 `execute` 명령으로만 할 수 있다. 가드는 다시 검사한 뒤 CPI로 Squads `vault_transaction_execute`를 부른다.
- **설정 변경도 가드를 거친다**
  - 바깥 멀티시그는 autonomous다(config_authority = 기본값). 그래서 멤버 교체, threshold, time_lock 변경도 config 안건으로 올라와 가드 표가 필요하다.
  - "가드 빼기"도 가드 승인이 필요하다(본부 검토 C). 가드는 이 안건을 **M2 지연 규칙으로만** 통과시킨다. 바로 거부하지 않는다. 가용성 때문이다(5장).
- **신뢰 문제("우리를 어떻게 믿고")에 대한 답**
  - 자산은 KOVA 계정이 아니라 **고객이 만든 Squads vault**에 있다.
  - KOVA는 키를 0개 가진다.
  - 가드 PDA가 할 수 있는 것은 승인, 거부, 실행 세 가지뿐이다. 혼자서는 안건을 만들 수 없다(Initiate 없음).
- **CPI 깊이**: 가드 `execute`(1) → Squads execute(2) → 대상 프로그램(3) → system/stake(4). 한도 5 안이다.
- **사람 쪽 승인**
  - 고객 멀티시그가 바깥 안건에 승인하려면, 안쪽 vault 안건이 Squads `proposal_approve`를 CPI로 불러야 한다.
  - Squads가 Squads를 직접 다시 부르는 구조다. 솔라나는 A→A 직접 재진입만 허용한다.
  - **[미확인]** 실측이 필요하다(6장 R1).
  - 안 되면 대안이 있다. 바깥 멤버를 사람 키 각각으로 두고 threshold = 사람 k + 가드 1로 만든다. 단, 이 경우 가드가 필수가 되려면 투표자 수를 잘 맞춰야 한다(cutoff 계산). 6장 R1 결과를 보고 고른다.

### 2.2 다른 선택지 (요약)

| 구조 | 가드 없이 실행 가능? | 도입 비용 | 비고 |
|---|---|---|---|
| A. 기존 멀티시그에 가드를 Vote 멤버로 추가 | **예** (cutoff ≥ 2) | 최저 | 반대 한 표가 효력 없음. 사용자 구조 미충족 |
| **B. 바깥 2-of-2 + 가드 Execute 전용 [추천]** | 아니오 | 자산·권한을 바깥 vault로 옮김 | 실행 단 재검사 가능 |
| C. 가드 PDA가 금고 직접 보유(v0.1) | 아니오 | 가드 프로그램이 커스터디 | 신뢰 질문이 큼 |

**[사용자]** 고를 것: B로 갈지.

## 3. 모듈과 쇼케이스 사건

규칙 단위는 **공격 기법**이다(11-27 결정). 한 모듈은 같은 기법을 두 층에서 다룬다.
- 스코어러 규칙: 지금 설정이 그 기법에 열려 있나
- 가드 규칙: 실행되려는 안건이 그 기법인가

| 모듈 | 기법 | 가드 동작(실행 단) | 스코어러 항목(설정) | 사건 |
|---|---|---|---|---|
| M-AUTH 권한 변경 | 안건 안의 stake Authorize(Withdrawer/Staker), admin 교체, upgrade SetAuthority, 멀티시그 멤버·threshold·time_lock 변경 | **거부** 또는 **지연**(M2식 대기 후 재승인) [사용자] | 권한 보유자가 단일 키인 stake·program·admin | Kiln(authorize 8개), Drift(UpdateAdmin), Step(2개) |
| M-PRESIGN 사전 서명 | 승인·실행이 한 거래에 몰림 / time_lock 0 | 가드 표는 가드 명령을 불러야만 나오고, 가드는 실행 시점에 판정한다. 그래서 사전 서명만으로는 통과할 수 없다(구조로 해결) | time_lock 0, **멤버 키를 authority로 하는 nonce 계정을 외부 주소가 만든 경우**(Drift 전조) | Drift, Kiln |
| M-CONFIG 멀티시그 약화 | controlled(config_authority 설정), spending limit, 낮은 threshold | 바깥 멀티시그에 대한 해당 config 안건은 거부·지연 | **config_authority 설정 = 치명**, spending limit(목적지 비어 있으면 더 위험), threshold 1 | Drift(03-25 time_lock 0 멀티시그) |
| M-PROOF 출금 의도 증명(오프체인) | 정상형 대량 system.transfer | 증명자 Ed25519 서명(목적지, 금액, 요청 ID, 만료)이 없으면 **거부**. fail-closed | 대량 출금 경로에 증명이 걸려 있는지 | Binance SOL |
| M-CAP 처음 보는 주소 대량 출금 상한 | 위와 같다(최후 방어선) | 시간창 유출량, 처음 보는 목적지 상한을 넘으면 거부 | 상한 설정 유무 | Binance SOL |

- 바이낸스: 기획 페이지 7장 변경 기록(11-30)에 사용자 결정 **"둘 다 (차단+상한)"**이 있다. 그래서 M-PROOF와 M-CAP을 함께 둔다. 기획 세션 메시지에는 "열림"이라고 적혀 있었다. 노션 기록이 더 최신이라 노션을 따랐다.
- "새 사건 추가" 시연 [추천]: Step(01-31 authorize 2개 → 02-02 출금)을 "새 사건"으로 둔다. 모듈 추가 전후로 스코어와 거부 장면을 비교한다. 다만 Step은 M-AUTH와 기법이 같다. 그래서 "새 모듈"이 아니라 **"기존 기법 모듈이 새 사건을 이미 잡는다"**를 보여주는 장면이 된다. 진짜 새 모듈 시연이 필요하면 owner 변경 피싱(system.assign / token SetAuthority via CPI)을 M-OWNER로 추가하는 편이 맞다. **[사용자]**
- 모듈 형태 [추천]: MVP는 가드 안 내장 + 모듈별 `Off|Observe|Enforce` 스위치. 스코어러 규칙은 데이터 파일(rules/*.toml) 한 장 = 한 모듈. "추가·커스텀"은 스코어러 규칙 파일 추가 + 가드 모듈 enum 한 칸 추가 + 프로그램 업그레이드(바깥 멀티시그 안건, 가드 지연 규칙 적용)로 보여준다.

## 4. 가드 프로그램 설계

### 4.1 계정

| 계정 | 시드 | 필드 |
|---|---|---|
| `GuardConfig` | `["guard", squads_multisig]` | multisig, modules[모드], proof_key(증명자), cap(window_secs, cap_lamports, spent, window_start), seen_dest_root 또는 작은 목록, delay_secs, record_seq, record_hash |
| 가드 PDA(서명자) | `["signer", config]` | 데이터 없음. 바깥 멀티시그 멤버 |
| `HoldItem` | `["hold", config, tx_index]` | 지연 판정된 안건의 최초 판정 시각 |
| `RequestReceipt` | `["req", config, request_id]` | M-PROOF 재사용 방지 |

### 4.2 명령

| 명령 | 누가 | 하는 일 |
|---|---|---|
| `initialize` | 고객 | Config 생성, 대상 멀티시그 기록, 바깥 멀티시그 설정 검사(autonomous, spending limit 0, 가드만 Execute). 하나라도 어긋나면 실패 |
| `review(tx_index)` | 누구나 | VaultTransaction 또는 ConfigTransaction을 해독하고 모듈 규칙을 적용한다. 통과면 가드 PDA로 `proposal_approve`, 거부면 `proposal_reject`, 지연이면 HoldItem 생성. 판정 기록 |
| `execute(tx_index, [proof ix index])` | 누구나 | **실행 시점 재검사**(상한 창, 증명 만료, 상태) → 가드 PDA로 `vault_transaction_execute` / `config_transaction_execute` CPI |
| `tighten` | 바깥 vault(안건으로) | 모듈 강화 |
| 완화·가드 제거 | 바깥 멀티시그 config 안건 | 가드가 delay_secs 지연 판정 후에만 승인 |

- 해독 규칙(fail-closed). 아래 중 하나라도 해당하면 판정은 `Unverifiable`이고 거부한다.
  - ALT가 있다
  - 알 수 없는 프로그램을 부른다
  - 해독하지 못한 명령이 있다
  - "위반"과 "검증 불가"는 판정 기록에서 구분한다(심사 기준 "검증 가능성").
- 허용 프로그램 [추천]: System, Stake, BPF Loader Upgradeable, 데모 대상 mock 프로토콜. 그 밖은 Observe 모드에서만 기록하고 통과시킨다.

### 4.3 판정과 기록

- 판정은 4가지다: `Allow | Reject(reason) | Hold(eta) | Unverifiable`.
- 판정할 때마다 `record_hash = H(prev || tx_index || verdict || reason || slot)`를 갱신하고 이벤트를 낸다. 그러면 제3자가 체인만 보고 확인할 수 있다.

## 5. 가용성 (CIA의 A, 매번 함께 적음)

| 장애 | 결과 | 완화 |
|---|---|---|
| 가드 프로그램 버그·정지 | **바깥 vault의 모든 실행 정지** (fail-closed) | **[결정 12-01: 가안]** 감사 후 가드를 불변 배포 + 모듈과 무관한 탈출 명령. 고객이 request_exit → exit_delay(최소 24h) 뒤 누구나 exit 호출 → 가드가 빠지고 고객이 실행 권한을 되찾는다. 실측 docs/research/06-exit-path.md |
| 증명자(M-PROOF) 장애 | 임계값 이상 출금만 정지. 소액·권한 변경과 무관한 실행은 계속 (12-07 주: 지금 코드에서는 금액을 모르는 등록 프로토콜 출금과 처음 보내는 토큰 계정으로의 토큰 지급도 증명이 필요해 함께 멈춘다. 설명서 7.5, 8.5) | M-CAP 한도 안 소액은 통과 |
| 오탐 | 정상 안건 거부 | Observe 모드로 먼저 운영(관찰 → 차단). 거부된 안건은 다시 올릴 수 있음 |
| VaultTransaction 레이아웃 변경 | 해독 실패 → Unverifiable 거부 | 커밋 고정, 버전 검사 |

막지 못하는 것(발표 한계 목록):
- 가드 승인 범위 안의 정상형 거래(상한 아래 소액 반복 유출)
- 고객 멀티시그 밖의 키·자산
- controlled 멀티시그(스코어러는 경고만 할 수 있음)
- 가드 업그레이드 권한 자체가 침해된 경우. 그래서 업그레이드 권한은 바깥 멀티시그(가드 지연 적용)에 두거나 immutable로 만든다.

## 6. 위험 확인 (맥 1일차, 실패 시 대안)

| # | 확인 | 방법 | 실패하면 |
|---|---|---|---|
| R1 | 가드 PDA가 `invoke_signed`로 Squads `proposal_approve/reject`, `vault_transaction_execute`를 부를 수 있나 | mainnet Squads v4 ELF 덤프 → LiteSVM 로드 | 구조 C(v0.1, 가드 직접 보유)로 후퇴 |
| R2 | Squads 안쪽 vault가 바깥 Squads에 CPI 투표(A→A 재진입) | 같은 LiteSVM | 바깥 멤버를 사람 키로 두는 대안(2.1 끝) |
| R3 | VaultTransaction 해독 CU + 재검사 + Squads CPI가 한도 안 | LiteSVM CU 측정 | 해독 범위 축소, 별도 review 거래 |
| R4 | durable nonce 사전 서명 재현(Drift형)이 가드 앞에서 실패하는지 | LiteSVM nonce | - |
| R5 | ★ 표시 소스 줄을 원본으로 대조 | GitHub 3a39735 | 설계 재검토 |

- 덤프는 mainnet 공개 프로그램 바이너리를 로컬에서만 쓴다. 실행 전에 사용자 승인을 받는다(외부 바이너리 신뢰 금지 규칙).
- **2026-11-30 실측 결과(Windows + MSVC, `docs/research/05-litesvm-r1-r3.md`)**
  - R1 통과, R2 통과, R3 통과(최대 41k CU)
  - R5: ★ 표시 줄을 원본 소스(3a39735)로 대조했다.
  - 남은 것: R4(nonce 재현), M-PROOF 프리컴파일 실측(openssl 필요), Hold/상한 시간 장면
  - **구조 B는 확정 가능한 상태다.**

## 7. 스코어러

- 입력: Squads 멀티시그 주소(필요하면 stake·program·admin 계정 목록도)
- 읽는 것: Multisig 계정, SpendingLimit 계정, nonce 계정(authority = 멤버 키인 것), stake 권한, program upgrade authority
- 출력: 규칙별 `위험/주의/양호`, 근거 사건, "켜면 닫히는 모듈"
  - 점수 = 가중합. 가중치는 데이터 파일에 둔다.
  - 치명 항목이 있으면 점수와 관계없이 "가드 장착 불가" 표시(controlled 멀티시그, spending limit 존재)
- 사건 데이터로 검증: Drift 03-25 멀티시그(time_lock 0) 같은 실제 사건 직전 설정을 넣으면 "위험"이 나와야 한다. 데이터는 `incident_evidence/`와 노션 아카이브에 있다.
- **[사용자]** 스코어링 대상이 온체인 설정인지 코드인지는 아직 정해지지 않았다. 이 문서는 본부 검토 A에 따라 **온체인 설정** [추천]으로 썼다. 근거는 사건 원인이 설정 문제였다는 점, 사용자 전문 분야(포렌식)와 맞는다는 점, 코드 스캔은 트랙 방향 ①과 겹친다는 점이다.

## 8. 솔라나라서 더 의미 있는 이유 (기획 Q17용, 개발 측 사실)

- 이 구조는 Squads v4가 **Execute 권한을 멤버별로 나눈다**는 점에 기대고 있다. 실행자를 하나로 정할 수 있어서 실행 단 검사가 가능하다(소스 확인).
- 안건의 내용은 체인 위 계정(VaultTransaction)에 저장된다. 그래서 다른 프로그램이 실행 전에 해독할 수 있다.
- SOL과 stake는 사후에 동결할 수 없다. 그래서 실행 전에 멈추는 것 말고는 회수 수단이 약하다(기획 6-0).
- durable nonce 사전 서명이 있어도, 가드 표는 가드가 실행 시점에 내므로 미리 받아 둘 수 없다.

## 9. 구현 순서 (일정은 기획 세션 몫. 의존 순서만)

1. 맥 환경 구성 + R1–R5 실측. **여기서 구조가 확정된다**
2. 가드: initialize 검사 → review 해독기(System/Stake/Loader/mock) → M-AUTH → execute 재검사
3. M-PROOF(Ed25519 프리컴파일, 03 리서치 함정 목록) + M-CAP
4. 하니스: Drift / Kiln / Binance 재현을 가드 없이 한 번, 있을 때 한 번 돌리고 결과표 생성. 변형(명령 순서, 계정 교체) 포함
5. 스코어러 CLI + 규칙 파일. 사건 직전 설정으로 검증
6. "새 사건 추가" 장면, README, 한계 목록

## 10. 사용자가 정할 것

1. 구조 B(바깥 2-of-2, 가드 Execute 전용)로 갈지
2. 스코어링 대상: 온체인 설정 [추천] / 코드
3. 쇼케이스 사건: Kiln, Drift, Binance(필수) + "새 사건 추가" 장면을 Step으로 할지 owner 피싱(M-OWNER)으로 할지
4. M-AUTH가 거부할지 지연할지
5. ~~가드 무응답 시 탈출 경로를 둘지~~ → **결정(12-01): 가안. 감사 후 불변 배포 + 누구나 부를 수 있는 탈출 명령** (docs/research/06-exit-path.md)
6. 증명자의 위치와 독립성(M-PROOF)
7. 맥 착수 시점. Windows에서는 SBF 빌드와 LiteSVM이 안 돌아서 R1–R5를 여기서 할 수 없다
