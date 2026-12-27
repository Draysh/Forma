#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
cargo run --locked --release -p forma-studio --example components -- --kitten | \
    ffmpeg -loglevel error -y -f rawvideo -video_size 956x464 -pixel_format rgba -framerate 60 -i - \
        -an -c:v libx264 -preset fast -crf 14 -pix_fmt yuv420p -movflags +faststart proof/kitten.mp4
ffmpeg -loglevel error -y -i proof/kitten.mp4 \
    -filter_complex 'fps=30,scale=717:348:flags=lanczos,split[a][b];[a]palettegen[p];[b][p]paletteuse=dither=none' \
    -loop 0 proof/kitten.gif
