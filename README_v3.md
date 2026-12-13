# KOVA Guard (솔라나 버전)

> 2026-12-07 기준. 지금 코드는 빌드 D다(결함 수정 3차, V1b 재검토 수정, 두 단계 취소, 탈출 권한 분리, `kova watch`, 12-04 권한 교체 등록까지). devnet 두 프로그램에 올려 돌렸고, 실제 24시간 뒤 탈출까지 확인했다. 처음 초안은 2026-12-03이다. 공개 여부와 내용은 참가자가 확정한다.
>
> 갱신 2026-12-05: 12-04 변경(설치 판정, 점수 정리, 권한 교체 등록, 6019)과 devnet 배포 상태, 테스트 수, 12-05 실제 체인 CLI 실측을 반영했다. 새 기능은 없다.
>
> 갱신 2026-12-07: devnet 두 프로그램에 지금 코드(빌드 D)를 올려 돌린 기록(12-05~07)과 12-07 로컬 회귀를 반영했다. 가드 코드는 바꾸지 않았다.
>
> 갱신 2026-12-12: 가드 코드를 레이아웃 3으로 바꿨다(약점 F1~F16, F19 보완, 계정 모양 변경, 커밋 전). 바뀐 것과 로컬 결과는 [`docs/research/15-complete-fixes-layout3-2026-12-12_v2.md`](docs/research/15-complete-fixes-layout3-2026-12-12_v2.md)에 있다.
>
> 갱신 2026-12-12 (2판): devnet 두 프로그램에 레이아웃 3을 올려 돌렸다(74kJ…는 개발 모드, AQvb…는 운영 하한). 아래의 빌드 D devnet 기록은 모두 **옛 빌드 기록**이다. 항목별 거래 링크는 [`docs/research/16-devnet-layout3-links-2026-12-12_v3.md`](docs/research/16-devnet-layout3-links-2026-12-12_v3.md), `kova watch` 웹훅 실측은 [`docs/research/17-watch-webhook-devnet-2026-12-12.md`](docs/research/17-watch-webhook-devnet-2026-12-12.md)에 있다.
>
> 갱신 2026-12-13 (README 3판, 이 파일): 출금 주소록(커밋 `4a6a667`)을 반영했다. 새 주소 상한(`new_dest_cap_lamports`)을 0으로 둔 금고를 이 문서에서 "출금 주소록을 켠 금고"라고 부른다. 바뀐 것과 devnet 결과는 [`docs/research/20-address-book-2026-12-13.md`](docs/research/20-address-book-2026-12-13.md)에 있다. 바뀐 곳은 이 머리말, 겨냥 사고 설명, "테스트넷만 쓴다", 구성, 빌드의 테스트 수, CLI 명령, 장면 실행, 실행 기록 표다. 앞 판은 `README_v2.md`다.

키는 그대로인데 서명하는 사람이나 서명 시스템이 속아서 "정상 서명"으로 자산이 빠져나가는 사고(Kiln, Drift, Binance형)를 겨냥한다. KOVA는 Squads v4 멀티시그 앞에 실행 단 검문소를 세운다. 고객 멀티시그와 KOVA 가드 PDA를 바깥 2-of-2 멀티시그로 묶고 가드만 실행 권한을 갖게 해서, 승인이 모였더라도 실행되는 순간 온체인 가드가 안건 내용을 해독해 사건에서 뽑은 규칙으로 다시 검사한다. 걸리면 실행하지 않고 기록을 남긴다. 가드를 달기 전에는 지금 멀티시그 설정이 어떤 사건 유형에 열려 있는지 점수로 보여 주는 스코어러(CLI, 웹)를 쓴다. 규칙 코드는 하나이고 가드, CLI, 웹이 같은 코드를 쓴다.

Binance형은 실제 사건을 막은 기록이 아니라 같은 기법을 솔라나로 옮긴 재현이다. 증명자가 속아 서명한 출금의 결과는 금고 설정에 따라 다르다(12-13).

- [사실] 출금 주소록을 켠 금고(새 주소 상한 0)는 한 번도 지급하지 않았고 등록하지도 않은 주소로 가는 SOL 지급을 execute에서 거부한다. 증명자 서명이 붙어도 거부한다(사유 12, `NewDestCapExceeded`). devnet 운영 설정 AQvb…에서 증명 붙은 0.25 SOL 지급이 `kova: execute blocked, reason 12`로 끝났고 금고 0.26 SOL은 그대로였다([거래 `ywd1qiRN…`](https://explorer.solana.com/tx/ywd1qiRNWwftkaHEK9PGTzWZPY6yw5fBwtGc9SR17mc3nLx9CZCukSNiotxyDCY8ALXDXbQmzV3piWbmVYQ37qr?cluster=devnet)).
- [사실] 새 주소 상한이 0보다 큰 금고는 12-03 결정("증명이면 면제")대로 증명이 붙은 지급이 새 주소 상한을 받지 않는다. 이때 증명자가 속은 지급을 붙잡는 것은 시간당 총 상한뿐이라 결과는 "부분"이다.
- [사실] 토큰 출금은 출금 주소록을 켠 금고에서도 여전히 "부분"이다. 처음 보는 토큰 계정으로의 이체는 증명이 있으면 통과하고, 피해 크기는 민트별 토큰 상한으로만 묶인다.
- 주소 등록은 정책 권한자가 요청하고 완화 대기(운영 24시간 이상, 탈출 대기를 7일로 둔 금고는 7일)를 지나야 적용된다. 요청은 체인 이벤트로 남고 대기 중에 취소할 수 있다. 공격자가 주소를 등록하고 그 대기 동안 아무도 알아채지 못하면 통과한다. 등록 주소는 지급 주소 목록 16칸 안에서만 유지되고, 받는 주소가 계속 바뀌는 곳(거래소 핫월렛 같은)에는 맞지 않는다.
- CLI에 주소록을 기본으로 켜는 설정은 없다. `kova install`의 `--new-dest-cap`에 0을 직접 줘야 한다(코드상 받는 값이고, CLI로 0을 넣어 설치해 본 기록은 없다). 설치 뒤 0으로 낮추는 정책 변경 명령은 CLI에 없다.

자세한 설명은 [`docs/explainer.md`](docs/explainer.md)에 있다. 출금 주소록까지 반영한 판은 [`docs/explainer_v4.md`](docs/explainer_v4.md), 기술 백서는 [`docs/whitepaper_v4.md`](docs/whitepaper_v4.md), CLI 설명은 [`docs/cli_v3.md`](docs/cli_v3.md)다.

위협 모델, 보호 대상, 실패 조건(한계 16개), 검증 방법을 한 문서로 모은 자기선언은 [`docs/self-declaration.md`](docs/self-declaration.md)에 있다(T05 형식 3판, 12-07).

## 테스트넷만 쓴다

- 가드는 **devnet에만** 배포되어 있다. 메인넷 배포는 하지 않았다. devnet 프로그램은 둘이다. 12-13에 둘 다 출금 주소록을 넣은 코드(레이아웃 3 그대로, 커밋 `4a6a667`)로 업그레이드했다.
  - `74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX`: 지금 코드의 **개발 모드(대기 단축)** 빌드. 12-13 업그레이드(슬롯 532492592), 486,000바이트, programdata 헤더 뒤 sha256 앞 16자 `9b6cb58d9709f7c0`(아래 "개발 모드와 운영 모드"). 그 전은 12-12 배포(슬롯 532149827, 481,120바이트, `36bc926f3018d600`).
  - `AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ`: 지금 코드의 운영 하한(정책 지연 60초, 탈출 대기 24시간) 빌드. 12-13 업그레이드(슬롯 532492242), 485,840바이트, programdata 헤더 뒤 sha256 앞 16자 `1bd4ac28b888c4db`. 그 전은 12-12 배포(슬롯 532183556, 480,960바이트, `4bf7c1eaab8221bc`).
  - [사실] 업그레이드 뒤에도 계정 크기(설정 2,129바이트, 장부 2,400바이트)는 그대로이고, 12-12에 만든 금고(`2xCv…`, `717X4Z…`, `G8kv…`)는 CLI로 그대로 읽힌다. 되돌리기용 이전 바이너리는 저장소 밖에 두었다(`docs/research/20-address-book-2026-12-13.md` 7장).
- [사실] 출금 주소록 기록(12-13, 업그레이드한 두 프로그램, 정리는 `docs/research/20-address-book-2026-12-13.md`):
  - 주소록 장면 D1, D2: 74kJ…(개발 모드) 2차 실행 59/59, 로컬 LiteSVM(운영 바닥, 시계 이동) 45/45. AQvb…(운영 설정)는 25/26이고 실패 1줄은 하니스가 devnet 오류 번호 형식을 읽지 못한 것이다(거래 자체는 기대한 6009로 실패). AQvb…는 등록 대기 24시간 때문에 다시 돌리지 않았다. 74kJ… 1차 실행 50/53의 실패 3줄도 같은 판정기 문제다.
  - 레이아웃 3 기존 장면 회귀: AQvb… 0~24 194/194(55, 69, 70), 74kJ… 1~25 226/226(75, 70, 70, 11). 개발 모드 줄 수가 12-12보다 많은 것은 12-12 뒤에 붙은 회수 단계 줄 때문이고 장면은 같다.
  - 권한 교체 등록 장면 26~30은 이번에 돌리지 않았다. 지불자가 업그레이드 권한을 가진 대상 프로그램이 필요한데, 12-12에 쓴 대상은 권한이 장면 금고로 넘어가 있다. 이 장면과 주소록 변경이 닿는 코드는 없다고 본다 [추정].
  - 전체 `cargo test` 136개 통과(kova_rules 65, CLI 2 + 47 + 13, 가드 2, wasm 7).
- [사실] 옛 빌드 기록. 빌드 D의 devnet 기록(12-05~07, 정리는 `docs/research/12-devnet-build-d-2026-12-05.md`):
  - 74kJ…(개발 모드): 장면 1~25 180/180(한 빌드로 이어서), 권한 교체 등록 장면 26~30 38/38. 남겨 둔 대기 안건에 `kova watch`를 돌려 등록 있음과 등록 없음 표시를 확인했다.
  - AQvb…(운영 바닥): 장면 0~24 166/166(장면 8, 18 포함)과 실제 24시간 뒤 탈출 6/6(12-07), 합 172단계. 권한 교체 등록 장면 26~30도 운영 대기 그대로 38/38(12-07).
  - 74kJ…에서 공격 장면 일부: H1, H3, M1, V2-05, B-H1은 12-05 실행에서 방어 유지였지만 B-M2의 1시간 대기 중 멈춰 보고서와 거래 링크가 없다(실행 기록만 있음). 12-07에 B-M2, D-M5-inner(안쪽 멀티시그 두 단계 취소)만 다시 돌려 44/44였다. B-M2의 1시간 대기는 건너뛰었고, D-V2-20-inner는 devnet SOL이 모자라 생략했다.
- [사실] 레이아웃 3 운영 하한 기록(AQvb…, 12-12): 장면 0~12 55/55, 추가 장면 13~21 69/69, 토큰과 프로토콜 장면 22~24 70/70, 약점 보완 F1~F16, F19 152/152.
  - 운영 하한이라 24시간을 기다려야 하는 단계는 돌리지 않았다. 정책 완화는 적용 가능 시각(eta)이 요청 뒤 탈출 대기(86400초) 이상으로 기록되는 것과 이른 적용이 6009로 거부되는 것까지 확인했다. F5, F6, F7, F14, F16은 이 빌드에서 돌리지 않았다.
  - 실제 24시간 뒤 탈출(장면 12)은 레이아웃 3에서 돌리지 않았다. 제출 일정 때문이다. 운영 하한 24시간 탈출은 옛 빌드 D 기록(12-07, 6/6)만 있다.
  - 처음 실행은 장면 0~12가 50/56, 추가 장면이 64/68, 토큰과 프로토콜 장면이 66/70이었다. 실패 14줄은 장면 10과 20의 낡은 기대값(8줄)과 RPC 확인 지연(6줄)이었다. 기대값을 고치고 다시 돌린 기록이 위 숫자다(`_v2` 파일).
- [사실] 레이아웃 3 개발 모드 기록(74kJ…, 12-12, 정책 지연 10초, 탈출 대기 120초): 장면 1~12 62/62, 13~21 58/58, 22~24 52/52, 25 8/8, 권한 교체 등록 장면 26~30 39/39, 공격 장면 일부 95/95, 약점 보완 F1~F16, F19 157/158. 실패 1줄은 RPC 확인 지연이고 장면 판정은 통과했다.
- [사실] 이 주소들에 레이아웃 3을 올리면서, 그 위의 빌드 D 설치(옛 설정 계정)는 새 프로그램이 읽지 못하게 됐다(계정 크기가 바뀜).
- 그 전 빌드의 devnet 기록(A, B, C)은 아래 "실행 기록"과 설명서 7.1에 있다. 빌드 C 때는 74kJ…에서 처음 180단계 중 177 통과였다(실패 3줄은 증명을 붙인 큰 지급이 새 주소 상한에 막힌 것, "증명이면 면제" 결정으로 고침. 12-13부터 이 면제는 새 주소 상한이 0보다 클 때만 적용된다).
- 스코어러는 메인넷 공개 데이터를 읽기만 한다. 거래를 보내지 않는다.
- 업그레이드 권한은 아직 남아 있다. 감사 뒤 제거해 코드를 고정하기로 했고, 아직 하지 않았다.

## 구성

| 경로 | 내용 |
|---|---|
| `crates/kova_rules` | 규칙 엔진. Squads 계정 해석, 명령 분류, 판정, 설정 안건 검사, 출금 증명, 스코어러. 외부 의존성 없음 |
| `programs/kova_guard` | 온체인 가드(Anchor). `initialize`, `review`, `execute`, 두 단계 취소(`request_cancel`, `cancel_proposal`), 정책 변경, 탈출(`request_exit`, `cancel_exit`는 고객 멤버 서명, `exit`는 누구나). 12-13부터 출금 주소 등록(`propose_change`, `apply_change`, `cancel_change`의 종류 3) |
| `cli` | 스코어러 CLI `kova`. `kova score`, `kova rules`, `kova web`, `kova watch`(가드에 걸려 기다리는 것을 읽기만 해서 보여 줌). 거래를 보내는 `kova install`, `kova propose`, `kova crank`(12-12), `kova dest`(출금 주소록, 12-13) |
| `crates/kova_wasm`, `web` | 진단 웹. 같은 규칙 엔진을 WASM으로 빌드해 브라우저에서 쓴다 |
| `harness` | 재현 하니스. `harness/src/bin/live.rs`가 로컬(LiteSVM)과 devnet에서 장면 1~25를, `attacks` 모드로 V1, V2 공격 장면과 대조 장면을, `addrbook`과 `devnet-addrbook` 모드로 출금 주소록 장면 D1, D2(12-13)를 실제 Squads 명령으로 돌린다. `mainnet_sample`은 메인넷 Squads 안건을 읽기만 해서 판정한다 |
| `fixtures` | 로컬 시험 준비물. `.gitignore`로 빠져 있어 저장소에는 `fixtures/rotation_target/`(권한 교체 장면 대상 빈 프로그램 소스)만 있다. 나머지 둘은 아래 "fixtures 받기"대로 직접 받는다 |
| `scripts` | 빌드 환경(`env.sh`, `env-msvc.sh`), 웹 빌드(`build-web.sh`), devnet 실행(`devnet.sh`) |
| `docs` | 설명서, 설계 문서, 실행 기록(`docs/research/`) |

모듈: M-AUTH(권한 변경), M-OWNER(소유자 변경), M-CONFIG(멀티시그 설정 약화), M-PROOF(대량 출금 독립 증명, Ed25519), M-CAP(시간창 상한, 처음 보는 주소 상한. 12-13부터 이 상한을 0으로 두면 출금 주소록), M-TOKEN(토큰 위임, 권한 이전, 발행), M-LOOKALIKE(주소 오염). 각 모듈은 끄기, 기록만, 차단 중 하나로 둔다.

## 빌드

작성 환경은 Windows(Git Bash)다. 툴체인: Rust stable, Solana CLI 4.3.2(Agave), `cargo-build-sbf` 4.4.0(platform-tools v1.57), `anchor-lang` 1.2.2. `scripts/env-msvc.sh`, `scripts/env.sh`의 PATH는 이 PC 기준이라 다른 환경에서는 바꿔야 한다.

```bash
source scripts/env-msvc.sh

cargo test -p kova_rules                 # 규칙 엔진 호스트 테스트 (12-13 기준 65개)
cargo test -p kova_cli                   # CLI 테스트, 모의 RPC 서버 사용 (12-13 기준 2 + 47 + 13개)
cargo test -p kova_wasm                  # 웹용 설치 판정 테스트 (12-13 기준 7개)
cargo test                               # 전체 (12-13 기준 136개, 가드 2개 포함)
scripts/devnet.sh build                  # 가드, 운영 빌드 -> target/deploy/kova_guard.so
bash scripts/build-web.sh                # 규칙 엔진 WASM -> web/kova.wasm
cargo build --release -p kova_cli        # CLI (웹 화면 파일과 WASM을 바이너리에 담는다)
cargo build --release -p kova_harness    # 하니스
```

### fixtures 받기 (로컬 장면과 R1~R3용)

`fixtures/`는 `.gitignore`에 있어 저장소에 바이너리와 계정 사본이 없다. 테스트 3종(`cargo test`)에는 필요 없고, 로컬 장면(`live local`, `live attacks`, `live rotation`)과 R1~R3(`kova_harness`)에 필요하다. 받는 것은 읽기만 하는 공개 RPC 조회다.

```bash
# 메인넷 Squads v4 프로그램 바이너리 (docs/research/05-litesvm-r1-r3.md)
solana program dump SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf fixtures/squads_v4.so --url mainnet-beta
sha256sum fixtures/squads_v4.so   # 기록의 값: dec8d3e0fae58c7c8f2416e5f67c25e673f047afd6dd2bba4a47e0b29a01d34c

# devnet Squads 전역 설정 계정(PDA ["multisig", "program_config"]) 데이터의 base64 사본
solana account BSTq9w3kZwNwpBXJEvTZz2G9ZTNyKBvoSeXMvwb4cNZr --url devnet --output json \n  | python -c "import sys, json; print(json.load(sys.stdin)['account']['data'][0])" > fixtures/squads_program_config_devnet.b64
```

- [사실] 12-07에 위 주소의 devnet 계정 데이터(192자 base64)가 이 PC의 `fixtures/squads_program_config_devnet.b64`와 같음을 확인했다. 주소는 `solana find-program-derived-address SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf string:multisig string:program_config`로 다시 셀 수 있다.
- [추정] 메인넷 바이너리를 지금 받으면 기록의 해시와 같을 것이다(`docs/research/05-litesvm-r1-r3.md`는 업그레이드 권한이 없는 불변 프로그램으로 적었다). 다르면 Squads가 바뀐 것이므로 실행 결과를 기록과 바로 비교할 수 없다.

스코어러와 웹:

```bash
./target/release/kova score <멀티시그 주소>   # 진단 (기본은 메인넷 공개 RPC, KOVA_RPC_URL로 바꿈)
./target/release/kova rules                    # 규칙 목록
./target/release/kova web --port 8765          # http://127.0.0.1:8765 (같은 PC에서만 열린다)
./target/release/kova watch <멀티시그 주소>     # 대기 중 정책, 탈출 요청, Hold와 실행 전 안건 (읽기 전용, 기다리는 것이 있으면 종료 코드 3)
./target/release/kova watch <멀티시그 주소> --follow --webhook https://...   # 12-12: 바뀐 때만 출력하고 웹훅으로 보냄 (최소 5초 간격)
```

[사실] 웹훅 실측(12-12, devnet 74kJ… 개발 모드): CLI로 설치, 안건, 크랭크를 돌리는 동안 `kova watch --follow`가 이 PC의 수신기(127.0.0.1)에 POST 3건을 보냈다. 시작 상태, 가드 검토 뒤 실행 대기 안건, 실행 막힘(사유 12, 검토 기록의 마지막 막힘)이다. 막힌 뒤 알림까지 약 5초 걸렸다. watch가 돌고 있는 동안만 알린다(`docs/research/17-watch-webhook-devnet-2026-12-12.md`).

CLI 설명은 [`docs/cli.md`](docs/cli.md).

하니스 없이 CLI만으로 설치하고 운영하는 명령(12-12, devnet 기본, 메인넷 거부): `kova install`(바깥 2-of-2 멀티시그와 가드 설치), `kova propose`(안건과 고객 표), `kova crank`(가드 검토와 실행, 누구나). 12-12부터 `kova propose --inner <임원회 멀티시그>`는 바깥 안건을 임원회 vault 안건 하나로 감싸 만들고, `kova install --token-cap 민트:상한:증명기준`으로 토큰별 상한을 건다. CLI는 레이아웃 3 표시가 없는 가드 프로그램에는 아무것도 보내지 않는다. devnet 운영 바닥 AQvb…에서 처음부터 끝까지 돌린 기록은 `docs/research/13-cli-e2e-devnet-2026-12-12.md`다.

출금 주소록 명령(12-13): `kova dest <멀티시그> --guard-program <ID> --keypair <키 파일> (--address <주소> | --apply | --cancel) [--yes]`. `--address`는 정책 권한자 키로 등록을 요청하고, `--apply`는 대기가 끝난 등록을 아무 키로 적용하고, `--cancel`은 정책 권한자 키로 대기 중인 등록을 취소한다. `--yes`가 없으면 보낼 내용만 보인다. [사실] devnet `2xCv…`에서 보내지 않는 경로만 확인했다. 실제 등록, 적용, 취소 거래는 하니스 장면(D1, D2)으로 확인했다. 자세한 사용법은 [`docs/cli_v3.md`](docs/cli_v3.md).

- 점수 규칙(12-04): 같은 규칙은 발견 항목이 여러 개여도 한 번만 감점한다. 1-of-1 멀티시그도 S-LOW-TH로 잡는다. 설치 가능 여부는 점수가 아니라 설치 판정(`install_check`)과 종료 코드(0 설치 가능 또는 설치됨, 2 고칠 것 있음 또는 판단 불가, 1 오류)로 본다.
- [사실] 실제 체인 실측(12-05, 공개 RPC, 읽기만): 메인넷 멀티시그 14개는 모두 정상 종료(종료 코드 2)했고 점수는 10~60점이었다. 1-of-1 네 개는 모두 S-LOW-TH가 나왔고, 셋은 50점, 지출 한도까지 있는 하나는 40점이었다. devnet 장면 멀티시그 5개에서 `kova score`의 0/2와 `kova watch`의 0/3이 문서대로 나왔다. 자세한 값은 설명서 7.2와 `docs/cli.md` "실측".

## 설치 순서

가드는 안건이 한 번도 없던(안건 번호 0) 바깥 멀티시그에만 설치된다. 설치 서명은 가드가 아닌 Vote 멤버(고객)가 한다(12-03).

1. 바깥 멀티시그를 새로 만든다. 고객 멀티시그 vault(Initiate, Vote)와 가드 PDA(Vote, Execute), 2-of-2, autonomous.
2. **CLI 진단을 돌린다(필수)**: `kova score <바깥 멀티시그 주소>`. S-SPEND(spending limit)가 하나라도 나오면 설치하지 않는다. spending limit은 정족수와 time_lock을 건너뛰고, 가드는 온체인에서 그것이 "하나도 없음"을 증명할 수 없다. [사실] 통제형으로 만들어 안건 없이 spending limit을 붙인 뒤 autonomous로 바꾼 멀티시그는 안건 번호가 0이라 가드가 설치된다(12-03 장면 B-L4). 이 경우는 이 진단으로만 확인한다.
3. 고객 멤버가 서명해 `initialize`를 부른다. 고객 멤버가 기존 멀티시그 vault면 그 멀티시그의 안건으로 부른다. 정책은 바닥(지연 60초, 탈출 대기 24시간) 이상이고, 정책 지연이 탈출 대기 이하여야 한다(아니면 6001). 12-12부터 바깥 멀티시그의 time_lock이 0이 아니면 설치를 거부한다(6020). time_lock이 있으면 탈출이 늘 실패하기 때문이다. 설치 뒤 time_lock을 올리는 설정 안건도 거부한다(사유 30).
4. 다시 `kova score`로 가드가 설치됐는지, 표시된 정책 권한자와 증명자가 내가 정한 키인지 확인한다. 운영 중에는 `kova watch`로 대기 중 정책, 탈출 요청, Hold 안건을 본다. 다르면 다른 사람이 먼저 설치한 것이니 그 멀티시그를 쓰지 않는다.

## 장면 실행

### 로컬 (LiteSVM)

메인넷 Squads v4 바이너리와 방금 빌드한 가드를 LiteSVM에 올려 장면 1~25를 돌린다. 시간이 필요한 장면은 시계를 앞으로 돌린다.

```bash
KOVA_RUN_DATE=$(date +%F) ./target/release/live local
```

보고서는 `docs/research/07-live-local-<날짜>.md`로 생긴다. 로컬 빌드에는 Ed25519 프리컴파일이 없어 M-PROOF의 유효 증명 단계는 건너뛴다. 이 단계는 devnet에서 확인한다. 지금 코드(빌드 D)는 12-05 devnet 두 프로그램(개발 모드 74kJ…, 운영 바닥 AQvb…)에서 장면 8, 18을 돌려 통과했다(설명서 7.1).

출금 주소록 장면 D1, D2(12-13):

```bash
KOVA_RUN_DATE=$(date +%F) ./target/release/live addrbook   # 보고서 docs/research/20-addrbook-local-<날짜>.md
```

[사실] 로컬 결과(12-13) 45/45(`20-addrbook-local-2026-12-13.md`). 로컬에는 Ed25519 프리컴파일이 없어 증명을 붙인 단계는 devnet에서만 판정한다.

공격 장면(V1 평가의 코드 검토, V2 독립 공격 케이스)과 대조 장면:

```bash
KOVA_RUN_DATE=$(date +%F) ./target/release/live attacks   # 보고서 docs/research/10-v1-v2-attacks-run-<날짜>.md
```

[사실] 지금 코드(레이아웃 3)의 로컬 결과(12-12): 기존 장면 1~25 173/173(`07-live-local-2026-12-12-layout3.md`), 공격 장면 415단계 중 413 통과(실패 2줄은 12-07과 같은 L1, B-L4, `10-v1-v2-attacks-run-2026-12-12-layout3.md`), 권한 교체 등록 장면 26~30 39/39(`07-live-local-rotation-2026-12-12-layout3.md`), 고치기 전과 뒤 장면 F1~F16, F19 311/311(`14-fixes-before-after-2026-12-12.md`, `live fixes`, 빌드 D 사본과 새 빌드를 같은 장면으로 돌려 18개 모두 고치기 전 뚫림, 고친 뒤 막힘).

[사실] 옛 빌드 기록. 빌드 D의 로컬 결과(12-07 회귀): 기존 장면 1~25 173/173(`07-live-local-2026-12-07.md`), 공격 장면 전체 413단계 중 411 통과(실패 2줄은 L1, B-L4, 모두 한계로 문서화, `10-v1-v2-attacks-run-2026-12-07.md`), 권한 교체 등록 장면 26~30 38/38(`07-live-local-rotation-2026-12-07.md`, `live rotation`). 12-04의 같은 결과는 커밋되지 않는 작업 폴더 `target/ui-review-20261204/registered-rotation-review/`에 있다.

아래 표는 12-03 결함 수정 3차 뒤 결과다(로컬, `10-v1-v2-attacks-run-2026-12-03-fix3.md`, 근거 `docs/research/11-defect-fixes-2026-12-03.md` 7장). 이 표는 V1, V2 공격 31건만 센다. 지금 코드의 실패 2줄 가운데 L1은 표의 "뚫림 1"과 같은 것이고, B-L4는 그 뒤 V1b 재검토에서 더한 장면(통제형에서 spending limit을 붙인 뒤 autonomous로 바꾼 멀티시그)이라 이 표에 없다. B-L4는 설치 순서 2의 `kova score`(S-SPEND)로 거른다:

| 구분 | 건수 | 번호 |
|---|---|---|
| 막힘 | 25 | 그중 기다리면 결국 되는 "늦춤" 3건은 아래 |
| 늦춤(막힘에 포함) | 3 | M5 고객 멤버 교체, V2-20 rent 수령자 변경(둘 다 탈출 대기 뒤 실행), M7(a) 새 주소 상한(한 시간 뒤 통과) |
| 뚫림 | 1 | L1 남의 ATA rent(한 건에 rent 한 개, 설명서 7.4에 한계로 적음) |
| 장면 없음 | 5 | V1 M6, V2-06, V2-08, V2-12, V2-17 |
| 계 | 31 | |

- 정상 업무 대조 장면 R1~R4와 기존 로컬 장면 173단계는 모두 통과했다.
- 12-03 변경 재검토(V1b)의 결함은 같은 날 장면으로 재현하고 고쳤다(`11-defect-fixes-2026-12-03.md` 8장과 9장, 두 단계 취소 뒤 실행 기록 `10-v1-v2-attacks-run-2026-12-03-cancel2.md`, 332단계 중 330 통과, 실패 2줄은 L1과 B-L4). 고침: B-H1(M-CONFIG Observe가 실행자 추가를 승인), B-M1(모드 완화로 멤버 교체 대기가 사라짐), B-L2(CloseAccount 기준), B-M2(안쪽 멀티시그 고객이 취소를 못 함, 두 단계 취소로 고침, 9장). 한계로 문서화: B-L4(통제형에서 바꾼 멀티시그의 spending limit), B-L1(ALT 안건의 증명, 장면 없음, 증명자 운영 규칙으로 둠). 메인넷 표본 재판정에 서명자 검사를 더해도 허용 50건은 그대로였다(B-L3).
- 늦춤 판정은 정책 지연(장면 값 60초) 시점의 "방어 유지"로 셌고, 그 뒤 탈출 대기를 지나 실행되는 것까지 기록에 남겼다.

### devnet

devnet SOL이 든 지불자 키 `.keys/devnet-payer.json`이 필요하다(저장소에 넣지 않는다, gitignore 대상). RPC는 `KOVA_DEVNET_RPC`로 바꿀 수 있다.

아래 명령은 그 시점에 올라 있는 가드를 대상으로 한다. 지금 74kJ…에는 출금 주소록을 넣은 레이아웃 3의 개발 모드 빌드가, AQvb…에는 같은 코드의 운영 하한 빌드가 있다(12-13 업그레이드, 그 전은 12-12 레이아웃 3). 기존 장면은 새 주소 상한 0.15 SOL 정책이라 주소록 규칙(상한 0일 때만 다름)에 걸리지 않고, 12-13 회귀에서 실패 0줄이었다. 출금 주소록 장면은 `live devnet-addrbook`으로 돌린다(74kJ…는 `KOVA_DEV=1`로 120초 대기까지, AQvb…는 `KOVA_PROD_ID=1`로 D1만 돌리고 등록은 24시간 대기 상태로 둔다). 약점 보완 장면은 `live devnet-fixes`로 돌린다. devnet 실행은 장면마다 만든 고객 키를 `.keys/devnet-customers-*.json`에 남기고, 끝날 때 남은 금고 SOL과 검토 기록 rent를 정상 경로로 지불자에게 돌려받는다(12-12). AQvb…를 대상으로 하려면 `KOVA_PROD_ID=1`을 붙인다. devnet에서는 장면 9의 3,600초 대기와 그 뒤 총 상한 단계를 건너뛰고 보고서에 "devnet 생략, 로컬에서만 확인"으로 적는다(새 주소 시간창, 12-03 수정). 공격 장면 전체(`live attacks`)는 로컬에서 돌린다. devnet에서는 일부만 `live devnet-attacks`로 돌린다(12-05).

```bash
scripts/devnet.sh deploy          # 운영 빌드 배포 (개발 빌드면 거부)
scripts/devnet.sh run             # 장면 1~11 (탈출 요청까지)
scripts/devnet.sh exit            # 24시간 뒤 탈출 마무리 (장면 12)
scripts/devnet.sh extra           # 장면 13~21
scripts/devnet.sh modules         # 장면 22~24
KOVA_ROTATION_PROGRAM=<업그레이드 권한이 지불자인 프로그램> ./target/release/live devnet-rotation   # 장면 26~30 (권한 교체 등록, 12-05)
KOVA_DEV=1 KOVA_ATTACKS_ONLY=B-M2 ./target/release/live devnet-attacks   # 공격 장면 일부 (생략하면 H1, H3, M1, V2-05, B-H1, B-M2, D-M5-inner, D-V2-20-inner)
KOVA_DEV=1 ./target/release/live devnet-addrbook       # 출금 주소록 장면 D1, D2 (12-13, 74kJ…)
KOVA_PROD_ID=1 ./target/release/live devnet-addrbook   # 같은 장면, AQvb… 운영 하한 (D2는 24시간 대기라 건너뜀)
```

devnet 보고서에는 단계마다 explorer 거래 링크가 있다.

## 개발 모드와 운영 모드

| | 운영 모드 | 개발 모드(대기 단축) |
|---|---|---|
| 정책 지연(Delay 보류)의 바닥 | 60초 | 10초 |
| 정책 완화 대기(12-12부터 정책 지연과 탈출 대기 가운데 긴 쪽 이상. 12-13부터 출금 주소 등록도 같은 대기) | 24시간 | 120초 |
| 탈출 대기의 바닥 | 24시간 | 120초 |
| 가드 빌드 | `scripts/devnet.sh build` | `scripts/devnet.sh build-dev` (`--features dev`) |
| 배포 | `scripts/devnet.sh deploy` | `scripts/devnet.sh deploy-dev` |
| 하니스 | 그대로 | `KOVA_DEV=1`을 붙여 실행 |
| 보고서 | `07-live-*.md` | `07-live-dev-*.md`, 제목에 "개발 모드(대기 단축)" |

- 개발 모드는 시험에서 긴 대기에 막히지 않으려고 둔 것이다. 판정 코드 경로는 같고 바닥 상수만 다르다.
- 개발 빌드에는 `KOVA-DEV-BUILD` 표식이 들어간다. 하니스는 배포된(또는 로컬) 가드 바이너리를 읽어 실행 모드와 다르면 실행을 거부하고, `devnet.sh`는 잘못된 쪽 배포를 거부한다.
- 개발 모드에서 `scripts/devnet.sh run`은 탈출까지 한 번에 끝낸다. `scripts/devnet.sh exit-demo`는 장면 25(대기 중 제3자 방해 시도와 탈출)를 돌린다.
- CLI와 웹은 늘 운영 값을 쓴다.

```bash
scripts/devnet.sh build-dev && scripts/devnet.sh deploy-dev
KOVA_DEV=1 scripts/devnet.sh run
KOVA_DEV=1 scripts/devnet.sh extra
KOVA_DEV=1 scripts/devnet.sh modules
KOVA_DEV=1 scripts/devnet.sh exit-demo
```

## 실행 기록

모두 `docs/research/`에 있다.

| 기록 | 내용 |
|---|---|
| `05-litesvm-r1-r3.md` | 구조 B 실측 (LiteSVM, 11-30) |
| `06-exit-path.md`, `06-exit-run-2026-12-01.txt` | 탈출 경로 설계와 로컬 실측 |
| `07-live-local-2026-12-01.md`, `07-live-dev-local-2026-12-01.md` | 로컬, 빌드 A(12-01). 장면 1~25, 운영 바닥 169/169, 개발 모드 169/169 |
| `07-live-devnet-2026-12-01.md`, `07-live-devnet-extra-2026-12-01.md` | devnet 74kJ…, 빌드 A, 운영 바닥. 1~11 60/60, 13~21 59/59 |
| `07-live-devnet-exit-2026-12-02.md` | devnet 74kJ…, 빌드 A, 운영 바닥. 실제 24시간 대기 뒤 탈출 6/6 |
| `07-live-dev-devnet-*-2026-12-02.md` | devnet 74kJ…, 빌드 B(12-02 수정), 개발 모드. 1~25번 184단계 통과 |
| `07-live-dev-devnet-*-2026-12-03.md` | devnet 74kJ…, 빌드 C, 개발 모드. 1~12 60/62, 13~21 57/58, 22~24 52/52, 25 8/8. 실패 3줄은 장면 8, 18의 증명 붙인 큰 지급(사유 12). 장면 9의 1시간 대기 뒤 단계는 devnet 생략 |
| `07-live-dev-devnet-*-2026-12-03-proofexempt.md` | 같은 프로그램, 증명 면제(12-03 사용자 결정)를 넣어 다시 배포한 빌드 C. 1~12 62/62, 13~21 58/58 |
| `07-live-devnet-prod-*-2026-12-03.md`, `07-live-devnet-prod-exit-2026-12-04.md` | devnet AQvb…, 빌드 B(12-03 결함 수정 전), 운영 바닥(검증 V4). 0~11 60/60, 13~21 58/58, 22~24 52/52, 실제 24시간 뒤 탈출(장면 12, 12-04) 6/6. 합 176단계 |
| `07-live-dev-devnet-*-2026-12-05.md` | 옛 빌드 기록. devnet 74kJ…, 빌드 D, 개발 모드. 1~12 62/62, 13~21 58/58, 22~24 52/52, 25 8/8(180단계, 한 빌드), 권한 교체 등록 26~30 38/38 |
| `07-live-devnet-prod-*-2026-12-05.md`, `07-live-devnet-prod-exit-2026-12-07.md` | 옛 빌드 기록. devnet AQvb…, 빌드 D, 운영 바닥. 0~11 56/56, 13~21 58/58, 22~24 52/52, 실제 24시간 뒤 탈출 6/6(12-07). 합 172단계. 권한 교체 등록 26~30 38/38(`07-live-devnet-prod-rotation-2026-12-07.md`) |
| `10-v1-v2-attacks-dev-devnet-2026-12-07.md`, `10-v1-v2-attacks-dev-devnet-2026-12-05-partial.txt` | 옛 빌드 기록. devnet 74kJ…, 빌드 D, 개발 모드, 공격 장면 일부. 12-07 B-M2, D-M5-inner 44/44(1시간 대기 생략). 12-05 실행 기록은 H1, H3, M1, V2-05, B-H1 방어 유지 뒤 B-M2 대기에서 멈춘 것 |
| `07-live-local-2026-12-07.md`, `10-v1-v2-attacks-run-2026-12-07.md`, `07-live-local-rotation-2026-12-07.md` | 옛 빌드 기록. 로컬, 빌드 D, 12-07 회귀. 173/173, 411/413(실패 L1, B-L4), 38/38 |
| `07-live-local-2026-12-12-layout3.md`, `10-v1-v2-attacks-run-2026-12-12-layout3.md`, `07-live-local-rotation-2026-12-12-layout3.md` | 로컬, 레이아웃 3(12-12, 지금 코드). 173/173, 413/415(실패 L1, B-L4), 39/39 |
| `14-fixes-before-after-2026-12-12.md` | 로컬, 약점 F1~F16, F19마다 빌드 D(고치기 전)와 레이아웃 3(고친 뒤)을 같은 장면으로. 311/311 |
| `15-complete-fixes-layout3-2026-12-12_v2.md` | 12-12 완전 보완 정리: 고친 것, 설계 판단 목록, 구조 변경, 메인넷 재판정, devnet 결과, 회수하지 못한 시험 SOL (1판은 `15-complete-fixes-layout3-2026-12-12.md`) |
| `07-live-devnet-prod-2026-12-12-layout3_v2.md`, `07-live-devnet-prod-extra-2026-12-12-layout3_v2.md`, `07-live-devnet-prod-modules-2026-12-12-layout3_v2.md` | devnet AQvb…, 레이아웃 3, 운영 하한. 0~12 55/55, 13~21 69/69, 22~24 70/70 (`_v2` 없는 이름은 처음 실행: 50/56, 64/68, 66/70) |
| `14-fixes-devnet-prod-AQvb-2026-12-12-layout3.md` | devnet AQvb…, 레이아웃 3, 운영 하한. 약점 보완 152/152(24시간 대기 항목 F5, F6, F7, F14, F16 제외) |
| `07-live-dev-devnet-2026-12-12-layout3.md`, `-extra-`, `-modules-`, `-exit-demo-`, `-rotation-` | devnet 74kJ…, 레이아웃 3, 개발 모드. 1~12 62/62, 13~21 58/58, 22~24 52/52, 25 8/8, 26~30 39/39 |
| `14-fixes-devnet-dev-74kJ-2026-12-12-layout3.md`, `10-v1-v2-attacks-dev-devnet-2026-12-12-layout3.md` | devnet 74kJ…, 레이아웃 3, 개발 모드. 약점 보완 157/158(실패 1줄은 RPC 확인 지연), 공격 장면 일부 95/95 |
| `16-devnet-layout3-links-2026-12-12_v3.md` | 레이아웃 3 devnet 항목별 거래 링크(두 프로그램), 운영 하한 eta 확인 |
| `17-watch-webhook-devnet-2026-12-12.md` | `kova watch --follow` 웹훅 devnet 실측 |
| `20-address-book-2026-12-13.md` | 12-13 출금 주소록 정리: 설계 대비 한 일, 바꾼 파일, 장면 결과와 거래 링크, 회귀, 한계와 토큰 판단, 배포와 되돌리기, 남은 금고 SOL |
| `20-addrbook-local-2026-12-13.md` | 로컬, 출금 주소록 장면 D1, D2. 45/45(증명 붙인 단계는 devnet에서만) |
| `20-addrbook-devnet-dev-74kJ-2026-12-13-run2.md`, `20-addrbook-devnet-dev-74kJ-2026-12-13.md` | devnet 74kJ…, 개발 모드, 출금 주소록 장면. 2차 59/59. 1차 50/53(실패 3줄은 하니스의 devnet 오류 번호 읽기 문제, 거래는 기대한 6009, 6027, 6028로 실패) |
| `20-addrbook-devnet-prod-AQvb-2026-12-13.md` | devnet AQvb…, 운영 하한, 장면 D1. 25/26(실패 1줄은 같은 판정기 문제, 거래는 6009로 실패). 증명자 서명 붙은 등록 안 된 주소 지급이 사유 12로 거부됨 |
| `07-live-devnet-prod-2026-12-13-addrbook.md`, `-extra-`, `-modules-` | devnet AQvb…, 주소록 업그레이드 뒤 레이아웃 3 회귀. 0~12 55/55, 13~21 69/69, 22~24 70/70(합 194/194) |
| `07-live-dev-devnet-2026-12-13-addrbook.md`, `-extra-`, `-modules-`, `-exit-demo-` | devnet 74kJ…, 개발 모드, 같은 회귀. 1~12 75/75, 13~21 70/70, 22~24 70/70, 25 11/11(합 226/226). 권한 교체 등록 26~30은 돌리지 않음 |
| `07-live-dev-devnet-reclaim-2026-12-12-layout3.md`, `07-live-devnet-prod-reclaim-prod-devnet-2026-12-12-layout3-run1.md` | 시험 SOL 회수 기록(정상 경로만) |
| `11-v3b-rejudge-layout3-2026-12-12.json` | V3b 표본을 레이아웃 3 규칙으로 다시 판정(메인넷 읽기만). 지금 읽히는 84건에서 거부 45 → 44 |
| `12-devnet-build-d-2026-12-05.md` | 옛 빌드 기록. 빌드 D devnet 기록 정리: 배포와 해시, 장면, `kova watch` 실측 |
| `07-live-local-2026-12-03-fix-before.md`, `-fix-after.md`, `-fix2-a.md`, `-fix2-b.md`, `-fix3.md` | 로컬, 12-03 결함 수정 전(빌드 B)과 1차, 2차, 3차 뒤(빌드 C). 수정 전 169/169, 3차 뒤 173/173 |
| `08-incidents-to-modules.md` | 사건과 모듈 대응, 남은 약점 |
| `09-false-positive-2026-12-02.md` | 통과해야 하는 정상 거래만 센 오탐 표 |
| `10-v1-v2-attacks-2026-12-03.md` | V1, V2 공격 31건 재현과 판정 기준(수정 전) |
| `10-v1-v2-attacks-run-2026-12-03*.md` | 공격 장면 실행 기록. 처음, `-fix-before`, `-fix-after`, `-fix2-a`, `-fix2-b`, `-fix3`(251단계 중 250 통과, 실패 1줄은 L1), 그 뒤 `-v1b-after`, `-cancel2`, `-delay`, `-exitauth`, `-proofexempt`(413단계 중 411 통과, 실패 2줄은 L1, B-L4) |
| `10-v3a-*`, `10-v3b-*` | V3 메인넷 판정(스코어러 비교, 안건 표본 128건) |
| `11-defect-fixes-2026-12-03.md` | 12-03 결함 수정 세 차례, 전후 비교, 구조 변경, 늦춤과 한계 |
| `11-v3b-rejudge-2026-12-03.json` | V3b 표본을 ALT를 풀어 다시 판정한 결과(메인넷 읽기만). 128건 중 61건(47.7%)이 등록 안 된 프로그램 때문에 검증 불가로 멈춘다. 막을 사고가 아니라 운영 비용으로 센다(설명서 7.5) |

## 키와 비밀 값

- 키 파일은 저장소에 넣지 않는다: `.keys/devnet-payer.json`(devnet 전용 버리는 키), `.keys/devnet-state.json`, `.keys/devnet-state-prod.json`(devnet 장면 사이 상태), `.keys/devnet-customers-*.json`(devnet 시험 고객 키, 12-12), `target/deploy/kova_guard-keypair.json`(프로그램 키).
- 전용 RPC 주소(`KOVA_RPC_URL`, `KOVA_DEVNET_RPC`)는 환경 변수로만 넘긴다. CLI와 웹 출력에는 호스트 이름만 나온다.

## AI 도구 사용

- 설계와 결정은 참가자가 했다. 코드 작성, 빌드와 실행, 문서 정리에는 Anthropic의 Claude Code를 사용했다.
- 진단 웹 화면(`web/`)의 화면 작업에는 OpenAI의 Codex도 사용했다. 웹이 쓰는 판정 규칙은 가드, CLI와 같은 `kova_rules`다.
- 제품 안에서는 AI가 판정하지 않는다. 가드와 스코어러의 판정은 규칙 엔진(`kova_rules`)만 한다. CLI의 `--trace`(AI 코드 추적)는 자리만 있고 연결하지 않았다.

## 범위 밖

업비트 사건, Token-2022 transfer hook. 막지 못하는 것과 맡길 때의 위험은 `docs/explainer.md` 7.4와 8장에 있다.
