// 화면 클릭 시험과 캡처: verify/ui-rpc.mjs (가짜 지갑, 로컬 LiteSVM 체인)를 띄우고,
// 이 컴퓨터의 Chrome 을 임시 프로필로 화면 없이 띄워 멀티시그 경로 1~7단계와 단일 지갑 경로를 끝까지 누른다.
// 실제 devnet 에는 아무것도 보내지 않는다.
//
// 쓰는 법 (web-install 폴더에서):
//   node verify/ui-shot.mjs --out <캡처 폴더> [--w 1440 | --w 375] [--port 8899] [--cdp-port 9334] [--chrome <chrome 경로>]
// 결과: <캡처 폴더>/ 에 첫 화면, 단계별 카드, 전체 페이지 캡처 (3배 해상도). 통과 여부는 출력 끝 줄.
import { spawn } from "node:child_process";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const argv = process.argv.slice(2);
const opt = (n, d) => { const i = argv.indexOf(n); return i >= 0 ? argv[i + 1] : d; };
const PORT = Number(opt("--port", "8899"));
const CDP_PORT = Number(opt("--cdp-port", "9334"));
const CHROME = opt("--chrome", "C:/Program Files/Google/Chrome/Application/chrome.exe");
const OUT = opt("--out", here("./.cache/ui-shot/")).replace(/[\\/]?$/, "/");
const W = Number(opt("--w", "1440")), H = Number(opt("--h", W < 768 ? "812" : "900")), DSF = 3;
mkdirSync(OUT, { recursive: true });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// ---------------------------------------------------------------- 시험 서버
const srv = spawn(process.execPath, [here("./ui-rpc.mjs"), String(PORT)], { stdio: ["ignore", "pipe", "inherit"] });
await new Promise((res, rej) => {
  srv.stdout.on("data", (d) => { if (/화면 시험 페이지/.test(String(d))) res(); });
  srv.on("exit", (c) => rej(new Error(`시험 서버가 멈췄어요 (${c})`)));
});

// ---------------------------------------------------------------- Chrome
const profile = here(`./.cache/ui-shot-chrome-${Date.now()}/`);
const chrome = spawn(CHROME, [`--remote-debugging-port=${CDP_PORT}`, `--user-data-dir=${profile}`, "--headless=new", "--no-first-run", "--no-default-browser-check", "--disable-extensions", `--window-size=${W},${H}`, "about:blank"], { stdio: "ignore" });
let targets;
for (let i = 0; i < 120; i++) { try { targets = await (await fetch(`http://127.0.0.1:${CDP_PORT}/json/list`)).json(); if (targets.some((t) => t.type === "page")) break; } catch {} await sleep(250); }
const ws = new WebSocket(targets.find((t) => t.type === "page").webSocketDebuggerUrl);
await new Promise((r) => (ws.onopen = r));
let mid = 0; const pend = new Map(); const errors = [];
ws.onmessage = (e) => {
  const m = JSON.parse(e.data);
  if (m.id && pend.has(m.id)) { const p = pend.get(m.id); pend.delete(m.id); m.error ? p.rej(new Error(m.error.message)) : p.res(m.result); }
  else if (m.method === "Runtime.exceptionThrown") errors.push(m.params.exceptionDetails.exception?.description || m.params.exceptionDetails.text);
};
const cdp = (method, params = {}) => new Promise((res, rej) => { const i = ++mid; pend.set(i, { res, rej }); ws.send(JSON.stringify({ id: i, method, params })); });
const js = async (expr) => {
  const r = await cdp("Runtime.evaluate", { expression: `(async () => { ${expr} })()`, awaitPromise: true, returnByValue: true });
  if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description || r.exceptionDetails.text);
  return r.result.value;
};
await cdp("Page.enable"); await cdp("Runtime.enable");
await cdp("Emulation.setDeviceMetricsOverride", { width: W, height: H, deviceScaleFactor: DSF, mobile: W < 768 });

const shot = async (name, sel) => {
  await js(`await new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)));`);
  let params = { format: "png" };
  if (sel === "page") {
    const h = await js(`return document.documentElement.scrollHeight;`);
    params = { format: "png", captureBeyondViewport: true, clip: { x: 0, y: 0, width: W, height: h, scale: 1 } };
  } else if (sel) {
    const r = await js(`const e = document.querySelector(${JSON.stringify(sel)}); const b = e.getBoundingClientRect(); return { x: b.left + scrollX, y: b.top + scrollY, width: b.width, height: b.height };`);
    const pad = 16;
    params = { format: "png", captureBeyondViewport: true, clip: { x: Math.max(0, r.x - pad), y: Math.max(0, r.y - pad), width: r.width + pad * 2, height: r.height + pad * 2, scale: 1 } };
  }
  if (sel) await js(`document.querySelector(".top").style.position = "static";`);
  const { data } = await cdp("Page.captureScreenshot", params);
  if (sel) await js(`document.querySelector(".top").style.position = "";`);
  writeFileSync(OUT + name, Buffer.from(data, "base64"));
  console.log(`캡처 ${name}`);
};

const helpers = `
  const $ = (id) => document.getElementById(id);
  const sleep = (ms) => new Promise(r => setTimeout(r, ms));
  const txt = (id) => ($(id)?.innerText || "").trim().replace(/\\s+/g, " ");
  window.__d = {
    sleep, txt,
    async show(id) { $(id).scrollIntoView({ block: "center" }); await sleep(300); },
    // 단계 결과 칸에 성공(.msg.ok) 이 뜰 때까지. 오류(.msg.err) 면 멈춘다.
    async ok(id, ms = 30000) {
      const t = Date.now();
      while (Date.now() - t < ms) {
        const m = $(id)?.querySelector(".msg");
        if (m && m.classList.contains("ok")) return txt(id);
        if (m && m.classList.contains("err")) throw new Error(id + ": " + txt(id));
        await sleep(100);
      }
      throw new Error(id + " 기다림 시간 초과: " + txt(id));
    },
    async until(id, re, ms = 30000) { const t = Date.now(); while (Date.now() - t < ms) { if (re.test(txt(id))) return txt(id); await sleep(100); } throw new Error(id + " 기다림 시간 초과: " + txt(id)); },
    click(id) { const b = $(id); if (b.disabled) throw new Error(id + " 버튼이 잠겨 있어요"); b.click(); },
  };`;
const open = async () => {
  await cdp("Page.navigate", { url: `http://127.0.0.1:${PORT}/` });
  await sleep(500);
  await js(`for (let i = 0; i < 200; i++) { if (window.__mock && /devnet/.test(document.getElementById("net")?.innerText || "")) return; await new Promise(r => setTimeout(r, 100)); } throw new Error("화면이 시험 체인에 붙지 않았어요");`);
  await js(helpers);
};

const checks = [];
const ok = (name, cond, detail = "") => { checks.push([name, !!cond]); console.log(`${cond ? "통과" : "실패"} ${name}${detail ? `: ${detail}` : ""}`); };
let failed = null;
try {
  // ---------------------------------------------------------------- 멀티시그 경로
  await open();
  await shot("00-first-viewport@3x.png", null);
  await js(`await __d.show("s1"); __d.click("btnConnect"); return await __d.ok("out1");`);
  await js(`await __d.show("s2"); document.getElementById("inB").value = window.__mock.pub("B"); __d.click("btnCouncil"); return await __d.ok("out2");`);
  await shot("02-step2@3x.png", "#s2");
  await js(`await __d.show("s3"); __d.click("btnPlan"); await __d.sleep(200); __d.click("btnOuter"); return await __d.ok("out3");`);
  await shot("03-step3@3x.png", "#s3");
  // 증명자 칸에 멤버 B 를 넣으면 서명 전에 막혀야 한다 (독립 증명)
  const sB = await js(`return window.__mock.signed.length;`);
  const attB = await js(`const f = document.getElementById("pAttester"); f.value = window.__mock.pub("B"); f.dispatchEvent(new Event("change")); await __d.show("s4"); __d.click("btnPropose"); await __d.sleep(400); const t = __d.txt("out4"); f.value = ""; f.dispatchEvent(new Event("change")); await __d.sleep(200); return t;`);
  ok("증명자에 멤버 B 를 넣으면 서명 전에 막힘", (await js(`return window.__mock.signed.length;`)) === sB && /독립 증명자가 아니에요/.test(attB), attB);
  await js(`await __d.show("s4"); __d.click("btnPropose"); return await __d.ok("out4");`);
  const v1 = await js(`await __d.show("s5"); return await __d.until("votes5", /1\\s*\\/\\s*2/);`);
  ok("4단계 뒤 승인 1/2", /1\s*\/\s*2/.test(v1), v1);
  await shot("deck-approval-1of2@3x.png", "#s5");
  await shot("05-approval-1of2-viewport@3x.png", null);
  // 틀린 계정(A)으로 5단계를 누르면 지갑 서명 전에 막혀야 한다
  const before = await js(`return window.__mock.signed.length;`);
  const wrong = await js(`__d.click("btnApprove"); await __d.sleep(300); return __d.txt("out5");`);
  ok("5단계를 A 계정으로 누르면 서명 전에 막힘", (await js(`return window.__mock.signed.length;`)) === before && wrong.length > 0, wrong);
  await js(`window.__mock.use("B"); await __d.sleep(400);`);
  await js(`__d.click("btnApprove"); return await __d.ok("out5");`);
  await js(`await __d.show("s6"); __d.click("btnExecute"); return await __d.ok("out6");`);
  const r7 = await js(`await __d.show("s7"); return await __d.until("out7", /설치 확인/);`);
  ok("7단계 설치 확인", /설치 확인/.test(r7));
  ok("장부 확인됨", /장부.*확인됨/.test(r7));
  const attLine = await js(`const dts = [...document.querySelectorAll("#out7 dt")]; const dt = dts.find((d) => d.innerText.trim() === "증명자"); return dt ? dt.nextElementSibling.innerText.trim() : "";`);
  const pubs = await js(`return [window.__mock.pub("A"), window.__mock.pub("B")];`);
  ok("7단계 증명자는 독립 키 (멤버 A, B 아님)", /독립 증명자: 승인자 멀티시그 멤버 아님/.test(attLine) && !pubs.some((p) => attLine.includes(p)), attLine);
  const order = await js(`return window.__mock.signed.join(",");`);
  ok("서명 순서 A,A,A,B,B", order === "A,A,A,B,B", order);
  await shot("deck-installed@3x.png", "#s7");
  await shot("07-installed-viewport@3x.png", null);
  await shot("full-page-council@3x.png", "page");
  const allText = await js(`return document.body.innerText;`);
  ok("화면에 '임원' 없음", !/임원/.test(allText), (allText.match(/.{0,20}임원.{0,20}/g) || []).slice(0, 3).join(" | "));
  ok("화면에 'Phantom' 없음", !/Phantom/i.test(allText));

  // ---------------------------------------------------------------- 단일 지갑 경로
  await js(`localStorage.clear();`);
  await open();
  await js(`document.querySelector('.seg.chips button[data-mode="single"]').click(); await __d.sleep(200); __d.click("btnConnect"); return await __d.ok("out1");`);
  await js(`__d.click("btnSingle"); await __d.sleep(200); await __d.show("s3"); __d.click("btnOuter"); return await __d.ok("out3");`);
  const attW = await js(`const f = document.getElementById("pAttester"); f.value = window.__mock.pub("A"); f.dispatchEvent(new Event("change")); await __d.show("s4s"); __d.click("btnDirect"); await __d.sleep(400); const t = __d.txt("out4s"); f.value = ""; f.dispatchEvent(new Event("change")); await __d.sleep(200); return t;`);
  ok("단일 지갑: 증명자에 그 지갑을 넣으면 막힘", /독립 증명자가 아니에요/.test(attW), attW);
  await js(`await __d.show("s4s"); __d.click("btnDirect"); return await __d.ok("out4s");`);
  const s7 = await js(`await __d.show("s7"); return await __d.until("out7", /설치 확인/);`);
  ok("단일 지갑 경로 설치 확인", /설치 확인/.test(s7));
  await shot("full-page-single@3x.png", "page");
} catch (e) {
  failed = e.message;
  console.error("멈춤: " + failed);
  await shot("stopped-viewport@3x.png", null).catch(() => {});
}
ok("페이지 예외 없음", errors.length === 0, errors.slice(0, 2).join(" | "));

ws.close();
chrome.kill();
srv.kill();
await sleep(800);
try { rmSync(profile, { recursive: true, force: true }); } catch {}
const pass = checks.filter(([, c]) => c).length;
console.log(`\n${failed ? "멈춤" : "끝"}: ${pass}/${checks.length} 통과${failed ? ` (멈춘 곳: ${failed})` : ""}. 캡처 ${OUT}`);
process.exit(failed || pass !== checks.length ? 1 : 0);
