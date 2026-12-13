// 화면 시험 서버: 무대 화면을 가짜 지갑과 함께 띄우고, RPC 를 로컬 LiteSVM 으로 잇는다.
// 실제 devnet 에는 아무것도 보내지 않는다. 시험 페이지: http://localhost:8899/
// getGenesisHash 는 화면의 devnet 검사를 지나가도록 devnet 값을 돌려준다 (시험 전용).
import { spawn } from "node:child_process";
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";
import { build } from "esbuild";
import { DEVNET_GENESIS, GUARD_PROGRAM_ID } from "../src/kova.js";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const port = Number(process.argv[2] || 8899);

await build({ entryPoints: [here("./ui-mock.js")], bundle: true, format: "esm", platform: "browser", target: "chrome110", outfile: here("./.cache/ui-test.js"), inject: [here("../src/shim.js")], define: { global: "globalThis" }, logLevel: "warning" });

const child = spawn(here("./svm-server/target/release/kova_web_install_svm" + (process.platform === "win32" ? ".exe" : "")), [here("./.cache/squads_v4_devnet.so"), here("./.cache/kova_guard_prod.so"), here("../../fixtures/squads_program_config_devnet.b64"), GUARD_PROGRAM_ID.toBase58(), "--ui"], { stdio: ["pipe", "pipe", "inherit"] });
const lines = createInterface({ input: child.stdout });
const waiting = [];
lines.on("line", (l) => waiting.shift()(JSON.parse(l)));
let chain = Promise.resolve();
const call = (req) => (chain = chain.then(() => new Promise((res) => { waiting.push(res); child.stdin.write(JSON.stringify(req) + "\n"); })));

const statuses = new Map(); // sig -> { err, logs }
let slot = 1000;
const ctx = () => ({ slot: slot++ });

async function rpc(method, params) {
  switch (method) {
    case "getGenesisHash": return DEVNET_GENESIS;
    case "getLatestBlockhash": return { context: ctx(), value: { blockhash: (await call({ op: "blockhash" })).blockhash, lastValidBlockHeight: 1_000_000 } };
    case "getBlockHeight": return 1;
    case "getMinimumBalanceForRentExemption": return (await call({ op: "rent", len: params[0] })).lamports;
    case "getAccountInfo": {
      const a = await call({ op: "account", key: params[0] });
      return { context: ctx(), value: a && { data: [a.data, "base64"], executable: a.executable, lamports: a.lamports, owner: a.owner, rentEpoch: 0, space: Buffer.from(a.data, "base64").length } };
    }
    case "getBalance": { const a = await call({ op: "account", key: params[0] }); return { context: ctx(), value: a ? a.lamports : 0 }; }
    case "simulateTransaction": {
      const r = await call({ op: "simulate", tx: params[0] });
      return { context: ctx(), value: { err: r.ok ? null : r.err, logs: r.logs, accounts: null, unitsConsumed: 0 } };
    }
    case "sendTransaction": {
      const r = await call({ op: "send", tx: params[0] });
      if (!r.ok) { const e = new Error(`Transaction simulation failed: ${r.err}`); e.rpc = { code: -32002, message: e.message, data: { err: r.err, logs: r.logs } }; throw e; }
      statuses.set(r.sig, { logs: r.logs });
      return r.sig;
    }
    case "getSignatureStatuses": return { context: ctx(), value: params[0].map((s) => (statuses.has(s) ? { slot, confirmations: null, err: null, confirmationStatus: "confirmed" } : null)) };
    case "getTransaction": { const s = statuses.get(params[0]); return s ? { slot, meta: { err: null, logMessages: s.logs }, transaction: null } : null; }
    // LiteSVM 은 계정 전체 조회가 없다. 이 시험 체인에는 화면이 만든 계정만 있으므로 빈 목록으로 답한다 (kova score 용).
    case "getProgramAccounts": return [];
    case "kova_airdrop": return (await call({ op: "airdrop", key: params[0], lamports: params[1] })).ok;
    default: { const e = new Error(`시험 RPC 가 모르는 메서드: ${method}`); e.rpc = { code: -32601, message: e.message }; throw e; }
  }
}

const files = { "/": ["../index.html", "text/html"], "/app.css": ["../app.css", "text/css"], "/ui-test.js": ["./.cache/ui-test.js", "text/javascript"] };
createServer(async (req, res) => {
  const path = new URL(req.url, "http://x").pathname;
  if (path === "/rpc" && req.method === "POST") {
    let body = "";
    for await (const c of req) body += c;
    const one = async (q) => { try { return { jsonrpc: "2.0", id: q.id, result: await rpc(q.method, q.params || []) }; } catch (e) { return { jsonrpc: "2.0", id: q.id, error: e.rpc || { code: -32000, message: e.message } }; } };
    const q = JSON.parse(body);
    const out = Array.isArray(q) ? await Promise.all(q.map(one)) : await one(q);
    res.writeHead(200, { "content-type": "application/json" }).end(JSON.stringify(out));
    return;
  }
  const f = files[path];
  if (!f) { res.writeHead(404).end(); return; }
  let body = await readFile(here(f[0]), "utf8");
  if (path === "/") body = body.replace('<script src="dist/app.js"></script>', '<script type="module" src="/ui-test.js"></script>').replace("<title>", "<title>[시험] ");
  res.writeHead(200, { "content-type": `${f[1]}; charset=utf-8`, "cache-control": "no-store" }).end(body);
}).listen(port, "127.0.0.1", () => console.log(`화면 시험 페이지: http://localhost:${port}/`));
