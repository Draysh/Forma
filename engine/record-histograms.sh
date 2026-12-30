#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
out=${1:-proof/histograms}
mkdir -p "$out"
cargo build --locked --release --example histograms
cargo build --locked --release --example histograms --target wasm32-unknown-unknown
exe=$PWD/target/release/examples/histograms
(cd "$out" && "$exe")
"$exe" --film | ffmpeg -y -v error -f rawvideo -video_size 1920x660 -pixel_format rgba -framerate 60 -i - -vf 'scale=in_range=full:out_range=limited:out_color_matrix=bt709' -colorspace bt709 -color_trc bt709 -color_primaries bt709 -an -c:v libx264 -preset fast -crf 13 -pix_fmt yuv420p -movflags +faststart "$out/Histograms.mp4"
python3 - "$out" <<'PY'
from pathlib import Path
from base64 import b64encode
from html import escape
import sys
page=Path('web/histograms.html').read_text()
for key,path in [('BAT','web/mark.svg'),('WASM','target/wasm32-unknown-unknown/release/examples/histograms.wasm')]:
    page=page.replace('__'+key+'__',b64encode(Path(path).read_bytes()).decode())
(Path(sys.argv[1])/'Histograms.html').write_text(page.replace('__NOTICES__',escape(Path('../LICENSE').read_text()+'\n'+Path('THIRD_PARTY.txt').read_text())))
PY
