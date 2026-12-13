# 12-12 `kova watch --follow` 웹훅 devnet 실측 (74kJ… 레이아웃 3 개발 모드)

[사실] 12-12에 devnet에서 CLI만으로 설치, 안건, 크랭크를 돌리는 동안 `kova watch --follow`를 켜 두고, 이 PC의 127.0.0.1:8787에 띄운 수신기로 웹훅을 받았다. 수신기는 받은 POST를 시각과 함께 파일에 적기만 한다.

## 명령

```bash
kova install --keypair <devnet 지불자 키 파일> --guard-program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX \
  --attester <지불자> --policy-authority <지불자> --proof-threshold 0.1 --cap 0.1 --new-dest-cap 0.01 --fund 0.03 --yes
kova watch 8KmJev8MffvXuGU2fGXsaYMUMYCZByzspooeoRvHD7SF --rpc https://api.devnet.solana.com \
  --follow --interval 5 --webhook http://127.0.0.1:8787/kova --rounds 48
kova propose 8KmJ… --keypair <지불자 키 파일> --to <새 주소> --sol 0.02 --yes
kova crank 8KmJ… --guard-program 74kJ… --keypair <지불자 키 파일>                 # review
kova crank 8KmJ… --guard-program 74kJ… --keypair <지불자 키 파일> --send-blocked  # execute (막힘)
```

## 거래

| 단계 | 결과 | 거래 |
|---|---|---|
| 멀티시그 생성과 금고 입금 0.03 SOL | 성공 | [tx](https://explorer.solana.com/tx/8Km2sY6Lj1kQnAMzACgkaXLPiJG4D1fuE8V5x84jTFfqDAjp89R6Q9TEW8XQyYoT7Vj9Mymt8okgAWRqyurWmpM?cluster=devnet) |
| 가드 initialize | 성공 | [tx](https://explorer.solana.com/tx/hAtR8TCm6nqpeRHjEfKtXNyrfyDKJpLqi9bLJqD18SAQcKE4ZnkQWDxTPFATKeuV1tYGEHPz59xeCmALyh6esQk?cluster=devnet) |
| #1 안건 생성과 고객 승인 (새 주소로 0.02 SOL) | 성공 | [tx](https://explorer.solana.com/tx/5ScbCRuopuA7t2FVy6gLBp7gLS6ZJ4iR7eKUbcj4abH4qii2b6ff4tmJKMb3tKd9WSNbbddmAiXME82XTxf8JgTC?cluster=devnet) |
| #1 가드 review | Approved | [tx](https://explorer.solana.com/tx/3dxjaJq6sV54mkeFwSSCvxNo1U6egNw3Z5ZWkR98DPCPgC2rByaskfHJyEJY2Mg17xUh5hiny7r3X6DiKNPXq3LP?cluster=devnet) |
| #1 가드 execute | 막힘, 사유 12 NewDestCapExceeded (새 주소 상한 0.01 SOL) | [tx](https://explorer.solana.com/tx/5VDPxLEEFE6CTJkn61pKd4fNBXEd9YUSSwW7XqdyyQ5GguboPYg8c6DmLWN2oYYeA25QwpFLSBjagnHUdTRzjayU?cluster=devnet) |

## 받은 웹훅

[사실] 수신기는 POST 3건을 받았다. 모두 `Content-Type: application/json`이고, watch는 세 번 다 "웹훅 보냄 (200)"을 출력했다. 바뀌지 않은 회차에는 보내지 않았다.

| 받은 시각(unix) | `first` | `needs_attention` | `watch.waiting` 요약 | 계기 |
|---|---|---|---|---|
| 1797056272 | true | false | 없음 | 시작 때 첫 상태 |
| 1797056289 | false | true | #1 Approved, 판정 Allow, `last_block` 없음 | 가드 review 뒤 실행 대기 안건이 생김 |
| 1797056294 | false | true | #1 Approved, `last_block` = 사유 12 NewDestCapExceeded, 1797056289 | 가드 execute가 막힌 사유를 검토 기록에 남김(F15) |

- 본문은 `{"kind": "kova.watch", "first", "multisig", "needs_attention", "watch": <kova watch --json 과 같은 내용>}`이다.
- 막힌 뒤 알림까지 걸린 시간은 약 5초(watch 간격)다. [추정] 실제 운영에서는 간격과 RPC 응답 시간만큼 늦다.
- 한계: watch가 돌고 있는 동안만 알린다. 서버로 상시 띄우는 것은 운영하는 쪽의 몫이다. 알림을 받고 취소하는 것은 사람이다.
