#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
cargo run --locked --release -p forma-studio --example quiet -- --video | \
    ffmpeg -loglevel error -y -f rawvideo -video_size 1080x700 -pixel_format rgba -framerate 60 -i - \
        -an -c:v libx264 -preset fast -crf 15 -pix_fmt yuv420p -movflags +faststart proof/quiet.mp4
