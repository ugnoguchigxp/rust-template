#!/usr/bin/env bash
set -euo pipefail
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --release --locked
(cd apps/web && npm ci && npm run build)
(cd apps/web && npx playwright test)
echo "verify: all deterministic checks passed"
