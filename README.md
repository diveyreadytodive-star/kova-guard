# KOVA Guard

**잘못된 승인을 실행 전에 거부하는 솔라나 온체인 보안 인프라.**

키는 그대로인데 서명하는 사람이 속아서 "정상 서명"으로 자산이 빠져나가는 사고(Kiln형, Drift형, 바이낸스형)를 겨냥합니다. KOVA Guard는 Squads v4 멀티시그 앞에 실행 단계의 검문소를 둡니다. 멤버들이 승인한 안건이라도, 가드가 실제 명령을 해독해 금고의 정책과 다시 대조하고 걸리면 실행하지 않습니다.

부산 블록체인 해커톤 2026 (Secure the Chain) 결선 출품작입니다. **devnet 전용**이며 메인넷에는 배포하지 않았습니다.

## 바로 보기

| 무엇 | 링크 |
|---|---|
| 웹: 진단 (멀티시그 주소 하나로, 지갑 연결 없이) | https://kova-guard.vercel.app |
| 웹: 가드 설치 (devnet, 지갑 서명) | https://kova-guard.vercel.app/install/ |
| 예선 피칭 영상 | https://youtu.be/TjQbY__YH_g |
| 예선 기술 데모 영상 | https://youtu.be/50WKU0gTyVA |
| 설명서 | [`docs/explainer_v4.md`](docs/explainer_v4.md) |
| 자기선언 (위협 모델, 보호 대상, 실패 조건, 검증 방법) | [`docs/self-declaration_v2.md`](docs/self-declaration_v2.md) |

## 어떻게 동작하나

```
고객 Squads 멀티시그 ──(안건 제출, 1표)──┐
                                          ├─> 바깥 금고 (Squads 2-of-2)
KOVA 가드 PDA ──────(검토 1표, 실행 권한)──┘        실행 권한은 가드만 가짐
```

1. **설치**: 고객 멀티시그와 가드 PDA를 바깥 2-of-2 멀티시그로 묶습니다. 실행 권한은 가드만 갖고, 가드 혼자서는 안건을 통과시킬 수 없습니다. KOVA는 고객의 서명 키를 보관하지 않습니다.
2. **두 번 검사**: 가드는 투표하기 전(`review`)과 실행 직전(`execute`)에 같은 판정 함수로 안건을 검사합니다. 승인된 안건도 실행 시점의 정책, 필요한 증명, 출금 상한을 다시 확인합니다.
3. **늦추고 알림**: 정책 완화, 멤버 교체, 새 출금 주소 등록, 가드 탈출은 최소 24시간 대기합니다. 대기 중에 고객이 취소할 수 있습니다.

규칙 코드(`kova_rules`)는 하나이고, 온체인 가드, CLI, 웹(WASM)이 같은 코드를 씁니다. 판정에 AI를 쓰지 않습니다.

## 보안 모듈 7개

| 모듈 | 막는 것 | 겨냥한 수법 |
|---|---|---|
| M-AUTH | 권한 변경 (스테이크 출금 권한, 업그레이드 권한 이전) | Kiln, Drift |
| M-OWNER | 금고 소유자 변경 | 소유자 변경 피싱 |
| M-CONFIG | 멀티시그 설정 약화 | Drift |
| M-PROOF | 큰 SOL 출금에 독립 증명(Ed25519) 요구 | 바이낸스형 (솔라나로 옮긴 재현) |
| M-CAP | 시간당 출금 상한, 새 주소 상한, 출금 주소록 | 바이낸스형 |
| M-TOKEN | 토큰 위임, 권한 이전, 발행 | 토큰 권한 탈취 |
| M-LOOKALIKE | 닮은 주소 일부 탐지 | 주소 오염 |

모듈마다 끄기, 기록만, 차단 중 하나를 고릅니다. 사건마다 각각 실거래로 재현했다는 뜻은 아니며, 대응과 한계는 [`docs/research/08-incidents-to-modules.md`](docs/research/08-incidents-to-modules.md)에 있습니다.

## devnet 배포와 검증 (2026-12-14 기준)

| 가드 프로그램 | 모드 | 확인한 것 |
|---|---|---|
| `AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ` | 운영 설정 (정책 대기 바닥 60초, 탈출 대기 24시간) | 장면 0~24, **194/194** (55 + 69 + 70, 준비와 정리 단계 포함) |
| `74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX` | 개발 모드 (대기 단축, `--features dev`) | 장면 1~25, 226/226. 결선 데모 영상의 실행 기록 |

- 두 프로그램 모두 레이아웃 3과 출금 주소록(12-13)을 올린 빌드입니다. 기록: [`20-address-book-2026-12-13.md`](docs/research/20-address-book-2026-12-13.md)
- 결선 데모 영상(30초)의 거래: [`07-live-dev-devnet-2026-12-13-video.md`](docs/research/07-live-dev-devnet-2026-12-13-video.md). 정상 지급은 통과하고, Kiln형과 Drift형은 검토에서, 바이낸스형은 지급 증명이 없어 실행 직전에 거부됐습니다(사유 9, 금고 잔액 그대로).
- 설치 웹 5단계(준비, 모듈 고르기, 확인, 서명, 완료)를 devnet 실거래로 끝까지 진행했습니다. 12-13 기록 [`devnet-20261213-220329-5단계-모듈모드.md`](web-install/records/devnet-20261213-220329-5단계-모듈모드.md), 12-14 결선 덱 영상 녹화 [`rec5-20261214-100521`](web-install/records/rec5-20261214-100521/README.md). 녹화에서는 가드 없는 Squads 금고가 진단 60점, 설치한 새 금고가 100점이었습니다.
- 로컬(LiteSVM) 공격 장면은 415단계 중 413 통과입니다. 실패 2줄(L1, B-L4)은 알려진 한계로 자기선언에 적었습니다.
- 실제로 24시간을 기다린 탈출은 이전 빌드 D에서 확인했습니다(12-05 요청, 12-07 탈출).
- 메인넷 Squads 안건 128건을 읽기만 해서 다시 판정하면 61건(47.7%)이 등록되지 않은 프로그램 호출이라 판단 불가로 멈춥니다. 막을 사고가 아니라 운영 비용과 경계로 봅니다.

## 직접 써 보기

### 웹

- 진단: https://kova-guard.vercel.app 에 Squads 멀티시그 주소를 넣습니다. 서명은 필요 없습니다.
- 설치: https://kova-guard.vercel.app/install/ 에서 devnet 지갑을 연결하고 5단계(준비, 모듈 고르기, 확인, 서명, 완료)로 설치합니다. 모듈 7개는 각각 끄기, 기록만, 차단 중에서 고릅니다. 완료 화면의 "새 금고 진단"을 누르면 진단 화면에서 새 금고를 바로 진단합니다. 새 바깥 금고를 만들고, 기존 멀티시그는 그 금고의 고객 1표가 됩니다. 기존 금고의 잔액이 자동으로 보호되지는 않으며, 보호할 자산과 권한은 고객이 옮깁니다.

### CLI

```bash
cargo build --release -p kova_cli

./target/release/kova score <멀티시그 주소>        # 설치 전 진단 (종료 코드 0 설치 가능 또는 설치됨, 2 설치 불가 또는 판단 불가, 1 오류)
./target/release/kova watch <멀티시그 주소> --follow --webhook https://...   # 대기 중 정책, 안건, 탈출 요청 감시
./target/release/kova web --port 8765              # 진단 웹을 내 PC에서 열기
./target/release/kova install | propose | crank    # devnet에서 설치, 안건, 가드 실행 (메인넷 거부)
```

CLI 설명: [`docs/cli_v3.md`](docs/cli_v3.md)

### 설치 웹을 내 PC에서 띄우기

```bash
cd web-install && npm install && node build.mjs && node serve.mjs   # http://localhost:5174
```

## 구성

| 경로 | 내용 |
|---|---|
| `crates/kova_rules` | 규칙 엔진. Squads 계정 해석, 명령 분류, 판정, 출금 증명, 진단 점수. 외부 의존성 없음 |
| `programs/kova_guard` | 온체인 가드(Anchor). 설치, 검토, 실행, 두 단계 취소, 정책 변경과 대기, 출금 주소 등록, 탈출 |
| `cli` | `kova` CLI. `score`, `watch`, `web`, `install`, `propose`, `crank` |
| `crates/kova_wasm`, `web` | 진단 웹. 같은 규칙 엔진을 WASM으로 빌드해 브라우저에서 씁니다 |
| `web-install` | 지갑 서명 설치 웹 (devnet) |
| `harness` | 재현 하니스. 실제 Squads 명령으로 로컬(LiteSVM)과 devnet에서 장면과 공격을 돌립니다 |
| `docs` | 설명서, 백서, 자기선언, 실행 기록(`docs/research/`) |

## 빌드와 테스트

툴체인: Rust stable, Solana CLI (Agave) 4.3, `cargo-build-sbf`, `anchor-lang` 1.2.2.

```bash
cargo test --release                       # 규칙 엔진, CLI, WASM, 가드 테스트
bash scripts/build-web.sh                  # 규칙 엔진 WASM -> web/kova.wasm
scripts/devnet.sh build                    # 가드 운영 빌드 -> target/deploy/kova_guard.so
scripts/devnet.sh build-dev                # 가드 개발 모드 빌드 (대기 단축)
```

개발 모드는 정책 대기 바닥을 10초, 탈출 대기 바닥을 120초로 줄여 시험에서 긴 대기에 막히지 않게 한 빌드입니다. 판정 코드 경로는 같고 바닥 상수만 다릅니다. 개발 빌드에는 `KOVA-DEV-BUILD` 표식이 들어가며 CLI와 웹은 늘 운영 값을 씁니다. 로컬 장면에 필요한 fixtures 받기와 장면 실행 명령은 [`docs/개발-기록-README.md`](docs/개발-기록-README.md)에 있습니다.

## 한계

- 가드를 우회하지 못하게 하려면 자산과 권한이 가드만 실행할 수 있는 바깥 금고에 있어야 합니다.
- 증명을 통과한 허위 청구는 상한 안에서 지급될 수 있습니다. 상한이 피해 크기를 묶습니다.
- 출금 화이트리스트(주소록)는 선택 설정이고 SOL 출금에만 적용됩니다. 토큰 출금 보호는 부분적입니다.
- 지출 한도(spending limit)는 투표 없이 쓸 수 있어 가드가 막지 못합니다. 설치 전 `kova score`로 0건인지 확인해야 합니다.
- 늦추고 알리는 항목은 대기 중에 고객이 취소해야 막힙니다.
- 업그레이드 권한은 아직 남아 있습니다. 감사 뒤 제거할 계획입니다.

전체 실패 조건은 [자기선언](docs/self-declaration_v2.md)에 있습니다.

## 키와 비밀 값

키 파일(`.keys/`, `target/deploy/kova_guard-keypair.json`)은 저장소에 넣지 않습니다. 전용 RPC 주소는 환경 변수(`KOVA_RPC_URL`, `KOVA_DEVNET_RPC`)로만 넘깁니다.

## AI 도구 사용

설계와 결정은 참가자가 했습니다. 코드 작성, 빌드와 실행, 문서 정리에는 Anthropic의 Claude Code를, 웹 화면 작업에는 OpenAI의 Codex도 사용했습니다. 제품 안의 판정은 규칙 엔진만 합니다.

## 개발 기록

날짜별 변경, 빌드 A~D와 레이아웃 3의 devnet 기록, 장면별 결과는 [`docs/개발-기록-README.md`](docs/개발-기록-README.md)와 [`docs/research/`](docs/research/)에 있습니다.
