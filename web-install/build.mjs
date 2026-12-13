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
