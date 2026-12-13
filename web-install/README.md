# KOVA 장착 화면 (지갑 서명, devnet)

본선 시연 "장착의 순간"용 웹 화면입니다. 브라우저 지갑(Phantom 등)의 팝업 서명만으로 devnet Squads 멀티시그에 KOVA 가드를 장착합니다.

전하는 메시지는 하나입니다. **KOVA는 Squads 멀티시그가 승인해야만 장착된다.** 주소를 넣어서 끝나는 화면이 아니라, 고객 Squads 멀티시그가 "KOVA 장착" 안건을 정족수로 승인하고 실행해야 가드 설정 계정이 생깁니다.

CLI 장면(`kova install`, `propose`, `crank`)은 개발 세션이 따로 만듭니다. 이 폴더는 지갑 서명 화면만 다룹니다.

## 화면 구성 (2026-12-13 정리)

화면은 두 묶음입니다. 위쪽 "준비" 묶음(1 지갑 연결, 2 Squads 멀티시그 준비)은 짧게 보이고, 아래 "KOVA 장착" 묶음(3~7단계)이 실행 권한이 가드로 넘어가는 과정을 자세히 보여 줍니다.

- 쓰는 말은 Squads 용어입니다: Squads 멀티시그, 멤버 A, 멤버 B, Squads vault, 바깥 멀티시그. 직책 이름은 쓰지 않습니다.
- 시작 방법(새로 만들기, 이미 있는 Squads 멀티시그, 지갑 하나로)은 첫 화면의 세 버튼에서만 고릅니다. 2단계 안의 같은 선택 줄은 없앴습니다.
- 첫 화면 그림은 Squads 멀티시그, 바깥 멀티시그(금고), KOVA 가드 세 칸입니다. 바깥 멀티시그의 실행(Execute) 권한은 가드 PDA 만 가집니다.
- 버튼 id 와 단계 id(`s1`~`s7`, `s4s`)는 그대로라서 시험 스크립트와 녹화 스크립트는 같은 방식으로 돕니다.
- 디자인은 발표 덱(덱-C 카드형)을 따릅니다. 글꼴 Pretendard(주소와 명령만 Consolas), 검정 바탕과 흰 글자, 강조색은 주황 `#ff6a3d` 하나, 작은 회색 글씨 없음. 머리줄에 슬로건 "온체인 정책 가드". 머리줄과 버튼 모양은 진단 웹(`web/`)과 같게 맞춥니다. 1440px 과 375px 에서 `verify/ui-shot.mjs --w 375` 로 확인했습니다.
- 맥으로 옮길 때: Pretendard 가 없으면 Apple SD Gothic Neo 로 대신 나옵니다. 덱과 똑같이 보이려면 Pretendard 를 설치합니다.

## 실행

준비물은 Node 18 이상과 Phantom 확장입니다. 화면 스크립트는 `dist/app.js` 한 파일에 묶여 있어 `npm install` 없이 열 수 있고, 무대에서 인터넷이 끊겨도 화면 자체는 뜹니다. 체인 작업에는 devnet RPC 연결이 필요합니다.

```powershell
cd C:\Users\GeonPark\Desktop\kova\web-install
node serve.mjs
```

브라우저에서 `http://localhost:5174` 를 엽니다. 포트를 바꾸려면 `node serve.mjs 5200` 처럼 씁니다. 서버는 이 컴퓨터(127.0.0.1)에서만 열립니다.

`index.html` 을 파일로 바로 열면(file://) 지갑 확장이 페이지에 들어오지 않습니다. 반드시 위 서버로 엽니다.

화면 코드를 고친 뒤에만 다시 묶습니다.

```powershell
npm install
node build.mjs
```

## 무대 전 준비 (한 번)

1. Phantom 설정에서 테스트넷 모드를 켜고 네트워크를 Solana Devnet 으로 고릅니다. 화면은 자체 RPC 로 보내지만, Phantom 의 거래 미리보기가 devnet 기준으로 나오게 하려는 것입니다.
2. Phantom 에 계정 두 개를 둡니다. 첫째가 멤버 A, 둘째가 멤버 B 입니다.
3. 두 계정에 devnet SOL 을 넣습니다. https://faucet.solana.com 에서 받습니다. 멤버 A 는 0.1 SOL 이상(멀티시그 두 개, 안건 계정, 가드 설정 계정과 장부 계정 rent 약 0.033 SOL 을 냅니다), 멤버 B 는 수수료용 0.01 SOL 이상이면 됩니다.
4. 두 계정 모두 이 페이지에 한 번씩 연결해 둡니다. 연결해 둔 계정으로 바꾸면 화면이 팝업 없이 바로 따라오고, 처음 보는 계정이면 연결 승인 팝업이 한 번 더 뜹니다.
5. 리허설을 했다면 화면 오른쪽 "연결 설정"의 "처음부터 다시"로 화면 기록을 지웁니다. 체인에 만든 멀티시그는 남지만, 장면마다 새 멀티시그를 만들므로 문제없습니다.

공용 devnet RPC 가 느리거나 막히면 "연결 설정"에 다른 devnet RPC 주소를 넣고 적용합니다. 화면은 RPC 의 genesis 해시가 devnet 일 때만 받아들이고, 메인넷이나 다른 네트워크면 서명 버튼을 모두 잠급니다.

## 무대 순서

단계마다 화면에 "누가 무엇에 서명하는지"가 한 줄로 나옵니다. 오른쪽 "지금 연결된 계정"이 멤버 A 인지 B 인지, 다음 서명에 맞는 계정인지도 보여 줍니다.

| 단계 | 누르는 버튼 | 서명하는 계정 | 서명하는 내용 |
|---|---|---|---|
| 1 지갑 연결 | 지갑 연결 | 없음 | 연결만. 처음 연결한 계정이 멤버 A |
| 2 Squads 멀티시그 준비 | 멤버 B 주소 넣기, Squads 멀티시그 만들기 | 멤버 A | Squads 멀티시그 2-of-2 생성 (멤버 A, B 모두 Initiate, Vote, Execute) |
| 3 바깥 멀티시그 (실행 권한은 가드에게) | 주소 미리 계산, 바깥 멀티시그 만들기 | 멤버 A | autonomous 2-of-2 생성. 멤버는 Squads vault (Initiate, Vote), 가드 PDA (Vote, Execute) |
| 4 장착 안건 | 안건 올리고 승인 | 멤버 A | Squads 멀티시그 안건 #N 생성 (내용은 가드 `initialize` 한 줄) + 첫 승인. Squads vault 잔액이 모자라면 가드 설정, 장부 계정 rent 를 같은 거래에서 채움 |
| 5 승인 | 지갑에서 B 로 바꾸고 승인 | 멤버 B | 같은 안건 두 번째 승인 (2/2, Approved) |
| 6 실행: 가드 장착 | 실행 | 멤버 B (Execute 권한 멤버 누구나) | Squads vault 가 가드 `initialize` 를 부름. 가드가 구조 B 를 검사하고 설정 계정과 지급 기록 장부를 만듦 |
| 7 결과 | 자동 표시 (또는 결과 읽기) | 없음 | 가드 설정 계정, 정책, 정책 권한자, 증명자, 멤버, 거래 링크, `kova score` 명령 |

멤버 B 주소는 Phantom 에서 두 번째 계정 주소를 복사해 넣거나, 지갑에서 B 로 바꾼 뒤 "지금 계정을 B로"를 누르고 다시 A 로 돌아오면 됩니다.

화면이 미리 막는 실수: 3, 4단계를 B 로 서명하려 할 때, A 가 5단계 승인을 다시 하려 할 때, 승인 1/2 에서 실행하려 할 때. 막히면 지갑 팝업을 띄우지 않고 이유를 보여 줍니다. 서명 전에는 거래를 서명 없이 시뮬레이션해서, 체인에서 실패할 거래면 팝업 전에 알려 줍니다.

### 이미 있는 Squads 멀티시그

첫 화면에서 "이미 있는 Squads 멀티시그"를 고르고, 2단계에 Squads 멀티시그 주소(vault 가 아닌 멀티시그 계정)를 넣습니다. 멤버와 정족수, time lock 을 읽어 보여 주고, 그 뒤는 같습니다. 정족수가 1 이면 4단계 뒤 바로 Approved 가 됩니다. time lock 이 있으면 승인 뒤 그 시간이 지나야 실행됩니다.

### 대체 경로: 지갑 하나

고객이 지갑 하나뿐일 때입니다. 첫 화면에서 "지갑 하나로"를 고릅니다. 연결된 지갑이 바깥 멀티시그의 고객 멤버(Initiate, Vote)가 되고, 3단계 다음 4단계에서 그 지갑이 가드 `initialize` 에 바로 서명합니다. 서명은 두 번(바깥 멀티시그 생성, initialize)입니다.

## 정책

오른쪽 "가드 정책"의 기본값은 CLI `kova install` 기본값과 같습니다.

| 항목 | 기본값 |
|---|---|
| 권한 넘기기 (M-AUTH) | 거부 |
| 정책 지연 | 60초 (운영 바닥 최소) |
| 탈출 대기 | 604800초 (7일, 운영 바닥은 24시간 이상) |
| 증명 기준 | 0.2 SOL 초과 출금은 증명자 서명 필요 |
| 시간창 상한 | 0.5 SOL / 3600초 |
| 새 주소 상한 | 0.15 SOL / 3600초 |
| 정책 권한자 | 고객 멤버 (Squads vault, 단일 지갑이면 그 지갑) |
| 증명자 | 승인자 멀티시그 밖의 별도 키 (독립 증명). 칸을 비우면 브라우저가 시연용 독립 증명자 키를 새로 만들고, 그 비밀키는 페이지 메모리에만 두며 "시연용 증명자 키 파일 받기" 로 증명자 담당자에게 넘깁니다. 멤버 A, B, Squads vault, 지금 지갑, 단일 지갑 경로의 그 지갑을 넣으면 화면과 flow.js 가 서명 전에 막습니다 (12-13 수정) |

모든 모듈은 집행(2)입니다. 운영 바닥 밖의 값은 화면이 먼저 막고, 화면을 거치지 않아도 가드가 오류 6001 로 거부합니다.

## 결과 확인 (CLI)

7단계에 나오는 명령을 그대로 씁니다. CLI 의 기본 가드 프로그램은 개발용 ID 라서 `--guard-program` 을 꼭 붙입니다.

```powershell
kova score <바깥 멀티시그 주소> --guard-program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ --rpc https://api.devnet.solana.com
```

"가드 설치됨"과 "가드 설치 설치돼 있음"이 나오면 됩니다.

## 막혔을 때

| 보이는 문구 | 뜻과 할 일 |
|---|---|
| 지갑에서 서명을 거절했어요 | 팝업에서 거절함. 아무것도 보내지 않았으니 버튼을 다시 누름 |
| 지금 계정은 멤버 B 예요 (또는 A) | Phantom 에서 화면이 말하는 계정으로 바꾼 뒤 다시 누름 |
| KOVA 가드 오류 6000 InstallInvariant | 바깥 멀티시그가 구조 B 가 아님 (가드 외 실행자, 가드에 Initiate, 정족수 부족 등) |
| KOVA 가드 오류 6001 BelowFloor | 정책이 운영 바닥 밖. 정책 칸을 기본값으로 |
| KOVA 가드 오류 6014 NotCustomer | initialize 서명자가 바깥 멀티시그의 고객 멤버가 아님 |
| KOVA 가드 오류 6020 TimeLockNotZero | 바깥 멀티시그 time_lock 이 0이 아님. 이미 있는 멀티시그 대신 3단계에서 새로 만듦 |
| KOVA 가드 오류 6015 NotFresh | 바깥 멀티시그에 안건이 이미 있음. 3단계부터 새로 (처음부터 다시) |
| 이미 장착돼 있어요 | 그 바깥 멀티시그에는 가드 설정 계정이 이미 있음. 7단계로 결과만 보면 됨 |
| 확정을 90초 동안 확인하지 못했어요 | RPC 가 느림. 기록의 거래 링크를 탐색기에서 확인하고, 필요하면 다른 devnet RPC 로 바꿈 |
| 거부: devnet 아님 | RPC 가 devnet 이 아니거나 응답하지 않음 |

화면 기록(어느 단계까지 했는지, 주소, 거래)은 브라우저 localStorage 에 남아서 새로 고쳐도 이어집니다. 바깥 멀티시그를 만들 때 쓰는 1회용 생성 키는 메모리에만 있고 저장하지 않습니다.

## 파일

| 파일 | 내용 |
|---|---|
| `index.html`, `app.css` | 무대 화면 |
| `dist/app.js` | 묶은 화면 스크립트 (web3.js, Squads SDK 포함, 외부 로드 없음) |
| `src/kova.js` | 가드 주소 계산, `initialize` 명령 바이트, 구조 B 검사, 설정 계정 해석, 오류 설명 |
| `src/flow.js` | 단계별 체인 작업 (Squads 멀티시그 생성, 바깥 생성, 안건, 승인, 실행, 단일 지갑 장착, 결과 읽기) |
| `src/app.js` | 화면과 지갑 연결 |
| `build.mjs`, `serve.mjs` | 묶기, 의존성 없는 로컬 서버 |
| `verify/` | 검증 스크립트 (아래) |
| `records/` | devnet 실제 실행 기록 (`verify/devnet-run.mjs` 가 씀) |

Squads 명령은 공식 `@sqds/multisig` 2.1.4 SDK 로 만들고, 가드 `initialize` 는 `programs/kova_guard/src/lib.rs` 의 `InitArgs` 배치대로 직접 만듭니다. 패키지는 npm 공식 레지스트리에서만 받았습니다.

## 검증 결과 (2026-12-13 표현 정리 뒤 다시 돌림)

화면과 같은 흐름 함수로 devnet 에 실제 거래를 보내 1~7단계를 끝까지 갔습니다 (시험 키 두 개가 지갑 팝업 자리에서 서명). Phantom 으로 하는 실제 리허설은 아직 남아 있습니다.

| 검증 | 명령 | 결과 |
|---|---|---|
| devnet 실제 실행 (독립 증명자로 고친 뒤, 12-13 03:40 KST) | `node verify/devnet-run.mjs` | 20개 모두 통과, 멤버 B 를 증명자로 넣으면 보내기 전에 막힘 포함 ([기록](records/devnet-20261213-034053-독립증명자.md)). 덱용 녹화 [기록](records/devnet-rec-20261213-034134.md), 파일 `records/rec-20261213-034134/`, 증명자는 멤버 A, B, Squads vault 아닌 별도 키 |
| 화면 클릭 시험 (독립 증명자) | `node verify/ui-shot.mjs` 1440, 375 | 각 12/12 (증명자에 멤버 B 또는 단일 지갑 자신을 넣으면 서명 전에 막힘, 7단계 증명자가 독립 키). 로컬 체인 29/29, devnet 시뮬레이션 8/8, 바이트 11/11 |
| devnet 실제 실행 (디자인 정리 뒤, 12-13 01:40 KST) | `node verify/devnet-run.mjs` | 19개 모두 통과 ([기록](records/devnet-20261213-014005-디자인정리후.md)). 덱용 녹화는 로고를 넣은 뒤 다시 함 ([기록](records/devnet-rec-20261213-020154.md), 파일 `records/rec-20261213-020154/`) |
| devnet 실제 실행 (표현 정리 뒤, 12-13 01:30 KST) | `node verify/devnet-run.mjs` | 19개 모두 통과 ([기록](records/devnet-20261213-013058-표현정리후.md)) |
| devnet 실제 실행 (업그레이드 뒤 가드, 12-12) | 같음 | 19개 모두 통과. Squads 멀티시그 경로 1~7단계와 단일 지갑 경로 장착, 장부 계정 확인, 두 경로 모두 `kova score` "가드 설치됨" ([기록](records/devnet-20261212-163943-업그레이드후.md)) |
| devnet 실제 실행 (업그레이드 전 가드) | 같음 | 18개 모두 통과 ([기록](records/devnet-20261212-115829-업그레이드전.md)) |
| 명령 바이트 비교 | `node verify/bytes.mjs` | 11개 모두 같음 |
| 로컬 체인 끝까지 | `node verify/local-flow.mjs` | 26개 모두 통과 |
| devnet 시뮬레이션 | `node verify/devnet-sim.mjs` | 8개 모두 통과 |
| 화면 클릭 시험 (표현과 디자인 정리 뒤) | `node verify/ui-shot.mjs` (1440px, 375px) | 각각 9개 모두 통과. 화면에 직책 이름과 Phantom 글자 없음. 전후 캡처는 `records/ui-reword-20261213/` (before, after, style-r1~r3) |
| 화면 클릭 시험 (12-12) | `node verify/ui-rpc.mjs` 후 `http://localhost:8899` | 업그레이드 뒤 가드와 디자인 패치 화면으로 다시 함. Squads 멀티시그 경로(서명 순서 A, A, A, B, B)와 단일 지갑 경로 모두 "설치 확인", 장부 확인됨. 틀린 계정은 지갑 서명 전에 막힘 |
| `kova score` | 화면 클릭 시험으로 장착한 멀티시그 | "가드 설치됨", "설치돼 있음" |
| 메인넷 거부 | 연결 설정에 메인넷 RPC | "거부: devnet 아님", 서명 버튼 잠김 |

**devnet 실제 실행.** `verify/devnet-run.mjs` 가 화면과 같은 `src/flow.js` 함수로 devnet 에 실제 거래를 보냅니다. 화면에서 지갑 팝업이 서명하는 자리에서만 시험 키 A, B 가 서명하니, 거래에 들어가는 명령 바이트는 화면과 같습니다.
- 2026-12-12 16:39 KST, 업그레이드 뒤 가드 AQvb…kSQ (배포 슬롯 532183556, 실행 파일 sha256 `437c0541…`, 레이아웃 3): Squads 멀티시그 생성 (A), 바깥 2-of-2 생성 (A), 안건 #1 생성과 A 승인, B 승인 2/2, B 실행 (가드 initialize 34,887 CU), 결과 읽기까지 모두 성공. 설정 계정 2,129 바이트와 장부 계정 2,400 바이트가 가드 소유로 만들어졌고, 단일 지갑 경로와 두 경로의 `kova score` 도 통과했습니다. [기록](records/devnet-20261212-163943-업그레이드후.md)
- 2026-12-12 11:58 KST, 업그레이드 전 가드 (배포 슬롯 529768212, 실행 파일 sha256 `0ea86ef3…`, 빌드 D 배치): Squads 멀티시그 생성 (A), 바깥 2-of-2 생성 (A), 안건 #1 생성과 A 승인, B 승인 2/2, B 실행 (가드 initialize 23,420 CU), 결과 읽기까지 모두 성공. 단계별 탐색기 링크는 [기록](records/devnet-20261212-115829-업그레이드전.md)에 있습니다.
- 실제 체인에서도 승인 1/2 에서 실행, A 의 중복 승인, 장착 뒤 재장착은 보내기 전에 막혔습니다.
- 단일 지갑 경로: 바깥 2-of-2 생성과 `initialize` 직접 서명으로 장착됨.
- `kova score <바깥 멀티시그> --guard-program AQvb… --rpc https://api.devnet.solana.com`: 두 경로 모두 "가드 설치됨", 종료 코드 0.
- 시험 키 A, B 가 쓴 양은 0.020 SOL 이고 남은 SOL 은 지불자에게 돌려줬습니다.

기록에는 가드의 배포 슬롯과 실행 파일 sha256 이 남아, 가드 업그레이드 전후 기록을 구분할 수 있습니다.

**레이아웃 3 대응 (12-12 오후).** 가드 업그레이드로 설치 명령이 바뀌어 화면 코드를 맞췄습니다.
- `initialize` 계정 끝에 장부 계정 `["book", 바깥 멀티시그]` (쓰기)가 붙습니다.
- 정책 데이터에 토큰별 한도 4칸, 칸 수, 미등록 토큰 증명 여부가 붙어 `initialize` 데이터가 330 바이트가 됐습니다. 화면은 토큰 한도를 쓰지 않아 빈 칸을 보냅니다.
- 설정 계정은 2,129 바이트이고, 장부 계정은 2,400 바이트입니다. Squads vault 에 채우는 rent 도 두 계정 몫으로 늘었습니다.
- 바깥 멀티시그의 time_lock 이 0이 아니면 가드가 6020 TimeLockNotZero 로 거부합니다. 화면 점검도 같은 경우를 미리 막습니다.
- 확정 대기 고침: 공개 RPC 에서 실제로는 확정된 거래를 "만료"로 알린 일이 있었습니다. 이제 만료라고 하기 전에 전체 기록에서 서명을 한 번 더 찾습니다.

**명령 바이트 비교.** 같은 고정 주소를 넣고 화면 코드와 기준을 비교했습니다. 기준은 가드 크레이트를 `prod-id` 로 빌드해 Anchor 타입(`instruction::Initialize`, `accounts::Initialize`)으로 만든 바이트와, 하니스 `harness/src/bin/live.rs` 의 Squads 명령 배치입니다. 가드 프로그램 ID, 가드 서명 PDA, 가드 설정 PDA, 가드 장부 PDA, 설정과 장부 계정 크기, `initialize` 데이터 330바이트, `initialize` 계정 순서와 서명, 쓰기 표시, `multisig_create_v2`, `proposal_create`, `proposal_approve` 가 모두 같습니다.

**로컬 체인 끝까지.** LiteSVM 에 devnet 에서 읽어 온 Squads v4 와 가드(AQvb…kSQ) 실행 파일을 올리고, 화면과 같은 `src/flow.js` 함수로 2~7단계를 돌렸습니다. 지갑 팝업 자리에서만 시험 키가 서명합니다.
- Squads 멀티시그 경로: Squads 멀티시그 2-of-2 생성, 바깥 2-of-2 생성(안건 0, 구조 B), 안건 #1 생성과 A 승인(Active 1/2, vault rent 보충), B 승인(Approved 2/2), 실행(가드 initialize 성공, 가드 30,386 CU, 장부 계정 확인), 결과(설정 계정 소유자 가드, 정책 권한자 = Squads vault, 증명자 = 멤버 B, 정책 값 그대로, 구조 B 유지).
- 화면이 막는 경우: 승인 1/2 에서 실행, A 의 중복 승인, 장착 뒤 재장착.
- 단일 지갑 경로: 장착됨, 정책 권한자 = 그 지갑.
- 화면 점검을 건너뛰고 체인에 바로 보내도 가드가 거부하는 경우: 6014 NotCustomer (멤버 아닌 지갑), 6001 BelowFloor (정책 지연 10초, 탈출 대기 1시간), 6015 NotFresh (안건이 생긴 멀티시그), 6000 InstallInvariant (고객도 Execute 를 가짐, 가드 로그 `install refused: OtherExecutor`), 6020 TimeLockNotZero (time_lock 60초). 6015, 6000, 6020 은 화면 점검도 같은 이유로 막습니다.

**devnet 시뮬레이션.** devnet 에 아무것도 보내지 않고 서명 검사 없이 시뮬레이션만 했습니다. 수수료 지불자 자리에는 잔액이 있는 공개 주소(가드 업그레이드 권한 주소)를 넣었고 서명하지 않았습니다.
- 로컬 시험에 쓴 Squads, 가드 실행 파일과 Squads program_config 가 지금 devnet 것과 바이트까지 같음. devnet 가드에 개발 모드 표식 없음.
- Squads 멀티시그 2-of-2 생성과 바깥 2-of-2 생성을 한 거래로: 성공 (36,183 CU, 786 바이트, 업그레이드 뒤 가드).
- 단일 지갑: 바깥 2-of-2 생성과 가드 initialize 를 한 거래로: devnet 가드가 받아들임 (53,383 CU, 957 바이트, 업그레이드 뒤 가드).
- 같은 거래에서 정책 지연 10초는 6001, 멤버 아닌 서명자는 6014 로 거부.

**화면 클릭 시험.** `verify/ui-rpc.mjs` 는 무대 화면(`index.html`, `src/app.js`)을 그대로 띄우되, 지갑만 시험 키 두 개를 가진 가짜 지갑으로 바꾸고 RPC 를 로컬 LiteSVM 으로 잇습니다. 실제 devnet 에는 보내지 않습니다. 버튼을 눌러 1~7단계를 끝까지 갔고, 서명 순서는 A, A, A, B, B 였습니다. 계정 바꾸기(accountChanged), 틀린 계정 경고, 승인 현황 표시, 결과 화면도 확인했습니다. 단일 지갑 경로도 같은 방식으로 장착까지 갔습니다. 이 시험 RPC 는 화면의 devnet 검사를 지나가려고 devnet genesis 값을 돌려주고, 계정 전체 조회(`getProgramAccounts`)에는 빈 목록으로 답합니다.

**`kova score`.** 저장소의 `target/release/kova.exe` 를 화면 클릭 시험 서버에 붙여, 화면으로 장착한 바깥 멀티시그를 읽었습니다. "가드 설치됨", "가드 설치 설치돼 있음"이 나왔고, 정책 권한자는 Squads vault, 증명자는 멤버 아님으로 나왔습니다.

**메인넷 거부.** 연결 설정에 `https://api.mainnet-beta.solana.com` 을 넣으면 "거부: devnet 아님"이 되고 서명 버튼이 잠깁니다. 이번 시험에서는 공용 메인넷 RPC 가 브라우저 요청에 403 을 돌려줘 그 경로로 거부됐고, genesis 해시 비교 분기는 실제 메인넷 응답으로는 실행되지 않았습니다.

### 검증을 다시 돌리려면

`verify/` 의 로컬 시험은 Rust 로 만든 LiteSVM 서버가 필요합니다. 이 컴퓨터에서는 MSVC 도구로 빌드합니다.

```powershell
cd C:\Users\GeonPark\Desktop\kova\web-install
npm install
node verify/fetch-programs.mjs
```

```bash
cd /c/Users/GeonPark/Desktop/kova && . scripts/env-msvc.sh && cd web-install/verify/svm-server && cargo build --release --offline
```

devnet 실제 실행 (시험 키는 `verify/.cache/devnet-runs/` 에 저장, gitignore):

```powershell
node verify/devnet-run.mjs --label 업그레이드후
```

이렇게 하면 시험 키 A, B 를 새로 만들고 주소를 보여 준 뒤, 두 주소에 각각 0.3 SOL 정도가 들어올 때까지 (최대 30분) 기다렸다가 이어서 진행합니다. Phantom 같은 devnet 지갑에서 보내면 됩니다. devnet 지불자 키 파일이 있으면 `--payer <키 파일 경로>` 로 그 키가 직접 채우고, 끝나면 남은 SOL 을 그 키로 돌려줍니다. 앞서 만든 키를 다시 쓰려면 `--keys verify/.cache/devnet-runs/<폴더>` 를 붙입니다. 기록은 `records/devnet-<시각>-<말>.md` 와 `.json` 으로 남습니다.

덱용 녹화와 캡처 (실제 devnet, 시험 지갑):

```powershell
node verify/rec-run.mjs --payer <devnet 지불자 키 파일>
```

이렇게 하면 다음이 진행됩니다.
- 시험 키 A, B 를 새로 만들어 지불자가 채웁니다.
- 무대 화면(`index.html`, `src/app.js`)에 시험 지갑(`verify/rec-wallet.js`)을 붙여 1~7단계를 devnet 실거래로 진행합니다.
- 브라우저는 이 컴퓨터의 Chrome 을 임시 프로필로 따로 띄워 화면 없이 조작합니다.
- 결과는 `records/rec-<시각>/` 에 남습니다. 덱 캡처(3배 해상도), 단계 캡처, `install-1-7.mp4` 이고, 탐색기 링크는 `records/devnet-rec-<시각>.md` 에 있습니다.
- 끝나면 남은 SOL 을 지불자에게 돌려줍니다.

```powershell
node verify/bytes.mjs
node verify/local-flow.mjs
node verify/devnet-sim.mjs
node verify/ui-rpc.mjs
```

화면 클릭 시험을 사람 손 없이 끝까지 돌리고 3배 해상도 캡처를 남기려면 (가짜 지갑, 로컬 체인, devnet 에 보내지 않음):

```powershell
node verify/ui-shot.mjs --out records/ui-<날짜>/after
```

멀티시그 경로 1~7단계와 지갑 하나 경로를 누르고, 승인 1/2, 틀린 계정 차단, 서명 순서, 장부 확인, 화면에 직책 이름과 Phantom 글자가 없는지, 페이지 예외가 없는지 9가지를 봅니다.

`fetch-programs.mjs` 는 devnet 에서 가드와 Squads 실행 파일을 읽어 `verify/.cache/` 에 둡니다(읽기만 함). `svm-server` 크레이트는 저장소 작업공간과 떨어져 있고 자기 `target/` 에서 빌드하며, 가드 크레이트는 읽기만 합니다.

### 알아 둘 점

저장소의 `fixtures/squads_v4.so` 는 지금 devnet 에 올라가 있는 Squads v4 와 바이트가 다릅니다. 그래서 이 폴더의 로컬 시험은 devnet 에서 읽어 온 Squads 파일을 씁니다. 하니스의 로컬 모드는 아직 이 고정 파일을 씁니다.
