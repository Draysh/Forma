#!/usr/bin/env bash
# Linux only. No clip access, recorder or audio device needed.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
cd "$here/.."
out="$PWD/target/qt-host"
mkdir -p "$out"
cargo build --locked --release --lib -p forma-engine --target-dir "$PWD/target"
rustc --edition 2021 --crate-type staticlib -O "$here/test/panel.rs" \
    -L dependency=target/release/deps --extern forma_engine=target/release/libforma_engine.rlib \
    -o "$out/libpanel.a"
g++ -std=c++20 -fPIC "$here/forma_item.cpp" "$here/forma_accessible.cpp" "$here/test/check.cpp" "$out/libpanel.a" \
    $(pkg-config --cflags --libs Qt6Quick Qt6Test) -o "$out/check"
cd "$out"
export QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software
export QT_NO_GLIB=1 QT_IM_MODULE=compose QT_QPA_PLATFORMTHEME=generic QT_FORCE_STDERR_LOGGING=1
for scale in 1 1.25 2; do
    QT_SCALE_FACTOR=$scale timeout 15s ./check
done
