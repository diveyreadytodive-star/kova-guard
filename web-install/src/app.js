// KOVA Guard 설치 화면 (devnet): 준비 → 모듈 고르기 → 확인 → 서명 → 완료.
// 12-13 Codex 시안(디자인/Codex-설치-시작경로와-구조-2026-12-13)을 따른다. 체인 작업은 flow.js, 바이트는 kova.js 에 있고
// 여기서는 화면, 지갑, 단계만 다룬다. 지갑 서명은 꼭 필요한 거래에만 받는다(로그인 메시지 서명 없음).
import { Connection, Keypair, PublicKey } from "@solana/web3.js";
import {
  DEVNET_GENESIS,
  GUARD_PROGRAM_ID,
  MAINNET_GENESIS,
  MODE_TEXT,
  MODULES,
  PERM,
  addressBookOn,
  guardPdas,
  policyProblems,
  sol,
  solToLamports,
} from "./kova.js";
import * as flow from "./flow.js";

const DEFAULT_RPC = "https://api.devnet.solana.com";
const PUBLIC_DIAG = "https://kova-guard.vercel.app/";
const STORE = "kova-web-install-v2";
const STEPS = ["prepare", "modules", "confirm", "sign", "done"];
const PATH_NAME = { existing: "기존 Squads", new: "승인용 Squads", single: "고객 지갑" };
const $ = (id) => document.getElementById(id);
const short = (k) => { const s = String(k); return s.length > 12 ? `${s.slice(0, 4)}…${s.slice(-4)}` : s; };
const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
const addrLink = (a, label) => `<a href="https://explorer.solana.com/address/${a}?cluster=devnet" target="_blank" rel="noopener" title="${a}">${esc(label || a)}</a>`;
const txLink = (s, label) => `<a href="https://explorer.solana.com/tx/${s}?cluster=devnet" target="_blank" rel="noopener" title="${s}">${esc(label || short(s))}</a>`;
const isKey = (v) => { try { return new PublicKey(v).toBase58() === v; } catch { return false; } };

// ---------------------------------------------------------------- 상태 (브라우저 저장)

const fresh = () => ({
  rpc: DEFAULT_RPC, path: "existing", step: "prepare",
  A: null, B: null, council: null, councilVault: null, outer: null, index: null,
  installed: false, sigs: { approve: [] }, mods: MODULES.map(() => 2), pol: null, expect: null, attesterDemo: null,
});
let S = fresh();
try {
  const saved = JSON.parse(localStorage.getItem(STORE) || "null");
  if (saved && typeof saved === "object") S = Object.assign(fresh(), saved, { sigs: Object.assign({ approve: [] }, saved.sigs || {}) });
} catch { /* 저장값이 깨졌으면 처음부터 */ }
const save = () => localStorage.setItem(STORE, JSON.stringify(S, (k, v) => (typeof v === "bigint" ? v.toString() : v)));
const signedAny = () => !!(S.outer || (S.path === "new" && S.council));

let conn = null;
let netOk = false;
let provider = null;
let current = null; // 지금 지갑 계정 (base58)
let councilInfo = null; // 승인용 Squads (안쪽 멀티시그)
let proposal = null; // 설치 안건 상태
let busy = false;
let demoAttester = null; // 시연용 증명자 키 (이 페이지 메모리에만)

// ---------------------------------------------------------------- 기록과 메시지

function log(text, sig) {
  const li = document.createElement("li");
  const t = new Date().toLocaleTimeString("ko-KR", { hour12: false });
  li.innerHTML = `<time>${t}</time>${esc(text)}${sig ? ` ${txLink(sig)}` : ""}`;
  $("log").prepend(li);
}

function msg(id, text, kind = "", details = []) {
  const el = $(id);
  el.className = `msg ${kind}`;
  el.innerHTML = text ? esc(text) + (details.length ? `<ul>${details.map((d) => `<li>${esc(d)}</li>`).join("")}</ul>` : "") : "";
}

// ---------------------------------------------------------------- 진단으로 가는 주소

function diagBase() {
  // 같은 사이트의 /install/ 에서 열리면 사이트 첫 화면이 진단이다. 설치 웹만 따로 띄웠으면(localhost:5174) 공개 진단으로 간다.
  return /\/install\/?/.test(location.pathname) ? new URL("../", location.href).href : PUBLIC_DIAG;
}
function diagUrl(outer) {
  return `${diagBase()}#diag=${outer}&net=devnet&guard=${GUARD_PROGRAM_ID.toBase58()}`;
}

// ---------------------------------------------------------------- 네트워크

async function setRpc(url) {
  netOk = false;
  $("net").textContent = "연결 확인 중";
  $("net").className = "status";
  try {
    const c = new Connection(url, "confirmed");
    const g = await c.getGenesisHash();
    if (g === MAINNET_GENESIS) throw new Error("메인넷 RPC는 받지 않습니다.");
    if (g !== DEVNET_GENESIS) throw new Error("지원하지 않는 네트워크입니다.");
    const gp = await c.getAccountInfo(GUARD_PROGRAM_ID);
    if (!gp || !gp.executable) throw new Error("이 네트워크에 KOVA 가드 프로그램이 없습니다.");
    conn = c;
    netOk = true;
    S.rpc = url;
    save();
    $("net").textContent = "테스트 전용";
    log(`RPC ${new URL(url).host} / 가드 ${short(GUARD_PROGRAM_ID.toBase58())} 확인`);
  } catch (e) {
    conn = null;
    $("net").textContent = "연결 안 됨";
    $("net").className = "status bad";
    log(`RPC 거부: ${e.message}`);
  }
  render();
}

// ---------------------------------------------------------------- 지갑

function findProvider() {
  if (window.phantom?.solana?.isPhantom) return window.phantom.solana;
  if (window.solflare?.isSolflare) return window.solflare;
  if (window.backpack?.isBackpack) return window.backpack;
  return window.solana || null;
}

function setCurrent(pk) {
  const before = current;
  current = pk ? new PublicKey(pk).toBase58() : null;
  if (current && before && current !== before) log(`지갑 계정 바뀜: ${short(current)} (${roleText(current)})`);
  render();
  if (S.index && !S.installed) refreshProposal();
}

async function connect({ quiet = false } = {}) {
  provider = findProvider();
  if (!provider) throw new flow.FlowError("브라우저 지갑을 찾지 못했습니다. Phantom 등 지갑 확장을 켜고 이 페이지를 http(s)로 여세요.");
  const r = quiet ? await provider.connect({ onlyIfTrusted: true }) : await provider.connect();
  if (!provider._kovaHooked) {
    provider._kovaHooked = true;
    provider.on?.("accountChanged", async (pk) => {
      if (pk) setCurrent(pk);
      else { try { const r2 = await provider.connect(); setCurrent(r2?.publicKey || provider.publicKey); } catch { setCurrent(null); } }
    });
    provider.on?.("disconnect", () => setCurrent(null));
  }
  setCurrent(r?.publicKey || provider.publicKey);
  if (!quiet) log(`지갑 연결: ${short(current)}`);
}

function walletForFlow() {
  return {
    publicKey: new PublicKey(current),
    signTransaction: async (tx) => {
      const live = provider.publicKey?.toBase58?.();
      if (live && live !== current) throw new flow.FlowError("지갑 계정이 화면과 다릅니다. 잠시 뒤 다시 누르세요.");
      return provider.signTransaction(tx);
    },
  };
}

function roleText(k) {
  if (!k) return "연결 안 됨";
  if (S.path === "single" && k === S.A) return "고객 지갑";
  if (k === S.A) return "첫 멤버";
  if (k === S.B) return "두 번째 멤버";
  if (councilInfo?.members.some((m) => m.key.toBase58() === k)) return "Squads 멤버";
  return "멤버 아닌 계정";
}

// ---------------------------------------------------------------- 정책 (모듈 고르기)

function renderModules() {
  $("modRows").innerHTML = MODULES.map(([key, name], i) => `<div class="line"><strong>${esc(name)}</strong><div class="modes" role="group" aria-label="${esc(name)}">${MODE_TEXT.map((t, v) => `<button type="button" data-m="${i}" data-v="${v}" aria-pressed="${S.mods[i] === v}">${t}</button>`).join("")}</div></div>`).join("");
  syncPolicyInputs();
}

function syncPolicyInputs() {
  const mi = (k) => S.mods[MODULES.findIndex(([x]) => x === k)];
  const book = $("pBook").checked;
  $("pProof").disabled = mi("m_proof") === 0 || signedAny();
  $("pCap").disabled = mi("m_cap") === 0 || signedAny();
  if (book && !$("pNew").disabled) { $("pNew").dataset.prev = $("pNew").value; $("pNew").value = "0"; }
  if (!book && $("pNew").value === "0" && $("pNew").dataset.prev) $("pNew").value = $("pNew").dataset.prev;
  $("pNew").disabled = book || mi("m_cap") === 0 || signedAny();
  const win = Number($("pWin").value) || 3600;
  $("capLabel").textContent = win === 3600 ? "시간당 상한" : `${win}초당 상한`;
  const notes = [];
  if (book) notes.push("출금 주소록: 등록하지 않은 새 주소로는 SOL이 나가지 않습니다. 주소 등록은 설치 뒤 하고 정책 완화와 같은 대기(최소 24시간)를 거칩니다. 토큰 출금은 상한으로만 묶입니다.");
  if (Number($("pAuth").value) === 2 && mi("m_auth") !== 2) notes.push("등록한 권한 교체만 허용하려면 권한 변경 모듈이 차단이어야 합니다.");
  $("policyNote").textContent = notes.join(" ");
}

function polInputs() {
  return {
    proof: $("pProof").value.trim(), cap: $("pCap").value.trim(), new: $("pNew").value.trim(), book: $("pBook").checked,
    auth: $("pAuth").value, delay: $("pDelay").value.trim(), exit: $("pExit").value.trim(), win: $("pWin").value.trim(),
    authority: $("pAuthority").value.trim(), attester: $("pAttester").value.trim(),
  };
}
function restorePolInputs() {
  const p = S.pol;
  if (!p) return;
  $("pProof").value = p.proof; $("pCap").value = p.cap; $("pNew").value = p.new; $("pBook").checked = !!p.book;
  $("pAuth").value = p.auth; $("pDelay").value = p.delay; $("pExit").value = p.exit; $("pWin").value = p.win;
  $("pAuthority").value = p.authority; $("pAttester").value = p.attester;
}

function readPolicy() {
  const int = (id, name) => { const v = $(id).value.trim(); if (!/^\d+$/.test(v)) throw new flow.FlowError(`${name}은 초 단위 정수로 넣으세요.`); return Number(v); };
  const lam = (id, name) => { try { return solToLamports($(id).value.trim() || "0"); } catch { throw new flow.FlowError(`${name}은 SOL 숫자로 넣으세요.`); } };
  const p = {
    auth_response: Number($("pAuth").value),
    delay_secs: int("pDelay", "정책 지연"),
    exit_delay_secs: int("pExit", "탈출 대기"),
    proof_threshold: lam("pProof", "증명 기준"),
    cap_window_secs: int("pWin", "상한 시간창"),
    cap_lamports: lam("pCap", "상한"),
    new_dest_cap_lamports: $("pBook").checked ? 0n : lam("pNew", "새 주소 상한"),
  };
  MODULES.forEach(([k], i) => (p[k] = S.mods[i]));
  const bad = policyProblems(p);
  if (bad.length) throw new flow.FlowError("정책 값을 고쳐 주세요.", bad);
  return p;
}

// 승인하는 쪽 주소. 증명자는 이 안에 있으면 안 된다 (독립 증명).
function approverKeys() {
  const s = new Set([S.A, S.B, S.councilVault, current].filter(Boolean));
  councilInfo?.members.forEach((m) => s.add(m.key.toBase58()));
  return s;
}

function attesterKey() {
  let v = $("pAttester").value.trim();
  if (!v) {
    // 시연용 키는 메모리에만 있다. 체인에 올리기 전(설치 안건 제출 전)에 키를 잃었으면 새로 만든다.
    if (!S.attesterDemo || (!demoAttester && !S.index && !S.installed)) {
      demoAttester = Keypair.generate();
      S.attesterDemo = demoAttester.publicKey.toBase58();
      save();
      log(`시연용 증명자 키를 만들었습니다: ${short(S.attesterDemo)} (승인자와 다른 키)`);
    }
    v = S.attesterDemo;
  }
  if (!isKey(v)) throw new flow.FlowError("증명자 주소 형식이 아닙니다.");
  if (approverKeys().has(v)) throw new flow.FlowError(`증명자 ${short(v)}는 승인하는 쪽 계정입니다. 승인자와 다른 키를 넣으세요.`);
  return new PublicKey(v);
}

function customerKey() {
  return S.path === "single" ? S.A : S.councilVault;
}
function authorityKey() {
  const v = $("pAuthority").value.trim();
  if (v && !isKey(v)) throw new flow.FlowError("정책 권한자 주소 형식이 아닙니다.");
  const c = customerKey();
  return v ? new PublicKey(v) : c ? new PublicKey(c) : null;
}

function modSummary(mods = S.mods) {
  if (mods.every((m) => m === 2)) return "7개 모두 차단";
  const ch = MODULES.map(([, n], i) => (mods[i] !== 2 ? `${n} ${MODE_TEXT[mods[i]]}` : "")).filter(Boolean);
  return ch.join(", ");
}

// ---------------------------------------------------------------- 단계 이동

function go(step) {
  if (!STEPS.includes(step)) return;
  // 첫 서명 뒤에는 준비, 모듈, 확인으로 돌아가지 않는다 (안건에 담을 값이 정해졌기 때문)
  if (signedAny() && STEPS.indexOf(step) < 3) step = S.installed ? "done" : "sign";
  S.step = step;
  save();
  render();
  window.scrollTo({ top: 0 });
  const h = document.querySelector(`[data-pane="${step}"] h1`);
  if (h) { h.tabIndex = -1; h.focus({ preventScroll: true }); }
  if (step === "confirm") renderConfirm();
  if (step === "sign") { refreshProposal(); }
  if (step === "done") showResult();
}

async function run(msgId, fn) {
  if (busy) return;
  busy = true;
  render();
  msg(msgId, "진행 중", "busy");
  try {
    await fn((stage) => msg(msgId, stage, "busy"));
  } catch (e) {
    const rejected = e?.code === 4001 || /reject|declin|cancel|denied/i.test(e?.message || "");
    if (rejected) msg(msgId, "지갑에서 서명을 거절했습니다. 아무것도 보내지 않았습니다.", "err");
    else msg(msgId, e.message || String(e), "err", e?.details || []);
    log(`실패: ${e.message || e}`);
  } finally {
    busy = false;
    save();
    render();
  }
}

// ---------------------------------------------------------------- 1 준비

async function prepareNext() {
  await run("prepMsg", async (stage) => {
    const v = $("inCouncil").value.trim();
    const b = $("inB").value.trim();
    if (S.path === "existing" && !isKey(v)) {
      $("inCouncil").focus();
      throw new flow.FlowError("Squads 설정에서 Multisig Account 주소를 복사해 붙여넣으세요.");
    }
    if (S.path === "new" && !isKey(b)) {
      $("inB").focus();
      throw new flow.FlowError("함께 승인할 두 번째 멤버의 지갑 주소를 입력하세요.");
    }
    if (!netOk) { stage("연결 확인 중"); await setRpc(S.rpc || DEFAULT_RPC); }
    if (!netOk) throw new flow.FlowError("아래 연결 설정에서 RPC 주소를 확인하세요.");
    if (!current) { stage("지갑 팝업에서 연결을 승인하세요"); await connect(); }
    if (!current) throw new flow.FlowError("지갑이 연결되지 않았습니다.");
    stage("멤버와 잔액 확인 중");
    const notes = [];
    if (S.path === "existing") {
      if (await conn.getAccountInfo(guardPdas(v).config, "confirmed")) {
        throw new flow.FlowError(`이 주소는 이미 KOVA 가드가 설치된 금고입니다. 진단에서 먼저 확인하세요: ${diagUrl(v)}`);
      }
      const ms = await flow.readMultisig(conn, v);
      const me = ms.members.find((m) => m.key.toBase58() === current);
      if (!me) throw new flow.FlowError(`연결한 계정 ${short(current)}은 이 Squads 멀티시그의 멤버가 아닙니다. 멤버 계정으로 지갑을 바꾸세요.`);
      if (!(me.mask & PERM.INITIATE) || !(me.mask & PERM.VOTE)) throw new flow.FlowError("연결한 계정에 안건 제출(Initiate)과 투표(Vote) 권한이 없습니다. 두 권한이 있는 멤버로 시작하세요.");
      S.council = ms.address.toBase58();
      S.councilVault = ms.vault.toBase58();
      S.A = current;
      S.B = null;
      councilInfo = ms;
      if (ms.timeLock > 0) notes.push(`이 Squads는 승인 뒤 ${ms.timeLock}초를 기다려야 실행됩니다.`);
    } else if (S.path === "new") {
      if (b === current) throw new flow.FlowError("두 번째 멤버는 연결한 지갑과 다른 계정이어야 합니다.");
      S.A = current; S.B = b; S.council = null; S.councilVault = null; councilInfo = null;
    } else {
      S.A = current; S.B = null; S.council = null; S.councilVault = null; councilInfo = null;
    }
    const bal = await conn.getBalance(new PublicKey(current), "confirmed");
    const want = S.path === "new" ? 0.1 : 0.05;
    if (bal < want * 1e9) notes.push(`연결한 계정 잔액 ${sol(bal)}. 권장 ${want} SOL 이상입니다. 모자라면 서명 전 시뮬레이션에서 멈춥니다.`);
    save();
    msg("prepMsg", "");
    log(`준비 완료: ${PATH_NAME[S.path]}, ${roleText(current)} ${short(current)}`);
    go("modules");
    msg("modMsg", notes.join("\n"));
  });
}

// ---------------------------------------------------------------- 2 모듈 → 3 확인

function modulesNext() {
  try {
    readPolicy();
    attesterKey();
    authorityKey();
    S.pol = polInputs();
    save();
    msg("modMsg", "");
    go("confirm");
  } catch (e) {
    msg("modMsg", e.message, "err", e.details || []);
  }
}

function jobsPlan() {
  // 성공 경로에서 지갑이 승인하는 거래 목록. 지갑 연결 팝업, 프로그램 서명, 생성용 임시 키는 세지 않는다.
  const jobs = [];
  if (S.path === "new") jobs.push({ id: "council", title: "승인용 Squads 만들기", who: "첫 멤버", desc: "두 멤버를 등록한 2-of-2 Squads를 만듭니다. 설치 안건은 두 멤버가 모두 승인해야 합니다." });
  jobs.push({ id: "outer", title: "새 금고 만들기", who: S.path === "single" ? "고객 지갑" : "첫 멤버",
    desc: S.path === "single" ? "고객 지갑과 가드를 멤버로 등록한 2-of-2 금고를 만듭니다. 실행 권한은 가드만 갖습니다." : "Squads vault와 가드를 멤버로 등록한 2-of-2 금고를 만듭니다. 실행 권한은 가드만 갖습니다." });
  if (S.path === "single") {
    jobs.push({ id: "init", title: "가드 설치에 동의", who: "고객 지갑", desc: "고객 지갑이 고른 정책으로 가드 설정과 지급 기록 장부를 만드는 데 동의합니다." });
    return jobs;
  }
  jobs.push({ id: "propose", title: "설치 안건 제출과 첫 승인", who: "첫 멤버", desc: "고른 정책과 증명자를 담은 설치 안건을 올리고 첫 표를 냅니다." });
  const q = S.path === "new" ? 2 : councilInfo?.threshold ?? 2;
  for (let i = 1; i < q; i++) jobs.push({ id: `approve${i}`, k: i, title: q > 2 ? `추가 승인 ${i}/${q - 1}` : "두 번째 승인", who: "다른 멤버", desc: "다른 멤버가 같은 안건을 확인하고 승인합니다. 첫 멤버의 표로 대신할 수 없습니다." });
  jobs.push({ id: "execute", title: "설치 안건 실행", who: "실행 멤버", desc: "승인된 안건을 실행합니다. Squads vault가 가드 설치에 서명해 가드 설정과 지급 기록 장부가 생깁니다." });
  return jobs;
}

function renderRoutes() {
  const tpl = $("routeTpl").innerHTML;
  document.querySelectorAll(".route-slot").forEach((el) => {
    el.innerHTML = tpl;
    el.querySelector(".who-name").textContent = PATH_NAME[S.path];
  });
}

async function renderConfirm() {
  renderRoutes();
  let p;
  try { p = readPolicy(); } catch (e) { msg("confirmMsg", e.message, "err", e.details || []); return; }
  const att = attesterKey().toBase58();
  const auth = authorityKey();
  const authText = !$("pAuthority").value.trim() ? (S.path === "single" ? "고객 지갑" : "Squads vault") : `직접 지정 ${short(auth.toBase58())}`;
  const attText = $("pAttester").value.trim() ? `직접 지정 ${short(att)}` : `승인자와 분리된 시연용 계정 ${short(att)}`;
  const mi = (k) => S.mods[MODULES.findIndex(([x]) => x === k)];
  const row = (a, b) => `<div class="line"><span>${esc(a)}</span><b>${esc(b)}</b></div>`;
  const capText = mi("m_cap") === 0 ? "끔" : addressBookOn(p) ? `${sol(p.cap_lamports)} / 주소록 켜짐` : `${sol(p.cap_lamports)} / ${sol(p.new_dest_cap_lamports)}`;
  $("confirmLines").innerHTML =
    row("정책 권한자", authText) +
    row("증명자", attText) +
    row("모듈", modSummary()) +
    row("증명 기준", mi("m_proof") === 0 ? "끔" : `${sol(p.proof_threshold)} 초과`) +
    row(p.cap_window_secs === 3600 ? "시간당 상한 / 새 주소" : `${p.cap_window_secs}초당 상한 / 새 주소`, capText) +
    (p.auth_response !== 0 ? row("권한 변경 처리", ["거부", "지연 후 실행", "등록한 권한 교체만"][p.auth_response]) : "") +
    row("탈출 대기", p.exit_delay_secs % 86400 === 0 ? `${p.exit_delay_secs / 86400}일` : `${(p.exit_delay_secs / 3600).toFixed(1)}시간`);
  const jobs = jobsPlan();
  const who = S.path === "new" ? "두 멤버가 나눠 서명합니다." : S.path === "single" ? "모두 고객 지갑이 서명합니다." : `이 Squads의 정족수는 ${councilInfo?.threshold ?? "?"}명입니다.`;
  $("signCount").innerHTML = `예상 지갑 서명 <b>${jobs.length}회</b>가 필요합니다. ${esc(who)}`;
  // 펼침: 주소, 정책, 비용
  const rows = [];
  const kv = (a, b) => rows.push(`<dt>${esc(a)}</dt><dd>${b}</dd>`);
  kv("시작 방법", esc(PATH_NAME[S.path]));
  if (S.council) kv("승인용 Squads", addrLink(S.council));
  if (S.councilVault) kv("Squads vault", addrLink(S.councilVault));
  kv("서명할 첫 계정", `${esc(short(S.A))} (${esc(roleText(S.A))})`);
  if (S.B) kv("두 번째 멤버", esc(S.B));
  if (customerKey()) {
    kv("새 금고", "첫 서명 때 주소가 정해집니다 (생성용 1회 키)");
  } else kv("새 금고", "승인용 Squads를 만든 뒤 주소가 정해집니다");
  kv("가드 프로그램", addrLink(GUARD_PROGRAM_ID.toBase58()));
  kv("정책 권한자", auth ? esc(auth.toBase58()) : "승인용 Squads vault");
  kv("증명자", esc(att));
  kv("정책 지연", `${p.delay_secs}초`);
  kv("상한 시간창", `${p.cap_window_secs}초`);
  // 서명 전에 수수료 외 비용(계정 생성비와 보충액)을 숨기지 않는다 (12-13 사용자 결정). 첫 멤버 지갑에서 나간다.
  try {
    const c = await setupCosts();
    for (const [name, lam, note] of c.items) kv(name, `${sol(lam)}${note ? ` (${note})` : ""}`);
    $("signCount").innerHTML += ` 수수료 외에 계정 생성비와 보충액 <b>약 ${esc(sol(c.total))}</b>이 ${esc(S.path === "single" ? "고객 지갑" : "첫 멤버 지갑")}에서 나갑니다.`;
  } catch {
    $("signCount").innerHTML += " 계정 생성비를 조회하지 못했습니다. 각 거래의 지갑 승인 화면에서 금액을 확인하세요.";
  }
  const demo = demoAttester && S.attesterDemo === demoAttester.publicKey.toBase58() && !$("pAttester").value.trim();
  $("confirmMore").innerHTML = `<dl class="kv">${rows.join("")}</dl>${demo ? `<p>시연용 증명자 키는 이 페이지 메모리에만 있습니다. 페이지를 떠나면 사라집니다. <button type="button" class="secondary" id="btnAttKey">시연용 증명자 키 파일 받기</button></p>` : ""}`;
  msg("confirmMsg", "");
}

// 수수료 외에 서명하는 지갑이 내는 금액. 계정 크기는 Squads v4 기준이고 devnet 실거래(12-13 22:03)에서 잰 값과 같다.
// 멀티시그 132+33×멤버 바이트, 안건 70+96×멤버 바이트, 설치 안건 거래 672바이트. Squads 생성 수수료는 지금 0이라 넣지 않는다.
async function setupCosts() {
  const rent = (n) => conn.getMinimumBalanceForRentExemption(n).then(BigInt);
  const need = await flow.installNeed(conn);
  const items = [];
  if (S.path === "new") items.push(["승인용 Squads 계정", await rent(132 + 33 * 2), ""]);
  items.push(["새 금고 계정", await rent(132 + 33 * 2), ""]);
  if (S.path === "single") {
    items.push(["가드 설정과 장부 계정", need, "고객 지갑이 설치 동의 거래에서 냄"]);
  } else {
    const n = S.path === "new" ? 2 : councilInfo?.members.length ?? 2;
    items.push(["설치 안건 계정", (await rent(70 + 96 * n)) + (await rent(672)), "안건과 안건 거래"]);
    const vault = S.path === "new" ? 0n : BigInt(councilInfo?.vaultLamports ?? 0);
    const lack = need > vault ? need - vault : 0n;
    items.push(["Squads vault 보충", lack, lack > 0n ? "가드 설정과 장부 계정 생성비, 안건 제출 거래에서 채움" : "필요 없음"]);
  }
  return { items, total: items.reduce((a, [, v]) => a + v, 0n) };
}

// ---------------------------------------------------------------- 4 서명

function jobDone(job) {
  const approvedN = proposal ? proposal.approved.length : 0;
  const ap = proposal && ["Approved", "Executing", "Executed"].includes(proposal.status);
  switch (job.id) {
    case "council": return !!S.council;
    case "outer": return !!S.outer;
    case "init": return S.installed;
    case "propose": return !!S.index;
    case "execute": return S.installed || proposal?.status === "Executed";
    default: return S.installed || ap || approvedN >= job.k + 1;
  }
}

function jobSig(job) {
  const s = S.sigs;
  if (job.id.startsWith("approve")) return s.approve[job.k - 1];
  return s[job.id];
}

// 이 거래에 서명할 수 있는 계정인지. { ok, need } need 는 안내 문장.
function signerCheck(job) {
  if (!current) return { ok: false, need: "지갑을 연결하세요." };
  if (["council", "outer", "propose", "init"].includes(job.id)) {
    return current === S.A ? { ok: true } : { ok: false, need: `지갑에서 ${roleText(S.A)} 계정 ${short(S.A)}로 바꾸세요.` };
  }
  const members = councilInfo?.members || [];
  if (job.id === "execute") {
    const ex = members.filter((m) => m.mask & PERM.EXECUTE).map((m) => m.key.toBase58());
    return ex.includes(current) ? { ok: true } : { ok: false, need: `실행(Execute) 권한이 있는 멤버로 지갑을 바꾸세요: ${ex.map(short).join(", ")}` };
  }
  const yes = new Set((proposal?.approved || []).map((k) => k.toBase58()));
  const can = members.filter((m) => m.mask & PERM.VOTE && !yes.has(m.key.toBase58())).map((m) => m.key.toBase58());
  if (yes.has(current)) return { ok: false, need: `이 계정은 이미 승인했습니다. 아직 승인하지 않은 멤버로 지갑을 바꾸세요: ${can.map(short).join(", ")}` };
  return can.includes(current) ? { ok: true } : { ok: false, need: `아직 승인하지 않은 멤버로 지갑을 바꾸세요: ${can.map(short).join(", ")}` };
}

function renderSign() {
  const jobs = jobsPlan();
  const i = jobs.findIndex((j) => !jobDone(j));
  const cur = jobs[i];
  $("h-sign").textContent = cur ? `서명 ${i + 1} / ${jobs.length}　${cur.title}` : "서명 완료";
  $("signLead").textContent = cur ? cur.desc : "체인에서 설치 결과를 확인합니다.";
  $("jobs").innerHTML = jobs.map((j, n) => {
    const done = jobDone(j);
    const sig = jobSig(j);
    const cls = done ? "job fin" : n === i ? "job cur" : "job";
    return `<li class="${cls}"${n === i ? ' aria-current="step"' : ""}><span class="n">${String(n + 1).padStart(2, "0")}</span><div><b>${esc(j.title)}</b></div><span class="who-tag">${done ? (sig ? `완료 ${txLink(sig)}` : "완료") : esc(j.who)}</span></li>`;
  }).join("");
  let check = "";
  if (cur) {
    const sc = signerCheck(cur);
    const lines = [`<b>서명 전 확인</b>`, `<p>이 거래에서 보호할 자산과 권한은 옮기지 않습니다.</p>`];
    lines.push(`<p>지금 연결: ${current ? `${esc(short(current))} (${esc(roleText(current))})` : "없음"}</p>`);
    if (!sc.ok) lines.push(`<p style="color:#ff9069">${esc(sc.need)}</p>`);
    if (cur.id.startsWith("approve") || cur.id === "execute") {
      const yes = proposal ? proposal.approved.length : 0;
      lines.push(`<p>Squads 안건 #${esc(S.index)} 상태 ${esc(proposal?.status || "확인 중")}, 승인 ${yes}/${councilInfo?.threshold ?? "?"}</p>`);
    }
    check = lines.join("");
    $("btnSign").disabled = busy || !netOk || !sc.ok;
    $("btnSign").hidden = false;
  } else {
    $("btnSign").hidden = true;
  }
  $("signCheck").innerHTML = check;
  $("signCheck").hidden = !check;
  $("btnSignBack").hidden = signedAny();
}

async function signNext() {
  const jobs = jobsPlan();
  const job = jobs.find((j) => !jobDone(j));
  if (!job) return go("done");
  await run("signMsg", async (onStage) => {
    if (!signerCheck(job).ok) throw new flow.FlowError(signerCheck(job).need);
    const ctx = { conn, wallet: walletForFlow(), preflight: true };
    if (job.id === "council") {
      const r = await flow.createCouncil(ctx, { members: [S.A, S.B], threshold: 2, onStage });
      S.council = r.multisig.toBase58();
      S.councilVault = r.vault.toBase58();
      S.sigs.council = r.sig;
      councilInfo = await flow.readMultisig(conn, S.council);
      log("승인용 Squads 생성", r.sig);
    } else if (job.id === "outer") {
      readPolicy(); attesterKey(); // 서명 전에 값이 아직 맞는지
      const plan = flow.planOuter(customerKey());
      const { sig } = await flow.createOuter(ctx, { plan, onStage });
      S.outer = plan.multisig.toBase58();
      S.sigs.outer = sig;
      log(`새 금고 생성 ${short(S.outer)}`, sig);
      save();
      onStage("새 금고 설치 조건 확인 중 (구조, 안건 번호, spending limit)");
      const ready = await flow.checkOuterReady(conn, S.outer, customerKey());
      if (ready.problems.length) throw new flow.FlowError("새 금고가 설치 조건을 만족하지 않아 멈췄습니다.", ready.problems);
    } else if (job.id === "propose" || job.id === "init") {
      const policy = readPolicy();
      const attester = attesterKey();
      const policyAuthority = authorityKey();
      S.expect = { customer: customerKey(), policyAuthority: policyAuthority.toBase58(), attester: attester.toBase58(), policy };
      if (job.id === "propose") {
        const r = await flow.proposeInstall(ctx, { council: S.council, outer: S.outer, policy, policyAuthority, attester, onStage });
        S.index = r.index.toString();
        S.sigs.propose = r.sig;
        log(`설치 안건 #${S.index} 제출과 첫 승인${r.topUp > 0n ? `, vault ${sol(r.topUp)} 보충` : ""}`, r.sig);
        await refreshProposal();
      } else {
        const r = await flow.directInstall(ctx, { outer: S.outer, policy, policyAuthority, attester, onStage });
        S.sigs.init = r.sig;
        S.installed = true;
        log("가드 설치 (고객 지갑 서명)", r.sig);
      }
    } else if (job.id.startsWith("approve")) {
      const r = await flow.approveInstall(ctx, { council: S.council, index: S.index, onStage });
      S.sigs.approve[job.k - 1] = r.sig;
      log(`설치 안건 #${S.index} 승인 (${roleText(current)})`, r.sig);
      await refreshProposal();
    } else if (job.id === "execute") {
      const r = await flow.executeInstall(ctx, { council: S.council, index: S.index, onStage });
      S.sigs.execute = r.sig;
      S.installed = true;
      log(`설치 안건 #${S.index} 실행`, r.sig);
    }
    msg("signMsg", "");
    save();
    if (S.installed) go("done");
  });
}

async function refreshProposal() {
  if (!conn || !S.council) return;
  try {
    councilInfo = await flow.readMultisig(conn, S.council);
    if (S.index) {
      proposal = await flow.readProposal(conn, S.council, S.index);
      if (proposal?.status === "Executed" && !S.installed) { S.installed = true; save(); }
    }
  } catch (e) {
    log(`안건 상태 조회 실패: ${e.message}`);
  }
  render();
}

// ---------------------------------------------------------------- 5 완료

async function showResult() {
  renderRoutes();
  const pane = document.querySelector('[data-pane="done"]');
  $("btnDiag").href = S.outer ? diagUrl(S.outer) : diagBase();
  if (!conn || !S.outer) return;
  msg("doneMsg", "체인에서 설치 결과를 읽는 중", "busy");
  let r;
  try {
    r = await flow.readInstalled(conn, S.outer);
  } catch (e) {
    msg("doneMsg", `설치 결과를 읽지 못했습니다: ${e.message}`, "err");
    return;
  }
  const diffs = S.expect ? flow.compareInstalled(r, S.expect) : r.installed ? [] : ["가드 설정을 확인하지 못했습니다"];
  const row = (a, b) => `<div class="line"><span>${esc(a)}</span><b>${esc(b)}</b></div>`;
  pane.classList.toggle("bad", diffs.length > 0);
  if (!r.installed) {
    $("h-done").innerHTML = `<em aria-hidden="true">…</em>설치 확인 대기`;
    $("doneLead").textContent = "거래는 보냈지만 체인에서 가드 설정을 아직 읽지 못했습니다. 잠시 뒤 다시 조회하세요.";
  } else if (diffs.length) {
    $("h-done").innerHTML = `<em aria-hidden="true">!</em>설정이 다릅니다`;
    $("doneLead").textContent = "자산을 옮기지 마세요. 아래 항목이 고른 값과 다릅니다.";
  } else {
    $("h-done").innerHTML = `<em aria-hidden="true">✓</em>가드 설치 확인`;
    $("doneLead").textContent = "새 금고의 가드 설정과 지급 기록 장부를 확인했습니다.";
  }
  $("doneNote").hidden = !r.installed || diffs.length > 0;
  $("doneLines").innerHTML = r.installed
    ? row("실행 권한", r.structure ? "확인 필요" : "KOVA 가드") + row("승인 주체", S.path === "single" ? "고객 지갑 + 가드" : "Squads vault + 가드") + row("선택한 정책", diffs.length ? `${diffs.length}개 항목 다름` : "설치값과 일치") + row("모듈", modSummary(MODULES.map(([k]) => Number(r.cfg.policy[k]))))
    : "";
  msg("doneMsg", diffs.length && r.installed ? "다른 항목" : "", diffs.length && r.installed ? "err" : "", r.installed ? diffs : []);
  // 주소 확인
  const cmd = `kova score ${S.outer} --guard-program ${GUARD_PROGRAM_ID.toBase58()} --rpc ${DEFAULT_RPC}`;
  const watchCmd = `kova watch ${S.outer} --guard-program ${GUARD_PROGRAM_ID.toBase58()} --rpc ${DEFAULT_RPC} --follow --webhook https://알림-받을-주소`;
  const sigs = [["승인용 Squads 생성", S.sigs.council], ["새 금고 생성", S.sigs.outer], ["설치 안건 제출과 첫 승인", S.sigs.propose], ...S.sigs.approve.map((s, i) => [`승인 ${i + 2}`, s]), ["설치 안건 실행", S.sigs.execute], ["가드 설치 동의", S.sigs.init]].filter(([, s]) => s);
  $("doneAddrs").innerHTML = `<dl class="kv">
    <dt>새 멀티시그</dt><dd>${addrLink(S.outer)}</dd>
    <dt>자산을 받을 vault</dt><dd>${addrLink(r.ms.vault.toBase58())}</dd>
    ${S.council ? `<dt>승인용 Squads</dt><dd>${addrLink(S.council)}</dd>` : ""}
    <dt>가드 설정</dt><dd>${addrLink(r.config.toBase58())}</dd>
    <dt>지급 기록 장부</dt><dd>${addrLink(r.book.toBase58())}${r.bookOk ? "" : " (확인 안 됨)"}</dd>
    <dt>가드 PDA</dt><dd>${addrLink(r.guardSigner.toBase58())}</dd>
    ${r.cfg ? `<dt>정책 권한자</dt><dd>${addrLink(r.cfg.policyAuthority.toBase58())}</dd><dt>증명자</dt><dd>${addrLink(r.cfg.attester.toBase58())}</dd>` : ""}
    ${sigs.map(([n, s]) => `<dt>${esc(n)}</dt><dd>${txLink(s, s)}</dd>`).join("")}
  </dl>
  <p>명령줄로 같은 금고를 진단하고 감시할 수 있습니다.</p>
  <div class="cmd"><code>${esc(cmd)}</code><button type="button" class="secondary" data-copy="${esc(cmd)}">복사</button></div>
  <div class="cmd"><code>${esc(watchCmd)}</code><button type="button" class="secondary" data-copy="${esc(watchCmd)}">복사</button></div>`;
  if (r.installed && !diffs.length) log(`설치 확인: ${short(S.outer)}`);
}

// ---------------------------------------------------------------- 화면 갱신

function render() {
  document.body.dataset.step = S.step;
  const idx = STEPS.indexOf(S.step);
  document.querySelectorAll("#steps li").forEach((li, i) => {
    li.className = i === idx ? "sel" : i < idx ? "past" : "";
    li.querySelector("b").textContent = i < idx ? "✓" : String(i + 1);
    if (i === idx) li.setAttribute("aria-current", "step"); else li.removeAttribute("aria-current");
  });
  document.querySelectorAll("[data-pane]").forEach((p) => (p.hidden = p.dataset.pane !== S.step));
  // 준비
  document.querySelectorAll("[data-path]").forEach((b) => { b.setAttribute("aria-pressed", String(b.dataset.path === S.path)); b.disabled = busy || signedAny(); });
  document.querySelectorAll("[data-for]").forEach((l) => (l.hidden = l.dataset.for !== S.path));
  $("prepLead").textContent = S.path === "new"
    ? "두 멤버가 함께 승인할 Squads와 가드를 설치할 새 금고를 만듭니다."
    : "기존 Squads 멤버가 새 금고의 가드 설치를 승인합니다.";
  $("btnPrepare").disabled = busy;
  $("btnPrepare").firstChild.textContent = current && netOk ? "모듈 고르기 " : "지갑 연결 ";
  // 모듈
  document.querySelectorAll("#modRows button").forEach((b) => { b.setAttribute("aria-pressed", String(S.mods[+b.dataset.m] === +b.dataset.v)); b.disabled = signedAny(); });
  // 서명
  if (S.step === "sign") renderSign();
  $("btnRecheck").disabled = busy;
}

// ---------------------------------------------------------------- 연결

function wire() {
  document.querySelectorAll(".diag-link").forEach((a) => (a.href = diagBase()));
  document.querySelectorAll("[data-path]").forEach((b) => (b.onclick = () => { S.path = b.dataset.path; msg("prepMsg", ""); save(); render(); }));
  $("btnPrepare").onclick = prepareNext;
  $("modRows").addEventListener("click", (e) => {
    const b = e.target.closest("button[data-m]");
    if (!b || signedAny()) return;
    S.mods[+b.dataset.m] = +b.dataset.v;
    save();
    render();
    syncPolicyInputs();
  });
  ["pBook", "pAuth", "pWin"].forEach((id) => $(id).addEventListener("change", syncPolicyInputs));
  $("btnModules").onclick = modulesNext;
  $("btnConfirm").onclick = () => go("sign");
  document.querySelectorAll("[data-go]").forEach((b) => (b.onclick = () => go(b.dataset.go)));
  $("btnSign").onclick = signNext;
  $("btnRecheck").onclick = () => showResult();
  $("btnRpc").onclick = () => setRpc($("inRpc").value.trim() || DEFAULT_RPC);
  $("btnReset").onclick = () => {
    if (!confirm("화면 기록만 지우고 처음부터 시작할까요? 체인에 만든 계정은 그대로 남습니다.")) return;
    const rpc = S.rpc;
    S = fresh();
    S.rpc = rpc;
    save();
    location.reload();
  };
  document.addEventListener("click", async (e) => {
    const c = e.target.closest("[data-copy]");
    if (c) { try { await navigator.clipboard.writeText(c.dataset.copy); c.textContent = "복사함"; } catch { c.textContent = "복사 안 됨"; } }
    if (e.target.id === "btnAttKey" && demoAttester) {
      const url = URL.createObjectURL(new Blob([JSON.stringify(Array.from(demoAttester.secretKey))], { type: "application/json" }));
      const a = document.createElement("a");
      a.href = url;
      a.download = `kova-demo-attester-${S.attesterDemo.slice(0, 4)}.json`;
      a.click();
      URL.revokeObjectURL(url);
      log("시연용 증명자 키 파일을 내려받았습니다. 증명 담당자에게 넘기고 이 컴퓨터에서는 지우세요.");
    }
  });
}

async function boot() {
  // 이전 버전에서 생성한 금고의 서명과 결과 조회는 계속 지원한다.
  if (S.path !== "existing" && S.path !== "new" && !(S.path === "single" && S.outer)) {
    S = { ...fresh(), rpc: S.rpc || DEFAULT_RPC };
  }
  wire();
  renderModules();
  restorePolInputs();
  syncPolicyInputs();
  $("inRpc").value = S.rpc || DEFAULT_RPC;
  if (S.council && S.path === "existing") $("inCouncil").value = S.council;
  if (S.B) $("inB").value = S.B;
  $("footGuard").textContent = `가드 ${short(GUARD_PROGRAM_ID.toBase58())}`;
  // 저장된 단계는 그대로 믿지 않는다: 서명 전이면 준비부터, 서명 뒤면 서명이나 완료로.
  S.step = S.installed ? "done" : signedAny() ? "sign" : "prepare";
  render();
  await setRpc(S.rpc || DEFAULT_RPC);
  if (conn && S.council) councilInfo = await flow.readMultisig(conn, S.council).catch(() => null);
  provider = findProvider();
  if (provider) { try { await connect({ quiet: true }); } catch { /* 처음 오는 사이트면 연결 버튼을 기다린다 */ } }
  go(S.step);
}

if (document.readyState === "complete") boot();
else window.addEventListener("load", boot);
setInterval(() => { if (S.step === "sign" && S.index && !S.installed && !busy) refreshProposal(); }, 8000);
