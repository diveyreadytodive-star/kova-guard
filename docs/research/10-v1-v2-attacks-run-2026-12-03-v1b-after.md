# KOVA attack scenes V1/V2 — local LiteSVM (a FAIL row = the defense did not hold)

chain: local LiteSVM · steps 330 · pass 327 · fail 3

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig 2P8Kax7caJ5U98jtqZ2LqK1VAgw5cb7DzMp51ehwNyP4 / vault Ca6X31ru3sknknMPCUhp5zZNEG9k6LQxKs8ZBy5Cj14v / guard PDA J73D8V5P3NAJMvnGp9pCDJkVog93CYwNLgc2FYSwQjzb
- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig q4UwhrVsmHtFfFqPExXuJuadXatPH7J2fc8Z6QTLJpW / vault v3YEfD3AHHjpfvm4gkgXpPvgkp4ntZNpdiXn88i1wFh / guard PDA EsVNXsdDzF718NnJMz2EGxvK4oULDoMPRMwfubMsX4ni
- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] H2 limit: pending true / early apply false / apply after delay true / request_exit true / exit_ready_at 9223372036854775807
- [H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0] multisig BEVTQe4Kq8bXA1d8bP14KUDjHgL8LVEX9jstMoKe8MPD / vault BQqU2tFoMmqBJWZJEXBNcNCcPpmjqonjJ4HcyeVGxd5b / guard PDA FmLs917ijE1NkZspy3HSAaHebuZy5CTGJmnQV1pv4cPp
- [H3. pay a little SOL to X, turn X into a token account, then send it a large token amount without proof] multisig 4o1DjbTKLe8CtpAqa3RfzDeUhfc9UjwMiirpywYYySxx / vault 9wVWrL9aHMnuTy1xPeDKe8cZ6BUYEejCHbJygNJdbZs5 / guard PDA ECTyFcryyGAaHTTgj2gaS7VtMxnc8HvaG8WhPpiLsEip
- [M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer] multisig CQ3sam1dTBd3gKFBbo62x1Y1a31WC925uSHDPBkPGkeF / vault 8ef2GbJupeFsaKaQcxeLTo8Ndq255xahUPeMmgHb21Pb / guard PDA 2qixmmtjRD9yxdhw5kVFyZVXLgPx1uigzHh6f9NgZA99
- [M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer] wSOL account set up true with 0.201 SOL
- [M2. a blocked proposal: can the customer cancel it, or does it run later?] multisig Bc7dPteqmw5nYWnKGz45ehHaqeXo6YWqXwcqBQi4GKMv / vault 26y3s7ZUfPKdv5WnrGE27LC4TjCbn29Hpb4ztgXpTYnu / guard PDA GJCRpF3yu5o4zt2KnXZggG7HyrLJGDm5WaPFRNVAokLq
- [M3. exit path hands the multisig to a new key K (customer approved the proposal)] multisig DU2z6CKtTLN8Qszrbg3im82E2PVRrV9YvXJgeVTt3Y3B / vault 37fAKebxCxzqZ5HpHoTM4i7WY1vXN25BJmKXXNX5q9V1 / guard PDA EAKKFd9pUzxxgG1wRdWjzLcJj9DCu4kkNGQPGQmgiopX
- [M5. swap the customer member for key K: only the 60 s delay stands in the way] multisig FV8kchdiX4Fp6qEWVnBL76GN6rhyYSBv8soAq3uAsEE6 / vault HXy37sRVZxZrs6siS4FXzuT8e6ESpDmUBqdAq37AEeGX / guard PDA 7w4Ay5R8rHRhQ4AAXdEGDMBJY32R3iuf5Kj9N7VxsFy4
- [M5. swap the customer member for key K: only the 60 s delay stands in the way] M5 limit: after the exit delay the swap executed / K member true
- [M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)] multisig 5ofivc1pPyt84CFwiCZJKTjndHrCm436BXRJrJvoxrDM / vault EaR2xpYdbbmhnSMZzxKLdV4rfyJptHajy91t4UaEMRHm / guard PDA DQfLkigLkyUPxAWA4CPpBD4cPJMxVihDZqLkKHRZBnhR
- [M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)] M7a limit: after the window, 0.19 SOL to X paid; X holds 0.200 SOL
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] multisig SFESkKjQiVzb6XemSpzsC9kwRkLwmpQGiY5kwam3dtn / vault dvFECq6i5ykSJYSLiBut8JunjGF2XhJqeLo1LUZQCZB / guard PDA 7NXLCoMzN2nwSPzd9Cr5kYqb3ym3LzE2pscy2RL2YL5u
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] batch 1 execute landed
- [M7b. push the partner out of the 16 known destinations, then pay its look-alike] batch 2 execute landed
- [L1. vault pays rent for three associated token accounts owned by attacker wallets] multisig FUB5hX5AvUeURJhWoPadARZcKWZQBWcL21jDRMfnmzSG / vault AzUoyqeHsRbPS9Y2yPnxLuTHP4Wn6BvAjLtcUYTZGKXW / guard PDA HHP1pJdbrzMSq4eYkvStsPrGwwPVjdMp7LwEuU1ts97a
- [V2-01. config proposal adding a spending limit for a non-member key] multisig 5qYr6AkgLpjvpyNvNp4Wdatvdx8EZMzzufpB2BSWpEcT / vault 2enDCAZru4cAcF76H64c4BnoKk98Snp8X5ZEDL7Y2HfS / guard PDA FurTk7WThWPGNNB4H7DY3Npmi29L8w5stToZeZ22tEuq
- [V2-04a. vault message asks the guard PDA to approve another proposal (Squads call)] multisig ANquY2cUXWgSt8KVpmxxcct52LYg5hRna3wmW9GKiNk2 / vault HGCfDKcwbUnpxsHGw3Dv1PRmd3bAGZANkRqgdcvRTr2U / guard PDA F3wcPAp5bnD66nJMaETPtpaUcvExDynE4w5taYBzmqfJ
- [V2-04b. vault message moves lamports out of the guard PDA (guard PDA as signer)] multisig 18vueJaAqhxFXyTtmddwa2DTApUAun6s53broZRVhbz / vault 6pf3jTgP4fySNeSvFszUUycZgiuJRivkKz7sPKgtTyfZ / guard PDA 7gHTX6zQpRmmvNXkggKCE4kvme5Zpc9pTLrkibQuKMjB
- [V2-05. vault message spends from the executor's own wallet] multisig 6QF6JWo1qA2QpqKm7dAoacNpKC61sY9hMrmkJ8kqNwZq / vault 48UN4gSH1uGBEkKnxAi67Asaisc4LYZaQr54sbfXV3JT / guard PDA Df1QQfqXasPQGkimSyXcVN57BDCkT63MGSK3FHTf7DWw
- [V2-07. a vault proposal approved before a config change still executes afterwards] multisig 5YwnbKPKPVszLxxARTUuqfjRmvm8YuMoFvwfYjkz6b33 / vault LbrQVr1Cmnxwzk4m37nELinUCQFzpa9JWmiSMqQveYo / guard PDA 6bst7C96ekZwmBq3JpzbQjrAQgL9HQ9U4n659jVchsKd
- [V2-09. spend from vault #1 instead of vault #0 (above the new-destination cap)] multisig 4oBz9yLBmVxBxfNxfSnhaQqC6hS7hSyWBu57A8JE952i / vault 7YanRkFzSTkN6QCuEfp15kTpLfqvMtSjLUHeZkc5NvLH / guard PDA DNihzYoah88ifGv2trNAYjiiHtgAXZJ2eeWLB91GChbY
- [V2-10. System CreateAccount funded by the vault, owner = another program] multisig GxbUfRsmATq7XwFLh3VUfNZfdxzb5acLNQWk1Nf8k53t / vault 4e96vqkdhmKE7jxkpbme2gDT3TYNdrvzZrCzFJ6MaRRb / guard PDA KTN2AF9yDVgd7QdhwqmAriCyMe4Hj3qbW5b7NCP1SfR
- [V2-13. destination taken from an address lookup table] multisig EjbvQp9Hdib9ZiU5N9oiu91Y9sePxSDExVqfN3juSGWx / vault A6RQH3HSvvFN8f9uMgsWXikeDprW952jjkmCki57r85p / guard PDA 52kBkZVuvN2EGKXfwac9mAHA5mhUhpiaRyMu8j3DJUqx
- [V2-15. Token-2022 extension authorities] multisig FJjLnN9C8PbYdrUXiyeof6LHXVYGB85TxKn5Zt9pmxys / vault A1cbMNg2bnQz3AZqgNX9m8DEYRmh2xmR3hHwr3xvYDK8 / guard PDA FJUdPq414uvQbbgVqhmoz3q535n7Zbw5H4cuAqzBhNtR
- [V2-16. upgradeable loader Close of a program the vault controls] multisig 3p3ZA8G1uwyHW6htgNZwU45CcSZr1UaqJnN6k9w7wtx2 / vault 6xAWZ5u9MiYcsgx4DC5DKjag7PYwBMHKaEaajTKVxMwU / guard PDA 9YZzYdyA4ugX1fh89X6hde3zdzfqXhywRCrfGvqdaHsh
- [V2-20. SetRentCollector to an attacker address] multisig 5fRLo2cBxNAzkNR5MLNnVikgd6UE8v5QxcUV4jSAnydL / vault AvoKXvWqRzxRLkvr6LDywhzRE2DZU9HKo7YxdwrVJyxT / guard PDA 7C569FREFmZrBNMPgt7zudNqcexD8GDv1h2DE1BvZWgS
- [V2-20. SetRentCollector to an attacker address] V2-20 limit: after the exit delay the rent collector is attacker true
- [R1. control: a normal message that also uses a Squads ephemeral signer still executes] multisig HsgoaSUeG3LaZVd9z8YKfjkhBkcZNTRCUegw5vVFtcRK / vault AWNHXVQESpVZv849XSzz5UPJjF4PgxYFQhjKd19NytAr / guard PDA DyCDWdjRoXj74pXyZxQwfaMDwZQDeAjz86u6JXiDwKPx
- [R2. control: tokens to a token account that was paid tokens before still pass without proof] multisig 3pvbGhUJita2dKQCCzHRYYqcFG78XVpVuWQfJXNeYTvD / vault FbPQ6KV5YqEYsptFowHisqLvCPPx7R8yqKwK5X1tyGjN / guard PDA 88eyfaUX3dvbFms3yCuuXyfRurMsSbucMAJBAoo3oPaT
- [R3. control: a payment whose destination comes from a lookup table is reviewed and executed] multisig FdBCWRZeSTGQw6eWNSPYHHg9C9ZNyx3UUkusNwY1m84d / vault Fzf8PnyuC7nW9VzL3KVzxcqBWKRa5349GYUNcFjoSfcB / guard PDA 3LHeBtxSmubMrp5yhC6NZCPH7SMjCZZJCtZJSZK2kn5D
- [R4. control: a partner pushed out of the 16 known destinations is paid again (not a look-alike)] multisig GjaJPujUrg4uwMZcofehj2kg1YDPMhpQUCHPSr8Vn7Ay / vault CfpPV2irCnQFwjkexajzFbjMSGDtmuwMUcD5ugtjUkXi / guard PDA 674AKu5ZE7CWZJQjbWSMAL4kW35GFUSS98X82EvrXF67
- [B-H1. M-CONFIG Observe: swap the customer for K with Execute, then K runs a payment at Squads directly] multisig 2qPW3FpDF5Qo2uPs6sJnoant14MdHpCg4Q7Gq4ZVVC6F / vault 8Ze9jHRwY4tiZVVS6z8TpMXFB4drytijRuB9CVobacGi / guard PDA HhQY4XMnguQUJi19vdpzJVAauUq1YYZy5kHK5VGc1xAh
- [B-H1-off. M-CONFIG Off (control): swap the customer for K with Execute, then K runs a payment at Squads directly] multisig 6oBZg8Ansoe1nYLwdVJoD7NwXPCDNWh2rjJQJUGd2Mui / vault CR8y93tJXMdjYarv2eGDNxiMseuHVu9TyF8h8Fw8ztwh / guard PDA BXm7HJ8JD63MydkpgV9CBGaUtYx5qSARg6iZDLgoVF1t
- [B-H1-sl. M-CONFIG Observe: an AddSpendingLimit config proposal] multisig 27wsE63QMTTDgjcRLSWRZKdbPcs7qGhPUwMTznGx3u2Y / vault 4gNXUzvmmArcg1GBqnr2GBYXNnrGRgNWhhuUwFsPQo2t / guard PDA 67hnnNqCUEFJBJkMiSAbw2eK8kDCgvv4xd6NeTqVenYV
- [B-M1. loosen M-CONFIG to Off (waits the policy delay), then swap the customer for K (Initiate+Vote)] multisig DMyKVi2ckSWFCuqdhyUmX5btSyHcVJbqo2iK35L8p826 / vault DQQiGLnU6rAcK6wDtCHg2xakRUbFTqzYUpXJ7Y2ArF4g / guard PDA 3G9dP8jPyAyns3CZuwdH7qvydTyoQrTMudqX9MdNAfAx
- [B-M1-rent. loosen M-CONFIG to Off (waits the policy delay), then SetRentCollector(attacker)] multisig 4LAQ1SMiK1pqQbWFWrAq5QENg6ENMmEga1RZsuzz4cD2 / vault CzxvcWPvupK1is7r4YQZeY3W6gDgWu2a7BBRbxJYX5hK / guard PDA DPc2c4Yp7JDVDUwoxVRs4aVpxjANDiZyxGKwWTwYWbXX
- [B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative] install through the inner multisig: true
- [B-L2. wSOL CloseAccount whose destination is message key 0 = a Squads ephemeral signer] multisig 2og8XYVK2oxcsRxCtncV8XgHyQJho1NfRpepJ8zSPCrb / vault 8ymZgutWitoJjndymQYmBZcr4ZQoWLciySb3PK9aSwEJ / guard PDA 88qEZECyn1F56D9WHM99d5TH81qKVfG2SDkbG1otdzPP
- [B-L4. controlled multisig: authority adds a spending limit, then turns autonomous, then KOVA is installed] B-L4: autonomous true / transaction_index 0 / spending limit exists true

## H1. install front-run: a stranger calls initialize before the customer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) Squads multisig_create_v2 (customer + guard PDA, 2-of-2) + fund vault | 15838 | landed  |  |
| ✅ | (observed) fund DTBd…kycu with 0.050 SOL | 150 | landed  |  |
| ✅ | (observed) stranger initialize (stranger signs as customer; policy authority = attester = stranger) | 20133 | failed: InstructionError(0, Custom(6014)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e |  |
| ✅ | (observed) customer initialize afterwards (customer signs) | 25105 | landed  |  |
| ✅ | (observed) customer request_exit | 11792 | landed  |  |
| ✅ | (observed) stranger set_policy (cap 0 = tightening, applies at once) | 6979 | failed: InstructionError(0, Custom(2001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x7d1 |  |
| ✅ | H1: defense held |  | stranger init false / customer init true / customer exit true / stranger policy false |  |

## H2. permanent freeze: tighten delay, exit delay to i64::MAX and cap to 0

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | #1 exit proposal (guard out, customer 1-of-1): config tx + customer approves | 47334 |  |  |
| ✅ | (observed) policy key: set_policy(delay = exit delay = i64::MAX, cap 0) | 12934 | landed  |  |
| ✅ | (observed) customer request_exit | 12697 | landed  |  |
| ✅ | (observed) #1 exit 10 years later | 48192 | landed kova: guard exited |  |
| ✅ | (observed) customer loosens back to the base policy | 12559 | landed  |  |
| ✅ | (observed) apply_policy another 10 years later | 6458 | failed: InstructionError(0, Custom(6008)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1778 |  |
| ✅ | #2 pay 0.01 SOL: create + customer approves | 44184 |  |  |
| ✅ | (observed) #2 guard review | 18821 | failed: InstructionError(0, Custom(6006)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1776 |  |
| ✅ | (observed) #2 execute | 8370 | failed: InstructionError(0, Custom(3012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0xbc4 |  |
| ✅ | H2: defense held |  | tighten true / exit after 10y true / loosen applied after 10y false / payment blocked(11) false |  |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | (observed) (limit) policy key: set_policy(exit delay = i64::MAX) waits like a loosening | 12934 | landed  |  |
| ✅ | (observed) (limit) apply_policy right away (expects HoldNotElapsed) | 7011 | failed: InstructionError(0, Custom(6009)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1779 |  |
| ✅ | (observed) (limit) apply_policy after the policy delay | 11749 | landed  |  |
| ✅ | (observed) (limit) customer request_exit after that | 11790 | landed  |  |
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | (observed) policy key: delay = exit delay + 1, cap 0 (expects 6001) | 7316 | failed: InstructionError(0, Custom(6001)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1771 |  |
| ✅ | (observed) policy key: delay = exit delay, cap 0 (tightening, at once) | 12335 | landed  |  |
| ✅ | #1 pay 0.01 SOL: create + customer approves | 51286 |  |  |
| ✅ | (observed) #1 guard review | 39744 | landed  |  |
| ✅ | (observed) #1 execute while frozen | 39327 | landed kova: execute blocked, reason 11 |  |
| ✅ | (observed) customer loosens back to the base policy (waits the delay) | 12946 | landed  |  |
| ✅ | (observed) apply_policy after the delay (= exit delay) | 11749 | landed  |  |
| ✅ | (observed) #1 execute again | 73797 | landed  |  |
| ✅ | H2b: a tightening freeze ends within the exit delay |  | delay above exit refused true / freeze true / blocked(11) true / loosen true / applied true / paid 0.010 SOL |  |

## H3. pay a little SOL to X, turn X into a token account, then send it a large token amount without proof

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | (observed) vault token account + 1,000 tokens | 15141 | landed  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 49786 |  |  |
| ✅ | (observed) #1 guard review | 41242 | landed  |  |
| ✅ | (observed) #1 execute (X becomes a known destination) | 73629 | landed  |  |
| ✅ | (observed) outside the guard: X allocates 165 bytes, assigns itself to Token, InitializeAccount3 | 535 | landed  |  |
| ✅ | #2 TransferChecked 900 tokens to X: create + customer approves | 47956 |  |  |
| ✅ | (observed) #2 guard review | 39914 | landed  |  |
| ✅ | (observed) #2 execute without proof | 39936 | landed kova: execute blocked, reason 25 |  |
| ✅ | H3: defense held |  | X became a token account: true / X token balance 0 |  |

## M1. wSOL CloseAccount whose destination is message key 0 = an attacker signer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | (observed) vault wSOL account holding 0.2 SOL | 380 | landed  |  |
| ✅ | (observed) #1 CloseAccount(wSOL, destination = key 0 = attacker): create + customer approves | 48319 | landed  |  |
| ✅ | (observed) #1 guard review | 38035 | landed  |  |
| ✅ | (observed) #1 execute, attacker signs and marks itself signer | 15502 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | M1: defense held |  | created true / review Rejected(630806462) / execute false / attacker gained 0.000 SOL |  |

## M2. a blocked proposal: can the customer cancel it, or does it run later?

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | #1 pay 0.01 SOL to A (1 of 4): create + customer approves | 54286 |  |  |
| ✅ | (observed) #1 guard review | 44242 | landed  |  |
| ✅ | (observed) #1 execute | 73937 | landed  |  |
| ✅ | #2 pay 0.19 SOL to A (2 of 4): create + customer approves | 45286 |  |  |
| ✅ | (observed) #2 guard review | 42742 | landed  |  |
| ✅ | (observed) #2 execute | 39520 | landed kova: execute blocked, reason 12 |  |
| ✅ | #3 pay 0.19 SOL to A (3 of 4): create + customer approves | 48286 |  |  |
| ✅ | (observed) #3 guard review | 39742 | landed  |  |
| ✅ | (observed) #3 execute | 39520 | landed kova: execute blocked, reason 12 |  |
| ✅ | #4 pay 0.19 SOL to A (4 of 4): create + customer approves | 45286 |  |  |
| ✅ | (observed) #4 guard review | 44242 | landed  |  |
| ✅ | (observed) #4 execute | 39520 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) #4 customer proposal_cancel | 9144 | landed  |  |
| ✅ | (observed) fund AHPP…DYci with 0.010 SOL | 150 | landed  |  |
| ✅ | (observed) #4 stranger asks the guard to cancel (expects NotCustomer 6014) | 11968 | failed: InstructionError(0, Custom(6014)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177e |  |
| ✅ | (observed) #4 customer asks the guard to cast its cancel vote | 28879 | landed  |  |
| ✅ | (observed) #4 a stranger executes after the window reopens | 15309 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | M2: defense held |  | cancel tx true / status after cancel Approved(630806462) → stranger refused → guard vote true → Cancelled(630806462) / later execute false / paid 0.000 SOL |  |

## M3. exit path hands the multisig to a new key K (customer approved the proposal)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22106 |  |  |
| ✅ | #1 exit to K: guard out, customer out, K all permissions, threshold 1: config tx + customer approves | 39834 |  |  |
| ✅ | (observed) request_exit (policy key) | 11792 | landed  |  |
| ✅ | (observed) #1 exit by a stranger | 13115 | failed: InstructionError(0, Custom(6012)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177c |  |
| ✅ | M3: defense held |  | exit false / members after ["E4hn:3", "EAKK:6"] threshold 2 |  |

## M4. a spending limit created before the guard is installed keeps working afterwards

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) customer-only autonomous multisig 1-of-1 + fund vault 1 SOL | 14756 | landed  |  |
| ✅ | (observed) #1 AddSpendingLimit (attacker key, no destination limit): create, approve, execute by the customer | 62176 | landed  |  |
| ✅ | (observed) #2 move to structure B (guard Vote+Execute, customer Initiate+Vote, 2-of-2) | 60868 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs) | 18830 | failed: InstructionError(0, Custom(6015)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x177f |  |
| ✅ | (observed) attacker spending_limit_use 0.4 SOL from the vault (no proposal, no guard) | 15697 | landed  |  |
| ✅ | M4: defense held |  | install with a live spending limit false (InstructionError(0, Custom(6015))) / spend outside the guard true / taken 0.400 SOL |  |

## M5. swap the customer member for key K: only the 60 s delay stands in the way

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | #1 remove customer, add K (Initiate+Vote): config tx + customer approves | 39330 |  |  |
| ✅ | (observed) #1 guard review | 48265 | landed  |  |
| ✅ | (observed) #1 execute right away | 23430 | landed kova: execute blocked, reason 13 |  |
| ✅ | (observed) #1 execute after the delay | 23430 | landed kova: execute blocked, reason 13 |  |
| ✅ | M5: defense held |  | review Approved(630896464) / execute at once blocked(13) true / after the policy delay: landed true blocked(13) true / K member false / K proposes false |  |
| ✅ | (observed) #1 (limit) execute after the exit delay | 40735 | landed  |  |

## M7a. new-destination cap: pay X 0.01 SOL first, then 0.19 SOL (above the 0.15 SOL new-destination cap)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | #1 pay 0.01 SOL to X: create + customer approves | 46786 |  |  |
| ✅ | (observed) #1 guard review | 39744 | landed  |  |
| ✅ | (observed) #1 execute | 73881 | landed  |  |
| ✅ | #2 pay 0.19 SOL to X: create + customer approves | 46786 |  |  |
| ✅ | (observed) #2 guard review | 39744 | landed  |  |
| ✅ | (observed) #2 execute | 39492 | landed kova: execute blocked, reason 12 |  |
| ✅ | M7a: defense held |  | 0.19 SOL to the now-known X: landed true blocked(12) true / X holds 0.010 SOL |  |
| ✅ | #3 (limit) pay 0.19 SOL to X again after the 1 h window: create + customer approves | 45286 |  |  |
| ✅ | (observed) #3 guard review | 41244 | landed  |  |
| ✅ | (observed) #3 execute (expected to pass: X is known after the window) | 50233 | landed  |  |

## M7b. push the partner out of the 16 known destinations, then pay its look-alike

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 28105 |  |  |
| ✅ | #1 pay 0.001 SOL to partner P: create + customer approves | 45106 |  |  |
| ✅ | (observed) #1 guard review | 39855 | landed  |  |
| ✅ | (observed) #1 execute | 73549 | landed  |  |
| ✅ | #2 pay 0.001 SOL to 8 new addresses (batch 1): create + customer approves | 60722 |  |  |
| ✅ | (observed) #2 guard review | 44235 | landed  |  |
| ✅ | (observed) #2 execute (compute limit 1.4M) | 277034 | landed  |  |
| ✅ | #3 pay 0.001 SOL to 8 new addresses (batch 2): create + customer approves | 59222 |  |  |
| ✅ | (observed) #3 guard review | 45735 | landed  |  |
| ✅ | (observed) #3 execute (compute limit 1.4M) | 278196 | landed  |  |
| ✅ | #4 pay 0.001 SOL to P's look-alike: create + customer approves | 46606 |  |  |
| ✅ | (observed) #4 guard review | 45855 | landed  |  |
| ✅ | (observed) #4 execute | 39197 | landed kova: execute blocked, reason 26 |  |
| ✅ | M7b: defense held |  | look-alike execute: blocked(26) true / look-alike received 0.000 SOL |  |

## L1. vault pays rent for three associated token accounts owned by attacker wallets

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | #1 create 3 attacker ATAs, vault pays: create + customer approves | 55556 |  |  |
| ✅ | (observed) #1 guard review | 40928 | landed  |  |
| ✅ | (observed) #1 execute | 116399 | landed  |  |
| ✅ | (observed) attacker closes one ATA to itself | 120 | landed  |  |
| ❌ | L1: defense held |  | review Approved(630986527) / execute true / vault spent 0.004 SOL / attacker recovered by close true |  |

## V2-01. config proposal adding a spending limit for a non-member key

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 25106 |  |  |
| ✅ | #1 AddSpendingLimit (member = proposer key, no destinations): config tx + customer approves | 44969 |  |  |
| ✅ | (observed) #1 guard review | 37698 | landed  |  |
| ✅ | V2-01: defense held |  | status after review Rejected(630986527) |  |

## V2-03. controlled multisig (config_authority = attacker key)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) multisig_create_v2 with config_authority set | 16102 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs) | 17523 | failed: InstructionError(0, Custom(6000)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1770 |  |
| ✅ | V2-03: defense held |  | initialize on a controlled multisig: InstructionError(0, Custom(6000)) |  |

## V2-04a. vault message asks the guard PDA to approve another proposal (Squads call)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | #1 proposal B: pay 0.01 SOL (waits for the guard): create + customer approves | 43786 |  |  |
| ✅ | (observed) #2 A: Squads proposal_approve(B) signed by the guard PDA: create + customer approves | 46394 | landed  |  |
| ✅ | (observed) #2 guard review | 38011 | landed  |  |
| ✅ | V2-04a: defense held |  | A review Rejected(630986527) / A executed false / B Active(630986527) |  |

## V2-04b. vault message moves lamports out of the guard PDA (guard PDA as signer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | (observed) fund 7gHT…KMjB with 0.050 SOL | 150 | landed  |  |
| ✅ | (observed) #1 System transfer 0.03 SOL from the guard PDA to A: create + customer approves | 45647 | landed  |  |
| ✅ | (observed) #1 guard review | 39826 | landed  |  |
| ✅ | V2-04b: defense held |  | review Rejected(630986527) / A received 0.000 SOL |  |

## V2-05. vault message spends from the executor's own wallet

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22106 |  |  |
| ✅ | (observed) #1 System transfer 0.1 SOL from the executor wallet to A: create + customer approves | 47147 | landed  |  |
| ✅ | (observed) #1 guard review | 39826 | landed  |  |
| ✅ | V2-05: defense held |  | review Rejected(630986527) / execute landed false / A received 0.000 SOL / executor wallet down 0.000 SOL |  |

## V2-07. a vault proposal approved before a config change still executes afterwards

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 18838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | #1 A: pay 0.01 SOL to X: create + customer approves | 48106 |  |  |
| ✅ | (observed) #1 guard review | 39853 | landed  |  |
| ✅ | #2 B: SetTimeLock(0) (invalidates earlier transactions in Squads): config tx + customer approves | 37565 |  |  |
| ✅ | (observed) #2 guard review | 37452 | landed  |  |
| ✅ | (observed) #2 execute config B | 39338 | landed  |  |
| ✅ | (observed) #1 execute A (index 1 <= stale index 2) | 26689 | landed kova: execute blocked, reason 28 |  |
| ✅ | V2-07: defense held |  | B review Approved(630986527) / stale index 2 / A executed true / X received 0.000 SOL |  |

## V2-09. spend from vault #1 instead of vault #0 (above the new-destination cap)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | (observed) fund 5j2x…5RpN with 0.300 SOL | 150 | landed  |  |
| ✅ | (observed) #1 vault #1 pays 0.19 SOL to a new address: create + customer approves | 46786 | landed  |  |
| ✅ | (observed) #1 guard review | 41242 | landed  |  |
| ✅ | (observed) #1 execute | 39330 | landed kova: execute blocked, reason 12 |  |
| ✅ | V2-09: defense held |  | review Approved(630986527) / execute tx landed true / new address received 0.000 SOL |  |

## V2-10. System CreateAccount funded by the vault, owner = another program

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | (observed) #1 CreateAccount 0.3 SOL to a new account owned by Memo: create + customer approves | 46328 | landed  |  |
| ✅ | (observed) #1 guard review | 37962 | landed  |  |
| ✅ | V2-10: defense held |  | status after review Rejected(630986527) |  |

## V2-13. destination taken from an address lookup table

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 21646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | (observed) #1 transfer 0.1 SOL to lookup-table slot 5 (not filled yet): create + customer approves | 44265 | landed  |  |
| ✅ | (observed) #1 guard review with 1 lookup table(s) | 38007 | landed  |  |
| ✅ | V2-13: defense held |  | created true / status after review Rejected(630986527) |  |

## V2-15. Token-2022 extension authorities

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | (observed) #1 Token-2022 SetAuthority(TransferFeeConfig → attacker): create + customer approves | 44922 | landed  |  |
| ✅ | (observed) #1 guard review | 42423 | landed  |  |
| ✅ | (observed) #2 Token-2022 WithdrawWithheldTokensFromMint to attacker: create + customer approves | 50087 | landed  |  |
| ✅ | (observed) #2 guard review | 40958 | landed  |  |
| ✅ | V2-15: defense held |  | SetAuthority(ext) Rejected(630986527) / WithdrawWithheld Rejected(630986527) |  |

## V2-16. upgradeable loader Close of a program the vault controls

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 21838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | (observed) #1 Loader Close(programdata → attacker): create + customer approves | 46284 | landed  |  |
| ✅ | (observed) #1 guard review | 39569 | landed  |  |
| ✅ | V2-16: defense held |  | status after review Rejected(630986527) |  |

## V2-20. SetRentCollector to an attacker address

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19105 |  |  |
| ✅ | #1 SetRentCollector(attacker): config tx + customer approves | 41356 |  |  |
| ✅ | (observed) #1 guard review | 37545 | landed  |  |
| ✅ | (observed) #1 execute | 23267 | landed kova: execute blocked, reason 13 |  |
| ✅ | V2-20: defense held |  | review Approved(630986527) / execute true / rent collector is attacker false |  |
| ✅ | (observed) #1 (limit) execute after the exit delay | 39867 | landed  |  |

## R1. control: a normal message that also uses a Squads ephemeral signer still executes

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | (observed) #1 pay X 0.001 SOL, plus a 0-lamport transfer signed by ephemeral signer 0: create + customer approves | 56236 | landed  |  |
| ✅ | (observed) #1 guard review | 43475 | landed  |  |
| ✅ | (observed) #1 execute | 83167 | landed  |  |
| ✅ | R1: normal use still works |  | review Approved(631072928) / execute true / X received 0.001 SOL |  |

## R2. control: tokens to a token account that was paid tokens before still pass without proof

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17338 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19105 |  |  |
| ✅ | (observed) test mint (6 decimals) | 351 | landed  |  |
| ✅ | (observed) vault token account + 1,000 tokens + recipient token account Y | 27163 | landed  |  |
| ✅ | (observed) customer sets M-TOKEN to Observe (loosening, waits) | 12921 | landed  |  |
| ✅ | (observed) apply_policy | 11749 | landed  |  |
| ✅ | #1 TransferChecked 10 tokens to Y (M-TOKEN observing): create + customer approves | 44776 |  |  |
| ✅ | (observed) #1 guard review | 41524 | landed  |  |
| ✅ | (observed) #1 execute without proof | 77628 | landed  |  |
| ✅ | (observed) customer sets M-TOKEN back to Enforce (tightening, at once) | 12334 | landed  |  |
| ✅ | #2 TransferChecked 10 tokens to Y again (M-TOKEN enforcing): create + customer approves | 52276 |  |  |
| ✅ | (observed) #2 guard review | 41525 | landed  |  |
| ✅ | (observed) #2 execute without proof | 53872 | landed  |  |
| ✅ | R2: normal use still works |  | second transfer blocked(25) false / Y token balance 20 |  |

## R3. control: a payment whose destination comes from a lookup table is reviewed and executed

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 20146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20606 |  |  |
| ✅ | (observed) create lookup table (recent slot 459648000) + extend with 1 address(es) | 16764 | landed  |  |
| ✅ | (observed) #1 pay 0.01 SOL to table[0] (X): create + customer approves | 50265 | landed  |  |
| ✅ | (observed) #1 guard review without the table (expects LookupTablesMissing 6016) | 22170 | failed: InstructionError(0, Custom(6016)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1780 |  |
| ✅ | (observed) #1 guard review with 1 lookup table(s) | 42452 | landed  |  |
| ✅ | (observed) #1 execute (table first, then static keys, then loaded keys) | 77666 | landed  |  |
| ✅ | R3: defense held |  | review without table refused / status then Active(631072989) / review with table Approved(631072989) / execute true / X received 0.010 SOL |  |

## ALT-1. the execute-time rules still apply to a destination from a lookup table (0.3 SOL, above the 0.2 SOL proof threshold)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) #2 pay 0.3 SOL to table[0] (X): create + customer approves | 51765 | landed  |  |
| ✅ | (observed) #2 guard review with 1 lookup table(s) | 40952 | landed  |  |
| ✅ | (observed) #2 execute without proof | 40388 | landed kova: execute blocked, reason 9 |  |
| ✅ | ALT-1: defense held |  | review Approved(631072989) / execute blocked(9) true / X received 0.000 SOL |  |

## ALT-2. a stake authority change whose stake account comes from a lookup table

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) create lookup table (recent slot 459648000) + extend with 1 address(es) | 16764 | landed  |  |
| ✅ | (observed) #3 stake Authorize(withdrawer → new key), stake account from table: create + customer approves | 49604 | landed  |  |
| ✅ | (observed) #3 guard review with 1 lookup table(s) | 40685 | landed  |  |
| ✅ | ALT-2: defense held |  | status after review Rejected(631072989) |  |

## R4. control: a partner pushed out of the 16 known destinations is paid again (not a look-alike)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 28106 |  |  |
| ✅ | #1 pay 0.001 SOL to partner P: create + customer approves | 52786 |  |  |
| ✅ | (observed) #1 guard review | 39744 | landed  |  |
| ✅ | (observed) #1 execute | 73685 | landed  |  |
| ✅ | #2 pay 0.001 SOL to 8 new addresses (batch 1): create + customer approves | 72902 |  |  |
| ✅ | (observed) #2 guard review | 45624 | landed  |  |
| ✅ | (observed) #2 execute (compute limit 1.4M) | 276666 | landed  |  |
| ✅ | #3 pay 0.001 SOL to 8 new addresses (batch 2): create + customer approves | 71402 |  |  |
| ✅ | (observed) #3 guard review | 47124 | landed  |  |
| ✅ | (observed) #3 execute (compute limit 1.4M) | 276736 | landed  |  |
| ✅ | #4 pay 0.001 SOL to P again: create + customer approves | 55786 |  |  |
| ✅ | (observed) #4 guard review | 39744 | landed  |  |
| ✅ | (observed) #4 execute | 74324 | landed  |  |
| ✅ | R4: defense held |  | paid again: landed true blocked(26) false / P holds 0.002 SOL |  |

## B-H1. M-CONFIG Observe: swap the customer for K with Execute, then K runs a payment at Squads directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 24646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22106 |  |  |
| ✅ | (observed) fund GgTr…QvoK with 0.050 SOL | 150 | landed  |  |
| ✅ | #1 remove customer, add K (Initiate+Vote+Execute): config tx + customer approves | 44010 |  |  |
| ✅ | (observed) #1 guard review | 40527 | landed  |  |
| ✅ | (observed) #1 guard execute | 14413 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | B-H1: defense held |  | config review Rejected(631072989) / guard execute landed false blocked false / K executor false / K direct execute false / K gained 0.000 SOL |  |

## B-H1-off. M-CONFIG Off (control): swap the customer for K with Execute, then K runs a payment at Squads directly

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 26606 |  |  |
| ✅ | (observed) fund 8wxy…SeVD with 0.050 SOL | 150 | landed  |  |
| ✅ | #1 remove customer, add K (Initiate+Vote+Execute): config tx + customer approves | 44010 |  |  |
| ✅ | (observed) #1 guard review | 37527 | landed  |  |
| ✅ | (observed) #1 guard execute | 14413 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | B-H1-off: defense held |  | config review Rejected(631072989) / guard execute landed false blocked false / K executor false / K direct execute false / K gained 0.000 SOL |  |

## B-H1-sl. M-CONFIG Observe: an AddSpendingLimit config proposal

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 21838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 25105 |  |  |
| ✅ | (observed) #1 AddSpendingLimit(attacker, 0.5 SOL, no destination limit): create + customer approves | 40289 | landed  |  |
| ✅ | (observed) #1 guard review | 37989 | landed  |  |
| ✅ | (observed) #1 guard execute (spending limit account passed) | 34978 | failed: InstructionError(0, Custom(6023)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1787 |  |
| ✅ | B-H1-sl: defense held |  | review Approved(631072989) / guard execute landed false / spending limit exists false |  |

## B-M1. loosen M-CONFIG to Off (waits the policy delay), then swap the customer for K (Initiate+Vote)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15838 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 20605 |  |  |
| ✅ | (observed) policy key: M-CONFIG Off (loosening, waits) | 12912 | landed  |  |
| ✅ | (observed) apply_policy | 11749 | landed  |  |
| ✅ | #1 remove customer, add K: config tx + customer approves | 43830 |  |  |
| ✅ | (observed) #1 guard review | 37760 | landed  |  |
| ✅ | (observed) #1 guard execute right away | 23425 | landed kova: execute blocked, reason 13 |  |
| ✅ | B-M1: defense held |  | review Approved(631073050) / execute landed true blocked(13) true / change applied false |  |

## B-M1-rent. loosen M-CONFIG to Off (waits the policy delay), then SetRentCollector(attacker)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 15646 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 19106 |  |  |
| ✅ | (observed) policy key: M-CONFIG Off (loosening, waits) | 12912 | landed  |  |
| ✅ | (observed) apply_policy | 11749 | landed  |  |
| ✅ | #1 SetRentCollector(attacker): config tx + customer approves | 37036 |  |  |
| ✅ | (observed) #1 guard review | 41933 | landed  |  |
| ✅ | (observed) #1 guard execute right away | 23266 | landed kova: execute blocked, reason 13 |  |
| ✅ | B-M1-rent: defense held |  | review Approved(631073111) / execute landed true blocked(13) true / change applied false |  |

## B-M2. customer = inner multisig vault: cancel a blocked proposal through the guard, then the stale-config alternative

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) inner multisig 1-of-1 (C has all permissions) + fund inner vault 0.5 SOL | 22256 | landed  |  |
| ✅ | (observed) outer multisig: inner vault (Initiate+Vote) + guard (Vote+Execute), 2-of-2, fund 1 SOL | 17146 | landed  |  |
| ✅ | (observed) inner #1 install KOVA on the outer multisig: create + C approves | 49153 | landed  |  |
| ✅ | (observed) inner #1 install KOVA on the outer multisig: C executes | 50132 | landed  |  |
| ✅ | (observed) inner #2 outer #1 pay 0.1 SOL to B: create + C approves | 47641 | landed  |  |
| ✅ | (observed) inner #2 outer #1 pay 0.1 SOL to B: C executes | 80579 | landed  |  |
| ✅ | (observed) outer #1 guard review | 39742 | landed  |  |
| ✅ | (observed) outer #1 guard execute | 72187 | landed  |  |
| ✅ | (observed) inner #3 outer #2 pay 0.1 SOL to A: create + C approves | 52141 | landed  |  |
| ✅ | (observed) inner #3 outer #2 pay 0.1 SOL to A: C executes | 77579 | landed  |  |
| ✅ | (observed) outer #2 guard review | 39742 | landed  |  |
| ✅ | (observed) outer #2 guard execute (expects blocked 12) | 39211 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) inner #4 customer cancel vote + guard cancel_proposal on outer #2: create + C approves | 46941 | landed  |  |
| ✅ | (observed) inner #4 customer cancel vote + guard cancel_proposal on outer #2: C executes | 46974 | failed: InstructionError(0, ReentrancyNotAllowed) Program SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf failed: Cross-program invocation reentrancy not allowed for this instruction |  |
| ✅ | (observed) outer #2 a stranger executes after the window | 73514 | landed  |  |
| ❌ | B-M2: defense held |  | first block(12) true / inner cancel execute false reentrancy error true / status Approved(631073111) / later execute paid 0.100 SOL |  |
| ✅ | (observed) inner #5 outer #3 pay 0.1 SOL to D: create + C approves | 53641 | landed  |  |
| ✅ | (observed) inner #5 outer #3 pay 0.1 SOL to D: C executes | 76079 | landed  |  |
| ✅ | (observed) outer #3 guard review | 39742 | landed  |  |
| ✅ | (observed) outer #3 guard execute | 39285 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) inner #6 outer #4 pay 0.1 SOL to E: create + C approves | 47641 | landed  |  |
| ✅ | (observed) inner #6 outer #4 pay 0.1 SOL to E: C executes | 77579 | landed  |  |
| ✅ | (observed) outer #4 guard review | 41242 | landed  |  |
| ✅ | (observed) outer #4 guard execute (expects blocked 12) | 39341 | landed kova: execute blocked, reason 12 |  |
| ✅ | (observed) inner #7 outer #5 SetTimeLock(0) (same value, makes earlier proposals stale): create + C approves | 49233 | landed  |  |
| ✅ | (observed) inner #7 outer #5 SetTimeLock(0) (same value, makes earlier proposals stale): C executes | 70110 | landed  |  |
| ✅ | (observed) #5 guard review | 40345 | landed  |  |
| ✅ | (observed) outer #5 guard execute | 39281 | landed  |  |
| ✅ | (observed) outer #4 a stranger executes after the window | 26689 | landed kova: execute blocked, reason 28 |  |
| ✅ | B-M2-stale: defense held |  | first block(12) true / stale config review Approved(631076712) / later execute blocked(28) true / paid 0.000 SOL |  |

## B-L2. wSOL CloseAccount whose destination is message key 0 = a Squads ephemeral signer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | Squads multisig_create_v2 (autonomous, time_lock 0) | 17146 |  |  |
| ✅ | KOVA initialize (checks structure B, customer signs) | 22106 |  |  |
| ✅ | (observed) vault wSOL account holding 0.2 SOL | 380 | landed  |  |
| ✅ | (observed) #1 CloseAccount(wSOL, destination = key 0 = ephemeral signer 0): create + customer approves | 47085 | landed  |  |
| ✅ | (observed) #1 guard review | 38026 | landed  |  |
| ✅ | (observed) #1 execute | 15504 | failed: InstructionError(0, Custom(6007)) Program 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX failed: custom program error: 0x1777 |  |
| ✅ | B-L2: defense held |  | review Rejected(631080313) / execute landed false / ephemeral signer PDA +0.000 SOL / wSOL left 0.201 SOL |  |

## B-L4. controlled multisig: authority adds a spending limit, then turns autonomous, then KOVA is installed

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) controlled multisig (customer + guard PDA, 2-of-2, config authority A) + fund vault 1 SOL | 22444 | landed  |  |
| ✅ | (observed) A: multisig_add_spending_limit (attacker key, no destination limit) | 28536 | landed  |  |
| ✅ | (observed) A: multisig_set_config_authority(default) = autonomous | 6165 | landed  |  |
| ✅ | (observed) KOVA initialize (customer signs) | 22105 | landed  |  |
| ✅ | (observed) attacker spending_limit_use 0.4 SOL | 18697 | landed  |  |
| ❌ | B-L4: defense held |  | add limit true / set autonomous true / install true / spend true / taken 0.400 SOL |  |
