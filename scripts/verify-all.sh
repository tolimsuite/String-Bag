#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

run_checks() {
  local dir="$1"
  shift
  echo "==> $dir"
  (
    cd "$ROOT/$dir"
    cargo fmt -- --check
    cargo clippy --all-targets -- "$@" -D warnings
    cargo test
  )
}

run_checks crates/hive
run_checks crates/connectx
run_checks crates/endpoint
run_checks vendor/queen
run_checks core

echo "==> all checks passed"
