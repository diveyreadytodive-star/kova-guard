# 밤샘 점검: 문서 주장과 실제 동작 대조, devnet 새 조합 실거래 (2026-12-13, 개발 세션)

- 근거: 본부 전달 12-13 새벽. 사용자 원문 "전체적으로 다시보면서 개발적으로 보완할부분이나 된다했는데 안되는부분같은거 모두 보완 알아서 해놔줘", "실제 테스팅도 다양하게 진행해주고".
- 표시: [사실]은 실행 출력이나 체인에서 확인한 것, [추정]은 확인하지 않은 것.
- 커밋, 메인넷 쓰기, 외부 게시는 하지 않았다. 메인넷은 rent 조회(읽기)만 했다.
- 가드 배포는 바꾸지 않았다. 74kJ…(개발 모드)와 AQvb…(운영 설정) 모두 12-12 배포 그대로다. 가드 버그를 찾지 못해서 다시 배포할 이유가 없었다. 그래서 덱의 194/194, 152/152는 그대로 유효하다.

## 0. 한 줄 결론

- [사실] 문서가 말하는 가드 동작(상한, 증명, 새 주소, 토큰, 탈출과 취소, 정족수, rent 회수)은 devnet 실거래에서 모두 그대로 됐다. 새 조합 장면 A1~A10은 74kJ… 209/209, AQvb… 176/176, 로컬 188/188이다.
- [사실] "된다고 했는데 안 되는 것"은 하나 찾았다. 덱 CLI 화면의 `kova score … --rpc devnet`이 실제로는 오류였다. CLI를 고쳐 이제 된다(6장).
- [사실] 나머지 어긋남은 모두 문서 쪽이다. 옛 숫자나 옛 동작 문장이 남아 있다. 7장(내 문서)과 8장(덱, 대본, 질의응답)에 고칠 문장을 적었다.

## 1. 한 일

1. 주장 뽑기: README_v2, explainer_v2, 연구 15_v2, cli.md, 덱 C 카드형 슬라이드 29장, 대본 _v2, 질의응답, 데모 시나리오에서 동작 주장 227개를 뽑았다(하위 작업). 문서끼리 다른 숫자 21건을 따로 모았다.
2. 새 장면 A1~A10을 하니스에 더했다(`harness/src/audit_1213.rs`, 모드 `audit`, `devnet-audit`). 로컬, 74kJ… 개발 모드, AQvb… 운영 설정 세 곳에서 돌렸다.
3. CLI 명령을 레이아웃 3 운영 설정 AQvb…에서 실거래로 돌렸다. 12-12의 CLI 실측(연구 13)은 빌드 D 때라 레이아웃 3에서는 처음이다.
4. `kova propose --inner`를 2-of-3 임원회 멀티시그로 체인에서 끝까지 돌렸다(이전에는 모의 RPC 테스트만 있었다).
5. 진단 점수, `kova watch --follow`, 오류 경로(vault 주소 입력, 메인넷 거부, 개발 모드 빌드 거부, 바닥 밖 정책 거부)를 확인했다.
6. 테스트 수를 다시 셌다.

## 2. 새 조합 장면 A1~A10 결과 [사실]

보고서: 로컬 `18-audit-local-2026-12-13.md`(188/188), 개발 모드 `18-audit-devnet-dev-74kJ-2026-12-13.md`(209/209), 운영 설정 `18-audit-devnet-prod-AQvb-2026-12-13.md`(176/176). 운영 설정에서는 24시간 대기가 필요한 A7, A10을 건너뛰었다. 로컬 LiteSVM에는 Ed25519 사전 컴파일이 없어 증명 단계(A4, A5 일부)는 devnet에서만 판정했다.

| 장면 | 무엇을 | 결과 (74kJ… / AQvb…) | 대표 거래 (74kJ…) |
|---|---|---|---|
| A1 | 안건 하나에 지급 4건(0.04 SOL씩, 합 0.16)과 3건(0.05 SOL씩, 합 0.15) | 합으로 판정. 0.16은 사유 12로 막히고 한 푼도 안 나감, 0.15(새 주소 상한과 같음)는 나감 / 같음 | [막힘](https://explorer.solana.com/tx/4CGac3DuRiwdv2dgBQ4k3PRf91XckoddtUdVfTuHN5ovgijKmrSBHLQobn8aM9tHdW7nnoJabUukafS69NRwxGHN?cluster=devnet), [통과](https://explorer.solana.com/tx/5joUd6r7D9S7ZM2RGHGVwhRLTDReQgtKFRTmNaWeYCJVuw9YxwSYYcJji8hvhRuPdcNmEuBVdTNCnBzaQGPZrT8c?cluster=devnet) |
| A2 | 바깥 멀티시그 모양 2-of-3, 3-of-5(가드 포함) | 설치 거부 6000(가드 없이 정족수가 차는 모양) / 같음 | [2-of-3 거부](https://explorer.solana.com/tx/5mRjH43sXpq7AyR7zqTRhsNgjDxn7QjY3AP3RszRsUDXJ7jVjjyHfQtva9d5LKMdrAxVTjmTDA6VpQkEYxUTt9F4?cluster=devnet) |
| A2 | 3-of-3, 5-of-5(사람 전부 + 가드) | 설치됨. 한 사람이 빠지면 실행 실패, 모두 승인하면 실행 / 같음 | [한 사람 빠짐](https://explorer.solana.com/tx/6fKeizzU98vEN4grcqoeKmajaUHvbaht46x1wNX1a6HZBktpUWwmMLE4tAmFaF91CixNmQgRqJYQLurrqxE5JZG?cluster=devnet) |
| A3 | 고객 = 안쪽 2-of-3, 3-of-5 멀티시그 vault | 안쪽 정족수로 설치와 지급이 가드를 거쳐 됨. 정족수보다 한 표 적으면 안쪽 실행 실패 / 같음 | [2-of-3에서 1표로 실행 시도](https://explorer.solana.com/tx/5cM4YYmdBc4YxwPjMJsagWvS4zCD8ZefeBnSbnDi5YUFwbrynM1hqWGYYUAuuhrJuZF4cHQdQsWr5Mc4NqDghCDF?cluster=devnet) |
| A4 | SPL Token, Token-2022 TransferChecked, 민트 상한 100개 | 새 토큰 계정은 증명 없으면 사유 25, 증명 붙이면 100개(상한과 같음) 나감, 1단위 더는 사유 33 / 같음 | [SPL 증명 실행](https://explorer.solana.com/tx/4b22en2uhVd9E3UHDRcEcMF8dQr9Qsm5KCjVQQdaiAR1iW9wdCYKTNaQJq4TEXoreo8Hf2ZUy3UdkAHyQbEKZJG4?cluster=devnet), [Token-2022 증명 실행](https://explorer.solana.com/tx/4ZxzPqPRfZkLtsaoewaigKJFuyPnPq2ifvBE6QT97Ttr9mRzrSG7T1Hjhq8QkWhsdTDy2nFqEFeGqrjdGWi7javM?cluster=devnet) |
| A5 | SOL 경계값 | 총액 상한 0.06과 같으면 통과, 1 lamport 넘으면 사유 11. 새 주소 0.15와 같으면 통과, 1 lamport 넘으면 사유 12. 정확히 0.2 SOL은 증명을 요구하지 않고(새 주소 상한 사유 12로 막힘), 0.2 SOL + 1 lamport는 사유 9, 증명 붙이면 새 주소 상한 면제로 나감 / 같음 | [증명으로 통과](https://explorer.solana.com/tx/3igd7r8xdNWTTtYRJpXrsA8SCy3NWBseeUfyephpQjF2ZTpKefF8HHMsvWRCbFm6dX5MKFzoVFPt4dWDPhMLWdfW?cluster=devnet) |
| A6 | 같은 안건 두 번 실행 | 두 번째 실행 실패, 다시 review도 실패. 한 거래에 execute 둘이면 거래 전체가 되돌아가 한 푼도 안 나감 / 같음 | [한 거래에 둘](https://explorer.solana.com/tx/33ePpZ9sfCQfq2NBFigAytjZV6jNdSHrNLRo5zBtRYD7ci3gb2pNw32Bu4s18L7P1AY7kGBco3JXcH5vTNu1MegW?cluster=devnet) |
| A7 | 승인된 지급이 기다리는 동안 설정 변경이 실행됨(만료된 안건) | 설정 변경은 실행, 그 전 지급 안건은 사유 28(stale)로 막힘, 새 지급은 나감 / 건너뜀 | [stale 막힘](https://explorer.solana.com/tx/3jNrx7bP1wt6os7ddyMCtQ7fxoNqDMUktvJwL4tRPzLfsQCmfaxvGJpvpctSe2uxmk8gUWBvXEZWDmsaSdCLFYT2?cluster=devnet) |
| A8 | 다른 금고의 가드 설정, 장부, 가드 PDA를 끼워 넣기 | review 2가지, execute 3가지 모두 실패, 제 계정으로는 한 번 실행, 다른 금고는 그대로 / 같음 | [설정 바꿔 끼움](https://explorer.solana.com/tx/2Xtqt7FbmZD7SE4F5ShyfNifWbvcWk3PMBx4WJnZ8WTSB28vdA46EHPdk498thoM4jHujgDJpN6F62Bu8s8hvrNy?cluster=devnet) |
| A9 | 수수료 지불자를 낯선 키로 | 낯선 키가 수수료와 기록 rent를 내고 review, execute 모두 됨. 서명하지 않은 rent 지불자를 적으면 거부 / 같음 | [낯선 키 실행](https://explorer.solana.com/tx/2eJhroNyUfTS24EGMwuVi9dEdmqEASYjndmP1ZiAWKZNCTYhx7ze1ikVHcKdZYF9u8odBYZCYHjbZNZhUhjM9vwM?cluster=devnet) |
| A10 | 탈출 요청, 취소, 대기 뒤 탈출 시도, 다시 요청, 낯선 키가 탈출 | 취소한 요청으로는 6011, 새 요청은 바로 6011, 대기 뒤 낯선 키가 탈출 완료(고객 1-of-1) / 건너뜀 | [취소 뒤 시도](https://explorer.solana.com/tx/2FFfKVWgAEyzM5aJWei5X6iAkeTjFanjQnPTbgXKq8MX29ZfQmMmxdT7KiKHL9T5pL8jNnw1DPpiSZrXHxjaHe6c?cluster=devnet), [낯선 키 탈출](https://explorer.solana.com/tx/5AnqWZt95zdwnnsUyyn7AgEdiRQy93C8Rs8h5Di6bhJB2K7HDKdZoS9EmPGYDpDEc4UeiCwgDtxB3167UuEtZUeG?cluster=devnet) |

AQvb… 대표 거래: [A4 SPL 증명 실행](https://explorer.solana.com/tx/23J944gtjTqjiTe6NjGxh8P26wuY62Nn5j5obcTJCdovzYmUc4AxQEGbF6T6Lgz85MyZGzDvXPDSeVyV2VMpBzCA?cluster=devnet), [A5 증명으로 통과](https://explorer.solana.com/tx/vPYrw1vaD5X4dfzGkTtU4yTrECrxiVzXviy3MVJUBLr3pKx2u7w4R9tG8Z2nFJhs3A47iYJFT8N5fKzQ9zWYwfH?cluster=devnet), [A8 설정 바꿔 끼움](https://explorer.solana.com/tx/4Zukf1RAvHybaWKdKqk59JZEUMXcc4xoKmXRomQMKf6UjGs4FPxP2z5xThyCukVv7oAKikH4qw6wVWhNSrfTLwwY?cluster=devnet), [A9 낯선 키 실행](https://explorer.solana.com/tx/3QtyTHUzCtkfFxx6XeoVJ9TnYiPsNWap3FCGEH9H5NV2QzbZQJWv3AtuN2BxTrHSqBm6sx4Tvbh8X47aQVNL7VL5?cluster=devnet), [A2 5-of-5 설치](https://explorer.solana.com/tx/2sirqNfUJjpTs4mfvNVh5FwsH8QGN8P1kxdkQjTG5ZXtA4x9PASJB2k5peTmFUn3L6Q7aqWxqRqkBqTbwTKhG1Bj?cluster=devnet).

## 3. CLI 실측, 레이아웃 3 운영 설정 AQvb… [사실]

- 고객 키 `CXES…2mQA`(이번에 만든 시험 키, `.keys/audit-cli-customer-1213.json`), 정책 권한자 `4F33…LBL8`(고객과 다른 키), 증명자 `hZG4…timk`. 정책: 지연 60초, 탈출 대기 86400초, 증명 기준 0.2, 상한 0.5 SOL / 3600초, 새 주소 상한 0.15 SOL.
- 멀티시그 `4ZFqyu31gpEayX3tMH3qxDagWQ6ug2CKcWBJby4fo1Py`, 금고 `Hsy1ehpGECyxN22u7wPvLjjbvhHy1HoFV1uV7ViLD4Cx`, 가드 설정 `DnFFCGeUWQrQ7YfiakJnAUr95KhwnFokVwdE3MjLdcC5`.

| 명령 | 결과 | 거래 |
|---|---|---|
| `kova install … --fund 0.2 --yes` | 멀티시그 생성(rent 0.000839 SOL), 가드 initialize(rent 0.012321 SOL = 설정 2,129바이트 + 장부 2,400바이트). 바로 이어 나온 `kova score` 100/100, 가드 설치 "설치돼 있음" | [생성](https://explorer.solana.com/tx/3hP2fXbxKYw9DBCtcyvS6cHvgJYon19BGVsbgqoB7qthEquFYBmhSNDeLTYDVkG5LLjgKDErkUJzV8oUJVD3fAtb?cluster=devnet), [initialize](https://explorer.solana.com/tx/4BKBtN7nEpyfASUhA7EDf9B5W1Xj5RQupeJuSTmgoc7GPsrtexpYzSoVScCuZgfuLAb2msR2TnhM38gYWc2jWApV?cluster=devnet) |
| `propose --to <지불자> --sol 0.01`, `crank` | review Allow, execute 성공 | [review](https://explorer.solana.com/tx/47FEKDg9EjjbhNz2sii7rP2zjSzEoEVDu1zPwHTynp9ES8VwCxHiGDfr8BH215j6Wuh1wgjDt6m8ChJqDdXchKnZ?cluster=devnet), [execute](https://explorer.solana.com/tx/TBx1okAeRwf1DKdfdBd9nhGUbMbznWiBNpiSjzVxDCYkQd4Cm1ZudhKbGv1Uneo37xa2cdAq57dqzAcKtd1Tpzn?cluster=devnet) |
| `propose --to <새 주소> --sol 0.16`, `crank` | review Allow, execute는 모의 실행에서 사유 12라 보내지 않음(문서대로) | [review](https://explorer.solana.com/tx/2ZhEvgGNoDcfsdvobRPjzMqeohKAL6nB6aaBAWt1GsdUyZjcBGeF7Ma639TLGBjRPpY5Zh2VYCG8Uox5EFvowvhQ?cluster=devnet) |
| `crank --send-blocked` | 체인에 막힘 기록, 사유 12 | [execute 막힘](https://explorer.solana.com/tx/5i5JtKrmiJ7FzcXAmhQWrFJXL6tciPNRnidTXvEkCwZxv3ZaowvoSKYj6fgx7wvmVcQL6dFQ4GnQuT2kES1wbJUK?cluster=devnet) |
| `propose --add-member <키> --perms ive`, `crank` | Reject, 사유 15 | [review](https://explorer.solana.com/tx/3n7uaKEK2kU9MRzyogMFL9yN56rYcxftoMZShTh4EWvZNGAzJgBQ5VxE89iR3b7N7afCCap2a7vJbUB19CoX4E2e?cluster=devnet) |
| `propose --add-member <키> --perms i`, `crank` 두 번 | Hold(사유 1, hold_until = review + 86400초). 두 번째 crank는 남은 초만 알리고 보내지 않음 | [review](https://explorer.solana.com/tx/2NUA7Wshd52ZAshUrj7GWvYQ2mH4D6ynvRdEi6K8iAzXTwATrVdEG6gZLkjef368KePEG3tLcNHJSGH8JHfRhNYN?cluster=devnet) |
| `watch --json`, `watch`, `watch --follow --rounds 2` | 실행 대기 #2(마지막 막힘 사유 12와 시각), Hold #5(남은 초), 종료 코드 3. `--follow`는 첫 상태만 찍고 바뀐 것이 없으면 조용히 끝남 | 읽기만 |
| `propose --inner <임원회 2-of-3> --keypair <임원 1>` | 임원회 안건 #2(임원 1 승인) 생성. 하니스로 임원 2 승인과 임원회 실행을 한 뒤 바깥 #1이 생겼고 `crank`가 review, execute 성공 | [임원회 안건](https://explorer.solana.com/tx/3QWF2oWXNrGXPk8TXvL161D7iPwZ3ZoZS7RvAmuKXg1hdTjAtG7R2Tft6cUpCdeXHS5HhpP1ZgspHo2gtrLM8Fzo?cluster=devnet), [바깥 execute](https://explorer.solana.com/tx/5WgGGtLrweCnp2BuH99aTPKGdsvEHihifCKj3BHhzLETRzYwf7kFyJnjurjRvRfzqoQ33gJvZwn8GAuWw4yhuNy7?cluster=devnet) |
| 오류 경로 | vault 주소로 score: 안내와 종료 1. 메인넷 RPC로 propose: 거부. 74kJ…(개발 모드 빌드)에 `KOVA_DEV` 없이 install: 거부. 탈출 대기 3600초 install: RPC 전에 거부 | 보내지 않음 |

- 임원회 설정은 하니스 모드 `devnet-cli-inner`(설정과 마무리 두 단계)로 했다. 임원회 `ASZTgv5q8T9jaJKeNA5Xxm2954MG8bpHjxmgJCyPKx6R`, 바깥 `GeT87T6nrmCu8zh3bT7yt2nKk4F9CtXAMHWAQog64Faf`. 임원회 안건을 승인하고 실행하는 CLI 명령은 없다(문서대로, Squads 앱 몫).

## 4. 주장별 분류

분류: 확인됨 = 이번에 실제로 돌려 문서와 같음, 고침 = 안 됐고 코드를 고침, 문서 수정 필요 = 동작은 맞고 문장이나 숫자가 옛것, 못 함 = 이번에 확인하지 못함.

| 주장 | 분류 | 근거 |
|---|---|---|
| 상한(M-CAP)은 모든 지급의 합으로, 경계값과 같으면 통과하고 넘으면 막는다 | 확인됨 | A1, A5 |
| 증명(M-PROOF)은 기준을 넘는 금액에만 필요하고, 증명이 있으면 새 주소 상한을 면제한다 | 확인됨 | A5 |
| 새 주소 상한(0.15 SOL / 시간창) | 확인됨 | A1, A5, CLI 0.16 |
| 토큰 상한과 새 토큰 계정 증명(SPL, Token-2022) | 확인됨 | A4 |
| 닮은 주소 탐지(8글자 중 6글자) | 확인됨(12-12 기록), 문서 일부 수정 필요 | F13 74kJ… 12-12. explainer_v2 본문과 덱 modules.html은 옛 기준(앞뒤 4글자) |
| 가드 없이 정족수가 차는 멀티시그에는 설치 거부 | 확인됨 | A2 |
| 고객이 안쪽 멀티시그(임원회)여도 된다 | 확인됨 | A3, CLI `--inner` |
| 실행은 누구나(수수료 지불자 무관) | 확인됨 | A9, CLI crank |
| 같은 안건은 한 번만 실행 | 확인됨 | A6 |
| 설정 변경 뒤 옛 안건은 실행 안 됨(stale) | 확인됨 | A7 |
| 다른 금고의 가드 계정으로 바꿔 끼울 수 없음 | 확인됨 | A8 |
| 탈출: 고객 요청, 대기, 누구나 완료. 취소한 요청은 못 씀 | 확인됨 | A10, 12-13 영상용 실행 75/75(발표 세션, `07-live-dev-devnet-2026-12-13-video.md`) |
| 정책 완화 대기와 Delay 모드 | 확인됨(12-12, 12-13 영상용 실행 장면 10) | 운영 설정 eta는 장면 10, 20에서 요청 + 86397초 |
| close_record, close_config로 rent 회수 | 확인됨 | 회수 단계: 74kJ… 기록 17개 13,220,050 lamports, 설정과 장부 12,321,375 lamports. AQvb… 기록 14개 10,887,100 lamports |
| `kova install`, `propose`, `crank`, `crank --send-blocked`, `--dry-run` | 확인됨(레이아웃 3에서 처음) | 3장 |
| `kova watch`, `--json`, `--follow`, 종료 코드 3 | 확인됨 | 3장. 웹훅은 12-12 기록 17 |
| `kova score` 점수 계산과 설치 판정, 종료 코드 0/1 | 확인됨 | 지금 코드는 등급별 감점(치명 40, 높음 20, 중간 10)과 치명 상한 39점이다. 문서와 덱의 가중치 표는 옛것 |
| 설치된 가드에는 S-TL0 감점 없음 | 확인됨, 덱 화면 수정 필요 | `ChRw…49cG` 지금 100/100, S-TL0 "가드가 막음". 덱 cli.html은 80/100과 S-TL0 감점을 보여 줌 |
| `kova score … --rpc devnet` (덱 cli.html) | 고침 | 오류(Bad URL)였다. 6장 |
| 설치 비용 약 0.006 SOL | 문서 수정 필요 | 레이아웃 3은 약 0.0132 SOL(멀티시그 0.000839 + 설정 0.005812 + 장부 0.006510). 메인넷 rent도 같다(읽기 조회) |
| 검토 기록 보증금은 돌려받을 수 없다(질의응답) | 문서 수정 필요 | 0.000778 SOL(174바이트), 안건이 끝나면 누구나 close_record로 돌려줌 |
| 정책 권한자는 바꿀 수 없다(explainer_v2 8.5절, 9장) | 문서 수정 필요 | `propose_change`(CHANGE_AUTHORITY)로 완화 대기 뒤 교체 |
| `cancel_exit`는 정책 권한자가 부른다(대본_v2) | 문서 수정 필요 | 고객 멤버가 부른다(A10) |
| 가드 제거 설정 안건은 사유 13으로 막힌다(cli.md 표) | 문서 수정 필요 | 일반 review가 표를 던지지 않음(UseExitPath 6013), 탈출 경로만 |
| 바깥 time_lock이 0보다 크면 탈출이 늦어진다(질의응답) | 문서 수정 필요 | 설치 거부(6020), 올리는 안건 거부(사유 30). 탈출은 0을 전제로 한 번에 실행 |
| 장면 9의 1시간을 로컬에서 실제로 기다렸다(대본_v2:174) | 문서 수정 필요 | 로컬은 시계를 앞으로 돌렸다 |
| 테스트 수: 규칙 45(README_v2, explainer_v2) 또는 55(15_v2), CLI 39 또는 54 | 문서 수정 필요 | 지금 규칙 61, CLI 55(2 + 40 + 13, 이번에 1개 더함). 규칙 테스트 증가분은 다른 세션의 점수 체계 v2 작업으로 보임 [추정] |
| 웹 진단 화면(진단 점수, 설치 판정, 지갑 설치) | 못 함 | web/는 Codex, web-install/은 지갑 세션 담당이라 손대지 않았다. 9장 목록 |
| 24시간 실제 탈출(운영 설정, 레이아웃 3) | 못 함 | 사용자 결정으로 하지 않음. 빌드 D 12-07 기록 6/6만 있음 |
| 사건 수치, 사업 숫자(Kiln, Drift, Binance, 시장 규모) | 못 함 | 개발 점검 범위 밖. 하위 작업이 "근거 미확인"으로 표시한 것만 8장에 적음 |

## 5. 찾은 개발 보완점

1. (고침) `--rpc devnet`이 안 됐다. 6장.
2. (남김) `kova crank --dry-run`은 막힐 execute도 "execute 할 차례"로만 보인다. 키 없이 돌기 때문에 모의 실행을 하지 않는다. 키를 주고 돌리는 crank는 "사유 12, 보내지 않음"을 알려 주므로 판단은 맞다. 모의 실행용 수수료 지불자를 금고 주소로 잡으면 고칠 수 있다 [추정]. 위험이 없어 손대지 않았다.
3. (남김) 멤버 추가 같은 설정 안건의 Hold 사유가 "사유 1 AuthChange"로 나온다. 코드(`config.rs`)가 멤버 변경을 권한 변경으로 묶어서다. 동작은 맞고 표시만 사람에게 헷갈린다. CLI와 watch에서 설정 안건이면 "멤버, 권한 변경"으로 보여 주는 안이 있다.
4. (관찰) CLI `ops` 테스트가 하니스 빌드와 동시에 돌 때 한 번 실패했고, 따로 6번 다시 돌리니 모두 통과했다. 모의 RPC 시간 의존으로 보인다 [추정].
5. (관찰) `crates/kova_rules/src/scorer.rs`가 12-13 01:45에 다른 세션에서 바뀌었다("Score system v2 (12-13)"). 감점이 규칙별 값에서 등급별 값으로 바뀌어, 같은 멀티시그 점수가 달라진다. 예: 단일 키 업그레이드 권한 하나만 있는 `Asfm…d68W`는 옛 빌드 90점, 지금 코드 80점(S-UPG-KEY 중간 10 → 높음 20) [사실: 옛 빌드 출력과 지금 `kova rules`]. 덱과 문서 점수 숫자를 갱신할 때 이 변경을 기준으로 해야 한다.

## 6. 고친 코드 [사실]

- `cli/src/rpc.rs`: `Rpc::new`가 `devnet`, `testnet`, `mainnet`, `mainnet-beta`를 공개 RPC 주소로 바꾼다. score, watch, install, propose, crank 모두 같은 함수를 쓴다. 단위 테스트 `cluster_names_stand_for_the_public_rpc`를 더했다.
- `cli/src/main.rs`: 도움말의 `--rpc` 설명에 "devnet / mainnet 이름도 됨"을 더했다.
- 확인: `kova score ChRw…49cG --rpc devnet`과 `kova score 4ZFq…o1Py --rpc devnet`이 devnet을 읽는다. CLI 테스트 2 + 40 + 13 통과.
- 하니스: `harness/src/audit_1213.rs`(장면 A1~A10, CLI `--inner` 준비와 마무리), `harness/src/attacks_v1v2.rs`에 모듈 한 줄, `harness/src/bin/live.rs`에 모드 `audit`, `devnet-audit`, `devnet-cli-inner`.
- 가드 온체인 코드, 규칙 크레이트, web/, cli/src/web.rs, web-install/은 바꾸지 않았다.

## 7. 내 문서에서 고칠 문장 (README_v2, explainer_v2, 15_v2, cli.md)

완성 문서라 덮어쓰지 않았다. 다음 판을 만들 때 아래대로 바꾸는 안이다.

| 문서:줄 | 지금 | 바꿀 안 |
|---|---|---|
| README_v2:60, explainer_v2:119 | 규칙 테스트 45개 | 규칙 테스트 61개(12-13) |
| README_v2:61, cli.md:40 | CLI 테스트 39개 | CLI 테스트 55개(단위 2, cli 40, ops 13) |
| cli.md:173 | 지금 코드의 레이아웃(133바이트) | 지금 코드의 레이아웃(174바이트, 레이아웃 3) |
| cli.md:99, 가중치 표 | 규칙별 가중치(S-SPEND 30, S-NONCE-EXT 25, S-HOT-NOPROOF 25, S-UPG-KEY 10) | 등급별 감점(치명 40, 높음 20, 중간 10), 치명이 있으면 최대 39점(점수 체계 v2, 12-13) |
| cli.md:364 표 | 가드 제거 설정 안건: 승인 뒤 탈출 대기만큼 실행 차단(사유 13) | 일반 review가 표를 던지지 않음(UseExitPath 6013). 가드 제거는 탈출 경로로만 |
| explainer_v2:185, :200 | 앞뒤 4글자가 모두 같은 주소 | 보여 주는 8글자(앞 4, 뒤 4) 중 같은 자리 6글자 이상이 같은 주소(F13) |
| explainer_v2:237 | 데모 정책 최소 time_lock 60초 | `Policy::demo()`에 `min_time_lock` 60이 남아 있으나 쓰지 않는다. 설치는 time_lock 0을 요구한다 |
| explainer_v2:244 | 최소값 미만 time_lock → 거부 | time_lock을 올리는 설정 안건 → 거부(사유 30) |
| explainer_v2 8.5절, 9장(:657, :663, :709) | 정책 권한자를 바꾸는 명령은 없다 | `propose_change`로 정책 완화 대기(탈출 대기 이상) 뒤 교체 |
| 15_v2:147 | 확장 약 0.54 SOL, 버퍼 약 3.35 SOL (추정) | 같은 절의 실측(확장 약 0.20 SOL, 버퍼 1.239 SOL 임시)만 남기거나 "추정, 실측은 아래" 표시 |
| README_v2 실행 기록 표 | 12-13 기록 없음 | 18-audit 세 보고서, 18-overnight-audit, 영상용 실행 `07-live-dev-devnet-2026-12-13-video.md`(75/75) |

## 8. 덱, 대본, 질의응답에서 바뀌어야 할 것

발표 세션 담당 파일이라 고치지 않았다.

### 8.1 숫자

| 위치 | 지금 | 바꿀 값 | 근거 |
|---|---|---|---|
| 덱 cli.html 화면 | `kova score ChRw…49cG --rpc devnet` → 80/100, [높음] S-TL0 | 100/100 등급 A, S-TL0 "가드가 막음" (명령줄은 이제 그대로 됨) | 지금 코드 실행 [사실] |
| 덱 install.html, 질의응답:20, :90, :273 | 설치 약 0.006 SOL(가드 설정 0.005073) | 약 0.013 SOL(멀티시그 0.0008 + 설정 0.0058 + 장부 0.0065), 탈출 뒤 설정과 장부 rent는 돌려받음 | CLI install 실측, 메인넷 rent 조회 같은 값 [사실] |
| 질의응답:90, :93, :273 | 검토 기록 안건마다 0.000672 SOL, 돌려받는 명령 없음 | 0.000778 SOL(174바이트), 안건이 끝나면 close_record로 돌려받음 | 15_v2, 이번 회수 [사실] |
| 덱 numbers.html | 요청 + 86397초 장면 10과 21 | 장면 10과 20 | AQvb… _v2 보고서 [사실] |
| 덱 cli.html 메모 | 12-12 CLI 기록 "운영 설정 빌드 AQvb…" | 12-12 기록은 빌드 D 때. 레이아웃 3에서는 12-13에 다시 돌림(이 문서 3장) | 연구 13 머리말 [사실] |
| 점수가 나오는 모든 화면 | 옛 가중치로 낸 점수 | 점수 체계 v2로 다시 내야 함(같은 멀티시그도 점수가 달라질 수 있음) | 5장 5번 |
| 덱 194/194, 152/152 | 그대로 | 바꿀 것 없음. AQvb…는 다시 배포하지 않았다 | |

### 8.2 문장

| 위치 | 지금 | 바꿀 안 |
|---|---|---|
| 대본_v2:104 | `cancel_exit`는 정책 권한자 | 고객 멤버가 탈출 요청을 거둔다 |
| 대본_v2:174 | 로컬에서 실제 1시간을 기다려 확인 | 로컬은 시계를 1시간 앞으로 돌려 확인, devnet 개발 모드는 5분 창으로 실제 대기 |
| 질의응답:76, :146 | 바깥 time_lock이 0보다 크면 그만큼 늦어짐 | 가드는 time_lock 0일 때만 설치되고, 올리는 안건은 거부한다(사유 30). 탈출은 승인과 실행을 한 번에 하므로 0이 전제 |
| 질의응답:17, :107 | 고객 지갑 서명 설치 화면은 아직 없음 | 지갑 세션의 web-install devnet 기록과 맞춰 고칠 것(그 기록은 이 세션에서 확인하지 않음) |
| 덱 modules.html | 닮은 주소 = 앞뒤 4글자 같음 | 8글자 중 같은 자리 6글자 이상 |
| 덱 scope.html, 질의응답:226 | 닮은 주소 "탐지(부분)" | README_v2는 M-LOOKALIKE 차단 모듈로 씀. 어느 쪽으로 말할지 정해 통일 |

## 9. web/ (Codex)와 web-install/ (지갑 세션)에 넘길 목록

손대지 않았다. 확인할 것만 적는다.

1. 점수 체계 v2(등급별 감점, 치명 상한 39점)가 `web/kova.wasm`에 들어갔는지. 들어가지 않았으면 웹과 CLI 점수가 다르다 [추정].
2. 웹 설치 화면의 비용 문구가 레이아웃 3 기준(약 0.013 SOL)인지.
3. 웹이 `--rpc devnet` 같은 이름 입력을 받는다면 CLI와 같은 규칙(devnet, mainnet)으로 맞출지.

## 10. SOL [사실]

- 지불자 `4VG6…aP9T`: 밤 작업 시작 무렵 17.789 SOL(발표 세션 영상용 실행 회수 뒤 알림) → 16.972 SOL(CLI 시험 키 회수 전, 12-13 02시 무렵). CLI 시험 키 두 개의 잔액 0.0239, 0.0164 SOL은 지불자로 돌려보냈다.
- 비용 대부분은 돌려받을 수 없는 rent다. 장면마다 새 금고를 설치해 설정과 장부(0.0123 SOL)가 탈출 전까지 묶이고, Squads 안건과 거래 계정 rent(안건마다 약 0.0019 SOL)는 가드가 돌려줄 수 없다.
- 회수: 각 실행 끝에 기억해 둔 고객 키로 금고 SOL을 지불자에게 돌려받고(가드 경로, 새 주소 상한 안), 끝난 기록과 탈출한 설정을 닫았다. 74kJ… 실행: 기록 17개와 설정 1개. AQvb… 실행: 기록 14개, 회수 단계 지불자 +0.198 SOL.
- CLI 금고 `Hsy1…LD4Cx`의 남은 0.06 SOL은 지불자에게 처음 지급한 뒤 시간창(3600초)이 지나 지불자가 "아는 주소"가 된 다음 한 번에 돌려받았다(안건 #6, [execute](https://explorer.solana.com/tx/1xQnFimRpCn9aFk8X1tc28KeBh6egF4qY7r4jDwYgNyjHw1D8nKqcFerJcK8N39Mk4ti7GApJbmPxTV5ckzAKqD?cluster=devnet)). 운영 설정에서 "새 주소는 한 시간창 뒤 아는 주소가 된다"(F7, V1 M7(a))를 실거래로 본 셈이다. 그 뒤 CLI 고객 키 잔액도 지불자로 돌려보냈다.
- 지불자 잔액은 모든 회수 뒤 12-13 02:58 무렵 17.070 SOL이다(밤 작업 시작 무렵 17.789 SOL, 순비용 약 0.72 SOL. 같은 시각 다른 세션이 쓴 몫이 섞였을 수 있다 [추정]).
- 남은 것: 임원회 시험 바깥 금고 0.01 SOL과 임원회 vault의 rent 남은 돈, A1 금고 0.01 SOL(새 주소 상한에 걸림), 각 실행에서 상한 때문에 돌려받지 못한 금고 잔액. 합 약 0.1 SOL 아래 [추정].
- 74kJ… 실행의 회수 단계에서 지불자 잔액이 0.1 SOL 줄어든 것으로 찍혔다. 같은 시각 다른 세션이 같은 지불자를 쓴 것으로 보인다 [추정]. 금고별 회수 거래는 모두 성공했다.
- 고객 키는 `.keys/devnet-customers-dev-devnet-audit-2026-12-13.json`, `.keys/devnet-customers-prod-devnet-audit-2026-12-13.json`, CLI 시험 키는 `.keys/audit-cli-*-1213.json`에 있다(내용 출력 안 함).

## 11. 구조 변경

- 가드 구조, 온체인 코드, 배포: 바뀐 것 없음.
- CLI: `--rpc`가 클러스터 이름을 받는다(동작 추가, 기존 URL 입력은 그대로).
- 하니스: 장면 모듈 하나와 모드 셋 추가.

## 12. 덧붙임 (12-13 새벽, 본부 요청): `kova watch` 가드 자동 찾기, 옛 형식 가드 판정을 웹과 맞춤

요청: 점수 세션이 `kova score`와 진단 웹에 가드 자동 찾기(AQvb… 운영 설정 먼저, 다음 74kJ… 개발 모드)를 넣은 뒤, 본부가 남은 두 가지를 이 세션에 맡겼다. install, propose, crank의 기본값은 바꾸지 않았다(아침에 사용자가 정함). scorer.rs와 web/은 손대지 않았고, 고치기 전에 점수 세션에 알렸다.

### 바꾼 것 [사실]

1. `kova watch`: `--guard-program`이 없으면 score와 같은 함수(`pick_guard`)로 멤버 중 알려진 가드를 찾는다. 찾은 가드는 표준 오류에 "가드 프로그램 AQvb…skSQ (운영 설정, 자동 확인)"처럼 찍고, `--json`에는 `guard_program`, `guard_program_kind`, `guard_program_source`를 더한다(기존 키는 그대로). 둘 다 멤버에 없으면 "알려진 가드 둘(…)을 확인했고 이 멀티시그 멤버에 없어요"로 종료 1.
2. `cli/src/collect.rs` 가드 판정을 웹(`web/kova.js`)과 같은 순서로 바꿨다.
   - 설정 계정 소유자가 가드 프로그램이 아니면: 확인 실패(이전에는 "설정 없음"으로 보였다).
   - 설정이 2,129바이트(레이아웃 3)가 아니면: 가드 상태 unknown, 확인 범위 "가드"를 "못 봄"으로, "빌드 D의 가드예요(설정 1842바이트, 지금 형식은 2129바이트). 보호 범위 확인 불가". 점수에서는 가드를 확인하지 못한 것으로 쳐서 S-TL0, S-NOGUARD 감점이 남는다(웹과 같음).
   - 2,129바이트면 판별자와 멀티시그 바이트, 장부 계정(2,400바이트, 판별자, 소유자)까지 확인해야 "설치됨".
3. `kova score` 출력: 옛 형식이면 가드 줄이 "이전 버전 가드예요(빌드 D). 보호 범위를 확인할 수 없어요"(웹 문구와 같은 뜻). JSON에 `guard_layout`("레이아웃 3", "빌드 D", "다른 빌드", 없으면 null)을 더했다. 점수 계산은 바꾸지 않았다.
4. 테스트: watch 모의 멀티시그에 가드 서명자를 멤버로 넣었다(실제 설치 모양). score 모의 체인에 장부 계정을 더했다. 새 테스트 3개(watch가 운영 가드를 찾음, 빌드 D 설정을 웹처럼 60점으로 판정, 장부 없음과 소유자 다름은 실패). CLI 테스트 2 + 46 + 13 = 61개, 규칙 테스트 61개 모두 통과.
5. `target/release/kova.exe`를 새로 빌드했다(12-13 03:23).

### 세 금고 확인 (devnet, 새 kova.exe, 옵션 없이) [사실]

원문: `18-cli-guard-pick-check-2026-12-13.txt`. 웹은 같은 kova.exe의 `kova web`(로컬, 가드 칸 비움, devnet RPC)으로 읽었다.

| 금고 | 고른 가드 | CLI score | 로컬 웹 | CLI watch |
|---|---|---|---|---|
| `2xCv…woUp` | AQvb… 운영 설정 | 100 A, 설치됨, 레이아웃 3. 감점 0, 통과 6, 가드가 막음 3, 확인 못 함 3. 종료 0 | 100 A, 같은 개수 | 종료 0(대기 안건 없음). 이전에는 옵션 없이 종료 1 |
| `ChRw…49cG` | 74kJ… 개발 모드 | 60 C, "이전 버전 가드예요(빌드 D)". 감점 2, 통과 5, 막음 0, 확인 못 함 5. 종료 2 | 60 C, "이전 버전 가드입니다", 같은 개수 | 종료 1, "12-12 이전 빌드(빌드 D 이하, 1842바이트)의 레이아웃" 안내 |
| `Asfm…d68W` | AQvb… 운영 설정 | 40 D, "이전 버전 가드예요(빌드 D)". 감점 3(S-TL0, S-NOGUARD, S-UPG-KEY), 통과 4, 막음 0, 확인 못 함 5. 종료 2 | 40 D, 같은 개수 | 종료 1, 같은 안내 |

- `Asfm…d68W`는 AQvb… 프로그램의 가드지만 설정이 1,842바이트다. AQvb…가 레이아웃 3으로 올라가기 전(빌드 D 때)에 설치된 금고다 [사실: 크기]. 그래서 "AQvb… = 레이아웃 3"이 계정마다 성립하지는 않는다. 덱이나 문서에서 레이아웃 3 근거로 쓸 금고는 설정 크기 2,129바이트를 확인한 것(`2xCv…woUp`, `717X…MYTJG`, `G8kv…6HARp`)만 쓴다.
- 기록 18의 4장과 8.1의 "ChRw…49cG 지금 100/100" 문장은 이 변경 전 CLI 기준이다. 지금 CLI와 웹 모두 60 C다. 덱 28쪽은 ChRw 대신 레이아웃 3 금고로 바꾸는 쪽이 맞다.
