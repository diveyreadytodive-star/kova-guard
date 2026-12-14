// 장착 장면의 단계별 동작. 화면과 시험이 같은 함수를 부른다.
// ctx = { conn: Connection 비슷한 객체, wallet: { publicKey, signTransaction }, preflight: bool }
// 지갑 서명은 wallet.signTransaction 한 곳에서만 일어난다 (화면에서는 지갑 팝업).
import {
  ComputeBudgetProgram,
  Keypair,
  PublicKey,
  SystemProgram,
  TransactionMessage,
  VersionedTransaction,
} from "@solana/web3.js";
import * as multisig from "@sqds/multisig";
import {
  GUARD_CONFIG_LEN,
  GUARD_BOOK_LEN,
  DISC_GUARD_BOOK,
  DISC_SPENDING_LIMIT,
  MODULES,
  GUARD_PROGRAM_ID,
  PERM,
  decodeGuardConfig,
  explainLogs,
  guardPdas,
  initializeIx,
  maskText,
  policyProblems,
  squadsPdas,
  structureBProblem,
  vaultOf,
} from "./kova.js";

const { Multisig, Proposal, ProgramConfig } = multisig.accounts;
const eqBytes = (x, y) => x.length === y.length && x.every((v, i) => v === y[i]);

export class FlowError extends Error {
  constructor(message, details = []) {
    super(message);
    this.details = details;
  }
}

const big = (x) => BigInt(x.toString());

// ---------------------------------------------------------------- 공통: 거래 보내기

/**
 * 지갑을 수수료 지불자로 v0 거래를 만들고, (가능하면) 서명 없이 먼저 시뮬레이션해 실패를 미리 알린 뒤
 * 지갑에 서명을 받아 보낸다. extraSigners 는 이 화면이 만든 1회용 키(createKey)다.
 */
export async function sendTx(ctx, { ixs, extraSigners = [], lookupTables = [], onStage = () => {} }) {
  const { conn, wallet } = ctx;
  const { blockhash, lastValidBlockHeight } = await conn.getLatestBlockhash("confirmed");
  const msg = new TransactionMessage({ payerKey: wallet.publicKey, recentBlockhash: blockhash, instructions: ixs }).compileToV0Message(lookupTables);
  const tx = new VersionedTransaction(msg);
  if (ctx.preflight) {
    onStage("시뮬레이션 중");
    const sim = await conn.simulateTransaction(tx, { sigVerify: false, replaceRecentBlockhash: true, commitment: "confirmed" });
    if (sim.value.err) {
      throw new FlowError("보내기 전 시뮬레이션에서 실패했어요. 지갑 팝업은 띄우지 않았어요.", explainLogs(sim.value.logs, sim.value.err));
    }
  }
  onStage("지갑 팝업에서 서명을 기다려요");
  const signed = await wallet.signTransaction(tx);
  if (extraSigners.length) signed.sign(extraSigners);
  onStage("보내는 중");
  let sig;
  try {
    sig = await conn.sendRawTransaction(signed.serialize(), { skipPreflight: false, preflightCommitment: "confirmed" });
  } catch (e) {
    const logs = e.logs || e.transactionLogs || (typeof e.getLogs === "function" ? await e.getLogs(conn).catch(() => []) : []);
    throw new FlowError("거래가 거부됐어요.", explainLogs(logs, e.message));
  }
  onStage("확정을 기다려요");
  const err = await waitConfirmed(conn, sig, lastValidBlockHeight);
  if (err) {
    const t = await conn.getTransaction?.(sig, { commitment: "confirmed", maxSupportedTransactionVersion: 0 }).catch(() => null);
    throw new FlowError(`거래가 체인에서 실패했어요 (${sig}).`, explainLogs(t?.meta?.logMessages, err));
  }
  return sig;
}

/**
 * 웹소켓 없이 상태를 물어 확정을 기다린다 (무대 네트워크에서 웹소켓이 막혀도 되게).
 * 돌려주는 값: null(성공) 또는 체인 오류. 블록 높이가 유효 범위를 넘으면 만료로 본다.
 */
export async function waitConfirmed(conn, sig, lastValidBlockHeight, { intervalMs = 1000, timeoutMs = 90_000 } = {}) {
  const t0 = Date.now();
  for (;;) {
    const { value } = await conn.getSignatureStatuses([sig]);
    const s = value && value[0];
    if (s && (s.confirmationStatus === "confirmed" || s.confirmationStatus === "finalized")) return s.err || null;
    if (s && s.err) return s.err;
    if (Date.now() - t0 > timeoutMs) throw new FlowError(`확정을 ${timeoutMs / 1000}초 동안 확인하지 못했어요. 탐색기에서 ${sig} 를 확인하세요.`);
    if (lastValidBlockHeight && (Date.now() - t0) > 5000) {
      const h = await conn.getBlockHeight("confirmed").catch(() => 0);
      if (h > lastValidBlockHeight) {
        // 상태 조회가 잠깐 비어 있었을 수 있다 (공개 RPC). 만료라고 하기 전에 전체 기록에서 한 번 더 찾는다.
        // 12-12 devnet: 실제로 finalized 된 거래를 만료로 잘못 알린 적이 있어 넣음.
        const again = await conn.getSignatureStatuses([sig], { searchTransactionHistory: true }).catch(() => null);
        const t = again && again.value && again.value[0];
        if (t && (t.confirmationStatus === "confirmed" || t.confirmationStatus === "finalized" || t.err)) return t.err || null;
        throw new FlowError(`거래가 만료됐어요 (블록 해시 유효 기간 지남). 다시 시도하세요. ${sig}`);
      }
    }
    await new Promise((r) => setTimeout(r, intervalMs));
  }
}

// ---------------------------------------------------------------- 읽기

export async function readMultisig(conn, address) {
  const pk = new PublicKey(address);
  const info = await conn.getAccountInfo(pk, "confirmed");
  if (!info) throw new FlowError(`계정이 없어요: ${pk.toBase58()}`);
  if (!info.owner.equals(multisig.PROGRAM_ID)) throw new FlowError(`Squads v4 멀티시그가 아니에요 (소유 프로그램 ${info.owner.toBase58()}). vault 가 아니라 멀티시그 주소를 넣어 주세요.`);
  const [m] = Multisig.fromAccountInfo(info);
  const vault = vaultOf(pk);
  const vaultInfo = await conn.getAccountInfo(vault, "confirmed");
  return {
    address: pk,
    threshold: m.threshold,
    timeLock: m.timeLock,
    autonomous: m.configAuthority.equals(PublicKey.default),
    transactionIndex: big(m.transactionIndex),
    members: m.members.map((x) => ({ key: x.key, mask: x.permissions.mask })),
    vault,
    vaultLamports: vaultInfo ? vaultInfo.lamports : 0,
  };
}

export async function readProposal(conn, multisigPda, index) {
  const [pda] = multisig.getProposalPda({ multisigPda: new PublicKey(multisigPda), transactionIndex: BigInt(index) });
  const info = await conn.getAccountInfo(pda, "confirmed");
  if (!info) return null;
  const [p] = Proposal.fromAccountInfo(info);
  return { address: pda, status: p.status.__kind, approved: p.approved, rejected: p.rejected };
}

async function treasury(conn) {
  const [pc] = multisig.getProgramConfigPda({});
  const info = await conn.getAccountInfo(pc, "confirmed");
  if (!info) throw new FlowError("Squads program_config 계정을 읽지 못했어요");
  return ProgramConfig.fromAccountInfo(info)[0].treasury;
}

function memberOf(ms, key) {
  const k = new PublicKey(key).toBase58();
  return ms.members.find((m) => m.key.toBase58() === k);
}

// ---------------------------------------------------------------- 2. Squads 멀티시그 (안쪽, 장착 안건을 올리고 승인하는 곳)

/** Squads 멀티시그 2-of-2: 멤버 A, B 모두 Initiate, Vote, Execute. autonomous, time_lock 0. */
export async function createCouncil(ctx, { members, threshold = 2, onStage }) {
  const keys = members.map((k) => new PublicKey(k));
  if (new Set(keys.map((k) => k.toBase58())).size !== keys.length) throw new FlowError("멤버 A 와 멤버 B 는 서로 다른 계정이어야 해요.");
  if (!keys.some((k) => k.equals(ctx.wallet.publicKey))) throw new FlowError("지금 연결된 지갑 계정이 멤버 목록에 없어요.");
  const createKey = Keypair.generate();
  const { multisig: ms, vault } = squadsPdas(createKey.publicKey);
  const ix = multisig.instructions.multisigCreateV2({
    treasury: await treasury(ctx.conn),
    creator: ctx.wallet.publicKey,
    multisigPda: ms,
    configAuthority: null,
    threshold,
    members: keys.map((key) => ({ key, permissions: multisig.types.Permissions.all() })),
    timeLock: 0,
    createKey: createKey.publicKey,
    rentCollector: null,
    memo: "KOVA demo: Squads multisig",
  });
  const sig = await sendTx(ctx, { ixs: [ix], extraSigners: [createKey], onStage });
  return { multisig: ms, vault, sig };
}

// ---------------------------------------------------------------- 3. 바깥 2-of-2 (구조 B)

/**
 * 멤버: 고객(customer, Initiate+Vote) 과 가드 PDA(Vote+Execute). 정족수 2, autonomous, time_lock 0.
 * customer 는 Squads vault (기본) 또는 고객 지갑 하나의 주소(대체 경로).
 */
export function planOuter(customer, guardProgram = GUARD_PROGRAM_ID) {
  const createKey = Keypair.generate();
  const { multisig: ms, vault } = squadsPdas(createKey.publicKey);
  const { guardSigner, config, book } = guardPdas(ms, guardProgram);
  const members = [
    { key: new PublicKey(customer), mask: PERM.INITIATE | PERM.VOTE },
    { key: guardSigner, mask: PERM.VOTE | PERM.EXECUTE },
  ];
  const problem = structureBProblem({ autonomous: true, threshold: 2, members, guardSigner });
  return { createKey, multisig: ms, vault, guardSigner, config, book, members, threshold: 2, problem };
}

export async function createOuter(ctx, { plan, fundLamports = 0n, onStage }) {
  if (plan.problem) throw new FlowError(`구조 B 조건이 맞지 않아요: ${plan.problem.text}`);
  const ixs = [
    multisig.instructions.multisigCreateV2({
      treasury: await treasury(ctx.conn),
      creator: ctx.wallet.publicKey,
      multisigPda: plan.multisig,
      configAuthority: null,
      threshold: plan.threshold,
      members: plan.members.map((m) => ({ key: m.key, permissions: { mask: m.mask } })),
      timeLock: 0,
      createKey: plan.createKey.publicKey,
      rentCollector: null,
      memo: "KOVA demo: outer 2-of-2 (structure B)",
    }),
  ];
  if (BigInt(fundLamports) > 0n) ixs.push(SystemProgram.transfer({ fromPubkey: ctx.wallet.publicKey, toPubkey: plan.vault, lamports: BigInt(fundLamports) }));
  const sig = await sendTx(ctx, { ixs, extraSigners: [plan.createKey], onStage });
  return { sig };
}

// ---------------------------------------------------------------- 장착 전 점검

/**
 * 장착에 드는 lamports: 가드 설정 계정과 장부 계정의 rent (initialize 의 payer 가 냄) + 여유 0.005 SOL.
 * 멀티시그 경로에서는 Squads vault 가 payer 라서, vault 잔액이 이보다 적으면 4단계 거래에서 채운다.
 */
export async function installNeed(conn) {
  const [a, b] = [await conn.getMinimumBalanceForRentExemption(GUARD_CONFIG_LEN), await conn.getMinimumBalanceForRentExemption(GUARD_BOOK_LEN)];
  return BigInt(a) + BigInt(b) + 5_000_000n;
}

/**
 * 바깥 멀티시그에 걸린 Squads spending limit 개수 (S-SPEND). spending limit 은 정족수와 가드를 건너뛰고
 * 돈을 내보낼 수 있어서, 하나라도 있거나 조회하지 못하면 설치를 멈춘다. 안건 번호 0 만으로는 없다고 단정할 수 없다
 * (통제형으로 만든 뒤 autonomous 로 바꾼 경우, explainer_v4 2.2). web/kova.js 의 진단과 같은 조회다.
 */
export async function spendingLimitCount(conn, outer) {
  // 8바이트 구분자를 base58 로 (PublicKey 는 32바이트만 받는다)
  const enc58 = (bytes) => {
    const A = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
    let n = 0n; for (const x of bytes) n = n * 256n + BigInt(x);
    let out = ""; while (n > 0n) { out = A[Number(n % 58n)] + out; n /= 58n; }
    for (const x of bytes) { if (x === 0) out = "1" + out; else break; }
    return out;
  };
  let list;
  try {
    list = await conn.getProgramAccounts(multisig.PROGRAM_ID, {
      commitment: "confirmed",
      dataSlice: { offset: 0, length: 0 },
      filters: [{ memcmp: { offset: 0, bytes: enc58(DISC_SPENDING_LIMIT) } }, { memcmp: { offset: 8, bytes: new PublicKey(outer).toBase58() } }],
    });
  } catch (e) {
    throw new FlowError(`spending limit 을 조회하지 못해 설치를 멈췄어요: ${e.message || e}`);
  }
  return list.length;
}

/** 바깥 멀티시그가 아직 장착 가능한지: 구조 B, 안건 번호 0, spending limit 0개, 가드 설정 계정 없음, 고객 멤버 */
export async function checkOuterReady(conn, outer, customer, guardProgram = GUARD_PROGRAM_ID) {
  const ms = await readMultisig(conn, outer);
  const { guardSigner, config } = guardPdas(outer, guardProgram);
  const problems = [];
  const p = structureBProblem({ autonomous: ms.autonomous, threshold: ms.threshold, members: ms.members, guardSigner });
  if (p) problems.push(`구조 B 조건: ${p.text} (오류 6000)`);
  if (ms.transactionIndex !== 0n) problems.push(`바깥 멀티시그에 이미 안건이 ${ms.transactionIndex}개 있어요 (오류 6015 NotFresh)`);
  if (ms.timeLock !== 0) problems.push(`바깥 멀티시그의 time_lock 이 ${ms.timeLock}초예요. 0이어야 해요 (오류 6020 TimeLockNotZero)`);
  const c = memberOf(ms, customer);
  if (!c || !(c.mask & PERM.VOTE) || new PublicKey(customer).equals(guardSigner)) problems.push("고객 쪽이 Vote 권한 멤버가 아니에요 (오류 6014 NotCustomer)");
  if (await conn.getAccountInfo(config, "confirmed")) problems.push("이미 장착돼 있어요 (가드 설정 계정이 있어요)");
  try {
    const n = await spendingLimitCount(conn, outer);
    if (n > 0) problems.push(`바깥 멀티시그에 spending limit 이 ${n}개 있어요. 정족수와 가드를 건너뛸 수 있어 설치하지 않아요 (S-SPEND)`);
  } catch (e) {
    problems.push(e.message);
  }
  return { ms, guardSigner, config, problems };
}

// ---------------------------------------------------------------- 4. 멤버 A: "KOVA 장착" 안건

export async function proposeInstall(ctx, { council, outer, policy, policyAuthority, attester, onStage }) {
  const bad = policyProblems(policy);
  if (bad.length) throw new FlowError("정책이 운영 바닥 밖이에요.", bad);
  const inner = await readMultisig(ctx.conn, council);
  const me = memberOf(inner, ctx.wallet.publicKey);
  if (!me || !(me.mask & PERM.INITIATE) || !(me.mask & PERM.VOTE)) throw new FlowError("연결된 계정이 Squads 멀티시그에서 안건을 올리고 승인할 권한(Initiate, Vote)이 없어요.");
  const ready = await checkOuterReady(ctx.conn, outer, inner.vault);
  if (ready.problems.length) throw new FlowError("바깥 멀티시그가 장착할 수 있는 상태가 아니에요.", ready.problems);
  // 증명자는 승인하는 쪽과 다른 사람이어야 한다 (독립 증명). Squads 멀티시그 멤버, vault, 지금 지갑이면 보내기 전에 막는다.
  if (!attester) throw new FlowError("증명자 주소가 필요해요. 승인자 멀티시그 밖의 별도 키를 넣으세요.");
  if (memberOf(inner, attester) || attester.equals(inner.vault) || attester.equals(ctx.wallet.publicKey))
    throw new FlowError("독립 증명자가 아니에요: 증명자가 Squads 멀티시그 멤버(또는 그 vault)예요. 멤버가 아닌 별도 키를 넣으세요.");

  const iv = inner.vault;
  const init = initializeIx({ payer: iv, customer: iv, outerMultisig: outer, policy, policyAuthority: policyAuthority || iv, attester });
  const index = inner.transactionIndex + 1n;
  const ixs = [];
  // 가드 설정 계정 rent 는 Squads vault 가 낸다 (initialize 의 payer). 모자라면 같은 거래에서 채운다.
  const need = await installNeed(ctx.conn);
  let topUp = 0n;
  if (BigInt(inner.vaultLamports) < need) {
    topUp = need - BigInt(inner.vaultLamports);
    ixs.push(SystemProgram.transfer({ fromPubkey: ctx.wallet.publicKey, toPubkey: iv, lamports: topUp }));
  }
  const { blockhash } = await ctx.conn.getLatestBlockhash("confirmed");
  ixs.push(
    multisig.instructions.vaultTransactionCreate({
      multisigPda: inner.address,
      transactionIndex: index,
      creator: ctx.wallet.publicKey,
      rentPayer: ctx.wallet.publicKey,
      vaultIndex: 0,
      ephemeralSigners: 0,
      transactionMessage: new TransactionMessage({ payerKey: iv, recentBlockhash: blockhash, instructions: [init] }),
      memo: "KOVA install (guard initialize)",
    }),
    multisig.instructions.proposalCreate({ multisigPda: inner.address, transactionIndex: index, creator: ctx.wallet.publicKey, rentPayer: ctx.wallet.publicKey }),
    multisig.instructions.proposalApprove({ multisigPda: inner.address, transactionIndex: index, member: ctx.wallet.publicKey, memo: "KOVA install" }),
  );
  const sig = await sendTx(ctx, { ixs, onStage });
  return { index, sig, topUp, initData: init.data };
}

// ---------------------------------------------------------------- 5. 멤버 B: 승인

export async function approveInstall(ctx, { council, index, onStage }) {
  const inner = await readMultisig(ctx.conn, council);
  const me = memberOf(inner, ctx.wallet.publicKey);
  if (!me || !(me.mask & PERM.VOTE)) throw new FlowError("연결된 계정이 Squads 멀티시그의 Vote 멤버가 아니에요. 지갑에서 멤버 B 계정으로 바꿔 주세요.");
  const p = await readProposal(ctx.conn, council, index);
  if (!p) throw new FlowError(`Squads 안건 #${index} 가 없어요.`);
  if (p.approved.some((k) => k.equals(ctx.wallet.publicKey))) throw new FlowError("이 계정은 이미 승인했어요. 지갑에서 다른 멤버 계정으로 바꿔 주세요.");
  if (p.status !== "Active") throw new FlowError(`안건 상태가 ${p.status} 라서 승인할 수 없어요.`);
  const ix = multisig.instructions.proposalApprove({ multisigPda: inner.address, transactionIndex: BigInt(index), member: ctx.wallet.publicKey, memo: "KOVA install" });
  const sig = await sendTx(ctx, { ixs: [ix], onStage });
  return { sig };
}

// ---------------------------------------------------------------- 6. 실행

export async function executeInstall(ctx, { council, index, onStage }) {
  const inner = await readMultisig(ctx.conn, council);
  const me = memberOf(inner, ctx.wallet.publicKey);
  if (!me || !(me.mask & PERM.EXECUTE)) throw new FlowError("연결된 계정이 Squads 멀티시그의 Execute 멤버가 아니에요.");
  const p = await readProposal(ctx.conn, council, index);
  if (!p || p.status !== "Approved") throw new FlowError(`안건이 아직 Approved 가 아니에요 (지금 ${p ? p.status : "없음"}, 승인 ${p ? p.approved.length : 0}/${inner.threshold}).`);
  const { instruction, lookupTableAccounts } = await multisig.instructions.vaultTransactionExecute({
    connection: ctx.conn,
    multisigPda: inner.address,
    transactionIndex: BigInt(index),
    member: ctx.wallet.publicKey,
  });
  const sig = await sendTx(ctx, { ixs: [ComputeBudgetProgram.setComputeUnitLimit({ units: 400_000 }), instruction], lookupTables: lookupTableAccounts, onStage });
  return { sig };
}

// ---------------------------------------------------------------- 대체 경로: 고객 지갑 하나가 initialize 에 바로 서명

export async function directInstall(ctx, { outer, policy, policyAuthority, attester, onStage }) {
  const bad = policyProblems(policy);
  if (bad.length) throw new FlowError("정책이 운영 바닥 밖이에요.", bad);
  const me = ctx.wallet.publicKey;
  const ready = await checkOuterReady(ctx.conn, outer, me);
  if (ready.problems.length) throw new FlowError("바깥 멀티시그가 장착할 수 있는 상태가 아니에요.", ready.problems);
  if (!attester) throw new FlowError("증명자 주소가 필요해요. 지갑과 다른 별도 키를 넣으세요.");
  if (attester.equals(me)) throw new FlowError("독립 증명자가 아니에요: 증명자가 이 지갑과 같아요. 다른 사람이 가진 별도 키를 넣으세요.");
  const ix = initializeIx({ payer: me, customer: me, outerMultisig: outer, policy, policyAuthority: policyAuthority || me, attester });
  const sig = await sendTx(ctx, { ixs: [ix], onStage });
  return { sig };
}

// ---------------------------------------------------------------- 7. 결과

export async function readInstalled(conn, outer, guardProgram = GUARD_PROGRAM_ID) {
  const ms = await readMultisig(conn, outer);
  const { guardSigner, config, book } = guardPdas(outer, guardProgram);
  const info = await conn.getAccountInfo(config, "confirmed");
  const bookInfo = await conn.getAccountInfo(book, "confirmed");
  const structure = structureBProblem({ autonomous: ms.autonomous, threshold: ms.threshold, members: ms.members, guardSigner });
  const guardIsMember = ms.members.some((m) => m.key.equals(guardSigner));
  const out = { ms, guardSigner, config, book, structure, installed: false, cfg: null, configLen: info ? info.data.length : 0, bookOk: false };
  out.bookOk = !!bookInfo && bookInfo.owner.equals(guardProgram) && bookInfo.data.length === GUARD_BOOK_LEN && eqBytes(bookInfo.data.subarray(0, 8), DISC_GUARD_BOOK);
  if (info && info.owner.equals(guardProgram) && guardIsMember && info.data.length === GUARD_CONFIG_LEN) {
    out.cfg = decodeGuardConfig(info.data);
    out.installed = out.cfg.discOk && out.cfg.multisig.equals(new PublicKey(outer)) && out.bookOk;
  }
  out.memberLines = ms.members.map((m) => ({ key: m.key.toBase58(), perms: maskText(m.mask), guard: m.key.equals(guardSigner) }));
  return out;
}

// ---------------------------------------------------------------- 설치 뒤 대조

/**
 * readInstalled 결과가 화면에서 고른 값과 같은지 본다. 다른 항목의 문장 목록을 돌려준다 (빈 목록 = 일치).
 * expect = { customer, policyAuthority, attester, policy }
 */
export function compareInstalled(r, expect) {
  const out = [];
  if (!r.installed) return ["가드 설정 계정 또는 지급 기록 장부를 확인하지 못했어요"];
  if (r.structure) out.push(`설치 구조가 깨져 있어요: ${r.structure.text}`);
  if (r.ms.threshold !== 2 || r.ms.members.length !== 2) out.push(`새 금고가 2-of-2 가 아니에요 (${r.ms.threshold}-of-${r.ms.members.length})`);
  if (!r.ms.autonomous) out.push("새 금고에 설정 권한자가 있어요 (autonomous 아님)");
  const cust = r.ms.members.find((m) => !m.key.equals(r.guardSigner));
  if (!cust || cust.key.toBase58() !== new PublicKey(expect.customer).toBase58()) out.push("고객 멤버가 화면에서 고른 계정과 달라요");
  else if (cust.mask !== (PERM.INITIATE | PERM.VOTE)) out.push(`고객 멤버 권한이 Initiate, Vote 가 아니에요 (${maskText(cust.mask)})`);
  const g = r.ms.members.find((m) => m.key.equals(r.guardSigner));
  if (!g || g.mask !== (PERM.VOTE | PERM.EXECUTE)) out.push("가드 권한이 Vote, Execute 가 아니에요");
  const c = r.cfg;
  if (c.policyAuthority.toBase58() !== new PublicKey(expect.policyAuthority).toBase58()) out.push("정책 권한자가 달라요");
  if (c.attester.toBase58() !== new PublicKey(expect.attester).toBase58()) out.push("증명자가 달라요");
  const a = c.policy, b = expect.policy;
  for (const [k, name] of MODULES) if (Number(a[k]) !== Number(b[k] ?? 2)) out.push(`${name} 모듈 값이 달라요`);
  for (const k of ["auth_response", "delay_secs", "exit_delay_secs", "cap_window_secs"]) if (Number(a[k]) !== Number(b[k])) out.push(`정책 값 ${k} 가 달라요`);
  for (const k of ["proof_threshold", "cap_lamports", "new_dest_cap_lamports"]) if (BigInt(a[k]) !== BigInt(b[k])) out.push(`정책 값 ${k} 가 달라요`);
  return out;
}
