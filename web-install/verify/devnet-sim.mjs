// devnet 시뮬레이션: 화면과 같은 명령을 devnet 에서 서명 검사 없이 시뮬레이션만 한다. 아무것도 보내지 않는다.
// 1) 로컬 시험에 쓴 실행 파일(verify/.cache 의 Squads, 가드)과 program_config 가 devnet 것과 같은지
// 2) Squads 멀티시그 생성 + 바깥 2-of-2 생성 (한 거래로 묶어 시뮬레이션)
// 3) 단일 지갑 경로: 바깥 2-of-2 생성 + 가드 initialize (한 거래) → devnet 의 실제 가드가 받아들이는지
// 4) 같은 거래에서 정책 지연 10초 → 6001 로 거부하는지
// 수수료 지불자 자리에는 가드 프로그램 업그레이드 권한 주소(잔액 있는 공개 주소)를 넣는다. 서명은 하지 않는다.
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { Connection, Keypair, PublicKey, SystemProgram, TransactionMessage, VersionedTransaction } from "@solana/web3.js";
import * as multisig from "@sqds/multisig";
import { DEVNET_GENESIS, GUARD_PROGRAM_ID, PERM, defaultPolicy, explainLogs, initializeIx } from "../src/kova.js";
import { planOuter } from "../src/flow.js";

const RPC = process.env.KOVA_RPC || "https://api.devnet.solana.com";
// 공개 devnet RPC 의 끊김과 429 는 쉬었다가 다시 보낸다 (devnet-run.mjs 와 같음)
const retryFetch = async (url, init) => {
  for (let i = 0; ; i++) {
    let res;
    try { res = await fetch(url, init); }
    catch (e) { if (i >= 8) throw e; await new Promise((r) => setTimeout(r, 1000 * (i + 1))); continue; }
    if (res.status !== 429 || i >= 8) return res;
    await new Promise((r) => setTimeout(r, Math.min(20000, 2000 * 2 ** i)));
  }
};
const conn = new Connection(RPC, { commitment: "confirmed", fetch: retryFetch, disableRetryOnRateLimit: true });
const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const sha = (b) => createHash("sha256").update(b).digest("hex").slice(0, 16);
const results = [];
const ok = (name, cond, note = "") => { results.push(!!cond); console.log(`${cond ? "통과" : "실패"}  ${name}${note ? `  (${note})` : ""}`); };

if ((await conn.getGenesisHash()) !== DEVNET_GENESIS) { console.error("devnet 이 아니에요. 멈춰요."); process.exit(2); }

// ---- 1) Squads 실행 파일과 program_config 비교
const programData = async (pid) => {
  const p = await conn.getAccountInfo(pid);
  const pd = new PublicKey(p.data.subarray(4, 36));
  return (await conn.getAccountInfo(pd)).data;
};
const sqPd = await programData(multisig.PROGRAM_ID);
const sqElf = sqPd.subarray(45);
const cachedSq = readFileSync(here("./.cache/squads_v4_devnet.so"));
ok("로컬 시험의 Squads 실행 파일 = devnet Squads (verify/.cache)", sqElf.equals(cachedSq), sha(cachedSq));
const fixture = readFileSync(here("../../fixtures/squads_v4.so"));
const fixSame = sqElf.subarray(0, fixture.length).equals(fixture) && sqElf.subarray(fixture.length).every((x) => x === 0);
console.log(`참고  저장소 fixtures/squads_v4.so 는 지금 devnet Squads 와 ${fixSame ? "같아요" : "달라요 (로컬 시험은 verify/.cache 의 devnet 파일을 써요)"}`);
const [pcPda] = multisig.getProgramConfigPda({});
const pcLive = (await conn.getAccountInfo(pcPda)).data;
const pcFix = Buffer.from(readFileSync(here("../../fixtures/squads_program_config_devnet.b64"), "utf8").trim(), "base64");
ok("로컬 시험의 Squads program_config = devnet", pcLive.equals(pcFix));
const guardPd = await programData(GUARD_PROGRAM_ID);
const guardElf = guardPd.subarray(45);
const cached = readFileSync(here("./.cache/kova_guard_prod.so"));
ok("로컬 시험의 가드 실행 파일 = devnet 가드 (AQvb…kSQ)", guardElf.equals(cached), sha(cached));
ok("devnet 가드에 개발 모드 표식 없음 (운영 바닥 빌드)", !guardElf.includes(Buffer.from("KOVA-DEV-BUILD")));

// 수수료 지불자: 가드 업그레이드 권한 (programdata 12 = Some, 13..45 = 주소)
const payer = new PublicKey(guardPd.subarray(13, 45));
const bal = await conn.getBalance(payer);
console.log(`\n시뮬레이션 수수료 지불자 자리 ${payer.toBase58()} (잔액 ${(bal / 1e9).toFixed(3)} SOL, 서명하지 않음)`);
const treasury = multisig.accounts.ProgramConfig.fromAccountInfo(await conn.getAccountInfo(pcPda))[0].treasury;

async function sim(name, ixs, expect) {
  const { blockhash } = await conn.getLatestBlockhash();
  const tx = new VersionedTransaction(new TransactionMessage({ payerKey: payer, recentBlockhash: blockhash, instructions: ixs }).compileToV0Message());
  const r = await conn.simulateTransaction(tx, { sigVerify: false, replaceRecentBlockhash: true });
  const logs = r.value.logs || [];
  if (expect === "ok") ok(name, !r.value.err, r.value.err ? explainLogs(logs, r.value.err).join(" / ") : `${r.value.unitsConsumed} CU, ${tx.serialize().length} 바이트`);
  else ok(name, r.value.err && logs.some((l) => l.includes(expect)), explainLogs(logs, r.value.err).join(" / "));
  return r;
}

// ---- 2) Squads 멀티시그 + 바깥 2-of-2
const A = payer, B = Keypair.generate().publicKey;
const ck = Keypair.generate().publicKey;
const [council] = multisig.getMultisigPda({ createKey: ck });
const [cVault] = multisig.getVaultPda({ multisigPda: council, index: 0 });
const plan = planOuter(cVault);
await sim("Squads 멀티시그 2-of-2 생성 + 바깥 2-of-2(Squads vault, 가드 PDA) 생성", [
  multisig.instructions.multisigCreateV2({ treasury, creator: A, multisigPda: council, configAuthority: null, threshold: 2, timeLock: 0, createKey: ck, rentCollector: null,
    members: [A, B].map((key) => ({ key, permissions: multisig.types.Permissions.all() })), memo: "KOVA demo: executive council" }),
  multisig.instructions.multisigCreateV2({ treasury, creator: A, multisigPda: plan.multisig, configAuthority: null, threshold: 2, timeLock: 0, createKey: plan.createKey.publicKey, rentCollector: null,
    members: plan.members.map((m) => ({ key: m.key, permissions: { mask: m.mask } })), memo: "KOVA demo: outer 2-of-2 (structure B)" }),
], "ok");

// ---- 3) 단일 지갑: 바깥 생성 + initialize
const planW = planOuter(payer);
const createW = multisig.instructions.multisigCreateV2({ treasury, creator: payer, multisigPda: planW.multisig, configAuthority: null, threshold: 2, timeLock: 0, createKey: planW.createKey.publicKey, rentCollector: null,
  members: planW.members.map((m) => ({ key: m.key, permissions: { mask: m.mask } })) });
const policy = defaultPolicy();
await sim("단일 지갑: 바깥 2-of-2 생성 + 가드 initialize (devnet 가드가 받아들임)", [createW, initializeIx({ payer, customer: payer, outerMultisig: planW.multisig, policy, policyAuthority: payer, attester: B })], "ok");

// ---- 4) 거부 확인
await sim("같은 거래에서 정책 지연 10초 → 6001 BelowFloor", [createW, initializeIx({ payer, customer: payer, outerMultisig: planW.multisig, policy: { ...policy, delay_secs: 10 }, policyAuthority: payer, attester: B })], "6001");
const stranger = Keypair.generate().publicKey;
await sim("멤버 아닌 서명자가 initialize → 6014 NotCustomer", [createW, SystemProgram.transfer({ fromPubkey: payer, toPubkey: stranger, lamports: 50_000_000 }), initializeIx({ payer: stranger, customer: stranger, outerMultisig: planW.multisig, policy, policyAuthority: stranger, attester: B })], "6014");

const bad = results.filter((x) => !x).length;
console.log(bad ? `\n결과: ${results.length}개 중 ${bad}개 실패` : `\n결과: ${results.length}개 모두 통과`);
process.exit(bad ? 1 : 0);
