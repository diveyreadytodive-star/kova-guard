#!/usr/bin/env bash
# KOVA devnet: deploy the guard and run every scene against real Squads v4 on devnet.
#   scripts/devnet.sh build      # production guard build (floors: delay 60 s, exit 24 h)
#   scripts/devnet.sh build-dev  # development mode build (short waits: delay 10 s, exit 120 s)
#   scripts/devnet.sh deploy     # deploy a production build; refuses a dev build
#   scripts/devnet.sh deploy-dev # deploy a dev build; refuses a production build
#   scripts/devnet.sh deploy-prod # build and deploy the second program ID (production floors)
#                                 then run/extra/modules/exit with KOVA_PROD_ID=1 (reports 07-live-devnet-prod-*)
#                                # both need ~4 SOL on .keys/devnet-payer.json (buffer + program)
#   scripts/devnet.sh run        # phase 1: all scenes, ~1 SOL into a test vault
#   scripts/devnet.sh exit       # phase 2: guard exit, at least 24 h after phase 1
#   scripts/devnet.sh exit-demo  # dev mode only: scene 25 (exit request, stranger review refused, exit)
# Development mode: set KOVA_DEV=1 for run/exit/extra/modules against a dev deploy. The harness
# refuses a mismatch between KOVA_DEV and the deployed binary, and dev reports are written as
# docs/research/07-live-dev-*.md, titled "개발 모드(대기 단축)". In dev mode `run` also finishes
# the exit (phase 2) in the same run.
# Only devnet. The payer key is a throwaway key in .keys/ (gitignored).
set -euo pipefail
cd "$(dirname "$0")/.."
source scripts/env-msvc.sh >/dev/null 2>&1 || true
KEY=.keys/devnet-payer.json
URL=${KOVA_DEVNET_RPC:-https://api.devnet.solana.com}
SO=target/deploy/kova_guard.so
MARKER=KOVA-DEV-BUILD
PROD_KEY=.keys/kova_guard_prod-keypair.json   # second devnet program, production floors
is_dev() { grep -aq "$MARKER" "$SO"; }
deploy() {
  solana -u "$URL" -k "$KEY" balance
  solana program deploy "$SO" \
    --program-id target/deploy/kova_guard-keypair.json \
    -u "$URL" -k "$KEY" --with-compute-unit-price 1000
  solana program show 74kJqkYbYFHa3JH4eqRyLneCjvBNXkhYhiFx9BhpKvoX -u "$URL" -k "$KEY"
}
case "${1:-}" in
  build)     (cd programs/kova_guard && cargo build-sbf) ;;
  build-dev) (cd programs/kova_guard && cargo build-sbf --features dev) ;;
  deploy)
    if is_dev; then echo "refused: $SO is a dev build (short waits). Run 'scripts/devnet.sh build' first, or use deploy-dev."; exit 2; fi
    deploy ;;
  deploy-dev)
    if ! is_dev; then echo "refused: $SO is a production build. Run 'scripts/devnet.sh build-dev' first."; exit 2; fi
    echo "deploying a DEV build (short waits: delay 10 s, exit 120 s)"
    deploy ;;
  deploy-prod)
    # second program ID (AQvb…kSQ) with the production floors: build it here so nothing else can be deployed there
    (cd programs/kova_guard && cargo build-sbf --features prod-id)
    if is_dev; then echo "refused: prod-id build carries the dev marker"; exit 2; fi
    solana -u "$URL" -k "$KEY" balance
    solana program deploy "$SO" --program-id "$PROD_KEY" -u "$URL" -k "$KEY" --with-compute-unit-price 1000
    solana program show "$(solana-keygen pubkey "$PROD_KEY")" -u "$URL" -k "$KEY"
    # leave the default (main ID, production floors) build in target/deploy again
    (cd programs/kova_guard && cargo build-sbf) ;;
  run)  KOVA_RUN_DATE=${KOVA_RUN_DATE:-$(date +%F)} cargo run -q --release -p kova_harness --bin live -- devnet ;;
  exit) KOVA_RUN_DATE=${KOVA_RUN_DATE:-$(date +%F)} cargo run -q --release -p kova_harness --bin live -- devnet-exit ;;
  extra) KOVA_RUN_DATE=${KOVA_RUN_DATE:-$(date +%F)} cargo run -q --release -p kova_harness --bin live -- devnet-extra ;;
  modules) KOVA_RUN_DATE=${KOVA_RUN_DATE:-$(date +%F)} cargo run -q --release -p kova_harness --bin live -- devnet-modules ;;
  exit-demo) KOVA_RUN_DATE=${KOVA_RUN_DATE:-$(date +%F)} cargo run -q --release -p kova_harness --bin live -- devnet-exit-demo ;;  # scene 25, dev mode only
  *) echo "usage: scripts/devnet.sh build|build-dev|deploy|deploy-dev|deploy-prod|run|exit|extra|modules|exit-demo  (KOVA_DEV=1 dev mode, KOVA_PROD_ID=1 second program)"; exit 1 ;;
esac
