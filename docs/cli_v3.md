# kova CLI (v0.1, 2026-12-01, 점수 v2 반영판 2026-12-13, 출금 주소록 반영판 2026-12-13)

> 이 판(`cli_v3.md`)은 `docs/cli_v2.md`의 새 판이다. 바뀐 곳: 새 절 "출금 주소록: `kova dest` (12-13)", "거래를 보내는 명령" 절의 "아직 없는 것" 줄, `kova watch` 절의 12-13 줄. 나머지는 `cli_v2.md`와 같다. 근거는 `cli/src/main.rs`, `cli/src/ops.rs`(`dest`), `cli/src/watch.rs`, `docs/research/20-address-book-2026-12-13.md`다.
>
> 앞 판(`cli_v2.md`)의 머리말: 이 판은 `docs/cli.md`의 새 판이다. 바뀐 곳: "점수 계산 (12-13 점수 v2)" 절 전체, 실측 표의 점수 열(지금 코드로 다시 돌린 값과 예전 값을 함께), 웹 화면 실측 줄. 나머지는 `cli.md`와 같다.

## 설치 (12-12)

```bash
git clone <저장소 주소> kova && cd kova
cargo install --path cli --locked
kova rules        # 아무 폴더에서나 돈다
```

- 필요한 것: git, Rust(rustup, `cargo`). Windows는 MSVC 빌드 도구도 있어야 한다. Solana CLI, Anchor, Node는 필요 없다.
- 설치되는 곳: `~/.cargo/bin/kova`(Windows `kova.exe`). rustup이 PATH에 넣어 둔 폴더다.
- 웹 화면 파일 넷(`web/index.html`, `web/app.js`, `web/kova.js`, `web/kova.wasm`)은 빌드할 때 바이너리에 담긴다. 설치한 뒤 저장소 폴더가 없어도 `kova web`이 돈다.
- [사실] 2026-12-12 확인: 저장소의 추적 파일과 새 파일만 빈 폴더에 복사해(`target/`, `.keys/` 제외) `cargo install --path cli --locked --root <임시 폴더>`를 돌려 102초에 설치됐다(rustc 1.100.1, Windows MSVC). 복사본 소스 폴더를 옮겨 없앤 뒤 관계없는 빈 폴더에서 `kova`, `kova rules`, `kova score`(devnet), `kova web`이 돌았다. `kova web`이 내준 파일 넷의 크기는 저장소 `web/`의 파일과 같았다(72,300, 69,187, 25,787, 96,839바이트).
- [추정] macOS와 Linux도 같은 명령이면 된다. 확인은 하지 않았다.

> 갱신 2026-12-03: 설치된 가드의 정책 권한자와 증명자 표시(CLI, 웹), 설치 순서에서의 역할, devnet 기록의 빌드 표시, 감시 명령 `kova watch`.
>
> 갱신 2026-12-04 오후: `kova watch`가 사유 29(등록한 권한 교체 대기) 안건의 등록 계정을 함께 읽는다. JSON에 `waiting[].rotation_receipt`, `unreadable_receipts`를 더했다. 종료 코드는 그대로다.

> 갱신 2026-12-04: `kova score`의 설치 판정을 점수와 분리(`install_check`). 필수 조회(지출 한도, 가드 설정) 실패와 안건이 이미 있는 멀티시그는 종료 코드 0으로 끝나지 않는다. vault 잔액의 조회 상태, 가드 상태, 정책 권한자와 증명자의 멤버 여부를 JSON에 더했다. `kova watch`는 해석하지 못한 검토 기록을 따로 센다. CLI 판정에만 해당하고, 웹(`web/kova.js`, `web/kova.wasm`)에는 아직 들어가지 않았다.

> 갱신 2026-12-05: 실제 체인 실측(메인넷 14개, devnet 장면 멀티시그 5개)을 "실측"에 더했다. 12-01 실측은 이전 기록으로 남겼다. 테스트 수(39개)를 적었다. 12-05 기준 웹도 wasm을 거쳐 설치 판정을 보여 준다(`crates/kova_wasm`, `web/app.js`의 `install_check`).

> 갱신 2026-12-12: 거래를 보내는 명령 `kova install`, `kova propose`, `kova crank`를 더했다(devnet 기본, 메인넷 거부). 아래 "거래를 보내는 명령" 절과 `docs/research/13-cli-e2e-devnet-2026-12-12.md`.

> 갱신 2026-12-07: 빌드 D(지금 코드)를 devnet에 올린 뒤 `kova watch`로 등록 표시, Hold 표시, 탈출 요청 표시를 실제 계정에서 확인했다("실측"의 2026-12-05~07 개발 세션). devnet 재현 절에 빌드 D 기록을 적었다.

온체인 Squads v4 멀티시그 설정이 어떤 사건 유형에 열려 있는지 진단하고, 각 항목을 막는 모듈을 알려준다. 판정은 온체인 가드와 같은 `kova_rules` 코드로 한다.

## 빌드와 실행

```bash
source scripts/env-msvc.sh   # Windows(MSVC 호스트 툴체인, LiteSVM 테스트용)
# scripts/env.sh도 Windows용이다(windows-gnu 툴체인 경로와 Agave 4.3.2 CLI 경로, SBF 빌드용).
# macOS와 Linux는 이 두 스크립트를 쓰지 않는다. rustup 기본 툴체인과 Agave CLI를 PATH에 두는 설정을 따로 해야 한다(맥 이전 예정, 아직 확인 안 함).
cargo build -p kova_cli --release
./target/release/kova score <멀티시그 주소>
./target/release/kova rules  # 규칙 목록
cargo test -p kova_cli       # CLI 테스트 39개(12-04 기준, 모의 JSON-RPC 서버를 띄워 실제 체인 대신 씀)
```

옵션

| 옵션 | 뜻 |
|---|---|
| `--rpc <URL>` | RPC 주소. 기본은 환경변수 `KOVA_RPC_URL`, 없으면 mainnet 공개 RPC. 출력에는 호스트만 표시한다(URL 안의 API 키 보호) |
| `--vaults 0,1` | 확인할 vault 인덱스 (기본 0) |
| `--guard-program <ID>` | KOVA 가드 프로그램 ID. 주면 그 프로그램만 본다. 12-13부터 주지 않으면 알려진 가드 둘을 차례로 찾는다: `AQvb…skSQ`(운영 설정, 레이아웃 3) 다음 `74kJ…KvoX`(개발 모드, 대기 단축). 멀티시그 멤버에 그 가드의 서명 PDA가 있는 쪽을 쓰고, 둘 다 없으면 "알려진 가드 둘을 확인했고 멤버에 없음"이라고 적는다. 어느 가드를 읽었는지 텍스트는 `가드 프로그램` 줄에, JSON은 `guard_program`, `guard_program_kind`(`production`, `development`, `custom`), `guard_program_source`(`auto`, `given`), `guard_program_found`에 나온다. 진단 웹도 같은 순서로 찾는다(고급 설정의 가드 프로그램 칸을 비우면 자동). `kova watch`도 같은 순서로 찾는다(12-13 개발 세션). `install`, `propose`, `crank`의 기본값은 그대로다 |
| `--json` | JSON 출력 (웹 화면이 쓸 형식) |
| `--trace` | 준비 중. 연결 프로그램 코드의 AI 추적 자리만 있고 AI 연결은 아직 안 했다. `KOVA_AI_KEY`가 있어도 건너뛰고 그 사실만 출력한다 |

종료 코드는 다음과 같다(12-04부터).
- 0: 이 멀티시그에 가드를 바로 설치할 수 있음(`install_check: "ready"`), 또는 가드가 이미 설치돼 있고 막는 것이 없음(`"installed"`)
- 2: 설치 전에 고칠 것 있음(`"blocked"`), 또는 필수 조회가 실패해 판단할 수 없음(`"unknown"`)
- 1: 오류(멀티시그 자체를 못 읽음, 인자 오류)

설치 판정(`install_check`)은 점수와 따로 정한다. 가드 `initialize`가 실제로 보는 조건과 CLI 필수 단계를 그대로 쓴다(`kova_rules::install`).

| 상태 | 조건 | 이유 코드(`install_reasons[].code`) |
|---|---|---|
| `blocked` | 치명 항목(S-CTRL, S-SPEND)이 있음 | `critical` |
| `blocked` | 구조 B가 아님(가드 서명자가 멤버가 아님, 가드 말고 실행자 있음 등). `initialize`가 6000으로 거부 | `not_structure_b` |
| `blocked` | 가드 미설치인데 `transaction_index > 0`. `initialize`가 6015(NotFresh)로 거부 | `not_fresh` |
| `blocked` | 가드 미설치인데 가드 말고 투표 멤버가 없음. `initialize`가 6014(NotCustomer)로 거부 | `no_customer` |
| `unknown` | 막는 것은 못 찾았지만 지출 한도 조회가 실패 | `spending_limit_unknown` |
| `unknown` | 막는 것은 못 찾았지만 가드 설정 계정 조회가 실패 | `guard_unknown` |
| `installed` | 가드 설치됨, 위 항목 없음 | 없음 |
| `ready` | 가드 서명자가 멤버이고 설정 계정은 아직 없음, 안건 번호 0, 지출 한도 0건 확인, 위 항목 없음 | 없음 |

- 이유는 막는 것을 먼저, 판단 불가를 뒤에 모두 적는다.
- 가드 설정 조회가 실패하면 S-NOGUARD 감점은 그대로 둔다(점수 계산은 바꾸지 않음). 텍스트 출력에 그 사실을 적는다.
- stake, 토큰 위임, 업그레이드 권한, vault 잔액 조회 실패는 설치 판정에 들어가지 않는다. 점수 옆의 "확인 못 한 항목"으로만 나온다.

### 12-04에 더한 JSON 키

기존 키는 이름과 타입을 그대로 둔다. `installable`만 값의 뜻이 좁아졌다(아래 "이전 사용자 영향").

| 키 | 타입 | 뜻 |
|---|---|---|
| `install_check` | 문자열 | `ready`, `installed`, `blocked`, `unknown` |
| `install_reasons` | 배열 `{code, text}` | 위 표의 이유 |
| `critical_found` | 불리언 | 치명 항목이 있는지. 12-03까지의 `installable`의 반대 값과 같다 |
| `transaction_index` | 수 | 멀티시그가 지금까지 만든 안건 수 |
| `guard_status` | 문자열 | `installed`, `not_member`(가드 서명자가 멤버 아님), `config_missing`(멤버지만 설정 계정 없음), `unknown`(설정 계정 조회 실패) |
| `guard_policy_authority_is_member`, `guard_attester_is_member` | 불리언 또는 null | 설치된 가드의 정책 권한자, 증명자가 이 멀티시그 멤버인지. 가드 설정을 못 읽었으면 null |
| `guard_attester_independent` | 불리언 또는 null | 증명자가 멤버가 아니면 true |
| `vaults[].sol_status` | 문자열 | `checked`(계정 있음), `no_account`(계정 없음, 0 SOL), `failed`(조회 실패. `sol`의 0.0은 잔액이 아님) |
| `vaults_checked` | 수 배열 | 이번에 조회한 vault 인덱스. `확인 범위`에도 "vault 범위" 한 줄이 생겼다 |

### 이전 사용자 영향 (12-04)

- [사실] 종료 코드 0이던 경우 중 다음은 2가 된다. 지출 한도 조회 실패, 가드 설정 조회 실패, 가드 미설치인데 안건이 이미 있는 멀티시그, 가드 서명자가 멤버가 아닌 보통 멀티시그. 마지막 경우가 가장 흔하다. 이 계정에는 가드를 바로 설치할 수 없고(가드 `initialize`가 거부), 가드를 멤버로 넣은 새 멀티시그가 필요하다.
- [사실] JSON `installable`도 같은 경우에 true에서 false로 바뀐다. 치명 항목 유무만 보던 자동화는 `critical_found`를 읽으면 12-03까지와 같은 값을 얻는다.
- [사실] 테스트 `partial_failure_is_never_shown_as_clean`과 `values_match_the_account`의 종료 코드 단언이 0에서 2로 바뀌었다.

### 점수 계산 (12-13 점수 v2)

근거와 고른 이유는 `docs/research/19-score-system-2026-12-13.md`에 있다. 코드는 `crates/kova_rules/src/scorer.rs` 하나이고 CLI(`kova score`)와 웹(`web/kova.wasm`)이 같은 코드를 쓴다.

- 점수는 100에서 발견된 규칙마다 한 번씩 뺀 값이다. 빼는 양은 규칙이 아니라 등급으로 정한다: 치명 40, 높음 20, 중간 10. 0 아래로는 내려가지 않는다.
- 치명 규칙이 하나라도 걸리면 점수 상한은 39점(F)이다. 치명 하나만 걸려 100에서 40을 빼면 60점이 되지만 상한 때문에 39점이 된다. JSON `score_capped`가 true가 된다.
- 같은 규칙은 발견 항목이 여러 개여도 한 번만 뺀다(12-04부터 그대로). 발견 항목(`findings`)은 모두 그대로 나열한다.
- 등급: A 90 이상(양호), B 75 이상(보완 권장), C 60 이상(주의), D 40 이상(위험), F 40 미만(즉시 조치).
- 규칙마다 상태가 하나씩 붙는다(JSON `checks[].state`): `deducted`(감점), `passed`(통과, 읽은 값), `mitigated`(가드가 막음, 감점 없음), `unverified`(확인 못 함), `not_applicable`(해당 없음).
- 가드가 설치된 멀티시그에서는 S-TL0(승인 뒤 대기 0초)과 nonce 규칙 둘을 감점하지 않고 "가드가 막음"으로 둔다. 실행은 가드만 하고, 가드 검토와 대기를 거치기 때문이다. 12-12까지는 가드가 설치돼도 S-TL0이 20점을 뺐다.
- 12-13 추가: "가드가 막음"은 가드 설정(레이아웃 3)에서 읽은 모듈 모드와 탈출 상태로 정한다. S-TL0은 M-CONFIG가 켜짐(Enforce)일 때만, nonce 규칙 둘은 M-AUTH, M-PROOF, M-CAP가 모두 켜짐일 때만 막음으로 친다. 탈출이 요청됐거나 가드가 탈출했으면 둘 다 막음으로 치지 않는다. 관찰만(Observe)은 기록하고 통과시키므로 꺼짐과 같게 본다. 모듈을 읽지 못하면 막음으로 치지 않는다. S-NOGUARD는 그대로 가드 구조만 본다(탈출 실행 전까지 가드는 멤버다).
- 결과에 한 줄로 보인다. 텍스트는 `가드 모듈 M-CONFIG 켜짐, M-AUTH 켜짐, M-PROOF 켜짐, M-CAP 관찰만. 탈출 요청 없음. …`, JSON 키는 `guard_protection_line`, 웹은 점수 카드 아래 같은 문장이다(wasm 출력 `guard_line`).
- [사실] devnet 실측(12-13, 옵션 없이): 4HbSZd…는 AQvb 레이아웃 3이고 탈출 요청이 있어 S-TL0과 nonce를 막음으로 치지 않아 80 B(이전 100 A). A7XJtw…(74kJ)는 M-CAP가 관찰만이라 nonce 규칙은 막음이 아니지만 nonce가 0개라 점수는 100 A 그대로다.
- 조회에 실패한 항목은 점수를 깎지 않고 "확인 못 함"으로 둔다. 대신 최저 점수(`score_floor`)를 낮춘다. 최저 점수는 확인 못 한 규칙이 모두 걸렸을 때의 점수다. 확인 못 한 규칙에 치명이 있으면 최저 점수도 39점 이하다. 확인 못 한 항목이 있으면 `partial`이 true다. 가드 설정 조회 실패의 S-NOGUARD만 예외로 감점을 유지한다(위 목록).
- 점수는 "열려 있는 사건 기법의 무게"를 나타낸다. 설치 가능 여부는 점수가 아니라 `install_check`로 판단한다. 규칙 등급은 바꾸지 않았으므로 `install_check`(치명이면 `blocked`)는 12-04와 같다.

| 규칙 | 등급 | 감점(v2) | 12-04 감점 |
|---|---|---|---|
| S-CTRL 설정 변경 권한 키 | 치명 | 40 | 40 |
| S-SPEND 지출 한도 | 치명 | 40 | 30 |
| S-TL0 승인 뒤 대기 0초 | 높음 | 20 (가드 설치 시 0) | 20 |
| S-NOGUARD 실행 직전 검사 없음 | 높음 | 20 | 20 |
| S-NONCE-EXT 외부가 만든 멤버 nonce | 높음 | 20 (가드 설치 시 0) | 25 |
| S-NONCE-MEM 멤버 키 nonce | 중간 | 10 (가드 설치 시 0) | 10 |
| S-STAKE-KEY stake 출금 권한 | 높음 | 20 | 20 |
| S-ADMIN-KEY 프로토콜 관리자 키 | 높음 | 20 | 20 |
| S-UPG-KEY 프로그램 업그레이드 권한 | 높음 | 20 | 10(중간) |
| S-HOT-NOPROOF 대량 출금 증명 없음 | 높음 | 20 | 25 |
| S-TOKEN-DELEGATE 토큰 위임 | 높음 | 20 | 20 |
| S-TOKEN-CLOSE 토큰 계정 close 권한 | 중간 | 10 | 10 |
| S-LOW-TH 승인 정족수 | 중간 | 10 | 10 |

- 지금 표는 `kova rules`가 그대로 보여 준다. 위 표의 12-04 감점은 바꾸기 전 `scorer.rs`(커밋 `522e09b`)에서 옮겼다.
- [사실] 이전 사용자 영향(12-13): 같은 멀티시그라도 점수가 바뀐다. 지출 한도가 있는 멀티시그는 치명 상한으로 39점 이하가 되고, 업그레이드 권한이 단일 키인 프로그램이 있으면 10점 더 내려가며, 가드가 설치된 멀티시그는 S-TL0 20점이 돌아온다. JSON의 기존 키(`score`, `findings`, `install_check` 등)는 이름과 타입이 그대로이고, `grade`, `grade_word`, `score_capped`, `partial`, `score_floor`, `checks`가 더해졌다. 종료 코드는 바뀌지 않는다. 다시 돌린 값은 아래 실측 절에 있다.
- 12-04 정리(같은 규칙 한 번만, 1-of-1도 S-LOW-TH)는 그대로다.

설치 순서(README "설치 순서")에서 이 진단은 필수 단계다. 가드는 온체인에서 spending limit이 "하나도 없음"을 증명할 수 없어서, S-SPEND가 하나라도 나오거나 지출 한도 조회가 실패하면 설치하지 않는다. 설치 뒤에는 다시 돌려 표시된 정책 권한자와 증명자가 내가 정한 키인지 확인한다(다르면 다른 사람이 먼저 설치한 것).

## 거래를 보내는 명령: `kova install`, `kova propose`, `kova crank` (12-12)

하니스 없이 사용자가 설치하고 운영하는 길이다. 키 파일(Solana CLI 형식)을 받아 서명해 보낸다. 키 내용은 출력하지 않는다.

- 기본 RPC는 devnet(`https://api.devnet.solana.com`, 환경변수 `KOVA_SIGNING_RPC_URL`로 바꿈). 메인넷은 genesis hash로 확인해 거부한다(감사 전).
- `--yes`가 없으면 보낼 내용만 출력하고 보내지 않는다.

```bash
# 1) 설치: 새 바깥 2-of-2 멀티시그(고객 + 가드 PDA)와 가드 initialize. 끝나면 kova score 를 돌린다
kova install --keypair <고객 키 파일> --guard-program <가드 ID> --attester <증명자 주소> --policy-authority <정책 권한자 주소> \
  --proof-threshold <SOL> --cap <SOL> --new-dest-cap <SOL> [--exit-delay 604800] [--fund <SOL>]   [--token-cap <민트>:<상한>:<증명기준>]... [--unlisted-token-proof] --yes
# 고객 멤버가 안쪽 멀티시그 vault이면 --keypair 대신 --customer-vault <주소> --fee-payer <키 파일>.
# 멀티시그만 만들고 initialize 명령을 JSON으로 출력한다. 안쪽 멀티시그 안건으로 실행한다

# 2) 안건: 만들고 고객 표까지 한 거래 (단일 키 고객)
kova propose <멀티시그> --keypair <고객 키 파일> --to <주소> --sol <SOL> --yes
kova propose <멀티시그> --keypair <고객 키 파일> --add-member <주소> --perms ive --yes   # 설정 안건
# 고객 멤버가 임원회 멀티시그 vault일 때(12-12): 바깥 안건 생성과 승인을 임원회 vault 안건 하나로 감싼다
kova propose <멀티시그> --inner <임원회 멀티시그> [--inner-vault-index 0] --keypair <임원회 멤버 키 파일> --to <주소> --sol <SOL> --yes

# 3) 가드 검토와 실행: 누구나, 어떤 키로든
kova crank <멀티시그> --guard-program <가드 ID> --keypair <수수료 낼 키 파일>
kova crank <멀티시그> --guard-program <가드 ID> --dry-run       # 할 일만 보기
```

- 정책 금액(`--proof-threshold`, `--cap`, `--new-dest-cap`)과 정책 권한자(`--policy-authority`)는 기본값이 없다. 정책 권한자가 고객 키와 같으면 경고한다(그 키가 털리면 정책 지연 뒤 모듈을 모두 끌 수 있다). 정책 지연은 `--delay`로 바닥 60초보다 길게 둘 수 있다. 바깥 멀티시그는 time_lock 0으로 만든다(가드 탈출이 승인과 실행을 한 명령에서 하므로 0보다 크면 탈출이 실패한다). 운영 바닥(지연 60초, 탈출 대기 24시간) 밖의 정책은 RPC를 부르기 전에 거부한다. 탈출 대기 기본은 7일이다.
- `crank`는 Active이고 가드 검토 전인 안건에 `review`, Approved이고 Hold 대기가 끝난 안건에 `execute`를 부른다. 고객이 취소를 요청한 안건은 실행하지 않는다. 가드가 막을 execute는 모의 실행으로 보고 보내지 않는다(같은 안건에 crank를 다시 돌려도 수수료가 나가지 않게). 막힌 기록을 체인에 남기려면 `--send-blocked`. 주소 조회표(ALT)를 쓰는 안건은 건너뛴다. 증명은 붙이지 않는다.
- 토큰별 상한(12-12): `--token-cap 민트:상한:증명기준`은 민트 원 단위(소수점 없는 정수)로 쓰고 4개까지 받는다. 같은 민트를 두 번 쓰면 거부한다. `--unlisted-token-proof`를 켜면 목록 밖 토큰 지급은 늘 증명을 요구한다(사유 34). 기본은 꺼짐이다(사용자 확인 전).
- time_lock(12-12): 바깥 멀티시그는 time_lock 0으로 만들고, 가드도 0이 아니면 설치를 거부한다(6020). 설치 판정에 `time_lock_not_zero`가 있다.
- `--inner`(12-12): 키 파일 멤버가 임원회 멀티시그에 Initiate 권한을 가져야 한다. Vote 권한도 있으면 같은 거래에서 표까지 던진다. 나머지 임원 표가 모이면 임원회 안건을 실행해 바깥 안건이 생기고 고객 표가 들어간다. 감싼 거래가 1,232바이트를 넘으면 보내기 전에 알리고 멈춘다. 임원회 멤버가 아닌 키로 `--inner` 없이 부르면 `--inner`를 쓰라고 알린다.
- 가드 빌드 확인(12-12, D5): `install`과 `crank`는 가드 프로그램 바이너리에 `KOVA-GUARD layout 3 (12-12)` 표시가 있는지 먼저 본다. 없으면(빌드 D 이전 빌드나 다른 프로그램) 아무것도 보내지 않는다.
- 아직 없는 것: stake, 업그레이드 권한 안건 만들기, 증명 붙이기, 두 단계 취소, 탈출, 정책 변경, 권한 교체 등록. 출금 주소 등록은 12-13에 `kova dest`로 더했다(아래 절). 새 주소 상한을 바꾸는 정책 변경은 여전히 CLI에 없다.
- [사실] devnet 운영 바닥 AQvb…에서 이 세 명령만으로 설치, 정상 이체 실행, 실행 권한 멤버 추가 거부(사유 15), 증명 없는 0.12 SOL 출금 막힘(사유 9)을 돌렸다. 거래 수, rent, CU와 거래 링크는 `docs/research/13-cli-e2e-devnet-2026-12-12.md`.
- `install`은 가드 ID를 꼭 받는다. 가드 바이너리에 `KOVA-DEV-BUILD` 표식이 있으면(개발 모드, 대기 단축) 거부하고, 시험용으로 일부러 쓸 때만 `KOVA_DEV=1`로 허용한다. `score`와 `watch`의 기본 가드 ID(개발 모드 빌드 74kJ…)는 웹과 맞추려고 그대로다.
- 연결 실패 오류에는 RPC 호스트만 나온다(URL 경로와 쿼리의 API 키를 가림, 12-12).
- 테스트: `cli/tests/ops.rs`(모의 RPC 13개, 12-12에 레이아웃 3 표시 없는 가드 거부와 `--inner` 감싸기를 더함). 메인넷 거부, 바닥 밖 정책 거부, `--yes` 없이 보내지 않음, 안쪽 멀티시그 고객 출력, 안건 거래 내용, 멤버 아닌 키 거부, crank의 할 일 목록과 막힐 execute를 보내지 않는 것.

## 출금 주소록: `kova dest` (12-13)

새 주소 상한(`--new-dest-cap`)이 0인 금고를 "출금 주소록을 켠 금고"라고 부른다. 이 금고는 지급한 적도 등록한 적도 없는 주소로 가는 SOL 지급을 execute에서 거부한다(사유 12, `NewDestCapExceeded`). 증명자 서명이 붙어도 거부한다. `kova dest`는 이 금고에 출금 주소를 등록하는 명령이다. 토큰 출금은 주소록과 상관없이 여전히 "부분"이다(처음 보는 토큰 계정으로의 이체는 증명이 있으면 나가고 민트별 토큰 상한으로만 묶임).

```bash
# 1) 등록 요청: 정책 권한자 키로
kova dest <멀티시그> --guard-program <가드 ID> --keypair <정책 권한자 키 파일> --address <출금 주소>          # 보낼 내용만
kova dest <멀티시그> --guard-program <가드 ID> --keypair <정책 권한자 키 파일> --address <출금 주소> --yes    # 보냄

# 2) 대기(운영 24시간 이상) 뒤 적용: 수수료를 낼 아무 키로
kova dest <멀티시그> --guard-program <가드 ID> --keypair <수수료 낼 키 파일> --apply --yes

# 대기 중 취소: 정책 권한자 키로
kova dest <멀티시그> --guard-program <가드 ID> --keypair <정책 권한자 키 파일> --cancel --yes
```

| 옵션 | 뜻 |
|---|---|
| `<멀티시그>` | 바깥 멀티시그 주소. 첫 위치 인자, 필수 |
| `--guard-program <ID>` | 가드 프로그램 ID. 필수(`score`, `watch`처럼 자동으로 찾지 않는다) |
| `--keypair <파일>` | Solana CLI 형식 키 파일. 필수. 등록 요청과 취소는 정책 권한자 키, 적용은 수수료를 낼 아무 키. 키 내용은 출력하지 않는다 |
| `--address <주소>` | 등록할 출금 주소(등록 요청) |
| `--apply` | 기다리는 주소 등록을 적용 |
| `--cancel` | 기다리는 주소 등록을 취소 |
| `--yes` | 실제로 보낸다. 없으면 보낼 내용만 보이고 "보내지 않았어요. 내용을 확인한 뒤 --yes 를 붙여 다시 실행하면 보내요."로 끝난다 |
| `--rpc <URL>` | 기본은 환경변수 `KOVA_SIGNING_RPC_URL`, 없으면 `https://api.devnet.solana.com`. 메인넷(genesis hash로 확인)은 거부 |

- `--address`, `--apply`, `--cancel` 가운데 하나만 준다. 둘 이상이거나 하나도 없으면 "하나만 고르세요: --address <주소> (등록 요청), --apply (적용), --cancel (취소)" 오류다.
- 먼저 가드 설정 계정 `["guard", 멀티시그]`를 읽는다. 없으면 "가드 설정 계정이 없어요 (…). 이 가드 프로그램으로 설치되지 않았어요", 소유자가 가드 프로그램이 아니면 오류다. 레이아웃 3 형식으로 읽지 못하면 "가드 설정을 읽지 못했어요"로 끝난다. `install`, `crank`와 달리 가드 바이너리의 레이아웃 3 표시는 따로 보지 않는다.
- 등록 요청(`--address`):
  - 키가 이 가드의 정책 권한자가 아니면 보내기 전에 "--keypair 가 이 가드의 정책 권한자가 아니에요(정책 권한자 …)"로 멈춘다.
  - 이 금고의 새 주소 상한이 0보다 크면 "참고: 이 금고의 새 주소 상한은 …예요. 0이어야 등록한 주소로만 출금돼요(주소록). 0으로 낮추는 것은 강화라 바로 적용돼요"를 출력한다. 등록은 그래도 보낸다. 상한이 0보다 큰 금고에서도 등록 주소는 바로 아는 주소가 되어 새 주소 상한을 받지 않는다(가드 코드 읽기, 장면은 상한 0 금고에서만 돌렸다).
  - 대기 시간을 `max(정책 지연, 탈출 대기, 운영 바닥 86,400초)`로 계산해 "운영 바닥 기준 N초 뒤부터 누구나 적용할 수 있어요(개발 모드 빌드는 더 짧아요)"로 보여 준다. 탈출 대기를 7일로 둔 금고는 604,800초다.
  - 가드 `propose_change`(종류 3)를 보낸다. 계정: 정책 권한자(서명), 설정(쓰기).
- 적용(`--apply`):
  - 기다리는 항목이 주소 등록이 아니면(없거나 프로토콜 등록이면) "대기 중인 출금 주소 등록이 없어요"로 멈춘다.
  - 클러스터 블록 시각(못 읽으면 이 PC 시각)이 적용 가능 시각 전이면 "아직 적용할 수 없어요: 적용 가능 시각 … (…초 남음)"으로 멈춘다.
  - 가드 `apply_change`(종류 3)를 보낸다. 계정: 설정(쓰기), 장부 `["book", 멀티시그]`(쓰기). 누구나 부를 수 있다.
- 취소(`--cancel`): 기다리는 주소 등록이 없으면 멈춘다. 가드 `cancel_change`(종류 3)를 보낸다. 계정: 정책 권한자(서명), 설정(쓰기). CLI는 키가 정책 권한자인지 미리 보지 않고, 아니면 가드가 거부한다.
- 보낸 뒤: "주소록: 성공" 또는 "주소록: 실패 …"와 거래 링크, CU, 수수료를 출력한다. 실패면 마지막 로그 네 줄을 보이고 종료 코드 1이다. 보내지 않고 끝나면 종료 코드 0이다.
- 가드 쪽 오류: 다른 등록(프로토콜)이 기다리는 중이면 6027 `PendingSlotBusy`, 장부 계정이 맞지 않으면 6028 `BookMismatch`(CLI는 늘 맞는 장부를 넣는다), 대기 전 6009, 만료 뒤 6021, 기다리는 것 없음 6008.
- 주소록을 켜는 명령은 따로 없다. `kova install --new-dest-cap 0`으로 설치할 때 정한다(코드상 받는 값이다. CLI로 0을 넣어 설치해 본 기록은 없다). 설치 뒤 새 주소 상한을 바꾸는 정책 변경 명령은 CLI에 없다.
- 등록한 주소는 장부의 지급 주소 목록(16칸)에 들어간다. 다른 등록이나 토큰 지급으로 16칸이 넘치면 오래된 주소부터 밀려나, 출금 주소록을 켠 금고에서는 다시 등록해야 한다. 프로토콜 등록과 기다리는 칸을 같이 써서 한 번에 하나만 등록할 수 있다. 받는 주소가 계속 바뀌는 곳(거래소 핫월렛 같은)에는 맞지 않는다.
- 기다리는 등록은 `kova watch`가 보여 주고(아래), 체인에는 `ChangeProposed` 이벤트로 남는다. 내가 건 것이 아닌 등록을 대기 안에 아무도 취소하지 않으면 그 주소로는 나간다.
- [사실] 확인 범위(12-13): devnet `2xCv…`에서 보내지 않는 경로(`--yes` 없음)만 돌렸다. 실제 등록 요청, 대기 중 거부(6027), 취소, 장부 없는 적용 거부(6028), 적용, 등록 주소로의 지급은 하니스 장면 D1, D2가 같은 가드 명령을 보내 확인했다(74kJ… 개발 모드 59/59, `docs/research/20-addrbook-devnet-dev-74kJ-2026-12-13-run2.md`). 이 명령의 모의 RPC 자동 테스트는 없다.
- [사실] 운영 하한 AQvb…에 남은 D1 금고(멀티시그 `9nvw5wEDbkA7MtWCHjLDd3QfiJ7a7sVd3WdgsfN7emsP`)의 지불자 등록은 2026-12-14 12:49 KST부터 적용할 수 있다. `kova dest 9nvw5wEDbkA7MtWCHjLDd3QfiJ7a7sVd3WdgsfN7emsP --guard-program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ --keypair <수수료 키> --apply --yes`로 적용하면 남은 0.26 SOL을 지불자에게 돌려받을 수 있다(`20-address-book-2026-12-13.md` 8장).

## `kova watch` (12-03, 읽기 전용)

가드에 걸려 기다리는 것을 보여 준다. 서명하거나 거래를 보내지 않는다.

```bash
./target/release/kova watch <멀티시그 주소> [--rpc URL] [--guard-program ID] [--json]
./target/release/kova watch <멀티시그 주소> --follow [--interval 30] [--webhook URL] [--rounds N]   # 12-12
```

12-12 추가(D2):

- Active 상태에서 가드가 Hold로 검토한 안건도 `waiting`에 넣는다(예전에는 Approved만). 행마다 Squads 상태가 붙는다.
- 검토 기록의 마지막 막힘 사유와 시각을 행마다 보여 준다(`last_block`, 레이아웃 3 기록에 저장됨).
- 대기 중 정책은 지금 정책과 비교해 바뀌는 항목을 전부 보여 준다(모듈 모드, 증명 기준, 상한, 지연, 토큰 상한, 목록 밖 토큰 옵션 등 17개, `pending_policy.changes`). 만료 시각(`expires_at`)도 보인다.
- 정책 권한자, 증명자, 프로토콜 추가 교체 대기(`pending_authority`, `pending_attester`, `pending_protocol`), 탈출 요청 만료(`exit_expires_at`), 탈출 완료(`exited`), 토큰 상한(`token_caps`)을 보여 준다. 교체 대기도 종료 코드 3에 넣는다.
- 12-13 출금 주소록: 프로토콜 추가 대기 칸에 기다리는 것이 출금 주소 등록이면 텍스트에 "출금 주소 {주소} 등록(주소록)"으로 보인다(줄 이름 "등록 프로토콜 또는 출금 주소"). JSON `pending_protocol`에는 `destination`(주소 문자열, 프로토콜 등록이면 null)이 붙는다. 기다리는 등록도 종료 코드 3이다.
- `--follow`: 정해진 간격(기본 30초, 최소 5초)으로 다시 읽고 바뀐 때만 출력한다. `--webhook`은 바뀔 때마다 JSON을 POST한다. https 주소, 또는 이 PC(127.0.0.1, localhost, [::1])의 http만 받는다. 리다이렉트는 따르지 않고 10초 제한시간이다. `--rounds`는 시험용 반복 횟수다. `--webhook`과 `--rounds`는 `--follow` 없이 쓰면 오류다.

| 보여 주는 것 | 어디서 읽나 |
|---|---|
| 정책 권한자, 증명자, 지금 정책(지연, 탈출 대기, 상한) | 가드 설정 계정 `["guard", ms]` |
| 대기 중 정책과 적용 가능 시각 | 가드 설정 계정의 `pending` |
| 탈출 요청과 탈출 가능 시각 | 가드 설정 계정의 `exit_ready_at` |
| 실행 대기 안건: Squads에서 Approved로 남은 안건 중 가드가 검토한 것. 판정(Allow, Hold), 사유, `hold_until`, 취소 요청 여부 | 안건 번호 1부터 멀티시그의 `transaction_index`까지 ReviewRecord `["review", 설정, 번호]`와 Squads 안건 계정(`getMultipleAccounts`, 100개씩) |
| 가드가 검토한 안건 수를 Squads 상태별로 | 같음 |
| 사유 29(RotationApprovalRequired) Hold 안건의 등록 여부와 만료 시각(12-04) | 등록 계정 `["rotation", 설정, 번호]`(그런 안건이 있을 때만, `getMultipleAccounts` 한 번 더) |

- 기준 시각은 클러스터의 블록 시각(`getSlot`, `getBlockTime`)이다. 못 읽으면 이 PC 시각을 쓰고 그렇게 표시한다.
- 종료 코드: 0 = 기다리는 것 없음, 3 = 대기 중 정책, 탈출 요청, 실행 대기 안건, 해석하지 못한 검토 기록 중 하나라도 있음(확인 필요), 1 = 오류(조회 실패 포함).
- 해석 못 한 검토 기록(12-04): 가드 프로그램 소유인데 지금 코드의 레이아웃(133바이트)이 아닌 기록은 예전에는 조용히 건너뛰었다. 지금은 `unreadable_records`(번호, 길이)로 세고 `complete: false`, 종료 코드 3으로 끝낸다. 같은 프로그램 주소(74kJ…)에 예전 빌드가 남긴 기록이 섞이면 이렇게 나온다. [사실] 예전에는 이 경우 대기 안건이 없으면 종료 코드 0이었다.
- 가드 검토 전인 승인 안건(12-04): Squads에서 Approved인데 가드 검토 기록이 없는 안건 번호를 `approved_unreviewed`로 보여 준다. 종료 코드에는 넣지 않았다.
- 등록 여부(12-04): 사유 29 안건마다 `rotation_receipt`가 `{"status": "registered", "expires_at", "expired"}`, `{"status": "missing"}`, `{"status": "unknown"}` 중 하나다. 다른 사유는 null.
  - missing: 등록 계정이 없다(등록 안 함, 또는 닫음). 대기가 끝나도 가드가 실행하지 않는다.
  - registered인데 expired: 만료가 지나 실행되지 않는다. 정책 권한자가 닫고 다시 등록하면 된다.
  - unknown: 등록 계정 조회가 실패했거나 레이아웃이 다르다. `complete: false`가 되고 번호가 `unreadable_receipts`에 들어간다. 종료 코드는 그대로 3이다(대기 안건이 있으므로).
  - 메시지 해시가 맞는지는 보지 않는다. 실행 때 가드가 확인한다.
  - 판정 뒤 정책이 강화되어 지금은 등록이 필요해진 안건(review 때 사유 1)은 사유 29로 보이지 않는다. 가드는 execute 때의 판정으로 등록을 요구한다.
  - 비용: 그런 안건이 있을 때만 `getMultipleAccounts`를 ⌈k/100⌉번 더 부른다(k는 사유 29 안건 수).
- 3은 사고가 아니라 "사람이 볼 것이 있다"는 뜻이다. JSON의 `pending_policy`, `exit_ready_at`, `waiting`, `unreadable_records` 중 어느 것 때문인지 보고 담당자가 확인한다. 대기 중 정책과 탈출 요청은 고객 멤버가, Hold 안건은 고객 멤버(`request_cancel`, 그 뒤 누구나 `cancel_proposal`)가 다룬다.
- 비용: 안건 번호 1부터 `transaction_index`까지 번호마다 주소 2개를 계산해 `getMultipleAccounts` 100개씩 읽는다. 안건 n개면 호출 ⌈2n/100⌉번. [사실] 모의 RPC(로컬, 디버그 빌드)에서 안건 3,000개는 호출 60번, 약 0.95초였다(`watch_cost_grows_with_the_proposal_count`). [추정] 실제 RPC는 호출마다 왕복 시간이 더해져 몇 초에서 수십 초. 증분 조회는 아직 없다.
- [옛 빌드 기록] 빌드 D까지는 execute에서 막힌 사유가 계정에 남지 않고 가드 이벤트(`GuardVerdict`)에만 남았다. 12-12 레이아웃 3부터 검토 기록에 저장되어 watch가 보여 준다.
- 지금 코드(12-12 레이아웃 3)의 계정 레이아웃만 읽는다(설정 2,129바이트, 장부 2,400바이트, 기록 174바이트). 빌드 D 계정(설정 1,842바이트, 기록 133바이트)이면 "빌드 D 레이아웃"이라고 알리고 끝낸다. 다른 빌드의 계정이면 읽지 않고 그렇게 알린다. [사실] devnet 74kJ…의 기존 멀티시그 `4Q2t…aWv8`을 읽기만 해 보니 설정 계정이 1,121바이트(12-03 수정 전 빌드)라 "다른 빌드의 레이아웃"으로 끝났다.
- [사실] 12-03 저녁 빌드 C로 74kJ…에서 만든 멀티시그 `ChRw…49cG`, `EsRi…ynhS3`를 읽기만 해 보니, 정책(지연 10초, 탈출 대기 120초), 실행 대기 안건(Approved로 남은 #7, #2), 상태별 검토 수가 나왔다.
- 계정 레이아웃은 `kova_rules::guard_state`가 읽는다. 하니스 장면이 실제 가드 프로그램이 만든 계정을 이 코드로 읽어 맞는지 확인한다(T1, D-M5-key).
- 자동 테스트: `cli/tests/cli.rs`의 `watch_*` 일곱 개(등록 여부 네 상태와 조회 실패는 `watch_shows_whether_a_rotation_hold_has_a_receipt`, 12-04. 나머지는 모의 RPC로 Hold, 대기 중 정책, 탈출 요청, 종료 코드 3, 읽기 메서드만 부르는지, 조용한 가드는 0, 다른 레이아웃과 가드 없음은 1, 해석 못 한 기록은 3, 기록 조회 실패는 1, 안건 3,000개의 호출 수).
- 웹에는 넣지 않았다. 웹의 RPC 중계가 `getMultipleAccounts`를 허용하지 않고 화면도 새로 만들어야 해서다.

## 주소 하나에서 따라가는 계정

| 대상 | 방법 | 상태 |
|---|---|---|
| 멀티시그 본체 | `getAccountInfo` → `kova_rules::squads::Multisig::parse` | 동작 |
| 멤버 성격 | ed25519 곡선 위면 단일 키, 아니면 PDA(다른 멀티시그 등) | 동작 |
| vault | PDA `["multisig", ms, "vault", i]` 계산, 잔액 조회 | 동작 |
| 가드 | 멤버 중 PDA `["signer", ms]`(가드 프로그램)가 있고 설정 PDA `["guard", ms]`가 있는지. 있으면 설정 계정의 정책 권한자(40~72바이트)와 증명자(72~104바이트)를 읽어 보여 주고, 이 멀티시그 멤버인지 표시한다(12-03, 설치 선점 확인용). JSON에는 `guard_policy_authority`, `guard_attester` | 동작 |
| spending limit | Squads `getProgramAccounts`: 판별자 `sha256("account:SpendingLimit")[..8]` + offset 8 = 멀티시그 | 동작 |
| stake | Stake `getProgramAccounts`: offset 44(withdrawer) = 단일 키 멤버 / config_authority / vault | 동작, mainnet에서 필터 검증 |
| 업그레이드 권한 | Loader v3 ProgramData: offset 0 = 3, offset 12 = `[1] + 키`. 이어서 Program 계정을 역조회 | 동작, mainnet에서 필터 검증 |
| durable nonce | System 프로그램 전체 조회가 필요하다 | **못 봄**. 멤버 거래 기록 분석이 다음 단계 |
| 프로토콜 admin | 프로토콜마다 위치가 다르다 | **못 봄**. `--trace`(AI) 대상 |
| 핫월렛 출금 증명 | 단일 키 지갑 입력용 | 멀티시그 입력에는 해당 없음 |

조회에 실패하거나 확인하지 못한 항목은 `확인 범위`에 따로 표시한다. 그런 항목이 있으면 점수 옆에 "실제 점수는 이보다 낮을 수 있음"을 붙인다. 확인하지 않은 항목을 안전하다고 보지 않는다. 지출 한도나 가드 설정 조회가 실패하면 설치 판정도 "판단 불가"(종료 코드 2)로 끝난다(12-04).

## 실측

### 2026-12-05~07 (개발 세션, devnet 공개 RPC, 읽기만)

- 실행 파일: 지금 코드로 다시 빌드한 `kova`. 서명이나 거래 전송은 없다. 대상은 12-05에 빌드 D를 올린 두 프로그램의 장면 멀티시그다(`docs/research/12-devnet-build-d-2026-12-05.md` 6장에 출력 원문).
- [사실] 74kJ…, 멀티시그 `ETfyPqhhS21wt7UD9WTJeZ61XipNNP82j3NYgL8EXp2j`(장면 30): 사유 29 Hold 안건 #4는 "등록 있음(만료 1797084307)", #5는 "등록 없음: 대기가 끝나도 실행 안 됨"으로 나왔다. 종료 코드 3.
- [사실] AQvb…, 멀티시그 `3nYtyGR8CzsDbNwxj1XkbMtx2AWPpLraHSFnqh4iKEY6`(장면 11, `--guard-program AQvb…`): 정책(지연 60초, 탈출 대기 86400초)과 "탈출 요청 있음: 탈출 가능 시각 1796566306"이 나왔다. review에서 Allow였지만 execute에서 막힌 #6, #9가 실행 대기로 나왔다. 종료 코드 3.
- 그래서 아래 12-05 본부 실측에서 확인하지 못한 등록 표시는 실제 devnet 계정에서 확인됐다.

### 2026-12-05 (본부 실행, 공개 RPC, 읽기만)

- 실행 파일: 12-04 15:49 빌드한 `kova`(커밋 `b26e4b7`, 12-04 점수 정리와 설치 판정 포함). 서명이나 거래 전송은 없다.
- 원본 출력(`score-*.json`, `devnet-*.txt`)과 요약(`summary-mainnet.json`, `README.md`)은 저장소 밖 `C:\Users\GeonPark\Desktop\claude-migration\kova-roles\2026-12-05-CLI-실측\`에 있다.

**메인넷 14개** (`kova score --json`, 대상은 12-03 V3a 대조와 같은 멀티시그, `docs/research/10-v3a-mainnet-compare-2026-12-03.json`)

| 멀티시그 | 구성 | time_lock | 점수(12-05, 12-04 체계) | 점수 v2(12-13 다시 실행) | 발견 규칙 | 설치 판정 이유 | 초 |
|---|---|---|---|---|---|---|---|
| `7mwF…` | 2-of-3 | 0 | 60 | 60 C | S-TL0, S-NOGUARD | not_structure_b, not_fresh | 18.2 |
| `2Pby…` | 2-of-6 | 0 | 50 | 50 D | S-TL0, S-NOGUARD, S-LOW-TH | not_structure_b, not_fresh | 22.2 |
| `2sap…` | 3-of-5 | 0 | 60 | 60 C | S-TL0, S-NOGUARD | not_structure_b, not_fresh | 16.5 |
| `5BBJ…` | 2-of-3 | 0 | 30 | 20 F | S-SPEND(2건), S-TL0, S-NOGUARD | critical, not_structure_b, not_fresh | 19.1 |
| `5qpr…` | 2-of-3 | 0 | 30 | 20 F | S-SPEND(2건), S-TL0, S-NOGUARD | critical, not_structure_b, not_fresh | 13.9 |
| `61Uu…` | 2-of-3 | 0 | 30 | 20 F | S-SPEND, S-TL0, S-NOGUARD | critical, not_structure_b, not_fresh | 29.5 |
| `8N3T…` | 3-of-6 | 0 | 10 | 0 F | S-SPEND(3건), S-TL0, S-NOGUARD, S-LOW-TH, S-UPG-KEY | critical, not_structure_b, not_fresh | 73.8 |
| `Be4e…` | 2-of-3 | 0 | 60 | 60 C | S-TL0, S-NOGUARD | not_structure_b, not_fresh | 12.2 |
| `CiE7…` | 1-of-1 | 300 | 40 | 30 F | S-SPEND, S-NOGUARD, S-LOW-TH | critical, not_structure_b, not_fresh | 3.0 |
| `HpGr…` | 2-of-4 | 0 | 20 | 10 F | S-SPEND(2건), S-TL0, S-NOGUARD, S-LOW-TH | critical, not_structure_b, not_fresh | 19.6 |
| `Hqz3…` | 2-of-5 | 0 | 20 | 10 F | S-SPEND, S-TL0, S-NOGUARD, S-LOW-TH | critical, not_structure_b, not_fresh | 23.1 |
| `2kEz…` | 1-of-1 | 0 | 50 | 50 D | S-TL0, S-NOGUARD, S-LOW-TH | not_structure_b | 4.3 |
| `2ypD…` | 1-of-1 | 0 | 50 | 50 D | S-TL0, S-NOGUARD, S-LOW-TH | not_structure_b | 8.6 |
| `36Ej…` | 1-of-1 | 0 | 50 | 50 D | S-TL0, S-NOGUARD, S-LOW-TH | not_structure_b | 9.5 |

- [사실] 14개 모두 정상 종료했고 오류(종료 코드 1)는 없었다. 종료 코드는 모두 2(`blocked`)다. 가드 멤버가 없는 일반 멀티시그라 모두 `not_structure_b`, 안건이 있는 11개는 `not_fresh`, 지출 한도가 있는 7개는 `critical`도 함께 나왔다.
- [사실] 점수 분포(12-05, 12-04 체계): 60점 3개, 50점 4개, 40점 1개, 30점 3개, 20점 2개, 10점 1개.
- [사실] 12-13에 지금 코드(점수 v2)로 같은 14개를 다시 돌렸다(`kova score <주소> --json`, mainnet 공개 RPC, 읽기만). 발견 규칙, 설치 판정(`blocked`), 종료 코드(모두 2)는 12-05와 같다. 설치 판정 이유는 `CiE7…`(time_lock 300초)에만 `time_lock_not_zero`가 더해졌다(12-12 레이아웃 3에서 생긴 설치 조건). 점수는 지출 한도가 있는 7개만 바뀌었다: S-SPEND가 30에서 40이 되어 10점씩 내려갔고(`5BBJ…`, `5qpr…`, `61Uu…` 30→20, `CiE7…` 40→30, `HpGr…`, `Hqz3…` 20→10), `8N3T…`는 S-UPG-KEY도 10에서 20이 되어 10→0이다. 7개 모두 치명 상한(39점) 아래라 상한은 점수를 바꾸지 않았다. 등급은 C 3개, D 4개, F 7개. 14개 모두 nonce와 프로토콜 관리자 키는 확인 못 함(부분 조회)이다.
- [사실] 12-04 점수 정리가 실제 계정에서 테스트대로 동작했다. 1-of-1 네 개는 모두 S-LOW-TH가 나왔다. 셋은 50점(12-04 전 규칙이면 60점), 지출 한도까지 있는 `CiE7…`은 40점(전 규칙이면 50점)이다. 지출 한도가 2~3개여도 S-SPEND는 한 번만 뺐다(`8N3T…`는 10점, 12-04 전 규칙이면 0점).
- 걸린 시간은 3~74초다. 지출 한도와 프로그램 조회가 많은 곳이 오래 걸렸다.

**devnet 장면 멀티시그 5개** (`kova score`, `kova watch`)

| 멀티시그 | `kova score` | `kova watch` | 메모 |
|---|---|---|---|
| `A5KZ…`(장면 1~12) | 종료 2, 50점, 설치 불가 (v2: 50점 D) | 종료 3, 실행 대기 #6, #9 | 장면 12에서 탈출해 고객 1-of-1만 남음. 가드 설정 계정은 남아 watch가 읽음 |
| `3fab…` | 종료 2, 50점 (v2: 50점 D) | 종료 0, 기다리는 것 없음 | 가드 멤버 없음 |
| `ChRw…` | 종료 0, 80점, 설치됨 (12-13 다시 실행: 종료 2, 60점 C, "이전 버전 가드(빌드 D), 보호 범위 확인 불가") | 종료 3, 실행 대기 #7 | 정책 권한자는 멤버, 증명자는 멤버 아님으로 표시 |
| `EsRi…` | 종료 0, 설치됨 (12-13: 종료 2, 60점 C, 빌드 D 가드) | 종료 3, 실행 대기 #2 | |
| `Fe5u…` | 종료 0, 설치됨 (12-13: 종료 2, 60점 C, 빌드 D 가드) | 종료 3, 실행 대기 #8 | |

- [사실] score의 종료 코드 0/2와 watch의 0/3이 실제 devnet 계정에서 문서대로 나왔다.
- [사실] 12-13에 같은 명령(`kova score <주소> --rpc https://api.devnet.solana.com`)을 지금 코드로 다시 돌렸다. 12-13부터 CLI도 진단 웹처럼 가드 설정 형식을 확인한다(설정 계정 2,129바이트, 판별자, 멀티시그, 지급 기록 장부). 가드가 있던 셋(ChRw, EsRi, Fe5u)은 74kJ…에 남은 빌드 D 형식 설정(1,842바이트)이라 "이전 버전 가드, 보호 범위 확인 불가"가 되어 S-TL0과 S-NOGUARD가 감점되고 60점 C, 종료 코드는 0에서 2가 됐다(설치 판정 `unknown`). 가드가 없는 둘(A5KZ, 3fab)은 50점 D, 종료 2로 그대로다. 레이아웃 3 가드의 예는 웹 화면 절의 `2xCv…woUp`(100점 A)이다.
- [사실] 공개 devnet RPC가 토큰 프로그램 전체 조회를 막아 "토큰 위임"이 "실패"로 나왔고, 점수 옆에 "실제 점수는 이보다 낮을 수 있음"이 붙었다.
- [사실] watch의 "실행 대기"는 review에서 Allow였지만 execute에서 막힌 안건(예: Binance형 장면)이다. 막힌 사유는 계정에 남지 않아 watch가 보여 줄 수 없다고 출력이 밝힌다.
- [사실] 사유 29 안건의 등록 표시는 이 실측 때 devnet에 그 빌드(12-04 추가분)가 없어 확인하지 못했다. 모의 RPC 테스트(`watch_shows_whether_a_rotation_hold_has_a_receipt`)로만 확인했다. 같은 날 밤 빌드 D를 올린 뒤 확인했다(위 2026-12-05~07).

### 2026-12-01 (이전 기록, mainnet 공개 RPC, 12-04 점수 정리 전)

- 최근 Squads 거래에서 찾은 실제 멀티시그 2개에 실행했다.
  - 2-of-3, time_lock 0
  - 3-of-5, time_lock 0
- 둘 다 결과는 60/100이었다. 발견 항목은 S-TL0(즉시 실행 가능)과 S-NOGUARD(실행 단 검사 없음)였다. 이 둘만 걸린 멀티시그는 점수 v2에서도 60점(C)이다.
- 한 번에 1.6초 정도 걸렸다.
- stake(offset 44)와 ProgramData(offset 12) 필터는 알려진 계정으로 맞는지 확인했다.
  - stake 계정 `AKFazo…w2Xa`가 그 withdrawer로 찾아졌다.
  - Drift 프로그램 권한자로 ProgramData 목록이 나왔다.
- vault 주소를 넣으면 "멀티시그 주소를 넣으라"는 안내와 함께 종료 코드 1로 끝난다.

## 한계

- 공개 RPC는 `getProgramAccounts`를 요청 수로 제한한다(429).
  - CLI는 1.5초, 3초, 6초 간격으로 다시 시도하고, 그래도 실패하면 "실패"로 표시한다.
  - 시연에는 전용 RPC(`KOVA_RPC_URL`)를 권장한다.
- 권한을 **직접** 가진 계정만 찾는다. 다른 키를 거친 위임은 `--trace`(AI) 대상이다.
- 프로그램 코드 버그와 오프체인 키 관리는 진단하지 않는다.

## AI 추적(`--trace`) 원칙

- 참고용으로만 쓴다. 점수와 가드 판정에 반영하지 않는다.
- 공개 온체인 데이터와 검증된 소스나 IDL만 보낸다. 키나 서명은 보내지 않는다.
- 가져온 소스는 데이터로만 다룬다. 빌드하거나 실행하지 않는다.
- 결과에는 근거 코드 위치를 반드시 붙인다.
- `KOVA_AI_KEY`가 없으면 이 단계는 건너뛴다. 나머지는 그대로 동작한다.

## 웹 화면 (`kova web`)

```bash
bash scripts/build-web.sh          # kova_rules → web/kova.wasm (먼저 한 번)
cargo build -p kova_cli --release  # 화면 파일과 wasm이 바이너리 안에 들어간다
./target/release/kova web          # http://127.0.0.1:8765
```

- **구성**
  - `web/index.html`, `web/app.js`: 화면
  - `web/kova.js`: RPC 조회. `cli/src/collect.rs`와 같은 순서로 계정을 따라간다
  - `web/kova.wasm`: `crates/kova_wasm`. `kova_rules`의 파서, 스코어러, PDA 계산을 그대로 내보낸다
- **판정 위치**: 화면의 판정은 전부 WASM 안의 `kova_rules`가 한다. 온체인 가드가 쓰는 코드와 같다.
- **RPC 중계**
  - mainnet 공개 RPC는 브라우저에서 보낸 요청을 403으로 거부한다.
  - 그래서 `kova web`이 `/rpc`에서 읽기 메서드 2개(`getAccountInfo`, `getProgramAccounts`)만 대신 전달한다.
  - 그 밖의 메서드는 403으로 거부한다.
  - 127.0.0.1에서만 열린다.
  - 전용 RPC의 API 키는 서버 쪽(`KOVA_RPC_URL`)에만 있고, 화면에는 나가지 않는다.
- **화면 구성**
  1. 진단: 주소를 입력하거나 가상 예시를 고른다. 가드가 설치된 멀티시그면 설정 요약에 정책 권한자와 증명자, 이 멀티시그 멤버인지가 나온다(12-03 추가. devnet 멀티시그 `4Q2t…aWv8`을 읽기만 해서 CLI와 웹 모두 확인).
  2. 어디서 동작하나: 구조 B 그림
  3. 사건 장면 재생: Kiln형, Binance형, 정상 지급, 가드 건너뛰기. 모두 LiteSVM 실측값이다.
  4. CLI 사용법
  5. 규칙표
  6. 범위
- **실측 (2026-12-01)**
  - 메인넷 멀티시그 `7mwF…TWLC`를 화면에서 진단한 결과가 CLI와 같았다: 60/100, S-TL0, S-NOGUARD. 점수 v2에서도 60점이고 등급은 C다(12-13 CLI로 다시 확인).
  - 가상 예시 2-of-5는 30/100이 나왔다. 점수 v2에서도 30점 F다.
  - [사실] 12-13 점수 v2: `web/kova.wasm`은 지금 `scorer.rs`로 새로 빌드한 파일과 바이트가 같다(sha256 `8c699a6c…`). devnet 금고 `2xCv…woUp`(가드 `AQvb…`)를 웹과 CLI로 읽은 결과가 같았다: 100점 A, 감점 0, 가드가 막음 3(S-TL0, nonce 둘), 확인 못 함 3, 최저 점수 50.
  - 휴대폰 폭(375px)에서 가로 스크롤이 없다.
- **디자인 (2026-12-01 개편)**: Squads, Helius, Drift 실제 화면(docs/design-refs/)을 기준으로 다크 전용, 빛줄기 히어로(execute 게이트에서 차단된 빔만 멈춤), 흰 알약 버튼으로 바꿨다.
- **같은 코드 확인**: Node에서 `web/kova.js`와 WASM으로 같은 멀티시그를 진단했다. 결과가 CLI와 일치했다(점수, 발견 항목, vault PDA).

## devnet 재현 (`scripts/devnet.sh`, 2026-12-01)

웹과 설명서에서 "막는다"고 적은 장면을 실제 Squads v4 명령만으로 재현하는 실행기다(`harness/src/bin/live.rs`). Squads 계정을 손으로 써 넣지 않기 때문에 같은 코드가 로컬과 devnet에서 똑같이 돈다.

- [사실] 이 절의 devnet 결과는 12-01 빌드(설명서 7.1의 빌드 A, 프로그램 74kJ…, 운영 바닥)로 찍은 것이다. 그 뒤의 devnet 기록(빌드 B: 12-02 개발 모드, 12-03 V4 운영 바닥 AQvb… 170단계와 12-04 실제 24시간 뒤 탈출 6/6)은 설명서 7.1과 README "실행 기록"에 있다.
- [사실] 빌드 C(12-03 결함 수정 뒤)는 12-03 저녁 74kJ…에 개발 모드로 올려 장면 1~25를 돌렸다(설명서 7.1, `07-live-dev-devnet-*-2026-12-03*.md`). 12-04 추가분(권한 교체 등록, 6019)을 넣은 빌드 D는 12-05에 74kJ…(개발 모드)와 AQvb…(운영 바닥)에 올렸다. 74kJ…는 장면 1~25 180/180과 권한 교체 등록 장면 26~30 38/38, AQvb…는 장면 0~24 166/166과 12-07 실제 24시간 뒤 탈출 6/6이다(`docs/research/12-devnet-build-d-2026-12-05.md`). 빌드 C부터는 장면 0의 `initialize`에 고객 멤버 서명이 필요하다. 장면 9의 새 주소 시간창 대기(3,600초)와 그 뒤 단계는 devnet에서 생략하고 로컬에서만 확인한다.

```bash
cargo run --release -p kova_harness --bin live -- local   # LiteSVM, 시계 이동, 증명 장면 제외
scripts/devnet.sh deploy                                    # 가드 배포 (devnet 전용 버리는 키 .keys/devnet-payer.json)
scripts/devnet.sh run                                       # 1단계: 0~11번 장면
scripts/devnet.sh exit                                      # 2단계: 탈출, 1단계보다 24시간 이상 뒤
KOVA_ROTATION_PROGRAM=<업그레이드 권한이 지불자인 프로그램> ./target/release/live devnet-rotation   # 장면 26~30 (권한 교체 등록, 12-05)
KOVA_DEV=1 KOVA_ATTACKS_ONLY=B-M2 ./target/release/live devnet-attacks   # 공격 장면 일부 (12-05)
```

| 장면 | 막는 모듈 | devnet 결과 |
|---|---|---|
| 0 설치: Squads `multisig_create_v2`(고객 + 가드 2-of-2) + `initialize` | 구조 B | 성공 |
| 1 정상 지급 0.05 SOL | 없음 | 검토 → 실행 → 지급 |
| 2 Kiln형: stake 출금 권한 변경 | M-AUTH | 검토에서 거절 |
| 3 vault 소유권 이전(system Assign) | M-OWNER | 검토에서 거절 |
| 4 Drift형: durable nonce로 미리 받아 둔 승인 + 업그레이드 권한 탈취 | 구조 B | 승인은 들어가지만 가드가 거절 |
| 5 실행 권한 멤버 추가 | M-CONFIG | 검토에서 거절 |
| 6 Binance형: 증명 없는 0.3 SOL 이체 | M-PROOF | 실행 단 차단(reason 9), 잔액 변화 없음 |
| 7 고객이 Squads 실행 직접 호출 | 구조 B | Squads `Unauthorized`(6004) |
| 8 큰 지급 + 틀린 키 증명 / 올바른 증명 | M-PROOF | 틀린 키 차단(reason 10), 올바른 증명은 지급 |
| 9 새 주소 한도 0.15 SOL / 전체 한도 0.5 SOL | M-CAP | 넘는 순간 차단(reason 12, 11) |
| 10 정책 완화(Reject→Delay) 후 stake 권한 변경 | 대기 | 즉시 적용 거부(6009), 60초 뒤 적용 / 즉시 실행 차단(reason 13), 60초 뒤 실제 권한 변경 |
| 11 탈출 1단계 | 탈출 | 요청 전과 직후 거부(6011), 요청 이벤트 |
| 12 탈출 2단계 | 탈출 | 실행 대기 중 (24시간) |

결과와 거래 링크: `docs/research/07-live-devnet-2026-12-01.md` (60/60), 로컬: `07-live-local-2026-12-01.md` (64/64).
devnet 정책은 금액만 작게 줄였다(증명 0.2 SOL 초과, 시간당 0.5 SOL, 새 주소 0.15 SOL). 가드의 업그레이드 권한은 devnet 키에 있다(메인넷은 감사 후 고정 예정).

### 추가 케이스 (`scripts/devnet.sh extra`, 새 멀티시그에서)

| 장면 | 확인하는 것 | devnet 결과 |
|---|---|---|
| 13 설치 거부 | 고객도 실행 권한을 가진 멀티시그 / threshold 1 멀티시그 | `initialize` 거부(6000) |
| 14 정상 지급에 끼운 숨은 명령 | 0.01 SOL 지급 + stake 권한 변경을 한 안건에 | 검토 거절, 거절된 안건 실행 시도도 거부(6007) |
| 15 해석 못 하는 호출 | 모르는 프로그램(Memo), vault가 가드 자신을 호출, vault가 Squads를 호출 | 셋 다 검토 거절 (fail-closed) |
| 16 일반 경로의 가드 제거 / spending limit 추가 | M-CONFIG | 가드 제거는 승인되지만 탈출 대기(24시간)만큼 실행 차단(reason 13), spending limit은 거절 |
| 17 검토 없이 실행 | review 기록 없음 | 실행 거부(3012), 검토 뒤에는 실행 |
| 18 증명 오용 | 다른 안건의 증명 / 만료된 증명 / 10분 넘게 유효한 증명 | 셋 다 차단(reason 10), 자기 증명은 통과 |
| 19 정책 권한 | 다른 키의 정책 변경, 탈출 요청 / 대기 60초 하한 아래로 / 한도 강화 | 거부(2001) / 거부(6001) / 강화는 즉시 적용돼 바로 다음 지급 차단(reason 11) |
| 20 기록만(Observe) 모드 | 한도 모듈을 기록만으로 완화 | 적용 전엔 차단, 60초 뒤 적용되면 한도를 넘어도 지급되고 사유는 이벤트에 남음 |
| 21 탈출 취소 | 요청 → 중복 요청 → 취소 | 중복 요청 거부(6010), 취소 뒤 탈출 시도 거부(6011) |

결과와 거래 링크: `docs/research/07-live-devnet-extra-2026-12-01.md` (59/59). 로컬은 1~21번 전체 113/113.
