// 녹화와 캡처: 무대 화면을 실제 devnet 에 붙여 1~7단계를 끝까지 진행하며 화면을 녹화하고 덱용 캡처를 3배 해상도로 찍는다.
// 지갑 자리는 verify/rec-wallet.js 의 시험 지갑 (시험 키 A, B). 거래는 모두 devnet 실거래다.
// 브라우저는 이 컴퓨터의 Chrome 을 임시 프로필로 따로 띄워 DevTools 프로토콜로 조작한다 (사용자 프로필과 무관).
//
// 쓰는 법 (web-install 폴더에서):
//   node verify/rec-run.mjs --payer <devnet 지불자 키 파일>
// 결과: records/rec-<시각>/ 에 덱 캡처, 단계별 캡처, 화면 녹화, records/devnet-rec-<시각>.md 에 탐색기 링크 기록.
// 지불자 키는 시험 키 A, B 를 채우고 남은 SOL 을 돌려받는 데만 쓴다. 키 파일 내용은 출력하지 않는다.
import { spawn, spawnSync } from "node:child_process";
import { createServer } from "node:http";
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { build } from "esbuild";
import { Connection, Keypair, PublicKey, SystemProgram } from "@solana/web3.js";
import { DEVNET_GENESIS, GUARD_PROGRAM_ID, sol } from "../src/kova.js";
import * as flow from "../src/flow.js";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const argv = process.argv.slice(2);
const opt = (n, d) => { const i = argv.indexOf(n); return i >= 0 ? argv[i + 1] : d; };
const RPC = opt("--rpc", process.env.KOVA_RPC || "https://api.devnet.solana.com");
const PAYER_PATH = opt("--payer", "");
const PORT = Number(opt("--port", "5175"));
const CDP_PORT = Number(opt("--cdp-port", "9333"));
const CHROME = opt("--chrome", "C:/Program Files/Google/Chrome/Application/chrome.exe");
const KOVA_EXE = here("../../target/release/kova.exe");
const W = 1440, H = 900, DSF = 3;

const kstNow = () => new Date(Date.now() + 9 * 3600e3);
const stamp = kstNow().toISOString().slice(0, 19).replace(/[-:]/g, "").replace("T", "-");
const OUT = here(`../records/rec-${stamp}/`);
const FRAMES = here(`./.cache/rec-frames-${stamp}/`);
const KEYS = here(`./.cache/rec-keys-${stamp}/`);
for (const d of [OUT, OUT + "steps/", FRAMES, KEYS]) mkdirSync(d, { recursive: true });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const ex = (s) => `https://explorer.solana.com/tx/${s}?cluster=devnet`;
const exA = (a) => `https://explorer.solana.com/address/${a}?cluster=devnet`;

// ---------------------------------------------------------------- devnet 연결 (끊김과 429 는 쉬었다가 다시)
const retryFetch = async (url, init) => {
  for (let i = 0; ; i++) {
    let res;
    try { res = await fetch(url, init); }
    catch (e) { if (i >= 8) throw e; await sleep(1000 * (i + 1)); continue; }
    if (res.status !== 429 || i >= 8) return res;
    await sleep(Math.min(20000, 2000 * 2 ** i));
  }
};
const conn = new Connection(RPC, { commitment: "confirmed", fetch: retryFetch, disableRetryOnRateLimit: true });
if ((await conn.getGenesisHash()) !== DEVNET_GENESIS) { console.error("devnet 이 아니에요. 멈춥니다."); process.exit(2); }
if (!PAYER_PATH || !existsSync(PAYER_PATH)) { console.error("--payer <devnet 지불자 키 파일> 이 필요해요."); process.exit(2); }
const loadKey = (p) => Keypair.fromSecretKey(Uint8Array.from(JSON.parse(readFileSync(p, "utf8"))));
const payer = loadKey(PAYER_PATH);
const kpWallet = (kp) => ({ publicKey: kp.publicKey, signTransaction: async (tx) => { tx.sign([kp]); return tx; } });
const progAcc = await conn.getAccountInfo(GUARD_PROGRAM_ID);
const pd = await conn.getAccountInfo(new PublicKey(progAcc.data.subarray(4, 36)));
const deploySlot = pd.data.readBigUInt64LE(4).toString();

// ---------------------------------------------------------------- 시험 키 A, B 와 충전
const A = Keypair.generate(), B = Keypair.generate();
writeFileSync(KEYS + "A.json", JSON.stringify(Array.from(A.secretKey)));
writeFileSync(KEYS + "B.json", JSON.stringify(Array.from(B.secretKey)));
console.log(`멤버 A ${A.publicKey.toBase58()}\n멤버 B ${B.publicKey.toBase58()}\n가드 ${GUARD_PROGRAM_ID.toBase58()} 배포 슬롯 ${deploySlot}`);
const fundSig = await flow.sendTx({ conn, wallet: kpWallet(payer), preflight: true }, { ixs: [
  SystemProgram.transfer({ fromPubkey: payer.publicKey, toPubkey: A.publicKey, lamports: 150_000_000 }),
  SystemProgram.transfer({ fromPubkey: payer.publicKey, toPubkey: B.publicKey, lamports: 30_000_000 }),
] });
console.log(`충전 ${ex(fundSig)}`);

// ---------------------------------------------------------------- 녹화 서버 (127.0.0.1)
const bundle = here(`./.cache/rec-${stamp}.js`);
await build({ entryPoints: [here("./rec-wallet.js")], bundle: true, format: "esm", platform: "browser", target: "chrome110", outfile: bundle, inject: [here("../src/shim.js")], define: { global: "globalThis" }, logLevel: "warning" });
const page = readFileSync(here("../index.html"), "utf8").replace('<script src="dist/app.js"></script>', '<script type="module" src="rec.js"></script>');
const encodeHtml = `<!doctype html><meta charset="utf-8"><body style="margin:0;background:#000"><canvas id="c"></canvas><script type="module">
const list = await (await fetch("/frames/list")).json();
const load = (f) => new Promise((r) => { const i = new Image(); i.onload = () => r(i); i.src = "/frames/" + f; });
const first = await load(list.frames[0].f);
const c = document.getElementById("c"); c.width = first.naturalWidth; c.height = first.naturalHeight;
const g = c.getContext("2d");
const types = ["video/mp4;codecs=avc1.640028", "video/mp4", "video/webm;codecs=vp9", "video/webm"];
const mime = types.find((t) => MediaRecorder.isTypeSupported(t));
const rec = new MediaRecorder(c.captureStream(30), { mimeType: mime, videoBitsPerSecond: 10e6 });
const chunks = []; rec.ondataavailable = (e) => e.data.size && chunks.push(e.data);
// 시간 줄이기: 거래 확정을 기다리는 구간은 최대 1.8초로 줄인다
const segs = list.waits;
const out = (t) => { let s = t; for (const [a, b] of segs) { if (t <= a) break; const L = b - a, K = Math.min(L, 1.8); if (t >= b) s -= L - K; else s -= (t - a) * (1 - K / L); } return s; };
rec.start(200);
for (let i = 0; i < list.frames.length; i++) {
  const img = i ? await load(list.frames[i].f) : first;
  g.drawImage(img, 0, 0, c.width, c.height);
  let gap = i + 1 < list.frames.length ? out(list.frames[i + 1].t) - out(list.frames[i].t) : 2.5;
  gap = Math.max(0, Math.min(gap, 4));
  const end = performance.now() + gap * 1000;
  while (performance.now() < end) { await new Promise((r) => setTimeout(r, Math.min(100, end - performance.now()))); g.drawImage(img, 0, 0, c.width, c.height); }
}
rec.stop();
await new Promise((r) => (rec.onstop = r));
const ext = mime.startsWith("video/mp4") ? "mp4" : "webm";
await fetch("/save/install-1-7." + ext, { method: "POST", body: new Blob(chunks, { type: mime }) });
window.__encDone = ext;
</script>`;
let waits = [];
const server = createServer(async (req, res) => {
  const url = new URL(req.url, "http://x");
  const send = (code, type, body) => { res.writeHead(code, { "content-type": type, "cache-control": "no-store" }); res.end(body); };
  try {
    if (url.pathname === "/") return send(200, "text/html; charset=utf-8", page);
    if (url.pathname === "/app.css") return send(200, "text/css; charset=utf-8", readFileSync(here("../app.css")));
    if (url.pathname === "/rec.js") return send(200, "text/javascript; charset=utf-8", readFileSync(bundle));
    if (url.pathname === "/rec/keys") return send(200, "application/json", JSON.stringify({ A: Array.from(A.secretKey), B: Array.from(B.secretKey) }));
    if (url.pathname === "/encode") return send(200, "text/html; charset=utf-8", encodeHtml);
    if (url.pathname === "/frames/list") return send(200, "application/json", JSON.stringify({ frames: frameList, waits }));
    if (url.pathname.startsWith("/frames/")) return send(200, "image/jpeg", readFileSync(FRAMES + url.pathname.slice(8)));
    if (req.method === "POST" && url.pathname.startsWith("/save/")) {
      const parts = []; for await (const p of req) parts.push(p);
      writeFileSync(OUT + url.pathname.slice(6), Buffer.concat(parts));
      return send(200, "text/plain", "ok");
    }
    if (req.method === "POST" && url.pathname === "/rpc") {
      const parts = []; for await (const p of req) parts.push(p);
      const r = await retryFetch(RPC, { method: "POST", headers: { "content-type": "application/json" }, body: Buffer.concat(parts) });
      return send(r.status, "application/json", Buffer.from(await r.arrayBuffer()));
    }
    send(404, "text/plain", "없음");
  } catch (e) { send(500, "text/plain", String(e)); }
});
await new Promise((r) => server.listen(PORT, "127.0.0.1", r));

// ---------------------------------------------------------------- Chrome (임시 프로필, 화면 없이)
const profile = here(`./.cache/rec-chrome-${stamp}/`);
const chrome = spawn(CHROME, [`--remote-debugging-port=${CDP_PORT}`, `--user-data-dir=${profile}`, "--headless=new", "--no-first-run", "--no-default-browser-check", "--disable-extensions", `--window-size=${W},${H}`, "about:blank"], { stdio: "ignore" });
let targets;
for (let i = 0; i < 40; i++) { try { targets = await (await fetch(`http://127.0.0.1:${CDP_PORT}/json/list`)).json(); if (targets.some((t) => t.type === "page")) break; } catch {} await sleep(250); }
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
const consoleLines = [];
listeners.push((m) => { if (m.method === "Runtime.consoleAPICalled") consoleLines.push(m.params.args.map((a) => a.value ?? a.description).join(" ")); if (m.method === "Runtime.exceptionThrown") consoleLines.push("예외 " + (m.params.exceptionDetails.exception?.description || m.params.exceptionDetails.text)); });
await cdp("Page.enable"); await cdp("Runtime.enable");
await cdp("Emulation.setDeviceMetricsOverride", { width: W, height: H, deviceScaleFactor: DSF, mobile: false });

// 녹화: 화면이 바뀔 때마다 오는 프레임을 디스크에 쌓는다
const frameList = [];
let recording = false;
listeners.push(async (m) => {
  if (m.method !== "Page.screencastFrame") return;
  cdp("Page.screencastFrameAck", { sessionId: m.params.sessionId }).catch(() => {});
  if (!recording) return;
  const f = `${String(frameList.length).padStart(5, "0")}.jpg`;
  writeFileSync(FRAMES + f, Buffer.from(m.params.data, "base64"));
  frameList.push({ f, t: m.params.metadata.timestamp });
});

const shot = async (name, sel, { hideBar = true } = {}) => {
  if (hideBar) await js(`window.__rec.bar(false); await new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)));`);
  let params = { format: "png" };
  if (sel) {
    const r = await js(`const e = document.querySelector(${JSON.stringify(sel)}); const b = e.getBoundingClientRect(); return { x: b.left + scrollX, y: b.top + scrollY, width: b.width, height: b.height };`);
    const pad = 16;
    params = { format: "png", captureBeyondViewport: true, clip: { x: Math.max(0, r.x - pad), y: Math.max(0, r.y - pad), width: r.width + pad * 2, height: r.height + pad * 2, scale: 1 } };
  }
  if (sel) await js(`document.querySelector(".top").style.position = "static";`);
  const { data } = await cdp("Page.captureScreenshot", params);
  if (sel) await js(`document.querySelector(".top").style.position = "";`);
  writeFileSync(OUT + name, Buffer.from(data, "base64"));
  if (hideBar) await js(`window.__rec.bar(true);`);
  console.log(`캡처 ${name}`);
};

await cdp("Page.navigate", { url: `http://127.0.0.1:${PORT}/` });
await js(`for (let i = 0; i < 200; i++) { if (window.__rec && /devnet/.test(document.getElementById("net")?.innerText || "") && document.getElementById("btnConnect")) return; await new Promise(r => setTimeout(r, 200)); } throw new Error("화면이 devnet 에 붙지 않았어요");`);
// 화면 안에서 쓸 도우미
await js(`
  const $ = (id) => document.getElementById(id);
  const sleep = (ms) => new Promise(r => setTimeout(r, ms));
  const txt = (id) => ($(id)?.innerText || "").trim().replace(/\\s+/g, " ");
  window.__d = {
    sleep, txt,
    async show(id) { $(id).scrollIntoView({ behavior: "smooth", block: "center" }); await sleep(1100); },
    async until(id, re, ms = 150000) {
      const t = Date.now();
      while (Date.now() - t < ms) {
        const el = $(id); const s = txt(id);
        if (re.test(s)) return s;
        if (el && /err/.test(el.className) && s) throw new Error(id + ": " + s);
        await sleep(250);
      }
      throw new Error(id + " 기다림 시간 초과: " + txt(id));
    },
    // 앞 단계 뒤 화면이 devnet 을 읽는 동안 버튼이 잠겨 있으면 풀릴 때까지 기다렸다 누른다
    async click(id) { const b = $(id); for (let i = 0; b.disabled && i < 240; i++) await sleep(250); if (b.disabled) throw new Error(id + " 버튼이 잠긴 채 풀리지 않아요"); b.focus(); await sleep(350); b.click(); },
  };`);

recording = true;
await cdp("Page.startScreencast", { format: "jpeg", quality: 82, maxWidth: 1920, maxHeight: 1200, everyNthFrame: 1 });
await sleep(1500);
const steps = [];
const markWait = async (from) => { const signedAt = await js(`return window.__rec.lastSignedAt || 0;`); waits.push([Math.max(from, signedAt) / 1000, Date.now() / 1000]); };
const run = async (name, body) => {
  const t0 = Date.now();
  const r = await js(body);
  steps.push({ name, out: r, at: kstNow().toISOString().slice(11, 19) });
  console.log(`${name}: ${String(r).slice(0, 140)}`);
  return t0;
};

let failed = null;
try {
  await run("1 지갑 연결", `await __d.show("s1"); await __d.click("btnConnect"); return await __d.until("out1", /연결됨/);`);
  await js(`await __d.sleep(900);`);
  let t = await run("2 Squads 멀티시그 만들기 (멤버 A)", `await __d.show("s2"); const i = document.getElementById("inB"); i.focus(); const v = window.__rec.pub("B"); for (let k = 0; k <= v.length; k += 4) { i.value = v.slice(0, k); await __d.sleep(25); } i.value = v; i.dispatchEvent(new Event("input")); await __d.sleep(700); await __d.click("btnCouncil"); return await __d.until("out2", /멀티시그 생성/);`);
  await markWait(t); await js(`await __d.sleep(1200);`);
  await run("3 계획", `await __d.show("s3"); await __d.click("btnPlan"); await __d.sleep(1600); return __d.txt("plan3").slice(0, 120);`);
  t = await run("3 바깥 멀티시그 만들기 (멤버 A)", `await __d.click("btnOuter"); return await __d.until("out3", /바깥 멀티시그 생성/);`);
  await markWait(t); await js(`await __d.sleep(1200);`);
  t = await run("4 장착 안건과 첫 승인 (멤버 A)", `await __d.show("s4"); await __d.sleep(1200); await __d.click("btnPropose"); return await __d.until("out4", /안건 #/);`);
  await markWait(t);
  await run("4 뒤 승인 현황", `await __d.show("s5"); return await __d.until("votes5", /1\\s*\\/\\s*2|1\\/2/, 40000).catch(() => __d.txt("votes5"));`);
  await js(`await __d.sleep(1500);`);
  await shot("deck-approval-1of2@3x.png", "#s5");
  await shot("steps/05-approval-1of2-viewport@3x.png", null);
  await run("5 계정 바꾸기 (멤버 B)", `document.querySelector('#recWallet button[data-n="B"]').click(); await __d.sleep(1600); return __d.txt("who").slice(0, 100);`);
  t = await run("5 승인 (멤버 B)", `await __d.click("btnApprove"); return await __d.until("out5", /승인/);`);
  await markWait(t); await js(`await __d.sleep(1200);`);
  t = await run("6 실행 (멤버 B)", `await __d.show("s6"); await __d.click("btnExecute"); return await __d.until("out6", /실행됨/);`);
  await markWait(t);
  t = await run("7 설치 확인", `await __d.show("s7"); return (await __d.until("out7", /설치 확인/, 60000)).slice(0, 200);`);
  await markWait(t);
  await js(`await __d.sleep(2500);`);
  await shot("deck-installed@3x.png", "#s7");
  await shot("steps/07-installed-viewport@3x.png", null);
} catch (e) {
  failed = e.message;
  console.error("멈춤: " + failed);
  await shot("steps/stopped-viewport@3x.png", null).catch(() => {});
}
recording = false;
await cdp("Page.stopScreencast").catch(() => {});
const S = await js(`return JSON.parse(localStorage.getItem("kova-web-install-v1") || "{}");`);
const signedOrder = await js(`return window.__rec.signed.join(", ");`);

// ---------------------------------------------------------------- 영상 만들기 (같은 Chrome 에서 프레임을 이어 붙임)
let video = null;
if (frameList.length > 10) {
  await cdp("Emulation.setDeviceMetricsOverride", { width: 1920, height: 1200, deviceScaleFactor: 1, mobile: false });
  await cdp("Page.navigate", { url: `http://127.0.0.1:${PORT}/encode` });
  for (let i = 0; i < 1200; i++) { await sleep(500); try { const v = await js(`return window.__encDone || null;`); if (v) { video = `install-1-7.${v}`; break; } } catch {} }
  console.log(video ? `영상 ${video}` : "영상 만들기 실패");
}
ws.close(); chrome.kill(); server.close();

// ---------------------------------------------------------------- 체인에서 다시 확인, kova score, 기록
let done = null, score = null;
if (S.outer) {
  done = await flow.readInstalled(conn, S.outer);
  if (existsSync(KOVA_EXE)) {
    const args = ["score", S.outer, "--guard-program", GUARD_PROGRAM_ID.toBase58(), "--rpc", RPC];
    const r = spawnSync(KOVA_EXE, args, { encoding: "utf8", timeout: 120000 });
    score = { cmd: `kova ${args.join(" ")}`, out: ((r.stdout || "") + (r.stderr || "")).replace(/·/g, ", "), code: r.status };
  }
}
// 남은 SOL 회수
const back = [];
for (const [n, kp] of [["A", A], ["B", B]]) {
  try {
    const bal = await conn.getBalance(kp.publicKey);
    if (bal > 10000) back.push([n, bal - 5000, await flow.sendTx({ conn, wallet: kpWallet(kp), preflight: false }, { ixs: [SystemProgram.transfer({ fromPubkey: kp.publicKey, toPubkey: payer.publicKey, lamports: bal - 5000 })] })]);
  } catch (e) { console.error(`${n} 회수 실패: ${e.message}`); }
}

const L = [];
L.push(`# 설치 웹 녹화 기록 ${stamp} (devnet 실거래)`, "");
L.push("`web-install/verify/rec-run.mjs` 가 무대 화면(index.html, src/app.js)을 실제 devnet 에 붙여 1~7단계를 진행하며 녹화한 기록입니다. 지갑 자리는 시험 지갑(시험 키 A, B)이 서명했고, 거래는 모두 devnet 실거래입니다.", "");
L.push("## 대상", "");
L.push(`- 가드: [${GUARD_PROGRAM_ID.toBase58()}](${exA(GUARD_PROGRAM_ID.toBase58())}), 배포 슬롯 ${deploySlot}`);
L.push(`- 멤버 A: [${A.publicKey.toBase58()}](${exA(A.publicKey.toBase58())})`);
L.push(`- 멤버 B: [${B.publicKey.toBase58()}](${exA(B.publicKey.toBase58())})`);
if (S.council) L.push(`- Squads 멀티시그: [${S.council}](${exA(S.council)}), vault ${S.councilVault}`);
if (S.outer) L.push(`- 바깥 멀티시그: [${S.outer}](${exA(S.outer)})`);
if (done) L.push(`- 가드 설정 계정: [${done.config.toBase58()}](${exA(done.config.toBase58())}), 장부 계정: [${done.book.toBase58()}](${exA(done.book.toBase58())})`);
L.push(`- 서명 순서: ${signedOrder}`, "");
L.push("## 거래", "");
L.push("| 단계 | 서명 | 거래 |", "|---|---|---|");
L.push(`| 충전 | 지불자 | [${fundSig.slice(0, 8)}…](${ex(fundSig)}) |`);
const names = { s2: ["2 Squads 멀티시그 생성", "멤버 A"], s3: ["3 바깥 멀티시그 생성", "멤버 A"], s4: ["4 장착 안건과 첫 승인", "멤버 A"], s5: ["5 두 번째 승인", "멤버 B"], s6: ["6 실행 (가드 initialize)", "멤버 B"] };
for (const [k, [n, who]] of Object.entries(names)) if (S.sigs?.[k]) L.push(`| ${n} | ${who} | [${S.sigs[k].slice(0, 8)}…](${ex(S.sigs[k])}) |`);
for (const [n, lam, s] of back) L.push(`| 회수 | 멤버 ${n} | ${sol(lam)} 를 지불자에게 [${s.slice(0, 8)}…](${ex(s)}) |`);
L.push("", "## 체인에서 다시 확인", "");
if (done) {
  L.push(`- 설치됨: ${done.installed ? "예" : "아니오"} (설정 계정 ${done.configLen} 바이트, 장부 계정 ${done.bookOk ? "확인" : "없음"})`);
  if (done.cfg) L.push(`- 정책 권한자 ${done.cfg.policyAuthority.toBase58()} (Squads vault ${done.cfg.policyAuthority.toBase58() === S.councilVault ? "맞음" : "다름"}), 증명자 ${done.cfg.attester.toBase58()} (${[S.A, S.B, S.councilVault].includes(done.cfg.attester.toBase58()) ? "독립 아님: 승인자 멀티시그 쪽 키" : "독립 증명자: 멤버 A, B, Squads vault 아님"})`);
}
if (score) L.push("", "```", score.cmd, score.out.trimEnd(), `(종료 코드 ${score.code})`, "```");
L.push("", "## 파일", "");
for (const f of readdirSync(OUT)) if (f !== "steps") L.push(`- \`records/rec-${stamp}/${f}\``);
for (const f of readdirSync(OUT + "steps")) L.push(`- \`records/rec-${stamp}/steps/${f}\``);
L.push("", "## 화면 진행", "");
for (const s of steps) L.push(`- ${s.at} ${s.name}: ${String(s.out).replace(/\|/g, "/").slice(0, 160)}`);
if (failed) L.push("", "## 멈춘 이유", "", "```", failed, "```");
if (consoleLines.length) L.push("", "## 화면 콘솔", "", "```", ...consoleLines.slice(-30), "```");
writeFileSync(here(`../records/devnet-rec-${stamp}.md`), L.join("\n").replace(/·/g, ", ") + "\n");
console.log(`\n${failed ? "중간에 멈춤" : "끝"}. 기록 records/devnet-rec-${stamp}.md, 파일 records/rec-${stamp}/`);
process.exit(failed || !done?.installed ? 1 : 0);
