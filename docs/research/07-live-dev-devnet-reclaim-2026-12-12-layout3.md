# KOVA 12-12 devnet reclaim (records, configs after exit, the exited scene vault) — 개발 모드(대기 단축)

chain: devnet · steps 55 · pass 55 · fail 0

Squads v4 SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf · KOVA guard 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX

> 개발 모드(대기 단축): 가드를 `--features dev`로 빌드해 하한을 대기 10 초, 탈출 120 초로 줄여 찍은 실측이다. 운영 빌드의 하한(대기 60 초, 탈출 24 시간)은 그대로다.

- [reclaim 1. close the review records of finished proposals (rent back to the payer)] reclaim: 51 records closed, rent 39660150 lamports back to the payer
- [reclaim 2. close the config and book of guards that exited (rent back to the install payer)] reclaim: config + book rent 24642750 lamports back to the payer
- [reclaim 3. the scene 1-12 vault after its exit: the customer (1-of-1) withdraws to the payer] state multisig RBdVusNRbDH6BCtZpHvgnJY8VNjLqyGqqs2dHx5G55H vault GNf8a5MUz1h4W1f9qtdwmbRg29AWXyiSewRmVCFcEAq6 holds 610000000 lamports, guard still a member false
- [reclaim 3. the scene 1-12 vault after its exit: the customer (1-of-1) withdraws to the payer] reclaim: payer 329963111 → 1002325286 lamports (+672362175 lamports, fees included)

## reclaim 1. close the review records of finished proposals (rent back to the payer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) N2nQM6… #1 (Executed(1797054249)) close_record | 12532 | landed  | [tx](https://explorer.solana.com/tx/3iW4dWVYUsJoB8USR8Q36ZBkbUeSvZTQaYH5aP8QiTZGWAKE3VitAtmggxey3oSBFctHBV5QFVTdibtCFAEgL2cp?cluster=devnet) |
| ✅ | (observed) 2LJGfj… #1 (Rejected(1797053926)) close_record | 17073 | landed  | [tx](https://explorer.solana.com/tx/2goQXM5qpc13Dqz6GTmNG9XfSXUisTMTfXKV2TBYmckUfGLEwspCipMwPqpXDdjR6CJMMn2HNhVaw72G2JHXAYag?cluster=devnet) |
| ✅ | (observed) 2TbpsZ… #1 (Executed(1797053948)) close_record | 21532 | landed  | [tx](https://explorer.solana.com/tx/biLF1HR3Bd5jJsSYs6DDFW3wxn4R9FLMJjq2ajKag41saU5BmUtrX7LDGVTQFnYoSsrCVQgdyQtyeUje7UBjbAj?cluster=devnet) |
| ✅ | (observed) 4Bg5ow… #6 (Executed(1797054989)) close_record | 21532 | landed  | [tx](https://explorer.solana.com/tx/4TQujF6wjrJqfmKauj9WQVtiExV53hLWribJBEBd8snberBYPJPG8ASRd8BxRC6mqJfSCxwNT4rpTz216RQM15Qa?cluster=devnet) |
| ✅ | (observed) 4Bg5ow… #8 (Executed(1797054998)) close_record | 18532 | landed  | [tx](https://explorer.solana.com/tx/2dg6QGHCsJUotGpHbChrxDanLhEXG5NJso1kuWthAXbk3RV8cWcmmzQgzfmmd1g6gv4shyamsTvgFrDGGftQn3G4?cluster=devnet) |
| ✅ | (observed) 4Bg5ow… #4 (Rejected(1797054982)) close_record | 14073 | landed  | [tx](https://explorer.solana.com/tx/2buzA8hUYxCfGqyenYDN1sTXT6nuHAtsWpPX4hbGoKmF65QSJAc7ZRCBxgGbgQsFLcNm3xVefCuja2ULT3HoyJM2?cluster=devnet) |
| ✅ | (observed) 4Bg5ow… #1 (Executed(1797054972)) close_record | 15532 | landed  | [tx](https://explorer.solana.com/tx/iRvSBR3mnEoxYzHd5YJcw6HdoEmWKqqCkCFWtxTVZAyCbxUpS3KaLapRUb88LUD3FvaKNbHUFYqMpZMjB8o8d1b?cluster=devnet) |
| ✅ | (observed) 4Bg5ow… #2 (Rejected(1797054976)) close_record | 14073 | landed  | [tx](https://explorer.solana.com/tx/3UvQhkNgBrTpYScXVmbzgP3TtPn8wtFgjLv3fNyRGtYkZ7yvTCTz9Me7uMvpCHCZzMbdoTJVPwTbqSHe67CJugin?cluster=devnet) |
| ✅ | (observed) 4Bg5ow… #3 (Rejected(1797054979)) close_record | 14073 | landed  | [tx](https://explorer.solana.com/tx/53YUGAC1ky9xiQ1UPCbgLeftcsLy1fdE2RzNAstushd7DXR3TLbvuZPHqQJxxRRqdKbthGCNTCE7M3JLCPw6F5Kb?cluster=devnet) |
| ✅ | (observed) 4Bg5ow… #5 (Rejected(1797054985)) close_record | 15573 | landed  | [tx](https://explorer.solana.com/tx/nFwfsEg3R8Kh8KbPaidYJ9hc5ooxUqSMsUD9TJ3xA43Yw5J5uJwDMUkKZko8eJzG3AqUQECeMbA3GtaaKzP8XWk?cluster=devnet) |
| ✅ | (observed) 4jJxES… #1 (Executed(1797053905)) close_record | 17032 | landed  | [tx](https://explorer.solana.com/tx/53YJ1ZjCeCrwnmM9Q3SwRR4XiA5LnMVBEX7i8fhvvocE6LKFAtMnmVAjyTE92RqjSuJRVSprtrKapd7ZRX5frp7A?cluster=devnet) |
| ✅ | (observed) 5dzPJG… #3 (Executed(1797055022)) close_record | 14032 | landed  | [tx](https://explorer.solana.com/tx/59n8dp6pqyd7SiWJCA3soCM1R7erNy15DJqM5NspvR1Q4eJVpEJXm17QZaKhVj4itvisce4QQFkVApdB37gkoGYc?cluster=devnet) |
| ✅ | (observed) 5dzPJG… #1 (Executed(1797055008)) close_record | 14032 | landed  | [tx](https://explorer.solana.com/tx/4KcdqDUdn7eHB4gK7p6mrS8rNcNU2mGCx4Yvv5W9LJpqw9UGvZzAxJ7HHp2Zp5q5qU4ZXG1aMk8N2B3T6cH4CZZa?cluster=devnet) |
| ✅ | (observed) 5dzPJG… #4 (Rejected(1797055025)) close_record | 14073 | landed  | [tx](https://explorer.solana.com/tx/3UCUtx3DwvuGbu7aKvdvfKp9zT4qY5rzYafHFFexV5epMShWZeZfopenLnFMUzMNUvRLJymekSQkUcwc5CV7brd6?cluster=devnet) |
| ✅ | (observed) 5qic1P… #3 (Rejected(1797054659)) close_record | 14073 | landed  | [tx](https://explorer.solana.com/tx/61yfjYpSurQ2Yh8S7Ac7qPpPPkhTfLMAqUgvhd9RRqoN7TJuiWqYia8jjLEaiZr8YDq7keA1VTtxsTjt1ZkFQghc?cluster=devnet) |
| ✅ | (observed) 5qic1P… #10 (Executed(1797054831)) close_record | 14032 | landed  | [tx](https://explorer.solana.com/tx/2i1RGLu1PJF9Ha9bKN49bVfRhcZoCyyDe9xwBnCn3G1VDcciHfrFsenCiVDoTLQZ6d78xabTxNCwpupRYpKLsN3b?cluster=devnet) |
| ✅ | (observed) 5qic1P… #6 (Rejected(1797054668)) close_record | 14073 | landed  | [tx](https://explorer.solana.com/tx/31TgPSvfHkBZXnT668z3RXVqRnCrXwheyjniZzN4RJtLcE5daM1khm8Je6S21uxRMvAwjEsGY4uJBc7hVA7b2ykd?cluster=devnet) |
| ✅ | (observed) 5qic1P… #1 (Rejected(1797054651)) close_record | 14073 | landed  | [tx](https://explorer.solana.com/tx/4SKiGYtsWFQJ6CM7tz8ezKFdNDMWWFtwMpH4cdZNvVzAZd99A2pPbiuftyUBNNxn43DCerGVpsfXnkTjfjnwp23P?cluster=devnet) |
| ✅ | (observed) 5qic1P… #2 (Rejected(1797054655)) close_record | 14073 | landed  | [tx](https://explorer.solana.com/tx/5W3agyLautNQAyZgjw1T542525HSNJ6x8cFatumhK5Vx4WSooLgTcc9nEgDxbbwPkSwXkuPVNkP96hmtGHB8iAhM?cluster=devnet) |
| ✅ | (observed) 5qic1P… #4 (Rejected(1797054662)) close_record | 14073 | landed  | [tx](https://explorer.solana.com/tx/2K8DLARYduwZCQbXfTyZgdiYRe9SCQybgfgRZhRXVm28Pwcp9iqRy7LaSaymSC6uTqUGtMHaVxMywvVCHMXMXXcp?cluster=devnet) |
| ✅ | (observed) 5qic1P… #9 (Executed(1797054688)) close_record | 17032 | landed  | [tx](https://explorer.solana.com/tx/5f9os36v1ZHcZ3spbWAwUux1stqHXifEFr6ECPXzvYVsBotCYccHpCEosGPSU19m4HzvsoJpSPgZqVwvgDk6jpd8?cluster=devnet) |
| ✅ | (observed) 5qic1P… #7 (Executed(1797054675)) close_record | 18532 | landed  | [tx](https://explorer.solana.com/tx/6uvdWgEMgsbGA9FgLWnSzyrC8XEYX8Q4ugXZgC9vv8aRfxzqrFz1WgGAdVXafy5WijPKQarmCkPFbAycKoCkCQd?cluster=devnet) |
| ✅ | (observed) 5vVxsr… #1 (Rejected(1797054255)) close_record | 14073 | landed  | [tx](https://explorer.solana.com/tx/3b9deujdteXWM5HzAaH2acJYWPQCtecyLM7cGqeVtSwtPWogjMrsn7iZ12kbRuXuNGVJQePFKEVd8Cvh99JoYHBt?cluster=devnet) |
| ✅ | (observed) 9MjhPg… #5 (Executed(1797053890)) close_record | 12532 | landed  | [tx](https://explorer.solana.com/tx/2gDyEo7LZpHeKRNEuDv5pUKA3dBuzKWzJDs3ZisiF3AQpikrSHoK1Wfa5qmLbsyYEDeBVfJGeKT1vaJ9f1DdmVLm?cluster=devnet) |
| ✅ | (observed) 9MjhPg… #4 (Executed(1797053784)) close_record | 18532 | landed  | [tx](https://explorer.solana.com/tx/5jJvBwjQiYo7AccJFtt4dgdLgmKBCj5R7yhNhnaGBJFrkc8qmkYiDkqV5xLx5FAcRXvwtz9aWG7up1DohB7MmyyL?cluster=devnet) |
| ✅ | (observed) 9MjhPg… #3 (Executed(1797053780)) close_record | 14032 | landed  | [tx](https://explorer.solana.com/tx/4AihNZEQ9aJ4mwina4UCcrC89DXDbW6PUej8sp3DxZnw6Z4o6fJ1LSH9nsNkjjzo5A48uessD1QccojivkViniJJ?cluster=devnet) |
| ✅ | (observed) 9MjhPg… #2 (Executed(1797053575)) close_record | 14032 | landed  | [tx](https://explorer.solana.com/tx/2xwvit9JSQGpc8qFPzSbfx2ANV3iGVXeJvSvB7ioEXpZc8wZFJMUdipvpZwhQgetVDFhpcHMg2TwivtgW8DRJ34o?cluster=devnet) |
| ✅ | (observed) 9MjhPg… #1 (Executed(1797053269)) close_record | 14032 | landed  | [tx](https://explorer.solana.com/tx/46bWf9r1CWeU3GZFn4CfVhi9SPHPMSLNhiXbKaF5ANeRse7taTfaHyUYg7GsGp65jjVQ2EQhHPjBYaMusxSQ7Uea?cluster=devnet) |
| ✅ | (observed) 9pBazj… #1 (Rejected(1797055313)) close_record | 14073 | landed  | [tx](https://explorer.solana.com/tx/2Y9gxBQrtxmNFhWK825YioWXSXzy1m6sVsnxpktEdK16xbRyyh7HJ1Z6eeasM6BCbFMQNoqkTZ8ihEH7G3gc5Gb4?cluster=devnet) |
| ✅ | (observed) B8hswg… #1 (Executed(1797053961)) close_record | 12532 | landed  | [tx](https://explorer.solana.com/tx/3JPudGYvPtj4baGgnsR6DebqSXKu6UK9JrkhjGDxDJ4gkMebrpKuWU6zbm4SLJACsNj5poWkzByKq3htD9q2GZmm?cluster=devnet) |
| ✅ | (observed) BYqsWH… #1 (Rejected(1797054263)) close_record | 15573 | landed  | [tx](https://explorer.solana.com/tx/njymtwQ9X4qXaYBpiQJqEY2oeXmzFKqAm83WbKCx7NeVoYyx7ys7z2gEMg1jEtkcYLaKAwuo97pyxPos1y6Z1jz?cluster=devnet) |
| ✅ | (observed) BqkcBL… #4 (Rejected(1797054294)) close_record | 13612 | landed  | [tx](https://explorer.solana.com/tx/3avJfCLBsiucn2FPgrXR42n7v7A3sXo7tD4m4UM76VsngTpUSz9noTD1Z4vSWNmAr2VJr9vxc2LWv6gSfWtVmTCb?cluster=devnet) |
| ✅ | (observed) BqkcBL… #6 (Approved(1797054300)) close_record | 15112 | landed  | [tx](https://explorer.solana.com/tx/tPP23Y1X92Qqb1X3ENsEgnFxbR5UmZ3EMutUQJ5ntoFMAgfaXJBWQXQRwqkoQQNW3h3dgNBz7bQmJULkbvcpLau?cluster=devnet) |
| ✅ | (observed) BqkcBL… #5 (Rejected(1797054297)) close_record | 15112 | landed  | [tx](https://explorer.solana.com/tx/2zBGcRcpGg9k5MGi6eEmiBnfABvU5Cu3SUKiJby4fcpwf87cDPmgz5Bw9NC7jDvHtnLiGk2rJedvdcadsksixGbK?cluster=devnet) |
| ✅ | (observed) BqkcBL… #1 (Executed(1797054274)) close_record | 18112 | landed  | [tx](https://explorer.solana.com/tx/5mMeCV1zSJbCkJRyBQUZvk55WfrMZZwvzL7KcvnYEspyd3BPnpMFdM5QTfZWw2S42vE33HEySB63ynCP7ZapZJJz?cluster=devnet) |
| ✅ | (observed) BqkcBL… #3 (Rejected(1797054283)) close_record | 15112 | landed  | [tx](https://explorer.solana.com/tx/2UzJkrtm34NQdz2zytRHjVSRT6SJK2ZVj365p7sNNdEbwZm7XzLr1HruAwVcD35NViCjigE5RdsFxbjjjEyUHrWX?cluster=devnet) |
| ✅ | (observed) BqkcBL… #8 (Executed(1797054316)) close_record | 13612 | landed  | [tx](https://explorer.solana.com/tx/3RCopo8KVuKN4x6mpyXiuPEM2gGBgPKFJXbeswprMZwR3RwD9CtRm4Pt91Q2UBP9kjv3LQx6NasfdLqYbJmtLWTb?cluster=devnet) |
| ✅ | (observed) BqkcBL… #7 (Executed(1797054311)) close_record | 13612 | landed  | [tx](https://explorer.solana.com/tx/2FWGBkVoMVjhqx6iEQ29roTujgz7mGqzhEPBLZK1YWnkykG4aSTP5pPgJzgVUWMNQKfaMRz32sGGiYYv1FY3KZMx?cluster=devnet) |
| ✅ | (observed) BqkcBL… #10 (Executed(1797054471)) close_record | 13612 | landed  | [tx](https://explorer.solana.com/tx/yGe8kdnznyPfyRvMDQXi5Df2sGmwt4YXXarTGky6MVJxsnzMUsp1ZHx1mX5MNb9f9PfnuitoiAtAssSFJ9LKH7d?cluster=devnet) |
| ✅ | (observed) BqkcBL… #9 (Approved(1797054319)) close_record | 18112 | landed  | [tx](https://explorer.solana.com/tx/Np6UyogZPAo5VfphydGM7uRuYtk8ngbM1L62UufjwqQ7ch9frWt2znu21TCNEPkAFn22DPfjcyCwBMRjpW98K1B?cluster=devnet) |
| ✅ | (observed) BqkcBL… #2 (Rejected(1797054279)) close_record | 15112 | landed  | [tx](https://explorer.solana.com/tx/53s6u3fwQTG3r8AVwfDufEYDuvW2yKGb3VkVE5vKLuYw3rroyF92hPpxYJzWZZvP3KV1NBsiiuyJigZfZ9wmmTED?cluster=devnet) |
| ✅ | (observed) CGP1BV… #1 (Executed(1797053261)) close_record | 14071 | landed  | [tx](https://explorer.solana.com/tx/5GseVa7rYLjFQcq9c8rh5auLhV7p4wyqqnxEhEUr3fjGijwSBMXibPhYhchXS7H2JYHfGDRxKCfjbcgDurxRoe7g?cluster=devnet) |
| ✅ | (observed) DTmDF9… #1 (Cancelled(1797055404)) close_record | 18650 | landed  | [tx](https://explorer.solana.com/tx/3NBLvzBXadtGJfCmHGoFoiNzNwXjGQH5pxuB8FUxT7ophkePqqcf7AYHiAFCaBhQndNxwaYZVEhZGEwAocyLqh9b?cluster=devnet) |
| ✅ | (observed) DTxieQ… #1 (Rejected(1797055321)) close_record | 15573 | landed  | [tx](https://explorer.solana.com/tx/2x6SZU2XVNVCF4kLKueQRQySj1RpZCZYDDZuCPXmtNPxJjGbi2Bd2wDRERKMmURZ5JTXZsibpCpcL2qXM18AsK8d?cluster=devnet) |
| ✅ | (observed) F5jje3… #1 (Executed(1797055298)) close_record | 17032 | landed  | [tx](https://explorer.solana.com/tx/4Kme6MyjEsWMn8h19DPS4VYFHwirhyuT3wBtmM6aawd3gN2DrRMztSuwo3naryDC23ABSNbs8CmE4iH8Tv3VcLMP?cluster=devnet) |
| ✅ | (observed) GNsRbb… #5 (Executed(1797055384)) close_record | 14032 | landed  | [tx](https://explorer.solana.com/tx/pdny9SWm1jZ5HjP3P1g1hPhd28LUf1a8oRFfeSRTTes6GEHgeT6mn3jQcam3RbLCoMAbcJFkt6vXUMa7ZZRM3co?cluster=devnet) |
| ✅ | (observed) GNsRbb… #2 (Cancelled(1797055361)) close_record | 12650 | landed  | [tx](https://explorer.solana.com/tx/4pJ3QcnZgNtqcU6kMSrpY6vbN6TzXCNDqE1ERLiLfoWqyJgQm4GvmLCbZzv2aDjXBk4gemxALdSoqMbwVmByXyD7?cluster=devnet) |
| ✅ | (observed) GNsRbb… #1 (Executed(1797055350)) close_record | 14032 | landed  | [tx](https://explorer.solana.com/tx/2VBrmRhGXbjrvbKNfiADoDePWKCBjuYTUvNkRMiFJCB4smGcBQcB47Bn5jV13gu3MM8ZabRfY124SxnZMu8X3dVJ?cluster=devnet) |
| ✅ | (observed) GbCKyv… #1 (Rejected(1797055336)) close_record | 15573 | landed  | [tx](https://explorer.solana.com/tx/3ENcd6XMeHtP4H7fSrFfeWvDrFae2YF5oxRSVjgh8zvdvNtA5GLNj1XZkc9JSKBWYsErxvrrSmdZR2r87dMVnVyf?cluster=devnet) |
| ✅ | (observed) HDngQQ… #1 (Cancelled(1797055547)) close_record | 18650 | landed  | [tx](https://explorer.solana.com/tx/3fmFTrLNERjky5K5GmUcm9CRufyZ64Y9pyydksXwfb91mfnhrCUGxcdzV79B3efNkGWAbuxQ3t1heQpPoPCZyJLu?cluster=devnet) |
| ✅ | (observed) J4YKew… #1 (Rejected(1797052848)) close_record | 14073 | landed  | [tx](https://explorer.solana.com/tx/5aoA66gqnB9nEAqArFcxN67bC1ccMW3zELmkkJMxsAjW6yUEih94djGiLzQnDQ5mvPXjkYva33KQEaQhSPpFhmUu?cluster=devnet) |

## reclaim 2. close the config and book of guards that exited (rent back to the install payer)

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | (observed) RBdVus… close_config after the exit | 9803 | landed  | [tx](https://explorer.solana.com/tx/58vrVHVc67QbDDEnFResYq9w2BQ5Mvs4Xr7JyXVJvQ3GNAyjehWboA4JwSqjs6Dv2y2wth2wq2vy9kFwiejmZezp?cluster=devnet) |
| ✅ | (observed) 7vXrYB… close_config after the exit | 10371 | landed  | [tx](https://explorer.solana.com/tx/YNf3utWz2QV84detCDU5dh8oaer4XbqeEaYfaYGMB4WuS9RruJ5hQvGAah4mnyyJJv8Gva925VQ6PfkYJDcBTBX?cluster=devnet) |

## reclaim 3. the scene 1-12 vault after its exit: the customer (1-of-1) withdraws to the payer

| | step | CU | detail | tx |
|---|---|---|---|---|
| ✅ | #14 withdraw 0.61 SOL to the payer: create + customer approves | 44196 |  | [tx](https://explorer.solana.com/tx/2EChBzigMzXHvwBsmcFYA1dePC8r1K2C13tvtm5z4VfQD2cpGZB6CXQ5xWAUJpsByPudmTvzDzFaJbzfKrohhqGd?cluster=devnet) |
| ✅ | (observed) #14 customer executes at Squads (guard gone after the exit) | 19888 | landed  | [tx](https://explorer.solana.com/tx/mf3WtVWiUaKJktUNXXfNYUELca3Ah4kY1zoe1zSyVMX74T9Z9tn4D1veCPqWFKG5KHr5hKVLWg8ERQwteUUswwJ?cluster=devnet) |
