#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
command -v rustup >/dev/null || { echo "Install rustup first: https://rustup.rs" >&2; exit 1; }
rustup show active-toolchain
cargo fetch --locked
printf 'Hertz development dependencies are ready. Run scripts/validate.sh before submitting.\n'
