//! Off-chain scorer: which incident-type compromises is this on-chain setup open to,
//! and which module closes each finding. One rule = one row; adding an incident's
//! lesson = adding rows (spec v0.2 §3, §7).

use crate::squads::{Multisig, PERM_VOTE};
use crate::Key;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Info = 0,
    Medium = 1,
    High = 2,
    /// guard cannot be installed / cannot help until fixed
    Critical = 3,
}

#[derive(Clone, Copy, Debug)]
pub struct Rule {
    pub id: &'static str,
    pub technique: &'static str,
    pub incidents: &'static str,
    pub severity: Severity,
    pub weight: u32,
    pub closed_by: &'static str,
}

pub const RULES: &[Rule] = &[
    Rule { id: "S-CTRL", technique: "멀티시그 구성 약화", incidents: "Squads 구조(config_authority 단독 변경)", severity: Severity::Critical, weight: 40, closed_by: "autonomous로 전환 후 구조 B" },
    Rule { id: "S-SPEND", technique: "타임락·정족수 우회 출금", incidents: "Squads 구조(spending_limit_use)", severity: Severity::Critical, weight: 30, closed_by: "spending limit 제거 + M-CONFIG" },
    Rule { id: "S-TL0", technique: "사전 서명 + 즉시 실행", incidents: "Drift 2026-04 (03-25 time_lock 0)", severity: Severity::High, weight: 20, closed_by: "구조 B(가드 실행) + M-CONFIG" },
    Rule { id: "S-NOGUARD", technique: "사전 서명 + 숨긴 명령", incidents: "Drift 2026-04, Kiln 2025-09", severity: Severity::High, weight: 20, closed_by: "구조 B" },
    Rule { id: "S-NONCE-EXT", technique: "미리 받아 둔 서명(전조)", incidents: "Drift 2026-04 (03-24 외부 주소가 멤버 키 authority nonce 생성)", severity: Severity::High, weight: 25, closed_by: "구조 B(가드 표는 미리 받을 수 없음) + 알림" },
    Rule { id: "S-NONCE-MEM", technique: "미리 받아 둔 서명", incidents: "Drift 2026-04, Kiln 2025-09", severity: Severity::Medium, weight: 10, closed_by: "구조 B" },
    Rule { id: "S-STAKE-KEY", technique: "권한 이전 후 출금", incidents: "Kiln 2025-09 (authorize 8개), Step 2026-01 (2개)", severity: Severity::High, weight: 20, closed_by: "권한을 바깥 vault로 + M-AUTH" },
    Rule { id: "S-ADMIN-KEY", technique: "관리자 교체", incidents: "Drift 2026-04 (UpdateAdmin)", severity: Severity::High, weight: 20, closed_by: "admin을 바깥 vault로 + M-AUTH" },
    Rule { id: "S-UPG-KEY", technique: "업그레이드 권한 탈취", incidents: "(일반 위험)", severity: Severity::Medium, weight: 10, closed_by: "upgrade authority를 바깥 vault로 + M-AUTH" },
    Rule { id: "S-HOT-NOPROOF", technique: "서명 시스템의 정상형 대량 이체", incidents: "Binance 2026-10 (SOL 965,455.1 한 건)", severity: Severity::High, weight: 25, closed_by: "M-PROOF + M-CAP" },
    Rule { id: "S-TOKEN-DELEGATE", technique: "남겨 둔 토큰 위임(approve)으로 인출", incidents: "BadgerDAO 2021-12 (approve 주입), 지갑 드레이너", severity: Severity::High, weight: 20, closed_by: "Revoke + M-TOKEN" },
    Rule { id: "S-TOKEN-CLOSE", technique: "토큰 계정 close 권한이 다른 키", incidents: "(토큰 계정 권한 이전 패턴)", severity: Severity::Medium, weight: 10, closed_by: "close authority 해제 + M-TOKEN" },
    Rule { id: "S-LOW-TH", technique: "소수 서명자로 충분", incidents: "Drift 2026-04 (2-of-5)", severity: Severity::Medium, weight: 10, closed_by: "threshold 상향(구조 B 안쪽 멀티시그)" },
];

#[derive(Clone, Debug, Default)]
pub struct NonceInfo {
    pub authority_is_member: bool,
    pub created_by_member: bool,
}

#[derive(Clone, Debug, Default)]
pub struct SpendingLimitInfo {
    pub destinations_empty: bool,
}

/// What an off-chain reader collects (RPC / Dune). All fields observable on-chain.
#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub multisig: Option<Multisig>,
    pub guard: Option<Key>,
    pub spending_limits: Vec<SpendingLimitInfo>,
    pub nonces: Vec<NonceInfo>,
    /// count of stake accounts whose withdrawer is a single key (not a vault PDA)
    pub stake_single_key: u32,
    pub admin_single_key: bool,
    pub upgrade_single_key: bool,
    /// a single key (incl. MPC) holds large SOL with no proof requirement on outflows
    pub hot_wallet_no_proof: bool,
    /// vault token accounts with an active delegate (Approve left in place)
    pub token_delegated: u32,
    /// vault token accounts whose close authority is someone other than the vault
    pub token_close_other: u32,
}

#[derive(Clone, Debug)]
pub struct Finding {
    pub rule: &'static Rule,
    pub detail: String,
}

#[derive(Clone, Debug)]
pub struct Report {
    /// 100 = nothing found; lower is worse (floored at 0).
    /// Each rule deducts its weight once, however many findings it has
    /// (2026-12-04: several spending limits or nonces no longer stack).
    pub score: u32,
    pub installable: bool,
    pub findings: Vec<Finding>,
}

fn rule(id: &str) -> &'static Rule {
    RULES.iter().find(|r| r.id == id).expect("rule id")
}

pub fn score(s: &Snapshot) -> Report {
    let mut f: Vec<Finding> = Vec::new();
    let mut add = |id: &str, detail: String| f.push(Finding { rule: rule(id), detail });
    if let Some(ms) = &s.multisig {
        if !ms.is_autonomous() {
            add("S-CTRL", "config_authority가 설정됨: 그 키 하나로 멤버·threshold·time_lock 변경".into());
        }
        if ms.time_lock == 0 {
            add("S-TL0", "time_lock = 0: 승인과 실행이 한 거래에 들어갈 수 있음".into());
        }
        let voters = ms.members.iter().filter(|m| m.mask & PERM_VOTE != 0).count();
        // half or less of the voters, or a single key (1-of-1) is enough
        if voters > 0 && (ms.threshold <= 1 || (ms.threshold as usize) * 2 <= voters) {
            add("S-LOW-TH", format!("{}-of-{}", ms.threshold, voters));
        }
        let guarded = s.guard.map(|g| crate::config::check_outer(ms, &g).is_ok()).unwrap_or(false);
        if !guarded {
            add("S-NOGUARD", "실행 단 검사 없음: 승인만 모이면 안건 내용 그대로 실행".into());
        }
    }
    for sl in &s.spending_limits {
        add("S-SPEND", if sl.destinations_empty { "목적지 제한 없는 spending limit".into() } else { "spending limit 존재".into() });
    }
    for n in &s.nonces {
        if n.authority_is_member && !n.created_by_member {
            add("S-NONCE-EXT", "멤버 키가 authority인 nonce를 멤버 아닌 주소가 생성".into());
        } else if n.authority_is_member {
            add("S-NONCE-MEM", "멤버 키가 authority인 nonce 계정".into());
        }
    }
    if s.stake_single_key > 0 {
        add("S-STAKE-KEY", format!("단일 키 withdrawer stake 계정 {}개", s.stake_single_key));
    }
    if s.admin_single_key {
        add("S-ADMIN-KEY", "프로토콜 admin이 단일 키".into());
    }
    if s.upgrade_single_key {
        add("S-UPG-KEY", "upgrade authority가 단일 키".into());
    }
    if s.token_delegated > 0 {
        add("S-TOKEN-DELEGATE", format!("위임(delegate)이 살아 있는 vault 토큰 계정 {}개", s.token_delegated));
    }
    if s.token_close_other > 0 {
        add("S-TOKEN-CLOSE", format!("close 권한이 vault가 아닌 토큰 계정 {}개", s.token_close_other));
    }
    if s.hot_wallet_no_proof {
        add("S-HOT-NOPROOF", "대량 출금에 독립 증명이 걸려 있지 않음".into());
    }
    let mut counted: Vec<&str> = Vec::new();
    let penalty: u32 = f.iter().filter(|x| {
        let first = !counted.contains(&x.rule.id);
        if first { counted.push(x.rule.id); }
        first
    }).map(|x| x.rule.weight).sum();
    let installable = !f.iter().any(|x| x.rule.severity == Severity::Critical);
    f.sort_by(|a, b| b.rule.severity.cmp(&a.rule.severity));
    Report { score: 100u32.saturating_sub(penalty), installable, findings: f }
}

#[cfg(test)]
mod dedupe_tests {
    use super::*;

    #[test]
    fn a_rule_deducts_once_but_every_finding_is_listed() {
        let sl = |empty| SpendingLimitInfo { destinations_empty: empty };
        let s = Snapshot { spending_limits: vec![sl(true), sl(false), sl(true)], ..Default::default() };
        let r = score(&s);
        assert_eq!(r.findings.len(), 3);
        assert_eq!(r.score, 70, "S-SPEND 30 once (was 100 - 90 = 10)");
        assert!(!r.installable);

        let ext = NonceInfo { authority_is_member: true, created_by_member: false };
        let mem = NonceInfo { authority_is_member: true, created_by_member: true };
        let s = Snapshot { nonces: vec![ext.clone(), ext, mem.clone(), mem], ..Default::default() };
        let r = score(&s);
        assert_eq!(r.findings.len(), 4);
        assert_eq!(r.score, 100 - 25 - 10, "S-NONCE-EXT and S-NONCE-MEM once each");
    }
    #[test]
    fn one_of_one_is_low_threshold() {
        use crate::squads::Member;
        let ms = |th: u16, n: u8| Multisig { create_key: [0; 32], config_authority: [0; 32], threshold: th, time_lock: 60,
            transaction_index: 0, stale_transaction_index: 0, rent_collector: None, bump: 255,
            members: (0..n).map(|i| Member { key: [i + 1; 32], mask: PERM_VOTE }).collect() };
        for (th, n, low) in [(1u16, 1u8, true), (1, 2, true), (2, 3, false), (2, 2, false)] {
            let r = score(&Snapshot { multisig: Some(ms(th, n)), ..Default::default() });
            assert_eq!(r.findings.iter().any(|f| f.rule.id == "S-LOW-TH"), low, "{th}-of-{n}");
        }
    }
}
