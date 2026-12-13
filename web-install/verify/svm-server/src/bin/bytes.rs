//! 기준 바이트 만들기: 가드 크레이트의 Anchor 타입(InitArgs, accounts::Initialize)으로 initialize 명령을,
//! 하니스(harness/src/bin/live.rs)와 같은 배치로 Squads 명령 데이터를 만든다. JSON 으로 출력한다.
//! 인자: inner_vault outer_ms attester creator create_key outer_customer guard_signer_hint
use anchor_lang::{InstructionData, ToAccountMetas};
use kova_guard::{InitArgs, PolicyData};
use serde_json::json;
use solana_address::Address;
use std::str::FromStr;

fn disc(name: &str) -> [u8; 8] {
    solana_sha256_hasher::hashv(&[format!("global:{name}").as_bytes()]).to_bytes()[..8].try_into().unwrap()
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn main() {
    let a: Vec<Address> = std::env::args().skip(1).map(|s| Address::from_str(&s).unwrap()).collect();
    let (iv, outer, attester, creator, create_key) = (a[0], a[1], a[2], a[3], a[4]);
    let gid = kova_guard::ID;
    let (guard_signer, _) = Address::find_program_address(&[b"signer", outer.as_ref()], &gid);
    let (config, _) = Address::find_program_address(&[b"guard", outer.as_ref()], &gid);
    let (book, _) = Address::find_program_address(&[kova_guard::SEED_BOOK, outer.as_ref()], &gid);

    // CLI 기본 정책과 같은 값 (cli/src/tx.rs PolicyArgs::write, cli/src/ops.rs install 기본값)
    let policy = PolicyData {
        m_auth: 2, auth_response: 0, m_owner: 2, m_config: 2, m_proof: 2, m_cap: 2,
        delay_secs: 60, exit_delay_secs: 7 * 86400, min_time_lock: 0,
        proof_threshold: 200_000_000, cap_window_secs: 3600, cap_lamports: 500_000_000, new_dest_cap_lamports: 150_000_000,
        m_token: 2, m_lookalike: 2,
        token_caps: Default::default(), token_cap_count: 0, unlisted_token_proof: 0,
    };
    let init = kova_guard::instruction::Initialize { args: InitArgs { policy, policy_authority: iv, attester, protocols: vec![] } };
    let metas = kova_guard::accounts::Initialize {
        payer: iv, customer: iv, multisig: outer, config, guard_signer,
        system_program: Address::from_str("11111111111111111111111111111111").unwrap(),
        book,
    }
    .to_account_metas(None);

    // 하니스 multisig_create_ix 와 같은 배치 (memo 없음)
    let msc = |threshold: u16, members: &[(Address, u8)]| {
        let mut w = disc("multisig_create_v2").to_vec();
        w.push(0); // config_authority None
        w.extend_from_slice(&threshold.to_le_bytes());
        w.extend_from_slice(&(members.len() as u32).to_le_bytes());
        for (k, m) in members {
            w.extend_from_slice(k.as_ref());
            w.push(*m);
        }
        w.extend_from_slice(&0u32.to_le_bytes()); // time_lock
        w.push(0); // rent_collector None
        w.push(0); // memo None
        w
    };
    let outer_msc = msc(2, &[(iv, 1 | 2), (guard_signer, 2 | 4)]);
    // 하니스 proposal_create_ix / approve_ix
    let mut pc = disc("proposal_create").to_vec();
    pc.extend_from_slice(&1u64.to_le_bytes());
    pc.push(0);
    let mut ap = disc("proposal_approve").to_vec();
    ap.push(0);
    let _ = (creator, create_key);
    println!(
        "{}",
        json!({
            "guard_program": gid.to_string(),
            "guard_signer": guard_signer.to_string(),
            "config": config.to_string(),
            "book": book.to_string(),
            "config_len": 8 + <kova_guard::GuardConfig as anchor_lang::Space>::INIT_SPACE,
            "book_len": 8 + core::mem::size_of::<kova_guard::GuardBook>(),
            "initialize_data": hex(&init.data()),
            "initialize_metas": metas.iter().map(|m| json!([m.pubkey.to_string(), m.is_signer, m.is_writable])).collect::<Vec<_>>(),
            "outer_multisig_create_v2_data": hex(&outer_msc),
            "proposal_create_1_data": hex(&pc),
            "proposal_approve_data": hex(&ap),
        })
    );
}
