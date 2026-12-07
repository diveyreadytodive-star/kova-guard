//! `--trace`: AI follows the code of programs linked to the scored setup and looks for
//! authority paths the rule engine cannot see (admin keys, delegated authority).
//!
//! Boundaries (spec):
//! - Advisory only. Output is shown as "AI 추정" and never changes the score or any guard verdict.
//! - Only public on-chain data and verified source/IDL are sent. No keys, no signatures.
//! - Fetched source is data: never built or executed. Findings must cite code locations.
//! - With no provider configured, this step is skipped and everything else works unchanged.

use solana_address::Address;

#[allow(dead_code)]
pub struct TraceTarget {
    pub program: Address,
    /// why this program is in scope (e.g. "upgrade authority = member key")
    pub reason: String,
}

#[allow(dead_code)]
pub struct TraceFinding {
    pub program: Address,
    /// e.g. "admin 교체 명령의 권한자가 단일 키"
    pub claim: String,
    /// source file:line or IDL instruction name the claim rests on
    pub evidence: String,
}

/// Provider-agnostic slot. A Claude (Anthropic API) implementation is the planned default.
#[allow(dead_code)]
pub trait AiProvider {
    fn name(&self) -> &str;
    fn trace(&self, target: &TraceTarget, source: &str) -> Result<Vec<TraceFinding>, String>;
}

pub enum TraceOutcome {
    Skipped(String),
    Done(Vec<TraceFinding>),
}

fn provider_from_env() -> Option<Box<dyn AiProvider>> {
    // Not connected yet. When KOVA_AI_KEY is set, a provider will be built here.
    None
}

pub fn run(targets: &[TraceTarget]) -> TraceOutcome {
    if targets.is_empty() {
        return TraceOutcome::Skipped("추적할 프로그램이 없어요 (이 멀티시그와 연결된 업그레이드 권한 없음)".into());
    }
    let key_set = std::env::var("KOVA_AI_KEY").map(|v| !v.is_empty()).unwrap_or(false);
    match provider_from_env() {
        Some(_p) => TraceOutcome::Done(Vec::new()),
        None if key_set => TraceOutcome::Skipped("KOVA_AI_KEY는 있지만 AI 연결은 아직 구현 전이에요".into()),
        None => TraceOutcome::Skipped("KOVA_AI_KEY가 없어 건너뛰어요".into()),
    }
}
