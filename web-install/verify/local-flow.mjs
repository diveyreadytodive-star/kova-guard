// 로컬 끝까지 시험: 화면과 같은 흐름 함수(src/flow.js)를 LiteSVM 위에서 돌린다.
// 체인: Squads v4 와 KOVA 가드 운영 바닥 빌드. 둘 다 devnet 에서 읽어 온 실행 파일 (verify/fetch-programs.mjs).
// program_config 는 저장소의 fixtures/squads_program_config_devnet.b64 (devnet 과 같은지 devnet-sim.mjs 가 확인).
// 지갑 팝업 대신 시험 키가 서명한다 (wallet.signTransaction 자리만 바뀐다).
import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";
import { Keypair, PublicKey, VersionedTransaction } from "@solana/web3.js";
import * as multisig from "@sqds/multisig";
import { GUARD_PROGRAM_ID, PERM, defaultPolicy, guardPdas, initializeIx, squadsPdas } from "../src/kova.js";
import * as flow from "../src/flow.js";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const exe = here("./svm-server/target/release/kova_web_install_svm" + (process.platform === "win32" ? ".exe" : ""));
const guardSo = here("./.cache/kova_guard_prod.so");
if (!existsSync(guardSo) || !existsSync(here("./.cache/squads_v4_devnet.so"))) {
  console.error("verify/.cache 에 실행 파일이 없어요. 먼저 node verify/fetch-programs.mjs 를 실행하세요.");
  process.exit(2);
}
const child = spawn(exe, [here("./.cache/squads_v4_devnet.so"), guardSo, here("../../fixtures/squads_program_config_devnet.b64"), GUARD_PROGRAM_ID.toBase58()], { stdio: ["pipe", "pipe", "inherit"] });
const lines = createInterface({ input: child.stdout });
const waiting = [];
lines.on("line", (l) => waiting.shift()(JSON.parse(l)));
const call = (req) => new Promise((res) => { waiting.push(res); child.stdin.write(JSON.stringify(req) + "\n"); });

// web3.js Connection 중 흐름 코드가 쓰는 부분만 LiteSVM 으로 잇는다
const conn = {
  async getLatestBlockhash() { return { blockhash: (await call({ op: "blockhash" })).blockhash, lastValidBlockHeight: 0 }; },
  async getAccountInfo(pk) {
    const a = await call({ op: "account", key: new PublicKey(pk).toBase58() });
    return a && { lamports: a.lamports, owner: new PublicKey(a.owner), data: Buffer.from(a.data, "base64"), executable: a.executable, rentEpoch: 0 };
  },
  async getMinimumBalanceForRentExemption(len) { return (await call({ op: "rent", len })).lamports; },
  async simulateTransaction() { return { value: { err: null, logs: [] } }; },
  async sendRawTransaction(bytes) {
    const r = await call({ op: "send", tx: Buffer.from(bytes).toString("base64") });
    if (!r.ok) { const e = new Error(r.err); e.logs = r.logs; throw e; }
    lastLogs = r.logs;
    return r.sig;
  },
  async getSignatureStatuses(sigs) { return { value: sigs.map(() => ({ confirmationStatus: "confirmed", err: null })) }; },
  async getBlockHeight() { return 0; },
};
let lastLogs = [];
const wallet = (kp) => ({ publicKey: kp.publicKey, signTransaction: async (tx) => { tx.sign([kp]); return tx; } });
const ctxOf = (kp) => ({ conn, wallet: wallet(kp), preflight: false });
const airdrop = (kp, sol = 10) => call({ op: "airdrop", key: kp.publicKey.toBase58(), lamports: sol * 1e9 });

const results = [];
const ok = (name, cond, note = "") => { results.push({ name, ok: !!cond, note }); console.log(`${cond ? "통과" : "실패"}  ${name}${note ? `  (${note})` : ""}`); };
async function expectFail(name, fn, pattern) {
  try {
    await fn();
    ok(name, false, "성공해 버림");
  } catch (e) {
    const text = [e.message, ...(e.details || [])].join(" / ");
    ok(name, pattern.test(text), text.slice(0, 160));
  }
}

const policy = defaultPolicy();

// ================================================================ 장면: Squads 멀티시그 2-of-2 로 장착
console.log("\n[장면] Squads 멀티시그 2-of-2 (멤버 A, B) 승인으로 장착");
const A = Keypair.generate(), B = Keypair.generate();
await airdrop(A); await airdrop(B);

// 2. Squads 멀티시그 만들기 (A 서명)
const council = await flow.createCouncil(ctxOf(A), { members: [A.publicKey, B.publicKey], threshold: 2 });
const inner = await flow.readMultisig(conn, council.multisig);
ok("2. Squads 멀티시그 생성: 2-of-2, autonomous, 멤버 A B", inner.threshold === 2 && inner.autonomous && inner.members.length === 2);

// 3. 바깥 2-of-2 (A 서명)
const plan = flow.planOuter(council.vault);
ok("3. 계획 단계 구조 B 검사 통과", plan.problem === null);
await flow.createOuter(ctxOf(A), { plan });
const outerMs = await flow.readMultisig(conn, plan.multisig);
ok("3. 바깥 멀티시그: 정족수 2, autonomous, 안건 0", outerMs.threshold === 2 && outerMs.autonomous && outerMs.transactionIndex === 0n);
const pre = await flow.readInstalled(conn, plan.multisig);
ok("3. 장착 전: 가드 PDA 는 멤버지만 설정 계정 없음", !pre.installed && pre.structure === null);

// 4. 멤버 A 가 장착 안건을 올리고 승인
// 증명자는 승인자 멀티시그 밖의 별도 키 (독립 증명)
const C = Keypair.generate();
await expectFail("4. 멤버 B 를 증명자로 넣으면 보내기 전에 막힘", () => flow.proposeInstall(ctxOf(A), { council: council.multisig, outer: plan.multisig, policy, attester: B.publicKey }), /독립 증명자/);
await expectFail("4. Squads vault 를 증명자로 넣으면 보내기 전에 막힘", () => flow.proposeInstall(ctxOf(A), { council: council.multisig, outer: plan.multisig, policy, attester: council.vault }), /독립 증명자/);
const prop = await flow.proposeInstall(ctxOf(A), { council: council.multisig, outer: plan.multisig, policy, attester: C.publicKey });
const p1 = await flow.readProposal(conn, council.multisig, prop.index);
ok("4. 안건 #1 생성, A 승인 1/2, Active", p1.status === "Active" && p1.approved.length === 1, `vault 보충 ${prop.topUp} lamports`);

// 5 전에 실행하면 화면이 막는다
await expectFail("4~5 사이: 승인 1/2 에서 실행하면 막힘", () => flow.executeInstall(ctxOf(A), { council: council.multisig, index: prop.index }), /Approved/);
await expectFail("5. A 가 다시 승인하면 막힘 (다른 계정 필요)", () => flow.approveInstall(ctxOf(A), { council: council.multisig, index: prop.index }), /이미 승인/);

// 5. 멤버 B 승인
await flow.approveInstall(ctxOf(B), { council: council.multisig, index: prop.index });
const p2 = await flow.readProposal(conn, council.multisig, prop.index);
ok("5. B 승인 후 Approved 2/2", p2.status === "Approved" && p2.approved.length === 2);

// 6. 실행 (B)
await flow.executeInstall(ctxOf(B), { council: council.multisig, index: prop.index });
ok("6. 실행 로그에 가드 initialize 호출", lastLogs.some((l) => l.includes(`Program ${GUARD_PROGRAM_ID.toBase58()} success`)), lastLogs.find((l) => l.includes("consumed") && l.includes(GUARD_PROGRAM_ID.toBase58())) || "");

// 7. 결과
const done = await flow.readInstalled(conn, plan.multisig);
ok("7. 장착됨: 설정 계정 소유자 가드, 멀티시그 일치", done.installed);
ok("7. 정책 권한자 = Squads vault", done.cfg.policyAuthority.equals(council.vault));
ok("7. 증명자 = 독립 키 (멤버 A, B, Squads vault 아님)", done.cfg.attester.equals(C.publicKey) && ![A.publicKey, B.publicKey, council.vault].some((k) => k.equals(done.cfg.attester)));
const cp = done.cfg.policy;
ok("7. 정책 값 그대로", cp.delay_secs === 60 && cp.exit_delay_secs === 604800 && cp.proof_threshold === 200000000n && cp.cap_lamports === 500000000n && cp.new_dest_cap_lamports === 150000000n && cp.cap_window_secs === 3600 && cp.m_auth === 2 && cp.auth_response === 0);
ok("7. 구조 B 유지", done.structure === null);
ok("7. 장부 계정: 소유자 가드, 2,400 바이트, 구분자 일치", done.bookOk && done.configLen === 2129);

// 장착 후: 다시 장착 안건을 올리면 화면이 막는다 (이미 설정 계정이 있음)
await expectFail("장착 후 같은 멀티시그에 다시 장착하면 막힘", () => flow.proposeInstall(ctxOf(A), { council: council.multisig, outer: plan.multisig, policy, attester: C.publicKey }), /이미 장착/);

// ================================================================ 대체 경로: 단일 지갑
console.log("\n[대체 경로] 단일 지갑이 initialize 에 바로 서명");
const W = Keypair.generate();
await airdrop(W);
const planW = flow.planOuter(W.publicKey);
await flow.createOuter(ctxOf(W), { plan: planW, fundLamports: 100_000_000n });
await expectFail("단일 지갑: 지갑 자신을 증명자로 넣으면 보내기 전에 막힘", () => flow.directInstall(ctxOf(W), { outer: planW.multisig, policy, attester: W.publicKey }), /독립 증명자/);
await flow.directInstall(ctxOf(W), { outer: planW.multisig, policy, attester: C.publicKey });
const doneW = await flow.readInstalled(conn, planW.multisig);
ok("단일 지갑: 장착됨, 정책 권한자 = 지갑", doneW.installed && doneW.cfg.policyAuthority.equals(W.publicKey));

// ================================================================ 가드가 거부해야 하는 장착 (화면 점검을 건너뛰고 체인에 직접 보냄)
console.log("\n[거부 확인] 화면 점검을 건너뛰고 직접 보내도 가드가 거부한다");
const raw = async (signer, ixs, extra = []) => flow.sendTx({ conn, wallet: wallet(signer), preflight: false }, { ixs, extraSigners: extra });

// 6014 NotCustomer: 멤버가 아닌 사람이 장착
{
  const S = Keypair.generate(); await airdrop(S);
  const pl = flow.planOuter(W.publicKey);
  await flow.createOuter(ctxOf(W), { plan: pl });
  await expectFail("6014 NotCustomer: 멤버 아닌 지갑이 initialize", () => raw(S, [initializeIx({ payer: S.publicKey, customer: S.publicKey, outerMultisig: pl.multisig, policy, policyAuthority: S.publicKey, attester: S.publicKey })]), /6014/);
  // 6001 BelowFloor: 정책 지연 10초
  await expectFail("6001 BelowFloor: 정책 지연 10초 (운영 바닥 60초)", () => raw(W, [initializeIx({ payer: W.publicKey, customer: W.publicKey, outerMultisig: pl.multisig, policy: { ...policy, delay_secs: 10 }, policyAuthority: W.publicKey, attester: W.publicKey })]), /6001/);
  // 6001 BelowFloor: 탈출 대기 1시간
  await expectFail("6001 BelowFloor: 탈출 대기 1시간 (운영 바닥 24시간)", () => raw(W, [initializeIx({ payer: W.publicKey, customer: W.publicKey, outerMultisig: pl.multisig, policy: { ...policy, exit_delay_secs: 3600 }, policyAuthority: W.publicKey, attester: W.publicKey })]), /6001/);
  // 6015 NotFresh: 바깥 멀티시그에 안건을 하나 만든 뒤 장착
  const cfgTx = multisig.instructions.configTransactionCreate({ multisigPda: pl.multisig, transactionIndex: 1n, creator: W.publicKey, actions: [{ __kind: "SetTimeLock", newTimeLock: 0 }] });
  await raw(W, [cfgTx]);
  await expectFail("6015 NotFresh: 안건이 생긴 멀티시그에 장착", () => raw(W, [initializeIx({ payer: W.publicKey, customer: W.publicKey, outerMultisig: pl.multisig, policy, policyAuthority: W.publicKey, attester: W.publicKey })]), /6015/);
  await expectFail("화면 점검도 같은 경우를 막음 (NotFresh)", () => flow.directInstall(ctxOf(W), { outer: pl.multisig, policy, attester: W.publicKey }), /6015/);
}
// 6000 InstallInvariant: 고객 멤버에게 Execute 가 있는 멀티시그
{
  const ck = Keypair.generate();
  const { multisig: ms } = squadsPdas(ck.publicKey);
  const { guardSigner } = guardPdas(ms);
  const [pc] = multisig.getProgramConfigPda({});
  const treasury = multisig.accounts.ProgramConfig.fromAccountInfo(await conn.getAccountInfo(pc))[0].treasury;
  await raw(W, [multisig.instructions.multisigCreateV2({ treasury, creator: W.publicKey, multisigPda: ms, configAuthority: null, threshold: 2, timeLock: 0, createKey: ck.publicKey, rentCollector: null,
    members: [{ key: W.publicKey, permissions: { mask: 7 } }, { key: guardSigner, permissions: { mask: PERM.VOTE | PERM.EXECUTE } }] })], [ck]);
  await expectFail("6000 InstallInvariant: 고객도 Execute 를 가진 멀티시그", () => raw(W, [initializeIx({ payer: W.publicKey, customer: W.publicKey, outerMultisig: ms, policy, policyAuthority: W.publicKey, attester: W.publicKey })]), /6000/);
  await expectFail("화면 점검도 같은 경우를 막음 (구조 B)", () => flow.directInstall(ctxOf(W), { outer: ms, policy, attester: W.publicKey }), /구조 B/);
}
// 6020 TimeLockNotZero (레이아웃 3): 구조 B 이지만 time_lock 이 60초인 멀티시그
{
  const ck = Keypair.generate();
  const { multisig: ms } = squadsPdas(ck.publicKey);
  const { guardSigner } = guardPdas(ms);
  const [pc] = multisig.getProgramConfigPda({});
  const treasury = multisig.accounts.ProgramConfig.fromAccountInfo(await conn.getAccountInfo(pc))[0].treasury;
  await raw(W, [multisig.instructions.multisigCreateV2({ treasury, creator: W.publicKey, multisigPda: ms, configAuthority: null, threshold: 2, timeLock: 60, createKey: ck.publicKey, rentCollector: null,
    members: [{ key: W.publicKey, permissions: { mask: PERM.INITIATE | PERM.VOTE } }, { key: guardSigner, permissions: { mask: PERM.VOTE | PERM.EXECUTE } }] })], [ck]);
  await expectFail("6020 TimeLockNotZero: time_lock 60초인 멀티시그에 장착", () => raw(W, [initializeIx({ payer: W.publicKey, customer: W.publicKey, outerMultisig: ms, policy, policyAuthority: W.publicKey, attester: W.publicKey })]), /6020/);
  await expectFail("화면 점검도 같은 경우를 막음 (time_lock)", () => flow.directInstall(ctxOf(W), { outer: ms, policy, attester: W.publicKey }), /time_lock/);
}

child.stdin.end();
const bad = results.filter((r) => !r.ok).length;
console.log(bad ? `\n결과: ${results.length}개 중 ${bad}개 실패` : `\n결과: ${results.length}개 모두 통과`);
process.exit(bad ? 1 : 0);
