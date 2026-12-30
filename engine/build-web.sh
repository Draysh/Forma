#!/bin/sh
set -eu
cd "$(dirname "$0")"
cargo run --locked --release -p forma-engine --example playback -- --check
cargo build --locked --release --target wasm32-unknown-unknown -p forma-studio --lib
mkdir -p site
cp web/index.html web/studio.html web/host.js web/embed.html web/website.* web/reference.css web/reference.js web/discovery.js studio/examples/first_control.rs web/lake.js web/mark.svg ../LICENSE THIRD_PARTY.txt LIBRARY.md site/
cp assets/*.ttf assets/Moonrise-OFL.txt site/
cargo run --locked --release -p forma-studio --example website
python3 tools/package.py --sdk-only
cp target/wasm32-unknown-unknown/release/forma_studio.wasm site/forma.wasm
cp assets/OFL-spacegrotesk.txt assets/Outfit-LICENSE site/
python3 web/standalone.py
