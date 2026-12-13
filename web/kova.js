// KOVA web core: RPC reads in JS, all judging in kova_rules (WASM).
// Same lookups as cli/src/collect.rs. Usable from the page and from Node (tests).

export const SQUADS_V4 = "SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf";
export const STAKE = "Stake11111111111111111111111111111111111111";
export const LOADER_V3 = "BPFLoaderUpgradeab1e11111111111111111111111";
export const SYSTEM = "11111111111111111111111111111111";
export const TOKEN = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
export const TOKEN_2022 = "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb";
export const KOVA_GUARD_DEFAULT = "74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX";
// 12-13: with no guard program given, diagnose() looks for these in order (same as `kova score`).
export const KNOWN_GUARDS = [
  { id: "AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ", kind: "production", label: "운영 설정" },
  { id: KOVA_GUARD_DEFAULT, kind: "development", label: "개발 모드, 대기 단축" },
];
export function guardLabel(id) {
  return KNOWN_GUARDS.find((g) => g.id === id)?.label || "직접 지정한 프로그램";
}
export const DEFAULT_RPC = "https://api.mainnet-beta.solana.com";

// These edits compose with a customer's existing Policy. The on-chain guard already
// implements all of these fields; the editor does not send a policy transaction.
export function applyIncidentControl(policy, control, holdMinutes) {
  if (control === "invoice") return { ...policy, m_proof: 2, proof_threshold: 0 };
  if (control === "reject") return { ...policy, m_auth: 2, auth_response: 0 };
  if (control !== "retain" && control !== "delay") throw new Error("보완할 정책을 선택하세요.");
  if (control === "retain" && policy.auth_response === 0) return { ...policy, m_auth: 2 };
  const seconds = holdMinutes * 60;
  if (!Number.isSafeInteger(holdMinutes) || holdMinutes < 1 || !Number.isSafeInteger(seconds) || seconds > policy.exit_delay_secs) {
    throw new Error("대기 시간은 1분 이상이고 가드 제거 대기 이하여야 합니다.");
  }
  return { ...policy, m_auth: 2, auth_response: control === "retain" ? policy.auth_response : 1, delay_secs: Math.max(policy.delay_secs, seconds) };
}

export function customerPolicy(policy, customer) {
  const protectedPayments = applyIncidentControl(policy, "invoice");
  switch (customer) {
    case "dao": return applyIncidentControl(protectedPayments, "retain", 60);
    case "validator": return applyIncidentControl(protectedPayments, "retain", 240);
    case "game": return applyIncidentControl(protectedPayments, "reject");
    case "payments": return { ...applyIncidentControl(protectedPayments, "delay", 60), auth_response: 2 };
    default: throw new Error("고객 유형을 선택하세요.");
  }
}

function validKey(value) {
  return typeof value === "string" && /^[1-9A-HJ-NP-Za-km-z]{32,44}$/.test(value) && b58decode(value).length === 32;
}

// Local pre-signing check for one SOL payment. The independent ledger is supplied
// by the attester. Settlement and concurrent reservations belong to that ledger.
export function reconcileInvoice(request, ledger) {
  if (!request || typeof request.invoice_id !== "string" || !request.invoice_id.trim() ||
      !validKey(request.multisig) || !validKey(request.recipient) ||
      typeof request.lamports !== "string" || !/^[1-9]\d{0,19}$/.test(request.lamports) ||
      BigInt(request.lamports) > 18446744073709551615n || !Array.isArray(ledger)) {
    return { matched: false, message: "청구 번호, 두 주소, lamport 정수 문자열과 원장 배열 형식을 확인하세요." };
  }
  const matches = ledger.filter((row) => row?.invoice_id === request.invoice_id && row.multisig === request.multisig);
  if (!matches.length) return { matched: false, message: "이 금고의 승인 원장에 해당 청구 번호가 없습니다." };
  if (matches.length !== 1) return { matched: false, message: "같은 청구 번호가 중복되어 지급 근거를 확정할 수 없습니다." };
  const [entry] = matches;
  if (entry.status !== "approved") return { matched: false, message: "원장이 승인 후 미지급 상태가 아닙니다." };
  if (entry.recipient !== request.recipient || entry.lamports !== request.lamports) {
    return { matched: false, message: "원장의 수신 주소 또는 금액이 지급 요청과 다릅니다." };
  }
  return { matched: true, message: "청구 번호, 금고, 수신 주소와 금액이 승인 원장과 일치합니다." };
}

function validDay(s) {
  if (typeof s !== "string" || !/^\d{4}-\d{2}-\d{2}$/.test(s)) return false;
  const d = new Date(s + "T00:00:00Z");
  return Number.isFinite(d.getTime()) && d.toISOString().slice(0, 10) === s;
}

// Each source row describes a single occurrence, not an indefinite recipient allowance.
export function reviewPaymentMonth(requests, ledger) {
  const fail = message => ({ matched: false, message });
  if (!Array.isArray(requests) || !requests.length || !Array.isArray(ledger)) return fail("월별 지급 목록과 독립 승인 원장 배열을 입력하세요.");
  const first = requests[0];
  if (!validDay(first?.pay_date)) return fail("지급일은 유효한 YYYY-MM-DD 날짜여야 합니다.");
  const month = first.pay_date.slice(0, 7);
  const ids = new Set();
  let total = 0n;
  for (const row of requests) {
    if (!validDay(row?.pay_date) || row.pay_date.slice(0, 7) !== month || row.multisig !== first.multisig || ids.has(row.invoice_id)) {
      return fail("한 금고의 한 달치 목록을 넣고 각 회차에 고유한 청구 번호를 쓰세요.");
    }
    const check = reconcileInvoice(row, ledger);
    if (!check.matched) return check;
    const entry = ledger.find(x => x?.multisig === row.multisig && x.invoice_id === row.invoice_id);
    if (entry.pay_date !== row.pay_date) return fail("지급일이 독립 승인 원장과 다릅니다.");
    ids.add(row.invoice_id);
    total += BigInt(row.lamports);
  }
  const missing = ledger.some(row => row?.multisig === first.multisig && row.status === "approved" &&
    typeof row.pay_date === "string" && row.pay_date.startsWith(month + "-") && !ids.has(row.invoice_id));
  if (missing) return fail("이 달 승인 원장에 있는 회차가 지급 목록에서 빠졌습니다.");
  return { matched: true, month, count: ids.size, totalLamports: total.toString(), message: `${month} 지급 ${ids.size}건의 회차와 지급 근거가 모두 일치합니다.` };
}

export function matchScheduledPayment(request, reviewed, currentLedger, kstDay) {
  if (!validDay(kstDay) || !Array.isArray(reviewed)) return false;
  const planned = reviewed.filter(x => x?.multisig === request?.multisig && x.invoice_id === request?.invoice_id);
  return planned.length === 1 && planned[0].pay_date === kstDay &&
    planned[0].recipient === request.recipient && planned[0].lamports === request.lamports &&
    reconcileInvoice(request, currentLedger).matched &&
    currentLedger.find(x => x?.multisig === request.multisig && x.invoice_id === request.invoice_id)?.pay_date === kstDay;
}

// One decoded upgrade-authority rotation, compared with the operator's independent change register.
export function matchRotation(change, register, kstDay) {
  const keys = ["multisig", "program", "current_authority", "new_authority"];
  if (!validDay(kstDay) || !change || !keys.every(k => validKey(change[k])) ||
      change.current_authority === change.new_authority || !Array.isArray(register) ||
      typeof change.change_id !== "string" || !change.change_id.trim()) return false;
  const found = register.filter(x => x?.change_id === change.change_id && x.multisig === change.multisig);
  return found.length === 1 && found[0].status === "approved" && found[0].review_date === kstDay &&
    keys.every(k => found[0][k] === change[k]);
}

// ---------- base58 / base64 ----------
// Unsigned Anchor instruction. All sensitive actions stay with the policy authority.
export async function rotationRegistration(kova, change, register, kstDay, now) {
  if (!matchRotation(change, register, kstDay)) throw Error("승인 변경표와 교체 내용이 일치해야 합니다.");
  const order = register.find(row => row?.multisig === change.multisig && row.change_id === change.change_id);
  const {guard_program, policy_authority, tx_index, expires_at} = order;
  if (!validKey(guard_program) || !validKey(policy_authority) || change.tx_index !== tx_index ||
      change.guard_program !== guard_program || typeof tx_index !== "string" ||
      !/^[1-9]\d{0,19}$/.test(tx_index) || BigInt(tx_index) > 0xffffffffffffffffn ||
      !Number.isSafeInteger(expires_at) || expires_at <= now) {
    throw Error("양쪽 기록의 가드 주소와 안건 번호, 원장의 정책 권한자와 만료 초를 확인하세요.");
  }
  const le64 = n => {
    const data = new Uint8Array(8);
    new DataView(data.buffer).setBigUint64(0, BigInt(n), true);
    return data;
  };
  const vault = key32(change.multisig);
  const index = le64(tx_index);
  const config = kova.pda(guard_program,[enc.encode("guard"),vault]);
  const tx = kova.pda(SQUADS_V4,[enc.encode("multisig"),vault,enc.encode("transaction"),index]);
  const receipt = kova.pda(guard_program,[enc.encode("rotation"),key32(config),index]);
  const discriminator = new Uint8Array(await crypto.subtle.digest("SHA-256",enc.encode("global:register_rotation"))).slice(0,8);
  const keys = [policy_authority,config,tx,receipt,SYSTEM].map((pubkey,i) => ({pubkey,isSigner:i===0,isWritable:i===0||i===3}));
  return {programId:guard_program,keys,dataBase64:b64e(cat(discriminator,index,key32(change.program),
    key32(change.current_authority),key32(change.new_authority),le64(expires_at))),
    executeRemainingAccount:{pubkey:receipt,isSigner:false,isWritable:false}};
}

const A = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
export function b58decode(s) {
  let n = 0n;
  for (const c of s) {
    const i = A.indexOf(c);
    if (i < 0) throw new Error("base58 문자가 아니에요: " + c);
    n = n * 58n + BigInt(i);
  }
  const out = [];
  while (n > 0n) { out.unshift(Number(n & 255n)); n >>= 8n; }
  for (const c of s) { if (c === "1") out.unshift(0); else break; }
  return Uint8Array.from(out);
}
export function b58encode(b) {
  let n = 0n;
  for (const x of b) n = (n << 8n) + BigInt(x);
  let s = "";
  while (n > 0n) { s = A[Number(n % 58n)] + s; n /= 58n; }
  for (const x of b) { if (x === 0) s = "1" + s; else break; }
  return s;
}
export function key32(s) {
  const k = b58decode(s.trim());
  if (k.length !== 32) throw new Error("Solana 주소 형식이 아니에요");
  return k;
}
const b64e = (u8) => { let s = ""; for (const x of u8) s += String.fromCharCode(x); return btoa(s); };
const b64d = (s) => Uint8Array.from(atob(s), (c) => c.charCodeAt(0));
const cat = (...a) => { const o = new Uint8Array(a.reduce((n, x) => n + x.length, 0)); let i = 0; for (const x of a) { o.set(x, i); i += x.length; } return o; };
const u32 = (n) => { const b = new Uint8Array(4); new DataView(b.buffer).setUint32(0, n, true); return b; };
const eq = (a, b) => a.length === b.length && a.every((x, i) => x === b[i]);
const enc = new TextEncoder();

// ---------- WASM (kova_rules) ----------
export async function loadKova(wasmSource) {
  const { instance } = await WebAssembly.instantiate(wasmSource, {});
  const x = instance.exports;
  const call = (fn, input) => {
    let p = 0;
    if (input) { p = x.kova_alloc(input.length); new Uint8Array(x.memory.buffer, p, input.length).set(input); }
    const r = input ? fn(p, input.length) : fn();
    const len = new DataView(x.memory.buffer).getUint32(r, true);
    const bytes = new Uint8Array(x.memory.buffer, r + 4, len).slice();
    x.kova_free(r, len + 4);
    if (input) x.kova_free(p, input.length);
    return bytes;
  };
  return {
    pda(programB58, seeds) {
      const parts = [key32(programB58), Uint8Array.of(seeds.length)];
      for (const s of seeds) parts.push(Uint8Array.of(s.length), s);
      const r = call(x.kova_pda, cat(...parts));
      return b58encode(r.slice(0, 32));
    },
    onCurve(keyB58) {
      const k = key32(keyB58);
      const p = x.kova_alloc(32);
      new Uint8Array(x.memory.buffer, p, 32).set(k);
      const r = x.kova_on_curve(p);
      x.kova_free(p, 32);
      return r === 1;
    },
    score(input) { return JSON.parse(new TextDecoder().decode(call(x.kova_score, input))); },
    rules() { return JSON.parse(new TextDecoder().decode(call(x.kova_rules))); },
  };
}

// Score v2 (12-13): rules whose coverage item could not be read (bit i = rules[i]).
// Each rule names its coverage item (`input`), so the page and the CLI share one map.
export function ruleMasks(rules, coverage) {
  let unverified = 0, notApplicable = 0;
  rules.forEach((rule, i) => {
    const states = coverage.filter(([item]) => item === rule.input).map(([, state]) => state);
    if (states.some((s) => s === "failed" || s === "unchecked")) unverified |= 1 << i;
    else if (states.length && states.every((s) => s === "na")) notApplicable |= 1 << i;
  });
  return { unverified: unverified >>> 0, notApplicable: notApplicable >>> 0 };
}

export function scoreInput({ msData, guard = null, spendingLimits = [], stakeSingleKey = 0, upgradeSingleKey = false, adminSingleKey = false, hotNoProof = false, tokenDelegated = 0, tokenCloseOther = 0, install, masks, guardConfig }) {
  // 12-13: the guard config block follows the masks, so masks (zeros if none) come first
  if (guardConfig && !masks) masks = { unverified: 0, notApplicable: 0 };
  let installBlock = new Uint8Array(masks ? 1 : 0);
  if (install) {
    const guardSeen = ["not_member", "config_missing", "installed", "unknown"].indexOf(install.guardSeen);
    const lookup = ["checked", "failed"].indexOf(install.spendingLimitLookup);
    if (guardSeen < 0 || lookup < 0) throw new Error("설치 판정의 조회 상태를 확인할 수 없습니다.");
    installBlock = cat(Uint8Array.of(1, guardSeen, lookup), key32(install.guardSigner));
  }
  return cat(
    u32(msData.length), msData,
    Uint8Array.of(guard ? 1 : 0), guard ? key32(guard) : new Uint8Array(32),
    u32(spendingLimits.length), Uint8Array.from(spendingLimits.map((d) => (d ? 1 : 0))),
    u32(stakeSingleKey), Uint8Array.of(upgradeSingleKey ? 1 : 0, adminSingleKey ? 1 : 0, hotNoProof ? 1 : 0),
    u32(tokenDelegated), u32(tokenCloseOther), installBlock,
    masks ? cat(u32(masks.unverified), u32(masks.notApplicable)) : new Uint8Array(0),
    guardConfig ? cat(u32(guardConfig.length), guardConfig) : new Uint8Array(0),
  );
}

// ---------- RPC ----------
export function rpcClient(url, signal) {
  const sleep = (ms) => new Promise((resolve, reject) => {
    signal?.throwIfAborted();
    const timer = setTimeout(() => { signal?.removeEventListener("abort", abort); resolve(); }, ms);
    function abort() { clearTimeout(timer); reject(signal.reason); }
    signal?.addEventListener("abort", abort, { once: true });
  });
  async function call(method, params) {
    for (const wait of [0, 1500, 3000, 6000]) {
      if (wait) await sleep(wait);
      signal?.throwIfAborted();
      const timeout = AbortSignal.timeout(60_000);
      const requestSignal = signal ? AbortSignal.any([signal, timeout]) : timeout;
      let res;
      try {
        res = await fetch(url, { method: "POST", signal: requestSignal, headers: { "content-type": "application/json" }, body: JSON.stringify({ jsonrpc: "2.0", id: 1, method, params }) });
      } catch (e) {
        signal?.throwIfAborted();
        throw new Error(timeout.aborted ? "RPC 응답 시간이 초과됐습니다. 다시 시도하세요." : "RPC에 연결하지 못했습니다. 주소와 연결 상태를 확인하세요.");
      }
      if (res.status === 429) continue;
      if (res.status === 403) throw new Error("RPC가 요청을 거부했어요(403). 공개 RPC는 브라우저 요청을 막아요. `kova web`으로 열거나 RPC 설정에 전용 RPC 주소를 넣어 주세요");
      if (res.status === 404 || res.status === 405 || res.status === 501) throw new Error("RPC 주소에 응답이 없어요. `kova web`으로 열었는지, RPC 설정 주소가 맞는지 확인해 주세요");
      if (!res.ok) throw new Error("RPC 요청 실패 (HTTP " + res.status + ")");
      const j = await res.json();
      if (j.error) throw new Error("RPC 오류: " + j.error.message);
      return j.result;
    }
    throw new Error("RPC 요청 한도 초과(429). 전용 RPC 주소를 넣어 주세요");
  }
  const acc = (v) => {
    if (typeof v?.owner !== "string" || !Number.isFinite(v.lamports) || v.lamports < 0 ||
        !Array.isArray(v.data) || typeof v.data[0] !== "string" || v.data[1] !== "base64") {
      throw new Error("RPC 계정 응답 형식을 확인할 수 없습니다.");
    }
    return { owner: v.owner, lamports: v.lamports, data: b64d(v.data[0]) };
  };
  return {
    async account(k) {
      const r = await call("getAccountInfo", [k, { encoding: "base64", commitment: "confirmed" }]);
      return r?.value === null ? null : acc(r?.value);
    },
    async programAccounts(program, filters, slice) {
      const cfg = { encoding: "base64", commitment: "confirmed", filters };
      if (slice) cfg.dataSlice = { offset: slice[0], length: slice[1] };
      const r = await call("getProgramAccounts", [program, cfg]);
      return r.map((it) => ({ pubkey: it.pubkey, ...acc(it.account) }));
    },
  };
}
const memcmp = (offset, bytes) => ({ memcmp: { offset, bytes: b64e(bytes), encoding: "base64" } });

async function accountDisc(name) {
  const h = new Uint8Array(await crypto.subtle.digest("SHA-256", enc.encode("account:" + name)));
  return h.slice(0, 8);
}
function spendingLimitDestEmpty(d) {
  let o = 8 + 32 + 32 + 1 + 32 + 8 + 1 + 8 + 8 + 1;
  const dv = new DataView(d.buffer, d.byteOffset, d.byteLength);
  if (d.length < o + 4) return true;
  o += 4 + 32 * dv.getUint32(o, true);
  if (d.length < o + 4) return true;
  return dv.getUint32(o, true) === 0;
}

// ---------- diagnose ----------
export async function diagnose(kova, rpcUrl, msAddr, { vaults = [0], guardProgram = "", progress = () => {}, signal } = {}) {
  const rpc = rpcClient(rpcUrl, signal);
  if (!Array.isArray(vaults) || !vaults.length || vaults.some((v) => !Number.isInteger(v) || v < 0 || v > 255)) {
    throw new Error("금고 번호는 0부터 255까지의 정수여야 합니다.");
  }
  vaults = [...new Set(vaults)];
  const ms = key32(msAddr);
  const coverage = [];
  progress("멀티시그 읽는 중");
  const a = await rpc.account(msAddr);
  if (!a) throw new Error("계정이 없어요 (주소나 네트워크를 확인하세요)");
  if (a.owner !== SQUADS_V4) {
    throw new Error("Squads v4 멀티시그 계정이 아니에요" + (a.owner === SYSTEM ? ". 일반 지갑이나 vault 주소로 보여요. 멀티시그(설정 계정) 주소를 넣어 주세요" : ""));
  }
  const pre = kova.score(scoreInput({ msData: a.data }));
  if (!pre.ok) throw new Error(pre.error);
  const members = pre.multisig.members;

  // guard: a given program is the only one read; otherwise the first known guard among the members
  const guardAuto = !guardProgram;
  let guardFound = true;
  if (guardAuto) {
    const hit = KNOWN_GUARDS.find((g) => members.some((m) => m.key === kova.pda(g.id, [enc.encode("signer"), ms])));
    guardFound = !!hit;
    guardProgram = (hit || KNOWN_GUARDS[0]).id;
  }
  const guardSigner = kova.pda(guardProgram, [enc.encode("signer"), ms]);
  const guardCfg = kova.pda(guardProgram, [enc.encode("guard"), ms]);
  let guardStatus = "not_member";
  let guardKeys = null;
  let layout = null;
  let delays = null;
  let guardConfig = null;
  if (!members.some((m) => m.key === guardSigner)) {
    coverage.push(["가드", "checked", guardAuto
      ? "알려진 가드 둘(" + KNOWN_GUARDS.map((g) => g.id.slice(0, 4) + "… " + g.label.split(",")[0]).join(", ") + ")이 멤버에 없습니다."
      : "이 프로그램의 가드가 멤버에 없습니다."]);
  } else {
    try {
      const config = await rpc.account(guardCfg);
      if (!config) {
        guardStatus = "config_missing";
        coverage.push(["가드", "checked", "가드 멤버는 있지만 설정 계정이 없습니다."]);
      } else {
        if (config.owner !== guardProgram) throw new Error("가드 설정 계정의 소유자가 다릅니다.");
        const data = config.data;
        if (data.length !== 2129) {
          layout = data.length === 1842 ? "빌드 D" : "다른 빌드";
          guardStatus = "unknown";
          coverage.push(["가드", "unchecked", layout + "의 가드입니다. 보호 범위 확인 불가"]);
        } else {
          if (!eq(data.subarray(0, 8), await accountDisc("GuardConfig")) || !eq(data.subarray(8, 40), ms)) {
            throw new Error("이 금고의 가드 설정인지 확인할 수 없습니다.");
          }
          layout = "레이아웃 3";
          const book = await rpc.account(kova.pda(guardProgram, [enc.encode("book"), ms]));
          if (!book || book.owner !== guardProgram || book.data.length !== 2400 ||
              !eq(book.data.subarray(0, 8), await accountDisc("GuardBook"))) {
            throw new Error("지급 기록 장부를 확인하지 못했습니다.");
          }
          // GuardConfig keys follow the discriminator and multisig. Policy starts after both bumps.
          const policyAuthority = b58encode(data.subarray(40, 72));
          const attester = b58encode(data.subarray(72, 104));
          const attesterIsMember = members.some((member) => member.key === attester);
          guardKeys = { policyAuthority, attester, policyAuthorityIsMember: members.some((member) => member.key === policyAuthority),
            attesterIsMember, attesterIndependent: !attesterIsMember };
          const view = new DataView(data.buffer, data.byteOffset, data.byteLength);
          delays = { policy: view.getBigInt64(112, true), exit: view.getBigInt64(120, true) };
          guardStatus = "installed";
          guardConfig = data; // 12-13: module modes and exit state go to the scorer
          coverage.push(["가드", "checked", "가드 설정과 지급 기록 확인"]);
        }
      }
    } catch (e) {
      signal?.throwIfAborted();
      guardStatus = "unknown";
      coverage.push(["가드", "failed", e.message]);
    }
  }

  // vaults
  progress("vault 확인 중");
  const vaultRows = [];
  for (const i of vaults) {
    signal?.throwIfAborted();
    const v = kova.pda(SQUADS_V4, [enc.encode("multisig"), ms, enc.encode("vault"), Uint8Array.of(i)]);
    let sol = 0;
    let solStatus;
    try {
      const va = await rpc.account(v);
      solStatus = va ? "checked" : "no_account";
      if (va) sol = va.lamports / 1e9;
    } catch (e) {
      solStatus = "failed";
      coverage.push(["vault 잔액", "failed", "#" + i + " " + e.message]);
    }
    vaultRows.push({ index: i, key: v, sol, solStatus });
  }

  // spending limits
  progress("spending limit 확인 중");
  const spendingLimits = [];
  let spendingLimitLookup = "checked";
  try {
    const l = await rpc.programAccounts(SQUADS_V4, [memcmp(0, await accountDisc("SpendingLimit")), memcmp(8, ms)]);
    for (const x of l) spendingLimits.push(spendingLimitDestEmpty(x.data));
    coverage.push(["spending limit", "checked", `${l.length}개`]);
  } catch (e) {
    spendingLimitLookup = "failed";
    coverage.push(["spending limit", "failed", e.message]);
  }

  const singleKeys = members.filter((m) => m.single_key).map((m) => m.key);
  if (!pre.multisig.autonomous && kova.onCurve(pre.multisig.config_authority) && !singleKeys.includes(pre.multisig.config_authority)) {
    singleKeys.push(pre.multisig.config_authority);
  }

  // stake (withdrawer @44)
  progress("stake 권한 확인 중");
  let stakeSingle = 0, stakeVault = 0, stakeErr = null;
  try {
    for (const k of singleKeys) stakeSingle += (await rpc.programAccounts(STAKE, [memcmp(44, key32(k))], [0, 0])).length;
    for (const v of vaultRows) stakeVault += (await rpc.programAccounts(STAKE, [memcmp(44, key32(v.key))], [0, 0])).length;
  } catch (e) { stakeErr = e.message; }
  coverage.push(stakeErr ? ["stake 권한", "failed", stakeErr] : ["stake 권한", "checked", `단일 키 withdrawer ${stakeSingle}개, vault withdrawer ${stakeVault}개`]);

  // upgrade authority (ProgramData: tag 3, flag @12, key @13)
  progress("업그레이드 권한 확인 중");
  const programs = [];
  let upgErr = null;
  try {
    const targets = [...singleKeys.map((k) => [k, true]), ...vaultRows.map((v) => [v.key, false])];
    for (const [k, single] of targets) {
      const l = await rpc.programAccounts(LOADER_V3, [memcmp(0, Uint8Array.of(3, 0, 0, 0)), memcmp(12, cat(Uint8Array.of(1), key32(k)))], [0, 0]);
      for (const pd of l) {
        let program = null;
        try {
          const p = await rpc.programAccounts(LOADER_V3, [memcmp(0, cat(Uint8Array.of(2, 0, 0, 0), key32(pd.pubkey)))], [0, 0]);
          program = p[0]?.pubkey ?? null;
        } catch { /* keep programdata only */ }
        programs.push({ program, programdata: pd.pubkey, authority: k, single });
      }
    }
  } catch (e) { upgErr = e.message; }
  coverage.push(upgErr ? ["업그레이드 권한", "failed", upgErr] : ["업그레이드 권한", "checked", `관련 프로그램 ${programs.length}개`]);

  // SPL token accounts of each vault: delegate COption @72, close authority COption @129
  progress("토큰 위임 확인 중");
  let tokDelegated = 0, tokCloseOther = 0, tokTotal = 0, tokErr = null;
  try {
    for (const v of vaultRows) {
      for (const prog of [TOKEN, TOKEN_2022]) {
        for (const t of await rpc.programAccounts(prog, [memcmp(32, key32(v.key))], [72, 93])) {
          const d = t.data;
          if (d.length < 93) continue;
          tokTotal++;
          if (d[0] === 1 && d[1] === 0 && d[2] === 0 && d[3] === 0) tokDelegated++;
          const vk = key32(v.key);
          if (d[57] === 1 && d[58] === 0 && d[59] === 0 && d[60] === 0 && !d.slice(61, 93).every((b, i) => b === vk[i])) tokCloseOther++;
        }
      }
    }
  } catch (e) { tokErr = e.message; }
  coverage.push(tokErr ? ["토큰 위임", "failed", tokErr] : ["토큰 위임", "checked", `vault 토큰 계정 ${tokTotal}개 중 위임 ${tokDelegated}개, 다른 close 권한 ${tokCloseOther}개`]);

  coverage.push(["durable nonce", "unchecked", "System 프로그램 전체 조회가 필요해 공개 RPC로는 못 찾음"]);
  coverage.push(["프로토콜 admin", "unchecked", "프로토콜마다 admin 위치가 달라 규칙만으로는 못 찾음 (AI 코드 추적 대상)"]);
  coverage.push(["핫월렛 출금 증명", "na", "멀티시그 입력에는 해당 없음"]);

  signal?.throwIfAborted();
  progress("판정 중");
  const result = kova.score(scoreInput({
    msData: a.data, guard: guardStatus === "installed" ? guardSigner : null, spendingLimits,
    install: { guardSeen: guardStatus, spendingLimitLookup, guardSigner },
    stakeSingleKey: stakeSingle, upgradeSingleKey: programs.some((p) => p.single),
    tokenDelegated: tokDelegated, tokenCloseOther: tokCloseOther,
    masks: ruleMasks(kova.rules(), coverage),
    guardConfig,
  }));
  if (!result.ok) throw new Error(result.error);
  return { address: msAddr, guardProgram, guardAuto, guardFound, guardSigner, layout, delays, result, coverage, vaults: vaultRows, vaultsChecked: [...vaults], guardStatus,
    guardInstalled: guardStatus === "installed", guardKeys, stake: { single: stakeSingle, vault: stakeVault }, programs };
}

// ---------- offline sample (fictional setup, built byte-for-byte as Squads stores it) ----------
export function sampleMultisigData(kova) {
  const disc = Uint8Array.of(0xe0, 0x74, 0x79, 0xba, 0x44, 0xa1, 0x4f, 0xec);
  // deterministic fake keys; members are nudged onto the curve so they read as ordinary single keys
  const fake = (seed, single = false) => {
    const k = key32(kova.pda(SYSTEM, [enc.encode("kova-sample-" + seed)]));
    if (single) while (!kova.onCurve(b58encode(k))) k[31] = (k[31] + 1) & 255;
    return k;
  };
  const u16 = (n) => Uint8Array.of(n & 255, n >> 8);
  const u64 = (n) => { const b = new Uint8Array(8); new DataView(b.buffer).setBigUint64(0, BigInt(n), true); return b; };
  // members must be sorted (Squads binary_search)
  const members = [1, 2, 3, 4, 5].map((i) => fake("m" + i, true)).sort((x, y) => { for (let i = 0; i < 32; i++) if (x[i] !== y[i]) return x[i] - y[i]; return 0; });
  return cat(
    // 2-of-5, time_lock 0, autonomous (no config authority)
    disc, fake("create"), new Uint8Array(32),
    u16(2), u32(0), u64(41), u64(0),
    Uint8Array.of(0), Uint8Array.of(255),
    u32(members.length), ...members.flatMap((m) => [m, Uint8Array.of(7)]),
  );
}
