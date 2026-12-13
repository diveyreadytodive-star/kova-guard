# 출금 주소록: 새 주소 금지와 주소 등록 24시간 대기 (2026-12-13, 개발 세션)

- 근거: 본부 전달 12-13, 사용자 승인 "진행해". 목표는 바이낸스형(증명자가 속아 서명한 출금)을 '부분'에서 '거부'로 바꾸는 것.
- 표시: [사실]은 실행 출력이나 체인에서 확인한 것, [추정]은 확인하지 않은 것.
- 커밋, 메인넷 쓰기, 외부 게시는 하지 않았다. devnet 두 프로그램만 업그레이드했다.

## 0. 한 줄 결론

- [사실] 새 주소 상한을 0으로 둔 금고는 증명자 서명까지 붙은 출금이라도, 한 번도 지급하지 않았고 등록하지도 않은 주소로는 실행에서 거부된다. 사유 12(NewDestCapExceeded)다. 운영 설정 AQvb…와 개발 모드 74kJ… 모두 devnet 실거래로 확인했다.
- [사실] 주소 등록은 정책 권한자가 요청하고, 완화 대기(운영 바닥 86400초, 개발 모드 120초)가 지나야 누구나 적용할 수 있다. 대기 중에는 정책 권한자가 취소할 수 있다. 적용된 주소로는 바로 출금된다.
- [사실] 레이아웃 3은 그대로다. 설정 계정 2,129바이트, 장부 2,400바이트가 바뀌지 않았고, 기존 금고 2xCv…, 717X4Z…, G8kv…는 업그레이드 뒤에도 CLI로 그대로 읽힌다.
- [사실] 설계 중에 빈틈 하나를 찾아 함께 고쳤다. 원래는 새 주소 상한을 0으로 내려도, 증명이 붙은 출금은 새 주소 상한에서 면제됐다(12-03 사용자 결정 "증명이면 면제"). 그래서 0만으로는 바이낸스형이 막히지 않았다. 이제 면제는 상한이 0보다 클 때만 적용된다(2장).

## 1. 설계 대비 한 일

| 설계 항목 | 한 일 | 결과 |
|---|---|---|
| 1. 새 주소 금지 | `new_dest_cap_lamports = 0`을 허용(이미 허용돼 있었음)하고, 0이면 증명 면제를 끔 | 0으로 내리는 것은 강화라 바로 적용된다(devnet에서 대기 정책 없음 확인). 0에서 올리는 것은 완화라 대기한다(단위 테스트) |
| 2. 주소 등록 24시간 대기 | `propose_change`, `apply_change`, `cancel_change`에 새 종류 `CHANGE_ADD_DEST = 3` 추가 | 대기는 `loosen_wait`, 알림은 기존 `ChangeProposed` 이벤트, 대기 중 취소 가능, 적용 시 장부의 seen 칸에 SEEN_SOL과 `seen_sol_at = 0`으로 넣어 바로 아는 주소가 됨 |
| 3. 레이아웃 3 유지 | 기다리는 주소는 기존 `pending_protocol` 칸을 재사용(표시 disc "KOVADEST", class 255) | 크기 변화 없음. `sizes_match_the_readers` 테스트 통과 |
| 4. 밀려난 주소 | 한계로 문서화(6장) | 토큰은 하지 않음, 비용 판단은 6장 |

## 2. 바꾼 파일

- `crates/kova_rules/src/decide.rs`: 증명 면제 조건에 `p.new_dest_cap_lamports > 0`을 더했다. 한 줄 변경이다.
- `crates/kova_rules/src/tests.rs`: 테스트 `new_dest_cap_zero_blocks_every_new_destination_even_with_a_proof`. 증명 붙은 새 주소 0.15는 사유 12, 증명 없으면 사유 9, 새 주소 1 lamport도 사유 12, 아는 주소는 80(증명 없음)과 150(증명)이 통과, 1500은 사유 11, Observe 모드는 기록만, 0으로 가는 것은 강화이고 0에서 나오는 것은 완화.
- `programs/kova_guard/src/lib.rs`:
  - `CHANGE_ADD_DEST = 3`. 요청 시 기본 키가 아니어야 하고, 같은 칸에 프로토콜이 기다리고 있으면 `PendingSlotBusy`(6027).
  - 프로토콜 등록 요청도 주소가 기다리고 있으면 6027로 거부하고, 주소 표시가 붙은 항목은 프로토콜로 받지 않는다(`PolicyValueInvalid`).
  - 적용은 남은 계정 첫째에 장부를 받는다. 주소가 `[b"book", 멀티시그]` PDA와 다르면 `BookMismatch`(6028).
  - 취소는 기다리는 항목의 종류가 같을 때만 지운다.
  - 실행 때 새 주소를 넣던 코드를 `book_take_slot` 함수로 빼서 등록과 같이 쓴다(가득 차면 가장 오래된 칸을 gone 고리로 밀어냄).
- `crates/kova_rules/src/guard_ix.rs`: 상수 세 개와 설명.
- `crates/kova_rules/src/guard_state.rs`: 장부 읽기에 seen 목록(주소, 첫 SOL 지급 시각, 종류)을 더했다.
- `cli/src/watch.rs`: 기다리는 변경이 주소 등록이면 "출금 주소 {주소} 등록(주소록)"으로 보이고 JSON에 `destination`이 붙는다.
- `cli/src/ops.rs`, `cli/src/main.rs`: 새 명령 `kova dest <멀티시그> --guard-program <ID> --keypair <키> (--address <주소> | --apply | --cancel) [--yes]`. `--yes` 없이는 보내지 않고 내용만 보인다. 정책 권한자가 아닌 키로 등록하면 멈춘다. devnet 2xCv…에서 보내지 않는 경로만 확인했다.
- `harness/src/addrbook_1213.rs`(새 파일), `harness/src/bin/live.rs`: 장면 D1, D2와 모드 `addrbook`(로컬), `devnet-addrbook`.

[사실] 전체 `cargo test`(env-msvc): 136개 통과. kova_rules 65, CLI 2 + 47 + 13, 가드 2, wasm 7.

## 3. 실행 결과 요약 [사실]

| 어디서 | 결과 | 보고서 |
|---|---|---|
| 로컬 LiteSVM(운영 바닥, 시계 이동) | 45/45 | `20-addrbook-local-2026-12-13.md` |
| devnet 운영 설정 AQvb… | 25/26 | `20-addrbook-devnet-prod-AQvb-2026-12-13.md` |
| devnet 개발 모드 74kJ… 1차 | 50/53 | `20-addrbook-devnet-dev-74kJ-2026-12-13.md` |
| devnet 개발 모드 74kJ… 2차 | 59/59 | `20-addrbook-devnet-dev-74kJ-2026-12-13-run2.md` |

- [사실] AQvb…의 실패 1줄과 74kJ… 1차의 실패 3줄은 모두 하니스의 오류 번호 읽기 문제다. devnet은 실패를 `{"InstructionError":[0,{"Custom":6009}]}`로 돌려주는데, 처음 판정기는 로컬 형식만 읽어 번호를 못 찾았다. 거래 자체는 기대한 번호(6009, 6027, 6028)로 실패했다(아래 링크). 판정기를 고친 뒤 74kJ…를 다시 돌린 것이 2차 59/59다.
- [사실] AQvb…는 다시 돌리지 않았다. 다시 돌리면 등록 대기 24시간 때문에 금고 하나(0.26 SOL)가 또 묶이기 때문이다.
- [사실] 로컬에는 Ed25519 사전 컴파일이 없어 증명을 붙인 단계는 devnet에서만 판정했다.

## 4. devnet 장면

### a) 운영 설정 AQvb…: 바이낸스형 출금이 실행에서 거부 [사실]

금고: 멀티시그 9nvw5wEDbkA7MtWCHjLDd3QfiJ7a7sVd3WdgsfN7emsP, vault 3aapLPZgxPaWXpjgfuwQwZumxDu7hWJQCPLCSsrMZ4xC. 정책은 증명 기준 0.2 SOL, 상한 0.5 SOL/3600초, 새 주소 상한 0.15 SOL에서 시작했다.

| 순서 | 무엇을 | 결과 | 거래 |
|---|---|---|---|
| 1 | 바꾸기 전: 새 주소 X로 0.25 SOL, 증명자 서명 붙음 | 나감(증명이면 새 주소 상한 면제). X가 0.25 SOL 받음 | [실행](https://explorer.solana.com/tx/4NwCmJ829RmzoMPfQuzDu26spLZyvhMvXwJm6UmBrnjEmrqwvQh9ZzKzgwkQC5xVpNQ7Pd1oB2W8LpJp5GHVEYUB?cluster=devnet) |
| 2 | 정책 권한자가 새 주소 상한을 0으로 | 바로 적용, 대기 정책 없음 | [set_policy](https://explorer.solana.com/tx/4HdEkWp4Xuwn3yxDs3YLLUrhjAXxfNeQpSzrEcBouXGJ7gFhhA39RzrAbBjLM6EDNVYKfW4ifeS4rTUBgVQXHLhL?cluster=devnet) |
| 3 | 같은 모양을 새 주소 Y로, 증명 없음 | 사유 9(증명 없음) | [실행](https://explorer.solana.com/tx/5cD9g9jWp4WrMddegbYGpJ1HimpUH1xPKtf63LALHGJMnQ4jtVoe6qFhdv1AZ1wBjC6wxYKTQR6k4DyN6qxnZmcs?cluster=devnet) |
| 4 | 같은 모양을 새 주소 Y로, 증명자가 속아 서명 | **사유 12(NewDestCapExceeded)로 거부**, 금고 0.26 SOL 그대로, Y는 0 | [실행](https://explorer.solana.com/tx/ywd1qiRNWwftkaHEK9PGTzWZPY6yw5fBwtGc9SR17mc3nLx9CZCukSNiotxyDCY8ALXDXbQmzV3piWbmVYQ37qr?cluster=devnet) |
| 5 | 등록 요청: 지불자 주소 | 대기 시각 1797220167 = 요청 + 86400초(2026-12-14 12:49 KST) | [propose_change](https://explorer.solana.com/tx/4ACbPkkUwkNBXcKd6CTDWFtQacNtozGyKQfgiEEhtXmr3Jbbx7dvhet76GwckbuT3K212hWrwZdSe3CqPRSe55bz?cluster=devnet) |
| 6 | 바로 적용 시도 | 6009 HoldNotElapsed | [apply_change](https://explorer.solana.com/tx/5HJuAo876dis9tqsZJKt2ghVp59DwjToUvwigrRmcdtKfugpJa3RArhDRaLdTSRg4cL7rm4maUCVgSnjj8frA76Q?cluster=devnet) |

[사실] 실행 4의 거래는 성공으로 기록되고 로그에 `kova: execute blocked, reason 12`가 남는다. 가드는 막은 안건을 실패 거래가 아니라 기록으로 끝낸다(기존 동작과 같다).

### b) 개발 모드 74kJ…: 등록, 대기, 적용, 출금, 취소 [사실]

2차 실행. D1 금고 멀티시그 2oV1c1sgQAX5XzuumYCDn7EJuJEpXyvSWD4h6wwYRFvb, D2 금고 멀티시그 H1MwwtAghz6xsJxESWA3EwMdrB9xhM4nrxBH2cho1MDJ. D2 금고는 처음부터 새 주소 상한 0으로 설치했다.

| 순서 | 무엇을 | 결과 | 거래 |
|---|---|---|---|
| 1 | 주소 Y 등록 요청 | 대기 칸에 Y | [propose_change](https://explorer.solana.com/tx/QW49w4xBSPCPPDnvXSEW4MWSaPoG93KkMG7n2UpfYSprfTW3oDCupRNpEF5gRt8g9ajc7FmMugw5F9s7sXgs7tT?cluster=devnet) |
| 2 | Y가 기다리는 동안 프로토콜 등록 요청 | 6027 PendingSlotBusy | [거부](https://explorer.solana.com/tx/3q6f6kAsqMRUWww7Gw2o5Cj8ULCiBpVybj6j7SLTpK4L8J8xx1hxtNc6CVQ4EuP93doKNwcZiKtk1qxwYC8Df1yD?cluster=devnet) |
| 3 | 정책 권한자가 취소 | 대기 칸 비움 | [cancel_change](https://explorer.solana.com/tx/Uep4PfhWzL5qCbvLB21UHWtHfGoGLbhsAFEBeCG8uGeAxPqy8iJvzYmqVD5xE5a27nyu7T7RXR7u5QwUWKqhFHw?cluster=devnet) |
| 4 | 취소 뒤 적용 시도 | 6008 NoPending | [거부](https://explorer.solana.com/tx/2TAHCZh7LtDzdfKHCUmBTJG2grUynsxsKi4T61KLi9ZfTkKzCK68btZQg967cRL7XgUtcTAKhhreCUs2gySDuAu1?cluster=devnet) |
| 5 | 지불자 주소 등록 요청 | 대기 시각 = 요청 + 124초(개발 모드 탈출 바닥 120초) | [propose_change](https://explorer.solana.com/tx/3aF3c2mD6p3JNdKk6WD5DudMdeejfoPSCnk69VKkcSn5PXYVUNp2cY1bV1XZ8ZyeVt3Twijh82kFsV5WMPCZyRVv?cluster=devnet) |
| 6 | 바로 적용 시도 | 6009 HoldNotElapsed | [거부](https://explorer.solana.com/tx/4ez5QuMGkQUVHFcD3oUrTr2Kx291d46a2pP4bUCPCYHY7MH6zC3U3daWQgXXWwj83zwFUFSrmKFDAWpjppRyZ6aW?cluster=devnet) |
| 7 | 대기 중 지불자에게 0.01 SOL | 사유 12 | [실행](https://explorer.solana.com/tx/4Af9Pfk1P99VvfS5LHTrNvQa6sVwVHCXBqVBX8fjWkPPGjB78EoB16WDG8SCbrkGyvrnTqjLbdbxUGGtPK6zZKL1?cluster=devnet) |
| 8 | 대기 뒤 장부 없이 적용 | 6028 BookMismatch | [거부](https://explorer.solana.com/tx/cQNjNtgAuZGQZkMDE9TcKadxnui73KC5xmdyKREmhokhs6PqDxxgv6uPhHURCTeZrynrK6Mtkh6Vbv8cGbD9x4e?cluster=devnet) |
| 9 | 대기 뒤 장부와 함께 적용(누구나) | 적용. 장부 seen에 (지불자, 시각 0, SEEN_SOL) | [apply_change](https://explorer.solana.com/tx/4uSeEPHBy5TL4Y6GqYtg9YxJh53DBVbkJtF3vAZP6BqemZNYLEyYTj39ijrN9AqD2U3pgLHGbec24g9zumWn4JnJ?cluster=devnet) |
| 10 | 등록된 지불자에게 0.05 SOL | 나감 | [실행](https://explorer.solana.com/tx/4VLfsu1mnzcXohDv7KANoUDL9uQFL4wZcFqWPusKuY4d6mkNDDtAsmaJ9eahMeMEe3xGRaGDe6dfdBG634n3y7Zx?cluster=devnet) |
| 11 | 등록된 지불자에게 0.25 SOL, 증명 붙음 | 나감(증명 기준은 그대로 적용) | [실행](https://explorer.solana.com/tx/i9gWgtZmZBoLDYSRf3dZ7Lp75kx7gv85HmAhEb2kqys3bc8G1AbYPfMzceq2RaajopttPdiJwJFdUmp4NNarj7p?cluster=devnet) |

D1 금고에서도 같은 흐름을 확인했다. 바이낸스형 증명 출금 사유 12 [거부](https://explorer.solana.com/tx/kfJXHJVRXHqghct8RcrTHJSNoJPUzfQFDEFQNaCqjV9qYMQTHuBQiLaxtUAWzrGufwvUacNUdRTTvXvR9DpNay3?cluster=devnet), 대기 뒤 지불자 등록 [적용](https://explorer.solana.com/tx/3JFagBg54c9wqNyvDrDuHjsjQGDdeDJbq9AFgcJPkUoeL2uvu9EWaV8f3SjaDQ1C8qELXX4K8LJrBmVGqxx99nX2?cluster=devnet), 증명 붙은 0.24 SOL 반환 [나감](https://explorer.solana.com/tx/4fmYtgTMYHxVGzRyd3bLaY4qJxgwutTged5vAYKV2qJoQgRw9JCSoAPjjyq7bPtNKng8c6MPaYNMa4TDEjd47raH?cluster=devnet).

### c) 등록 안 된 주소는 금액이 작아도 거부 [사실]

| 어디서 | 무엇을 | 결과 | 거래 |
|---|---|---|---|
| AQvb… | 새 주소 Z로 0.001 SOL(증명 기준 아래) | 사유 12 | [실행](https://explorer.solana.com/tx/4kzpKpkTiGxxbdEQv8S4kmBHBpn2HXHDr23gstU3aZGVkxG8iCW8diX9N9hKk12ddHJQPb9QkKsUQHwoLxFFna3E?cluster=devnet) |
| AQvb… | 이 금고가 지급한 적 없는 지불자로 0.001 SOL | 사유 12 | [실행](https://explorer.solana.com/tx/DRbKCFvB96yQtzgiTEmq3rGX6WnY66tQPhgKdySQuMauAzKEnF6Uh5iP3C1Pa2jMFMKkLtnNqiXwBKHLLL2dfbi?cluster=devnet) |
| 74kJ… | 새 주소 Z로 0.001 SOL | 사유 12 | [실행](https://explorer.solana.com/tx/2SQBMbBjNAea8mKwq6kgSFA2A9zkHRMxZuBaRMdbjrkMj9ZLjMeX1tiqYjaNq386aj3ECgNYXXgsie2K4b22ms7L?cluster=devnet) |
| 74kJ… | 등록 끝난 금고에서 다른 새 주소로 0.001 SOL | 사유 12 | [실행](https://explorer.solana.com/tx/C6Xix7ZWyATT35U58mLMmTTGkjwE1iVXoQxVnoP4oFV7XcxuC2muZqgY81Dr8xVdQGmrVaqpgDLkvTSYwmepmfH?cluster=devnet) |

## 5. 회귀 (레이아웃 3 기존 장면)

업그레이드한 두 프로그램에서 12-12 레이아웃 3 장면을 그대로 다시 돌렸다. 날짜 꼬리표는 `2026-12-13-addrbook`이다. 기존 장면은 새 주소 상한 0.15 SOL 정책이라 이번 규칙 변경(상한 0일 때만 다름)에 걸리지 않아야 한다. [사실] 실패 0줄이다.

| 어디서 | 장면 | 결과 | 보고서 |
|---|---|---|---|
| AQvb… 운영 설정 | 0~12 | 55/55 | `07-live-devnet-prod-2026-12-13-addrbook.md` |
| AQvb… 운영 설정 | 13~21 | 69/69 | `07-live-devnet-prod-extra-2026-12-13-addrbook.md` |
| AQvb… 운영 설정 | 22~24 | 70/70 | `07-live-devnet-prod-modules-2026-12-13-addrbook.md` |
| AQvb… 합계 | 0~24 | **194/194** | 12-12와 같은 수 |
| 74kJ… 개발 모드 | 1~12(탈출 포함) | 75/75 | `07-live-dev-devnet-2026-12-13-addrbook.md` |
| 74kJ… 개발 모드 | 13~21 | 70/70 | `07-live-dev-devnet-extra-2026-12-13-addrbook.md` |
| 74kJ… 개발 모드 | 22~24 | 70/70 | `07-live-dev-devnet-modules-2026-12-13-addrbook.md` |
| 74kJ… 개발 모드 | 25 | 11/11 | `07-live-dev-devnet-exit-demo-2026-12-13-addrbook.md` |

- [사실] 개발 모드 줄 수가 12-12(62, 58, 52, 8)보다 많은 것은 12-12 뒤에 붙은 회수 단계(고객 금고 SOL 반환, 기록 닫기) 줄 때문이다. 장면 자체는 같다.
- [사실] 장면 26~30(권한 교체 등록)은 돌리지 않았다. 지불자가 업그레이드 권한을 가진 대상 프로그램이 필요한데, 12-12에 쓴 7V3c…는 권한이 장면 금고로 넘어가 있다. 새 대상 프로그램을 배포하려면 SOL이 더 든다. 이 장면은 주소록 변경과 닿는 코드가 없다(권한 교체 등록은 따로 만드는 `rotation` PDA 계정을 쓰고, 이번 변경은 설정의 `pending_protocol` 칸과 실행의 새 주소 계산만 바꿨다) [추정: 영향 없음].
- [사실] 지불자 잔액은 업그레이드 뒤 16.957 SOL에서 모든 실행 뒤 14.338 SOL이 됐다. 운영 장면 0~12의 금고는 탈출 대기 중이라 회수하지 않았다(12-12와 같은 방식, 탈출 2단계는 unix 1797220867 = 2026-12-14 13:01 KST 뒤 가능, 24시간 대기라 돌리지 않음). 상태 파일 `.keys/devnet-state-prod.json`은 이 새 금고로 바뀌었고, 이전 것은 7장의 복사본에 있다. AQvb… 주소록 금고 0.26 SOL도 묶여 있다(8장).

## 6. 한계와 토큰 판단

- [사실] 기다리는 항목은 한 번에 하나다. 프로토콜 등록과 주소 등록이 같은 칸을 쓰므로, 하나가 기다리는 동안 다른 하나를 요청하면 6027로 거부된다. 하나씩 차례로 등록해야 한다.
- [사실] seen 고리는 16칸이다. 등록한 주소도 이 고리에 들어간다. 이후 새 주소로 지급(새 주소 상한이 0이 아닐 때)하거나 토큰 지급을 하거나 다른 주소를 등록해 16칸이 넘치면, 가장 오래된 칸부터 밀려난다. 밀려난 등록 주소는 다시 모르는 주소가 되고, 새 주소 상한 0인 금고에서는 다시 등록해야 출금된다(24시간 대기). 밀려난 주소는 gone 고리(48칸)에 지문으로 남아 닮은 주소 검사에만 쓰인다.
- [사실] 새 주소 상한 0인 금고는 새 주소로 지급하지 않으므로, 고리를 채우는 것은 등록과 토큰 지급뿐이다. 등록 주소를 16개 넘게 쓰면 위 한계에 걸린다.
- [사실] 등록은 SOL 출금에만 적용된다. 토큰은 하지 않았다. 지금 토큰은 M-TOKEN 규칙대로, 처음 보는 토큰 계정으로의 이체에 증명을 요구하고 증명이 있으면 통과한다. 그래서 새 주소 상한 0이어도, 증명자가 속아 서명한 토큰 이체는 새 토큰 계정으로 나갈 수 있다. 토큰의 바이낸스형은 여전히 '부분'이다.
- [추정] 토큰까지 하는 비용: decide.rs에서 새 주소 상한 0일 때 처음 보는 토큰 계정을 증명과 관계없이 막는 조건 하나, 등록 적용 때 SEEN_TOKEN 비트를 고를 표시(기존 `ProtocolWire`의 빈 칸 사용, 크기 변화 없음), CLI 옵션 하나, 테스트와 장면. 가드와 규칙 코드는 반나절 이내로 본다. 다만 두 프로그램을 다시 업그레이드하고 회귀를 다시 돌려야 해서, 제출(12-14 12:00) 전 일정에는 위험이 있다. 하지 않은 쪽을 권한다. 토큰 상한(F8, 민트별 상한)이 이미 있어 피해 크기는 그 상한으로 묶인다.
- [사실] 운영 바닥에서 등록 대기는 `max(정책 지연, 탈출 대기, 바닥 86400초)`다. 탈출 대기를 7일로 둔 금고(2xCv…, 717X4Z…)는 등록에도 7일이 걸린다.

## 7. 배포와 되돌리기 [사실]

| 프로그램 | 이전 | 새 배포 | 업그레이드 거래 |
|---|---|---|---|
| AQvb…skSQ(운영 설정, `--features prod-id`) | 슬롯 532183556, 480,960바이트 | 슬롯 532492242, 485,840바이트, programdata 앞 8바이트 sha256 `1bd4ac28b888c4db` | [deploy](https://explorer.solana.com/tx/SrohahsrNUtEVZt5QpeD3mca8EuuVQcKY8NPPQbbbsZan7sBGepwGL7CoB9VFKEPB64yGm9zUf7vTmFYAW3Vy4a?cluster=devnet) |
| 74kJ…KvoX(개발 모드, `--features dev`) | 슬롯 532149827, 481,120바이트 | 슬롯 532492592, 486,000바이트 | [deploy](https://explorer.solana.com/tx/QPZo5jW8Ee17cTuEan96Yid5o2rDXyw1VnWWSwYDfQn4SrHboUE2xfNg9djyTzuCCSRbniKPwqQEbNcpJo7bjTL?cluster=devnet) |

- 되돌리기용 이전 바이너리: `C:\Users\GeonPark\Desktop\kova-deploy-backup-1213\kova_guard-AQvb-slot532183556-before-addrbook.so`, `kova_guard-74kJ-slot532149827-before-addrbook.so`(`solana program dump`, 저장소 밖). 새 바이너리도 같은 폴더에 `-addrbook-new.so`로 두었다.
- programdata는 업그레이드 때 자동으로 늘어났다. 지불자 잔액은 시작 16.988 SOL, 업그레이드 두 번 뒤 16.957 SOL.
- 하니스의 `devnet` 모드가 덮어쓰는 상태 파일은 `.keys` 안에 `devnet-state-prod-before-addrbook-1213.json`, `devnet-state-before-addrbook-1213.json`으로 복사해 두었다(내용은 열지 않음).
- `target/deploy/kova_guard.so`는 기본 빌드(운영 바닥, 기본 ID)로 다시 만들어 두었다.

## 8. 남은 것

- [사실] AQvb… D1 금고(vault 3aapLPZgxPaWXpjgfuwQwZumxDu7hWJQCPLCSsrMZ4xC)에 0.26 SOL이 남아 있다. 새 주소 상한 0이라 지불자에게 돌려줄 수 없고, 지불자 등록이 2026-12-14 12:49 KST에 적용 가능해진다. 그 뒤 누구나 `kova dest 9nvw5wEDbkA7MtWCHjLDd3QfiJ7a7sVd3WdgsfN7emsP --guard-program AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ --keypair <수수료 키> --apply --yes`로 적용하면, 고객 키(`.keys/devnet-customers-prod-devnet-addrbook-2026-12-13.json`)로 돌려받을 수 있다.
- [사실] 74kJ… 1차 실행의 D1 금고에도 0.26 SOL이 남았다(그때는 D1에서 등록을 적용하지 않았다). 등록 대기는 이미 끝나 있어 언제든 적용하고 돌려받을 수 있다. 고객 키는 `.keys/devnet-customers-dev-devnet-addrbook-2026-12-13.json`.
- 덱과 설명서의 바이낸스형 표기를 '거부'로 바꾸는 것은 문서 담당 몫이다. SOL은 '거부', 토큰은 '부분'으로 나눠 적는 것이 사실에 맞다.

## 9. 구조 변경

- 가드 프로그램 두 곳(AQvb…, 74kJ…)을 devnet에서 업그레이드했다. 계정 레이아웃(설정 2,129바이트, 장부 2,400바이트)과 기존 명령의 계정 목록은 그대로다. 명령은 하나도 없애지 않았다.
- `apply_change`는 종류 3(주소 등록)일 때만 장부를 남은 계정으로 더 받는다. 다른 종류의 계정 목록은 같다.
- 새 오류 번호 6027(PendingSlotBusy), 6028(BookMismatch)이 끝에 붙었다. 기존 번호는 바뀌지 않았다.
- 규칙 변경: 새 주소 상한이 0이면 증명이 새 주소 상한을 면제하지 않는다. 상한이 0보다 크면 12-03 결정 그대로다.
- CLI 새 명령 `kova dest`. 하니스 새 모드 `addrbook`, `devnet-addrbook`.
