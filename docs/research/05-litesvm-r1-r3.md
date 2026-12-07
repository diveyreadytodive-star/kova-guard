# 05. LiteSVM 실측 R1–R3 (2026-11-30, Windows)

- 환경
  - Windows 11, VS Build Tools 2022(17.14, MSVC + SDK 10.0.26100)
  - Rust stable-x86_64-pc-windows-msvc 1.100.1, Agave 4.3.2 `cargo build-sbf`(platform-tools v1.57)
  - litesvm 0.18.2(precompiles 기능은 뺐다. 이유는 아래 한계 참고)
  - 환경 스크립트: `scripts/env-msvc.sh`
- Squads 바이너리
  - 메인넷 `SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf`를 `solana program dump`로 받았다.
  - 1,470,416바이트, SHA256 `dec8d3e0fae58c7c8f2416e5f67c25e673f047afd6dd2bba4a47e0b29a01d34c`
  - upgrade authority가 없는 불변 프로그램이고, 마지막 배포는 슬롯 302582236이다.
  - `fixtures/squads_v4.so`에 두었다(gitignore).
- 가드: `target/deploy/kova_guard.so`(256,368바이트), 프로그램 ID `74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX`(로컬 키, gitignore)
- 실행: `cargo run -p kova_harness --release -- fixtures/squads_v4.so target/deploy/kova_guard.so`
- 원본 출력: `05-litesvm-run-2026-11-30.txt`

## 결과

| # | 확인 | 결과 |
|---|---|---|
| R1 | 가드 PDA가 `invoke_signed`로 Squads `proposal_approve`, `proposal_reject`, `vault_transaction_execute`를 부를 수 있나 | **된다.** 승인 30,077 CU, 거부 31,431 CU, 실행 41,339 CU |
| R1 | 2-of-2에서 가드 한 표의 거부로 끝나나 | **된다.** 사람이 승인한 뒤 가드가 거부하자 안건이 `Rejected`가 됐다 |
| R1 | 실행 권한이 없는 사람이 Squads에 직접 실행을 요청하면 | **막힌다.** `Unauthorized`(6004, vault_transaction_execute.rs:62) |
| R2 | 안쪽 멀티시그 vault가 바깥 안건에 투표하나(Squads→Squads 자기 CPI) | **된다.** 안쪽 실행이 바깥 proposal_approve를 호출했다(29,017 CU). 이어서 가드가 승인하고 실행했다 |
| R3 | CU 여유 | 가장 큰 거래가 41k CU로, 기본 한도 200k 안이다. M-PROOF 증명 확인을 더해도 여유가 있을 것으로 본다(미측정) |

장면별 결과

| 장면 | 가드 판정 | 결과 |
|---|---|---|
| 정상 지급 5 SOL | review 승인 → execute 통과 | 받는 주소 +5 SOL, `Executed` |
| Kiln형(안건 안의 stake Authorize) | review에서 **거부** | `Rejected`. 실행 불가 |
| Binance형(965,455 SOL system.transfer, 증명 없음) | 내용만 보면 정상이라 review는 승인. **execute에서 차단(사유 9 = ProofMissing)** | 받는 주소 잔액 없음. 안건은 `Approved`로 남는다(사람이 cancel할 수 있음) |
| 사람이 가드를 건너뛰고 직접 실행 | - | Squads가 거부 |

## 한계 (발표·README에 적을 것)

- Squads 계정은 `multisig_create_v2`로 만들지 않고 **레이아웃대로 직접 써 넣었다.** 생성 명령은 Squads 전역 program_config와 수수료 금고가 필요해서다. 투표, 거부, 실행 경로는 실제 Squads 코드가 처리했다.
- 메인넷 바이너리(슬롯 302582236)는 소스를 읽은 main 커밋(3a39735, 2026-11)보다 오래됐다. 쓴 계정 레이아웃으로 실제 바이너리가 동작했으니, 이 범위 안에서는 레이아웃이 같다.
- M-PROOF의 Ed25519 프리컴파일 경로는 아직 실측하지 않았다.
  - LiteSVM의 `precompiles` 기능을 켜면 openssl-sys 빌드가 필요하다(Windows에서는 vcpkg 또는 vendored OpenSSL이 있어야 한다).
  - 지금은 "증명 없음 → 차단"만 실측했다. 증명 파서의 함정 검사는 호스트 단위 테스트(kova_rules 21개)로만 확인했다.
- 시간은 LiteSVM 기본 Clock(0)이다. 지연(Hold), 상한 창 장면에는 `warp`/Clock 설정이 필요하다(다음 작업).
- R4(durable nonce 사전 서명 재현)는 아직 하지 않았다.
