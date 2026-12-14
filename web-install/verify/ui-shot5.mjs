// 5단계 설치 화면 캡처와 클릭 시험 (12-13 Codex 시안 구현 확인용).
// 이미 띄운 verify/ui-rpc.mjs (가짜 지갑, 로컬 LiteSVM 체인) 에서 "새 Squads" 경로를 준비부터 완료까지 누르고 단계마다 캡처한다.
// 진단 웹 첫 화면도 함께 찍는다 (--diag 주소). 실제 devnet 에는 아무것도 보내지 않는다.
//
// 쓰는 법 (web-install 폴더에서, ui-rpc.mjs 를 먼저 띄운 뒤):
//   node verify/ui-shot5.mjs --out <캡처 폴더> [--w 1440] [--port 8899] [--diag http://127.0.0.1:8782/] [--cdp-port 9336]
import { spawn } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const argv = process.argv.slice(2);
const opt = (n, d) => { const i = argv.indexOf(n); return i >= 0 ? argv[i + 1] : d; };
const OUT = opt("--out", "./.cache/ui-shot5").replace(/[\\/]?$/, "/");
const W = Number(opt("--w", "1440")), H = W < 768 ? 812 : 900;
const PORT = Number(opt("--port", "8899")), CDP = Number(opt("--cdp-port", "9336"));
const DIAG = opt("--diag", "");
const CHROME = opt("--chrome", "C:/Program Files/Google/Chrome/Application/chrome.exe");
mkdirSync(OUT, { recursive: true });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const profile = join(tmpdir(), "kova-ui-shot5-" + Date.now()); // 캡처 폴더에 Chrome 프로필을 남기지 않는다
const chrome = spawn(CHROME, [`--remote-debugging-port=${CDP}`, `--user-data-dir=${profile}`, "--headless=new", "--no-first-run", "--disable-extensions", "--hide-scrollbars", "about:blank"], { stdio: "ignore" });
let targets;
for (let i = 0; i < 80; i++) { try { targets = await (await fetch(`http://127.0.0.1:${CDP}/json/list`)).json(); if (targets.some((t) => t.type === "page")) break; } catch {} await sleep(250); }
const ws = new WebSocket(targets.find((t) => t.type === "page").webSocketDebuggerUrl);
await new Promise((r) => (ws.onopen = r));
let mid = 0; const pend = new Map();
ws.onmessage = (e) => { const m = JSON.parse(e.data); if (m.id && pend.has(m.id)) { const p = pend.get(m.id); pend.delete(m.id); m.error ? p.rej(new Error(m.error.message)) : p.res(m.result); } };
const cdp = (method, params = {}) => new Promise((res, rej) => { const i = ++mid; pend.set(i, { res, rej }); ws.send(JSON.stringify({ id: i, method, params })); });
const ev = async (x) => { const r = await cdp("Runtime.evaluate", { expression: x, awaitPromise: true, returnByValue: true }); if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description || "eval"); return r.result.value; };
await cdp("Page.enable");
await cdp("Emulation.setDeviceMetricsOverride", { width: W, height: H, deviceScaleFactor: 1, mobile: W < 768 });
const shot = async (name) => {
  const h = await ev("Math.ceil(document.documentElement.scrollHeight)");
  await cdp("Emulation.setDeviceMetricsOverride", { width: W, height: Math.max(H, h), deviceScaleFactor: 1, mobile: W < 768 });
  await sleep(300);
  const { data } = await cdp("Page.captureScreenshot", { format: "png" });
  writeFileSync(`${OUT}${W}-${name}.png`, Buffer.from(data, "base64"));
  await cdp("Emulation.setDeviceMetricsOverride", { width: W, height: H, deviceScaleFactor: 1, mobile: W < 768 });
};
const go = async (url) => { await cdp("Page.navigate", { url }); await sleep(4500); };
const results = [];
const check = (name, ok, info = "") => { results.push([name, ok]); console.log(`${ok ? "통과" : "실패"}  ${name}${info ? "  " + info : ""}`); };

if (DIAG) { await go(DIAG); await shot("0-첫화면"); }

await go(`http://127.0.0.1:${PORT}/?fresh`);
const helpers = `window.W=ms=>new Promise(r=>setTimeout(r,ms));window.$$=id=>document.getElementById(id);window.idle=async()=>{for(let i=0;i<200;i++){await W(250);if(!document.querySelector('.msg.busy'))return}};`;
await ev(helpers);
await ev(`document.querySelector('[data-path=new]').click()`);
await shot("1-준비");
await ev(`(async()=>{$$('inB').value=__mock.pub('B');$$('btnPrepare').click();await idle();await W(300)})()`);
check("준비 → 모듈 고르기", (await ev("document.body.dataset.step")) === "modules");
await ev(`document.querySelector('#modRows button[data-m="6"][data-v="1"]').click()`);
await shot("2-모듈");
await ev(`(async()=>{$$('btnModules').click();await W(1500)})()`);
{ const t = await ev("$$('signCount').textContent"); check("모듈 → 확인, 서명 5회와 계정 생성비 안내", t.includes("5회") && /약 [0-9.]+ SOL이/.test(t), t); }
await shot("3-확인");
await ev(`(async()=>{$$('btnConfirm').click();await W(800)})()`);
await shot("4-서명");
for (let k = 0; k < 3; k++) await ev(`(async()=>{$$('btnSign').click();await idle();await W(400)})()`);
check("두 번째 승인에서 첫 멤버 버튼 잠김", await ev("$$('btnSign').disabled"));
await shot("4-서명-두번째승인대기");
await ev(`(async()=>{__mock.use('B');await W(1500);$$('btnSign').click();await idle();await W(500);$$('btnSign').click();await idle();await W(3000)})()`);
check("완료: 가드 설치 확인", (await ev("$$('h-done').textContent")).includes("가드 설치 확인"));
check("완료: 정책 일치", (await ev("$$('doneLines').textContent")).includes("설치값과 일치"));
await shot("5-완료");

const pass = results.every(([, ok]) => ok);
console.log(pass ? `모두 통과 (${results.length}개)` : "실패 있음");
ws.close(); chrome.kill(); process.exit(pass ? 0 : 1);
