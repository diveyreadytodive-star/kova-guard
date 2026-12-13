// devnet에서 배포된 KOVA 가드(운영 바닥 빌드)와 Squads v4 실행 파일을 읽어 verify/.cache/ 에 저장한다. 읽기만 한다.
import { Connection, PublicKey } from "@solana/web3.js";
import { writeFileSync, mkdirSync } from "node:fs";
const RPC = process.env.KOVA_RPC || "https://api.devnet.solana.com";
const GUARD = new PublicKey("AQvbDM1gFJkyJArsvsVuQ9HNxTjdNpzDApaDKihxskSQ");
const SQUADS = new PublicKey("SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf");
const conn = new Connection(RPC, "confirmed");
async function elfOf(pid) {
  const prog = await conn.getAccountInfo(pid);
  if (!prog) throw new Error(`프로그램 계정이 없어요: ${pid.toBase58()}`);
  const pd = new PublicKey(prog.data.subarray(4, 36));
  const pda = await conn.getAccountInfo(pd);
  return { pd, elf: pda.data.subarray(45) }; // 끝의 0 채움은 그대로 둬도 로드된다
}
const dir = new URL("./.cache/", import.meta.url);
mkdirSync(dir, { recursive: true });
const g = await elfOf(GUARD);
writeFileSync(new URL("kova_guard_prod.so", dir), g.elf);
const dev = g.elf.includes(Buffer.from("KOVA-DEV-BUILD"));
console.log(`가드   programdata ${g.pd.toBase58()} / ${g.elf.length} bytes / 개발 모드 표식 ${dev ? "있음(경고)" : "없음(운영 바닥 빌드)"}`);
const s = await elfOf(SQUADS);
writeFileSync(new URL("squads_v4_devnet.so", dir), s.elf);
console.log(`Squads programdata ${s.pd.toBase58()} / ${s.elf.length} bytes`);
