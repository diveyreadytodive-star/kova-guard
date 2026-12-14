// KOVA 가드 장착에 필요한 순수 함수: 주소 계산, initialize 명령 바이트, 구조 B 검사, 설정 계정 해석.
// 화면(src/app.js)과 시험 스크립트(verify/*.mjs)가 같은 코드를 쓴다.
// 근거: programs/kova_guard/src/lib.rs (InitArgs, PolicyData, Initialize, GuardConfig),
//       crates/kova_rules/src/config.rs (check_members), cli/src/tx.rs (PolicyArgs::write).
import { PublicKey, SystemProgram, TransactionInstruction } from "@solana/web3.js";
import * as multisig from "@sqds/multisig";

export const SQUADS_ID = multisig.PROGRAM_ID; // SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf
// devnet 운영 바닥 빌드 (정책 지연 60초 이상, 탈출 대기 24시간 이상)
export const GUARD_PROGRAM_ID = new PublicKey("AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ");
export const DEVNET_GENESIS = "EtWTRABZaYq6iMfeYKouRu166VU2xqa1wcaWoxPkrZBG";
export const MAINNET_GENESIS = "5eykt4UsFv8P8NJdTREpY1vzqKqZKvdpKuc147dw2N9d";

export const PERM = { INITIATE: 1, VOTE: 2, EXECUTE: 4 };
export const FLOORS = { delay_secs: 60, exit_delay_secs: 24 * 3600 };
export const LAMPORTS_PER_SOL = 1_000_000_000;

// 가드 계정 크기 (레이아웃 3, 12-12): kova_rules::guard_state 와 같다
// GuardConfig 8(구분자) + INIT_SPACE = 2129, GuardBook (zero-copy) 8 + 2392 = 2400
export const GUARD_CONFIG_LEN = 2129;
export const GUARD_BOOK_LEN = 2400;
// 토큰별 한도 칸 수 (kova_rules::decide::TOKEN_CAP_LEN)
export const TOKEN_CAP_LEN = 4;

// sha256("global:initialize")[0..8]
export const DISC_INITIALIZE = Uint8Array.from([175, 175, 109, 31, 13, 152, 155, 237]);
// sha256("account:GuardConfig")[0..8]
export const DISC_GUARD_CONFIG = Uint8Array.from([0x5f, 0xaf, 0x76, 0x32, 0xc1, 0x71, 0x25, 0xfa]);
// sha256("account:SpendingLimit")[0..8] (Squads v4)
export const DISC_SPENDING_LIMIT = Uint8Array.from([10, 201, 27, 160, 218, 195, 222, 152]);
// sha256("account:GuardBook")[0..8]
export const DISC_GUARD_BOOK = Uint8Array.from([16, 95, 149, 199, 70, 43, 86, 1]);

export function guardPdas(multisigPda, guardProgram = GUARD_PROGRAM_ID) {
  const ms = new PublicKey(multisigPda);
  const [guardSigner, signerBump] = PublicKey.findProgramAddressSync([enc("signer"), ms.toBuffer()], guardProgram);
  const [config, configBump] = PublicKey.findProgramAddressSync([enc("guard"), ms.toBuffer()], guardProgram);
  const [book, bookBump] = PublicKey.findProgramAddressSync([enc("book"), ms.toBuffer()], guardProgram);
  return { guardSigner, signerBump, config, configBump, book, bookBump };
}

export function squadsPdas(createKey) {
  const [ms] = multisig.getMultisigPda({ createKey: new PublicKey(createKey) });
  const [vault] = multisig.getVaultPda({ multisigPda: ms, index: 0 });
  return { multisig: ms, vault };
}

export function vaultOf(multisigPda, index = 0) {
  return multisig.getVaultPda({ multisigPda: new PublicKey(multisigPda), index })[0];
}

/** 모듈 7개. 키는 PolicyData 칸 이름, 값 0 끄기, 1 기록만, 2 차단(집행). 화면 순서와 같다. */
export const MODULES = [
  ["m_auth", "권한 변경"],
  ["m_owner", "소유권 이전"],
  ["m_config", "멀티시그 설정 약화"],
  ["m_proof", "큰 SOL 출금 증명"],
  ["m_cap", "SOL 출금 한도"],
  ["m_token", "토큰 권한과 지급"],
  ["m_lookalike", "닮은 주소"],
];
export const MODE_TEXT = ["끄기", "기록만", "차단"];
const modeOf = (p, k) => (p[k] === undefined ? 2 : Number(p[k]));

/** CLI 기본값과 같은 정책. 모든 모듈 집행(2), M-AUTH 응답 0 = 거부. */
export function defaultPolicy() {
  return {
    m_auth: 2, m_owner: 2, m_config: 2, m_proof: 2, m_cap: 2, m_token: 2, m_lookalike: 2,
    auth_response: 0,
    delay_secs: 60,
    exit_delay_secs: 7 * 86400,
    proof_threshold: 200_000_000n, // 0.2 SOL
    cap_window_secs: 3600,
    cap_lamports: 500_000_000n, // 0.5 SOL
    new_dest_cap_lamports: 150_000_000n, // 0.15 SOL
  };
}

/** 출금 주소록: 새 주소 상한 0 인 금고. 가드는 등록 안 된 주소로 가는 SOL 지급을 증명이 있어도 실행에서
 * 거부한다(사유 12, 12-13). 주소 등록은 propose_change 종류 3 으로 하고 정책 완화와 같은 대기를 거친다. */
export function addressBookOn(p) {
  return BigInt(p.new_dest_cap_lamports) === 0n;
}

/** 가드의 policy_within 과 같은 검사. 실패 사유 문장 목록을 돌려준다. */
export function policyProblems(p) {
  const out = [];
  if (!(p.delay_secs >= FLOORS.delay_secs)) out.push(`정책 지연은 ${FLOORS.delay_secs}초 이상이어야 해요 (오류 6001)`);
  if (!(p.exit_delay_secs >= FLOORS.exit_delay_secs)) out.push(`탈출 대기는 ${FLOORS.exit_delay_secs}초(24시간) 이상이어야 해요 (오류 6001)`);
  if (!(p.cap_window_secs > 0)) out.push("상한 시간창은 0초보다 커야 해요 (오류 6001)");
  if (!(p.delay_secs <= p.exit_delay_secs)) out.push("정책 지연이 탈출 대기보다 길면 안 돼요 (오류 6001)");
  if (![0, 1, 2].includes(p.auth_response)) out.push("M-AUTH 응답은 0, 1, 2 중 하나예요 (오류 6019)");
  for (const [k, name] of MODULES) if (![0, 1, 2].includes(modeOf(p, k))) out.push(`${name} 모듈 값은 끄기, 기록만, 차단 중 하나예요`);
  return out;
}

/** InitArgs { policy: PolicyData, policy_authority, attester, protocols: Vec<ProtocolEntry> } 의 Borsh 바이트 */
export function encodeInitArgs(policy, policyAuthority, attester) {
  const w = new Writer();
  // PolicyData: m_auth, auth_response, m_owner, m_config, m_proof, m_cap
  // 모듈 값을 주지 않은 정책(옛 시험 스크립트)은 모두 집행(2)으로 쓴다. 0 을 2 로 덮지 않는다.
  w.u8(modeOf(policy, "m_auth")).u8(policy.auth_response).u8(modeOf(policy, "m_owner")).u8(modeOf(policy, "m_config")).u8(modeOf(policy, "m_proof")).u8(modeOf(policy, "m_cap"));
  w.i64(policy.delay_secs).i64(policy.exit_delay_secs).u32(0); // min_time_lock 0
  w.u64(policy.proof_threshold).i64(policy.cap_window_secs).u64(policy.cap_lamports).u64(policy.new_dest_cap_lamports);
  w.u8(modeOf(policy, "m_token")).u8(modeOf(policy, "m_lookalike"));
  // 토큰별 한도 4칸 (mint 32, cap u64, proof_threshold u64). 화면은 토큰 한도를 쓰지 않아 빈 칸.
  const caps = policy.token_caps || [];
  for (let i = 0; i < TOKEN_CAP_LEN; i++) {
    const t = caps[i];
    w.bytes(t ? new PublicKey(t.mint).toBytes() : new Uint8Array(32)).u64(t ? t.cap : 0n).u64(t ? t.proof_threshold : 0n);
  }
  w.u8(Math.min(caps.length, TOKEN_CAP_LEN)).u8(policy.unlisted_token_proof ? 1 : 0);
  w.bytes(new PublicKey(policyAuthority).toBytes()).bytes(new PublicKey(attester).toBytes());
  w.u32(0); // protocols: 없음
  return w.done();
}

/**
 * 가드 initialize 명령. 계정 순서는 lib.rs 의 Initialize 와 같다:
 * payer(쓰기, 서명) customer(서명) multisig config(쓰기) guard_signer system_program book(쓰기)
 * 안쪽 멀티시그로 장착할 때는 payer = customer = 안쪽 vault (하니스 inner_setup 과 같다).
 */
export function initializeIx({ payer, customer, outerMultisig, policy, policyAuthority, attester, guardProgram = GUARD_PROGRAM_ID }) {
  const { guardSigner, config, book } = guardPdas(outerMultisig, guardProgram);
  const data = new Uint8Array([...DISC_INITIALIZE, ...encodeInitArgs(policy, policyAuthority, attester)]);
  return new TransactionInstruction({
    programId: guardProgram,
    keys: [
      { pubkey: new PublicKey(payer), isSigner: true, isWritable: true },
      { pubkey: new PublicKey(customer), isSigner: true, isWritable: false },
      { pubkey: new PublicKey(outerMultisig), isSigner: false, isWritable: false },
      { pubkey: config, isSigner: false, isWritable: true },
      { pubkey: guardSigner, isSigner: false, isWritable: false },
      { pubkey: SystemProgram.programId, isSigner: false, isWritable: false },
      { pubkey: book, isSigner: false, isWritable: true },
    ],
    data: Buffer.from(data),
  });
}

/**
 * kova_rules::config::check_members 를 그대로 옮긴 구조 B 검사.
 * members: [{ key: PublicKey|string, mask: number }]
 * 돌려주는 값: null(통과) 또는 { code, text }
 */
export function structureBProblem({ autonomous, threshold, members, guardSigner }) {
  const g = new PublicKey(guardSigner).toBase58();
  const k = (m) => new PublicKey(m.key).toBase58();
  if (!autonomous) return { code: "Controlled", text: "config authority 가 있는 멀티시그예요. autonomous 여야 해요" };
  const gm = members.find((m) => k(m) === g);
  if (!gm) return { code: "GuardNotMember", text: "가드 PDA 가 멤버가 아니에요" };
  if (!(gm.mask & PERM.VOTE)) return { code: "GuardLacksVote", text: "가드 PDA 에 Vote 권한이 없어요" };
  if (!(gm.mask & PERM.EXECUTE)) return { code: "GuardLacksExecute", text: "가드 PDA 에 Execute 권한이 없어요" };
  if (gm.mask & PERM.INITIATE) return { code: "GuardCanInitiate", text: "가드 PDA 가 Initiate 권한을 가지면 안 돼요" };
  if (members.some((m) => k(m) !== g && m.mask & PERM.EXECUTE)) return { code: "OtherExecutor", text: "가드 말고 Execute 권한을 가진 멤버가 있어요" };
  const others = members.filter((m) => k(m) !== g && m.mask & PERM.VOTE).length;
  if (others >= threshold) return { code: "GuardNotRequired", text: "가드 표 없이도 정족수가 차요" };
  return null;
}

export function maskText(mask) {
  const p = [];
  if (mask & PERM.INITIATE) p.push("Initiate");
  if (mask & PERM.VOTE) p.push("Vote");
  if (mask & PERM.EXECUTE) p.push("Execute");
  return p.join(", ") || "없음";
}

/** GuardConfig 계정 해석 (앞부분만: 키 셋, bump 둘, 정책, 대기 정책 유무) */
export function decodeGuardConfig(data) {
  const b = Uint8Array.from(data);
  const r = new Reader(b);
  const disc = r.take(8);
  const out = {
    discOk: eq(disc, DISC_GUARD_CONFIG),
    multisig: new PublicKey(r.take(32)),
    policyAuthority: new PublicKey(r.take(32)),
    attester: new PublicKey(r.take(32)),
    bump: r.u8(),
    signerBump: r.u8(),
  };
  out.policy = {
    m_auth: r.u8(), auth_response: r.u8(), m_owner: r.u8(), m_config: r.u8(), m_proof: r.u8(), m_cap: r.u8(),
    delay_secs: Number(r.i64()), exit_delay_secs: Number(r.i64()), min_time_lock: r.u32(),
    proof_threshold: r.u64(), cap_window_secs: Number(r.i64()), cap_lamports: r.u64(), new_dest_cap_lamports: r.u64(),
    m_token: r.u8(), m_lookalike: r.u8(),
  };
  const caps = [];
  for (let i = 0; i < TOKEN_CAP_LEN; i++) caps.push({ mint: new PublicKey(r.take(32)), cap: r.u64(), proof_threshold: r.u64() });
  out.policy.token_cap_count = r.u8();
  out.policy.unlisted_token_proof = r.u8();
  out.policy.token_caps = caps.slice(0, out.policy.token_cap_count);
  out.pending = r.u8() === 1;
  return out;
}

// 가드 오류 번호 (lib.rs GuardError 순서, 6000부터)
export const GUARD_ERRORS = [
  ["InstallInvariant", "바깥 멀티시그가 구조 B 조건을 만족하지 않아요"],
  ["BelowFloor", "정책이 운영 바닥 밖이에요 (지연 60초 이상, 탈출 대기 24시간 이상, 지연은 탈출 대기 이하)"],
  ["TooManyProtocols", "프로토콜 항목이 너무 많아요"],
  ["NotSquads", "Squads v4 계정이 아니에요"],
  ["Unparseable", "Squads 계정을 해석하지 못했어요"],
  ["Mismatch", "멀티시그나 안건 번호가 맞지 않아요"],
  ["NotActive", "안건이 Active 상태가 아니에요"],
  ["NotApproved", "안건이 Approved 상태가 아니에요"],
  ["NoPending", "대기 중인 정책이 없어요"],
  ["HoldNotElapsed", "지연 시간이 아직 지나지 않았어요"],
  ["ExitAlreadyRequested", "탈출을 이미 요청했어요"],
  ["ExitNotReady", "탈출 요청이 없거나 대기가 끝나지 않았어요"],
  ["ExitInvalid", "올바른 탈출 설정 거래가 아니에요"],
  ["UseExitPath", "가드를 빼는 설정 거래는 탈출 경로로만 가능해요"],
  ["NotCustomer", "서명자가 바깥 멀티시그의 고객 멤버(Vote 권한, 가드 아님)가 아니에요"],
  ["NotFresh", "안건을 한 번이라도 만든 멀티시그에는 장착할 수 없어요 (안건 번호 0일 때만)"],
  ["LookupTablesMissing", "주소 조회 테이블 계정이 빠졌어요"],
  ["CancelNotRequested", "고객 멤버의 취소 요청이 없어요"],
  ["RotationOrderMismatch", "등록한 권한 교체 주문과 맞지 않아요"],
  ["PolicyValueInvalid", "정책 값이 범위 밖이에요 (M-AUTH 응답은 0, 1, 2)"],
  ["TimeLockNotZero", "바깥 멀티시그의 time_lock 이 0이 아니에요 (탈출 경로가 승인과 실행을 한 번에 해서 0이어야 해요)"],
  ["PendingExpired", "기다리던 변경이 만료됐어요. 다시 만들어 주세요"],
  ["ProtocolExists", "이미 등록된 프로토콜 항목이에요"],
  ["ProtocolNotFound", "등록되지 않은 프로토콜 항목이에요"],
  ["ProposalNotFinished", "안건이 아직 끝나지 않았어요"],
  ["NotExited", "가드가 아직 탈출하지 않았어요"],
  ["RotationTooLong", "권한 교체 주문이 너무 길어요"],
];

/** 로그에서 사람이 읽을 오류 설명을 뽑는다 */
export function explainLogs(logs = [], err) {
  const lines = [];
  for (const l of logs || []) {
    const m = /Error Code: (\w+)\. Error Number: (\d+)\. Error Message: (.*)$/.exec(l);
    if (m) {
      const i = GUARD_ERRORS.findIndex((e) => e[0] === m[1]);
      const isGuard = i >= 0 && Number(m[2]) === 6000 + i && /kova_guard/.test(l);
      lines.push(isGuard ? `KOVA 가드 오류 ${m[2]} ${m[1]}: ${GUARD_ERRORS[i][1]}` : `오류 ${m[2]} ${m[1]}: ${m[3]}`);
    }
    if (/install refused/.test(l)) lines.push(`설치 거부 사유: ${l.replace(/^Program log: /, "")}`);
  }
  if (!lines.length && err) lines.push(typeof err === "string" ? err : JSON.stringify(err));
  return lines;
}

export function sol(lamports) {
  const n = Number(lamports) / LAMPORTS_PER_SOL;
  return `${n.toLocaleString("ko-KR", { maximumFractionDigits: 6 })} SOL`;
}

export function solToLamports(s) {
  const t = String(s).trim();
  if (!/^\d+(\.\d{1,9})?$/.test(t)) throw new Error(`SOL 금액 형식이 아니에요: ${s}`);
  const [i, f = ""] = t.split(".");
  return BigInt(i) * 1_000_000_000n + BigInt((f + "000000000").slice(0, 9));
}

// ---------------------------------------------------------------- 바이트 도구

function enc(s) {
  return new TextEncoder().encode(s);
}

function eq(a, b) {
  return a.length === b.length && a.every((x, i) => x === b[i]);
}

class Writer {
  constructor() {
    this.a = [];
  }
  u8(v) {
    this.a.push(Number(v) & 0xff);
    return this;
  }
  le(v, n, signed) {
    let x = BigInt(v);
    if (signed && x < 0n) x = (1n << BigInt(8 * n)) + x;
    if (x < 0n || x >= 1n << BigInt(8 * n)) throw new Error(`값이 범위 밖이에요: ${v}`);
    for (let i = 0; i < n; i++) {
      this.a.push(Number(x & 0xffn));
      x >>= 8n;
    }
    return this;
  }
  u32(v) {
    return this.le(v, 4, false);
  }
  u64(v) {
    return this.le(v, 8, false);
  }
  i64(v) {
    return this.le(v, 8, true);
  }
  bytes(b) {
    for (const x of b) this.a.push(x);
    return this;
  }
  done() {
    return Uint8Array.from(this.a);
  }
}

class Reader {
  constructor(b) {
    this.b = b;
    this.o = 0;
  }
  take(n) {
    const s = this.b.slice(this.o, this.o + n);
    this.o += n;
    return s;
  }
  u8() {
    return this.b[this.o++];
  }
  le(n) {
    let x = 0n;
    for (let i = n - 1; i >= 0; i--) x = (x << 8n) | BigInt(this.b[this.o + i]);
    this.o += n;
    return x;
  }
  u32() {
    return Number(this.le(4));
  }
  u64() {
    return this.le(8);
  }
  i64() {
    const x = this.le(8);
    return x >= 1n << 63n ? x - (1n << 64n) : x;
  }
}
