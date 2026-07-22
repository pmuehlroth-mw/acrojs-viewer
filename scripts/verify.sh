#!/usr/bin/env bash
# Verify — the ONE per-iteration gate (see docs/workflow.md).
# Non-interactive; exits non-zero on the first failure.
set -euo pipefail

# Ensure cargo is on PATH even in a fresh non-login shell.
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"

echo "==> cargo fmt --check"
cargo fmt --all -- --check

echo "==> cargo clippy -D warnings"
cargo clippy --all-targets --all-features -- -D warnings

echo "==> cargo test"
cargo test --all

echo "==> verify OK"
