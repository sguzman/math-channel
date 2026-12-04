#!/usr/bin/env bash
set -euo pipefail
[[ $# == 3 ]] || { echo 'usage: mux-audio.sh approved.mp4 master.wav output-directory' >&2; exit 2; }
v=$1
a=$2
d=$3
mkdir -p "$d"
o="$d/inside-the-error-scored.mp4"
[[ "$(ffprobe -v error -select_streams v:0 -show_entries stream=nb_frames -of csv=p=0 "$v")" == 4573 ]]
[[ "$(ffprobe -v error -select_streams a:0 -show_entries stream=duration_ts -of csv=p=0 "$a")" == 3658400 ]]
ffmpeg -v error -y -i "$v" -i "$a" -map 0:v:0 -map 1:a:0 -c:v copy -c:a aac -b:a 256k -ar 48000 -movflags +faststart "$o"
for kind in source scored; do
  f="$v"; [[ "$kind" == source ]] || f="$o"
  ffprobe -v error -select_streams v:0 -show_packets -show_data_hash sha256 -show_entries packet=data_hash -of csv=p=0 "$f" > "$d/$kind.packets"
  ffmpeg -v error -xerror -threads 4 -i "$f" -map 0:v:0 -f framemd5 -y "$d/$kind.frames"
done
cmp "$d/source.packets" "$d/scored.packets"
cmp "$d/source.frames" "$d/scored.frames"
[[ "$(wc -l < "$d/scored.packets")" == 4573 ]]
ffmpeg -v error -xerror -i "$o" -map 0:a:0 -f null -
ffprobe -v error -show_streams -show_format "$o" > "$d/probe.txt"
ffmpeg -hide_banner -i "$o" -vn -af loudnorm=I=-22:TP=-2:LRA=11:print_format=json -f null - 2> "$d/loudness.txt"
awk -F'"' '/"input_i"/{i=$4+0;ni++} /"input_tp"/{p=$4+0;np++} END{printf "Final mix: %.2f LUFS, %.2f dBTP\n",i,p; if(ni!=1||np!=1||i < -23 || i > -21 || p > -2)exit 1}' "$d/loudness.txt"
ffprobe -v error -show_entries stream=duration -of csv=p=0 "$o" | awk 'NR==1{v=$1} NR==2{a=$1} END{d=v-a;if(d<0)d=-d;if(NR!=2||d>1/60)exit 1}'
sha256sum "$o" > "$d/sha256.txt"
echo "Packet and decoded-frame identities verified."
