// 의존성 없는 정적 서버. 지갑 확장은 file:// 페이지에 들어오지 않으므로 http://localhost 로 연다.
// 실행: node serve.mjs [포트]   기본 포트 5174, 이 컴퓨터(127.0.0.1)에서만 열린다.
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { extname, join, normalize } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL(".", import.meta.url));
const port = Number(process.argv[2] || process.env.PORT || 5174);
const types = { ".html": "text/html; charset=utf-8", ".js": "text/javascript; charset=utf-8", ".css": "text/css; charset=utf-8", ".svg": "image/svg+xml", ".png": "image/png", ".ico": "image/x-icon" };
const allowed = new Set(["/index.html", "/app.css", "/dist/app.js"]);

createServer(async (req, res) => {
  let path = decodeURIComponent(new URL(req.url, "http://x").pathname);
  if (path === "/") path = "/index.html";
  if (!allowed.has(path)) { res.writeHead(404).end("not found"); return; }
  try {
    const body = await readFile(join(root, normalize(path)));
    res.writeHead(200, { "content-type": types[extname(path)] || "application/octet-stream", "cache-control": "no-store" });
    res.end(body);
  } catch {
    res.writeHead(404).end("not found");
  }
}).listen(port, "127.0.0.1", () => console.log(`KOVA 장착 화면: http://localhost:${port}`));
