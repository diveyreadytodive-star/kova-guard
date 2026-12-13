// 명령 데이터 바이트 비교: 화면 코드(src/kova.js, @sqds/multisig) 대 기준(가드 크레이트의 Anchor 타입, 하니스 배치).
// 기준은 verify/svm-server 의 bytes 도구가 만든다. 같은 고정 주소를 양쪽에 넣고 결과를 비교한다.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { fileURLToPath } from "node:url";
import { Keypair, PublicKey } from "@solana/web3.js";
import * as multisig from "@sqds/multisig";
import { GUARD_BOOK_LEN, GUARD_CONFIG_LEN, GUARD_PROGRAM_ID, PERM, defaultPolicy, guardPdas, initializeIx, squadsPdas, vaultOf } from "../src/kova.js";

const exe = fileURLToPath(new URL("./svm-server/target/release/bytes.exe", import.meta.url));
const kp = (s) => Keypair.fromSeed(createHash("sha256").update(`kova-web-install-${s}`).digest());

// 고정 주소 (시험용 키, 체인에 없음)
const innerCreate = kp("inner-create").publicKey;
const iv = vaultOf(squadsPdas(innerCreate).multisig);
const outerCreate = kp("outer-create").publicKey;
const outer = squadsPdas(outerCreate).multisig;
const attester = kp("attester").publicKey;
const creator = kp("creator").publicKey;

const ref = JSON.parse(execFileSync(exe, [iv, outer, attester, creator, outerCreate].map(String)).toString());

const hex = (b) => Buffer.from(b).toString("hex");
const rows = [];
const check = (name, ours, theirs) => {
  const ok = ours === theirs;
  rows.push({ name, ok, ours, theirs });
};

// 1) 가드 프로그램 ID 와 PDA
const { guardSigner, config, book } = guardPdas(outer);
check("가드 프로그램 ID (prod-id 빌드의 declare_id)", GUARD_PROGRAM_ID.toBase58(), ref.guard_program);
check("가드 서명 PDA [signer, 멀티시그]", guardSigner.toBase58(), ref.guard_signer);
check("가드 설정 PDA [guard, 멀티시그]", config.toBase58(), ref.config);
check("가드 장부 PDA [book, 멀티시그]", book.toBase58(), ref.book);
check("설정 계정 크기 (8 + INIT_SPACE)", String(GUARD_CONFIG_LEN), String(ref.config_len));
check("장부 계정 크기 (8 + size_of GuardBook)", String(GUARD_BOOK_LEN), String(ref.book_len));

// 2) initialize 명령 (안쪽 vault 가 payer 이자 customer)
const init = initializeIx({ payer: iv, customer: iv, outerMultisig: outer, policy: defaultPolicy(), policyAuthority: iv, attester });
check("initialize 데이터 (구분자 + InitArgs)", hex(init.data), ref.initialize_data);
check(
  "initialize 계정 순서와 서명, 쓰기 표시",
  JSON.stringify(init.keys.map((k) => [k.pubkey.toBase58(), k.isSigner, k.isWritable])),
  JSON.stringify(ref.initialize_metas),
);

// 3) 바깥 멀티시그 생성 (SDK, memo 없이) 대 하니스 배치
const msc = multisig.instructions.multisigCreateV2({
  treasury: creator, creator, multisigPda: outer, configAuthority: null, threshold: 2,
  members: [
    { key: iv, permissions: { mask: PERM.INITIATE | PERM.VOTE } },
    { key: guardSigner, permissions: { mask: PERM.VOTE | PERM.EXECUTE } },
  ],
  timeLock: 0, createKey: outerCreate, rentCollector: null,
});
check("Squads multisig_create_v2 데이터 (바깥 2-of-2)", hex(msc.data), ref.outer_multisig_create_v2_data);

// 4) 안건 만들기, 승인
const pc = multisig.instructions.proposalCreate({ multisigPda: outer, creator, transactionIndex: 1n });
check("Squads proposal_create 데이터 (#1)", hex(pc.data), ref.proposal_create_1_data);
const ap = multisig.instructions.proposalApprove({ multisigPda: outer, transactionIndex: 1n, member: creator });
check("Squads proposal_approve 데이터 (memo 없음)", hex(ap.data), ref.proposal_approve_data);

let bad = 0;
for (const r of rows) {
  console.log(`${r.ok ? "같음" : "다름"}  ${r.name}`);
  if (!r.ok) {
    bad++;
    console.log(`   화면 ${r.ours}\n   기준 ${r.theirs}`);
  }
}
console.log(`\ninitialize 데이터 ${init.data.length} 바이트: ${hex(init.data)}`);
console.log(bad ? `\n결과: ${bad}개 다름` : `\n결과: ${rows.length}개 모두 같음`);
process.exit(bad ? 1 : 0);
