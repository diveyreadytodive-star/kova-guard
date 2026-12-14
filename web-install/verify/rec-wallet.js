// 녹화 전용: 시험 키 A, B 를 가진 시험 지갑을 window.solana 에 넣고 무대 화면 코드(src/app.js)를 그대로 불러온다.
// 무대용 번들(dist/app.js)에는 들어가지 않는다. verify/rec-run.mjs 가 따로 묶어 녹화 페이지에서만 쓴다.
// 거래는 실제 devnet 으로 나간다 (RPC 는 녹화 서버의 /rpc 가 devnet 으로 전달).
import { Keypair } from "@solana/web3.js";

const ks = await (await fetch("/rec/keys")).json();
const keys = { A: Keypair.fromSecretKey(Uint8Array.from(ks.A)), B: Keypair.fromSecretKey(Uint8Array.from(ks.B)) };
const shortKey = (k) => { const s = k.toBase58(); return `${s.slice(0, 4)}…${s.slice(-4)}`; };
let cur = "A";
let trusted = false;
const handlers = {};
const emit = (evt, v) => (handlers[evt] || []).forEach((f) => f(v));

// ---------------------------------------------------------------- 화면 왼쪽 아래 작은 지갑 띠, 서명 창
const css = document.createElement("style");
css.textContent = `
#recWallet{position:fixed;left:16px;bottom:16px;z-index:9999;background:#14161c;border:1px solid #2c313c;border-radius:12px;padding:10px 12px;font:13px/1.4 system-ui,sans-serif;color:#e8eaf0;box-shadow:0 8px 24px rgba(0,0,0,.4)}
#recWallet .t{font-size:11px;color:#8a93a6;margin-bottom:6px}
#recWallet button{background:#1d212a;border:1px solid #2c313c;color:#c9cfdb;border-radius:8px;padding:5px 9px;margin-right:6px;font:12px system-ui;cursor:pointer}
#recWallet button.on{background:#2d6cdf;border-color:#2d6cdf;color:#fff}
#recSign{position:fixed;inset:0;z-index:10000;display:none;align-items:center;justify-content:center;background:rgba(5,7,10,.45)}
#recSign .c{background:#14161c;border:1px solid #2c313c;border-radius:14px;padding:18px 20px;width:320px;font:14px/1.5 system-ui,sans-serif;color:#e8eaf0;box-shadow:0 12px 40px rgba(0,0,0,.5)}
#recSign .h{font-weight:600;margin-bottom:8px}
#recSign .m{color:#8a93a6;font-size:12px;margin-bottom:12px}
#recSign .b{background:#2d6cdf;color:#fff;border-radius:9px;padding:8px;text-align:center;font-weight:600}`;
document.head.appendChild(css);
const bar = document.createElement("div");
bar.id = "recWallet";
const sign = document.createElement("div");
sign.id = "recSign";
sign.innerHTML = `<div class="c"><div class="h" id="recSignH"></div><div class="m" id="recSignM"></div><div class="b">서명</div></div>`;
function drawBar() {
  bar.innerHTML = `<div class="t">지갑 계정 (devnet)</div>` + ["A", "B"].map((n) => `<button data-n="${n}" class="${cur === n ? "on" : ""}">멤버 ${n} ${shortKey(keys[n].publicKey)}</button>`).join("");
  bar.querySelectorAll("button").forEach((b) => (b.onclick = () => window.__rec.use(b.dataset.n)));
}
addEventListener("DOMContentLoaded", () => { document.body.append(bar, sign); drawBar(); });
if (document.readyState !== "loading") { document.body.append(bar, sign); drawBar(); }

const wallet = {
  isTestWallet: true,
  get publicKey() { return trusted ? keys[cur].publicKey : null; },
  async connect(opts) {
    if (opts?.onlyIfTrusted && !trusted) throw new Error("not trusted");
    trusted = true;
    return { publicKey: keys[cur].publicKey };
  },
  async disconnect() { trusted = false; emit("disconnect"); },
  on(evt, cb) { (handlers[evt] ||= []).push(cb); },
  async signTransaction(tx) {
    const n = tx.message?.compiledInstructions?.length ?? 0;
    document.getElementById("recSignH").textContent = `서명 요청: 멤버 ${cur}`;
    document.getElementById("recSignM").textContent = `${shortKey(keys[cur].publicKey)} / devnet 거래 1건, 명령 ${n}개`;
    sign.style.display = "flex";
    await new Promise((r) => setTimeout(r, window.__rec.signDelay));
    sign.style.display = "none";
    window.__rec.signed.push(cur);
    tx.sign([keys[cur]]);
    window.__rec.lastSignedAt = Date.now();
    return tx;
  },
};
window.solana = wallet;
window.__rec = {
  signed: [],
  signDelay: 1400,
  pub: (n) => keys[n].publicKey.toBase58(),
  use(n) { cur = n; drawBar(); emit("accountChanged", keys[n].publicKey); return keys[n].publicKey.toBase58(); },
  bar(show) { bar.style.display = show ? "" : "none"; },
};
// 새 장면: 화면 기록을 비우고 RPC 는 녹화 서버를 거쳐 devnet 으로
localStorage.setItem("kova-web-install-v1", JSON.stringify({ rpc: `${location.origin}/rpc` }));
localStorage.setItem("kova-web-install-v2", JSON.stringify({ rpc: `${location.origin}/rpc` })); // 5단계판 저장 키
await import("../src/app.js");
