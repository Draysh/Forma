#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
cargo run --locked --release -p forma-studio --example components -- --video | \
    ffmpeg -loglevel error -y -f rawvideo -video_size 1680x1197 -pixel_format rgba -framerate 60 -i - \
        -vf 'pad=iw:ih+1' -an -c:v libx264 -preset fast -crf 15 -pix_fmt yuv420p -movflags +faststart proof/components.mp4
ffmpeg -loglevel error -y -i proof/components.mp4 \
    -filter_complex 'fps=24,crop=1584:1008:48:132,scale=792:-1:flags=lanczos,split[a][b];[a]palettegen[p];[b][p]paletteuse=dither=none' \
    -loop 0 proof/components.gif
