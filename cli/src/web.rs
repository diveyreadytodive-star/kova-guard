//! `kova web`: serve the diagnosis page on 127.0.0.1 and relay its RPC reads.
//!
//! Why a relay: the public mainnet RPC answers 403 to browser-origin requests, and a
//! dedicated RPC URL usually carries an API key that should not sit in a web page.
//! The relay only forwards the read methods the page uses, and only binds to loopback.

use std::io::Read;

const INDEX: &[u8] = include_bytes!("../../web/index.html");
const APP: &[u8] = include_bytes!("../../web/app.js");
const CORE: &[u8] = include_bytes!("../../web/kova.js");
const WASM: &[u8] = include_bytes!("../../web/kova.wasm"); // scripts/build-web.sh

const ALLOWED: &[&str] = &["getAccountInfo", "getProgramAccounts"];
const MAX_BODY: usize = 64 * 1024;

pub fn serve(args: &[String]) -> Result<(), String> {
    let mut port: u16 = 8765;
    let mut rpc = std::env::var("KOVA_RPC_URL").ok().filter(|s| !s.is_empty());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--port" => port = it.next().ok_or("--port 값 필요")?.parse().map_err(|_| "--port 숫자 오류")?,
            "--rpc" => rpc = Some(it.next().ok_or("--rpc 값 필요")?.clone()),
            s => return Err(format!("알 수 없는 옵션: {s}")),
        }
    }
    let rpc_url = rpc.unwrap_or_else(|| crate::DEFAULT_RPC.to_string());
    let host = crate::rpc::Rpc::new(&rpc_url).display_host();
    let server = tiny_http::Server::http(("127.0.0.1", port)).map_err(|e| format!("포트 {port} 열기 실패: {e}"))?;
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(60))
        .user_agent("kova-cli/0.1")
        .build();
    println!("KOVA 진단 화면: http://127.0.0.1:{port}  (RPC {host}, 이 PC에서만 접속 가능, Ctrl+C로 종료)");

    for mut req in server.incoming_requests() {
        let path = req.url().split('?').next().unwrap_or("/").to_string();
        let resp = match (req.method(), path.as_str()) {
            (tiny_http::Method::Get, "/") | (tiny_http::Method::Get, "/index.html") => file(INDEX, "text/html; charset=utf-8"),
            (tiny_http::Method::Get, "/app.js") => file(APP, "text/javascript; charset=utf-8"),
            (tiny_http::Method::Get, "/kova.js") => file(CORE, "text/javascript; charset=utf-8"),
            (tiny_http::Method::Get, "/kova.wasm") => file(WASM, "application/wasm"),
            (tiny_http::Method::Post, "/rpc") => relay(&mut req, &agent, &rpc_url),
            _ => text(404, "not found"),
        };
        let _ = req.respond(resp);
    }
    Ok(())
}

type Resp = tiny_http::Response<std::io::Cursor<Vec<u8>>>;

fn header(k: &str, v: &str) -> tiny_http::Header {
    tiny_http::Header::from_bytes(k.as_bytes(), v.as_bytes()).expect("header")
}

fn file(body: &[u8], ctype: &str) -> Resp {
    tiny_http::Response::from_data(body.to_vec())
        .with_header(header("Content-Type", ctype))
        .with_header(header("Cache-Control", "no-store"))
}

fn text(code: u16, msg: &str) -> Resp {
    tiny_http::Response::from_data(msg.as_bytes().to_vec())
        .with_status_code(code)
        .with_header(header("Content-Type", "text/plain; charset=utf-8"))
}

fn relay(req: &mut tiny_http::Request, agent: &ureq::Agent, rpc_url: &str) -> Resp {
    let mut body = Vec::new();
    if req.as_reader().take(MAX_BODY as u64 + 1).read_to_end(&mut body).is_err() || body.len() > MAX_BODY {
        return text(413, "요청이 너무 커요");
    }
    let v: serde_json::Value = match serde_json::from_slice(&body) {
        Ok(v) => v,
        Err(_) => return text(400, "JSON 형식 오류"),
    };
    let method = v.get("method").and_then(|m| m.as_str()).unwrap_or("");
    if !ALLOWED.contains(&method) {
        return text(403, "이 중계는 읽기 메서드 getAccountInfo, getProgramAccounts만 전달해요");
    }
    match agent.post(rpc_url).set("Content-Type", "application/json").send_bytes(&body) {
        Ok(r) | Err(ureq::Error::Status(_, r)) => {
            let code = r.status();
            let mut out = Vec::new();
            let _ = r.into_reader().take(256 * 1024 * 1024).read_to_end(&mut out);
            tiny_http::Response::from_data(out)
                .with_status_code(code)
                .with_header(header("Content-Type", "application/json"))
        }
        Err(e) => text(502, &format!("RPC 연결 실패: {e}")),
    }
}
