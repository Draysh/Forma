#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
cargo run --locked --release -p forma-studio --example controls -- --video | \
    ffmpeg -loglevel error -y -f rawvideo -video_size 1800x840 -pixel_format rgba -framerate 60 -i - \
        -an -c:v libx264 -preset fast -crf 15 -pix_fmt yuv420p -movflags +faststart proof/controls.mp4

# Isolate Balanced for a looping preview. The full recording keeps the 60 Hz timing.
ffmpeg -loglevel error -y -i proof/controls.mp4 \
    -filter_complex 'fps=30,crop=580:500:610:142,split[a][b];[a]palettegen[p];[b][p]paletteuse=dither=none' \
    -loop 0 proof/balanced.gif
