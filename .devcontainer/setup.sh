#!/usr/bin/env bash
set -euo pipefail
sudo apt-get update
sudo apt-get install -y binutils libc6-dev pkg-config
rustup show active-toolchain
cargo fetch --locked
