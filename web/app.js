import { loadKova, diagnose, scoreInput, ruleMasks, sampleMultisigData, key32, KOVA_GUARD_DEFAULT, KNOWN_GUARDS, guardLabel, applyIncidentControl, reconcileInvoice, customerPolicy, reviewPaymentMonth, matchScheduledPayment, matchRotation, rotationRegistration } from "./kova.js";

// `kova web` relays RPC reads at /rpc (public RPCs refuse browser-origin requests)
const LOCAL_RELAY = new URL("rpc", location.href).href;

// ---------- helpers ----------
const $ = (id) => document.getElementById(id);

const nav = $("navigation");
const sectionObserver = new IntersectionObserver((entries) => {
  for (const entry of entries) {
    if (!entry.isIntersecting) continue;
    for (const link of nav.querySelectorAll("a")) {
      if (link.hash === "#" + entry.target.id) link.setAttribute("aria-current", "location");
      else link.removeAttribute("aria-current");
    }
  }
}, { rootMargin: "-64px 0px -65% 0px" });
document.querySelectorAll("main > section").forEach((section) => sectionObserver.observe(section));

const h = (tag, attrs = {}, ...kids) => {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (v == null || v === false) continue;
    if (k === "class") e.className = v;
    else if (k === "text") e.textContent = String(v).replace(/[·—]/g, ", ");
    else if (k.startsWith("on")) e.addEventListener(k.slice(2), v);
    else e.setAttribute(k, v);
  }
  for (const k of kids.flat()) if (k != null && k !== false) e.append(k);
  return e;
};
const NS = "http://www.w3.org/2000/svg";
const icon = (id, size = 15, color) => {
  const s = document.createElementNS(NS, "svg");
  s.setAttribute("width", size); s.setAttribute("height", size); s.setAttribute("aria-hidden", "true");
  if (color) s.style.color = color;
  const u = document.createElementNS(NS, "use");
  u.setAttribute("href", "#" + id);
  s.append(u);
  return s;
};
const short = (s) => (s.length > 12 ? s.slice(0, 4) + "…" + s.slice(-4) : s);
const perms = (m) => [m & 1 && "제안", m & 2 && "투표", m & 4 && "실행"].filter(Boolean).join(", ") || "-";
const SEV = { critical: "치명", high: "높음", medium: "중간", info: "정보" };
const SEV_ORDER = ["critical", "high", "medium", "info"];

let toastTimer;
function toast(msg) {
  const t = $("toast");
  t.textContent = msg;
  t.classList.add("on");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => t.classList.remove("on"), 1400);
}
async function copy(text) {
  try { await navigator.clipboard.writeText(text); toast("복사했어요"); }
  catch { toast("복사하지 못했어요"); }
}
function addressLabel(a, { full = false, cluster } = {}) {
  const btn = h("button", { type: "button", "aria-label": "주소 복사", title: "복사", onclick: () => copy(a) }, icon("i-copy", 13));
  const link = cluster
    ? h("a", { href: "https://explorer.solana.com/address/" + a + "?cluster=" + cluster, target: "_blank", rel: "noopener noreferrer", "aria-label": "탐색기에서 열기", title: "Solana 탐색기에서 열기" }, icon("i-ext", 13))
    : null;
  return h("span", { class: "addr" }, h("span", { class: "t", title: a, text: full ? a : short(a) }), btn, link);
}

// ---------- engine ----------
let kova;
let engineLoad;
function loadEngine() {
  engineLoad ??= (async () => {
    const res = await fetch("kova.wasm");
    if (!res.ok) throw new Error("HTTP " + res.status);
    kova = await loadKova(await res.arrayBuffer());
    renderRules();
  })().catch(() => {
    engineLoad = null;
    kova = null;
    hint("규칙 엔진을 불러오지 못했습니다. 진단이나 가상 예시를 다시 선택하세요.", "err");
  });
  return engineLoad;
}
loadEngine();

function hint(msg, kind = "") {
  const el = $("hint");
  el.textContent = msg;
  el.className = "hint" + (kind ? " " + kind : "");
  $("field").classList.toggle("bad", kind === "err");
}

function incidentName(name) {
  return name.includes("Binance") ? "바이낸스형 지급 (솔라나로 옮긴 재현, 증명 누락으로 막힘)" : name;
}

function renderRules() {
  const rules = kova.rules();
  const tb = $("rules-t").tBodies[0];
  tb.replaceChildren(...rules.map((r) => h("tr", {},
    h("td", { text: r.id }),
    h("td", {}, h("span", { class: "sev s-" + r.severity, text: SEV[r.severity] })),
    h("td", { text: r.technique }),
    h("td", { class: "incident-name", text: incidentName(r.incidents) }),
    h("td", { text: r.closed_by }))));
}

// ---------- input ----------
function validate(v) {
  if (!v) return "멀티시그 주소를 넣어 주세요";
  if (/[^1-9A-HJ-NP-Za-km-z]/.test(v)) return "Solana 주소에 쓰지 않는 문자가 있어요 (0, O, I, l 또는 공백)";
  if (v.length < 32 || v.length > 44) return `주소 길이가 맞지 않아요 (${v.length}자, 보통 32–44자)`;
  try { key32(v); } catch { return "Solana 주소 형식이 아니에요 (32바이트로 풀리지 않음)"; }
  return null;
}
const DEVNET = "https://api.devnet.solana.com";
const DEMO_ACCOUNT = "2xCvPptV5oHXCUEPerHeHfY669b34k2hjwGeNRaRwoUp";
const DEMO_GUARD = "AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ";
const networks = new Map([
  [DEVNET, "devnet"],
  ["https://api.mainnet-beta.solana.com", "mainnet-beta"],
  ["https://api.testnet.solana.com", "testnet"],
]);

function lookupTarget() {
  const rpc = $("rpc").value.trim();
  const cluster = networks.get(rpc.replace(/\/$/, ""));
  const source = cluster || (rpc ? "사용자 지정 RPC" : "CLI 중계 (기본 mainnet-beta)");
  return { rpc, cluster, source, guardProgram: $("guard-program").value.trim() };
}

function updateTarget() {
  const { source, guardProgram } = lookupTarget();
  $("target").textContent = "조회 네트워크 " + source + " / 가드 " + (guardProgram ? short(guardProgram) : "자동 찾기 (" + KNOWN_GUARDS.map((g) => short(g.id)).join(", ") + ")");
  $("target").title = guardProgram || KNOWN_GUARDS.map((g) => g.id + " " + g.label).join("\n");
}

$("guard-program").value = "";
$("guard-program").placeholder = "비우면 " + KNOWN_GUARDS.map((g) => short(g.id) + " " + g.label.split(",")[0]).join(", ") + " 순서로 찾음";
$("devnet-note").textContent = "테스트넷 예시  " + short(DEMO_ACCOUNT) + " / devnet / 가드 " + short(DEMO_GUARD);
$("devnet-note").title = DEMO_ACCOUNT + " / devnet / " + DEMO_GUARD;
updateTarget();
$("devnet").addEventListener("click", () => {
  $("addr").value = DEMO_ACCOUNT;
  $("guard-program").value = "";
  $("vault-indexes").value = "0";
  $("rpc").value = DEVNET;
  $("advanced").open = false;
  $("form").requestSubmit();
});

function showInstallGuide() {
  $("install-guide").hidden = false;
  $("install-guide").focus();
}
$("install").addEventListener("click", showInstallGuide);
document.querySelector('a[href="#install-guide"]').addEventListener("click", showInstallGuide);
if (location.hash === "#install-guide") showInstallGuide();

let diagnosisRun = 0;
let pendingLookup;
function resetDiagnosis() {
  updateTarget();
  $("scope-delays").textContent = "";
  ++diagnosisRun;
  pendingLookup?.abort();
  pendingLookup = null;
  $("cancel-diagnosis").hidden = true;
  $("go").disabled = false;
  $("result").hidden = true;
  hint("");
}
$("addr").addEventListener("input", resetDiagnosis);
$("rpc").addEventListener("input", resetDiagnosis);
$("guard-program").addEventListener("input", resetDiagnosis);
$("vault-indexes").addEventListener("input", resetDiagnosis);
$("cancel-diagnosis").addEventListener("click", () => {
  resetDiagnosis();
  hint("진단을 중단했습니다.");
  $("go").focus();
});
$("paste").addEventListener("click", async () => {
  try { $("addr").value = (await navigator.clipboard.readText()).trim(); resetDiagnosis(); $("addr").focus(); }
  catch { hint("클립보드를 읽을 수 없어요. 직접 붙여넣어 주세요", "err"); }
});

$("form").addEventListener("submit", async (e) => {
  e.preventDefault();
  const v = $("addr").value.trim();
  resetDiagnosis();
  const run = diagnosisRun;
  const bad = validate(v);
  if (bad) { hint(bad, "err"); return; }
  const target = lookupTarget();
  if (target.guardProgram && validate(target.guardProgram)) {
    $("advanced").open = true;
    hint("가드 프로그램 ID를 확인하세요. 32바이트의 Solana 주소가 필요합니다.", "err");
    $("guard-program").focus();
    return;
  }
  const parts = $("vault-indexes").value.split(",").map((s) => s.trim());
  if (parts.some((s) => !/^\d{1,3}$/.test(s) || Number(s) > 255)) {
    $("vault-indexes").closest("details").open = true;
    hint("금고 번호를 확인하세요. 0부터 255까지의 정수를 쉼표로 구분합니다.", "err");
    $("vault-indexes").focus();
    return;
  }
  await loadEngine();
  if (!kova || run !== diagnosisRun) return;
  const go = $("go");
  go.disabled = true;
  pendingLookup = new AbortController();
  $("cancel-diagnosis").hidden = false;
  $("result").hidden = true;
  try {
    const d = await diagnose(kova, target.rpc || LOCAL_RELAY, v, {
      guardProgram: target.guardProgram, vaults: parts.map(Number), signal: pendingLookup.signal,
      progress: (m) => { if (run === diagnosisRun) hint(m + "…", "busy"); } });
    if (run !== diagnosisRun) return;
    Object.assign(d, { ...target, guardProgram: d.guardProgram });
    hint("");
    renderResult(d);
  } catch (err) {
    if (run === diagnosisRun) hint(err.message, "err");
  } finally {
    if (run === diagnosisRun) {
      go.disabled = false;
      pendingLookup = null;
      $("cancel-diagnosis").hidden = true;
    }
  }
});

$("sample").addEventListener("click", async () => {
  resetDiagnosis();
  const run = diagnosisRun;
  await loadEngine();
  if (!kova || run !== diagnosisRun) return;
  // This fictional address is used only to derive the sample signer, never for RPC.
  const guardSigner = kova.pda(KOVA_GUARD_DEFAULT, [new TextEncoder().encode("signer"), new Uint8Array(32)]);
  const coverage = [
    ["가드", "checked", "멤버 중 KOVA 가드 없음"],
    ["spending limit", "checked", "0개"],
    ["stake 권한", "checked", "단일 키 withdrawer 2개"],
    ["업그레이드 권한", "checked", "관련 프로그램 0개"],
    ["토큰 위임", "checked", "금고 토큰 계정 0개"],
    ["durable nonce", "unchecked", "System 프로그램 전체 조회가 필요해 공개 RPC로는 찾을 수 없습니다"],
    ["프로토콜 admin", "unchecked", "프로토콜마다 관리자 위치가 달라 규칙만으로는 찾을 수 없습니다"],
    ["핫월렛 출금 증명", "na", "멀티시그 입력에는 해당 없음"],
  ];
  const result = kova.score(scoreInput({ msData: sampleMultisigData(kova), stakeSingleKey: 2,
    install: { guardSeen: "not_member", spendingLimitLookup: "checked", guardSigner }, masks: ruleMasks(kova.rules(), coverage) }));
  if (!result.ok) { hint(result.error, "err"); return; }
  hint("");
  renderResult({
    sample: true, source: "가상 설정 (네트워크 연결 없음)", guardSigner, guardProgram: KOVA_GUARD_DEFAULT,
    address: null,
    result,
    guardStatus: "not_member", guardInstalled: false,
    vaults: [],
    programs: [],
    coverage,
  });
});

// ---------- result ----------
// Score v2 (12-13): the numbers and rows come from kova_rules::scorer (wasm).
// This file only lays them out. docs/research/19-score-system-2026-12-13.md
const RULE_LABEL = {
  "S-CTRL": "설정 변경 권한 키",
  "S-SPEND": "지출 한도",
  "S-TL0": "승인 후 대기",
  "S-NOGUARD": "실행 직전 검사",
  "S-NONCE-EXT": "외부가 만든 멤버 nonce",
  "S-NONCE-MEM": "멤버 키 nonce",
  "S-STAKE-KEY": "stake 출금 권한",
  "S-ADMIN-KEY": "프로토콜 관리자 키",
  "S-UPG-KEY": "프로그램 업그레이드 권한",
  "S-HOT-NOPROOF": "대량 출금 증명",
  "S-TOKEN-DELEGATE": "토큰 위임",
  "S-TOKEN-CLOSE": "토큰 계정 close 권한",
  "S-LOW-TH": "승인 정족수",
};
const STATE_GROUPS = [
  ["deducted", "깎인 항목", "점수에서 뺀 규칙입니다. 체인에서 읽은 값과 위험한 이유입니다."],
  ["passed", "통과한 항목", "체인에서 확인한 값입니다."],
  ["mitigated", "가드가 막는 항목", "설치된 가드가 실행 직전에 막으므로 감점하지 않습니다."],
  ["unverified", "확인하지 못한 항목", "안전으로 치지 않습니다. 점수에 넣지 않고 최저 점수에 반영합니다."],
];

function queueRow(id, title, status, ...content) {
  return h("details", { class: "queue", id },
    h("summary", {}, h("b", { text: title }), h("span", {}, status)), ...content);
}

function installationRow(d) {
  const { multisig: ms, install_check: state, install_reasons: reasons } = d.result;
  const guard = ms.members.find((m) => m.key === d.guardSigner);
  const customers = ms.members.filter((m) => m !== guard);
  const voters = customers.filter((m) => m.mask & 2).length;
  const executors = customers.filter((m) => m.mask & 4).length;
  const checks = [
    ["가드만 실행", Boolean(guard?.mask & 4) && !executors,
      guard ? `가드 권한 ${perms(guard.mask)}, 다른 실행 멤버 ${executors}명` : `가드 멤버 없음, 실행 멤버 ${executors}명`,
      "가드만 실행 권한을 가지고 다른 멤버에게는 실행 권한이 없어야 합니다."],
    ["가드 표 필수", voters < ms.threshold,
      `가드 외 투표 멤버 ${voters}명, 정족수 ${ms.threshold}`,
      "가드 외 멤버의 표만으로 정족수를 채울 수 있습니다. 승인에 가드 표가 필요해야 합니다."],
    ["투표로만 설정 변경", ms.autonomous,
      ms.autonomous ? "설정 변경 권한 키 없음" : "설정 변경 권한 키 " + short(ms.config_authority),
      "설정 변경 권한을 가진 별도 키가 있습니다."],
    ["안건 번호 0", ms.transaction_index === 0, "안건 번호 " + ms.transaction_index,
      d.guardInstalled ? "설치할 때만 필요한 조건입니다. 설치 뒤에는 안건 번호가 늘어납니다." :
        "이미 안건이 있는 멀티시그에는 설치할 수 없습니다. 새 멀티시그가 필요합니다."],
    ["승인 후 대기 0초", ms.time_lock === 0, "승인 후 대기 " + ms.time_lock + "초",
      "가드를 설치할 멀티시그의 승인 후 대기는 0초여야 합니다. 실행 전 대기는 가드가 맡습니다."],
  ];
  const met = checks.filter(([, ok]) => ok).length;
  const label = { ready: "설치 가능", installed: "설치 확인", blocked: "조건 미충족", unknown: "판정 미확인" }[state];
  const extra = [];
  if (guard && (!(guard.mask & 2) || (guard.mask & 1))) extra.push("가드는 투표할 수 있고 안건을 제안할 수 없어야 합니다.");
  for (const reason of reasons) {
    if (reason.code === "no_customer") extra.push("가드 외에 투표할 멤버가 필요합니다.");
    if (reason.code === "critical") extra.push("점수에서 치명 항목을 먼저 해결하세요.");
    if (reason.code === "spending_limit_unknown") extra.push("지출 한도를 읽지 못했습니다. 다시 조회하세요.");
    if (reason.code === "guard_unknown") extra.push("이 프로그램의 설치 상태를 확인할 수 없습니다.");
  }
  const status = [h("span", { text: label + ", 조건 " + met + "/5" }),
    d.guardInstalled && met < 5 ? h("span", { text: "설치 후 안건 번호가 늘어난 것은 정상입니다" }) : null];
  return queueRow("conditions", "가드 설치 조건", status,
    h("ul", { class: "checks" }, checks.map(([name, ok, value, why]) =>
      h("li", {},
        h("span", { class: "chip " + (ok ? "ok" : "no"), text: ok ? "충족" : "미충족" }),
        h("b", { text: name }),
        h("span", { class: "val", text: value }),
        !ok && h("p", { text: why })))),
    extra.map((text) => h("p", { class: "callout", text })));
}

function watchRow(d) {
  // Keep private endpoints and arbitrary shell characters out of the clipboard.
  const endpoint = d.cluster ? d.rpc : "<RPC URL>";
  const command = "kova watch " + (d.address || "<멀티시그 주소>") + " --guard-program " + d.guardProgram +
    " --rpc " + endpoint + " --follow --webhook <https 주소>";
  return queueRow("watch", "감시 알림", "CLI 명령 복사, 웹에서는 꺼져 있음",
    h("p", { text: "30초마다 다시 읽고 바뀐 때만 알립니다. 서명하거나 거래를 보내지 않습니다." }),
    h("div", { class: "watch-command" }, h("code", { text: command }),
      h("button", { type: "button", class: "btn", text: "명령 복사", onclick: () => copy(command) })),
    h("p", { text: "꺾쇠로 표시한 부분을 실제 값으로 바꾸고 터미널에서 실행하세요. 감시는 명령을 실행하는 동안 동작합니다." }));
}

// 12-13: which guard program was read and how it was chosen (same wording as `kova score`)
function guardProgramText(d, suffixOnly = false) {
  if (d.guardAuto && !d.guardFound) {
    const t = "알려진 가드 둘(" + KNOWN_GUARDS.map((g) => short(g.id)).join(", ") + ")을 확인했고 멤버에 없음";
    return suffixOnly ? "(" + t + ")" : "가드 " + t;
  }
  const tag = "(" + guardLabel(d.guardProgram) + (d.sample ? "" : d.guardAuto ? ", 자동 확인" : ", 직접 지정") + ")";
  return suffixOnly ? tag : "가드 " + short(d.guardProgram) + " " + tag;
}

function reportHeader(d) {
  const older = d.layout && d.layout !== "레이아웃 3";
  const unknown = d.guardStatus === "unknown";
  let status = "이 금고에 KOVA 가드가 없습니다";
  let action = "설치 조건 보기";
  let destination = "conditions";
  let tone = "no";
  if (d.guardInstalled) {
    status = "KOVA 가드 설치됨";
    action = "감시 명령 보기";
    destination = "watch";
    tone = "ok";
  } else if (older) {
    status = "이전 버전 가드입니다. 보호 범위를 확인할 수 없습니다";
    action = "설정 상세 보기";
    destination = "details";
    tone = "warn";
  } else if (unknown) {
    status = "가드 설정을 읽지 못했습니다";
    action = "다시 조회";
    tone = "warn";
  }
  function next() {
    if (unknown && !older) {
      $("form").requestSubmit();
      $("addr").focus();
      return;
    }
    const section = $(destination);
    if (section instanceof HTMLDetailsElement) section.open = true;
    section.querySelector("summary, a")?.focus({ preventScroll: true });
    section.scrollIntoView({ block: "start" });
  }
  return h("div", { class: "report-head" },
    h("div", {},
      h("p", { class: "eyebrow", text: d.sample ? "가상 예시" : "진단 결과" }),
      h("h2", { tabindex: "-1", text: d.sample ? "예시 멀티시그" : "멀티시그 " + short(d.address), title: d.address || "" }),
      h("div", { class: "target" }, h("span", { text: d.source }),
        h("span", { title: d.guardProgram, text: guardProgramText(d) })),
      h("strong", { class: "gstate st-" + tone }, icon(d.guardInstalled ? "i-ok" : "i-warn", 18), status)),
    h("button", { type: "button", class: "btn", text: action, onclick: next }));
}

// Turn a raw RPC error into one plain line; the raw text stays in the details below.
function unreadReason(raw) {
  if (/secondary ind|unavailable for key/i.test(raw)) return "이 RPC가 토큰 계정 목록 조회를 지원하지 않습니다. 전용 RPC로 다시 조회하면 확인됩니다.";
  if (/429|too many/i.test(raw)) return "RPC 요청 한도에 걸렸습니다. 잠시 뒤 다시 조회하세요.";
  return "조회 실패: " + (raw.length > 90 ? raw.slice(0, 90) + "…" : raw);
}

// seconds (BigInt from the config account) as a short Korean duration
function dur(sec) {
  const s = Number(sec);
  if (s >= 86400 && s % 86400 === 0) return s / 86400 + "일";
  if (s >= 3600 && s % 3600 === 0) return s / 3600 + "시간";
  if (s >= 60 && s % 60 === 0) return s / 60 + "분";
  return s + "초";
}

function scoreCard(d) {
  const r = d.result;
  const rows = r.checks;
  const count = (s) => rows.filter((c) => c.state === s).length;
  const unread = rows.filter((c) => c.state === "unverified");
  const noteFor = (input) => d.coverage.find(([item]) => item === input);

  const top = h("div", { class: "sc-top" },
    h("div", { class: "sc-num" },
      h("p", { class: "sc-label", text: d.sample ? "가상 예시 점수" : "금고 설정 점수" }),
      // 12-13: number only. A~F grade letters are not shown (they clash with the deck's "1~5등급" protection levels)
      h("div", { class: "sc-big" }, h("strong", { text: String(r.score) }), h("span", { text: "/100" }))),
    h("div", { class: "sc-side" },
      h("ul", { class: "sc-stats" },
        [["감점", count("deducted")], ["통과", count("passed")], ["가드가 막음", count("mitigated")], ["확인 못 함", count("unverified")]]
          .map(([k, n]) => h("li", {}, h("b", { text: String(n) }), h("span", { text: k })))),
      h("p", { class: "sc-rule", text: "100점에서 규칙마다 한 번 뺍니다(치명 40, 높음 20, 중간 10). 치명이 하나라도 있으면 39점이 상한입니다." }),
      r.capped ? h("p", { class: "sc-flag", text: "치명 항목이 있어 39점으로 낮췄습니다. 가드 설치도 이 항목을 고친 뒤에 할 수 있습니다." }) : null,
      r.partial ? h("p", { class: "sc-flag" },
        h("span", { class: "badge", text: "부분 조회" }),
        `확인하지 못한 규칙 ${unread.length}개가 모두 걸리면 ${r.score_floor}점입니다.`) : null,
      d.guardStatus === "unknown" ? h("p", { class: "sc-flag", text: "가드를 확인하지 못해 가드 없음으로 계산했습니다. 설치돼 있으면 실제 점수는 더 높습니다." }) : null,
      // 12-13: which guard modules are on and whether an exit is requested (same line as `kova score`)
      r.guard_line ? h("p", { class: "sc-flag", text: r.guard_line + "." }) : null));

  const item = (c) => {
    const why = c.state === "deducted" ? c.why : null;
    let value = c.value;
    if (c.state === "unverified") {
      const cov = noteFor(c.input);
      value = !cov ? "조회하지 못했습니다" : cov[1] !== "failed" ? cov[2] : unreadReason(cov[2]);
    }
    const rule = r.findings.find((f) => f.rule === c.rule);
    return h("li", { class: "ev ev-" + c.state },
      h("div", { class: "ev-h" },
        icon({ deducted: "i-x", passed: "i-ok", mitigated: "i-shield", unverified: "i-dash" }[c.state], 16),
        h("b", { text: RULE_LABEL[c.rule] || c.technique }),
        h("span", { class: "ev-sev", text: SEV[c.severity] }),
        c.state === "deducted" ? h("span", { class: "ev-pts", text: "−" + c.deduction + "점" }) :
          c.state === "unverified" ? h("span", { class: "ev-pts muted-pts", text: "최대 −" + c.weight + "점" }) : null),
      h("p", { class: "ev-val", text: value }),
      why ? h("p", { class: "ev-why", text: why }) : null,
      rule ? h("details", { class: "ev-more" }, h("summary", { text: "관련 사건과 막는 법" }),
        h("p", { text: "사건: " + incidentName(rule.incidents) }),
        h("p", { text: "막는 법: " + rule.closed_by }),
        h("p", { class: "mono", text: "규칙 " + c.rule })) : null);
  };
  const groups = STATE_GROUPS.filter(([s]) => count(s)).map(([s, title, sub]) =>
    h("section", { class: "ev-group" },
      h("div", { class: "ev-gh" }, h("h3", {}, title, h("span", { text: String(count(s)) })), h("p", { text: sub })),
      h("ul", {}, rows.filter((c) => c.state === s).map(item))));
  const na = rows.filter((c) => c.state === "not_applicable");
  if (na.length) groups.push(h("p", { class: "ev-na", text: "해당 없음: " + na.map((c) => RULE_LABEL[c.rule] || c.rule).join(", ") + " (멀티시그 입력에는 적용하지 않음)" }));

  return h("article", { class: "scorecard", id: "score", "aria-label": "설정 점수와 근거" }, top, h("div", { class: "ev-list" }, groups));
}

function renderResult(d) {
  const r = d.result, ms = r.multisig;
  const addr = (key, options) => addressLabel(key, { ...options, cluster: d.cluster });
  const checked = (name) => d.coverage.some(([item, state]) => item === name && state === "checked");
  const guardNote = d.coverage.find(([name]) => name === "가드")?.[2];

  // details (collapsed): everything read, including internal format names
  const balanceText = (v) => {
    if (v.solStatus === "no_account") return "0 SOL (계정 없음)";
    if (v.solStatus !== "checked" || !Number.isFinite(v.sol)) return "미확인";
    return v.sol.toLocaleString("ko-KR", { maximumFractionDigits: 9 }) + " SOL";
  };
  const kvRows = [
    ["멀티시그", d.address ? addr(d.address, { full: true }) : h("span", { text: "가상 설정" })],
    ["승인 정족수", h("span", { text: `투표 멤버 ${ms.voters}명 중 ${ms.threshold}명 (전체 멤버 ${ms.members.length}명)` })],
    ["승인 후 대기", h("span", { class: "mono", text: `${ms.time_lock}초` })],
    ["설정 변경 권한", ms.autonomous ? h("span", { text: "멀티시그 투표로만 (autonomous)" }) : h("span", {}, h("span", { text: "단독 변경 가능 " }), addr(ms.config_authority))],
    ["가드", d.guardInstalled ? h("span", { text: "KOVA 가드 설치됨" }) : h("span", { text: checked("가드") ? guardNote : guardNote || "미확인" })],
    ["조회한 가드 프로그램", h("span", {}, addr(d.guardProgram, { full: true }), h("span", { text: " " + guardProgramText(d, true) }))],
    ["안건 번호", h("span", { class: "mono", text: String(ms.transaction_index) })],
  ];
  if (d.layout) kvRows.push(["가드 설정 형식", h("span", { text: d.layout + (d.guardInstalled ? ", 지급 기록 장부 확인" : "") })]);
  if (d.delays) kvRows.push(["가드 대기", h("span", { text: `정책 지연 ${dur(d.delays.policy)}, 탈출 대기 ${dur(d.delays.exit)}` })]);
  if (d.guardKeys) {
    const keyRow = (k, member) => h("span", {}, addr(k, { full: true }), h("span", { class: "tag", text: member ? "이 멀티시그 멤버" : "멤버 아님" }));
    kvRows.push(["정책 권한자", keyRow(d.guardKeys.policyAuthority, d.guardKeys.policyAuthorityIsMember)]);
    kvRows.push(["증명자", keyRow(d.guardKeys.attester, d.guardKeys.attesterIsMember)]);
    const attester = d.guardKeys.attester;
    const separation = attester === d.guardKeys.policyAuthority ? "증명자와 정책 권한자가 같은 키입니다." :
      d.guardKeys.attesterIsMember ? "멀티시그 멤버 키가 지급 증명도 맡습니다." : "멤버 및 정책 권한자와 다른 키입니다. 운영 담당자가 독립되어 있는지 확인하세요.";
    kvRows.push(["증명 역할 분리", h("span", { text: separation })]);
    kvRows.push(["", h("span", { text: "설치할 때 정한 두 키와 비교하세요. 주소가 다르면 이 멀티시그의 사용을 중단하고 설치 설정을 확인하세요." })]);
  }
  if (d.guardInstalled && !d.guardKeys) kvRows.push(["가드 권한자", h("span", { text: "정책 권한자와 증명자 미확인" })]);
  if (d.vaults.length) kvRows.push(["조회한 금고", h("span", { class: "mono", text: d.vaults.map((v) => "#" + v.index + " " + balanceText(v)).join(", ") })]);
  const summary = h("div", { class: "card" },
    h("div", { class: "card-h" }, h("h3", { text: "설정 요약" }), h("span", { class: "pill", text: d.sample ? "가상 예시" : d.source })),
    h("div", { class: "card-b", style: "padding-top:4px;padding-bottom:4px" }, h("div", { class: "kv" }, kvRows.flatMap(([k, v]) => [h("div", { class: "k", text: k }), h("div", {}, v)]))));

  const members = h("div", { class: "card" },
    h("div", { class: "card-h" }, h("h3", { text: "멤버" }), h("span", { class: "pill", text: `${ms.members.length}명` })),
    h("div", { class: "scroll-x" }, h("table", { class: "tbl" },
      h("thead", {}, h("tr", {}, h("th", { text: "주소" }), h("th", { text: "권한" }), h("th", { text: "종류" }))),
      h("tbody", {}, ms.members.map((m) => h("tr", {},
        h("td", {}, d.sample ? h("span", { class: "addr" }, h("span", { class: "t", text: short(m.key) })) : addr(m.key)),
        h("td", { text: perms(m.mask) + (m.key === d.guardSigner ? " (가드)" : "") }),
        h("td", {}, h("span", { class: "tag", text: m.single_key ? "단일 키" : "PDA" }))))))),
    d.vaults.length || d.programs.length
      ? h("div", { style: "border-top:1px solid var(--line)" },
          h("div", { class: "card-h", style: "border-bottom:1px solid var(--line)" }, h("h3", { text: "금고와 연결 계정" })),
          h("div", { class: "scroll-x" }, h("table", { class: "tbl" }, h("tbody", {},
            d.vaults.map((v) => h("tr", {}, h("td", {}, h("span", { class: "tag", text: "금고 #" + v.index })), h("td", {}, addr(v.key)), h("td", { class: "r mono", text: balanceText(v) }))),
            d.programs.map((p) => h("tr", {}, h("td", {}, h("span", { class: "tag", text: "프로그램" })), h("td", {}, addr(p.program || p.programdata)), h("td", { class: "r" }, h("span", { class: "tag", text: "업그레이드 권한, " + (p.single ? "단일 키" : "금고") }))))))))
      : null);

  const groups = [
    ["checked", "확인함", "i-ok"],
    ["failed", "조회 실패", "i-x"],
    ["unchecked", "못 봄", "i-dash"],
    ["na", "해당 없음", "i-na"],
  ];
  const coverage = h("div", { class: "card" },
    h("div", { class: "card-h" }, h("h3", { text: d.sample ? "가상 예시의 확인 범위" : "확인 범위" }), h("span", { class: "pill", text: "확인 못 한 항목은 안전으로 치지 않음" })),
    groups.filter(([k]) => d.coverage.some((c) => c[1] === k)).map(([k, name, ic]) => {
      const items = d.coverage.filter((c) => c[1] === k);
      return h("div", { class: "cov-group" },
        h("h4", {}, name, h("span", { class: "mono", text: String(items.length) })),
        items.map(([item, , note]) => h("div", { class: "cov-item" }, icon(ic, 15), h("div", {}, h("div", { text: item }), h("div", { class: "n", text: note })))));
    }));

  const body = $("result-body");
  const header = reportHeader(d);
  const details = queueRow("details", "설정 상세", "멤버, 금고, 확인 범위, 가드 설정",
    h("div", { class: "res-top" }, summary, coverage), h("div", { class: "res-grid" }, members));
  body.replaceChildren(header, scoreCard(d), installationRow(d), details, watchRow(d),
    h("p", { class: "report-note" }, "안건 목록은 CLI ", h("code", { text: "kova watch" }), "로 확인합니다. 같은 점수는 CLI ", h("code", { text: "kova score" }), "로도 볼 수 있습니다."));
  $("scope-delays").textContent = d.delays ?
    "조회한 금고의 정책 지연은 " + dur(d.delays.policy) + ", 탈출 대기는 " + dur(d.delays.exit) + "입니다." : "";
  $("result").classList.toggle("sample", Boolean(d.sample));
  $("result").hidden = false;
  header.querySelector("h2").focus({ preventScroll: true });
  $("result").scrollIntoView({ behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth", block: "start" });
}

// Selected transactions from the 2026-12-05 development-mode devnet reports (build D).
const SCENES = [
  {
    number: 1, title: "정상 지급", status: "통과",
    summary: "수신 주소에 0.05 SOL이 입금됐습니다.",
    steps: [
      ["고객이 지급 승인", 45106, "2FNUiZXtuEDcCe5FZ6exK8S6Jyptr1XPzEUNGJdXGdzXF7MpA6q8F4zM5GWRydT1GcEyG9ZQUULrb7Ah6J4LSwCu"],
      ["가드 검토 통과", 41517, "2CbuyNkLFTefMHU7RMocP6RivqkXtphHhNjwQZAhgfZy98zGDaX2VsJChNsnXFxBKVEroUxQpHGmsdYtiV8ZPVbU"],
      ["가드 실행 통과", 73650, "591mbKsH11NU2xzWDHGuuAiRWesbdvhNeq76mKRwmYp7Y2tiRqDxUHPtirtUqJfcKQRhPYoZp3ma1a3U53oDePEt"]
    ],
  },
  {
    number: 2, title: "Kiln형 권한 변경", status: "막힘",
    summary: "고객이 승인한 stake 출금 권한 변경 안건이 검토에서 부결됐습니다.",
    steps: [
      ["고객이 안건 승인", 50017, "2J1s4RfeSE7NEZ486L6U3X86y6PH7qB2Uit1CcEsdYgN6XmHhftUbEmxknG8o2u8fS1scR1GJjvjhXwbgTHPHCxc"],
      ["가드 검토에서 반대", 41194, "3VjpPaFs9qeaYL4UAwp81KoYAqMJDCMsAZjgTbgTesS9csoY32P8QSUsg9T6nMCjHceipTu9bS76kkRRftVAzo4p"]
    ],
  },
  {
    number: 3, title: "금고 소유권 변경", status: "막힘",
    summary: "금고 소유권을 바꾸는 안건이 검토에서 부결됐습니다.",
    steps: [
      ["고객이 안건 승인", 43881, "2VHFSSbWzHhyws1EhJxaRvgkMNVwK89ch6c6oiySZAP5Y9kgW9k4x8PwNrbQ1x4xmeBEro9T6o9aFZ1ZTf35GSrQ"],
      ["가드 검토에서 반대", 48585, "3byyMkAPjGjx13KWepNa2xnrx6URbbzDMrvdtbTYZ3gBu9MrqMMLWu5LCmtzhRXSUgKnn7S5j81c33a3MaoZ2MmY"]
    ],
  },
  {
    number: 4, title: "Drift형 사전 승인", status: "막힘",
    summary: "미리 서명한 승인 표는 접수됐지만 업그레이드 권한 변경은 부결됐습니다.",
    steps: [
      ["사전 승인 표 접수", 8364, "4v1AJRA4HtcpMDpxEarzx6Yv5AoMSTGhozmm74MLJPwnv1tANSuw63dTfzTh8SRrtYSKGBbxan1865sk7kGkGSdp"],
      ["가드 검토에서 반대", 38178, "AwhjNgMWGRayjEbNELz7LxrV6JcQ6rig8uiqopTG4znwRE1H5o5WL9Q16FoP6dii2gB2LrPWgQ5QCbPfBFgtguP"]
    ],
  },
  {
    number: 5, title: "실행 멤버 추가", status: "막힘",
    summary: "실행 권한을 가진 멤버를 추가하는 안건이 부결됐습니다.",
    steps: [
      ["고객이 설정 안건 승인", 39678, "5mUCffU7dUHSfJhCtNHP46Gqc2B2ULvXGyCJv56sM6g8NM8jLB4M7q52TZaAQEXNf5bdsuq9nMU98wSS7bdxW4tM"],
      ["가드 검토에서 반대", 37684, "333RGkzkkTas2Azhbjg2wGBARcE3pJGCVXxwW8KRbmbXrGv97HaqSjrnJy7GprNRQuuFsQAXYrtFhPJJRerhjDZp"]
    ],
  },
  {
    number: 6, title: "바이낸스형 지급 (솔라나로 옮긴 재현)", status: "막힘",
    summary: "새 주소로 보내는 0.3 SOL 지급이 증명 없이 실행될 때 막혔습니다. 실행 로그에 reason 9가 남았고, 금고 잔액은 실행 전후 모두 0.950 SOL이었습니다.",
    reason: 9,
    steps: [
      ["고객이 지급 승인", 46606, "5V8z1qrXbyEsvkYrsYP3qStHighBBjMLKK8hQsX5JmP7AbFWWapjpDvWcL67m3zJkZNFgQhZE9YheosCU7StRmQD"],
      ["가드 검토 통과", 40017, "5Cwf5cWCQoZKFkLbwDQi9JAPxBGGvXxEa59SSkxjx8dKqd7Jf6QzaqXULmNpU1PnQdiNPfAbdrsprvPLSpUJNP39"],
      ["증명 누락으로 실행 차단", 38896, "4tHJfLGnMsE93t7eedKAtYxv9TdXhHM7yeuXqwccPntsP3zT87XLCHTPMCZh93gUpmhYvTXzHXZdrG9Mj4Eh887r"]
    ],
  },
  {
    number: 7, title: "가드를 거치지 않은 실행", status: "막힘",
    summary: "고객 멤버의 직접 실행을 Squads가 거부했습니다.",
    steps: [
      ["Squads 실행 권한 검사에서 거부", 15961, "mSpurEXqVWuc4W8Abu8uQ8rt6fZCbgouo9tAHcYXCVWeTD3qPfxuMn8DAjxWRebF1NEd8MK3UyLFpxTVBqEsQtQ"]
    ],
  },
  {
    number: 8, title: "증명이 필요한 지급", status: "통과",
    summary: "다른 키의 증명은 거부됐고, 지정한 증명자가 서명한 0.25 SOL 지급은 통과했습니다.",
    steps: [
      ["다른 키의 증명 거부", 42634, "3X8eE6fwLjRB8g7rWMrvZLVp95pbno3Jywi7Bn6EoJTic4nxxEMNaMdjQ8iPhjQv3GTZisDnPRgo6trHRWpZsnre"],
      ["지정한 증명자의 서명으로 실행", 64315, "jTyn6pBtCreAN7B7u2a5BBtmLYRg6WbYFr7Geecp1MtVfo6xWLLnmmfNTctjpb2J11nxw73KiRuKqdfxCKsDtZN"]
    ],
  },
  {
    number: 9, title: "새 주소 누적 상한", status: "막힘",
    summary: "새 주소 누적액이 0.13 SOL인 지급은 통과했고, 0.18 SOL이 되는 지급은 상한 0.15 SOL을 넘어 막혔습니다.",
    steps: [
      ["누적 상한 이내 지급 통과", 74120, "5HPDS4A12ewCT3Sp7eGVJV7ZgipeoidFPT2UzQRcR6ccMsNY5JrxE4SGg46f1V9W6yS7NUrzUVGpEqm5UnM1KGpy"],
      ["누적 상한 초과로 실행 차단", 39456, "3bEPiN1jYsKuTGrZu9ihuPF2iH78yNCnakmPxYCe5YvvZRw4Cwx2VkqQFoqwJqYuzd8ZVENHkUphKJgdxiDo4Kkj"]
    ],
  },
  {
    number: 10, title: "정책 완화와 권한 변경 대기", status: "늦춤",
    summary: "완화된 정책이 적용된 뒤에도 출금 권한 변경은 Hold가 끝나야 실행됐습니다.",
    steps: [
      ["완화 즉시 적용 거부", 7013, "5VDUApebLXHuJEevTfkNZUYes7x7sjygnGijvmVcXeJFieoocwfB8Y8G8cSRsgafFF8UXs8x4yfMmYjE1hJ3RbD5"],
      ["대기 후 정책 적용", 11749, "4d2iT6TwgjDdkEveqYNYhAnVRipf6Tvkk7XmJf93fKUo662hAeJkBFwnSSrwNQeYhHkcgVdzqpgXHyLMstBnC7fC"],
      ["대기 중 실행 차단", 27003, "2SypSsdSb7ZqrHmMPWtx2dbiMaHosywZngF55LojzYhWiXxUF8Axy5doU4dDZ7ARQgejED1azCaiZ7z9aUEyJdsc"],
      ["대기 후 실행 통과", 61398, "4w5xzPmBJpSeBaH53eACqSKSMJYd9LHqWibe4M86tin63pDjMfLrU9wQzkSUCFFwdUjky7GX9Vtfcisanm9Vd5Rk"]
    ],
  },
  {
    number: 11, title: "탈출 요청 직후", status: "늦춤",
    summary: "고객 멤버가 탈출을 요청했습니다. 개발 모드의 120초 대기 중에는 실행이 거부됐습니다.",
    steps: [
      ["고객이 탈출 요청", 15730, "5orosi3JQvBH5EXMHELZDNgEHT8dxqvSiJixtgk7WGzXYbuzWp6UbqMbaMfbSkCftpv1ysGTFhASLLQSsDcsb9Go"],
      ["요청 직후 실행 거부", 11163, "3MkYqrpPcA1JttTHigi49WHVdYNCvSGaL7qBvsh1trb6KZie7ZUwjzJCDGKyDietGYKmwa58K4ZzeEtNMJvQmYTN"]
    ],
  },
  {
    number: 12, title: "대기 후 탈출", status: "통과",
    summary: "제삼자가 탈출을 마쳤습니다. 고객 단독 구성으로 돌아간 뒤 0.01 SOL이 지급됐습니다.",
    steps: [
      ["잘못된 탈출 구성 거부", 12928, "3T8Z1sMmUtoMyR9n93a95LZiy1tcbPVeksHDfDaRtsnTtRnZj6jMvjxf9abBoEQFMBGMJoaxovDUT5q6u6D5FEEG"],
      ["제삼자가 탈출 실행", 47551, "2uLmRTodA2pr5dD7dF4XRzBjXfZD82ow2xXCuT9qYmyuEM97fqdSWo2KatCpttvxfLL8fnehqfdnJN7FG7NqvCmV"],
      ["고객 단독 지급 실행", 19889, "3ayxeFX2qfHA3rdhBn66pE6X2cYHLFLyBRVXHizEk61LY9GRGTVgt7h3EA6JLiALw7DY8g6eQhBCf6s2JsnnELnr"]
    ],
  },
  {
    number: 13, title: "설치 조건", status: "막힘",
    summary: "고객도 직접 실행할 수 있는 구성과 정족수 한 표인 구성에서 가드 설치가 거부됐습니다.",
    steps: [
      ["고객에게 실행 권한이 있어 설치 거부", 19074, "2p3riVa4JnketTJiwmMdGweQrBLjXVb4GG5qzoxhzxMYt26qRs5r79tm4VSNNqdXedyH8M1sCvyAD4Krt27yJVVY"],
      ["정족수 조건으로 설치 거부", 19152, "2j1FRfS9h6qvS8wbphsKSiEtSLgeAqkLLDDJcBJ1v2T19aVaBGmACo7XNbu4Wu2ceA8DFvYTcoGTetwqsUV63SCa"]
    ],
  },
  {
    number: 14, title: "지급에 섞인 권한 변경", status: "막힘",
    summary: "0.01 SOL 지급과 stake 권한 변경을 함께 담은 안건이 부결됐습니다.",
    steps: [
      ["고객이 혼합 안건 승인", 50098, "4xRia9fheHtA2jFXeVFrwLDJMcU7FY1WHdK9FudkXt2tQ5kG2Z4C8qTEabNB7BcqrhqVzEKkvDqibrEYiqVUDBmM"],
      ["가드 검토에서 반대", 38962, "45qvycCpMbUZbyABHRLy5F54ndb5YZ8g5bLEc2rqNa6PN8Lqeu3Y1j3bsMqRgi9FivcFBcfcJEUChKgr6udZ24LX"],
      ["부결된 안건의 실행 거부", 16134, "4jXUpHKBbYyykDLqgGU4SHZkvjCWzima5UE6EoKQw2F6dkgGWZL5G785LMSF9aSYnXq4mNTYzkT8c1L1bGmMU1de"]
    ],
  },
  {
    number: 15, title: "검토할 수 없는 호출", status: "막힘",
    summary: "미등록 프로그램과 금고의 가드 또는 Squads 호출이 검토에서 부결됐습니다.",
    steps: [
      ["미등록 프로그램 거부", 38077, "2KjKEbSHPfnq7DQd5YQkEbtfKMH938PTZWg5o4gaczYP5tmYUPRpFxLBb2Jp7gV6MMDiz3FfvQRK3v1KfJDHTYka"],
      ["가드 호출 거부", 41170, "P7dB1pbivjssyobaw7jCjQcwugKQYuuWJD4yGJyXUdYEYTyNTbuqFLAzv6apbf6AHGjr27FGcDbz7UCEGyAg6R3"],
      ["Squads 호출 거부", 38174, "26LFDNVgnP58ajN7H5tZP2EWMxnf3BpRGeJPSc34vmEQFLRGxv9zxgDFP6yFM3uVEfyNsHmHH5EBegxSHKJVMVvR"]
    ],
  },
  {
    number: 16, title: "가드 제거와 지출 한도 추가", status: "막힘",
    summary: "일반 설정으로 가드를 제거하는 요청은 거부됐고, 지출 한도 추가 안건은 부결됐습니다.",
    steps: [
      ["일반 경로의 가드 제거 거부", 18082, "4cXqqDVBehGXjd3JW6GzHnLt8X29pnVyE8ysJVBsL1ZqrD9A97VryJSXTbfS35N6vbHN3GYvB6Sp8nziW4arJxjp"],
      ["지출 한도 추가에 반대", 37904, "2Rrz4bYBgyZFpBjxuBkuGUoQx2kfpN3QToUDwJvZH7bjUkqKm5FiXjD1CAkwo8T5aAJ3RV7nGoxWFpMwFVJUTeVc"]
    ],
  },
  {
    number: 17, title: "검토 기록 확인", status: "통과",
    summary: "검토 기록 없이 요청한 실행은 거부됐습니다. 가드가 검토한 뒤 같은 지급이 실행됐습니다.",
    steps: [
      ["검토 전 실행 거부", 8374, "2y9Ja7ahGmtbF2GzyAD9TSmqtKqV4FdhtoeCqG2n3Yki4se4uRFFC79x34juMynBm1jj7C5XRTcyUiCtTHZ3T9yA"],
      ["가드 검토 통과", 41515, "4DGAhiWcw8kJE2nKfcAJR5DUn7RvPRusmURgzhoeKetqQDBjCifHQN6jSPJE8rJ6hDtkrGn9eQt82BqqvG5kaoTP"],
      ["검토 후 실행 통과", 73930, "2ZYp3YCLhegxJVCyGNazMCbW4KSPG3MqsHNNf6TAWyus5SdYs2CD5BJHQpYm18DkM6rfgHq1K7mMqRHThFDavQZo"]
    ],
  },
  {
    number: 18, title: "안건별 증명 검증", status: "통과",
    summary: "다른 안건의 증명과 유효 시간 조건에 맞지 않는 증명은 거부됐습니다. 해당 안건의 새 증명은 통과했습니다.",
    steps: [
      ["다른 안건의 증명 거부", 42816, "5ZNXXcML1TiotPq9fC9XVM2K4zXawDmkU6dLy5WbYvBQNxMQuPgYtDgmk1NwfgmZNXqhTaszmWx1ZjiDiYpG8mYe"],
      ["만료된 증명 거부", 39343, "pmaGXVc22oHcy6peiTH1nePq8B91BNpfXkRx9NVdTzwSQb8ydDCyjxpj6AvDbT6ryXFRw5fAQBRzCX9Z2XASmFw"],
      ["유효 기간 초과 거부", 39356, "4H12frH2FeunS1AGpoP6R2ceeeGwaoVr4RNoCt5VbJK8P1xxRrtqwfbUrGadVevHxXXWyvXjjkVQdJ13Leu52qWC"],
      ["해당 안건의 증명으로 실행", 64455, "4XkdSqpDzWPupQQZQVRx2eVDfKr3eNA6PU3RKWdMAUFiVyPqi4r2FVTa38ypU5wZtXxiD8wttZ7qmrJw7VMx1iFe"]
    ],
  },
  {
    number: 19, title: "정책 권한과 상한 강화", status: "막힘",
    summary: "권한 없는 정책 변경과 탈출 요청이 거부됐습니다. 강화한 시간당 상한은 즉시 적용됐습니다.",
    steps: [
      ["정책 변경 권한 검사", 6979, "wd2Bcv3jcoZpcTPyPbWEGPTAHx5PQLp9V4wh2J3SWz7SRqEqcAaA9ZWs8XhuUjJ92Q6ooYZUCJKvBpX5A45pRyy"],
      ["탈출 요청자 검사", 10568, "3UEHc9m3fqfWECJdN1Gk3Q4exDfvJPoTqTuuvp5Zfw9hEQqD3wtLU48Dq68sGKxL2Yhgiqy7gBS9D6UCtScqEcVP"],
      ["시간당 상한 강화", 12365, "2TUNNWsK4V8C4ESPDE44Nv3e5BjMrafA8L8jCP1U3NmiUmnDH13tU4hK2zSR5iQE68sDsQiNJZQ5BzJxGRtJccF6"],
      ["새 상한을 넘는 지급 차단", 39548, "44fsULxVXbWUHgtzHBSTf4K19XSEwkLyzsvr1rwsyXWZ245ktMEEzLhC9Ts8tZrDDRypavgHst72sT4QXfDTQ1u9"]
    ],
  },
  {
    number: 20, title: "기록만 모드", status: "통과",
    summary: "대기 후 기록만 모드가 적용되자 0.06 SOL 지급이 실행되고 상한 초과 사유가 이벤트에 남았습니다.",
    steps: [
      ["변경 적용 전 지급 차단", 40453, "3mjkm8HNJ6akqkd5fehHz88BqEtk5o99WtjcmQzfVT4Ek8u9duBpZuuhqMDQx8hmYCKJR1cjZt9PY1P1JRGTVEZT"],
      ["대기 후 정책 적용", 11749, "3872hTsLU3nMCNZEp1o4MJnzuRABGPsYNmirHYwjQZ3j1zJp6TQuhKBdfioo7JYxXMVgexCgLSDpXHv1XxpGKdYC"],
      ["기록만 모드로 지급 실행", 62724, "dtYQtNs2Jn3trcUvteWsSqoVtVNhqkbpEnUA8WwD7ci3nXQG4h7GD82oCrfa6Hb1bFrGoBghUpXV5bEcbJiJyB8"]
    ],
  },
  {
    number: 21, title: "탈출 요청 취소", status: "막힘",
    summary: "고객이 탈출 요청을 취소한 뒤 탈출을 실행할 수 없었습니다.",
    steps: [
      ["고객이 탈출 요청", 15730, "4Lx48kTWgPwEVVBvhGPRD2iverhkvckprjmaThge8Y5aEpmhoCWUcp4AE8eagUFUUmENvwtBb9hubNLTH6LjJt7S"],
      ["고객이 요청 취소", 15410, "5d9fBFiHB8thU5P9PYMtZ2uw1PKeeoe3U7cwsejJpqh4s9d5wawihsS9zaqEFiexrbHTtwae9cBYtDRSSgyCCHYP"],
      ["취소 후 탈출 실행 거부", 11161, "3iUEBk5pmKYzJD7hBmt6xhLAWUg6L7dsmyi95CNZ6Gc715cS9CkwEJesCxXoCE6VAnM8SnrZd1SxndvkSe2E7my3"]
    ],
  },
  {
    number: 22, title: "토큰 지급과 권한 변경", status: "통과",
    summary: "새 토큰 계정으로 보내는 지급은 증명 후 100토큰이 입금됐습니다. 위임, 소유자 변경, 외부 rent 수령 및 임의 발행 안건은 부결됐습니다.",
    steps: [
      ["증명 없는 토큰 지급 차단", 40024, "2GneYjPxcEtSnHgmb6PH9E9CrJ4XJiiQzTZm9CzbZLGa2ZM7ZgenS6YH5F59gBodeLb478n24U7ZXhFMD2wZ7sAB"],
      ["증명을 확인하고 지급", 79562, "2RQXotWipaWEswDukUof457qNQDkvCcNKudFtZbMe9hjhmm1vkXwP6r9cVrrx9kBFXo8iKgMbdsvPMmxtG22TbKi"],
      ["토큰 위임 거부", 41124, "5HKQDBboYc4abUcxFJy2SuG2z2PpnKGUVUqyJKsPDgXU4L7zZQYUeC3S8bwwCQbtRFYn6QWWVEK1U57Nr1fAGz9E"],
      ["소유자 변경 거부", 39581, "3oMUVcMWeBs4wQ2BjTzFQzJxbzKRoNDgqzFTKcuGM3CztGTi32936mMBQhZWhwf1cbzv1biqJRdDDjs6HeRnxiW4"],
      ["외부 rent 수령 거부", 39636, "399F8iycCWUmCyUqgEa8A5t46SseUtxYPSUrXZFazEFEVbXTmAGyox3j1cNshDFoJSPgNfMwU7uNXoHoEsYfvaZc"],
      ["임의 발행 거부", 39626, "5uc77yg5FXodnYQ1cBum57TpmxsaE4RZHj86y5cvsH4mXjb4x9aossTC3rNnhAtc2pL94aiBLKCuDmkNa8EVF6qZ"]
    ],
  },
  {
    number: 23, title: "닮은 수신 주소", status: "막힘",
    summary: "알려진 주소와 닮은 수신자는 0 SOL을 받았습니다. 닮지 않은 새 주소에는 지급됐습니다.",
    steps: [
      ["기존 거래처 지급", 73326, "5QehHj7wZPD4S8e3VwJUQTwCF1ZPFKvGKrcSEsTo3WPWqWFH6EBjRJm4TYPTU56tYAUQogMai1UyzcGPVckRNTgX"],
      ["닮은 주소로의 지급 차단", 38578, "5MHzb2k2ft4RrmXyznv2Pwhbz2NP5qBLXnU59CadNbwSuhd4KaHVD42vy2psg6zcu8KFmS78YJKVpdZ1W5SFgMcs"],
      ["다른 새 주소로 지급", 74078, "5Pki4QSXnPYknF96GwMa1paN9sNEEXLygs64Q8sN1BuBNPtG2pGTbvBdeuBVQYheGbekrk5diPA8LHVBxo1bcBvA"]
    ],
  },
  {
    number: 24, title: "등록한 프로토콜의 출금", status: "통과",
    summary: "등록한 명령에서 금액을 읽거나 증명을 확인했습니다. 등록되지 않은 명령은 검토에서 부결됐습니다.",
    steps: [
      ["소액 지급 통과", 96708, "36YSppcMEr9bGrrBqoBADeDVp7C7XJoPVFF4ZkAAddbChwhm9PGc6SX3oLmZyFFiACzxjZNXYFtWiDdcuiv4fcaf"],
      ["기준을 넘는 무증명 지급 차단", 39201, "4dPz96BcPRsnEtAgHmVgYsJWTKaB7BbpPqca9FsoryCTzc9YrMpoRbyawHRmiPCfMP3wop9uiJqaMckxFziLWiCt"],
      ["금액 미상 무증명 지급 차단", 39205, "2hAoaSB5vYsZeBKT2PKe3HznsPsVeXXVQVn9zmcz6XEdJUNEKViH17q2qJBmvM7Ynqcmapr2FivmeoTyNNBVuiFq"],
      ["증명을 확인하고 지급", 80788, "4CEXKpFm96Leuh4RxejTZySDhoarXpfuVUWYaM71Lzox9wbYPMsMpoM6TqFLadFffuhvC43GRRFEyiurKx8EW6uL"],
      ["미등록 명령 거부", 38214, "44ZKahH8yoKYmBYKEFYmN7z67LRgr4VP8U6LSa22HjFaj4zTMUefRS4YRABLt2r575dN9BbKtJxrVv4Q4Rin7u4k"]
    ],
  },
  {
    number: 25, title: "탈출 대기 중 제삼자 검토", status: "통과",
    summary: "제삼자의 검토는 거부됐고 탈출 안건은 유지됐습니다. 대기 후 고객 단독 구성으로 돌아갔습니다.",
    steps: [
      ["고객이 탈출 요청", 15730, "4JANcM43bHhX6LmBkRqgJpZqKVnL6y8B5JvZfXkDq6hswYF65dg3LNLH7EGS5tFRpY8Km5T8CnMAWBxRmieg139X"],
      ["제삼자의 검토 거부", 21227, "3rAT29KZ8xoBeFCXJf4MFndLTqHMV8mSuRoq5TBwRMbdBmwjVXvxU5r6FjXANQJp1q2LmaWYMp63cyHnKTvRsing"],
      ["대기 후 탈출 실행", 47551, "3D78g6ZN4FpC8BSX23ri5U5tWLtN5giskFpvftyNWUXJ3bAot57sSBQWb11YHtvoGGv5F76D4u6vq7b3uNCfXETg"]
    ],
  },
  {
    number: 26, title: "권한 교체 등록 정책 설치", status: "통과",
    summary: "고객이 설치에 서명했고, 별도 정책 권한자를 지정해 등록한 권한 교체만 허용하는 가드를 설치했습니다.",
    steps: [
      ["권한 교체 등록 정책으로 설치", 19215, "2ekxt6AZMhweLEtVTGrU6A5fwkEn6R6GwCWDUKSeZAba3CvgMBWFA2o8kaNZ8Xp1wtNL1naXWYBgTU6fiKmCGx8k"]
    ],
  },
  {
    number: 27, title: "등록한 프로그램 권한 교체", status: "통과",
    summary: "대기가 끝나도 등록이 없는 교체는 사유 29로 막혔습니다. 정책 권한자가 등록한 뒤 업그레이드 권한이 후임자에게 넘어갔습니다.",
    steps: [
      ["미등록 교체 실행 차단", 28538, "5Q6EX87FdvG4VrXksiGThiM9p4yFL6cgS8n2zExpHrzgbAUSyCrisR7RtCQD9PfLVsHBqYvG9UNsSvozWNaUjwya"],
      ["정책 권한자가 교체 등록", 19674, "5f8Tq6njLfnPNQNXdBYYFMXXeJVyJ6ce6PcenSJUCPW53hx7fye2Su5yc28avk5S2dgUW1wbxojMYUtkhzQdQwuj"],
      ["등록 영수증으로 교체 실행", 55798, "X4hRSd4ZqXvyr6hh3M5AhYq8tBL6TPsrboaXDt84qcV3MsPYqpjtccifcKV2npAswFmedRT3XpVNusGpcPjifjb"]
    ],
  },
  {
    number: 28, title: "만료된 권한 교체 등록", status: "통과",
    summary: "만료된 영수증으로는 교체가 막혔습니다. 기존 등록을 닫고 새로 등록한 뒤 같은 안건이 실행됐습니다.",
    steps: [
      ["만료된 영수증으로 실행 차단", 28937, "Rd6xttLDpyj1XGuDMfXCdp1Zh9z9w8JeUYXNVWL4Q3WjQNpEevcBecpzyiXYbRAHTTmZk69n6iqAt4pUHEXKD17"],
      ["기존 등록을 닫고 다시 등록", 25577, "4HMvVEBPWy7njVNzg2kdspFUfVQhAhbMveM16XJSrqtbtBEwqkGZo22qA2dUVrnQYPEQTc7HUeqBymW8czqNwW7N"],
      ["새 영수증으로 교체 실행", 55793, "yFkiSNpA8uAuVmzNuGcXwgAuSEwfhgVdCgeFsT9ft9TdDNCj7JZYzYWrmKX2Jz1MasCGhvRq7ni78ZY5AzKK4Ho"]
    ],
  },
  {
    number: 29, title: "프로그램 업그레이드 안건", status: "막힘",
    summary: "권한 교체만 허용한 정책에서 프로그램 자체를 업그레이드하는 안건은 부결됐습니다. 이 안건을 교체로 등록하려는 요청도 거부됐습니다.",
    steps: [
      ["업그레이드 안건에 반대", 39891, "5eHS1Y8EUSPtgAaXmsTE217T7odntP8oaXLqeygii5DgeFNWJxUujT1KXybphe8QvS9B3FxudTxHqdoWoU42YYPn"],
      ["교체 등록 거부", 23836, "2zn2axyViuB1yzaimvimF9Ehx7dxcd1rEqsRgRtY7ioGQQPivvXtC719xZEj2F8naWyjdqg9NgXGCKqwxvygDJxP"]
    ],
  },
  {
    number: 30, title: "등록 여부가 다른 두 대기 안건", status: "늦춤",
    summary: "두 교체 안건 모두 실행 대기 상태로 남겼습니다. 4번에는 등록 영수증이 있고 5번에는 없습니다.",
    steps: [
      ["4번 안건 검토 후 대기", 39892, "5Wx1wnv8CLwH1EkL9mCzApd8z9dtnMnn4qUzrcfZ7TbQoTSiiqvAahYUWjMexHo8JJuBg9Gs2natnC77T6CsZ18z"],
      ["4번 교체 등록", 22674, "5C96qz4YUXMChRuvN9UC7DoQM6zdqP7tZjGWcJ4SZT3iJ5cHQEeYeRATevdfur8U9qwksuwUYyE3NYx4zDD5eKLp"],
      ["5번 안건 검토 후 대기", 39892, "2qXBbks5CvjTaHH8wNe3kEwoRC2iginbKXgFFDnvDQLxVJ7Mo7CZkCLiuV8Umvgu7QZwdmptoUMSFu1trwu1dczN"]
    ],
  },
  // 2026-12-13 address book run on the operating-floor devnet guard AQvb (docs/research/20-addrbook-devnet-prod-AQvb-2026-12-13.md).
  {
    number: "D1", title: "바이낸스형, 증명자까지 속은 경우 (출금 주소록을 켠 금고)", status: "거부",
    summary: "솔라나로 옮긴 재현입니다. 출금 주소록을 켠 금고(새 주소 상한 0)에서, 증명자가 속아 서명한 0.25 SOL 지급을 등록 안 된 새 주소로 실행하자 거부됐습니다. 실행 로그에 reason 12가 남았고, 금고 잔액은 실행 전후 모두 0.260 SOL이었으며 받는 주소는 0 SOL이었습니다.",
    note: "12월 13일 운영 설정 devnet 가드 AQvb…에서 측정했습니다. 같은 금고에서 상한을 0으로 내리기 전에는 같은 모양의 증명 지급 0.25 SOL이 새 주소로 나갔습니다. 토큰 출금은 여전히 상한으로만 묶입니다.",
    reason: 12,
    steps: [
      ["정책 권한자가 새 주소 상한을 0으로", 14693, "4HdEkWp4Xuwn3yxDs3YLLUrhjAXxfNeQpSzrEcBouXGJ7gFhhA39RzrAbBjLM6EDNVYKfW4ifeS4rTUBgVQXHLhL"],
      ["고객이 지급 승인", 46606, "3169StiDDhwKNGWnGfCDvN4XQypmsS9PWyv76pHsckP3c9ssFKq2WZBpdkxWyTDiigzgDSmGNJ4fn4vUp2KgXwKz"],
      ["가드 검토 통과", 42830, "4nSPWEAJikA426e5nV8UZY6wqBdUvWhLLY5aphruCzsgiTxVJ74fsyzZmdhNLeUgUkupfeRkLMaUpxPWv9u8E7fb"],
      ["증명자 서명이 붙었지만 등록 안 된 주소라 실행 거부", 47120, "ywd1qiRNWwftkaHEK9PGTzWZPY6yw5fBwtGc9SR17mc3nLx9CZCukSNiotxyDCY8ALXDXbQmzV3piWbmVYQ37qr"]
    ],
  },
];

const sceneSelect = $("scene-select");
for (const scene of SCENES) {
  sceneSelect.add(new Option(`장면 ${scene.number}. ${scene.title}`, String(scene.number)));
}
const sceneIcons = { "통과": "i-ok", "막힘": "i-x", "거부": "i-x", "늦춤": "i-warn" };
function showScene() {
  const scene = SCENES[sceneSelect.selectedIndex];
  $("scene-title").textContent = `장면 ${scene.number}. ${scene.title}`;
  $("related-scene").hidden = scene.number !== 6;
  $("outcome").replaceChildren(
    h("strong", { "data-status": scene.status }, icon(sceneIcons[scene.status]), "대표 결과 " + scene.status),
    h("p", { text: scene.summary }));
  const note = $("scene-note");
  const noteText = scene.number === 9 ? "1시간 대기 후 시간당 총 상한 확인 단계는 devnet 생략, 로컬에서만 확인." : scene.note || "";
  note.hidden = !noteText;
  note.textContent = noteText;
  $("scene-evidence").hidden = !scene.reason;
  if (scene.reason) $("scene-reason").textContent = "kova: execute blocked, reason " + scene.reason;
  const steps = scene.steps.map(([label, cu, signature], index) => {
    const link = h("a", {
      href: "https://explorer.solana.com/tx/" + signature + "?cluster=devnet",
      target: "_blank", rel: "noopener noreferrer", "aria-label": label + " 거래 보기",
    }, "거래", icon("i-ext", 13));
    const item = h("li", {}, h("span", { class: "step-index", text: String(index + 1).padStart(2, "0") }),
      h("span", { text: label }), h("span", { class: "cu", text: cu.toLocaleString("ko-KR") + " CU" }), link);
    return item;
  });
  $("steps").replaceChildren(...steps);
}
sceneSelect.addEventListener("change", () => showScene());
for (const link of document.querySelectorAll("[data-scene]")) {
  link.addEventListener("click", () => {
    sceneSelect.value = link.dataset.scene;
    showScene();
    $("scene-title").focus({ preventScroll: true });
  });
}
sceneSelect.value = "6";
showScene();

// ---------- code copy ----------
for (const b of document.querySelectorAll("[data-copy]")) {
  b.addEventListener("click", () => {
    const lines = [...$(b.dataset.copy).querySelectorAll(".l")].map((l) => l.textContent.replace(/^\$\s*/, "").replace(/\s+#.*$/, "")).filter((l) => l && !l.startsWith("#"));
    copy(lines.join("\n"));
  });
}

// ---------- address help ----------
{
  const btn = $("help-btn"), panel = $("help");
  btn.addEventListener("click", () => {
    const open = panel.hidden;
    panel.hidden = !open;
    btn.setAttribute("aria-expanded", String(open));
    btn.textContent = open ? "도움말 닫기" : "멀티시그 주소가 뭔가요?";
  });
}

// ---------- learn: incident timeline (facts from spec v0.2 + incident_evidence) ----------
const INCIDENTS = [
  { d: "2025-09", name: "Kiln", what: "운영 안건에 stake 권한 변경 8건이 섞여 실행됨.",
    lesson: "안건을 명령 단위로 읽고 권한 변경은 따로 막는다.", rules: ["S-STAKE-KEY", "S-NOGUARD"], mods: ["M-AUTH"] },
  { d: "2026-01", name: "Step", what: "stake 권한 2건 변경 뒤 이틀 만에 출금.",
    lesson: "Kiln과 같은 기법. 권한 변경 검사로 잡힌다.", rules: ["S-STAKE-KEY"], mods: ["M-AUTH"], reuse: true },
  { d: "2026-04", name: "Drift", what: "미리 받아 둔 서명 + time_lock 0으로 관리자 교체.",
    lesson: "승인과 실행을 떼고, 설정 약화를 막는다.", rules: ["S-NONCE-EXT", "S-TL0", "S-ADMIN-KEY", "S-LOW-TH"], mods: ["구조 B", "M-CONFIG", "M-AUTH"] },
  { d: "devnet 장면 6", name: "바이낸스형 지급", what: "솔라나로 옮긴 재현에서 증명 없는 지급이 실행 단계에서 막혔습니다.",
    lesson: "고객 승인과 별도로 지급 증명을 확인합니다.", rules: ["S-HOT-NOPROOF"], mods: ["M-PROOF"] },
  { d: "devnet 장면 D1", name: "바이낸스형, 증명자까지 속은 경우", what: "솔라나로 옮긴 재현에서, 출금 주소록을 켠 금고는 증명자 서명이 붙은 등록 안 된 주소 지급을 실행에서 거부했습니다.",
    lesson: "새 주소 상한을 0으로 두면 등록한 주소로만 SOL이 나갑니다. 토큰 출금은 상한으로만 묶입니다.", rules: [], mods: ["M-CAP", "M-PROOF"], scene: "D1" },
  { d: "기법", name: "Owner 변경 피싱", what: "system Assign으로 계정 소유권을 넘기는 피싱.",
    lesson: "계정 소유권 이전을 별도로 검사한다.", rules: [], mods: ["M-OWNER"] },
  { d: "2021-12, EVM", name: "BadgerDAO", what: "웹 화면에 심은 approve로 위임을 받아 토큰을 인출.",
    lesson: "솔라나 SPL Approve와 SetAuthority도 같은 기법. 위임은 막고 남은 위임은 진단.", rules: ["S-TOKEN-DELEGATE"], mods: ["M-TOKEN"] },
  { d: "기법", name: "주소 오염", what: "앞뒤 4글자가 같은 주소를 기록에 심어 복사 실수를 노림.",
    lesson: "처음 보는 주소가 아는 주소와 닮았으면 막는다.", rules: [], mods: ["M-LOOKALIKE"] },
];
$("timeline").replaceChildren(
  ...INCIDENTS.map((x) => h("article", { class: "inc" + (x.reuse ? " reuse" : "") },
    h("span", { class: "d", text: x.d }),
    h("h3", { text: x.name }),
    h("p", { class: "what", text: x.what }),
    h("div", { class: "lesson" },
      h("span", { class: "k", text: "교훈" }),
      h("span", { text: x.lesson }),
      x.reuse ? h("span", { class: "reuse-tag", text: "✓ 기존 모듈로 이미 대응" }) : null,
      h("details", {}, h("summary", { text: "관련 규칙과 모듈" }),
      x.rules.length ? h("div", { class: "rules-l" }, x.rules.map((r) => h("span", { text: r }))) : null,
      h("div", { class: "rules-l" }, x.mods.map((m) => h("span", { class: "modchip", style: "font-family:var(--f-ui)" }, icon("i-shield", 12), m)))),
      x.mods.includes("M-AUTH") ? h("a", { href: "#auth-heading", onclick: () => { $("incident-controls").open = true; }, text: "우리 금고의 권한 대응 설정" }) : null,
      x.scene ? h("a", { href: "#scene-record", onclick: () => { sceneSelect.value = x.scene; showScene(); }, text: "재현 거래 보기" }) : null))));

// ---------- module builder (mirrors kova_rules::decide::Policy) ----------
const LAMPORTS = 1_000_000_000;
const MODS = [
  { id: "m_auth", code: "M-AUTH", name: "권한 변경 차단", desc: "스테이크 계정, 프로그램 업그레이드, 관리자 권한의 변경",
    inc: ["Kiln", "Step", "Drift"], params: [{ k: "auth_response", label: "대응", type: "select", options: [["0", "거부"], ["1", "대기 후 실행"], ["2", "사전 등록한 프로그램 권한 교체만"]] }] },
  { id: "m_owner", code: "M-OWNER", name: "소유권 이전 차단", desc: "계정 소유권 이전(system Assign)",
    inc: ["Owner 변경 피싱"], params: [] },
  { id: "m_config", code: "M-CONFIG", name: "설정 약화 차단", desc: "멤버 구성과 설정 변경을 검사합니다. 가드를 설치할 바깥 금고는 승인 후 대기가 0초여야 합니다.",
    inc: ["Drift"], params: [] },
  { id: "m_proof", code: "M-PROOF", name: "큰 출금 증명", desc: "기준을 초과하는 SOL 지급에 지정 증명자 서명 요구",
    inc: ["증명 없는 지급"], params: [{ k: "proof_threshold", label: "증명 기준", unit: "SOL", min: 0, sol: true }] },
  { id: "m_cap", code: "M-CAP", name: "출금 한도", desc: "시간당 유출량, 처음 보는 주소 유출량 제한",
    inc: ["증명 없는 지급"], params: [
      { k: "cap_lamports", label: "한도", unit: "SOL", min: 0, sol: true },
      { k: "cap_window_secs", label: "한도 집계 시간", unit: "초", min: 1 },
      { k: "new_dest_cap_lamports", label: "새 주소 한도", unit: "SOL", min: 0, sol: true, floor: "0이면 출금 주소록: 등록된 주소로만 SOL 출금" }] },
  { id: "m_token", code: "M-TOKEN", name: "토큰 권한과 새 계정", desc: "SPL 위임, 권한 이전, 무단 발행 차단, 새 토큰 계정 송금엔 증명",
    inc: ["BadgerDAO"], params: [] },
  { id: "m_lookalike", code: "M-LOOKALIKE", name: "닮은 주소 차단", desc: "아는 주소와 앞뒤 8글자 중 같은 자리가 6개 이상인 새 주소로의 송금",
    inc: ["주소 오염"], params: [] },
];
const COMMON = [
  { k: "delay_secs", label: "대기(Hold) 시간", unit: "초", min: 60, floor: "최소 60초" },
  { k: "exit_delay_secs", label: "가드 제거 대기", unit: "시간", min: 24, hours: true, floor: "최소 24시간" },
];
const DEMO = { m_auth: 2, auth_response: 0, m_owner: 2, m_config: 2, m_proof: 2, m_cap: 2, m_token: 2, m_lookalike: 2, delay_secs: 60, exit_delay_secs: 7 * 24 * 3600,
  min_time_lock: 0, proof_threshold: 100 * LAMPORTS, cap_window_secs: 3600, cap_lamports: 1000 * LAMPORTS, new_dest_cap_lamports: 50 * LAMPORTS };
const PRESETS = [
  ["모든 모듈 적용", { ...DEMO }],
  ["먼저 관찰만", { ...DEMO, m_auth: 1, m_owner: 1, m_config: 1, m_proof: 1, m_cap: 1, m_token: 1, m_lookalike: 1 }],
  ["핫월렛 출금 중심", { ...DEMO, m_auth: 1, m_owner: 1, m_config: 2, m_proof: 2, m_cap: 2, proof_threshold: 10 * LAMPORTS, cap_lamports: 200 * LAMPORTS, new_dest_cap_lamports: 20 * LAMPORTS }],
];
let pol = { ...DEMO };
const MODE_NAMES = ["끄기", "기록만", "차단"];

const toUi = (p, v) => (p.sol ? v / LAMPORTS : p.hours ? v / 3600 : v);
// Convert the typed decimal exactly before passing an integer to the preview.
function policyValue(p, raw) {
  if (!/^\d+(?:\.\d+)?$/.test(raw) || raw.length > 32) return null;
  const [whole, fraction = ""] = raw.split(".");
  const scale = BigInt(p.sol ? LAMPORTS : p.hours ? 3600 : 1);
  const divisor = 10n ** BigInt(fraction.length);
  const units = BigInt(whole + fraction) * scale;
  if (units % divisor !== 0n) return null;
  const value = Number(units / divisor);
  return Number.isSafeInteger(value) && value >= p.min * Number(scale) && value <= (p.max ?? Number.MAX_SAFE_INTEGER) ? value : null;
}
function paramEl(p) {
  if (p.type === "select") {
    const sel = h("select", { "aria-label": p.label, onchange: (e) => { pol[p.k] = Number(e.target.value); refreshPolicy(); } },
      p.options.map(([v, t]) => h("option", { value: v, text: t })));
    sel.dataset.k = p.k;
    return h("label", { class: "param" }, p.label, sel);
  }
  const inp = h("input", { type: "text", inputmode: "decimal", "aria-describedby": "policy-error", "aria-label": p.label + " (" + p.unit + ")",
    oninput: (e) => {
      const v = policyValue(p, e.target.value.trim());
      e.target.setAttribute("aria-invalid", String(v === null));
      if (v !== null) pol[p.k] = v;
      refreshPolicy();
    } });
  inp.dataset.k = p.k;
  return h("label", { class: "param" }, p.label, inp, h("span", { class: "faint", text: p.unit }), p.floor ? h("span", { class: "faint", style: "font-size:12px", text: p.floor }) : null);
}
const allParams = [...MODS.flatMap((m) => m.params), ...COMMON];
function syncInputs(reset = true) {
  for (const el of document.querySelectorAll("#mods [data-k]")) {
    const p = allParams.find((x) => x.k === el.dataset.k);
    if (reset || (el.closest("[data-id]") && pol[el.closest("[data-id]").dataset.id] === 0)) {
      el.value = p.type === "select" ? String(pol[p.k]) : String(toUi(p, pol[p.k]));
      el.removeAttribute("aria-invalid");
    }
  }
  for (const m of MODS) {
    const card = document.querySelector(`.mod[data-id="${m.id}"]`);
    card.dataset.mode = String(pol[m.id]);
    for (const input of card.querySelectorAll(".params input, .params select")) {
      input.disabled = pol[m.id] === 0 && !(input.dataset.k === "auth_response" && pol.m_token !== 0);
    }
    for (const b of card.querySelectorAll(".seg button")) b.setAttribute("aria-pressed", String(Number(b.dataset.v) === pol[m.id]));
  }
}
$("mods").replaceChildren(
  h("div", { style: "display:flex;flex-wrap:wrap;gap:8px;margin-bottom:4px;align-items:center" },
    h("span", { class: "faint", style: "font-size:14px", text: "시작점" }),
    PRESETS.map(([name, val]) => h("button", { type: "button", class: "btn", style: "padding:8px 16px;font-size:14px", text: name, onclick: () => { pol = { ...val }; syncInputs(); refreshPolicy(); } }))),
  ...MODS.map((m) => h("div", { class: "mod", "data-id": m.id, "data-mode": "2" },
    h("div", { class: "mod-h" },
      h("details", {}, h("summary", { class: "id", text: "코드" }), h("code", { text: m.code })),
      h("span", { class: "nm", text: m.name }),
      h("div", { class: "seg", role: "group", "aria-label": m.name + " 모드" },
        [0, 1, 2].map((v) => {
          const b = h("button", { type: "button", "aria-pressed": "false", text: MODE_NAMES[v], onclick: () => { pol[m.id] = v; syncInputs(false); refreshPolicy(); } });
          b.dataset.v = String(v);
          return b;
        }))),
    h("p", { text: m.desc }),
    m.params.length ? h("div", { class: "params" }, m.params.map(paramEl)) : null,
    h("div", { class: "mod-inc" }, m.inc.map((i) => h("span", { text: i }))))),
  h("div", { class: "mod", "data-mode": "x" },
    h("div", { class: "mod-h" }, h("span", { class: "id", text: "공통" }), h("span", { class: "nm", text: "대기와 탈출 경로" })),
    h("p", { text: "하한(60초, 24시간)은 정책으로도 못 내립니다." }),
    h("div", { class: "params" }, COMMON.map(paramEl))));

const fmtSol = (l) => (l / LAMPORTS).toLocaleString("ko-KR", { maximumFractionDigits: 9 });
function refreshPolicy() {
  const response = pol.auth_response === 1 || pol.auth_response === 2 ? pol.auth_response : 0;
  const control = $("auth-control").value;
  $("incident-minutes").disabled = control === "reject" || (control === "retain" && response === 0);
  const invalid = document.querySelector('#mods input[aria-invalid="true"]:enabled');
  const mismatch = pol.delay_secs > pol.exit_delay_secs;
  const error = invalid ? `${invalid.getAttribute("aria-label")} 값을 확인하세요. 표시된 단위와 하한에 맞춰 입력하세요. SOL은 1 lamport, 시간은 1초 단위까지 입력할 수 있습니다.` :
    mismatch ? "대기 시간은 가드 제거 대기 이하여야 합니다." : "";
  $("policy-error").textContent = error;
  $("policy-error").hidden = !error;
  $("policy-copy").disabled = Boolean(error);
  if (error) {
    $("policy-out").textContent = "";
    $("cover").replaceChildren();
    $("cost").replaceChildren();
    $("cover-n").textContent = "입력 확인 필요";
    return;
  }

  const M = (id) => pol[id];
  const state = (mode, enforced = "막힘") => ["모듈 꺼짐", "기록만", enforced][mode];
  const auth = state(pol.m_auth, response === 1 ? "늦춤" : "막힘");
  const payment = Math.max(pol.m_proof, pol.m_cap);
  const rows = [
    ["Kiln형 stake 권한 변경", auth],
    ["Step형 출금 권한 변경", auth],
    ["Drift형 업그레이드 권한 변경", response === 2 ? state(pol.m_auth, "조건부") : auth],
    ["프로그램 폐쇄", state(pol.m_auth), "권한 변경 모듈이 차단 모드면 대응을 늦춤으로 설정해도 폐쇄는 거부합니다."],
    ["바깥 금고의 승인 대기 늘리기", "막힘", "모든 모드에서 설정 변경을 거부합니다."],
    ["증명 없는 SOL 지급", pol.m_proof === 2 && pol.proof_threshold === 0 ? "막힘" : state(payment, "조건부"),
      pol.m_proof === 2 && pol.proof_threshold === 0 ? "모든 양수 SOL 지급에 지정 증명자의 서명 필요" : "지급액, 해당 시간창의 누적액, 새 주소 여부에 따라 결정"],
    ["증명자가 속아 서명한 새 주소 SOL 지급", pol.m_cap === 2 && pol.new_dest_cap_lamports === 0 ? "막힘" : state(pol.m_cap, "조건부"),
      pol.new_dest_cap_lamports === 0 ? "출금 주소록을 켠 금고라 등록 안 된 주소로는 실행에서 거부" : "새 주소 상한이 0보다 크면 증명 지급은 새 주소 상한에서 면제되고 시간당 총 상한까지 나갈 수 있음"],
    ["계정 소유권 이전", state(pol.m_owner)],
    ["BadgerDAO형 토큰 위임", state(pol.m_token)],
    ["토큰 발행", state(pol.m_token, response !== 0 ? "늦춤" : "막힘"), "권한 변경의 대응 설정을 함께 사용합니다."],
    ["가드 외 실행자 추가", "막힘", "모든 모드에서 설정 변경을 거부합니다."],
    ["기존 주소와 닮은 새 주소로 지급", state(pol.m_lookalike)],
  ];
  const colors = { "막힘": "blk", "늦춤": "hold", "조건부": "hold", "기록만": "obs" };
  $("cover").replaceChildren(...rows.map(([name, effect, note]) =>
    h("div", { class: "cover-row" }, h("span", {}, name, note ? h("span", { class: "sub2", text: note }) : null),
      h("span", { class: "st " + (colors[effect] || ""), text: effect }))));
  $("cover-n").textContent = ["막힘", "늦춤", "조건부", "기록만", "모듈 꺼짐", "조건 미충족"]
    .map((effect) => [effect, rows.filter(([, value]) => value === effect).length])
    .filter(([, count]) => count).map(([effect, count]) => `${effect} ${count}`).join(", ");
  const costs = ["미등록 프로그램은 모듈을 꺼도 검토에서 멈춥니다.", "고객 멤버 교체와 rent 수령자 지정에는 가드 제거 대기가 적용됩니다. 고객이 이상을 발견하면 취소를 요청하고 누구나 가드의 취소 표를 실행할 수 있습니다."];
  if (response === 0 && M("m_auth") === 2) costs.push("권한 변경을 거부합니다. 정책 완화에는 대기가 필요합니다.");
  if (response === 2 && M("m_auth") === 2) costs.push(
    "프로그램의 업그레이드 권한자는 정책 권한자가 교체 안건을 등록하고 대기가 끝나면 바꿀 수 있습니다. 프로그램 코드 업그레이드와 다른 권한 변경은 거부합니다.",
    "고객 키가 탈취돼도 등록 절차가 보호하려면 고객과 다른 담당자가 별도 키로 등록해야 합니다. 진단 결과에서 정책 권한자가 멀티시그 멤버인지 확인하세요. 가드는 키와 담당자의 분리를 강제하지 않습니다."
  );
  if (response === 1 && (M("m_auth") === 2 || M("m_token") === 2)) costs.push(`늦춤으로 판정한 안건은 ${pol.delay_secs}초 뒤 실행할 수 있습니다. 고객 멤버가 실행 전에 취소를 요청하면 실행이 멈춥니다.`);
  costs.push("가드를 설치하려면 바깥 금고의 승인 후 대기가 0초여야 합니다. 지출 한도 추가도 모든 모드에서 거부합니다.");
  if (M("m_proof") === 2) costs.push(`${fmtSol(pol.proof_threshold)} SOL을 초과하는 지급에는 지정 증명자의 서명이 필요합니다. 금액을 알 수 없는 등록 프로토콜 출금에도 적용됩니다.`);
  if (M("m_cap") === 2 && pol.new_dest_cap_lamports === 0) costs.push(
    `${pol.cap_window_secs}초 동안 총 ${fmtSol(pol.cap_lamports)} SOL을 초과하면 막힙니다. 새 주소 상한이 0이라 출금 주소록으로 동작합니다. 등록된 주소로만 SOL이 나가고, 등록 안 된 주소로 가는 SOL 지급은 증명자 서명이 붙어도 거부됩니다.`,
    `주소 등록은 정책 권한자가 CLI kova dest로 요청하고 정책 완화와 같은 대기(이 초안으로 ${(Math.max(pol.delay_secs, pol.exit_delay_secs, 86400) / 3600).toLocaleString("ko-KR", { maximumFractionDigits: 1 })}시간, 운영 최소 24시간)가 지나야 적용됩니다. 대기 중에는 취소할 수 있습니다. 토큰 출금은 주소록이 아니라 상한으로만 묶입니다.`);
  else if (M("m_cap") === 2) costs.push(`${pol.cap_window_secs}초 동안 총 ${fmtSol(pol.cap_lamports)} SOL, 새 주소 누적 ${fmtSol(pol.new_dest_cap_lamports)} SOL을 초과하면 막힙니다. 새 주소 상한이 0보다 크므로, 요구된 증명을 통과한 지급은 새 주소 상한에서 면제되고 전체 상한에는 합산됩니다.`);
  if (M("m_token") === 2) costs.push("처음 지급하는 토큰 계정에는 증명이 필요합니다. 토큰 위임은 거부합니다.");
  if (M("m_lookalike") === 2) costs.push("기존 주소와 앞뒤 8글자 중 같은 자리가 6개 이상인 새 주소로의 지급은 막힙니다.");
  if (pol.m_proof === 2 || pol.m_token === 2) costs.push("증명자가 중단되면 증명이 필요한 지급은 유효한 서명을 받을 때까지 멈춥니다.");
  costs.push(`가드 제거에는 고객 멤버의 요청과 ${pol.exit_delay_secs / 3600}시간의 대기가 필요합니다.`);
  $("cost").replaceChildren(...costs.map((c) => h("li", { text: c })));
  const mode = (v) => ["Off", "Observe", "Enforce"][v];
  $("policy-out").textContent = [
    "Policy {",
    `  m_auth: ${mode(pol.m_auth)},  auth_response: ${["Reject", "Delay", "RegisteredRotation"][response]},`,
    `  m_owner: ${mode(pol.m_owner)},`,
    `  m_config: ${mode(pol.m_config)},  min_time_lock: ${pol.min_time_lock},`,
    `  m_proof: ${mode(pol.m_proof)},  proof_threshold: ${pol.proof_threshold},`,
    `  m_cap: ${mode(pol.m_cap)},  cap_window_secs: ${pol.cap_window_secs},`,
    `         cap_lamports: ${pol.cap_lamports},`,
    `         new_dest_cap_lamports: ${pol.new_dest_cap_lamports},`,
    `  m_token: ${mode(pol.m_token)},  m_lookalike: ${mode(pol.m_lookalike)},`,
    `  delay_secs: ${pol.delay_secs},  exit_delay_secs: ${pol.exit_delay_secs},`,
    "}",
  ].filter(Boolean).join("\n");
}
$("policy-copy").addEventListener("click", () => copy($("policy-out").textContent));
$("auth-control").addEventListener("change", refreshPolicy);
function addControl(control) {
  const feedback = $("incident-feedback");
  if ($("policy-copy").disabled) {
    feedback.textContent = "정책 설정의 입력 오류를 먼저 수정하세요.";
    return;
  }
  try {
    pol = control === "profile" ? customerPolicy(pol, $("customer-profile").value) :
      applyIncidentControl(pol, control, Number($("incident-minutes").value));
    syncInputs();
    refreshPolicy();
    feedback.textContent = control === "invoice" ? "초안에 반영했습니다. 기존 수신자에게 보내는 소액 SOL 지급에도 증명이 필요합니다." :
      pol.auth_response === 2 ? `초안에 반영했습니다. 등록한 교체만 ${pol.delay_secs}초 대기 뒤 실행됩니다.` :
      pol.auth_response === 0 ? "초안에 반영했습니다. 권한 변경은 검토에서 거부합니다." :
        `초안에 반영했습니다. 권한 변경은 ${pol.delay_secs}초 대기합니다.`;
  } catch (error) { feedback.textContent = error.message; }
}
$("add-invoice-control").addEventListener("click", () => addControl("invoice"));
$("add-auth-control").addEventListener("click", () => addControl($("auth-control").value));
const profileNotes = {
  dao: "모든 SOL 지급에 증명을 요구합니다. 권한 변경은 기존 거부를 유지하고 대기 모드이면 최소 60분을 확보합니다.",
  validator: "모든 SOL 지급에 증명을 요구합니다. 권한 변경은 기존 거부를 유지하고 대기 모드이면 최소 240분을 확보합니다.",
  game: "모든 SOL 지급에 증명을 요구하며 권한 변경은 거부합니다. 정기 토큰 보상의 기존 증명 규칙을 유지합니다.",
  payments: "등록한 프로그램 권한자 교체는 최소 60분 대기 뒤 실행합니다. 미등록 교체와 프로그램 코드 업그레이드는 막습니다. 토큰 발행은 기존 대기 규칙을 따르며 양수 SOL 지급은 모두 증명이 필요합니다. 등록 기능이 포함된 가드 버전이 필요합니다.",
};
function showProfile() { $("profile-note").textContent = profileNotes[$("customer-profile").value]; }
showProfile();
$("customer-profile").addEventListener("change", showProfile);
$("apply-profile").addEventListener("click", () => addControl("profile"));
const readJson = id => JSON.parse($(id).value);
const todayKst = () => new Date(Date.now() + 9 * 3600000).toISOString().slice(0, 10);
let reviewedMonth = null;
function resetMonth() {
  reviewedMonth = null;
  $("month-verdict").textContent = "";
  $("occurrence-verdict").textContent = "";
  $("check-occurrence").disabled = true;
  $("save-month").disabled = true;
}
const schedulePrefix = "kova.reviewed-schedule.v1/";
function listSavedMonths(selected) {
  const select = $("saved-month");
  select.replaceChildren();
  try {
    for (const key of Object.keys(localStorage).filter(k => k.startsWith(schedulePrefix)).sort()) {
      const [month, vault] = key.slice(schedulePrefix.length).split("/");
      select.add(new Option(month + " / " + vault, key));
    }
  } catch {}
  if (selected) select.value = selected;
  $("restore-month").disabled = $("forget-month").disabled = !select.value;
}
listSavedMonths();
window.addEventListener("storage", () => listSavedMonths());
$("save-month").addEventListener("click", () => {
  if (!reviewedMonth) return;
  const key = schedulePrefix + reviewedMonth[0].pay_date.slice(0,7) + "/" + reviewedMonth[0].multisig;
  try {
    localStorage.setItem(key, JSON.stringify(reviewedMonth));
    listSavedMonths(key);
    $("month-verdict").textContent = "검토 목록을 이 브라우저에 저장했습니다.";
  } catch { $("month-verdict").textContent = "저장 공간에 접근할 수 없습니다. 현재 탭에서 목록을 사용할 수 있습니다."; }
});
$("restore-month").addEventListener("click", () => {
  resetMonth();
  try {
    const key = $("saved-month").value;
    const plan = JSON.parse(localStorage.getItem(key));
    if (!Array.isArray(plan) || !reviewPaymentMonth(plan, plan.map(x => ({...x,status:"approved"}))).matched ||
        key !== schedulePrefix + plan[0].pay_date.slice(0,7) + "/" + plan[0].multisig) throw Error();
    reviewedMonth = plan;
    $("monthly-list").value = JSON.stringify(plan,null,2);
    $("invoice-ledger").value = $("invoice-request").value = $("invoice-verdict").textContent = "";
    $("check-occurrence").disabled = false;
    $("month-verdict").textContent = "저장한 검토 목록을 불러왔습니다. 오늘 지급 요청과 독립 원장의 최신 상태를 입력하세요.";
  } catch { $("month-verdict").textContent = "저장 목록을 불러올 수 없습니다. 원본 목록과 승인 원장을 다시 대조하세요."; }
});
$("forget-month").addEventListener("click", () => {
  try {
    localStorage.removeItem($("saved-month").value);
    listSavedMonths();
    resetMonth();
    $("monthly-list").value = "";
    $("month-verdict").textContent = "선택한 검토 목록을 브라우저 저장소에서 지웠습니다.";
  } catch { $("month-verdict").textContent = "저장 목록을 지울 수 없습니다."; }
});
$("monthly-list").addEventListener("input", resetMonth);
$("review-month").addEventListener("click", () => {
  resetMonth();
  try {
    const plan = readJson("monthly-list");
    const result = reviewPaymentMonth(plan, readJson("invoice-ledger"));
    $("month-verdict").textContent = result.message;
    if (result.matched) {
      reviewedMonth = plan.map(({multisig, invoice_id, recipient, lamports, pay_date}) =>
        ({multisig, invoice_id, recipient, lamports, pay_date}));
      $("check-occurrence").disabled = false;
      $("save-month").disabled = false;
    }
  } catch { $("month-verdict").textContent = "월별 목록과 승인 원장의 JSON 형식을 확인하세요."; }
});
$("check-occurrence").addEventListener("click", () => {
  let matched = false;
  try { matched = matchScheduledPayment(readJson("invoice-request"), reviewedMonth, readJson("invoice-ledger"), todayKst()); } catch {}
  $("occurrence-verdict").textContent = matched ? "오늘 회차와 최신 원장이 일치합니다. 서명 전 회차를 원장에 예약하세요." : "증명 보류. 오늘 회차 또는 최신 승인 원장과 일치하지 않습니다.";
});
let registrationRevision = 0;
$("prepare-rotation").addEventListener("click", async () => {
  const revision = ++registrationRevision;
  try {
    const ix = await rotationRegistration(kova, readJson("rotation-request"), readJson("rotation-register"),
      todayKst(), Math.floor(Date.now() / 1000));
    if (revision === registrationRevision) $("rotation-ix").value = JSON.stringify(ix,null,2);
  } catch (e) { if (revision === registrationRevision) $("rotation-ix").value = e.message; }
});
for (const id of ["rotation-request", "rotation-register"]) {
  $(id).addEventListener("input", () => { registrationRevision++; $("rotation-ix").value = ""; });
  $(id).addEventListener("input", () => { $("rotation-verdict").textContent = ""; });
}
$("check-rotation").addEventListener("click", () => {
  let matched = false;
  try { matched = matchRotation(readJson("rotation-request"), readJson("rotation-register"), todayKst()); } catch {}
  if (pol.auth_response === 2 && pol.m_auth === 2) {
    $("rotation-verdict").textContent = matched ? "변경표가 일치합니다. 정책 권한자가 해당 안건을 가드에 등록해야 대기 후 실행할 수 있습니다." : "등록 보류. 이 정책에서 유효한 온체인 등록이 없는 교체는 대기가 끝나도 실행할 수 없습니다.";
    return;
  }
  $("rotation-verdict").textContent = matched ? "승인 변경표와 일치합니다. 대기 정책에서는 기한 후 실행할 수 있습니다." : "승인 근거를 확인할 수 없습니다. 대기 중인 안건은 고객 취소 요청과 가드 표 실행을 완료하세요.";
});
for (const id of ["invoice-request", "invoice-ledger"]) {
  $(id).addEventListener("input", () => {
    $("invoice-verdict").textContent = "";
    $("occurrence-verdict").textContent = "";
    if (id === "invoice-ledger" && reviewedMonth) $("month-verdict").textContent = "검토한 월별 목록을 유지합니다. 지급 회차 확인에는 변경된 최신 원장을 사용합니다.";
  });
}
$("check-invoice").addEventListener("click", () => {
  try {
    const result = reconcileInvoice(JSON.parse($("invoice-request").value), JSON.parse($("invoice-ledger").value));
    $("invoice-verdict").textContent = (result.matched ? "대조 일치. " : "증명 보류. ") + result.message;
  } catch { $("invoice-verdict").textContent = "증명 보류. 지급 요청과 원장의 JSON 형식을 확인하세요."; }
});
syncInputs();
refreshPolicy();
