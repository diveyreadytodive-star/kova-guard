// 무대 화면: 지갑 연결부터 장착 결과까지. 체인 작업은 flow.js 에 있고, 여기서는 화면과 지갑만 다룬다.
import { Connection, Keypair, PublicKey } from "@solana/web3.js";
import {
  DEVNET_GENESIS,
  GUARD_CONFIG_LEN,
  GUARD_PROGRAM_ID,
  MAINNET_GENESIS,
  PERM,
  addressBookOn,
  guardPdas,
  maskText,
  policyProblems,
  sol,
  solToLamports,
  structureBProblem,
} from "./kova.js";
import * as flow from "./flow.js";

const DEFAULT_RPC = "https://api.devnet.solana.com";
const STORE = "kova-web-install-v1";
const $ = (id) => document.getElementById(id);
const short = (k) => { const s = String(k); return s.length > 12 ? `${s.slice(0, 4)}…${s.slice(-4)}` : s; };
const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
const addrLink = (a, label) => `<a href="https://explorer.solana.com/address/${a}?cluster=devnet" target="_blank" rel="noopener" class="mono" title="${a}">${esc(label || a)}</a>`;
const txLink = (s) => `<a href="https://explorer.solana.com/tx/${s}?cluster=devnet" target="_blank" rel="noopener" class="mono" title="${s}">${short(s)}</a>`;

// ---------------------------------------------------------------- 상태

const fresh = () => ({ rpc: DEFAULT_RPC, mode: "new", A: null, B: null, council: null, councilVault: null, outer: null, index: null, approved: false, installed: false, sigs: {} });
let S = Object.assign(fresh(), JSON.parse(localStorage.getItem(STORE) || "{}"));
const save = () => localStorage.setItem(STORE, JSON.stringify(S));

let conn = null;
let netOk = false;
let provider = null;
let current = null; // 지금 지갑 계정 (base58)
let plan = null; // 바깥 멀티시그 계획 (1회용 createKey 포함, 메모리에만)
let busy = false;
let councilInfo = null;
let demoAttester = null; // 이 브라우저가 만든 시연용 증명자 키 (메모리에만, 파일로 받을 수 있음)

// ---------------------------------------------------------------- 기록

function log(text, sig) {
  const li = document.createElement("li");
  const t = new Date().toLocaleTimeString("ko-KR", { hour12: false });
  li.innerHTML = `<time>${t}</time>${esc(text)}${sig ? ` ${txLink(sig)}` : ""}`;
  $("log").prepend(li);
}

function out(step, html, kind = "") {
  $(`out${step}`).innerHTML = html ? `<div class="msg ${kind}">${html}</div>` : "";
}

// ---------------------------------------------------------------- 네트워크

async function setRpc(url) {
  netOk = false;
  $("net").textContent = "네트워크 확인 중";
  $("net").className = "pill";
  try {
    const c = new Connection(url, "confirmed");
    const g = await c.getGenesisHash();
    if (g === MAINNET_GENESIS) throw new Error("메인넷 RPC예요. 이 화면은 메인넷을 거부해요.");
    if (g !== DEVNET_GENESIS) throw new Error(`devnet 이 아니에요 (genesis ${short(g)}).`);
    const gp = await c.getAccountInfo(GUARD_PROGRAM_ID);
    if (!gp || !gp.executable) throw new Error("이 네트워크에 KOVA 가드 프로그램이 없어요.");
    conn = c;
    netOk = true;
    S.rpc = url;
    save();
    $("net").textContent = "devnet 연결됨";
    $("net").className = "pill ok";
    log(`RPC ${new URL(url).host} (devnet, 가드 프로그램 확인)`);
  } catch (e) {
    conn = null;
    $("net").textContent = "거부: devnet 아님";
    $("net").className = "pill bad";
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
  if (current && !S.A) { S.A = current; log(`멤버 A 로 등록: ${short(current)}`); }
  if (current && before && current !== before) {
    log(`지갑 계정이 바뀌었어요: ${short(current)} (${roleText(current)})`);
    if (S.mode === "new" && !S.council && !$("inB").value && current !== S.A) $("inB").value = current;
  }
  save();
  render();
  if (S.index && !S.installed) refreshVotes();
}

// 공개 사이트에서는 같은 사이트의 진단 화면(/)으로 돌아간다. 각자 띄운 로컬 설치 웹에는 진단 화면이 없어서 숨긴다.
{
  const back = document.getElementById("toDiag");
  if (["localhost", "127.0.0.1", "[::1]"].includes(location.hostname)) {
    if (back) back.hidden = true;
    document.getElementById("brandHome")?.setAttribute("href", "#");
  }
}

async function connect() {
  provider = findProvider();
  if (!provider) {
    out(1, "브라우저 지갑을 찾지 못했어요. 지갑 확장을 켜고, 이 페이지를 https 주소나 <code>http://localhost</code> 로 열었는지 확인하세요 (file:// 로 열면 지갑이 들어오지 않아요).", "err");
    return;
  }
  try {
    const r = await provider.connect();
    const pk = r?.publicKey || provider.publicKey;
    if (!provider._kovaHooked) {
      provider._kovaHooked = true;
      provider.on?.("accountChanged", async (pk) => {
        if (pk) setCurrent(pk);
        else {
          // 새 계정이 아직 이 사이트에 연결되지 않았을 때: 다시 연결을 요청한다
          try { const r2 = await provider.connect(); setCurrent(r2?.publicKey || provider.publicKey); } catch { setCurrent(null); }
        }
      });
      provider.on?.("disconnect", () => setCurrent(null));
    }
    setCurrent(pk);
    out(1, `연결됨: ${addrLink(current, short(current))} (${roleText(current)})`, "ok");
    log(`지갑 연결: ${short(current)}`);
  } catch (e) {
    out(1, `연결하지 못했어요: ${esc(e.message || e)}`, "err");
  }
}

function walletForFlow() {
  return {
    publicKey: new PublicKey(current),
    signTransaction: async (tx) => {
      const live = provider.publicKey?.toBase58?.();
      if (live && live !== current) throw new flow.FlowError("지갑 계정이 화면과 달라요. 잠시 뒤 다시 눌러 주세요.");
      return provider.signTransaction(tx);
    },
  };
}

function roleText(k) {
  if (!k) return "연결 안 됨";
  if (S.mode === "single" && k === S.A) return "고객 지갑";
  if (k === S.A) return "멤버 A";
  if (k === S.B) return "멤버 B";
  if (councilInfo?.members.some((m) => m.key.toBase58() === k)) return "Squads 멤버";
  return "등록 안 된 계정";
}

// ---------------------------------------------------------------- 정책

function readPolicy() {
  const int = (id, name) => { const v = $(id).value.trim(); if (!/^\d+$/.test(v)) throw new flow.FlowError(`${name} 는 정수(초)여야 해요.`); return Number(v); };
  const p = {
    auth_response: Number($("pAuth").value),
    delay_secs: int("pDelay", "정책 지연"),
    exit_delay_secs: int("pExit", "탈출 대기"),
    proof_threshold: solToLamports($("pProof").value),
    cap_window_secs: int("pWin", "상한 시간창"),
    cap_lamports: solToLamports($("pCap").value),
    new_dest_cap_lamports: $("pBook").checked ? 0n : solToLamports($("pNew").value),
  };
  const bad = policyProblems(p);
  if (bad.length) throw new flow.FlowError("정책이 운영 바닥 밖이에요.", bad);
  return p;
}

// 승인하는 쪽(멤버 A, B, Squads 멀티시그 멤버와 vault, 지금 지갑) 주소. 증명자는 이 안에 있으면 안 된다.
function approverKeys() {
  const s = new Set([S.A, S.B, S.councilVault, current].filter(Boolean));
  councilInfo?.members.forEach((m) => s.add(m.key.toBase58()));
  return s;
}
const approverName = (k) => (k === S.A ? (S.mode === "single" ? "이 지갑" : "멤버 A") : k === S.B ? "멤버 B" : k === S.councilVault ? "Squads vault" : k === current ? "지금 연결된 지갑" : "Squads 멀티시그 멤버");
const isApprover = (k) => approverKeys().has(String(k));

// 증명자: 승인자 멀티시그 밖의 별도 키여야 한다. 비워 두면 이 브라우저가 시연용 독립 키를 새로 만든다.
function attesterFor() {
  let v = $("pAttester").value.trim();
  if (!v) {
    if (!S.attesterDemo) {
      demoAttester = Keypair.generate();
      S.attesterDemo = demoAttester.publicKey.toBase58();
      save();
      log(`시연용 독립 증명자 키를 만들었어요: ${short(S.attesterDemo)} (승인자 멀티시그 멤버 아님)`);
    }
    v = S.attesterDemo;
  }
  let pk;
  try { pk = new PublicKey(v); } catch { throw new flow.FlowError("증명자 주소 형식이 아니에요."); }
  const k = pk.toBase58();
  if (isApprover(k)) throw new flow.FlowError(`독립 증명자가 아니에요: ${short(k)} 는 ${approverName(k)} 입니다. 승인자 멀티시그 멤버가 아닌 별도 키를 증명자 칸에 넣으세요.`);
  return pk;
}

function attesterTag(k) {
  return isApprover(k) ? ` (독립 증명자 아님: ${approverName(String(k))})` : " (독립 증명자: 승인자 멀티시그 멤버 아님)";
}

function authorityFor(customer) {
  const v = $("pAuthority").value.trim();
  return v ? new PublicKey(v) : new PublicKey(customer);
}

function policyKv(p) {
  return `<dl class="kv">
    <dt>권한 넘기기 응답</dt><dd>${["거부", "지연 후 실행", "등록한 권한 교체만"][p.auth_response]}</dd>
    <dt>정책 지연</dt><dd>${p.delay_secs}초</dd>
    <dt>탈출 대기</dt><dd>${p.exit_delay_secs}초 (${(p.exit_delay_secs / 86400).toFixed(1)}일)</dd>
    <dt>증명 기준</dt><dd>${sol(p.proof_threshold)} 초과 출금은 증명자 서명 필요</dd>
    <dt>시간창 상한</dt><dd>${sol(p.cap_lamports)} / ${p.cap_window_secs}초</dd>
    <dt>새 주소 상한</dt><dd>${sol(p.new_dest_cap_lamports)} / ${p.cap_window_secs}초</dd>
    <dt>출금 주소록</dt><dd>${addressBookOn(p) ? "켜짐: 등록 안 된 주소로는 SOL이 나가지 않음" : "꺼짐"}</dd>
    ${p.token_cap_count === undefined ? "" : `<dt>토큰별 상한</dt><dd>${p.token_cap_count ? p.token_caps.map((t) => `${short(t.mint.toBase58())} 상한 ${t.cap}, 증명 기준 ${t.proof_threshold} (원 단위)`).join("<br>") : "없음"}</dd>
    <dt>목록 밖 토큰 증명</dt><dd>${p.unlisted_token_proof ? "켜짐: 상한 목록에 없는 토큰 지급에 증명 필요" : "꺼짐"}</dd>`}
  </dl>`;
}

// 출금 주소록 켜기: 새 주소 상한을 0으로 넣고 입력칸을 잠근다. 끄면 이전 값으로 돌린다.
// 등록 대기는 가드의 loosen_wait = max(정책 지연, 탈출 대기, 86400초) 이다.
function syncBook() {
  const on = $("pBook").checked;
  const input = $("pNew");
  if (on && !input.disabled) {
    input.dataset.prev = input.value;
    input.value = "0";
  } else if (!on && input.disabled) {
    input.value = input.dataset.prev || "0.15";
  }
  input.disabled = on;
  const note = $("pBookNote");
  note.hidden = !on;
  if (on) {
    const secs = (id) => (/^\d+$/.test($(id).value.trim()) ? Number($(id).value.trim()) : 0);
    const wait = Math.max(secs("pDelay"), secs("pExit"), 86400);
    const days = wait === 86400 ? "24시간" : wait % 86400 ? `${(wait / 3600).toFixed(1)}시간` : `${wait / 86400}일`;
    note.textContent = `등록 안 된 주소로는 SOL이 나가지 않습니다. 주소 등록은 설치 뒤 kova dest로 하고 ${days}을 기다립니다(최소 24시간, 탈출 대기가 더 길면 그만큼). 토큰 출금은 상한으로만 묶입니다.`;
  }
}

// ---------------------------------------------------------------- 실행 틀

async function run(step, fn) {
  if (busy) return;
  busy = true;
  render();
  out(step, "진행 중", "busy");
  try {
    await fn((stage) => out(step, esc(stage), "busy"));
  } catch (e) {
    const rejected = e?.code === 4001 || /reject|declin|cancel/i.test(e?.message || "");
    const details = e?.details?.length ? `<ul>${e.details.map((d) => `<li>${esc(d)}</li>`).join("")}</ul>` : "";
    out(step, rejected ? "지갑에서 서명을 거절했어요. 아무것도 보내지 않았어요." : `${esc(e.message || e)}${details}`, "err");
    log(`${step}단계 실패: ${e.message || e}`);
  } finally {
    busy = false;
    save();
    render();
  }
}

function needWallet(expect) {
  if (!current) throw new flow.FlowError("먼저 지갑을 연결하세요.");
  if (expect && current !== expect.key) throw new flow.FlowError(`지금 연결된 계정: ${roleText(current)}. 지갑 확장에서 ${expect.name} 계정(${short(expect.key)})으로 바꿔 주세요.`);
  return { conn, wallet: walletForFlow(), preflight: true };
}

// ---------------------------------------------------------------- 2. Squads 멀티시그

async function createCouncil() {
  await run(2, async (onStage) => {
    const ctx = needWallet({ key: S.A, name: "멤버 A" });
    const b = $("inB").value.trim();
    if (!b) throw new flow.FlowError("멤버 B 주소를 넣어 주세요. 지갑에서 두 번째 계정 주소를 복사하거나, B 계정으로 바꾼 뒤 \"지금 계정을 B로\" 를 누르세요.");
    const B = new PublicKey(b).toBase58();
    const r = await flow.createCouncil(ctx, { members: [S.A, B], threshold: 2, onStage });
    S.B = B;
    S.council = r.multisig.toBase58();
    S.councilVault = r.vault.toBase58();
    S.sigs.s2 = r.sig;
    await loadCouncilInfo();
    out(2, `Squads 멀티시그 생성: ${addrLink(S.council, short(S.council))}, vault ${addrLink(S.councilVault, short(S.councilVault))}, 2-of-2 ${txLink(r.sig)}`, "ok");
    log("Squads 멀티시그 생성 (멤버 A 서명)", r.sig);
  });
}

async function loadCouncil() {
  await run(2, async () => {
    if (!conn) throw new flow.FlowError("devnet RPC 가 연결되지 않았어요.");
    const ms = await flow.readMultisig(conn, $("inCouncil").value.trim());
    S.council = ms.address.toBase58();
    S.councilVault = ms.vault.toBase58();
    await loadCouncilInfo();
    const mine = ms.members.find((m) => m.key.toBase58() === current);
    const others = ms.members.filter((m) => m.key.toBase58() !== S.A);
    if (!S.B && others.length) S.B = others[0].key.toBase58();
    const rows = ms.members.map((m) => `<li${m.mask & PERM.VOTE ? "" : ' class="no"'}>${addrLink(m.key.toBase58(), short(m.key.toBase58()))} ${maskText(m.mask)}${m.key.toBase58() === current ? " (지금 계정)" : ""}</li>`).join("");
    const warn = [];
    if (!mine) warn.push("지금 연결된 계정은 이 Squads 멀티시그 멤버가 아니에요.");
    if (ms.timeLock > 0) warn.push(`time lock ${ms.timeLock}초: 승인 뒤 그만큼 기다려야 실행돼요.`);
    out(2, `Squads 멀티시그 ${addrLink(S.council, short(S.council))}: ${ms.threshold}-of-${ms.members.length}, vault ${addrLink(S.councilVault, short(S.councilVault))}, 안건 ${ms.transactionIndex}개<ul class="checks">${rows}</ul>${warn.length ? `<p>${warn.map(esc).join("<br>")}</p>` : ""}`, warn.length ? "err" : "ok");
    log(`기존 Squads 멀티시그 읽음: ${short(S.council)}`);
  });
}

async function loadCouncilInfo() {
  if (!S.council || !conn) return;
  councilInfo = await flow.readMultisig(conn, S.council);
}

// ---------------------------------------------------------------- 3. 바깥 2-of-2

function customerKey() {
  return S.mode === "single" ? S.A : S.councilVault;
}

function makePlan() {
  const c = customerKey();
  if (!c) throw new flow.FlowError("2단계를 먼저 끝내세요.");
  plan = flow.planOuter(c);
  const checks = [
    ["autonomous (config authority 없음)", true],
    ["정족수 2, 멤버 2: 가드 표 없이는 아무것도 통과하지 못함", !plan.problem],
    ["가드 PDA: Vote, Execute (Initiate 없음)", true],
    [`${S.mode === "single" ? "고객 지갑" : "Squads vault"}: Initiate, Vote (Execute 없음)`, true],
    ["실행 권한은 가드 PDA 만 가짐", !plan.problem],
    ["승인 후 대기(time_lock) 0초: 가드 설치 조건", true],
  ];
  $("plan3").innerHTML = `<dl class="kv">
    <dt>바깥 멀티시그</dt><dd>${plan.multisig.toBase58()}</dd>
    <dt>금고 (vault 0)</dt><dd>${plan.vault.toBase58()}</dd>
    <dt>멤버 1 고객</dt><dd>${c} (Initiate, Vote)</dd>
    <dt>멤버 2 가드 PDA</dt><dd>${plan.guardSigner.toBase58()} (Vote, Execute)</dd>
    <dt>가드 설정 (장착 후)</dt><dd>${plan.config.toBase58()}</dd>
  </dl><ul class="checks">${checks.map(([t, ok]) => `<li${ok ? "" : ' class="no"'}>${esc(t)}</li>`).join("")}</ul>`;
}

async function createOuter() {
  await run(3, async (onStage) => {
    const ctx = needWallet({ key: S.A, name: S.mode === "single" ? "고객 지갑" : "멤버 A" });
    if (!plan || !plan.members[0].key.equals(new PublicKey(customerKey()))) makePlan();
    const fund = solToLamports($("inFund").value || "0");
    const { sig } = await flow.createOuter(ctx, { plan, fundLamports: fund, onStage });
    S.outer = plan.multisig.toBase58();
    S.sigs.s3 = sig;
    $("inOuter").value = S.outer;
    plan = null;
    out(3, `바깥 멀티시그 생성: ${addrLink(S.outer, short(S.outer))}${fund > 0n ? `, 금고에 ${sol(fund)}` : ""} ${txLink(sig)}`, "ok");
    log(`바깥 멀티시그 생성 (${S.mode === "single" ? "고객 지갑" : "멤버 A"} 서명)`, sig);
    await planInstall();
  });
}

// ---------------------------------------------------------------- 4. 안건

async function planInstall() {
  if (!S.outer || !conn) return;
  try {
    const p = readPolicy();
    const customer = customerKey();
    const { guardSigner, config } = guardPdas(S.outer);
    let next = "";
    let rentNote = "";
    if (S.mode !== "single") {
      await loadCouncilInfo();
      next = `#${councilInfo.transactionIndex + 1n}`;
      const need = await flow.installNeed(conn);
      rentNote = BigInt(councilInfo.vaultLamports) < need
        ? `Squads vault 잔액 ${sol(councilInfo.vaultLamports)}. 가드 설정, 장부 계정 rent 를 vault 가 내므로 ${sol(need - BigInt(councilInfo.vaultLamports))} 를 같은 거래에서 채웁니다.`
        : `Squads vault 잔액 ${sol(councilInfo.vaultLamports)} (가드 설정, 장부 rent 충분).`;
    }
    const html = `<dl class="kv">
      ${S.mode === "single" ? "" : `<dt>Squads 안건</dt><dd>${next} "KOVA 장착"</dd>`}
      <dt>프로그램</dt><dd>${GUARD_PROGRAM_ID.toBase58()} initialize</dd>
      <dt>payer, customer</dt><dd>${customer}${S.mode === "single" ? " (고객 지갑)" : " (Squads vault)"}</dd>
      <dt>바깥 멀티시그</dt><dd>${S.outer}</dd>
      <dt>가드 설정 (새로 생김)</dt><dd>${config.toBase58()}</dd>
      <dt>가드 PDA</dt><dd>${guardSigner.toBase58()}</dd>
      <dt>정책 권한자</dt><dd>${authorityFor(customer).toBase58()}</dd>
      <dt>증명자</dt><dd>${attesterFor().toBase58()}${attesterTag(attesterFor().toBase58())}${demoAttester && S.attesterDemo === demoAttester.publicKey.toBase58() && !$("pAttester").value.trim() ? ' <button type="button" class="ghost" id="btnAttKey">시연용 증명자 키 파일 받기</button>' : ""}</dd>
    </dl>${policyKv(p)}${rentNote ? `<p class="small muted">${esc(rentNote)}</p>` : ""}`;
    $(S.mode === "single" ? "plan4s" : "plan4").innerHTML = html;
  } catch (e) {
    $(S.mode === "single" ? "plan4s" : "plan4").innerHTML = `<span class="muted">${esc(e.message)}</span>`;
  }
}

async function propose() {
  await run(4, async (onStage) => {
    const ctx = needWallet({ key: S.A, name: "멤버 A" });
    const policy = readPolicy();
    const r = await flow.proposeInstall(ctx, { council: S.council, outer: S.outer, policy, policyAuthority: authorityFor(S.councilVault), attester: attesterFor(), onStage });
    S.index = r.index.toString();
    S.sigs.s4 = r.sig;
    out(4, `Squads 안건 #${S.index} "KOVA 장착" 생성, 멤버 A 승인 1/2${r.topUp > 0n ? `, vault 에 ${sol(r.topUp)} 채움` : ""} ${txLink(r.sig)}`, "ok");
    log(`안건 #${S.index} 생성과 첫 승인 (멤버 A 서명)`, S.sigs.s4);
    await refreshVotes();
  });
}

// ---------------------------------------------------------------- 5. 승인

async function refreshVotes() {
  if (!S.council || !S.index || !conn) return;
  try {
    await loadCouncilInfo();
    const p = await flow.readProposal(conn, S.council, S.index);
    if (!p) return;
    const yes = new Set(p.approved.map((k) => k.toBase58()));
    const rank = (k) => (k === S.A ? 0 : k === S.B ? 1 : 2);
    $("votes5").innerHTML = [...councilInfo.members].sort((x, y) => rank(x.key.toBase58()) - rank(y.key.toBase58()))
      .map((m) => { const k = m.key.toBase58(); return `<span class="vote${yes.has(k) ? " yes" : ""}">${esc(roleText(k))} ${short(k)} ${yes.has(k) ? "승인함" : "대기"}</span>`; })
      .join("") + `<span class="vote">상태 ${p.status} (${p.approved.length}/${councilInfo.threshold})</span>`;
    const wasApproved = S.approved;
    S.approved = p.status === "Approved" || p.status === "Executed";
    if (p.status === "Executed") S.installed = true;
    if (S.approved !== wasApproved) { save(); render(); }
  } catch (e) {
    $("votes5").innerHTML = `<span class="muted">${esc(e.message)}</span>`;
  }
}

async function approve() {
  await run(5, async (onStage) => {
    if (current === S.A) throw new flow.FlowError("지금 계정은 멤버 A예요. 멤버 A는 4단계에서 이미 승인했어요. 지갑 확장에서 멤버 B 계정으로 바꿔 주세요.");
    const ctx = needWallet(S.B ? { key: S.B, name: "멤버 B" } : null);
    const r = await flow.approveInstall(ctx, { council: S.council, index: S.index, onStage });
    S.sigs.s5 = r.sig;
    out(5, `멤버 B 승인 ${txLink(r.sig)}`, "ok");
    log(`안건 #${S.index} 두 번째 승인 (멤버 B 서명)`, r.sig);
    await refreshVotes();
  });
}

// ---------------------------------------------------------------- 6. 실행

async function execute() {
  await run(6, async (onStage) => {
    const ctx = needWallet(null);
    const r = await flow.executeInstall(ctx, { council: S.council, index: S.index, onStage });
    S.sigs.s6 = r.sig;
    S.installed = true;
    out(6, `실행됨: Squads vault 가 가드 initialize 를 불렀어요 ${txLink(r.sig)}`, "ok");
    log(`안건 #${S.index} 실행, KOVA 장착 (${roleText(current)} 서명)`, r.sig);
    await showResult();
  });
}

// ---------------------------------------------------------------- 대체 경로

async function direct() {
  await run("4s", async (onStage) => {
    const ctx = needWallet({ key: S.A, name: "고객 지갑" });
    const policy = readPolicy();
    const r = await flow.directInstall(ctx, { outer: S.outer, policy, policyAuthority: authorityFor(S.A), attester: attesterFor(), onStage });
    S.sigs.s4s = r.sig;
    S.installed = true;
    out("4s", `거래 확정: 고객 지갑이 가드 initialize 에 서명했어요. 체인에서 설정을 읽어 설치를 확인합니다 ${txLink(r.sig)}`, "ok");
    log("가드 initialize (고객 지갑 서명)", r.sig);
    await showResult();
  });
}

// ---------------------------------------------------------------- 7. 결과

async function showResult() {
  const addr = $("inOuter").value.trim() || S.outer;
  if (!addr || !conn) return;
  const r = await flow.readInstalled(conn, addr);
  const sigs = [["Squads 멀티시그 생성", S.sigs.s2], ["바깥 멀티시그 생성", S.sigs.s3], ["장착 안건, 멤버 A 승인", S.sigs.s4], ["멤버 B 승인", S.sigs.s5], ["실행 (장착)", S.sigs.s6], ["가드 initialize (고객 지갑)", S.sigs.s4s]]
    .filter(([, s]) => s && addr === S.outer);
  const cmd = `kova score ${addr} --guard-program ${GUARD_PROGRAM_ID.toBase58()} --rpc ${DEFAULT_RPC}`;
  const watchCmd = `kova watch ${addr} --guard-program ${GUARD_PROGRAM_ID.toBase58()} --rpc ${DEFAULT_RPC} --follow --webhook https://알림-받을-주소`;
  if (!r.installed) {
    const why = !r.ms.members.some((m) => m.key.equals(r.guardSigner)) ? "가드 PDA 가 멤버가 아니에요."
      : !r.cfg ? "가드 PDA 는 멤버지만 가드 설정 계정이 없어요."
      : !r.bookOk ? "가드 설정은 있지만 지급 기록 장부를 확인하지 못했어요. 이 화면은 레이아웃 3 가드만 설치 확인으로 봅니다."
      : `가드 설정 계정을 이 금고의 것으로 읽지 못했어요 (크기 ${r.configLen}바이트).`;
    $("out7").innerHTML = `<div class="msg err">설치 확인 안 됨: ${esc(why)}</div>`;
    return;
  }
  const c = r.cfg;
  $("out7").innerHTML = `<div class="msg ok">
    <div class="big-ok">설치 확인</div>
    <p>이 멀티시그의 실행자는 KOVA 가드 PDA 하나뿐입니다. 이제 모든 안건은 실행 직전에 가드가 다시 읽습니다.</p>
    <dl class="kv">
      <dt>바깥 멀티시그</dt><dd>${addrLink(addr)}</dd>
      <dt>금고 (vault 0)</dt><dd>${addrLink(r.ms.vault.toBase58())} ${sol(r.ms.vaultLamports)}</dd>
      <dt>가드 설정 계정</dt><dd>${addrLink(r.config.toBase58())}</dd>
      <dt>지급 기록 장부</dt><dd>${addrLink(r.book.toBase58())} 확인됨</dd>
      <dt>가드 PDA</dt><dd>${addrLink(r.guardSigner.toBase58())}</dd>
      <dt>정책 권한자</dt><dd>${addrLink(c.policyAuthority.toBase58())}${S.councilVault === c.policyAuthority.toBase58() ? " (Squads vault)" : ""}</dd>
      <dt>증명자</dt><dd>${addrLink(c.attester.toBase58())}${esc(attesterTag(c.attester.toBase58()))}</dd>
      <dt>설치 구조</dt><dd>${r.structure ? `깨짐: ${esc(r.structure.text)}` : "유지 (정족수 2, 실행자는 가드 PDA 만)"}</dd>
      <dt>멤버</dt><dd>${r.memberLines.map((m) => `${short(m.key)} ${m.perms}${m.guard ? " (가드)" : ""}`).join("<br>")}</dd>
    </dl>
    <h3 style="margin-top:12px">정책</h3>${policyKv(c.policy)}
    ${sigs.length ? `<h3 style="margin-top:12px">거래</h3><dl class="kv">${sigs.map(([n, s]) => `<dt>${n}</dt><dd>${txLink(s)}</dd>`).join("")}</dl>` : ""}
    <h3 style="margin-top:12px">CLI 로 확인</h3>
    <div class="cmd"><code id="cmd7">${esc(cmd)}</code><button class="btn" id="btnCopy">복사</button></div>
    <h3 style="margin-top:12px">감시 알림 켜기</h3>
    <p class="small muted">30초마다 가드 상태를 다시 읽고, 기다리는 안건이나 정책 변경, 탈출 요청이 바뀐 때만 알립니다. 서명하거나 거래를 보내지 않습니다. <code>--webhook</code> 은 https 주소만 받습니다.</p>
    <div class="cmd"><code>${esc(watchCmd)}</code><button class="btn" id="btnCopyWatch">복사</button></div>
  </div>`;
  $("btnCopy").onclick = async () => { await navigator.clipboard.writeText(cmd); $("btnCopy").textContent = "복사함"; };
  $("btnCopyWatch").onclick = async () => { await navigator.clipboard.writeText(watchCmd); $("btnCopyWatch").textContent = "복사함"; };
  if (addr === S.outer) { S.installed = true; save(); }
  render();
}

// ---------------------------------------------------------------- 화면 갱신

function stepDone() {
  const single = S.mode === "single";
  return {
    1: !!current,
    2: single ? !!S.A : !!S.council,
    3: !!S.outer,
    4: !!S.index || (S.installed && !single),
    5: S.approved || S.installed,
    6: S.installed,
    "4s": S.installed,
    7: S.installed && !!$("out7").innerHTML,
  };
}

function render() {
  const single = S.mode === "single";
  document.querySelectorAll(".council-only").forEach((e) => (e.hidden = single));
  document.querySelectorAll(".single-only").forEach((e) => (e.hidden = !single));
  document.querySelectorAll(".seg button").forEach((b) => b.classList.toggle("on", b.dataset.mode === S.mode));
  document.querySelectorAll("[data-pane]").forEach((p) => (p.hidden = p.dataset.pane !== S.mode));
  $("who3").innerHTML = single
    ? "<b>고객 지갑</b>이 서명합니다. 고객 지갑은 안건을 올리고 투표합니다. 실행은 가드 PDA만 가능합니다. 정족수 2명, 승인 후 대기 0초(autonomous)."
    : "<b>멤버 A</b>가 서명합니다. Squads vault는 안건을 올리고 투표합니다. 실행은 가드 PDA만 가능합니다. 정족수 2명, 승인 후 대기 0초(autonomous).";

  const done = stepDone();
  const order = single ? [1, 2, 3, "4s", 7] : [1, 2, 3, 4, 5, 6, 7];
  let cur = order.find((s) => !done[s]);
  order.forEach((s, i) => {
    const el = $(`s${s}`);
    const locked = i > 0 && !done[order[i - 1]] && s !== cur;
    el.classList.toggle("done", !!done[s]);
    el.classList.toggle("current", s === cur);
    el.classList.toggle("locked", locked && !done[s]);
    if (!done[s]) el.classList.remove("open");
    $(`st${s}`).textContent = done[s] ? "완료" : s === cur ? "현재 단계" : s === 7 ? "조회 가능" : locked ? "대기 중" : "";
  });

  const can = netOk && !busy;
  $("btnConnect").disabled = busy;
  $("btnConnect").textContent = current ? "다시 연결" : "지갑 연결";
  $("btnDisconnect").hidden = !current;
  document.querySelectorAll(".seg button").forEach((b) => (b.disabled = busy || !!S.outer));
  $("btnCouncil").disabled = !can || !current || !!S.council;
  $("btnUseCurrentB").disabled = !current || current === S.A || !!S.council;
  $("btnLoadCouncil").disabled = !can || !!S.outer;
  $("btnSingle").disabled = !current || busy || !!S.outer;
  $("btnPlan").disabled = !done[2] || !!S.outer || busy;
  $("btnOuter").disabled = !can || !done[2] || !!S.outer;
  $("inFund").disabled = !!S.outer;
  $("btnPropose").disabled = !can || !S.outer || !!S.index || S.installed;
  $("btnApprove").disabled = !can || !S.index || S.approved || S.installed;
  $("btnRefresh5").disabled = !S.index || busy;
  $("btnExecute").disabled = !can || !S.approved || S.installed;
  $("btnDirect").disabled = !can || !S.outer || S.installed;
  $("btnResult").disabled = !conn || busy;

  const role = roleText(current);
  const cls = role === "멤버 A" || role.startsWith("고객") ? "a" : role === "멤버 B" ? "b" : "x";
  $("who").innerHTML = current
    ? `<span class="role ${cls}">${esc(role)}</span><span class="mono small">${current}</span>${expectHint()}`
    : `<span class="muted">연결 안 됨</span>`;
  renderWhy(order, done, cur);
}

// 못 누르는 버튼 바로 밑에 이유 한 줄 (레퍼런스 11). 화면 표시만 하고 판정은 바꾸지 않는다.
const STEP_BUTTON = { 1: "btnConnect", 2: null, 3: "btnOuter", 4: "btnPropose", 5: "btnApprove", 6: "btnExecute", "4s": "btnDirect", 7: "btnResult" };
function whyBlocked(s) {
  if (busy) return "이전 거래를 처리하고 있습니다.";
  if (s !== 1 && !netOk) return "devnet에 연결할 수 없습니다. 연결 설정에서 RPC 주소를 확인하세요.";
  if (s !== 1 && s !== 7 && !current) return "먼저 1단계에서 지갑을 연결하세요.";
  if (s === 5 && current === S.A) return "현재 계정은 멤버 A입니다. 지갑에서 멤버 B 계정으로 바꾸세요.";
  if (s === 6 && !S.approved) return "두 멤버가 모두 승인해야 실행할 수 있습니다.";
  return "";
}
function renderWhy(order, done, cur) {
  const label = (k) => (k === "4s" ? "4" : String(k));
  order.forEach((s, i) => {
    const el = $(`why${s}`);
    if (!el) return;
    let text = "";
    if (s === 7) text = "";
    else if ($(`s${s}`).classList.contains("locked")) text = `${label(order[i - 1])}단계를 마치면 진행할 수 있습니다.`;
    else if (s === cur && STEP_BUTTON[s] && $(STEP_BUTTON[s]).disabled) text = whyBlocked(s);
    else if (s === cur && current) {
      // 버튼은 눌리지만 서명할 계정이 다를 때도 누르기 전에 알려 준다 (누르면 needWallet 이 서명 전에 막음)
      const need = s === 5 ? S.B : s === 3 || s === 4 || s === "4s" || (s === 2 && S.mode === "new") ? S.A : null;
      if (need && current !== need) text = `다음 서명을 위해 지갑에서 ${roleText(need)} 계정(${short(need)})으로 바꾸세요.`;
    }
    el.textContent = text;
    el.hidden = !text;
  });
}

function expectHint() {
  const done = stepDone();
  let need = null;
  if (S.mode === "single") need = !done[3] || !done["4s"] ? S.A : null;
  else if (!done[4] && done[2]) need = S.A;
  else if (done[4] && !done[5]) need = S.B;
  if (!need || !current) return "";
  return need === current
    ? `<span class="small" style="color:var(--ok)">다음 서명에 맞는 계정이에요</span>`
    : `<span class="small" style="color:var(--warn)">다음 서명은 ${esc(roleText(need))} (${short(need)}) 계정으로 바꿔서 하세요</span>`;
}

// ---------------------------------------------------------------- 연결

function wire() {
  $("btnConnect").onclick = connect;
  $("btnDisconnect").onclick = async () => { try { await provider?.disconnect(); } catch {} setCurrent(null); out(1, ""); };
  document.querySelectorAll(".seg button").forEach((b) => (b.onclick = () => { S.mode = b.dataset.mode; plan = null; $("plan3").innerHTML = ""; save(); render(); }));
  $("btnUseCurrentB").onclick = () => { $("inB").value = current; };
  $("btnCouncil").onclick = createCouncil;
  $("btnLoadCouncil").onclick = loadCouncil;
  $("btnSingle").onclick = () => { S.mode = "single"; out(2, `고객 지갑 ${addrLink(S.A, short(S.A))} 하나로 진행해요.`, "ok"); save(); render(); };
  $("btnPlan").onclick = () => { try { makePlan(); } catch (e) { out(3, esc(e.message), "err"); } };
  $("btnOuter").onclick = createOuter;
  $("btnPropose").onclick = propose;
  $("btnApprove").onclick = approve;
  $("btnRefresh5").onclick = refreshVotes;
  $("btnExecute").onclick = execute;
  $("btnDirect").onclick = direct;
  $("btnResult").onclick = () => run(7, async () => { out(7, ""); await showResult(); });
  document.querySelectorAll(".step-head").forEach((h) => (h.onclick = () => { const li = h.closest(".step"); if (li.classList.contains("done")) li.classList.toggle("open"); }));
  $("btnRpc").onclick = () => setRpc($("inRpc").value.trim() || DEFAULT_RPC);
  $("btnReset").onclick = () => {
    if (!confirm("화면 기록만 지우고 처음부터 시작할까요? 체인에 만든 멀티시그는 그대로 남아요.")) return;
    const rpc = S.rpc;
    S = fresh();
    S.rpc = rpc;
    save();
    location.reload();
  };
  ["pBook", "pDelay", "pExit"].forEach((id) => $(id).addEventListener("change", syncBook));
  syncBook();
  ["pDelay", "pExit", "pProof", "pCap", "pNew", "pWin", "pAuth", "pAttester", "pAuthority", "pBook"].forEach((id) => $(id).addEventListener("change", planInstall));
  // 시연용 증명자 키는 이 페이지 메모리에만 있다. 증명자 담당자에게 넘길 수 있게 파일로만 내준다.
  document.addEventListener("click", (e) => {
    if (e.target.id !== "btnAttKey" || !demoAttester) return;
    const url = URL.createObjectURL(new Blob([JSON.stringify(Array.from(demoAttester.secretKey))], { type: "application/json" }));
    const link = document.createElement("a");
    link.href = url;
    link.download = `kova-demo-attester-${S.attesterDemo.slice(0, 4)}.json`;
    link.click();
    URL.revokeObjectURL(url);
    log("시연용 증명자 키 파일을 내려받았어요. 증명자 담당자에게 넘기고 이 컴퓨터에서는 지우세요.");
  });
}

async function boot() {
  wire();
  $("inRpc").value = S.rpc || DEFAULT_RPC;
  if (S.B) $("inB").value = S.B;
  if (S.outer) $("inOuter").value = S.outer;
  if (S.council) $("inCouncil").value = S.council;
  render();
  await setRpc(S.rpc || DEFAULT_RPC);
  if (!conn) return;
  await loadCouncilInfo().catch(() => {});
  // 이미 이 사이트를 믿는 지갑이면 팝업 없이 다시 붙는다
  provider = findProvider();
  if (provider) {
    try {
      const r = await provider.connect({ onlyIfTrusted: true });
      if (r?.publicKey || provider.publicKey) { await connect(); }
    } catch {}
  }
  if (S.outer) await planInstall();
  if (S.index) await refreshVotes();
  if (S.installed && S.outer) await showResult().catch(() => {});
  render();
}

if (document.readyState === "complete") boot();
else window.addEventListener("load", boot);
setInterval(() => { if (S.index && !S.installed && !busy) refreshVotes(); }, 8000);
