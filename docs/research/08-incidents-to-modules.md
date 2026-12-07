# 사건 → 기법 → 모듈 대응표 (2026-12-01)

사건 사실과 출처는 리서치 세션의 카탈로그(공유 노트 `incident-catalog.md`)를 따른다. 여기는 개발 쪽 결과만 적는다. 각 행이 어떤 코드로 막히고, 어디서 재현했는지를 적었다.

전제: 자산이나 권한이 가드가 붙은 Squads vault(구조 B)에 있어야 한다. 개인 지갑, 단일 핫키, MPC 키에 있는 자산은 체인이 강제할 수 없다.

## 이번에 추가한 것

| 빈칸 (카탈로그) | 추가한 것 | 테스트 | 재현 |
|---|---|---|---|
| SPL 토큰을 해석하지 못함. 토큰 업무가 전부 막히고 토큰 공격도 구분 못 함 | **M-TOKEN**: Transfer/TransferChecked → 토큰 출금, Approve → 거부, SetAuthority·남에게 close → 거부, MintTo → 응답 설정. 처음 보는 토큰 계정은 증명 필요 | `tests.rs` token_* 4개 | 로컬 22번 장면 |
| 주소 오염(D3·D4): 키 침해 없이 닮은 주소로 송금 | **M-LOOKALIKE**: 지급한 적 있는 주소의 앞뒤 4글자 지문을 가드에 저장. 지문이 같은 처음 보는 주소는 증명이 있어도 거부 | `base58_matches_known_vectors`, `lookalike_*` | 로컬 23번 장면 |
| 프로토콜 전용 출금 명령의 금액(B1 Raydium, B2 Pump.fun, B5 Infini) | 등록 프로토콜에 **출금형** 클래스 추가. 금액 위치를 등록하면 그 금액이 M-PROOF·M-CAP을 탄다. 금액이 없는 명령은 매번 증명 필요 | `protocol_withdraw_*` 2개 | 로컬 24번 장면 |
| 남겨 둔 토큰 위임(D1 BadgerDAO 사후 위험) | 진단 규칙 **S-TOKEN-DELEGATE**, **S-TOKEN-CLOSE**: vault 토큰 계정의 delegate·close authority를 CLI·웹이 읽음 | - | 메인넷 CLI 실행 확인(해당 계정 0개) |

## 사건별 상태

| 사건 | 솔라나 형태 | 막는 것 | 상태 |
|---|---|---|---|
| Bybit 2025, WazirX 2024 | 안건 안의 숨긴 권한·설정 변경 / 대량 이체 | M-AUTH·M-OWNER·M-TOKEN·M-CONFIG / M-PROOF·M-CAP | 차단 / 부분 |
| Radiant 2024, Zoth 2025 | BPF SetAuthority·Upgrade, 등록된 admin 교체 | M-AUTH | 차단(권한이 vault에 있을 때) |
| UXLINK 2025 | 멤버 추가 + 무한 발행 | M-CONFIG + M-TOKEN(MintTo) | 차단 (로컬 22번: MintTo 거부) |
| Harmony 2022, Ronin 2022, Orbit 2024, Multichain 2023 | 키 다수 침해 + 대량 이체 | M-PROOF·M-CAP, 진단 S-LOW-TH | 부분 |
| Raydium 2022, Pump.fun 2024, Infini 2025 | 등록 프로토콜의 파라미터 변경·전용 출금 | M-AUTH + **출금형 등록** | 차단(등록 시) / 출금은 증명·상한 |
| Munchables 2024 | Upgrade로 상태 조작 | M-AUTH 지연 | 부분 (새 코드가 악성인지는 모름) |
| 핫월렛 사건들(Binance, Bitget, DMM 등) | 평범한 이체 | M-PROOF·M-CAP | 부분 (증명자가 같은 데이터를 믿으면 뚫림) |
| BadgerDAO 2021, Ledger Connect Kit 2023 | SPL Approve | M-TOKEN | 차단(조직 vault일 때) |
| DAI setOwner 2024, 솔라나 owner 피싱 2025 | System Assign, SPL SetAuthority, 모르는 프로그램 | M-OWNER, M-TOKEN, fail-closed | 차단(조직 vault일 때) |
| 주소 오염 2024 WBTC, 2025 USDT | 닮은 주소로 정상 이체 | **M-LOOKALIKE** | 차단(앞뒤 4글자가 같을 때) |
| Drift 2026, Kiln 2025, Step 2026 | 사전 서명, 숨긴 stake 권한 변경 | 구조 B, M-AUTH, M-CONFIG | 차단 (devnet 재현 완료) |
| Synthetify, Mango, Solend, 코드 버그(Wormhole, Cashio, Poly 2021, Ronin 2024, Loopscale) | Squads 밖 경로 또는 프로그램 버그 | - | 불가 |

## 남은 빈칸

1. **증명자가 같은 데이터를 믿는 경우**: Bitget, DMM, 주소 오염. 증명 메시지는 안건 내용 해시에 묶여 있지만, 증명자가 무엇을 보고 서명하는지는 KOVA 밖이다.
2. **오프체인 사실**: 한 조직이 다수 키를 쥔 경우(Ronin), 회수 안 된 위임, 퇴사자 권한(Infini, Ledger)은 체인에서 진단할 수 없다.
3. **진단 미구현**: S-ADMIN-KEY, S-HOT-NOPROOF, S-NONCE-*. 프로토콜마다 admin 위치가 다르고, nonce 조회는 System 프로그램 전체 조회가 필요하다.
4. **업그레이드 내용**: 지연은 되지만 새 코드의 악성 여부는 판단하지 않는다.
5. **토큰 수량 상한**: mint마다 자릿수가 달라 SOL 상한에 넣지 않았다. 처음 보는 토큰 계정에 증명을 요구하는 것으로 대신한다. 이미 지급한 토큰 계정으로 가는 대량 토큰 이체는 지금 막지 않는다.
6. **M-LOOKALIKE의 범위**: 지갑이 보여 주는 앞뒤 4글자만 비교한다. 5글자 이상을 맞춘 주소나 가운데만 다른 주소는 별도 판단이 없다. 지문은 가드가 기억하는 최근 16개 목적지에만 있다.

## devnet

가드 구조(GuardConfig, PolicyData)가 바뀌어서, 지금 devnet의 기존 가드 계정과는 맞지 않는다. 그래서 탈출 2단계(2026-12-02 13:38:15 KST 이후)를 먼저 끝낸 뒤 재배포하고 `scripts/devnet.sh modules`로 22~24번을 재현한다.

이 일 자체가 설계 근거가 된다. 감사 후 코드를 고정하면 기존 고객 계정과 구조가 다른 새 버전은 새 프로그램으로 나가야 하고, 고객은 탈출 경로로 옮긴다.
