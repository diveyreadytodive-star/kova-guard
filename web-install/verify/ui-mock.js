// 화면 시험 전용: 가짜 지갑(시험 키 A, B)을 window.phantom 에 넣고 무대 화면 코드(src/app.js)를 그대로 불러온다.
// 무대용 번들(dist/app.js)에는 들어가지 않는다. verify/ui-rpc.mjs 가 따로 묶어 시험 페이지에서만 쓴다.
import { Keypair } from "@solana/web3.js";

// 시험 키는 같은 탭 안에서 다시 불러와도 유지한다 (이어 하기 시험용). ?fresh 로 열면 새로 만든다.
const fresh = new URLSearchParams(location.search).has("fresh");
const load = (n) => { const v = !fresh && sessionStorage.getItem("mock-" + n); return v ? Keypair.fromSecretKey(Uint8Array.from(JSON.parse(v))) : Keypair.generate(); };
const keys = { A: load("A"), B: load("B"), C: load("C") };
for (const n of ["A", "B", "C"]) sessionStorage.setItem("mock-" + n, JSON.stringify(Array.from(keys[n].secretKey)));
let cur = "A";
const handlers = {};
const mock = {
  isPhantom: true,
  get publicKey() { return keys[cur].publicKey; },
  async connect() { return { publicKey: keys[cur].publicKey }; },
  async disconnect() {},
  on(evt, cb) { (handlers[evt] ||= []).push(cb); },
  async signTransaction(tx) {
    window.__mock.signed.push(cur);
    tx.sign([keys[cur]]);
    return tx;
  },
};
window.phantom = { solana: mock };
window.__mock = {
  signed: [],
  pub: (n) => keys[n].publicKey.toBase58(),
  use(n) { cur = n; (handlers.accountChanged || []).forEach((f) => f(keys[n].publicKey)); return keys[n].publicKey.toBase58(); },
  current: () => cur,
};
if (fresh || !localStorage.getItem("kova-web-install-v2")) localStorage.setItem("kova-web-install-v2", JSON.stringify({ rpc: `${location.origin}/rpc` }));
// 시험 키에 로컬 체인 SOL 넣기
await Promise.all(["A", "B", "C"].map((n) => fetch("/rpc", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ jsonrpc: "2.0", id: 1, method: "kova_airdrop", params: [keys[n].publicKey.toBase58(), 5e9] }) })));
await import("../src/app.js");
