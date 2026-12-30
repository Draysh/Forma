#!/usr/bin/env bash
# Run from engine/. Keep this design comparison independent of the catalog.
set -euo pipefail
out=${1:-../audit/moonrise-sliders}
mkdir -p "$out"
cargo build --release --locked --offline -p forma-studio --example slider_studies
cargo build --release --locked --offline -p forma-studio --example slider_studies --target wasm32-unknown-unknown
bin="$PWD/target/release/examples/slider_studies"
(cd "$out" && "$bin")
python3 - "$out" <<'PY'
import base64, sys
from pathlib import Path
src = Path('studio/examples/slider_studies/preview.html').read_text()
wasm = Path('target/wasm32-unknown-unknown/release/examples/slider_studies.wasm')
(Path(sys.argv[1]) / 'Moonrise Sliders.html').write_text(src.replace('__WASM__', base64.b64encode(wasm.read_bytes()).decode('ascii')))
PY
"$bin" --film | ffmpeg -y -v error -f rawvideo -video_size 1920x828 -pixel_format rgba -framerate 60 -i - \
  -vf 'scale=in_range=full:out_range=limited:out_color_matrix=bt709' -colorspace bt709 -color_trc bt709 -color_primaries bt709 \
  -an -c:v libx264 -preset fast -crf 12 -pix_fmt yuv420p -movflags +faststart "$out/Moonrise Sliders.mp4"
