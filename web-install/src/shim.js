// 브라우저에는 Node 의 Buffer 가 없다. web3.js 와 Squads SDK 가 쓰므로 번들에 넣는다.
import { Buffer } from "buffer";
export { Buffer };
export const process = { env: {}, browser: true, version: "", versions: {} };
