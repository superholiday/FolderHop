#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

echo "==> Running unit tests..."
cargo test --lib

echo "==> Building release binary..."
cargo build --release

ARCH="$(uname -m)"
OUT_DIR="dist/folderhop-linux-${ARCH}"
mkdir -p "$OUT_DIR"
cp target/release/folderhop "$OUT_DIR/folderhop"
chmod +x "$OUT_DIR/folderhop"

echo "==> Done: $OUT_DIR/folderhop"
ldd --version | head -n 1 || true
