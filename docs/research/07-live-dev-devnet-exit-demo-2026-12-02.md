# KOVA live scenes — devnet exit path and griefing (scene 25) — 개발 모드(대기 단축)

chain: devnet · steps 8 · pass 8 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [25. griefing: a stranger calls review on a valid exit proposal during the wait] multisig BgrPp9NKWn4mFL3MSFEsgHYm4e375YEr2AUdT1rwYK5B / vault A64DATMzhPMvnx3Q5gpgxEuky8Sfs8MAb4MPaUTwNtbf / guard PDA ETKqoQKAyya3wNbJYq6b8WbMNm8Mxj5pARtY8aLMRTaY

## 25. griefing: a stranger calls review on a valid exit proposal during the wait

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  | [tx](https://explorer.solana.com/tx/3pwZQoabmpPJPfXktrj895BWFj5YtT6WkczGB1Mi9ycTy7DrDi4FGZfHXx2MixzC6MuuFgpoxtMWnS4d84m7RLsp?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B) | 17337 |  | [tx](https://explorer.solana.com/tx/4xZRycrqktVsxcyRCzjGtYCvzyRj8DoxP9MsnCGv14KHhNyjdZ3No1HSvsWt3GWjpv2ZZ1WZ6hpmpPZvFk1KeFZe?cluster=devnet) |
| ✅ | #1 exit: guard out, customer back 1-of-1: config tx + customer approves | 41334 |  | [tx](https://explorer.solana.com/tx/5yiA5NGSSHDQPrnxk5yc9NzNzcKj9nX5j3BvLuroTNsMxqterzsK8BwiVg5DfCkotZWQgpnbrDz26JeFdCrPokJn?cluster=devnet) |
| ✅ | customer request_exit | 7434 |  | [tx](https://explorer.solana.com/tx/2zELXHmKEChbZzBMU732CruRiWA8pQH3U82JkyvwbKAjr3NpHczB42rzgyVenBbqCvJTLpxkLj5KCb1gPEifXkvF?cluster=devnet) |
| ✅ | #1 stranger calls review on the exit proposal (expects UseExitPath) | 18086 | {"InstructionError":[0,{"Custom":6013}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177d | [tx](https://explorer.solana.com/tx/3MRsMse2PE6ove5mW9ZX23eiJX4tRzjkogbxXmyUBBQ8LHnB4RGk9SbCgESDdKUi29ahyTN7hSQCGypHmL7YaPBE?cluster=devnet) |
| ✅ | #1 exit proposal must stay alive (not Rejected) |  | Active(1796193238) |  |
| ✅ | #1 exit after the delay | 42785 | kova: guard exited | [tx](https://explorer.solana.com/tx/4qMs3CS3Qma3y18rPKLiAJ6Vyo8zPEx2s5LL7r5C7jW66ce4RnyTKoQnybNAJELRF1LnTzz2WUu1VPnx2JxtDzpk?cluster=devnet) |
| ✅ | customer is back 1-of-1 |  | threshold 1 members 1 |  |
