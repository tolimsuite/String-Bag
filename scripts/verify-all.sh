#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

HOST_PACKAGES=(-p hive -p connectx -p endpoint -p engine -p smooth-core -p smooth-motion -p smooth-shapes)
WINDOWS_TARGET="x86_64-pc-windows-msvc"
WINDOWS_PACKAGES=(-p smooth-shell -p smooth-platform -p smooth-compose)

echo "==> cargo fmt --all -- --check"
cargo fmt --all -- --check

echo "==> host clippy"
cargo clippy "${HOST_PACKAGES[@]}" --all-targets -- -D warnings

echo "==> host tests"
cargo test "${HOST_PACKAGES[@]}"

echo "==> windows target clippy"
cargo clippy "${WINDOWS_PACKAGES[@]}" --target "$WINDOWS_TARGET" --all-targets -- -D warnings

echo "==> windows target check"
cargo check "${WINDOWS_PACKAGES[@]}" --target "$WINDOWS_TARGET" --all-targets

echo "==> all checks passed"
