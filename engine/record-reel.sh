#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
work=$(mktemp -d)
trap 'rm -f "$work/mix.f32" "$work/display.mp4"; rmdir "$work"' EXIT
REEL_AUDIO="$work/mix.f32" cargo run --locked --release -p forma-studio --example reel -- --video | \
    ffmpeg -loglevel error -f rawvideo -video_size 1120x720 -pixel_format rgba -framerate 60 -i - \
        -an -c:v libx264 -preset fast -crf 15 -pix_fmt yuv420p "$work/display.mp4"
ffmpeg -loglevel error -y -i "$work/display.mp4" -f f32le -ar 24000 -ac 1 -i "$work/mix.f32" \
    -c:v copy -c:a aac -b:a 96k -movflags +faststart proof/reel.mp4
