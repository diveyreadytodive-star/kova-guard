# source this on Windows after installing VS Build Tools 2022 (C++ workload): . scripts/env-msvc.sh
# Uses the MSVC host toolchain (fixes LiteSVM dlltool issue) + Agave 4.3.2 CLI.
export RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-msvc
export PATH="$HOME/.cargo/bin:$HOME/.local/share/solana/v4.3.2/solana-release/bin:$PATH"
