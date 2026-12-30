#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
output=${1:-proof/moonrise.mp4}
cargo run --locked --release -p forma-studio --example moonrise -- --video |
    ffmpeg -loglevel error -y -f rawvideo -video_size 1120x1400 -pixel_format rgba -framerate 60 -i - \
        -vf 'scale=in_range=full:out_range=limited:out_color_matrix=bt709' -colorspace bt709 -color_trc bt709 -color_primaries bt709 \
        -an -c:v libx264 -preset fast -crf 14 -pix_fmt yuv420p -movflags +faststart "$output"
