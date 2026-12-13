//! Off-chain scorer: which incident-type compromises is this on-chain setup open to,
//! and which module closes each finding. One rule = one row; adding an incident's
//! lesson = adding rows (spec v0.2 §3, §7).
//!
//! Score system v2 (2026-12-13, docs/research/19-score-system-2026-12-13.md):
//! - 100 minus a fixed deduction per rule, once per rule. The deduction comes from the
//!   severity tier only (critical 40, high 20, medium 10), like CVSS qualitative bands.
//! - A critical finding caps the score at 39, so the grade is F however clean the rest is
//!   (the "weakest link" cap of SSL Labs grading).
//! - Grades: A 90+, B 75+, C 60+, D 40+, F below 40.
//! - Every rule ends in one of five states with the value read from the chain, so a
//!   100 shows why it is 100. Rules whose input could not be read are not counted as
//!   safe: the report keeps the score of what was read and the lowest score the unread
//!   rules could bring it to (`floor`).
//! - A rule the installed KOVA guard closes is listed as mitigated and deducts nothing.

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

impl Severity {
    /// The deduction of a rule of this tier. One number per tier, so a weight never
    /// needs its own justification beyond the tier.
    pub const fn weight(self) -> u32 {
        match self {
            Severity::Critical => 40,
            Severity::High => 20,
            Severity::Medium => 10,
            Severity::Info => 0,
        }
    }
}

/// A critical finding caps the score here (grade F).
pub const CRITICAL_CAP: u32 = 39;

#[derive(Clone, Copy, Debug)]
pub struct Rule {
    pub id: &'static str,
    pub technique: &'static str,
    /// one line: what an attacker does with this opening
    pub why: &'static str,
    pub incidents: &'static str,
    pub severity: Severity,
    /// = severity.weight(), kept as a field for the rule tables (CLI, web)
    pub weight: u32,
    pub closed_by: &'static str,
    /// the coverage item (CLI collect.rs and web kova.js) this rule is read from
    pub input: &'static str,
}

const fn rule_row(
    id: &'static str,
    severity: Severity,
    technique: &'static str,
    why: &'static str,
    incidents: &'static str,
    closed_by: &'static str,
    input: &'static str,
) -> Rule {
    Rule { id, technique, why, incidents, severity, weight: severity.weight(), closed_by, input }
}

pub const RULES: &[Rule] = &[
    rule_row("S-CTRL", Severity::Critical, "멀티시그 구성 약화",
        "설정 권한 키 하나로 멤버, 정족수, 대기를 바꿔 금고를 가져갈 수 있습니다.",
        "Squads 구조(config_authority 단독 변경)", "autonomous로 전환 후 구조 B", "멀티시그"),
    rule_row("S-SPEND", Severity::Critical, "정족수와 대기를 건너뛴 출금",
        "지출 한도가 있으면 멤버 한 명이 승인 없이 한도까지 꺼낼 수 있습니다.",
        "Squads 구조(spending_limit_use)", "spending limit 제거 + M-CONFIG", "spending limit"),
    rule_row("S-TL0", Severity::High, "사전 서명 + 즉시 실행",
        "승인과 실행 사이에 멈출 시간이 없어 잘못된 승인이 바로 실행됩니다.",
        "Drift 2026-04 (03-25 time_lock 0)", "구조 B(가드 실행) + M-CONFIG", "멀티시그"),
    rule_row("S-NOGUARD", Severity::High, "사전 서명 + 숨긴 명령",
        "승인만 모이면 안건에 숨은 명령까지 그대로 실행됩니다.",
        "Drift 2026-04, Kiln 2025-09, Bybit 2025-02, Radiant 2024-10", "구조 B", "가드"),
    rule_row("S-NONCE-EXT", Severity::High, "미리 받아 둔 서명(전조)",
        "멤버 아닌 주소가 멤버 키용 nonce를 만들었다면 서명을 미리 받아 두는 중일 수 있습니다.",
        "Drift 2026-04 (03-24 외부 주소가 멤버 키 authority nonce 생성)", "구조 B(가드 표는 미리 받을 수 없음) + 알림", "durable nonce"),
    rule_row("S-NONCE-MEM", Severity::Medium, "미리 받아 둔 서명",
        "만료되지 않는 서명을 받아 두었다가 나중에 실행할 수 있습니다.",
        "Drift 2026-04, Kiln 2025-09", "구조 B", "durable nonce"),
    rule_row("S-STAKE-KEY", Severity::High, "권한 이전 후 출금",
        "stake 출금 권한이 금고 밖 키 하나에 있어 그 키만으로 출금됩니다.",
        "Kiln 2025-09 (authorize 8개), Step 2026-01 (2개)", "권한을 바깥 vault로 + M-AUTH", "stake 권한"),
    rule_row("S-ADMIN-KEY", Severity::High, "관리자 교체",
        "프로토콜 관리자 키 하나로 설정과 자금 경로를 바꿀 수 있습니다.",
        "Drift 2026-04 (UpdateAdmin), Raydium 2022-12 (pool owner 키)", "admin을 바깥 vault로 + M-AUTH", "프로토콜 admin"),
    rule_row("S-UPG-KEY", Severity::High, "업그레이드 권한 탈취",
        "업그레이드 권한 키 하나로 프로그램 코드를 통째로 바꿀 수 있습니다.",
        "(관리자 권한보다 넓은 권한, Trail of Bits 키 위험 성숙도 1단계)", "upgrade authority를 바깥 vault로 + M-AUTH", "업그레이드 권한"),
    rule_row("S-HOT-NOPROOF", Severity::High, "서명 시스템의 정상형 대량 이체",
        "서명 시스템이 속으면 정상처럼 보이는 대량 이체가 그대로 나갑니다.",
        "Binance 2026-10 (SOL 965,455.1 한 건)", "M-PROOF + M-CAP", "핫월렛 출금 증명"),
    rule_row("S-TOKEN-DELEGATE", Severity::High, "남겨 둔 토큰 위임(approve)으로 인출",
        "위임받은 주소는 멀티시그 승인 없이 토큰을 옮길 수 있습니다.",
        "BadgerDAO 2021-12 (approve 주입), 지갑 드레이너", "Revoke + M-TOKEN", "토큰 위임"),
    rule_row("S-TOKEN-CLOSE", Severity::Medium, "토큰 계정 close 권한이 다른 키",
        "다른 키가 토큰 계정을 닫아 rent와 wrapped SOL을 가져갈 수 있습니다.",
        "(토큰 계정 권한 이전 패턴)", "close authority 해제 + M-TOKEN", "토큰 위임"),
    rule_row("S-LOW-TH", Severity::Medium, "소수 서명자로 충분",
        "투표 멤버 절반 이하의 키만 빼앗기면 안건이 통과합니다.",
        "Drift 2026-04 (2-of-5), Harmony 2022-06 (2-of-5), Radiant 2024-10 (3-of-11)", "threshold 상향(구조 B 안쪽 멀티시그)", "멀티시그"),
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
    /// rule ids whose input could not be read (12-13). Not counted as safe: they lower
    /// `Report::floor` instead of the score. Fill with `rules_for_input`.
    pub unverified: Vec<&'static str>,
    /// rule ids that do not apply to this kind of target (12-13)
    pub not_applicable: Vec<&'static str>,
    /// what the installed guard enforces now, read from its config (12-13). Without it an
    /// installed guard closes nothing: S-TL0 and the nonce rules are scored as unguarded.
    pub guard_protection: Option<GuardProtection>,
}

/// Module modes (0 Off, 1 Observe, 2 Enforce) and exit state of an installed guard (12-13).
/// Only Enforce blocks; Observe records and lets the proposal through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct GuardProtection {
    pub m_auth: u8,
    pub m_config: u8,
    pub m_proof: u8,
    pub m_cap: u8,
    /// 0 = no exit requested; otherwise the time from which the exit may run
    pub exit_ready_at: i64,
    pub exited: bool,
}

pub const MODE_ENFORCE: u8 = 2;

impl GuardProtection {
    pub fn from_view(v: &crate::guard_state::GuardView) -> Self {
        let p = &v.policy;
        Self { m_auth: p.m_auth, m_config: p.m_config, m_proof: p.m_proof, m_cap: p.m_cap, exit_ready_at: v.exit_ready_at, exited: v.exited }
    }
    /// the guard is staying: no exit requested and not exited
    pub fn staying(&self) -> bool {
        self.exit_ready_at == 0 && !self.exited
    }
    /// S-TL0 is closed when the guard stays and M-CONFIG enforces (rule table: structure B + M-CONFIG)
    pub fn closes_tl0(&self) -> bool {
        self.staying() && self.m_config == MODE_ENFORCE
    }
    /// a pre-signed vote is stopped when the guard stays and the modules that reject what such a
    /// vote is used for (authority change, outflow without proof, outflow above the cap) enforce
    pub fn closes_nonce(&self) -> bool {
        self.staying() && self.m_auth == MODE_ENFORCE && self.m_proof == MODE_ENFORCE && self.m_cap == MODE_ENFORCE
    }
    /// one line for the result: module modes and exit state
    pub fn line(&self) -> String {
        let m = |x: u8| match x {
            0 => "꺼짐",
            1 => "관찰만",
            2 => "켜짐",
            _ => "알 수 없음",
        };
        let exit = if self.exited {
            "가드 탈출함".to_string()
        } else if self.exit_ready_at != 0 {
            format!("탈출 요청 있음(실행 가능 시각 {})", self.exit_ready_at)
        } else {
            "탈출 요청 없음".to_string()
        };
        let mut t = format!("가드 모듈 M-CONFIG {}, M-AUTH {}, M-PROOF {}, M-CAP {}. {exit}", m(self.m_config), m(self.m_auth), m(self.m_proof), m(self.m_cap));
        if !self.closes_tl0() || !self.closes_nonce() {
            t.push_str(". 꺼지거나 관찰만 하는 모듈, 탈출 요청이 막지 못하는 규칙은 감점합니다");
        }
        t
    }
}

/// Rule ids read from one coverage item ("spending limit", "토큰 위임", ...).
pub fn rules_for_input(item: &str) -> impl Iterator<Item = &'static str> + '_ {
    RULES.iter().filter(move |r| r.input == item).map(|r| r.id)
}

#[derive(Clone, Debug)]
pub struct Finding {
    pub rule: &'static Rule,
    pub detail: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckState {
    /// found: deducts the rule's weight (once per rule)
    Deducted,
    /// read and not found
    Passed,
    /// found or possible, but the installed guard closes it: no deduction
    Mitigated,
    /// input could not be read: no deduction, lowers the floor
    Unverified,
    NotApplicable,
}

impl CheckState {
    pub fn as_str(self) -> &'static str {
        match self {
            CheckState::Deducted => "deducted",
            CheckState::Passed => "passed",
            CheckState::Mitigated => "mitigated",
            CheckState::Unverified => "unverified",
            CheckState::NotApplicable => "not_applicable",
        }
    }
}

/// One row of evidence per rule: what was read and what it did to the score.
#[derive(Clone, Debug)]
pub struct Check {
    pub rule: &'static Rule,
    pub state: CheckState,
    /// the value read from the chain, or why it could not be read
    pub value: String,
    pub deduction: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Grade {
    A,
    B,
    C,
    D,
    F,
}

impl Grade {
    pub fn of(score: u32) -> Grade {
        match score {
            90.. => Grade::A,
            75.. => Grade::B,
            60.. => Grade::C,
            40.. => Grade::D,
            _ => Grade::F,
        }
    }
    pub fn letter(self) -> &'static str {
        match self {
            Grade::A => "A",
            Grade::B => "B",
            Grade::C => "C",
            Grade::D => "D",
            Grade::F => "F",
        }
    }
    pub fn word(self) -> &'static str {
        match self {
            Grade::A => "양호",
            Grade::B => "보완 권장",
            Grade::C => "주의",
            Grade::D => "위험",
            Grade::F => "즉시 조치",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Report {
    /// 100 = nothing found; lower is worse (floored at 0).
    /// Each rule deducts its weight once, however many findings it has
    /// (2026-12-04: several spending limits or nonces no longer stack).
    /// A critical finding caps it at CRITICAL_CAP (12-13).
    pub score: u32,
    pub installable: bool,
    pub findings: Vec<Finding>,
    pub grade: Grade,
    /// true when a critical finding lowered the score to the cap
    pub capped: bool,
    /// some rule could not be read: the score covers what was read only
    pub partial: bool,
    /// the score if every unread rule were found (= score when nothing is unread)
    pub floor: u32,
    /// one row per rule, in RULES order
    pub checks: Vec<Check>,
    /// installed guard only: module modes and exit state, or why they were not counted (12-13)
    pub guard_line: Option<String>,
}

fn rule(id: &str) -> &'static Rule {
    RULES.iter().find(|r| r.id == id).expect("rule id")
}

fn nonce_detail(what: &str, guarded: bool, p: Option<&GuardProtection>) -> String {
    if guarded { format!("{what}, {}", not_closed(p, "M-AUTH, M-PROOF, M-CAP가 모두")) } else { what.to_string() }
}

/// why an installed guard does not close a rule (12-13)
fn not_closed(p: Option<&GuardProtection>, module: &str) -> String {
    match p {
        None => "가드 모듈을 읽지 못해 가드가 막음으로 치지 않음".into(),
        Some(p) if p.exited => "가드가 탈출해 가드가 막음으로 치지 않음".into(),
        Some(p) if p.exit_ready_at != 0 => "가드 탈출 요청이 있어 가드가 막음으로 치지 않음".into(),
        Some(_) => format!("가드의 {module} 켜져 있지 않아(Enforce 아님) 가드가 막음으로 치지 않음"),
    }
}

fn finish(penalty: u32, critical: bool) -> u32 {
    let raw = 100u32.saturating_sub(penalty);
    if critical { raw.min(CRITICAL_CAP) } else { raw }
}

pub fn score(s: &Snapshot) -> Report {
    let mut f: Vec<Finding> = Vec::new();
    // (rule id, value) for rules read and not found, or closed by the guard
    let mut passed: Vec<(&str, String)> = Vec::new();
    let mut mitigated: Vec<(&str, String)> = Vec::new();
    let mut add = |id: &str, detail: String| f.push(Finding { rule: rule(id), detail });
    let mut guarded = false;
    let mut closes_nonce = false;
    if let Some(ms) = &s.multisig {
        let voters = ms.members.iter().filter(|m| m.mask & PERM_VOTE != 0).count();
        if !ms.is_autonomous() {
            add("S-CTRL", "설정 변경 권한 키 있음(config_authority)".into());
        } else {
            passed.push(("S-CTRL", "설정 변경 권한 키 없음(autonomous), 멤버 투표로만 변경".into()));
        }
        guarded = s.guard.map(|g| crate::config::check_outer(ms, &g).is_ok()).unwrap_or(false);
        let closes_tl0 = guarded && s.guard_protection.map(|p| p.closes_tl0()).unwrap_or(false);
        closes_nonce = guarded && s.guard_protection.map(|p| p.closes_nonce()).unwrap_or(false);
        // F4 (12-12): with the guard as required voter and sole executor, time_lock 0 is the
        // required setting (the exit path needs it) and every execution passes the guard's
        // own wait, so S-TL0 applies to unguarded multisigs only.
        // 12-13: only a staying guard with M-CONFIG enforcing closes it
        if ms.time_lock == 0 && !guarded {
            add("S-TL0", "승인 후 대기 0초(time_lock)".into());
        } else if ms.time_lock == 0 && !closes_tl0 {
            add("S-TL0", format!("승인 후 대기 0초(time_lock), {}", not_closed(s.guard_protection.as_ref(), "M-CONFIG가")));
        } else if ms.time_lock == 0 {
            mitigated.push(("S-TL0", "승인 후 대기 0초, 실행은 가드만 하고 가드 검토와 대기를 거침".into()));
        } else {
            passed.push(("S-TL0", format!("승인 후 대기 {}초(time_lock)", ms.time_lock)));
        }
        // half or less of the voters, or a single key (1-of-1) is enough
        if voters > 0 && (ms.threshold <= 1 || (ms.threshold as usize) * 2 <= voters) {
            add("S-LOW-TH", format!("정족수 {}/{}, 투표 멤버 절반 이하", ms.threshold, voters));
        } else {
            passed.push(("S-LOW-TH", format!("정족수 {}/{}", ms.threshold, voters)));
        }
        if !guarded {
            add("S-NOGUARD", "KOVA 가드 없음, 실행 직전 검사 없음".into());
        } else {
            passed.push(("S-NOGUARD", "KOVA 가드 설치됨, 가드 표 필수이고 실행은 가드만".into()));
        }
    }
    if s.spending_limits.is_empty() {
        passed.push(("S-SPEND", "지출 한도(spending limit) 0개".into()));
    }
    for sl in &s.spending_limits {
        add("S-SPEND", if sl.destinations_empty { "목적지 제한 없는 지출 한도(spending limit)".into() } else { "지출 한도(spending limit) 있음".into() });
    }
    // 12-13: a pre-signed member vote cannot execute anything the guard rejects
    let (mut ext, mut mem) = (0u32, 0u32);
    for n in &s.nonces {
        if n.authority_is_member && !n.created_by_member {
            ext += 1;
            if !closes_nonce {
                add("S-NONCE-EXT", nonce_detail("멤버 키가 authority인 nonce를 멤버 아닌 주소가 생성", guarded, s.guard_protection.as_ref()));
            }
        } else if n.authority_is_member {
            mem += 1;
            if !closes_nonce {
                add("S-NONCE-MEM", nonce_detail("멤버 키가 authority인 nonce 계정", guarded, s.guard_protection.as_ref()));
            }
        }
    }
    for (id, n, what) in [("S-NONCE-EXT", ext, "멤버 아닌 주소가 만든 멤버 키 nonce"), ("S-NONCE-MEM", mem, "멤버 키 nonce")] {
        if closes_nonce && s.unverified.contains(&id) {
            mitigated.push((id, "nonce는 조회하지 않음. 미리 받은 표만으로는 실행되지 않음(가드 표 필요)".into()));
        } else if closes_nonce {
            mitigated.push((id, format!("{what} {n}개, 미리 받은 표만으로는 실행되지 않음(가드 표 필요)")));
        } else if n == 0 {
            passed.push((id, format!("{what} 0개")));
        }
    }
    if s.stake_single_key > 0 {
        add("S-STAKE-KEY", format!("금고 밖 단일 키가 출금 권한을 가진 stake 계정 {}개", s.stake_single_key));
    } else {
        passed.push(("S-STAKE-KEY", "금고 밖 단일 키가 출금 권한을 가진 stake 계정 0개".into()));
    }
    if s.admin_single_key {
        add("S-ADMIN-KEY", "프로토콜 관리자(admin)가 단일 키".into());
    } else {
        passed.push(("S-ADMIN-KEY", "단일 키 프로토콜 관리자 없음".into()));
    }
    if s.upgrade_single_key {
        add("S-UPG-KEY", "업그레이드 권한(upgrade authority)이 단일 키인 프로그램 있음".into());
    } else {
        passed.push(("S-UPG-KEY", "업그레이드 권한이 단일 키인 프로그램 없음".into()));
    }
    if s.token_delegated > 0 {
        add("S-TOKEN-DELEGATE", format!("위임(delegate)이 남은 금고 토큰 계정 {}개", s.token_delegated));
    } else {
        passed.push(("S-TOKEN-DELEGATE", "위임이 남은 금고 토큰 계정 0개".into()));
    }
    if s.token_close_other > 0 {
        add("S-TOKEN-CLOSE", format!("close 권한이 금고가 아닌 토큰 계정 {}개", s.token_close_other));
    } else {
        passed.push(("S-TOKEN-CLOSE", "close 권한이 금고가 아닌 토큰 계정 0개".into()));
    }
    if s.hot_wallet_no_proof {
        add("S-HOT-NOPROOF", "대량 출금에 독립 증명이 걸려 있지 않음".into());
    } else {
        passed.push(("S-HOT-NOPROOF", "증명 없는 대량 출금 경로 없음".into()));
    }

    // one row per rule. A finding beats everything; then mitigated, not applicable,
    // unverified (the reader said it could not look), passed.
    let mut checks: Vec<Check> = Vec::with_capacity(RULES.len());
    for r in RULES {
        let first = f.iter().find(|x| x.rule.id == r.id);
        let pick = |v: &[(&str, String)]| v.iter().find(|(id, _)| *id == r.id).map(|(_, t)| t.clone());
        let (state, value) = if let Some(x) = first {
            let n = f.iter().filter(|x| x.rule.id == r.id).count();
            (CheckState::Deducted, if n > 1 { format!("{} 외 {}건", x.detail, n - 1) } else { x.detail.clone() })
        } else if let Some(t) = pick(&mitigated) {
            (CheckState::Mitigated, t)
        } else if s.not_applicable.contains(&r.id) {
            (CheckState::NotApplicable, String::new())
        } else if s.unverified.contains(&r.id) {
            (CheckState::Unverified, String::new())
        } else if let Some(t) = pick(&passed) {
            (CheckState::Passed, t)
        } else {
            // multisig rules without a multisig in the snapshot
            (CheckState::NotApplicable, String::new())
        };
        let deduction = if state == CheckState::Deducted { r.weight } else { 0 };
        checks.push(Check { rule: r, state, value, deduction });
    }

    let penalty: u32 = checks.iter().map(|c| c.deduction).sum();
    let critical = checks.iter().any(|c| c.state == CheckState::Deducted && c.rule.severity == Severity::Critical);
    let unread: u32 = checks.iter().filter(|c| c.state == CheckState::Unverified).map(|c| c.rule.weight).sum();
    let unread_critical = checks.iter().any(|c| c.state == CheckState::Unverified && c.rule.severity == Severity::Critical);
    let score = finish(penalty, critical);
    let floor = finish(penalty + unread, critical || unread_critical);
    let installable = !critical;
    let guard_line = guarded.then(|| match &s.guard_protection {
        Some(p) => p.line(),
        None => "가드 모듈과 탈출 상태를 읽지 못해 가드가 막는 항목을 인정하지 않았습니다".to_string(),
    });
    f.sort_by(|a, b| b.rule.severity.cmp(&a.rule.severity));
    Report {
        score,
        installable,
        findings: f,
        grade: Grade::of(score),
        capped: critical && 100u32.saturating_sub(penalty) > CRITICAL_CAP,
        partial: unread > 0 || checks.iter().any(|c| c.state == CheckState::Unverified),
        floor,
        checks,
        guard_line,
    }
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
        assert_eq!(r.score, CRITICAL_CAP, "S-SPEND 40 once (100 - 40 = 60), then the critical cap");
        assert!(r.capped && r.grade == Grade::F);
        assert!(!r.installable);
        let c = r.checks.iter().find(|c| c.rule.id == "S-SPEND").unwrap();
        assert_eq!((c.state, c.deduction), (CheckState::Deducted, 40));
        assert!(c.value.contains("외 2건"), "{}", c.value);

        let ext = NonceInfo { authority_is_member: true, created_by_member: false };
        let mem = NonceInfo { authority_is_member: true, created_by_member: true };
        let s = Snapshot { nonces: vec![ext.clone(), ext, mem.clone(), mem], ..Default::default() };
        let r = score(&s);
        assert_eq!(r.findings.len(), 4);
        assert_eq!(r.score, 100 - 20 - 10, "S-NONCE-EXT and S-NONCE-MEM once each");
        assert_eq!(r.grade, Grade::C);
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

#[cfg(test)]
mod v2_tests {
    //! Score system v2 (12-13): tier weights, critical cap, grades, evidence rows, floor.
    use super::*;
    use crate::squads::{Member, PERM_EXECUTE, PERM_INITIATE};

    fn ms(th: u16, tl: u32, members: Vec<Member>, ctrl: bool) -> Multisig {
        Multisig { create_key: [0; 32], config_authority: if ctrl { [9; 32] } else { [0; 32] }, threshold: th, time_lock: tl,
            transaction_index: 0, stale_transaction_index: 0, rent_collector: None, bump: 255, members }
    }
    fn plain(n: u8) -> Vec<Member> {
        (0..n).map(|i| Member { key: [i + 1; 32], mask: PERM_INITIATE | PERM_VOTE | PERM_EXECUTE }).collect()
    }

    #[test]
    fn weights_follow_the_tier_only() {
        for r in RULES {
            assert_eq!(r.weight, r.severity.weight(), "{}", r.id);
            assert!(!r.why.is_empty() && !r.input.is_empty(), "{}", r.id);
            for t in [r.technique, r.why, r.incidents, r.closed_by] {
                assert!(!t.contains('·') && !t.contains('—'), "{}: {t}", r.id);
            }
        }
        assert_eq!((Severity::Critical.weight(), Severity::High.weight(), Severity::Medium.weight()), (40, 20, 10));
    }

    #[test]
    fn grade_bands() {
        for (s, g) in [(100, Grade::A), (90, Grade::A), (89, Grade::B), (75, Grade::B), (74, Grade::C), (60, Grade::C),
            (59, Grade::D), (40, Grade::D), (39, Grade::F), (0, Grade::F)] {
            assert_eq!(Grade::of(s), g, "{s}");
        }
    }

    #[test]
    fn a_critical_caps_an_otherwise_clean_setup() {
        // config authority on a 3-of-5 with a 1 day time lock: only S-CTRL and S-NOGUARD
        let r = score(&Snapshot { multisig: Some(ms(3, 86_400, plain(5), true)), ..Default::default() });
        let ids: Vec<&str> = r.findings.iter().map(|f| f.rule.id).collect();
        assert_eq!(ids, ["S-CTRL", "S-NOGUARD"]);
        assert_eq!(r.score, CRITICAL_CAP, "100 - 40 - 20 = 40 would be D; the cap makes it F");
        assert!(r.capped && r.grade == Grade::F && !r.installable);
    }

    #[test]
    fn every_rule_has_one_row_with_the_value_read() {
        let r = score(&Snapshot { multisig: Some(ms(3, 3600, plain(5), false)), ..Default::default() });
        assert_eq!(r.checks.len(), RULES.len());
        let row = |id: &str| r.checks.iter().find(|c| c.rule.id == id).unwrap();
        assert_eq!((row("S-TL0").state, row("S-TL0").value.as_str()), (CheckState::Passed, "승인 후 대기 3600초(time_lock)"));
        assert_eq!(row("S-LOW-TH").value, "정족수 3/5");
        assert_eq!(row("S-NOGUARD").state, CheckState::Deducted);
        assert_eq!(r.score, 80);
        assert_eq!((r.grade, r.partial, r.floor), (Grade::B, false, 80));
    }

    #[test]
    fn unread_rules_lower_the_floor_not_the_score() {
        let mut s = Snapshot { multisig: Some(ms(3, 3600, plain(5), false)), ..Default::default() };
        s.unverified.extend(rules_for_input("토큰 위임"));
        s.unverified.extend(rules_for_input("프로토콜 admin"));
        s.not_applicable.extend(rules_for_input("핫월렛 출금 증명"));
        let r = score(&s);
        assert_eq!(r.score, 80, "only S-NOGUARD");
        assert!(r.partial);
        assert_eq!(r.floor, 80 - 20 - 10 - 20, "S-TOKEN-DELEGATE, S-TOKEN-CLOSE, S-ADMIN-KEY");
        let row = |id: &str| r.checks.iter().find(|c| c.rule.id == id).unwrap().state;
        assert_eq!(row("S-TOKEN-CLOSE"), CheckState::Unverified);
        assert_eq!(row("S-HOT-NOPROOF"), CheckState::NotApplicable);
        // an unread critical rule (spending limit lookup failed) caps the floor, not the score
        let mut s2 = Snapshot { multisig: Some(ms(3, 3600, plain(5), false)), ..Default::default() };
        s2.unverified.extend(rules_for_input("spending limit"));
        let r2 = score(&s2);
        assert_eq!((r2.score, r2.floor, r2.installable), (80, CRITICAL_CAP, true));
    }

    #[test]
    fn the_installed_guard_mitigates_its_rules() {
        let guard = [77u8; 32];
        let members = vec![
            Member { key: [1; 32], mask: PERM_INITIATE | PERM_VOTE },
            Member { key: guard, mask: PERM_VOTE | PERM_EXECUTE },
        ];
        let nonce = NonceInfo { authority_is_member: true, created_by_member: false };
        let s = Snapshot { multisig: Some(ms(2, 0, members, false)), guard: Some(guard), nonces: vec![nonce], guard_protection: Some(ON), ..Default::default() };
        let r = score(&s);
        assert!(r.findings.is_empty(), "{:?}", r.findings.iter().map(|f| f.rule.id).collect::<Vec<_>>());
        assert_eq!((r.score, r.grade), (100, Grade::A));
        let row = |id: &str| r.checks.iter().find(|c| c.rule.id == id).unwrap();
        for id in ["S-TL0", "S-NONCE-EXT", "S-NONCE-MEM"] {
            assert_eq!(row(id).state, CheckState::Mitigated, "{id}");
        }
        assert_eq!(row("S-NOGUARD").state, CheckState::Passed);
        // mitigated nonce rules stay mitigated when the nonce lookup was not possible
        let mut s = s;
        s.nonces.clear();
        s.unverified.extend(rules_for_input("durable nonce"));
        let r = score(&s);
        assert_eq!((r.score, r.floor, r.partial), (100, 100, false));
        let row = r.checks.iter().find(|c| c.rule.id == "S-NONCE-EXT").unwrap();
        assert!(row.value.starts_with("nonce는 조회하지 않음"), "an unread count is never shown as 0: {}", row.value);
        assert_eq!(r.guard_line.as_deref(), Some("가드 모듈 M-CONFIG 켜짐, M-AUTH 켜짐, M-PROOF 켜짐, M-CAP 켜짐. 탈출 요청 없음"));
    }

    const ON: GuardProtection = GuardProtection { m_auth: 2, m_config: 2, m_proof: 2, m_cap: 2, exit_ready_at: 0, exited: false };

    fn guarded_with(p: Option<GuardProtection>) -> Report {
        let guard = [77u8; 32];
        let members = vec![
            Member { key: [1; 32], mask: PERM_INITIATE | PERM_VOTE },
            Member { key: guard, mask: PERM_VOTE | PERM_EXECUTE },
        ];
        let nonce = NonceInfo { authority_is_member: true, created_by_member: false };
        score(&Snapshot { multisig: Some(ms(2, 0, members, false)), guard: Some(guard), nonces: vec![nonce], guard_protection: p, ..Default::default() })
    }

    fn state(r: &Report, id: &str) -> (CheckState, String) {
        let c = r.checks.iter().find(|c| c.rule.id == id).unwrap();
        (c.state, c.value.clone())
    }

    #[test]
    fn a_module_that_is_off_or_observing_closes_nothing() {
        // M-CONFIG off: S-TL0 is deducted again, the nonce rules stay closed
        let r = guarded_with(Some(GuardProtection { m_config: 0, ..ON }));
        assert_eq!(state(&r, "S-TL0").0, CheckState::Deducted);
        assert!(state(&r, "S-TL0").1.contains("M-CONFIG가 켜져 있지 않아"), "{}", state(&r, "S-TL0").1);
        assert_eq!(state(&r, "S-NONCE-EXT").0, CheckState::Mitigated);
        assert_eq!(state(&r, "S-NOGUARD").0, CheckState::Passed);
        assert_eq!((r.score, r.grade), (80, Grade::B));
        assert!(r.guard_line.as_deref().unwrap().starts_with("가드 모듈 M-CONFIG 꺼짐, M-AUTH 켜짐"), "{:?}", r.guard_line);
        // M-CAP observing only: the pre-signed nonce rule is deducted, S-TL0 stays closed
        let r = guarded_with(Some(GuardProtection { m_cap: 1, ..ON }));
        assert_eq!(state(&r, "S-TL0").0, CheckState::Mitigated);
        assert_eq!(state(&r, "S-NONCE-EXT").0, CheckState::Deducted);
        assert!(state(&r, "S-NONCE-EXT").1.contains("M-AUTH, M-PROOF, M-CAP가 모두 켜져 있지 않아"), "{}", state(&r, "S-NONCE-EXT").1);
        assert_eq!(r.score, 80);
        assert!(r.guard_line.as_deref().unwrap().contains("M-CAP 관찰만"));
        // nonces not read and M-AUTH off: unverified, not mitigated
        let guard = [77u8; 32];
        let members = vec![Member { key: [1; 32], mask: PERM_INITIATE | PERM_VOTE }, Member { key: guard, mask: PERM_VOTE | PERM_EXECUTE }];
        let mut s = Snapshot { multisig: Some(ms(2, 0, members, false)), guard: Some(guard), guard_protection: Some(GuardProtection { m_auth: 0, ..ON }), ..Default::default() };
        s.unverified.extend(rules_for_input("durable nonce"));
        let r = score(&s);
        assert_eq!(state(&r, "S-NONCE-EXT").0, CheckState::Unverified);
        assert_eq!((r.score, r.floor, r.partial), (100, 70, true));
    }

    #[test]
    fn an_exit_request_or_unknown_modules_close_nothing() {
        // all modules on but an exit is requested: S-TL0 and the nonce rule are deducted
        let r = guarded_with(Some(GuardProtection { exit_ready_at: 1_800_000_000, ..ON }));
        assert_eq!((state(&r, "S-TL0").0, state(&r, "S-NONCE-EXT").0), (CheckState::Deducted, CheckState::Deducted));
        assert!(state(&r, "S-TL0").1.contains("탈출 요청이 있어"));
        assert_eq!(state(&r, "S-NOGUARD").0, CheckState::Passed, "the guard is still a member until the exit runs");
        assert_eq!((r.score, r.grade), (60, Grade::C));
        assert!(r.guard_line.as_deref().unwrap().contains("탈출 요청 있음(실행 가능 시각 1800000000)"));
        // exited
        let r = guarded_with(Some(GuardProtection { exited: true, ..ON }));
        assert_eq!(r.score, 60);
        assert!(state(&r, "S-TL0").1.contains("탈출해"));
        // modules not read: nothing is closed
        let r = guarded_with(None);
        assert_eq!(r.score, 60);
        assert!(state(&r, "S-TL0").1.contains("모듈을 읽지 못해"));
        assert!(r.guard_line.as_deref().unwrap().starts_with("가드 모듈과 탈출 상태를 읽지 못해"));
        // no guard: no guard line
        let r = score(&Snapshot { multisig: Some(ms(2, 0, plain(3), false)), ..Default::default() });
        assert_eq!(r.guard_line, None);
    }

    #[test]
    fn protection_is_read_from_a_layout_3_config() {
        let mut data = vec![0u8; crate::guard_state::GUARD_CONFIG_LEN];
        data[..8].copy_from_slice(&crate::guard_state::DISC_GUARD_CONFIG);
        // policy starts after discriminator, multisig, policy authority, attester and two bumps
        data[106..112].copy_from_slice(&[2, 1, 2, 0, 2, 1]); // m_auth, auth_response, m_owner, m_config, m_proof, m_cap
        let v = crate::guard_state::GuardView::parse(&data).expect("layout 3");
        let p = GuardProtection::from_view(&v);
        assert_eq!((p.m_auth, p.m_config, p.m_proof, p.m_cap, p.exit_ready_at, p.exited), (2, 0, 2, 1, 0, false));
        assert!(!p.closes_tl0() && !p.closes_nonce());
    }
}
