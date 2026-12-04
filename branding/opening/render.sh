#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
d=out/opening
mkdir -p "$d"
export PROOF_FORM_FONT="$(fc-match -f '%{file}' 'EB Garamond:style=Regular')"
family="$(fc-match -f '%{family}' 'EB Garamond:style=Regular')"
[[ ",$family," == *",EB Garamond,"* ]]
test -r "$PROOF_FORM_FONT"
cargo build --locked --release --bin proof-form-opening
bin=target/release/proof-form-opening
"$bin" render --out "$d/picture.mp4"
frames="$(ffprobe -v error -select_streams v:0 -show_entries stream=nb_frames -of csv=p=0 "$d/picture.mp4")"
[[ "$frames" =~ ^[0-9]+$ ]]
((frames >= 180 && frames <= 240))
"$bin" --sting "$d/sting.wav" "$frames"
ffmpeg -hide_banner -i "$d/sting.wav" -af loudnorm=I=-22:TP=-2:LRA=11:print_format=json -f null - 2> "$d/sting-measure.txt"
gain="$(awk -F'"' '/"input_i"/{if($4=="-inf")exit 1;g=-22-$4; if(g>12 || g< -12)exit 1;printf "%.3f",g}' "$d/sting-measure.txt")"
test -n "$gain"
ffmpeg -v error -y -i "$d/picture.mp4" -i "$d/sting.wav" -map 0:v:0 -map 1:a:0 -c:v copy -af "volume=${gain}dB" -c:a aac -b:a 256k -ar 48000 -movflags +faststart "$d/proof-form-opening.mp4"
o="$d/proof-form-opening.mp4"
ffmpeg -v error -xerror -i "$o" -f null -
ffprobe -v error -show_streams -show_format "$o" > "$d/probe.txt"
[[ "$(ffprobe -v error -select_streams v:0 -show_entries stream=width,height,r_frame_rate,pix_fmt -of csv=p=0 "$o")" == "2560,1440,yuv420p,60/1" ]]
[[ "$(ffprobe -v error -select_streams v:0 -show_entries stream=nb_frames -of csv=p=0 "$o")" == "$frames" ]]
[[ "$(ffprobe -v error -select_streams a:0 -show_entries stream=sample_rate,channels -of csv=p=0 "$o")" == "48000,2" ]]
ffprobe -v error -show_entries stream=duration -of csv=p=0 "$o" | awk 'NR==1{v=$1} NR==2{a=$1} END{d=v-a;if(d<0)d=-d;if(NR!=2||d>1/60)exit 1}'
ffmpeg -hide_banner -i "$o" -vn -af loudnorm=I=-22:TP=-2:LRA=11:print_format=json -f null - 2> "$d/loudness.txt"
awk -F'"' '/"input_i"/{i=$4+0;ni++} /"input_tp"/{p=$4+0;np++} END{printf "Opening: %.2f LUFS, %.2f dBTP\n",i,p;if(ni!=1||np!=1||i < -24 || i > -20 || p > -2)exit 1}' "$d/loudness.txt"
ffmpeg -v error -y -i "$o" -vf 'fps=2,scale=480:-1,tile=4x2' -frames:v 1 "$d/storyboard.png"
sha256sum "$o" > "$d/sha256.txt"
