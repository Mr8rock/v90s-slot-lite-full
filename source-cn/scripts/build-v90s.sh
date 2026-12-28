#!/bin/sh
# Build Slot Lite R31 with the V90S keymap for 640x480 (4:3).
# Requires Rust 1.96 and an aarch64-unknown-linux-gnu target/linker.
set -eu

cd "$(dirname "$0")/.."

export SLOT_KEYMAP=v90s

cargo test --locked -p slot --test evdev

cargo build --locked --profile device -p slot \
  --no-default-features --features device,panel-4x3

echo "Built: target/device/slot"
file target/device/slot 2>/dev/null || true
