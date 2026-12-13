//! Minimal Solana JSON-RPC client. Reads public chain data; `install`, `propose` and `crank`
//! (12-12) also send signed transactions through `call`.

use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde_json::{json, Value};
use solana_address::Address;
use std::str::FromStr;
use std::time::Duration;

pub struct Rpc {
    url: String,
    agent: ureq::Agent,
}

pub struct Account {
    pub owner: Address,
    pub lamports: u64,
    pub data: Vec<u8>,
}

/// memcmp filter on raw bytes (sent base64-encoded)
pub fn memcmp(offset: usize, bytes: &[u8]) -> Value {
    json!({ "memcmp": { "offset": offset, "bytes": B64.encode(bytes), "encoding": "base64" } })
}

impl Rpc {
    pub fn new(url: &str) -> Self {
        // KOVA_RPC_TIMEOUT_SECS: per-request timeout (default 60 s; tests use a short one)
        let secs = std::env::var("KOVA_RPC_TIMEOUT_SECS").ok().and_then(|s| s.parse().ok()).filter(|&s: &u64| s > 0).unwrap_or(60);
        let agent = ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(secs))
            .user_agent("kova-cli/0.1")
            .build();
        Self { url: Self::resolve(url).to_string(), agent }
    }

    /// `--rpc devnet` (12-13): the cluster names stand for the public RPC of that cluster
    /// (the deck and the docs write `--rpc devnet`); anything else is used as the URL
    pub fn resolve(url: &str) -> &str {
        match url.trim() {
            "devnet" => "https://api.devnet.solana.com",
            "testnet" => "https://api.testnet.solana.com",
            "mainnet" | "mainnet-beta" => "https://api.mainnet-beta.solana.com",
            _ => url,
        }
    }

    /// Host part only, so an API key in the path/query is never printed.
    pub fn display_host(&self) -> String {
        let s = self.url.split("://").nth(1).unwrap_or(&self.url);
        s.split(['/', '?']).next().unwrap_or(s).to_string()
    }

    /// Replace the full URL (and anything after the host) with the host alone.
    fn mask(&self, s: &str) -> String {
        s.replace(&self.url, &self.display_host())
    }

    pub fn call(&self, method: &str, params: Value) -> Result<Value, String> {
        let body = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
        // public RPCs rate-limit getProgramAccounts: back off and retry a few times
        let mut resp = self.agent.post(&self.url).send_json(body.clone());
        for wait_ms in [1500u64, 3000, 6000] {
            match &resp {
                Err(ureq::Error::Status(429, _)) => {
                    std::thread::sleep(Duration::from_millis(wait_ms));
                    resp = self.agent.post(&self.url).send_json(body.clone());
                }
                _ => break,
            }
        }
        let v: Value = match resp {
            Ok(r) => r.into_json().map_err(|e| format!("응답 해석 실패: {e}"))?,
            Err(ureq::Error::Status(429, _)) => {
                return Err("RPC 요청 한도 초과(429). --rpc 또는 KOVA_RPC_URL로 전용 RPC를 지정하세요".into());
            }
            Err(ureq::Error::Status(code, r)) => {
                let text = r.into_string().unwrap_or_default();
                return Err(format!("HTTP {code}: {}", text.chars().take(200).collect::<String>()));
            }
            // ureq prints the whole URL in transport errors; an API key may be in it (12-12 review)
            Err(ureq::Error::Transport(t)) => {
                let detail = t.message().map(|m| format!(": {m}")).unwrap_or_default();
                return Err(self.mask(&format!("연결 실패({}): {}{detail}", self.display_host(), t.kind())));
            }
        };
        if let Some(err) = v.get("error") {
            let msg = err.get("message").and_then(|m| m.as_str()).unwrap_or("unknown");
            return Err(format!("RPC 오류: {msg}"));
        }
        v.get("result").cloned().ok_or_else(|| "result 없음".to_string())
    }

    pub fn account(&self, key: &Address) -> Result<Option<Account>, String> {
        let r = self.call(
            "getAccountInfo",
            json!([key.to_string(), { "encoding": "base64", "commitment": "confirmed" }]),
        )?;
        let v = &r["value"];
        if v.is_null() {
            return Ok(None);
        }
        Ok(Some(parse_account(v)?))
    }

    /// getMultipleAccounts, 100 keys per call. `None` where the account does not exist.
    pub fn accounts(&self, keys: &[Address]) -> Result<Vec<Option<Account>>, String> {
        let mut out = Vec::with_capacity(keys.len());
        for chunk in keys.chunks(100) {
            let list: Vec<String> = chunk.iter().map(|k| k.to_string()).collect();
            let r = self.call("getMultipleAccounts", json!([list, { "encoding": "base64", "commitment": "confirmed" }]))?;
            let arr = r["value"].as_array().ok_or("getMultipleAccounts 결과가 배열이 아님")?;
            if arr.len() != chunk.len() {
                return Err("getMultipleAccounts 결과 개수가 다름".into());
            }
            for v in arr {
                out.push(if v.is_null() { None } else { Some(parse_account(v)?) });
            }
        }
        Ok(out)
    }

    /// Cluster time: block time of the current slot (None if the RPC cannot tell).
    pub fn cluster_time(&self) -> Option<i64> {
        let slot = self.call("getSlot", json!([{ "commitment": "confirmed" }])).ok()?.as_u64()?;
        self.call("getBlockTime", json!([slot])).ok()?.as_i64()
    }

    /// getProgramAccounts with filters. `slice` = (offset, length) to avoid downloading big data.
    pub fn program_accounts(
        &self,
        program: &Address,
        filters: Vec<Value>,
        slice: Option<(usize, usize)>,
    ) -> Result<Vec<(Address, Account)>, String> {
        let mut cfg = json!({ "encoding": "base64", "commitment": "confirmed", "filters": filters });
        if let Some((o, l)) = slice {
            cfg["dataSlice"] = json!({ "offset": o, "length": l });
        }
        let r = self.call("getProgramAccounts", json!([program.to_string(), cfg]))?;
        let arr = r.as_array().ok_or("getProgramAccounts 결과가 배열이 아님")?;
        let mut out = Vec::with_capacity(arr.len());
        for item in arr {
            let key = item["pubkey"].as_str().ok_or("pubkey 없음")?;
            let key = Address::from_str(key).map_err(|e| format!("pubkey 해석 실패: {e}"))?;
            out.push((key, parse_account(&item["account"])?));
        }
        Ok(out)
    }
}

fn parse_account(v: &Value) -> Result<Account, String> {
    let owner = v["owner"].as_str().ok_or("owner 없음")?;
    let owner = Address::from_str(owner).map_err(|e| format!("owner 해석 실패: {e}"))?;
    let lamports = v["lamports"].as_u64().ok_or("lamports 없음")?;
    let data_b64 = v["data"][0].as_str().ok_or("data 없음")?;
    let data = B64.decode(data_b64).map_err(|e| format!("data 디코딩 실패: {e}"))?;
    Ok(Account { owner, lamports, data })
}

#[cfg(test)]
mod tests {
    #[test]
    fn cluster_names_stand_for_the_public_rpc() {
        assert_eq!(super::Rpc::new("devnet").display_host(), "api.devnet.solana.com");
        assert_eq!(super::Rpc::new("mainnet").display_host(), "api.mainnet-beta.solana.com");
        assert_eq!(super::Rpc::new("http://127.0.0.1:8899").display_host(), "127.0.0.1:8899");
    }
}
