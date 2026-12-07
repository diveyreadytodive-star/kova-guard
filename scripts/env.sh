# source this: . scripts/env.sh
SC="$(ls -d $HOME/.rustup/toolchains/stable-x86_64-pc-windows-gnu/lib/rustlib/x86_64-pc-windows-gnu/bin/self-contained)"
export PATH="$HOME/.cargo/bin:$HOME/.local/share/solana/v4.3.2/solana-release/bin:$SC:$PATH"
