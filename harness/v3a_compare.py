"""Verification V3a (2026-12-03): compare `kova score --json` with an independent decode of the
raw mainnet account (read-only). The decoder below follows the Squads v4 account layout
directly (Borsh), without the project's Rust parser, so a parser bug would show up as a mismatch.

    python -I harness/v3a_compare.py <sample.json or list of addresses> <out.json> [max]

RPC: KOVA_MAINNET_RPC (default public mainnet). The CLI uses the same RPC via KOVA_RPC_URL.
"""
import base64, hashlib, json, os, struct, subprocess, sys, time, urllib.request

RPC = os.environ.get("KOVA_MAINNET_RPC", "https://api.mainnet-beta.solana.com")
SQUADS = "SQDS4ep65T869zMMBKyuUq6aD6EgTu8psMjkvj52pCf"
ALPHA = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"
KOVA = os.path.join("target", "release", "kova.exe" if os.name == "nt" else "kova")


def b58(b: bytes) -> str:
    n = int.from_bytes(b, "big")
    s = ""
    while n:
        n, r = divmod(n, 58)
        s = ALPHA[r] + s
    return "1" * (len(b) - len(b.lstrip(b"\0"))) + s


def rpc(method, params):
    body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}).encode()
    wait = 2
    for _ in range(6):
        time.sleep(0.4)
        try:
            req = urllib.request.Request(RPC, body, {"Content-Type": "application/json", "User-Agent": "kova-v3a/0.1"})
            with urllib.request.urlopen(req, timeout=60) as r:
                v = json.load(r)
            if "error" in v:
                raise RuntimeError(v["error"])
            return v["result"]
        except urllib.error.HTTPError as e:
            if e.code != 429:
                raise
            time.sleep(wait)
            wait *= 2
    raise RuntimeError("429 after retries")


def disc(name: str) -> bytes:
    return hashlib.sha256(f"account:{name}".encode()).digest()[:8]


def decode_multisig(d: bytes) -> dict:
    """Squads v4 Multisig: disc[8] create_key[32] config_authority[32] threshold u16 time_lock u32
    transaction_index u64 stale_transaction_index u64 rent_collector Option<Pubkey> bump u8
    members Vec<{key[32], permissions{mask u8}}>"""
    assert d[:8] == disc("Multisig"), "not a Multisig account"
    o = 8
    o += 32  # create_key
    config_authority = d[o:o + 32]; o += 32
    threshold, = struct.unpack_from("<H", d, o); o += 2
    time_lock, = struct.unpack_from("<I", d, o); o += 4
    o += 16  # transaction indexes
    if d[o] == 1:
        o += 33
    else:
        o += 1
    o += 1  # bump
    n, = struct.unpack_from("<I", d, o); o += 4
    members = []
    for _ in range(n):
        members.append((b58(d[o:o + 32]), d[o + 32])); o += 33
    return {"threshold": threshold, "time_lock": time_lock, "autonomous": config_authority == bytes(32),
            "config_authority": b58(config_authority), "members": members}


def perms(mask: int) -> str:
    v = [name for bit, name in ((1, "제안"), (2, "투표"), (4, "실행")) if mask & bit]
    return "·".join(v) if v else "-"


def main():
    src, out_path = sys.argv[1], sys.argv[2]
    limit = int(sys.argv[3]) if len(sys.argv) > 3 else 12
    if src.endswith(".json"):
        addrs = [m["multisig"] for m in json.load(open(src, encoding="utf-8"))["multisigs"]]
    else:
        addrs = src.split(",")
    addrs = addrs[:limit]
    rows = []
    for a in addrs:
        acc = rpc("getAccountInfo", [a, {"encoding": "base64", "commitment": "confirmed"}])["value"]
        ind = decode_multisig(base64.b64decode(acc["data"][0]))
        sl = rpc("getProgramAccounts", [SQUADS, {"encoding": "base64", "commitment": "confirmed", "dataSlice": {"offset": 0, "length": 0},
                 "filters": [{"memcmp": {"offset": 0, "bytes": b58(disc("SpendingLimit"))}}, {"memcmp": {"offset": 8, "bytes": a}}]}])
        ind["spending_limits"] = len(sl)
        env = dict(os.environ, KOVA_RPC_URL=RPC)
        p = subprocess.run([KOVA, "score", a, "--json"], capture_output=True, env=env, timeout=600)
        try:
            cli = json.loads(p.stdout)
        except Exception:
            rows.append({"multisig": a, "independent": ind, "cli_exit": p.returncode, "cli_error": p.stderr.decode("utf-8", "replace")[:300]})
            continue
        cli_sl = next((c for c in cli["coverage"] if c["item"] == "spending limit"), {})
        checks = {
            "threshold": cli["threshold"] == ind["threshold"],
            "time_lock": cli["time_lock"] == ind["time_lock"],
            "autonomous": cli["autonomous"] == ind["autonomous"],
            "members": [(m["key"], m["permissions"]) for m in cli["members"]] == [(k, perms(mask)) for k, mask in ind["members"]],
            "spending_limits": cli_sl.get("status") == "확인" and cli_sl.get("note") == f"{ind['spending_limits']}개",
        }
        rows.append({"multisig": a, "independent": ind, "cli": {k: cli[k] for k in ("threshold", "time_lock", "autonomous", "score", "installable")} |
                     {"findings": [f["rule"] for f in cli["findings"]], "coverage": {c["item"]: c["status"] for c in cli["coverage"]}, "spending_limit_note": cli_sl.get("note")},
                     "cli_exit": p.returncode, "match": checks, "all_match": all(checks.values())})
        print(a, "all_match" if all(checks.values()) else f"MISMATCH {checks}", flush=True)
    json.dump({"rpc_host": RPC.split("//")[-1].split("/")[0], "rows": rows}, open(out_path, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print("wrote", out_path, len(rows))


if __name__ == "__main__":
    main()
