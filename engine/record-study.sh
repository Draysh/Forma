#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
cargo run --locked --release -p forma-studio --example materials -- --video | \
    ffmpeg -loglevel error -y -f rawvideo -video_size 1360x761 -pixel_format rgba -framerate 60 -i - \
        -vf 'pad=iw:ih+1:0:0:0x080809' -an -c:v libx264 -preset fast -crf 15 -pix_fmt yuv420p -movflags +faststart proof/study.mp4
