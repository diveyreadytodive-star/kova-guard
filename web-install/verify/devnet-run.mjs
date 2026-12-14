// devnet 실제 실행: 화면과 같은 흐름 함수(src/flow.js)로 1~7단계를 devnet 에 실제 거래로 보낸다.
// 지갑 팝업 자리만 시험용 키가 서명한다 (wallet.signTransaction). 명령 바이트는 화면과 같다.
//
// 쓰는 법 (web-install 폴더에서):
//   node verify/devnet-run.mjs --label 업그레이드전
//       시험 키 A, B 를 새로 만들고 주소를 보여 준 뒤, 두 주소에 SOL 이 들어올 때까지 기다렸다가 이어서 진행한다.
//       Phantom 등 devnet 지갑에서 A, B 에 각각 0.3 SOL 정도 보내면 된다.
//   node verify/devnet-run.mjs --keys verify/.cache/devnet-runs/<폴더> --label 업그레이드후
//       앞서 만든 A, B 를 다시 쓴다 (남은 SOL 로 한 번 더 돌릴 수 있음).
// 옵션: --rpc <URL> (기본 KOVA_RPC 또는 devnet 공개 RPC), --fund <SOL> (A, B 각각 있어야 할 양, 기본 0.3),
//       --wait-min <분> (입금 기다리는 시간, 기본 30), --no-single (Squads 멀티시그 경로만),
//       --return-to <주소> (끝나고 A, B 에 남은 SOL 을 이 주소로 돌려줌, 없으면 그대로 둠),
//       --payer <키 파일> (주면 이 키가 A, B 에 직접 보냄. 사용자가 직접 실행할 때만 쓴다)
//
// 시험 키 A, B 는 verify/.cache/devnet-runs/<시각>/ 에만 저장한다 (gitignore, 다시 쓰기와 회수용).
// 메인넷은 genesis 해시로 거부한다.
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { Connection, Keypair, PublicKey, SystemProgram } from "@solana/web3.js";
import { GUARD_PROGRAM_ID, MODULES, MODE_TEXT, defaultPolicy, sol } from "../src/kova.js";
import * as flow from "../src/flow.js";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const argv = process.argv.slice(2);
const opt = (name, def) => { const i = argv.indexOf(name); return i >= 0 ? argv[i + 1] : def; };
const has = (name) => argv.includes(name);

const DEVNET_GENESIS = "EtWTRABZaYq6iMfeYKouRu166VU2xqa1wcaWoxPkrZBG";
const RPC = opt("--rpc", process.env.KOVA_RPC || "https://api.devnet.solana.com");
const PAYER_PATH = opt("--payer", "");
const KEYS_DIR = opt("--keys", "");
const RETURN_TO = opt("--return-to", "");
const WAIT_MIN = Number(opt("--wait-min", "30"));
const FUND = Number(opt("--fund", "0.3"));
const LABEL = opt("--label", "");
const SINGLE = !has("--no-single");
const KOVA_EXE = here("../../target/release/kova.exe");

// 공개 devnet RPC 는 가끔 연결이 끊긴다 (fetch failed). 네트워크 오류만 몇 번 다시 시도한다.
// 요청이 많다는 응답(429)은 길게 쉬었다가 다시 보낸다 (최대 8번, 2초부터 두 배씩, 한 번에 최대 20초).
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
const ex = (s) => `https://explorer.solana.com/tx/${s}?cluster=devnet`;
const exA = (a) => `https://explorer.solana.com/address/${a}?cluster=devnet`;
const stamp = new Date(Date.now() + 9 * 3600e3).toISOString().slice(0, 19).replace(/[-:]/g, "").replace("T", "-"); // KST
const kst = () => new Date(Date.now() + 9 * 3600e3).toISOString().slice(11, 19);

const steps = []; // { no, who, what, sig, note, at }
const checks = []; // { name, ok, note }
const step = (no, who, what, sig, note = "") => { steps.push({ no, who, what, sig, note, at: kst() }); console.log(`${no}  ${who}  ${what}${sig ? `\n     ${ex(sig)}` : ""}${note ? `\n     ${note}` : ""}`); };
const ok = (name, cond, note = "") => { checks.push({ name, ok: !!cond, note }); console.log(`${cond ? "통과" : "실패"}  ${name}${note ? `  (${note})` : ""}`); };
async function blocked(name, fn, pattern) {
  try { await fn(); ok(name, false, "막히지 않고 보내짐"); }
  catch (e) { const t = [e.message, ...(e.details || [])].join(" / "); ok(name, pattern.test(t), t.slice(0, 120)); }
}
const wallet = (kp) => ({ publicKey: kp.publicKey, signTransaction: async (tx) => { tx.sign([kp]); return tx; } });
const ctxOf = (kp) => ({ conn, wallet: wallet(kp), preflight: true });

// ---------------------------------------------------------------- 0. 준비: devnet 인지, 가드가 있는지
const genesis = await conn.getGenesisHash();
if (genesis !== DEVNET_GENESIS) { console.error(`devnet 이 아니에요 (genesis ${genesis}). 아무것도 보내지 않고 멈춥니다.`); process.exit(2); }
if (PAYER_PATH && !existsSync(PAYER_PATH)) { console.error(`지불자 키 파일이 없어요: ${PAYER_PATH}`); process.exit(2); }
const loadKey = (path) => Keypair.fromSecretKey(Uint8Array.from(JSON.parse(readFileSync(path, "utf8"))));
const payer = PAYER_PATH ? loadKey(PAYER_PATH) : null;

const progAcc = await conn.getAccountInfo(GUARD_PROGRAM_ID);
if (!progAcc || !progAcc.executable) { console.error("devnet 에 가드 프로그램이 없어요."); process.exit(2); }
const programData = new PublicKey(progAcc.data.subarray(4, 36));
const pd = await conn.getAccountInfo(programData);
const deploySlot = pd.data.readBigUInt64LE(4);
const elf = pd.data.subarray(45);
let end = elf.length; while (end > 0 && elf[end - 1] === 0) end--;
const elfSha = createHash("sha256").update(elf.subarray(0, end)).digest("hex");
const guardInfo = { program: GUARD_PROGRAM_ID.toBase58(), programData: programData.toBase58(), deploySlot: deploySlot.toString(), elfSha256: elfSha, elfBytes: end };
console.log(`devnet 확인. 가드 ${guardInfo.program}, 마지막 배포 슬롯 ${guardInfo.deploySlot}, 실행 파일 sha256 ${elfSha.slice(0, 16)}…`);

// 시험 키 A, B: 새로 만들거나 (--keys) 앞서 만든 것을 다시 쓴다
let A, B, keysDir;
if (KEYS_DIR) {
  keysDir = KEYS_DIR.replace(/[\\/]?$/, "/");
  A = loadKey(keysDir + "A.json"); B = loadKey(keysDir + "B.json");
} else {
  keysDir = here(`./.cache/devnet-runs/${stamp}${LABEL ? "-" + LABEL : ""}/`);
  mkdirSync(keysDir, { recursive: true });
  A = Keypair.generate(); B = Keypair.generate();
  writeFileSync(keysDir + "A.json", JSON.stringify(Array.from(A.secretKey)));
  writeFileSync(keysDir + "B.json", JSON.stringify(Array.from(B.secretKey)));
}
console.log(`시험 키 폴더 ${keysDir}\n멤버 A ${A.publicKey.toBase58()}\n멤버 B ${B.publicKey.toBase58()}`);
const spent = { A: 0, B: 0, start: {} };

const policy = defaultPolicy();
// --modes 2,1,2,2,2,0,1 : 모듈 7개(권한 변경, 소유권 이전, 설정 약화, 큰 출금 증명, 출금 한도, 토큰, 닮은 주소)의 모드. 0 끄기, 1 기록만, 2 차단.
const MODES = opt("--modes", "");
if (MODES) {
  const v = MODES.split(",").map(Number);
  if (v.length !== MODULES.length || v.some((x) => ![0, 1, 2].includes(x))) throw new Error("--modes 는 0,1,2 일곱 개");
  MODULES.forEach(([k], i) => (policy[k] = v[i]));
  console.log("모듈 모드: " + MODULES.map(([, n], i) => `${n} ${MODE_TEXT[v[i]]}`).join(", "));
}
const result = { rpc: RPC, label: LABEL, stamp, guard: guardInfo, payer: payer ? payer.publicKey.toBase58() : null, A: A.publicKey.toBase58(), B: B.publicKey.toBase58(), keysDir };
let failed = null;

try {
  // ---------------------------------------------------------------- 자금: A, B 에 FUND 만큼 있어야 함
  const lam = Math.round(FUND * 1e9);
  const need = Math.floor(lam * 0.9);
  if (payer) {
    const ixs = [];
    for (const kp of [A, B]) { const b = await conn.getBalance(kp.publicKey); if (b < need) ixs.push(SystemProgram.transfer({ fromPubkey: payer.publicKey, toPubkey: kp.publicKey, lamports: lam - b })); }
    if (ixs.length) step("0", "지불자", `멤버 A, B 를 ${FUND} SOL 까지 채움`, await flow.sendTx({ conn, wallet: wallet(payer), preflight: true }, { ixs }));
  } else {
    const t0 = Date.now();
    let shown = false;
    for (;;) {
      const [ba, bb] = [await conn.getBalance(A.publicKey), await conn.getBalance(B.publicKey)];
      if (ba >= need && bb >= need) { step("0", "입금", `멤버 A ${sol(ba)}, 멤버 B ${sol(bb)} 확인`, null); break; }
      if (!shown) { console.log(`\n입금을 기다려요 (최대 ${WAIT_MIN}분). devnet 에서 아래 두 주소에 각각 ${FUND} SOL 정도 보내 주세요.\n  A ${A.publicKey.toBase58()}  (지금 ${sol(ba)})\n  B ${B.publicKey.toBase58()}  (지금 ${sol(bb)})`); shown = true; }
      if (Date.now() - t0 > WAIT_MIN * 60e3) throw new Error(`입금을 ${WAIT_MIN}분 동안 기다렸지만 모자라요 (A ${sol(ba)}, B ${sol(bb)}). 같은 키로 다시: --keys ${keysDir}`);
      await new Promise((r) => setTimeout(r, 5000));
    }
  }
  spent.start = { A: await conn.getBalance(A.publicKey), B: await conn.getBalance(B.publicKey) };

  // ---------------------------------------------------------------- 1. 지갑 연결 (시험 키)
  step("1", "멤버 A", "지갑 연결 (시험 키 A, 화면의 지갑 팝업 자리)", null);

  // ---------------------------------------------------------------- 2. Squads 멀티시그 2-of-2 (A 서명)
  const council = await flow.createCouncil(ctxOf(A), { members: [A.publicKey, B.publicKey], threshold: 2 });
  step("2", "멤버 A", "Squads 멀티시그 2-of-2 멀티시그 생성 (멤버 A, B)", council.sig, `Squads 멀티시그 ${council.multisig.toBase58()}, vault ${council.vault.toBase58()}`);
  const inner = await flow.readMultisig(conn, council.multisig);
  ok("2. Squads 멀티시그: 정족수 2, autonomous, 멤버 A B", inner.threshold === 2 && inner.autonomous && inner.members.length === 2);
  result.council = council.multisig.toBase58(); result.councilVault = council.vault.toBase58();

  // ---------------------------------------------------------------- 3. 바깥 2-of-2 (A 서명)
  const plan = flow.planOuter(council.vault);
  ok("3. 계획 단계 구조 B 검사 통과", plan.problem === null, plan.problem || "");
  const outer = await flow.createOuter(ctxOf(A), { plan });
  step("3", "멤버 A", "바깥 autonomous 2-of-2 생성 (Squads vault: Initiate Vote, 가드 PDA: Vote Execute)", outer.sig, `바깥 멀티시그 ${plan.multisig.toBase58()}`);
  const outerMs = await flow.readMultisig(conn, plan.multisig);
  ok("3. 바깥: 정족수 2, autonomous, 안건 0", outerMs.threshold === 2 && outerMs.autonomous && outerMs.transactionIndex === 0n);
  const ready = await flow.checkOuterReady(conn, plan.multisig, council.vault);
  ok("3. 설치 조건 (구조 B, 안건 0, spending limit 0개)", ready.problems.length === 0, ready.problems.join(" / "));
  const pre = await flow.readInstalled(conn, plan.multisig);
  ok("3. 장착 전: 설정 계정 없음", !pre.installed);
  result.outer = plan.multisig.toBase58(); result.outerVault = plan.vault.toBase58(); result.guardSigner = plan.guardSigner.toBase58(); result.config = plan.config.toBase58(); result.book = plan.book.toBase58();

  // ---------------------------------------------------------------- 4. 멤버 A 가 장착 안건 + 첫 승인
  // 증명자는 승인자 멀티시그 밖의 별도 키 (독립 증명). 돈이 들지 않으니 새로 만든다.
  const C = Keypair.generate();
  result.attester = C.publicKey.toBase58();
  await blocked("4. 멤버 B 를 증명자로 넣으면 보내기 전에 막힘", () => flow.proposeInstall(ctxOf(A), { council: council.multisig, outer: plan.multisig, policy, policyAuthority: council.vault, attester: B.publicKey }), /독립 증명자/);
  const prop = await flow.proposeInstall(ctxOf(A), { council: council.multisig, outer: plan.multisig, policy, policyAuthority: council.vault, attester: C.publicKey });
  step("4", "멤버 A", `Squads 멀티시그 안건 #${prop.index} "KOVA 장착" (내용: 가드 initialize) 생성과 첫 승인`, prop.sig, prop.topUp > 0n ? `Squads vault 에 ${sol(prop.topUp)} 채움 (설정 계정 임대료)` : "");
  const p1 = await flow.readProposal(conn, council.multisig, prop.index);
  ok("4. 안건 Active, 승인 1/2", p1.status === "Active" && p1.approved.length === 1);
  result.index = prop.index.toString();

  // 화면 점검: 보내기 전에 막혀야 하는 것 (거래는 나가지 않음)
  await blocked("4~5 사이: 승인 1/2 에서 실행하면 보내기 전에 막힘", () => flow.executeInstall(ctxOf(A), { council: council.multisig, index: prop.index }), /Approved|승인/);
  await blocked("5. A 가 다시 승인하면 보내기 전에 막힘", () => flow.approveInstall(ctxOf(A), { council: council.multisig, index: prop.index }), /이미 승인/);

  // ---------------------------------------------------------------- 5. 멤버 B 승인
  const ap = await flow.approveInstall(ctxOf(B), { council: council.multisig, index: prop.index });
  step("5", "멤버 B", `안건 #${prop.index} 승인 (2/2)`, ap.sig);
  const p2 = await flow.readProposal(conn, council.multisig, prop.index);
  ok("5. 안건 Approved, 승인 2/2", p2.status === "Approved" && p2.approved.length === 2);

  // ---------------------------------------------------------------- 6. 실행 (B)
  const exe = await flow.executeInstall(ctxOf(B), { council: council.multisig, index: prop.index });
  step("6", "멤버 B", `안건 #${prop.index} 실행 (Squads vault 가 가드 initialize 에 서명)`, exe.sig);
  const tx6 = await conn.getTransaction(exe.sig, { commitment: "confirmed", maxSupportedTransactionVersion: 0 });
  const logs6 = tx6?.meta?.logMessages || [];
  ok("6. 실행 로그에 가드 initialize 성공", logs6.some((l) => l.includes(`Program ${GUARD_PROGRAM_ID.toBase58()} success`)), logs6.find((l) => l.includes("consumed") && l.includes(GUARD_PROGRAM_ID.toBase58())) || "");

  // ---------------------------------------------------------------- 7. 결과
  const done = await flow.readInstalled(conn, plan.multisig);
  ok("7. 장착됨: 설정 계정 소유자 가드, 멀티시그 일치", done.installed);
  ok("7. 정책 권한자 = Squads vault", done.cfg?.policyAuthority.equals(council.vault));
  ok("7. 증명자 = 독립 키 (멤버 A, B, Squads vault 아님)", !!done.cfg && done.cfg.attester.equals(C.publicKey) && ![A.publicKey, B.publicKey, council.vault].some((k) => k.equals(done.cfg.attester)));
  const cp = done.cfg?.policy || {};
  ok("7. 정책 값 그대로 (지연 60, 탈출 604800, 한도창 3600, 증명 0.2, 한도 0.5, 새 주소 0.15 SOL)", cp.delay_secs === 60 && cp.exit_delay_secs === 604800 && cp.cap_window_secs === 3600 && cp.proof_threshold === 200000000n && cp.cap_lamports === 500000000n && cp.new_dest_cap_lamports === 150000000n);
  ok("7. 구조 B 유지", done.structure === null);
  const diffs = flow.compareInstalled(done, { customer: council.vault.toBase58(), policyAuthority: council.vault.toBase58(), attester: C.publicKey.toBase58(), policy });
  ok("7. 화면 완료 검사(compareInstalled): 고른 정책과 모듈 모드가 설치값과 같음", diffs.length === 0, diffs.join(" / "));
  result.modes = MODULES.map(([k]) => Number(cp[k]));
  ok("7. 장부 계정: 소유자 가드, 2,400 바이트, 구분자 일치 (설정 계정 2,129 바이트)", done.bookOk && done.configLen === 2129);
  step("7", "누구나", "결과 읽기: 가드 설정 계정, 정책", null, `설정 계정 ${plan.config.toBase58()}`);
  await blocked("장착 후 같은 멀티시그에 다시 장착하면 막힘", () => flow.proposeInstall(ctxOf(A), { council: council.multisig, outer: plan.multisig, policy, attester: C.publicKey }), /이미 장착/);

  // ---------------------------------------------------------------- kova score
  result.score = runScore(plan.multisig.toBase58());
  ok("kova score: 가드 설치됨", /가드\s+설치됨/.test(result.score.out), `종료 코드 ${result.score.code}`);

  // ---------------------------------------------------------------- 대체 경로: 단일 지갑 (A 가 고객 지갑)
  if (SINGLE) {
    const planW = flow.planOuter(A.publicKey);
    const o = await flow.createOuter(ctxOf(A), { plan: planW });
    step("3s", "고객 지갑 (A)", "단일 지갑 경로: 바깥 2-of-2 생성 (고객 지갑: Initiate Vote, 가드 PDA: Vote Execute)", o.sig, `바깥 멀티시그 ${planW.multisig.toBase58()}`);
    const d = await flow.directInstall(ctxOf(A), { outer: planW.multisig, policy, policyAuthority: A.publicKey, attester: C.publicKey });
    step("4s", "고객 지갑 (A)", "단일 지갑 경로: 가드 initialize 에 바로 서명", d.sig);
    const dW = await flow.readInstalled(conn, planW.multisig);
    ok("단일 지갑: 장착됨, 정책 권한자 = 지갑", dW.installed && dW.cfg.policyAuthority.equals(A.publicKey));
    result.single = { outer: planW.multisig.toBase58(), config: planW.config.toBase58() };
    result.singleScore = runScore(planW.multisig.toBase58());
    ok("단일 지갑: kova score 가드 설치됨", /가드\s+설치됨/.test(result.singleScore.out), `종료 코드 ${result.singleScore.code}`);
  }
} catch (e) {
  failed = [e.message, ...(e.details || [])].join("\n");
  console.error("멈춤: " + failed);
}

// ---------------------------------------------------------------- 쓴 양, 남은 SOL 회수 (--return-to 가 있을 때만)
const endBal = { A: await conn.getBalance(A.publicKey), B: await conn.getBalance(B.publicKey) };
result.cost = spent.start.A !== undefined ? sol((spent.start.A - endBal.A) + (spent.start.B - endBal.B)) : "없음";
result.left = { A: sol(endBal.A), B: sol(endBal.B) };
const returnTo = RETURN_TO || (payer ? payer.publicKey.toBase58() : "");
if (returnTo) {
  for (const [name, kp] of [["A", A], ["B", B]]) {
    try {
      const bal = endBal[name];
      if (bal > 10_000) {
        const s = await flow.sendTx({ conn, wallet: wallet(kp), preflight: false }, { ixs: [SystemProgram.transfer({ fromPubkey: kp.publicKey, toPubkey: new PublicKey(returnTo), lamports: bal - 5000 })] });
        step("회수", `멤버 ${name}`, `남은 ${sol(bal - 5000)} 를 ${returnTo} 로 돌려줌`, s);
      }
    } catch (e) { console.error(`${name} 회수 실패: ${e.message}`); }
  }
}
result.steps = steps; result.checks = checks; result.failed = failed;

// ---------------------------------------------------------------- 기록 문서
const recDir = here("../records/");
mkdirSync(recDir, { recursive: true });
const base = `devnet-${stamp}${LABEL ? "-" + LABEL : ""}`;
writeFileSync(recDir + base + ".json", JSON.stringify(result, (k, v) => (typeof v === "bigint" ? v.toString() : v), 2));
writeFileSync(recDir + base + ".md", markdown(result));
const pass = checks.filter((c) => c.ok).length;
console.log(`\n확인 ${pass}/${checks.length}${failed ? ", 중간에 멈춤" : ""}. A, B 사용량 ${result.cost}, 남은 양 A ${result.left.A} B ${result.left.B}. 기록: records/${base}.md`);
process.exit(failed || pass !== checks.length ? 1 : 0);

// ================================================================
function runScore(addr) {
  if (!existsSync(KOVA_EXE)) return { code: -1, out: "target/release/kova.exe 가 없어 건너뜀", cmd: "" };
  const args = ["score", addr, "--guard-program", GUARD_PROGRAM_ID.toBase58(), "--rpc", RPC];
  const r = spawnSync(KOVA_EXE, args, { encoding: "utf8", timeout: 120_000 });
  const out = (r.stdout || "") + (r.stderr || "");
  console.log(`\nkova ${args.join(" ")}\n${out}`);
  return { code: r.status, out, cmd: `kova ${args.join(" ")}` };
}

function markdown(r) {
  const L = [];
  L.push(`# web-install devnet 실제 실행 기록 ${r.stamp}${r.label ? ` (${r.label})` : ""}`);
  L.push("");
  L.push("`web-install/verify/devnet-run.mjs` 가 화면과 같은 흐름 함수(`src/flow.js`)로 devnet 에 실제 거래를 보낸 기록입니다. 지갑 팝업 자리에서만 시험용 키가 서명했습니다.");
  L.push("");
  L.push("## 대상");
  L.push("");
  L.push(`- RPC: ${r.rpc} (genesis ${DEVNET_GENESIS} 확인)`);
  L.push(`- 가드 프로그램: [${r.guard.program}](${exA(r.guard.program)}), 마지막 배포 슬롯 ${r.guard.deploySlot}, 실행 파일 sha256 \`${r.guard.elfSha256}\` (${r.guard.elfBytes} 바이트)`);
  L.push(`- 멤버 A, B 가 쓴 양: ${r.cost} (거래 수수료, 계정 임대료, Squads vault 보충 포함). 남은 양 A ${r.left.A}, B ${r.left.B}`);
  L.push(`- 멤버 A: [${r.A}](${exA(r.A)})`);
  L.push(`- 멤버 B: [${r.B}](${exA(r.B)})`);
  if (r.council) L.push(`- Squads 멀티시그: [${r.council}](${exA(r.council)}), vault ${r.councilVault}`);
  if (r.outer) L.push(`- 바깥 멀티시그: [${r.outer}](${exA(r.outer)}), 가드 PDA ${r.guardSigner}`);
  if (r.config) L.push(`- 가드 설정 계정: [${r.config}](${exA(r.config)})`);
  if (r.book) L.push(`- 가드 장부 계정: [${r.book}](${exA(r.book)})`);
  if (r.single) L.push(`- 단일 지갑 경로 바깥 멀티시그: [${r.single.outer}](${exA(r.single.outer)}), 설정 계정 ${r.single.config}`);
  L.push("");
  L.push("## 단계");
  L.push("");
  L.push("| 단계 | 시각 (KST) | 서명 | 한 일 | 거래 |");
  L.push("|---|---|---|---|---|");
  for (const s of r.steps) L.push(`| ${s.no} | ${s.at} | ${s.who} | ${s.what}${s.note ? `<br>${s.note}` : ""} | ${s.sig ? `[${s.sig.slice(0, 8)}…](${ex(s.sig)})` : "없음"} |`);
  L.push("");
  L.push("## 확인");
  L.push("");
  for (const c of r.checks) L.push(`- ${c.ok ? "통과" : "실패"}: ${c.name}${c.note ? ` (${c.note.replace(/\|/g, "/")})` : ""}`);
  if (r.failed) { L.push(""); L.push("## 멈춘 이유"); L.push(""); L.push("```"); L.push(r.failed); L.push("```"); }
  for (const [title, s] of [["kova score (Squads 멀티시그 경로)", r.score], ["kova score (단일 지갑 경로)", r.singleScore]]) {
    if (!s) continue;
    L.push(""); L.push(`## ${title}`); L.push(""); L.push("```"); L.push(s.cmd); L.push(s.out.trimEnd().replace(/·/g, ", ")); L.push(`(종료 코드 ${s.code})`); L.push("```");
  }
  L.push("");
  L.push("## 다시 돌리기");
  L.push("");
  L.push("```");
  L.push("cd web-install");
  L.push("node verify/devnet-run.mjs --label <말>                      # 새 키, 입금 기다림");
  L.push(`node verify/devnet-run.mjs --keys ${r.keysDir.replace(/.*web-install[\\/]/, "")} --label <말>   # 이번 키 다시 쓰기`);
  L.push("```");
  L.push("");
  return L.join("\n");
}
