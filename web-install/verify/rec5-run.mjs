// 덱 영상 녹화 (5단계판): 공개 진단 사이트에서 가드 없는 기존 Squads 를 진단하고, 설치 웹 5단계를 실제 devnet 거래로 끝까지 진행한 뒤,
// 완료 화면의 "새 금고 진단"으로 공개 사이트에서 새 금고를 진단하는 장면까지 한 번에 녹화한다.
// 지갑 자리는 verify/rec-wallet.js 의 시험 지갑 (시험 키 A, B). 설치 거래는 모두 devnet 실거래다.
// 브라우저는 이 컴퓨터의 Chrome 을 임시 프로필로 따로 띄워 DevTools 프로토콜로 조작한다 (사용자 프로필과 무관).
//
// 쓰는 법 (web-install 폴더에서):
//   node verify/rec5-run.mjs --payer <devnet 지불자 키 파일> [--before <가드 없는 Squads 주소>] [--site https://kova-guard.vercel.app/]
// 결과: records/rec5-<시각>/ 에 프레임 목록(frames.json), 장면 시각(scenes.json), 녹화 영상(rec5.mp4, ffmpeg), 기록(README.md).
// 지불자 키는 시험 키 A, B 를 채우고 남은 SOL 을 돌려받는 데만 쓴다. 키 파일 내용은 출력하지 않는다.
import { spawn, spawnSync } from "node:child_process";
import { createServer } from "node:http";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { build } from "esbuild";
import { Connection, Keypair, PublicKey, SystemProgram } from "@solana/web3.js";
import { DEVNET_GENESIS, GUARD_PROGRAM_ID } from "../src/kova.js";
import * as flow from "../src/flow.js";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const argv = process.argv.slice(2);
const opt = (n, d) => { const i = argv.indexOf(n); return i >= 0 ? argv[i + 1] : d; };
const RPC = opt("--rpc", process.env.KOVA_RPC || "https://api.devnet.solana.com");
const PAYER_PATH = opt("--payer", "");
const BEFORE = opt("--before", "8bFLM1K8yMbQr9Z8pbJ7kt2TsWq1fNDvvkXjUZD95roP"); // 12-13 녹화에서 만든 가드 없는 Squads 2-of-2
const SITE = opt("--site", "https://kova-guard.vercel.app/");
const PORT = Number(opt("--port", "5176"));
const CDP_PORT = Number(opt("--cdp-port", "9337"));
const CHROME = opt("--chrome", process.platform === "darwin" ? "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" : "C:/Program Files/Google/Chrome/Application/chrome.exe");
const W = 1440, H = 810, DSF = 4 / 3; // 프레임 1920x1080

const kstNow = () => new Date(Date.now() + 9 * 3600e3);
const stamp = kstNow().toISOString().slice(0, 19).replace(/[-:]/g, "").replace("T", "-");
const OUT = here(`../records/rec5-${stamp}/`);
const FRAMES = here(`./.cache/rec5-frames-${stamp}/`);
const KEYS = here(`./.cache/rec5-keys-${stamp}/`);
for (const d of [OUT, FRAMES, KEYS]) mkdirSync(d, { recursive: true });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const ex = (s) => `https://explorer.solana.com/tx/${s}?cluster=devnet`;
const exA = (a) => `https://explorer.solana.com/address/${a}?cluster=devnet`;

const retryFetch = async (url, init) => {
  for (let i = 0; ; i++) {
    let res;
    try { res = await fetch(url, init); } catch (e) { if (i >= 8) throw e; await sleep(1000 * (i + 1)); continue; }
    if (res.status !== 429 || i >= 8) return res;
    await sleep(Math.min(20000, 2000 * 2 ** i));
  }
};
const conn = new Connection(RPC, { commitment: "confirmed", fetch: retryFetch, disableRetryOnRateLimit: true });
if ((await conn.getGenesisHash()) !== DEVNET_GENESIS) { console.error("devnet 이 아니에요. 멈춥니다."); process.exit(2); }
if (!PAYER_PATH || !existsSync(PAYER_PATH)) { console.error("--payer <devnet 지불자 키 파일> 이 필요해요."); process.exit(2); }
const payer = Keypair.fromSecretKey(Uint8Array.from(JSON.parse(readFileSync(PAYER_PATH, "utf8"))));
const kpWallet = (kp) => ({ publicKey: kp.publicKey, signTransaction: async (tx) => { tx.sign([kp]); return tx; } });

// ---------------------------------------------------------------- 시험 키 A, B 와 충전
const A = Keypair.generate(), B = Keypair.generate();
writeFileSync(KEYS + "A.json", JSON.stringify(Array.from(A.secretKey)));
writeFileSync(KEYS + "B.json", JSON.stringify(Array.from(B.secretKey)));
console.log(`멤버 A ${A.publicKey.toBase58()}\n멤버 B ${B.publicKey.toBase58()}\n지불자 ${payer.publicKey.toBase58()}`);
const fundSig = await flow.sendTx({ conn, wallet: kpWallet(payer), preflight: true }, { ixs: [
  SystemProgram.transfer({ fromPubkey: payer.publicKey, toPubkey: A.publicKey, lamports: 150_000_000 }),
  SystemProgram.transfer({ fromPubkey: payer.publicKey, toPubkey: B.publicKey, lamports: 30_000_000 }),
] });
console.log(`충전 ${ex(fundSig)}`);

// ---------------------------------------------------------------- 설치 화면 서버 (127.0.0.1, RPC 는 devnet 으로 전달)
const bundle = here(`./.cache/rec5-${stamp}.js`);
await build({ entryPoints: [here("./rec-wallet.js")], bundle: true, format: "esm", platform: "browser", target: "chrome110", outfile: bundle, inject: [here("../src/shim.js")], define: { global: "globalThis" }, logLevel: "warning" });
const page = readFileSync(here("../index.html"), "utf8").replace(/<script[^>]*src="dist\/app\.js"[^>]*><\/script>/, '<script type="module" src="rec.js"></script>');
if (!page.includes("rec.js")) { console.error("index.html 에서 dist/app.js 스크립트 줄을 찾지 못했어요."); process.exit(2); }
const server = createServer(async (req, res) => {
  const url = new URL(req.url, "http://x");
  const send = (code, type, body) => { res.writeHead(code, { "content-type": type, "cache-control": "no-store" }); res.end(body); };
  try {
    if (url.pathname === "/" || url.pathname === "/install/") return send(200, "text/html; charset=utf-8", page);
    if (url.pathname.endsWith("/app.css")) return send(200, "text/css; charset=utf-8", readFileSync(here("../app.css")));
    if (url.pathname.endsWith("/rec.js")) return send(200, "text/javascript; charset=utf-8", readFileSync(bundle));
    if (url.pathname === "/rec/keys") return send(200, "application/json", JSON.stringify({ A: Array.from(A.secretKey), B: Array.from(B.secretKey) }));
    if (req.method === "POST" && url.pathname === "/rpc") {
      const parts = []; for await (const p of req) parts.push(p);
      const r = await retryFetch(RPC, { method: "POST", headers: { "content-type": "application/json" }, body: Buffer.concat(parts) });
      return send(r.status, "application/json", Buffer.from(await r.arrayBuffer()));
    }
    send(404, "text/plain", "없음");
  } catch (e) { send(500, "text/plain", String(e)); }
});
await new Promise((r) => server.listen(PORT, "127.0.0.1", r));

// ---------------------------------------------------------------- Chrome
const profile = here(`./.cache/rec5-chrome-${stamp}/`);
const chrome = spawn(CHROME, [`--remote-debugging-port=${CDP_PORT}`, `--user-data-dir=${profile}`, "--headless=new", "--no-first-run", "--no-default-browser-check", "--disable-extensions", "--hide-scrollbars", `--window-size=${W},${H}`, "about:blank"], { stdio: "ignore" });
let targets;
for (let i = 0; i < 80; i++) { try { targets = await (await fetch(`http://127.0.0.1:${CDP_PORT}/json/list`)).json(); if (targets.some((t) => t.type === "page")) break; } catch {} await sleep(250); }
const ws = new WebSocket(targets.find((t) => t.type === "page").webSocketDebuggerUrl);
await new Promise((r) => (ws.onopen = r));
let mid = 0; const pend = new Map(); const listeners = [];
ws.onmessage = (e) => { const m = JSON.parse(e.data); if (m.id && pend.has(m.id)) { const p = pend.get(m.id); pend.delete(m.id); m.error ? p.rej(new Error(m.error.message)) : p.res(m.result); } else listeners.forEach((f) => f(m)); };
const cdp = (method, params = {}) => new Promise((res, rej) => { const i = ++mid; pend.set(i, { res, rej }); ws.send(JSON.stringify({ id: i, method, params })); });
const js = async (expr) => {
  const r = await cdp("Runtime.evaluate", { expression: `(async () => { ${expr} })()`, awaitPromise: true, returnByValue: true });
  if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description || r.exceptionDetails.text);
  return r.result.value;
};
await cdp("Page.enable"); await cdp("Runtime.enable");
await cdp("Emulation.setDeviceMetricsOverride", { width: W, height: H, deviceScaleFactor: DSF, mobile: false });

const frameList = [];
let recording = false;
listeners.push((m) => {
  if (m.method !== "Page.screencastFrame") return;
  cdp("Page.screencastFrameAck", { sessionId: m.params.sessionId }).catch(() => {});
  if (!recording) return;
  const f = `${String(frameList.length).padStart(5, "0")}.jpg`;
  writeFileSync(FRAMES + f, Buffer.from(m.params.data, "base64"));
  frameList.push({ f, t: Date.now() / 1000 });
});
const scenes = [];
const scene = (name) => { scenes.push({ name, t: Date.now() / 1000 }); console.log(`장면 ${name}`); };
const waits = []; // 거래 확정을 기다린 구간 (영상에서 줄인다)
const go = async (url, readyExpr, ms = 60000) => {
  await cdp("Page.navigate", { url });
  const t = Date.now();
  while (Date.now() - t < ms) { await sleep(300); try { if (await js(`return !!(${readyExpr});`)) return; } catch {} }
  throw new Error("화면이 뜨지 않았어요: " + url);
};
const helpers = `
  window.$$ = (id) => document.getElementById(id);
  window.W = (ms) => new Promise((r) => setTimeout(r, ms));
  window.idle = async (ms = 180000) => { const t = Date.now(); await W(400); while (Date.now() - t < ms) { const e = document.querySelector(".msg.err"); if (e && e.textContent.trim()) throw new Error(e.textContent.trim()); if (!document.querySelector(".msg.busy")) return; await W(250); } throw new Error("기다림 시간 초과"); };
  window.typeIn = async (el, v) => { el.focus(); for (let k = 0; k <= v.length; k += 3) { el.value = v.slice(0, k); await W(22); } el.value = v; el.dispatchEvent(new Event("input", { bubbles: true })); };`;
const timed = async (expr) => { const t0 = Date.now() / 1000; const r = await js(expr); const s = await js(`return window.__rec?.lastSignedAt || 0;`).catch(() => 0); if (s) waits.push([Math.max(t0, s / 1000), Date.now() / 1000]); return r; };

let failed = null, S = {}, diagAfter = "", diagBefore = "";
recording = true;
await cdp("Page.startScreencast", { format: "jpeg", quality: 85, maxWidth: 1920, maxHeight: 1080, everyNthFrame: 1 });
try {
  // 1 공개 사이트에서 가드 없는 기존 Squads 진단
  await go(SITE, `document.getElementById("addr") && document.getElementById("go")`);
  await js(helpers + `
    $$("rpc").value = "https://api.devnet.solana.com"; $$("guard-program").value = ${JSON.stringify(GUARD_PROGRAM_ID.toBase58())}; $$("vault-indexes").value = "0";
    if ($$("advanced")) $$("advanced").open = false;`);
  scene("진단 전");
  await sleep(1200);
  await js(`await typeIn($$("addr"), ${JSON.stringify(BEFORE)}); await W(500); $$("go").click();`);
  diagBefore = await js(`for (let i = 0; i < 240; i++) { const r = $$("result"); if (r && !r.hidden && /\\/100/.test(r.innerText)) { await W(600); return r.innerText.replace(/\\s+/g, " ").slice(0, 160); } await W(250); } throw new Error("진단 결과가 나오지 않았어요");`);
  scene("진단 전 결과");
  await js(`$$("result").scrollIntoView({ behavior: "smooth", block: "start" }); await W(3200); window.scrollTo({ top: 0, behavior: "smooth" }); await W(1200); const b = $$("install-open"); b.scrollIntoView({ behavior: "smooth", block: "center" }); await W(1300); b.focus(); await W(700);`);
  // 2 설치 웹 (같은 화면 코드를 devnet 에 붙여 녹화)
  // 주소를 / 로 열어야 완료 화면의 "새 금고 진단"이 공개 사이트(PUBLIC_DIAG)로 간다
  await go(`http://127.0.0.1:${PORT}/`, `window.__rec && document.getElementById("btnPrepare") && /테스트 전용/.test(document.getElementById("net")?.innerText || "")`);
  await js(helpers);
  scene("설치 준비");
  await sleep(900);
  await js(`document.querySelector('[data-path=new]').click(); await W(900); await typeIn($$("inB"), window.__rec.pub("B")); await W(600);`);
  await timed(`for (let k = 0; k < 3 && document.body.dataset.step !== "modules"; k++) { $$("btnPrepare").click(); await idle(); await W(700); } if (document.body.dataset.step !== "modules") throw new Error("모듈 고르기로 넘어가지 못했어요: " + ($$("prepMsg")?.innerText || ""));`);
  scene("모듈 고르기");
  await js(`await W(900); const b = document.querySelector('#modRows button[data-m="6"][data-v="1"]'); b.scrollIntoView({ behavior: "smooth", block: "center" }); await W(900); b.click(); await W(1300); $$("btnModules").scrollIntoView({ behavior: "smooth", block: "center" }); await W(700); $$("btnModules").click(); await idle(); await W(600);`);
  scene("확인");
  await js(`window.scrollTo({ top: 0, behavior: "smooth" }); await W(2200); $$("btnConfirm").scrollIntoView({ behavior: "smooth", block: "center" }); await W(800); $$("btnConfirm").click(); await W(1000);`);
  scene("서명");
  for (let k = 0; k < 3; k++) await timed(`$$("btnSign").click(); await idle(); await W(500);`);
  await js(`window.__rec.use("B"); await W(1500);`);
  for (let k = 0; k < 2 && !(await js(`return /가드 설치 확인/.test($$("h-done")?.textContent || "") && document.body.dataset.step === "done";`)); k++) await timed(`$$("btnSign").click(); await idle(); await W(800);`);
  await js(`for (let i = 0; i < 240; i++) { if (/설치값과 일치/.test($$("doneLines")?.textContent || "")) return; await W(250); } throw new Error("완료 화면에서 설치값 일치를 확인하지 못했어요: " + ($$("doneMsg")?.innerText || ""));`);
  scene("완료");
  await js(`window.scrollTo({ top: 0, behavior: "smooth" }); await W(2600); $$("btnDiag").scrollIntoView({ behavior: "smooth", block: "center" }); await W(1200); $$("btnDiag").focus(); await W(600);`);
  S = await js(`return JSON.parse(localStorage.getItem("kova-web-install-v2") || "{}");`);
  const diagHref = await js(`return $$("btnDiag").href;`);
  if (!diagHref.startsWith(SITE + "#diag=")) throw new Error("새 금고 진단 주소가 공개 사이트가 아니에요: " + diagHref);
  // 3 공개 사이트에서 새 금고 진단
  await go(diagHref, `document.getElementById("result")`);
  await js(helpers);
  scene("진단 후");
  diagAfter = await js(`for (let i = 0; i < 240; i++) { const r = $$("result"); if (r && !r.hidden && /\\/100/.test(r.innerText)) { await W(600); return r.innerText.replace(/\\s+/g, " ").slice(0, 160); } await W(250); } throw new Error("새 금고 진단 결과가 나오지 않았어요");`);
  scene("진단 후 결과");
  await js(`$$("result").scrollIntoView({ behavior: "smooth", block: "start" }); await W(3500);`);
  scene("끝");
} catch (e) {
  failed = e.message;
  console.error("멈춤: " + failed);
}
recording = false;
await cdp("Page.stopScreencast").catch(() => {});
try { if (!S.outer) S = await js(`return JSON.parse(localStorage.getItem("kova-web-install-v2") || "{}");`); } catch {}
ws.close(); chrome.kill(); server.close();

// ---------------------------------------------------------------- 영상 (ffmpeg, 거래 확정 대기는 최대 1.8초로 줄임)
writeFileSync(OUT + "frames.json", JSON.stringify({ frames: frameList, waits, scenes }, null, 1));
const out = (t) => { let s = t; for (const [a, b] of waits) { if (t <= a) break; const L = b - a, K = Math.min(L, 1.8); if (t >= b) s -= L - K; else s -= (t - a) * (1 - K / L); } return s; };
const t0 = frameList[0]?.t || 0;
writeFileSync(OUT + "scenes.json", JSON.stringify(scenes.map((s) => ({ name: s.name, at: +(out(s.t) - out(t0)).toFixed(2) })), null, 1));
let video = null;
if (frameList.length > 10) {
  const lines = ["ffconcat version 1.0"];
  frameList.forEach((fr, i) => {
    const next = frameList[i + 1];
    const d = next ? Math.max(0.001, Math.min(out(next.t) - out(fr.t), 4)) : 1.5;
    lines.push(`file '${FRAMES}${fr.f}'`, `duration ${d.toFixed(3)}`);
  });
  lines.push(`file '${FRAMES}${frameList.at(-1).f}'`);
  writeFileSync(FRAMES + "list.ffconcat", lines.join("\n"));
  const r = spawnSync("ffmpeg", ["-y", "-loglevel", "error", "-safe", "0", "-f", "concat", "-i", FRAMES + "list.ffconcat", "-vf", "scale=1920:1080:force_original_aspect_ratio=decrease,pad=1920:1080:(ow-iw)/2:(oh-ih)/2,fps=30,format=yuv420p", "-c:v", "libx264", "-crf", "18", OUT + "rec5.mp4"], { encoding: "utf8" });
  if (r.status === 0) video = "rec5.mp4"; else console.error("ffmpeg 실패: " + r.stderr);
}

// ---------------------------------------------------------------- 체인에서 다시 확인, 남은 SOL 회수, 기록
let done = null;
if (S.outer) { try { done = await flow.readInstalled(conn, S.outer); } catch (e) { done = { error: e.message }; } }
const back = [];
for (const [n, kp] of [["A", A], ["B", B]]) {
  try {
    const bal = await conn.getBalance(kp.publicKey);
    if (bal > 10000) back.push([n, bal - 5000, await flow.sendTx({ conn, wallet: kpWallet(kp), preflight: false }, { ixs: [SystemProgram.transfer({ fromPubkey: kp.publicKey, toPubkey: payer.publicKey, lamports: bal - 5000 })] })]);
  } catch (e) { console.error(`${n} 회수 실패: ${e.message}`); }
}
const L = [];
L.push(`# 덱 영상 녹화 기록 ${stamp} (devnet 실거래, 설치 웹 5단계)`, "");
L.push("`web-install/verify/rec5-run.mjs` 가 공개 진단 사이트와 설치 웹 5단계 화면을 차례로 녹화한 기록입니다. 설치 화면은 무대 화면 코드(index.html, src/app.js)를 devnet 에 붙인 것이고, 지갑 자리는 시험 지갑(시험 키 A, B)이 서명했습니다. 거래는 모두 devnet 실거래입니다. 영상에서는 거래 확정을 기다린 구간을 최대 1.8초로 줄였습니다.", "");
L.push(`- 결과: ${failed ? "멈춤, " + failed : "끝까지 진행"}`);
L.push(`- 공개 사이트: ${SITE}`);
L.push(`- 진단 전 (가드 없는 Squads ${BEFORE}): ${diagBefore}`);
L.push(`- 진단 후 (새 금고 ${S.outer || "없음"}): ${diagAfter}`);
L.push(`- 가드: ${exA(GUARD_PROGRAM_ID.toBase58())}`);
L.push(`- 멤버 A: ${exA(A.publicKey.toBase58())}`, `- 멤버 B: ${exA(B.publicKey.toBase58())}`);
if (S.council) L.push(`- 승인용 Squads: ${exA(S.council)}`);
if (S.outer) L.push(`- 바깥 멀티시그: ${exA(S.outer)}`);
L.push(`- 충전: ${ex(fundSig)}`);
for (const [k, v] of Object.entries(S.sigs || {})) for (const s of [].concat(v)) if (typeof s === "string" && s.length > 60) L.push(`- 거래 ${k}: ${ex(s)}`);
L.push(`- 서명 순서: ${(await Promise.resolve(null)) ?? ""}`.replace(/: $/, ": 화면 기록 참고"));
L.push(`- 체인 재확인: ${JSON.stringify(done, (k, v) => (typeof v === "bigint" ? v.toString() : v)).slice(0, 400)}`);
for (const [n, l, s] of back) L.push(`- 회수 ${n}: ${(l / 1e9).toFixed(6)} SOL ${ex(s)}`);
L.push(`- 영상: ${video || "없음"}, 장면 시각은 scenes.json`);
writeFileSync(OUT + "README.md", L.join("\n") + "\n");
console.log(`기록 ${OUT}README.md`);
process.exit(failed ? 1 : 0);
