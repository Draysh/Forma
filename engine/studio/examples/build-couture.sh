#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/../.."
cargo build --locked --release --example couture --target wasm32-unknown-unknown -p forma-studio
python3 - "${1:-Couture.html}" <<'PY'
import base64
from pathlib import Path
import sys
template = Path('studio/examples/couture.html').read_text()
module = Path('target/wasm32-unknown-unknown/release/examples/couture.wasm').read_bytes()
Path(sys.argv[1]).write_text(template.replace('MODULE64', base64.b64encode(module).decode()))
PY
