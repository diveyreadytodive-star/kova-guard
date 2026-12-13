//! `kova watch <MULTISIG>` (12-03): read-only view of what is waiting at the guard.
//! It never signs or sends anything. Shown: proposals still Approved in Squads that the
//! guard reviewed (verdict, reason, hold_until, cancel requested), the pending policy and
//! when it may apply, and the exit request. For a proposal held for a program authority
//! rotation (reason 29) it also reads the rotation receipt (12-04).
//! 12-12 (D2): proposals still Active in Squads that the guard already put on Hold, the
//! reason an execute was last blocked (stored in the review record since layout 3), every
//! field of a pending policy that differs, pending key and protocol changes, and
//! `--follow` (read again every N seconds, print and post to a webhook when something changes).

use crate::collect::{addr, SQUADS_V4};
use crate::rpc::Rpc;
use kova_rules::guard_state::{policy_diff, reason_name, verdict_name, GuardView, PendingChangeView, ReviewView, RotationReceiptView, ViewError};
use kova_rules::squads::{Multisig, Proposal, ProposalStatus};
use serde_json::{json, Value};
use solana_address::Address;

/// Review reason RotationApprovalRequired: the guard executes only with a live receipt.
const REASON_ROTATION: u8 = 29;

/// Receipt state of a proposal held for a rotation receipt (12-04).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Receipt {
    Registered { expires_at: i64 },
    /// no receipt account (never registered, or closed): the proposal does not execute
    Missing,
    /// the receipt read failed, or the account has another layout: not judged
    Unknown,
}

pub struct WatchRow {
    pub index: u64,
    pub status: String,
    pub review: ReviewView,
    /// Some(..) only for a review with reason 29
    pub receipt: Option<Receipt>,
}

pub struct Watch {
    pub multisig: Address,
    pub config: Address,
    pub now: i64,
    pub now_source: &'static str,
    pub guard: GuardView,
    /// Approved in Squads (still executable) with a guard review record, and (D2, 12-12)
    /// Active proposals the guard already put on Hold (more votes may still come)
    pub waiting: Vec<WatchRow>,
    /// proposals the guard reviewed, counted by Squads status
    pub reviewed_by_status: Vec<(String, usize)>,
    /// review records owned by the guard program that this build cannot read
    /// (index, data length): their proposals are not judged, so the result is incomplete (12-04)
    pub unreadable: Vec<(u64, usize)>,
    /// proposals Approved in Squads with no guard review record yet (12-04, shown only)
    pub approved_unreviewed: Vec<u64>,
    /// reason-29 proposals whose receipt could not be read (12-04): the result is incomplete
    pub receipt_unknown: Vec<u64>,
}

fn status_name(s: &ProposalStatus) -> String {
    format!("{s:?}").split('(').next().unwrap_or("").to_string()
}

pub fn collect(rpc: &Rpc, ms_key: &Address, guard_program: &Address) -> Result<Watch, String> {
    let squads = addr(SQUADS_V4);
    let acc = rpc.account(ms_key)?.ok_or("계정이 없어요")?;
    if acc.owner != squads {
        return Err("Squads v4 멀티시그 계정이 아니에요".into());
    }
    let ms = Multisig::parse(&acc.data).map_err(|e| format!("멀티시그 해석 실패: {e:?}"))?;
    let (config, _) = Address::find_program_address(&[b"guard", ms_key.as_ref()], guard_program);
    let cfg = rpc.account(&config)?.ok_or_else(|| format!("가드 설정 계정이 없어요 ({config}). 가드가 설치되지 않았거나 다른 가드 프로그램이에요"))?;
    if cfg.owner != *guard_program {
        return Err(format!("가드 설정 계정의 소유자가 가드 프로그램이 아니에요 ({})", cfg.owner));
    }
    let guard = GuardView::parse(&cfg.data).map_err(|e| match e {
        ViewError::OtherLayout { len } if len == kova_rules::guard_state::GUARD_CONFIG_LEN_BUILD_D => format!("가드 설정 계정이 12-12 이전 빌드(빌드 D 이하, {len}바이트)의 레이아웃이에요. 지금 코드({}바이트)로는 읽지 못해요. 옛 빌드 설치는 탈출 뒤 새 빌드로 다시 설치하세요", kova_rules::guard_state::GUARD_CONFIG_LEN),
        ViewError::OtherLayout { len } => format!("가드 설정 계정이 지금 코드와 다른 빌드의 레이아웃이에요({len}바이트, 지금 코드는 {}바이트). 이 명령으로는 읽지 못해요", kova_rules::guard_state::GUARD_CONFIG_LEN),
        ViewError::Parse(p) => format!("가드 설정 해석 실패: {p:?}"),
    })?;
    let (now, now_source) = match rpc.cluster_time() {
        Some(t) => (t, "클러스터 블록 시각"),
        None => (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0), "이 PC 시각"),
    };
    // review records and proposals for every index the multisig has used
    let n = ms.transaction_index;
    let mut keys = Vec::with_capacity(2 * n as usize);
    for i in 1..=n {
        keys.push(Address::find_program_address(&[b"review", config.as_ref(), &i.to_le_bytes()], guard_program).0);
        keys.push(Address::find_program_address(&[b"multisig", ms_key.as_ref(), b"transaction", &i.to_le_bytes(), b"proposal"], &squads).0);
    }
    let accs = rpc.accounts(&keys)?;
    let mut waiting = vec![];
    let mut counts: Vec<(String, usize)> = vec![];
    let mut unreadable = vec![];
    let mut approved_unreviewed = vec![];
    for (j, i) in (1..=n).enumerate() {
        let (rec, prop) = (&accs[2 * j], &accs[2 * j + 1]);
        let status = prop.as_ref().filter(|a| a.owner == squads).and_then(|a| Proposal::parse(&a.data).ok()).map(|p| p.status);
        let Some(rec) = rec.as_ref().filter(|a| a.owner == *guard_program) else {
            if matches!(status, Some(ProposalStatus::Approved(_))) {
                approved_unreviewed.push(i);
            }
            continue;
        };
        let Ok(review) = ReviewView::parse(&rec.data) else {
            unreadable.push((i, rec.data.len()));
            continue;
        };
        let name = status.as_ref().map(status_name).unwrap_or_else(|| "없음(닫힘)".into());
        match counts.iter_mut().find(|(k, _)| *k == name) {
            Some((_, c)) => *c += 1,
            None => counts.push((name.clone(), 1)),
        }
        let active_hold = matches!(status, Some(ProposalStatus::Active(_))) && review.verdict == 1;
        if matches!(status, Some(ProposalStatus::Approved(_))) || active_hold {
            waiting.push(WatchRow { index: i, status: name, review, receipt: None });
        }
    }
    // 12-04: rotation receipts, one more address per proposal held for one (reason 29).
    // A failed read is a partial failure (complete = false), not "no receipt".
    let need: Vec<usize> = (0..waiting.len()).filter(|k| waiting[*k].review.reason == REASON_ROTATION).collect();
    let mut receipt_unknown = vec![];
    if !need.is_empty() {
        let keys: Vec<Address> = need
            .iter()
            .map(|k| Address::find_program_address(&[b"rotation", config.as_ref(), &waiting[*k].index.to_le_bytes()], guard_program).0)
            .collect();
        let read = rpc.accounts(&keys);
        for (j, k) in need.iter().enumerate() {
            let r = match &read {
                Err(_) => Receipt::Unknown,
                // the guard ignores an account it does not own: same as no receipt
                Ok(accs) => match accs[j].as_ref().filter(|a| a.owner == *guard_program) {
                    None => Receipt::Missing,
                    Some(a) => match RotationReceiptView::parse(&a.data) {
                        Ok(v) => Receipt::Registered { expires_at: v.expires_at },
                        Err(_) => Receipt::Unknown,
                    },
                },
            };
            if r == Receipt::Unknown {
                receipt_unknown.push(waiting[*k].index);
            }
            waiting[*k].receipt = Some(r);
        }
    }
    Ok(Watch { multisig: *ms_key, config, now, now_source, guard, waiting, reviewed_by_status: counts, unreadable, approved_unreviewed, receipt_unknown })
}

/// Anything a person should look at: pending policy, exit request, waiting proposals, and
/// review records this build could not read (12-04: an unread record is never "nothing waiting").
pub fn needs_attention(w: &Watch) -> bool {
    let g = &w.guard;
    g.pending.is_some()
        || g.exit_ready_at != 0
        || g.pending_authority.is_some()
        || g.pending_attester.is_some()
        || g.pending_protocol.is_some()
        || !w.waiting.is_empty()
        || !w.unreadable.is_empty()
}

/// What `--follow` compares between rounds: everything except the read time.
pub fn snapshot(full: &Value) -> String {
    let mut v = full.clone();
    if let Some(o) = v.as_object_mut() {
        o.remove("now");
        o.remove("now_source");
    }
    serde_json::to_string(&v).unwrap()
}

/// Webhook addresses (D2): https anywhere, plain http only to this machine.
pub fn check_webhook(url: &str) -> Result<String, String> {
    let lower = url.to_ascii_lowercase();
    let local = ["http://127.0.0.1", "http://localhost", "http://[::1]"].iter().any(|p| {
        lower.strip_prefix(p).is_some_and(|rest| rest.is_empty() || rest.starts_with(':') || rest.starts_with('/'))
    });
    if lower.starts_with("https://") || local {
        Ok(url.to_string())
    } else {
        Err(format!("--webhook 은 https 주소이거나 이 PC(127.0.0.1, localhost)의 http 주소여야 해요: {url}"))
    }
}

/// POST {"kind": "kova.watch", "first": bool, "multisig", "needs_attention", "watch": {..}}.
/// Returns the HTTP status.
pub fn post_webhook(url: &str, ms: &Address, first: bool, full: &Value) -> Result<u16, String> {
    let body = json!({
        "kind": "kova.watch",
        "first": first,
        "multisig": ms.to_string(),
        "needs_attention": full["needs_attention"],
        "watch": full,
    });
    let agent = ureq::AgentBuilder::new().timeout(std::time::Duration::from_secs(10)).redirects(0).build();
    match agent.post(url).set("content-type", "application/json").send_string(&body.to_string()) {
        Ok(r) => Ok(r.status()),
        Err(ureq::Error::Status(code, _)) => Err(format!("HTTP {code}")),
        Err(e) => Err(e.to_string()),
    }
}

fn key(k: &[u8; 32]) -> String {
    Address::new_from_array(*k).to_string()
}

fn change_text(now: i64, what: &str, c: &PendingChangeView) -> String {
    let target = match &c.protocol {
        // 12-13: a waiting withdrawal destination shares the protocol slot
        Some(p) if p.disc == kova_rules::guard_ix::PENDING_DEST_DISC && p.class == kova_rules::guard_ix::PENDING_DEST_CLASS => {
            format!("출금 주소 {} 등록(주소록)", key(&p.program))
        }
        Some(p) => format!("프로그램 {} 명령 {:02x?} 등록", key(&p.program), p.disc),
        None => format!("새 주소 {}", key(&c.key)),
    };
    let state = if now >= c.expires_at {
        "만료됨(적용 안 됨)".to_string()
    } else if now >= c.eta {
        format!("지금 적용 가능(apply_change), 만료 {}", c.expires_at)
    } else {
        format!("적용 가능 시각 {} ({}), 만료 {}", c.eta, left(now, c.eta), c.expires_at)
    };
    format!("{what} 교체 대기: {target}. {state}. 내가 건 것이 아니면 정책 권한자로 cancel_change 하거나 탈출을 요청하세요")
}

fn change_json(c: &Option<PendingChangeView>) -> Value {
    match c {
        None => Value::Null,
        Some(c) => json!({
            "new_key": if c.protocol.is_none() { json!(key(&c.key)) } else { Value::Null },
            "protocol": c.protocol.as_ref().map(|p| json!({ "program": key(&p.program), "disc_hex": p.disc.iter().map(|b| format!("{b:02x}")).collect::<String>(), "class": p.class, "unit": p.unit })),
            // 12-13: a waiting address-book destination (shares the protocol slot)
            "destination": c.protocol.as_ref().filter(|p| p.disc == kova_rules::guard_ix::PENDING_DEST_DISC && p.class == kova_rules::guard_ix::PENDING_DEST_CLASS).map(|p| key(&p.program)),
            "apply_from": c.eta,
            "expires_at": c.expires_at,
        }),
    }
}

fn left(now: i64, t: i64) -> String {
    if t <= now { "지남".into() } else { format!("{}초 남음", t - now) }
}

fn receipt_text(now: i64, r: &Option<Receipt>) -> String {
    match r {
        None => String::new(),
        Some(Receipt::Registered { expires_at }) if now < *expires_at => format!(", 등록 있음(만료 {expires_at}, {})", left(now, *expires_at)),
        Some(Receipt::Registered { expires_at }) => format!(", 등록 있음, 만료됨({expires_at}): 닫고 다시 등록해야 실행돼요"),
        Some(Receipt::Missing) => ", 등록 없음: 대기가 끝나도 실행 안 됨".into(),
        Some(Receipt::Unknown) => ", 등록 조회 실패: 판단 못 함".into(),
    }
}

pub fn print_text(w: &Watch) {
    let g = &w.guard;
    println!();
    println!("멀티시그    {}", w.multisig);
    println!("가드 설정   {}", w.config);
    println!("기준 시각   {} ({})", w.now, w.now_source);
    println!("정책 권한자 {}", Address::new_from_array(g.policy_authority));
    println!("증명자      {}", Address::new_from_array(g.attester));
    println!("정책        지연 {}초, 탈출 대기 {}초, 상한 {} lamports / {}초, 새 주소 상한 {} lamports", g.policy.delay_secs, g.policy.exit_delay_secs, g.policy.cap_lamports, g.policy.cap_window_secs, g.policy.new_dest_cap_lamports);
    if !g.policy.token_caps.is_empty() {
        for (m, cap, t) in &g.policy.token_caps {
            println!("토큰 상한   {}: 시간창마다 {cap}, {t} 넘으면 증명 (민트 원 단위)", key(m));
        }
    }
    match &g.pending {
        Some((p, eta, expires)) => {
            let state = if w.now >= *expires { "만료됨(적용 안 됨)".to_string() } else { format!("적용 가능 시각 {eta} ({}), 만료 {expires}", left(w.now, *eta)) };
            println!("대기 중 정책 있음: {state}. 바뀌는 항목 전부:");
            for c in policy_diff(&g.policy, p) {
                println!("  {:<22} {} → {}", c.field, c.now, c.pending);
            }
            println!("  내가 건 것이 아니면 cancel_policy 또는 강화로 지우거나, 적용 전에 탈출을 요청하세요(요청한 탈출은 지금 탈출 대기를 지켜요)");
        }
        None => println!("대기 중 정책 없음"),
    }
    for (what, c) in [("정책 권한자", &g.pending_authority), ("증명자", &g.pending_attester), ("등록 프로토콜 또는 출금 주소", &g.pending_protocol)] {
        if let Some(c) = c {
            println!("{}", change_text(w.now, what, c));
        }
    }
    if g.exited {
        println!("탈출 완료   가드가 빠졌어요. close_config 로 설정 계정 rent 를 설치 비용 낸 주소에 돌려줄 수 있어요");
    } else if g.exit_ready_at == 0 {
        println!("탈출 요청   없음");
    } else if g.exit_expires_at != 0 && w.now >= g.exit_expires_at {
        println!("탈출 요청   만료됨({}). 탈출하려면 다시 요청하세요", g.exit_expires_at);
    } else {
        println!("탈출 요청   있음: 탈출 가능 시각 {} ({}), 만료 {}", g.exit_ready_at, left(w.now, g.exit_ready_at), g.exit_expires_at);
    }
    println!();
    if w.waiting.is_empty() {
        println!(
            "실행 대기 안건 없음 (Squads에서 Approved로 남은, 가드가 검토한 안건){}",
            if w.unreadable.is_empty() { "" } else { ". 읽은 기록만 기준이에요" }
        );
    } else {
        println!("실행 대기 안건 (Squads Approved, 실행 전. Active 는 가드가 Hold 로 검토했고 표가 더 남은 안건)");
        for r in &w.waiting {
            let v = &r.review;
            let hold = if v.verdict == 1 { format!(", hold_until {} ({})", v.hold_until, left(w.now, v.hold_until)) } else { String::new() };
            let blocked = if v.last_block_at != 0 { format!(", 마지막 실행 막힘: 사유 {} {} ({})", v.last_block_reason, reason_name(v.last_block_reason), v.last_block_at) } else { String::new() };
            println!(
                "  #{}  {} {} {}({}){hold}, 취소 요청 {}{blocked}{}",
                r.index,
                r.status,
                ["vault", "config"].get(v.kind as usize).copied().unwrap_or("기타"),
                verdict_name(v.verdict),
                reason_name(v.reason),
                if v.cancel_requested { "있음" } else { "없음" },
                receipt_text(w.now, &r.receipt)
            );
        }
        if w.waiting.iter().any(|r| r.receipt.is_some()) {
            println!("  등록 여부는 영수증 계정만 봐요. 메시지 해시가 맞는지는 실행 때 가드가 확인해요.");
        }
    }
    if !w.unreadable.is_empty() {
        let list: Vec<String> = w.unreadable.iter().map(|(i, len)| format!("#{i}({len}바이트)")).collect();
        println!(
            "해석 못 한 검토 기록 {}개: {}. 지금 코드({}바이트)와 다른 빌드의 기록이라 이 안건들의 대기 여부는 판단하지 못했어요",
            w.unreadable.len(),
            list.join(", "),
            kova_rules::guard_state::REVIEW_RECORD_LEN
        );
    }
    if !w.approved_unreviewed.is_empty() {
        let list: Vec<String> = w.approved_unreviewed.iter().map(|i| format!("#{i}")).collect();
        println!("가드 검토 전인 승인 안건: {} (review가 불리면 판정이 정해져요)", list.join(", "));
    }
    let summary: Vec<String> = w.reviewed_by_status.iter().map(|(k, c)| format!("{k} {c}")).collect();
    println!("가드가 검토한 안건: {}", if summary.is_empty() { "없음".into() } else { summary.join(", ") });
    println!();
    println!("읽기만 했어요. 서명하거나 거래를 보내지 않아요.");
}

pub fn to_json(w: &Watch, host: &str) -> Value {
    let g = &w.guard;
    json!({
        "rpc_host": host,
        "multisig": w.multisig.to_string(),
        "guard_config": w.config.to_string(),
        "now": w.now,
        "now_source": w.now_source,
        "policy_authority": Address::new_from_array(g.policy_authority).to_string(),
        "attester": Address::new_from_array(g.attester).to_string(),
        "policy": { "delay_secs": g.policy.delay_secs, "exit_delay_secs": g.policy.exit_delay_secs, "cap_lamports": g.policy.cap_lamports, "cap_window_secs": g.policy.cap_window_secs, "new_dest_cap_lamports": g.policy.new_dest_cap_lamports, "m_config": g.policy.m_config },
        "token_caps": g.policy.token_caps.iter().map(|(m, c, t)| json!({ "mint": key(m), "cap": c, "proof_threshold": t })).collect::<Vec<_>>(),
        "pending_policy": g.pending.as_ref().map(|(p, eta, exp)| json!({
            "apply_from": eta, "expires_at": exp, "delay_secs": p.delay_secs, "exit_delay_secs": p.exit_delay_secs, "cap_lamports": p.cap_lamports,
            // D2 (12-12): every field that differs
            "changes": policy_diff(&g.policy, p).iter().map(|c| json!({ "field": c.field, "now": c.now, "pending": c.pending })).collect::<Vec<_>>(),
        })),
        "pending_authority": change_json(&g.pending_authority),
        "pending_attester": change_json(&g.pending_attester),
        "pending_protocol": change_json(&g.pending_protocol),
        "exit_ready_at": if g.exit_ready_at == 0 { Value::Null } else { json!(g.exit_ready_at) },
        "exit_expires_at": if g.exit_ready_at == 0 { Value::Null } else { json!(g.exit_expires_at) },
        "exited": g.exited,
        "waiting": w.waiting.iter().map(|r| json!({
            "index": r.index, "status": r.status, "kind": r.review.kind,
            "verdict": verdict_name(r.review.verdict), "reason": r.review.reason, "reason_name": reason_name(r.review.reason),
            "hold_until": if r.review.verdict == 1 { json!(r.review.hold_until) } else { Value::Null },
            "cancel_requested": r.review.cancel_requested,
            // added 12-12 (F15): why the last execute was blocked, from the record
            "last_block": if r.review.last_block_at == 0 { Value::Null } else { json!({ "reason": r.review.last_block_reason, "reason_name": reason_name(r.review.last_block_reason), "at": r.review.last_block_at }) },
            // added 12-04: only for reason 29 (RotationApprovalRequired), else null
            "rotation_receipt": match r.receipt {
                None => Value::Null,
                Some(Receipt::Registered { expires_at }) => json!({ "status": "registered", "expires_at": expires_at, "expired": w.now >= expires_at }),
                Some(Receipt::Missing) => json!({ "status": "missing" }),
                Some(Receipt::Unknown) => json!({ "status": "unknown" }),
            },
        })).collect::<Vec<_>>(),
        "reviewed_by_status": w.reviewed_by_status.iter().map(|(k, c)| json!({ "status": k, "count": c })).collect::<Vec<_>>(),
        "needs_attention": needs_attention(w),
        // added 12-04
        "complete": w.unreadable.is_empty() && w.receipt_unknown.is_empty(),
        "unreadable_records": w.unreadable.iter().map(|(i, len)| json!({ "index": i, "len": len })).collect::<Vec<_>>(),
        "approved_unreviewed": w.approved_unreviewed,
        "unreadable_receipts": w.receipt_unknown,
    })
}
