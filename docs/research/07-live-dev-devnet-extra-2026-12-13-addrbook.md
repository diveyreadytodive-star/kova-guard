# KOVA live scenes — devnet extra cases — 개발 모드(대기 단축)

chain: devnet · steps 70 · pass 70 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [14. hidden instruction bundled with a normal payment] multisig 8RxbCjUxi93qhsxRpfrmv5kcdiebfJXfEWeoKvduGFyf / vault C7Z7tDsQc3nmWnSg5f7LSXCshk3hzjZFjdsuBhiTirec / guard PDA DNVnMCPzsiTgfeDQDV4X6TbVs75NFJEm3SZWYu7iWA5Q
- [reclaim 1. close the review records of finished proposals (rent back to the payer)] reclaim: 9 records closed, rent 6998850 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim: config + book rent 0 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim total: payer 14366060782 → 14419314057 lamports (+53253275 lamports, fees included)

## 13. install is refused unless the guard is really required

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig: customer also has Execute (could run proposals alone) | 15688 |  | [tx](https://explorer.solana.com/tx/3BQaSSWXEKXYXetwhApSvmUha8PW1Y4tiN2AV361kFE1qtJDogrzwJcfcZxd2uigsSWHTTE3Suev8ozyYjCSsfeK?cluster=devnet) |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 32521 | {"InstructionError":[0,{"Custom":6000}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/dGWW8GaHvqYbtobhh66Qw3ieUeNUmmQTbZpXpVwqFxre6XFZU1ysKpsRcEq9dbQGvids8TRyq7DZox6SwrR6h39?cluster=devnet) |
| ✅ | Squads multisig: threshold 1 (customer alone reaches it) | 15496 |  | [tx](https://explorer.solana.com/tx/M6sYxV2shtWENhz81d4BegtcEn6wDgxrp5FnzVsZrnMjKtZL8DUpfzrk7tXoLKr1SdVLMQz9cm3TUGdocrykedF?cluster=devnet) |
| ✅ | KOVA initialize on it (expects InstallInvariant) | 23593 | {"InstructionError":[0,{"Custom":6000}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 | [tx](https://explorer.solana.com/tx/9BJndZkWwWH1F4WrsPeJbyBMHbdN6qhLDZtd7wKzG1hWU6kocgeRSCFtxn6t8RpHPRcf9caaA2n39HevwBTYXvV?cluster=devnet) |

## 14. hidden instruction bundled with a normal payment

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 21646 |  | [tx](https://explorer.solana.com/tx/3xbQDeiUnhNao63LnPEDnzXvu2t3pdU2vnMgyTzwxWMUxJ8K2MTc25iwYb3fCwJw2QdQjHey5eh3vCM7KbTY1Vo2?cluster=devnet) |
| ✅ | KOVA initialize (checks structure B, customer signs) | 32181 |  | [tx](https://explorer.solana.com/tx/9NM1VGjks2iK64kR9woG4uEAtQDcr2mRcKBLsRotAcAYbkiDbVHyQ9hewWX7CQgwJziZdsfCr3H7ZRVJNcCWGqm?cluster=devnet) |
| ✅ | #1 pay 0.01 SOL + stake Authorize in one proposal: create + customer approves | 48778 |  | [tx](https://explorer.solana.com/tx/4B3idABWSGYUAGoi76LUnCukekTcwvpi9bPygstQtEHytzDk3eGA3aTKmstvkpv7yE6vAt8XFWUhz4FJpDEdVb5K?cluster=devnet) |
| ✅ | #1 guard review (anyone can call) | 40202 |  | [tx](https://explorer.solana.com/tx/3ditu5yvXkDNt6ALQNvmQsJN4P4boBqGHVxHwRPoJuiA4MezeawqDw5Un5Jm7ppbt4MBwfg9AjmmV75DYqPaT83v?cluster=devnet) |
| ✅ | #1 proposal status after review |  | Rejected(1797135053) (expected Rejected) |  |
| ✅ | #1 execute the rejected proposal (expects NotApproved) | 19745 | {"InstructionError":[0,{"Custom":6007}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 | [tx](https://explorer.solana.com/tx/5q8RoyhxHiEgFT1bRjMYhj6knzMyC6WRyfDUkxiKJNcJv3AhrpLpM5HSHpEuXNpfigzu9hJxL2FnXMrdng52UY3h?cluster=devnet) |

## 15. fail-closed: calls the guard cannot interpret are rejected

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #2 unknown program (Memo) signed by the vault: create + customer approves | 43927 |  | [tx](https://explorer.solana.com/tx/3vEMeFNHaoSSfTFqL2hCg4nnu6tGQgFUmax6LiA33EqE98D6r6FaQ1voZPgQLQjhmYdjVYzAP134Se67rNYDm9rB?cluster=devnet) |
| ✅ | #2 guard review (anyone can call) | 48332 |  | [tx](https://explorer.solana.com/tx/5Cdf4uY5hXCm23zsfKmA5gDh7Soyz7TyC7Mr1BzFWjLZ4E2jix3a1K3nYTBDNUb5naWBfDfobjkNJGfkMibUZ33b?cluster=devnet) |
| ✅ | #2 proposal status after review |  | Rejected(1797135059) (expected Rejected) |  |
| ✅ | #3 vault calls the KOVA guard itself: create + customer approves | 44077 |  | [tx](https://explorer.solana.com/tx/3MuMxTpcZ4vVarosLK8ZC5UGZYQYumLNkomCBEGmadd7iQWiopGcEJiEfAjNeotcEZ9ccLyJTVDhtQ1VEPSZUY9A?cluster=devnet) |
| ✅ | #3 guard review (anyone can call) | 40917 |  | [tx](https://explorer.solana.com/tx/2dgPqVZpB6TiWToDdQTfgtmK2gqsRzhLf4Ygvoz81BygoW5VUGpBXy1gdcw74JmLhH1L6GNnfY9YL4pqipN7a4at?cluster=devnet) |
| ✅ | #3 proposal status after review |  | Rejected(1797135062) (expected Rejected) |  |
| ✅ | #4 vault calls Squads (votes on a proposal): create + customer approves | 45605 |  | [tx](https://explorer.solana.com/tx/5pGuZWq8nyNmucjUAuhxWusmJfR9SUpQibbfUDeVt1aGswhbSPz9UTnwruLczVdbreT3YqHMLdGU5ZcvUJsV29TV?cluster=devnet) |
| ✅ | #4 guard review (anyone can call) | 39422 |  | [tx](https://explorer.solana.com/tx/4k55hkrrSBFpVbs6Fc1ggrA2xdanCuh2iMJjRqV7gMNPRZghceUnGt3AuasygdA5n5CBgQWF464JzkgM3aKCLtaz?cluster=devnet) |
| ✅ | #4 proposal status after review |  | Rejected(1797135066) (expected Rejected) |  |

## 16. config: guard removal outside the exit path, spending limit (M-CONFIG)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #5 remove guard + threshold 1 (normal path): config tx + customer approves | 40400 |  | [tx](https://explorer.solana.com/tx/5bE45LqfQMDJHcrvdTobKZJoEmChKd3LpFhWTH5B4NmBU1A1ZCCrwiJEw3ycNbyLaCtS39dBfPMG7FJ2NqTXRnQX?cluster=devnet) |
| ✅ | #5 review on a guard-removal proposal (expects UseExitPath) | 20438 | {"InstructionError":[0,{"Custom":6013}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177d | [tx](https://explorer.solana.com/tx/MxPWwLtGo84Ef9Zsy8YMsMUffpSEkdY8mmfyVbc5zQsViuxeaDp5uuCUuN8M871LsaVD11b88CoZBweg37QC6e3?cluster=devnet) |
| ✅ | #5 still Active, nothing executable |  | Active(1797135067) |  |
| ✅ | #6 add a 1 SOL spending limit (bypasses votes): config tx + customer approves | 38969 |  | [tx](https://explorer.solana.com/tx/5Ab7B3uY3SKPpQa3KaUz82kXwPy1fjdxUsyxLNwDsLALGnUvjCHD3tgWN1qDAeUz5bPcHXgvTtzPBgaCQrTPJt94?cluster=devnet) |
| ✅ | #6 guard review (anyone can call) | 39158 |  | [tx](https://explorer.solana.com/tx/2uimCQwYyufwHpfgvEYRQx7Qq7JTifP8ab67vhXysqnELWqJMMuLbX4xVoUAwjxU8vTLJzGk6BdsjyUzKyDAmt4x?cluster=devnet) |
| ✅ | #6 proposal status after review |  | Rejected(1797135072) (expected Rejected) |  |

## 17. execute without a guard review

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #7 pay 0.01 SOL to A: create + customer approves | 49786 |  | [tx](https://explorer.solana.com/tx/54dLzDYJLCAM4yeH1nn7YGQG2XDhVBybCvVPcE1GeFHbAJ8dte2FdDjzsQirgK1N9fCcTuL3CZyErsLp7FZHGsEr?cluster=devnet) |
| ✅ | #7 execute before review (no review record) | 9760 | {"InstructionError":[0,{"Custom":3012}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0xbc4 | [tx](https://explorer.solana.com/tx/63nyvLpN55VHZH4UnBQP1U5jajC5g2NqoQbaxQeorVdvLYkg8po9VjFM6dpA1whU7yoSTNj4tgxfCvBBQhHJd94A?cluster=devnet) |
| ✅ | #7 guard review (anyone can call) | 47219 |  | [tx](https://explorer.solana.com/tx/SK6fUJuQ9k2vqAW2xWC1QEksb4xVLhkwoMLFEXTNKLMBu8AwfRY4ZeYrUXm9Zt2iJZSTgXUQ1cth3mGhqKYwQd1?cluster=devnet) |
| ✅ | #7 proposal status after review |  | Approved(1797135077) (expected Approved) |  |
| ✅ | #7 execute after review | 80039 |  | [tx](https://explorer.solana.com/tx/3PbmGcsokBZAaqGZGbUYhR1tnSqmxUMg3WQcx4JkoMAKFJfQm88apr7oHnHaw9erv4W6GR6eqQurJmJ1yS4JShwJ?cluster=devnet) |

## 18. proof misuse: other proposal, expired, too long-lived (M-PROOF)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #8 pay 0.25 SOL to A (proposal X): create + customer approves | 45286 |  | [tx](https://explorer.solana.com/tx/3q54hPDMKATRms2ozDiFHYbgYvcrUtjgZrxFEg75RgtiVxx85sbxUVFuuhtnT7u2rsykWSJJqd82FarKtNRXuqec?cluster=devnet) |
| ✅ | #8 guard review (anyone can call) | 42719 |  | [tx](https://explorer.solana.com/tx/5P23VbbJwRsokRVNxxUV9Dzmih5g8d2bpmL1RU3QNusQJgUzm9rCDTSdpnWVhqaG45kLtf8eCKMwVkn2PP3Zq6h3?cluster=devnet) |
| ✅ | #8 proposal status after review |  | Approved(1797135082) (expected Approved) |  |
| ✅ | #9 pay 0.25 SOL to A (proposal Y): create + customer approves | 45286 |  | [tx](https://explorer.solana.com/tx/2AVgiF5tAdE18R62N3QVJZM23Jcmt8tkPQsvRY8BoXc2R6xtPLaMgKLc7THp9sLgrWpueReHsBKrBhXFfM5fXGwg?cluster=devnet) |
| ✅ | #9 guard review (anyone can call) | 45719 |  | [tx](https://explorer.solana.com/tx/JRAUVe62rcbpkn8U9JN8edfp9XEXHJGEskF6t8u7NJp3ySaweGieFdSHpZUedKDQ4EMKZvaGbxSb88JVNuA49Es?cluster=devnet) |
| ✅ | #9 proposal status after review |  | Approved(1797135085) (expected Approved) |  |
| ✅ | #9 execute with the proof issued for #8 | 48380 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/sy4Nengdb4FLFWWeZBgRYuLeyZpXAcPEdCznXAAjjmgVkAbGK9Mc4khwC6N8RAqcwmBYdWPvFFmiDrJvcVA57B4?cluster=devnet) |
| ✅ | #9 execute with an expired proof | 44649 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/4KsjShsougTCWAqKoPZuxJSVJRNJJs4DEQik9zEaVhWjaQpraN3PBs4FyqFFvRXpFRqC7Bd39cQtxSM8zkyLHVcs?cluster=devnet) |
| ✅ | #9 execute with a proof valid for 1 h (max 10 min) | 44662 | kova: execute blocked, reason 10 | [tx](https://explorer.solana.com/tx/5o8HVB5vS8vSffyhwZaWwR8Z7NAcRdUR73wdaSqGuaPJ4fix83Egnt2VfGmyLgni9YupJux64BgSFQqQYj7GM1KZ?cluster=devnet) |
| ✅ | #9 execute with its own fresh proof | 70804 |  | [tx](https://explorer.solana.com/tx/2MynSEkChPPUjW4v26PmeE7YvjGZzPjpJBzD8e5Y9mTLdLB97pv9qUY6wXd2QZzDjZhCFHiynnKP27WdiC7hy5hn?cluster=devnet) |

## 19. policy authority: only the customer, never below floors, tightening is instant

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | attacker key calls set_policy (expects has_one violation) | 8086 | {"InstructionError":[0,{"Custom":2001}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 | [tx](https://explorer.solana.com/tx/5S9LW1CEymD98v2cE2vQPzBPzFbYKn9gPThzEZjFNHZensw9JaNHCyqGDuHbVr3RromLxRdVv8KTJDbqQbSGq4CN?cluster=devnet) |
| ✅ | attacker key calls request_exit (not a customer member; expects NotCustomer) | 11327 | {"InstructionError":[0,{"Custom":6014}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e | [tx](https://explorer.solana.com/tx/3orNuzqaXcmBBt2FugHnNvrqzM53PQNFgdebjrPq6eRTnCn43q8pszJg2ysngK6jFEzNhrAMj2TGiJeZMoRSTG4U?cluster=devnet) |
| ✅ | customer sets delay 9 s (below the 10 s floor) | 8654 | {"InstructionError":[0,{"Custom":6001}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1771 | [tx](https://explorer.solana.com/tx/SK5XiGHsJnv4rwkLSd8Wzqo65KQPAiWQwsq1geVsD3ywwAwBjjo1iz2P1uRYU7hJu1NTRMbaXypnimNDpAiE8cm?cluster=devnet) |
| ✅ | customer tightens the cap to 0.05 SOL / h (applies at once) | 14693 |  | [tx](https://explorer.solana.com/tx/5gK6xT9aCkAbtLTYNav9ErCBBBGwWoBTVVBcjPymCTTR4cU3jhjuzRYuV5wwECtXXtJ1ntZgo5EX6B7uRD9mrW3T?cluster=devnet) |
| ✅ | #10 pay 0.06 SOL to A: create + customer approves | 48298 |  | [tx](https://explorer.solana.com/tx/4Yyfq817T3hAmEsMj5tEa2UkJout29aZGbbpRQ9GzE26MRgp5yzq9np9KLFEfdgBpQn3jqHRtjR8e9cfbsnjn6YB?cluster=devnet) |
| ✅ | #10 guard review (anyone can call) | 44219 |  | [tx](https://explorer.solana.com/tx/c9cRdqFhA7nAZiY2CmP4NTDtPL1UL1SPmWh5coB19vSMuZugrDLHP2SwSzp6bRV7ehtzRrb71JegfQmYyAo8Cdx?cluster=devnet) |
| ✅ | #10 proposal status after review |  | Approved(1797135103) (expected Approved) |  |
| ✅ | #10 execute right after tightening | 45332 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/4PrKiET6YUBPiRSuTvCR7E5Fqye5F2dKFh6BSSUBNEJTwAmSjRKnLDA2tYCJG3Wr72L3jeVMWh34LS4J2XCdL33n?cluster=devnet) |

## 20. Observe mode records instead of blocking (after the loosening delay)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | customer switches M-CAP to Observe (loosening, waits) | 15264 |  | [tx](https://explorer.solana.com/tx/2UhspCd7NRoG6zJtnjHAKbVH2v2E5p2MxLNmHumvr5r7Z2EZ3hBeQ5LR2N724v36MX9kMfx1dtHAu3GoVHJVgNov?cluster=devnet) |
| ✅ | #10 execute before the change applies | 47220 | kova: execute blocked, reason 11 | [tx](https://explorer.solana.com/tx/5DytwFxwLfiAXD71v2kJuhrBtm4bS2fGSmJuWcnn1t6zhDBBvMKThATGwMKXS5S6SvNfYrH46yyYmCuVNE5ieM3i?cluster=devnet) |
| ✅ | apply_policy (anyone) | 13191 |  | [tx](https://explorer.solana.com/tx/zS6C9JVYH5T8cY3fPDcHmWpgevKX9ARi7TYTu7gDLgYoAPJYp7bqb32KdyRHPScB4qaAzoqTB8HVuneVQoMjsfT?cluster=devnet) |
| ✅ | #10 execute in Observe mode (over cap, recorded) | 69110 |  | [tx](https://explorer.solana.com/tx/2xTXba4EvkSfV2ZhsU6kzc3e2FwjVStFz7nG3ihKw89gZwhkvYaXdJTpdFjd3ZBaybikkL4m1fsPG75q6Fa4bqF1?cluster=devnet) |
| ✅ | payment went through; the over-cap reason is recorded in the event |  | 0.060 SOL |  |

## 21. an exit request can be cancelled

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #11 exit: guard out, customer back 1-of-1: config tx + customer approves | 44346 |  | [tx](https://explorer.solana.com/tx/2qpvQ6oprhHq8Qzv8JhMHrBZ7PQ9yrDD4AH5JrGHHdC18Dm6YiP2NVrBWWnYowdGZksrHK8dpbfR14qmSwCWDUxu?cluster=devnet) |
| ✅ | customer request_exit | 16979 |  | [tx](https://explorer.solana.com/tx/43ndNoPhUrZ92YVRuiGtdd3hh9t5YoEwUM178f1WuYZ1YK3U3BxjVkuoFNw5hTwgtJJqrDXuQsk6CHVgVeL9eUDN?cluster=devnet) |
| ✅ | second request_exit (expects ExitAlreadyRequested) | 11466 | {"InstructionError":[0,{"Custom":6010}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177a | [tx](https://explorer.solana.com/tx/5UvvgjAzTFfVDemSB7eDWZPVrNRqanKbtjA9mCk8ob8X1V17mnLKBcCkiHSKN6zYhRCgkNjbsNXciCcTecutsBDk?cluster=devnet) |
| ✅ | customer cancel_exit | 16519 |  | [tx](https://explorer.solana.com/tx/65DMLDppLiZ5HCwdMAaauBmCE8hXrNCfGbv16RCB3gPqJbvYkpZ4KGsHNfYkh2A4fXhkpCh9f8Ga62gTBK24pt1n?cluster=devnet) |
| ✅ | #11 exit after cancel (expects ExitNotReady) | 11930 | {"InstructionError":[0,{"Custom":6011}]} Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177b | [tx](https://explorer.solana.com/tx/57f7c6LRmvqXkhh4JuZ9X4y8imMxwir5QVeCLCvEiQ3Lsg27GtF5N44vfDFKjs4HyF3da7qAZSqL6zsGrTaCcQqk?cluster=devnet) |

## reclaim. the customers take the vault SOL back to the payer (normal paths only)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #12 8RxbCj… return 0.049 SOL to the payer: create + customer approves | 46798 |  | [tx](https://explorer.solana.com/tx/4YBcJuMBqqNFXQXFxraNFwL2PYf4Nd9AqSUcFkF9kJJnZ3dytxpp5qCPY8FXcV8FyCDhASJe9Ymv4DoPaMtuj5Fa?cluster=devnet) |
| ✅ | (observed) #12 guard review | 42718 | landed  | [tx](https://explorer.solana.com/tx/64CTJKCD6R3ZVRzbUFnZTXjzL4Y9R62pywit4bX2aWRTTfAtiRP65SrcXvUh4mncR1tbkdwquhRAUz6jvNthRzvV?cluster=devnet) |
| ✅ | (observed) #12 guard execute | 80350 | landed  | [tx](https://explorer.solana.com/tx/4kb4Dci6fgVpn7JT55E6vb2UZU1MhZFstbYrzBCGM6KidPp4H3mh5NZnKDnMNxSH1dLZvkeYAK3C7VEnpGWV9u6s?cluster=devnet) |

## reclaim 1. close the review records of finished proposals (rent back to the payer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) GQLoSh… #1 (Rejected(1797135053)) close_record | 17073 | landed  | [tx](https://explorer.solana.com/tx/3hVrcSDGQrnetj8P1tKsmK3q6MvSQPodKQzqasbuzevxwTJfNpakdvo9DYWm9aKu6QHKBFbsB4eumm5Mh57BjC3L?cluster=devnet) |
| ✅ | (observed) GQLoSh… #2 (Rejected(1797135059)) close_record | 15573 | landed  | [tx](https://explorer.solana.com/tx/5pTQwRq1fqXva2tghtseun4xWCnuivbx4sgBguv5sa8GoR5WbyCLe2kVyPxvG6uJZmpWBS1mmWPpfM39qxYUL86c?cluster=devnet) |
| ✅ | (observed) GQLoSh… #3 (Rejected(1797135062)) close_record | 15573 | landed  | [tx](https://explorer.solana.com/tx/3KPunUEQBhuFm17KaSACw4kJqDRSydSxU3hMcxF5X8Hv9mw2MD6S8Xx3V7LwjFStfuzFybBV1htmAjqhwYQ8JjT4?cluster=devnet) |
| ✅ | (observed) GQLoSh… #4 (Rejected(1797135066)) close_record | 17073 | landed  | [tx](https://explorer.solana.com/tx/RMeK13yPx1MsRcYFnxAH44vNcBy1ZCRkrqAhG8X68FxrqszFb73cJ5twnonWqn6NgWXDvreCNzx8Q3FG8LsN92j?cluster=devnet) |
| ✅ | (observed) GQLoSh… #6 (Rejected(1797135072)) close_record | 15573 | landed  | [tx](https://explorer.solana.com/tx/4jmCZZMWdepsDVWic8PtDVnybXAJhxt7CXYpNCaqpfp47k218uM7CwFiAGYqVCXC8MM5HeYsFWQSRpeaAzoaWUAS?cluster=devnet) |
| ✅ | (observed) GQLoSh… #7 (Executed(1797135078)) close_record | 15532 | landed  | [tx](https://explorer.solana.com/tx/2Np8LGp8PBYnViB1YYZVGymkmYKAmAdkpkEHqrVLRuX4QE8SrWQrvZ6qw4a3UKyLNwZ3Uq5YaTmiEWXUrh8E1Zg6?cluster=devnet) |
| ✅ | (observed) GQLoSh… #9 (Executed(1797135094)) close_record | 17032 | landed  | [tx](https://explorer.solana.com/tx/pjoP3P5htvLcJ9VKSBj7ZJSq2R1LDn1mTdWx9g2xfgNZDyeQcGbi8QYGvsBUYzGQzUqWNQthibLc1qZQF3WnaQF?cluster=devnet) |
| ✅ | (observed) GQLoSh… #10 (Executed(1797135239)) close_record | 15532 | landed  | [tx](https://explorer.solana.com/tx/2AGRu5xFdVvsky5dQU6DBahJN87hjPhtoNUfpd9NBMJZbTf24iZH6dYpj3FT26N8g17PSQHUX5wrCXhnArsiRjDR?cluster=devnet) |
| ✅ | (observed) GQLoSh… #12 (Executed(1797135373)) close_record | 17032 | landed  | [tx](https://explorer.solana.com/tx/r8o8xm9vsaMYo52gXJGER6nnqMpvtX1g2D8aNr9Tr2eKNLzPPxMZsg9kLnzTXvkPbN5ERVybcx2rHBEq1KZ3Cyu?cluster=devnet) |
