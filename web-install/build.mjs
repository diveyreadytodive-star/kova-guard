// 화면 스크립트를 dist/app.js 한 파일로 묶는다. 무대에서 인터넷이 끊겨도 되도록 외부 스크립트를 쓰지 않는다.
import { build } from "esbuild";
const r = await build({
  entryPoints: ["src/app.js"],
  bundle: true,
  format: "iife",
  platform: "browser",
  target: ["chrome110", "firefox110", "safari16"],
  minify: true,
  sourcemap: false,
  outfile: "dist/app.js",
  inject: ["src/shim.js"],
  define: { global: "globalThis" },
  legalComments: "eof",
  metafile: true,
  logLevel: "warning",
});
const bytes = Object.values(r.metafile.outputs).reduce((a, o) => a + o.bytes, 0);
console.log(`dist/app.js ${(bytes / 1024).toFixed(0)} KiB`);

// 배포용 사본: 진단 웹(web/)과 같은 사이트의 /install/ 에서 열리게 한다 (12-13 Codex 인계 A).
// 상대 경로(app.css, dist/app.js)를 그대로 쓰므로 세 파일만 옮긴다. 진단 웹 번들과는 따로 빌드한다.
import { copyFileSync, mkdirSync } from "node:fs";
const dest = new URL("../web/install/", import.meta.url);
mkdirSync(new URL("dist/", dest), { recursive: true });
for (const f of ["index.html", "app.css", "dist/app.js"]) copyFileSync(new URL(f, import.meta.url), new URL(f, dest));
console.log("web/install/ 에 index.html, app.css, dist/app.js 복사");
