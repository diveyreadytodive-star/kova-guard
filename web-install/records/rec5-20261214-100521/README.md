# 덱 영상 녹화 기록 20261214-100521 (devnet 실거래, 설치 웹 5단계)

`web-install/verify/rec5-run.mjs` 가 공개 진단 사이트와 설치 웹 5단계 화면을 차례로 녹화한 기록입니다. 설치 화면은 무대 화면 코드(index.html, src/app.js)를 devnet 에 붙인 것이고, 지갑 자리는 시험 지갑(시험 키 A, B)이 서명했습니다. 거래는 모두 devnet 실거래입니다. 영상에서는 거래 확정을 기다린 구간을 최대 1.8초로 줄였습니다.

- 결과: 끝까지 진행
- 공개 사이트: https://kova-guard.vercel.app/
- 진단 전 (가드 없는 Squads 8bFLM1K8yMbQr9Z8pbJ7kt2TsWq1fNDvvkXjUZD95roP): 진단 결과 멀티시그 8bFL…5roP devnet 가드 알려진 가드 둘(AQvb…skSQ, 74kJ…KvoX)을 확인했고 멤버에 없음 이 금고에 KOVA 가드가 없습니다 설치 조건 보기 금고 설정 점수 60 /100 2 감점 5 통과 0 가드가 막음 5 확인 못 함 100점에서 규칙마다
- 진단 후 (새 금고 3yHvxabkQbFChrLRhLq2AVPzMwAQFyu7wgJRa4gZZ4Wv): 진단 결과 멀티시그 3yHv…Z4Wv devnet 가드 AQvb…skSQ (운영 설정, 직접 지정) KOVA 가드 설치됨 감시 명령 보기 금고 설정 점수 100 /100 0 감점 6 통과 3 가드가 막음 3 확인 못 함 100점에서 규칙마다 한 번 뺍니다(치명 40, 높음 20, 중간 
- 가드: https://explorer.solana.com/address/AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ?cluster=devnet
- 멤버 A: https://explorer.solana.com/address/BZx7XKsu27kNPEKtz1WG6Dq3MSTeQ52mHA8iEMDcRZK9?cluster=devnet
- 멤버 B: https://explorer.solana.com/address/G4GsaEVWP293dQ2K44dLuVX7h8kPJiGYPgNdbUcdsbU4?cluster=devnet
- 승인용 Squads: https://explorer.solana.com/address/7iPdPPa5WrAnD9KgsYFMb6YJ9cb1gctADxgbmABPSL5v?cluster=devnet
- 바깥 멀티시그: https://explorer.solana.com/address/3yHvxabkQbFChrLRhLq2AVPzMwAQFyu7wgJRa4gZZ4Wv?cluster=devnet
- 충전: https://explorer.solana.com/tx/4U5xcmVhZqCZR4RAQ4ymigv1dRVWt6Q2KS2aQJSd5xvKQSV3vNKL8q8xNg4hNaua1Rp17ghnhqHWdrdfovXkWzyW?cluster=devnet
- 거래 approve: https://explorer.solana.com/tx/3RghryYhrvqSEBqFoyA3XXmnWWp2FCDwc5nB4GopzbKCGj924XRW9HQeGndSCHZ26TeUkJoSv1fq1Vh6zMCNWQxR?cluster=devnet
- 거래 council: https://explorer.solana.com/tx/LK4gHS5pvGhU3E1XKsvBpP59BcvMpeyErdLJASWV7nPY8NKFLKM28h1NnV4ZRVXGKYJGXYrtVQM8NcFSgKJYpux?cluster=devnet
- 거래 outer: https://explorer.solana.com/tx/5FW8frXimxpGqvbxYTm2pdzmTfJs4Fa4y3ThBdS8EYeChw44TwEM2mrnvLQwFpGoUqEEBEcBurSYGLySxxS4mFmg?cluster=devnet
- 거래 propose: https://explorer.solana.com/tx/3xdeSZZndYHbFedL4Hx8bGtCni62vVZrHsQQBf3nzXWiBuo1NsPFdN426KiNNnifsxV8bPE8i2Zz25DSgtgkLMuZ?cluster=devnet
- 거래 execute: https://explorer.solana.com/tx/4qZCsJn1w469EKEXyowBX2E6LRyz16arPtAta6U22JGMAUELNcnt2zvKZVc9JDKXGKb5NP5G3Uza3SYQCwRr4rMH?cluster=devnet
- 서명 순서: 시험 키 A가 승인용 Squads 만들기, 새 금고 만들기, 가드 설치 안건 올리기(3번), 시험 키 B가 두 번째 승인과 실행(2번). 모두 5번
- 체인 재확인: {"ms":{"address":"3yHvxabkQbFChrLRhLq2AVPzMwAQFyu7wgJRa4gZZ4Wv","threshold":2,"timeLock":0,"autonomous":true,"transactionIndex":"0","members":[{"key":"7vuBEoz3NXmJDxHJfP6e2tofwxRyMytPb2oGL4PQ9CbP","mask":3},{"key":"ErAmypKFwWh4fs4sZiFAhnpDXqDXER4RbxaCETj5xppW","mask":6}],"vault":"9eMpB4Upi5qVrvE9H4BJkMNZ7KHFqu2o9tw2rRjXQ1Qr","vaultLamports":0},"guardSigner":"ErAmypKFwWh4fs4sZiFAhnpDXqDXER4RbxaCETj
- 회수 A: 0.127905 SOL https://explorer.solana.com/tx/2eZbU2MUUA1SRtd2Rbf3YSEdU1weHFFJVM8DMu6MgbcsxLpWJkzsW4D32L2djgu7cvemB2VhN9YMXnW9QvdGsqro?cluster=devnet
- 회수 B: 0.029985 SOL https://explorer.solana.com/tx/2ReyZqdGMZVaQdzJhHA67a1X6AeXcfzr95RKDbQakX2PsWBARzJou8yBzhedL3jLstSZEHAirPZUhoHazthKWd5k?cluster=devnet
- 영상: rec5.mp4, 장면 시각은 scenes.json

## 덱 10쪽 영상

- `deck-12-diag-install.mp4`: 위 녹화(rec5.mp4)를 1배속 그대로 자르고 장면 자막과 효과음을 넣은 57.7초 영상입니다. 결선 덱 10쪽 "진단하고 설치합니다"에서 자동 재생합니다.
- 장면: 가드 없는 Squads 금고 진단 60점, 설치 웹 열기, 준비, 모듈 고르기, 설치 내용 확인, 지갑 서명, 가드 설치 확인, 새 금고 진단 100점.
- 효과음: 60점이 뜰 때 낮은 음, 설치 확인과 100점에서 통과음. 최대 음량 -12dB (11쪽 영상과 같음).
