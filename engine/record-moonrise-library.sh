#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
mode=--video
size=1600x1000
default=proof/moonrise-library.mp4
if [[ ${1:-} == --collection || ${1:-} == --ranges || ${1:-} == --selection || ${1:-} == --nocturne || ${1:-} == --vogue ]]; then
    mode=$1
    size=960x600
    default=proof/moonrise-${mode#--}.mp4
    shift
fi
output=${1:-$default}
mkdir -p "$(dirname "$output")"
cargo run --locked --release -p forma-studio --example moonrise_library -- "$mode" |
    ffmpeg -loglevel error -y -f rawvideo -video_size "$size" -pixel_format rgba -framerate 60 -i - \
        -vf 'scale=in_range=full:out_range=limited:out_color_matrix=bt709' -colorspace bt709 -color_trc bt709 -color_primaries bt709 \
        -an -c:v libx264 -preset fast -crf 14 -pix_fmt yuv420p -movflags +faststart "$output"
