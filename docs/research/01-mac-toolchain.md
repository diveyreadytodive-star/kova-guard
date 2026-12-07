# Mac(arm64) 툴체인과 크레이트 호환 (2026-11-27, 읽기 전용 조사)

[미확인]은 1차 출처로 확인하지 못한 항목.

## 핵심
- Anchor 저장소가 `otter-sec/anchor`로 옮겨졌다(공식 설치 문서도 이 URL).
- **Rust 버전 충돌**: litesvm 0.18.x의 MSRV는 1.97.1. Anchor 1.2.2 `anchor init` 템플릿은 `rust-toolchain.toml`을 1.89.0으로 고정하고 `litesvm = "0.15.0"`을 쓴다. → 템플릿을 고쳐 호스트 Rust 1.97.1+로 올린다. SBF 빌드는 platform-tools 내장 rustc(v1.57 = Rust 1.95, LLVM 22)라 영향 없음.
- Anchor 1.2.2 macOS arm64 사전 빌드: `anchor-1.2.2-aarch64-apple-darwin`, sha256 `fbfa9dc5c130dde033970aad20271ca10f1d20e9abcb78506c29b6c1684cc7d1`.

## 권장 고정 버전
| 구성요소 | 버전 |
|---|---|
| Agave CLI | 4.4.1 (커밋 5bb30402) |
| platform-tools | v1.57 (cargo-build-sbf 4.4.0) |
| Rust 호스트 | 1.97.1 이상 |
| anchor-cli / anchor-lang | 1.2.2 |
| litesvm (crate) | =0.18.2, features = ["precompiles"] |
| solana-keypair / signer | 3.x |
| solana-message / transaction | 4.x |
| Node | 20.18 이상 |
| @solana/kit | 8.6.0 |
| litesvm (npm) | 1.6.2 (gitHead c848c56 = 0.18.2, nonce 수정 포함으로 판단) |

## 무결성 값
| 자산 | sha256 |
|---|---|
| agave v4.4.1 solana-release-aarch64-apple-darwin.tar.bz2 (75,376,596 B) | e60d66468977f6a5b5f17523ea3a1846ececfa7cc657efa0b9af279bd58db369 |
| agave v4.4.1 solana-release-aarch64-apple-darwin.yml | 7bb521eb083a70d44c3e5161215170ad9ff2fb2bb686d714e481741d850a8890 |
| platform-tools v1.57 platform-tools-osx-aarch64.tar.bz2 | 48c32c2ec3ac3729b5caf1fdd6c4145496125edf043b2662b0586bfbc932b34a (개발 세션이 GitHub API로 직접 확인) |
| anchor 1.2.2 aarch64-apple-darwin | fbfa9dc5c130dde033970aad20271ca10f1d20e9abcb78506c29b6c1684cc7d1 |

- 설치 스크립트(`release.anza.xyz/v4.4.1/install`)의 내부 무결성 검증은 [미확인] → 타르볼 + `shasum -a 256` 대조를 쓴다.
- avm은 0.31.0+에서 GitHub 릴리스 바이너리를 받고 해시 대신 **build provenance attestation**으로 검증한다(avm/src/lib.rs@v1.2.2).

## Anchor 1.2.2 요구 사항(CHANGELOG@v1.2.2)
- Solana 3.0 크레이트 기본, 1.2.1부터 `solana-v4` feature로 v4 크레이트 지원(#5081). MSRV 1.89, Node 20.18+.
- 1.0부터 Solana CLI 의존 제거(balance·airdrop·deploy 자체 구현, #4099). Agave 4.4.1과의 공식 호환 명시는 [미확인].

## 0.31/0.32 대비 꼭 알아야 할 변경
- 중복 mutable 계정 기본 거부(`dup` 제약으로 허용, #3946)
- Accounts의 `AccountInfo` deprecated → `UncheckedAccount`(#3854)
- CPI 컨텍스트에서 program AccountInfo 제거(#2762), CPI 반환값 program ID 검증(#4411)
- `#[error_code]` 프로그램당 1개(#4300)
- legacy IDL 명령 제거 → Program Metadata(#3798)
- `declare_program!`: `utils` → `parsers`(#4151)
- TS 패키지 `@anchor-lang/core`(#4141)
- all-zero discriminator 거부(#4645), 자기 자신으로 close 거부(#5202)
- litesvm이 `anchor init` 기본 테스트 템플릿(#4316): `InstructionData`/`ToAccountMetas` + `include_bytes!(…/deploy/x.so)`

## litesvm 0.18.2 + anchor-lang 1.2.2 타입 호환
- semver-trick 구조라 Pubkey/Instruction이 하나로 합쳐질 것으로 **추정**, 컴파일 확인은 [미확인].
- 안전책: 테스트 크레이트에서 `anchor-lang = { version = "1.2.2", features = ["solana-v4"] }`, 프로그램 크레이트는 `features = ["no-entrypoint"]`로 의존. 문제 시 `cargo tree -d -i solana-address`.
- 대안: litesvm 0.17.0(MSRV 1.89)은 0.18.2 nonce 수정이 빠짐 → 쓰지 않는다.

## Mac 설정 체크리스트
1. `xcode-select --install` → `xcode-select -p`
2. rustup 설치 → `rustup toolchain install 1.97.1`, 프로젝트 `rust-toolchain.toml`에 1.97.1 → `rustc -vV` host가 `aarch64-apple-darwin`
3. Agave 타르볼 다운로드 → `shasum -a 256` 대조 → `tar jxf` → PATH에 `solana-release/bin` → `solana --version`, `cargo-build-sbf --version`
4. platform-tools: 첫 `cargo-build-sbf`가 `~/.cache/solana/v1.57/`에 받음. 수동이면 digest 대조
5. `cargo install --git https://github.com/otter-sec/anchor --tag v1.2.2 avm --force` → `avm install 1.2.2 && avm use 1.2.2` → `anchor --version`
6. 테스트 크레이트 의존성 설정 → `cargo tree -d | grep -E "solana-(address|pubkey|instruction)"`
7. `anchor build && cargo test`
8. 웹: `node -v` ≥ 20.18, `npm i @solana/kit@8.6.0 litesvm@1.6.2`, `npm ls litesvm-darwin-arm64`

## 출처
- https://github.com/otter-sec/anchor/blob/v1.2.2/CHANGELOG.md
- https://github.com/otter-sec/anchor/blob/v1.2.2/cli/src/template.rs
- https://github.com/otter-sec/anchor/blob/v1.2.2/avm/src/lib.rs
- https://github.com/otter-sec/anchor/blob/v1.2.2/docs/content/docs/installation.mdx
- https://api.github.com/repos/anza-xyz/agave/releases/tags/v4.4.1
- https://crates.io/api/v1/crates/litesvm/0.18.2/dependencies
- https://github.com/LiteSVM/litesvm/blob/c848c5617d1ae4d3f832fb0ca03e30c611a7ba52/CHANGELOG.md
- https://registry.npmjs.org/litesvm/1.6.2
