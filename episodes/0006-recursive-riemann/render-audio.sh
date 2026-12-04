#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
mkdir -p out/episode-0006-audio
rustc --edition=2024 --test episodes/0006-recursive-riemann/score.rs -o out/episode-0006-audio-tests
out/episode-0006-audio-tests
rustc --edition=2024 -O episodes/0006-recursive-riemann/score.rs -o out/episode-0006-audio-render
for kind in inside-the-error; do
  dir=out/episode-0006-audio
  out/episode-0006-audio-render "$kind" "$dir/$kind-raw.wav"
  # Measure first, then use static gain only: preserve musical dynamics.
  ffmpeg -hide_banner -i "$dir/$kind-raw.wav" -af loudnorm=I=-22:TP=-2:LRA=11:print_format=json -f null - 2> "$dir/$kind-input-measure.txt"
  input_i=$(sed -n 's/.*"input_i" : "\([^"]*\)".*/\1/p' "$dir/$kind-input-measure.txt" | tail -1)
  gain=$(awk -v i="$input_i" 'BEGIN{if(i !~ /^-?[0-9]+([.][0-9]+)?$/)exit 1; printf "%.3f",-22-i}')
  ffmpeg -v error -y -i "$dir/$kind-raw.wav" -af "volume=${gain}dB" -c:a pcm_s24le "$dir/$kind-master.wav"
  ffmpeg -v error -y -i "$dir/$kind-master.wav" -c:a libmp3lame -b:a 192k "$dir/$kind-preview.mp3"
  ffmpeg -v error -xerror -i "$dir/$kind-preview.mp3" -f null -
  ffmpeg -hide_banner -i "$dir/$kind-preview.mp3" -af loudnorm=I=-22:TP=-2:LRA=11:print_format=json -f null - 2> "$dir/$kind-preview-measure.txt"
  ffprobe -v error -show_streams -show_format "$dir/$kind-master.wav" > "$dir/$kind-probe.txt"
  awk -F'"' '/"input_i"/{i=$4+0;ni++} /"input_tp"/{p=$4+0;np++} END{printf "Measured preview: %.2f LUFS, %.2f dBTP\n",i,p; if(ni!=1||np!=1||i < -23 || i > -21 || p > -2)exit 1}' "$dir/$kind-preview-measure.txt"
  rm "$dir/$kind-raw.wav"
done
