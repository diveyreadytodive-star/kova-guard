# KOVA live scenes — local LiteSVM, registered program-authority rotation (scenes 26-30)

chain: local LiteSVM · steps 38 · pass 38 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

- [] 로컬: 대상 프로그램의 ProgramData 계정(업그레이드 권한 = 지불자)을 직접 써 넣었다. 권한 교체 명령은 실제 loader가 처리한다
- [26. install with M-AUTH response "registered rotation only" (policy authority = a separate registrar)] multisig BnxGLbuPwipMkJcZfdsScG5XHJ8kPrNp6FTUV66hxqJd / vault EvB1pa3bexUMeJHnBnbkxW44VWof638B9SJDEQzMbiSM / guard PDA DKge8tkgBcpjWmyzJ12kGRC5n4n9dAA1ZW9LaXskUXpQ / registrar 4NJNjNAzZW78nucL6mk2Huy5Bj55sVokMbtyDLT3wmiq / target program 11157t3sqMV725NVRLrVQbAu98Jjfk1uCKehJnXXQs (programdata 4rDReLryR2HcKBK5DrRzuf7N8g8BFTyEeoEpWgs17DXb)
- [30. left waiting for kova watch: one registered rotation, one without registration] left for kova watch on BnxGLbuPwipMkJcZfdsScG5XHJ8kPrNp6FTUV66hxqJd: #4 registered (expires unix 604930), #5 not registered. The target program's upgrade authority stays with vault EvB1pa3bexUMeJHnBnbkxW44VWof638B9SJDEQzMbiSM

## 26. install with M-AUTH response "registered rotation only" (policy authority = a separate registrar)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 + fund the registrar 0.02 SOL | 15838 |  |  |
| ✅ | KOVA initialize (auth_response 2 = registered rotation only, policy authority = registrar, customer signs) | 19111 |  |  |

## 27. a registered rotation: blocked (29) without the receipt, executes with it

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | setup: target program upgrade authority payer → vault (payer signs) | 2370 |  |  |
| ✅ | #1 rotate the upgrade authority vault → payer: create + customer approves | 45459 |  |  |
| ✅ | #1 guard review | 39892 |  |  |
| ✅ | #1 review record: Hold, reason 29 (RotationApprovalRequired) |  | verdict 1 reason 29 reviewed_at 0 hold_until 60 |  |
| ✅ | #1 execute after the hold, no registration (expects blocked, reason 29) | 31538 | kova: execute blocked, reason 29 |  |
| ✅ | upgrade authority is still the vault |  | Some(EvB1pa3bexUMeJHnBnbkxW44VWof638B9SJDEQzMbiSM) |  |
| ✅ | registrar register_rotation #1 (expires in 1 h, emits RotationRegistered) | 19674 |  |  |
| ✅ | #1 execute with the receipt as the last account | 58793 |  |  |
| ✅ | #1 proposal status |  | Executed(65) |  |
| ✅ | upgrade authority moved to the successor (payer) |  | Some(7D6MVsXL9gcx1iTjBBvteZ6oG3hhgpW1MWhU38uPwSrP) |  |
| ✅ | registrar close_rotation #1 (rent back, emits RotationClosed) | 10403 |  |  |

## 28. an expired registration blocks (29); close and register again, then it executes

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | setup: target program upgrade authority payer → vault (payer signs) | 2370 |  |  |
| ✅ | #2 rotate the upgrade authority vault → payer: create + customer approves | 48459 |  |  |
| ✅ | #2 guard review | 39892 |  |  |
| ✅ | #2 review record: Hold, reason 29 (RotationApprovalRequired) |  | verdict 1 reason 29 reviewed_at 65 hold_until 125 |  |
| ✅ | registrar register_rotation #2 (expires in 20 s) | 24174 |  |  |
| ✅ | #2 execute with the expired receipt (expects blocked, reason 29) | 31937 | kova: execute blocked, reason 29 |  |
| ✅ | upgrade authority is still the vault |  | Some(EvB1pa3bexUMeJHnBnbkxW44VWof638B9SJDEQzMbiSM) |  |
| ✅ | registrar registers #2 again without closing (expects already in use) | 12002 | InstructionError(0, Custom(0)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x0 |  |
| ✅ | registrar close_rotation + register_rotation #2 in one transaction | 34577 |  |  |
| ✅ | #2 execute with the new receipt | 58791 |  |  |
| ✅ | upgrade authority moved to the successor (payer) |  | Some(7D6MVsXL9gcx1iTjBBvteZ6oG3hhgpW1MWhU38uPwSrP) |  |
| ✅ | registrar close_rotation #2 | 10403 |  |  |

## 29. other authority changes stay rejected under "registered rotation only" (program upgrade)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #3 program Upgrade from a buffer (loader 3): create + customer approves | 47259 |  |  |
| ✅ | #3 guard review (anyone can call) | 39891 |  |  |
| ✅ | #3 proposal status after review |  | Rejected(130) (expected Rejected) |  |
| ✅ | #3 review record: Reject, reason 1 (AuthChange) |  | verdict 2 reason 1 reviewed_at 130 hold_until 130 |  |
| ✅ | registrar register_rotation #3 for the Upgrade proposal (expects 6018) | 19336 | InstructionError(0, Custom(6018)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1782 |  |

## 30. left waiting for kova watch: one registered rotation, one without registration

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | setup: target program upgrade authority payer → vault (payer signs) | 2370 |  |  |
| ✅ | #4 rotation A (will be registered, left waiting): create + customer approves | 48459 |  |  |
| ✅ | #4 guard review | 42892 |  |  |
| ✅ | #4 review record: Hold, reason 29 (RotationApprovalRequired) |  | verdict 1 reason 29 reviewed_at 130 hold_until 190 |  |
| ✅ | registrar register_rotation #4 (expires in 7 days) | 28674 |  |  |
| ✅ | #5 rotation B (no registration, left waiting): create + customer approves | 43959 |  |  |
| ✅ | #5 guard review | 39892 |  |  |
| ✅ | #5 review record: Hold, reason 29 (RotationApprovalRequired) |  | verdict 1 reason 29 reviewed_at 130 hold_until 190 |  |
