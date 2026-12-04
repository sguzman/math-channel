#!/usr/bin/env bash
set -euo pipefail
[[ $# == 3 ]] || { echo 'usage: assemble-final.sh opening.mp4 scored.mp4 output-dir' >&2; exit 2; }
i="$(realpath "$1")"; b="$(realpath "$2")"; mkdir -p "$3"; d="$(realpath "$3")"
o="$d/inside-the-error-final.mp4"
for pair in "217:$i" "4573:$b"; do
  n="${pair%%:*}"; f="${pair#*:}"
  [[ "$(ffprobe -v error -select_streams v:0 -show_entries stream=nb_frames -of csv=p=0 "$f")" == "$n" ]]
  [[ "$(ffprobe -v error -select_streams v:0 -show_entries stream=width,height,pix_fmt,r_frame_rate -of csv=p=0 "$f")" == "2560,1440,yuv420p,60/1" ]]
done
# Isolate video to prevent AAC priming/padding from affecting picture timestamps.
for k in intro body; do
  f="$i"; [[ "$k" == intro ]] || f="$b"
  ffmpeg -v error -y -i "$f" -map 0:v:0 -c copy -an "$d/$k.mp4"
done
printf "ffconcat version 1.0\nfile intro.mp4\nduration 3.616667\nfile body.mp4\n" > "$d/picture.ffconcat"
ffmpeg -v error -y -f concat -safe 1 -i "$d/picture.ffconcat" -map 0:v:0 -c copy "$d/picture.mp4"
# Decode each approved AAC stream once, trim/pad to its exact picture length,
# concatenate PCM and encode a single continuous AAC stream. No gain changes.
for k in intro body; do
  f="$i"; n=173600; [[ "$k" == intro ]] || { f="$b"; n=3658400; }
  ffmpeg -v error -y -i "$f" -map 0:a:0 -af "aresample=48000,apad,atrim=end_sample=$n" -ac 2 -c:a pcm_s24le -f s24le "$d/$k.pcm"
  [[ "$(wc -c < "$d/$k.pcm")" == "$((n*6))" ]]
done
cat "$d/intro.pcm" "$d/body.pcm" > "$d/combined.pcm"
ffmpeg -v error -y -i "$d/picture.mp4" -f s24le -ar 48000 -ac 2 -i "$d/combined.pcm" -map 0:v:0 -map 1:a:0 -c:v copy -c:a aac -b:a 256k -movflags +faststart "$o"
# Verify decoded image content in display order, independent of timestamp offsets.
for k in intro body final; do
  case "$k" in intro) f="$i";; body) f="$b";; final) f="$o";; esac
  ffmpeg -v error -xerror -threads 4 -i "$f" -map 0:v:0 -f framemd5 - | awk -F, '!/^#/{gsub(/ /,"",$6);print $6}' > "$d/$k.frames"
done
cat "$d/intro.frames" "$d/body.frames" > "$d/expected.frames"
cmp "$d/expected.frames" "$d/final.frames"
[[ "$(wc -l < "$d/final.frames")" == 4790 ]]
# Require continuous presentation timestamps on the 60 fps grid.
ffprobe -v error -select_streams v:0 -show_frames -show_entries frame=best_effort_timestamp_time -of csv=p=0 "$o" | awk -F, 'NF && $1 ~ /^[0-9]+[.][0-9]+$/{d=$1-n/60;if(d<0)d=-d;if(d>0.0001)bad=1;n++} END{if(n!=4790||bad)exit 1}'
ffmpeg -v error -xerror -i "$o" -map 0:a:0 -f null -
ffprobe -v error -show_streams -show_format "$o" > "$d/probe.txt"
ffprobe -v error -show_entries stream=duration -of csv=p=0 "$o" | awk 'NR==1{v=$1} NR==2{a=$1} END{d=v-a;if(d<0)d=-d;if(NR!=2||d>1/60)exit 1}'
ffmpeg -hide_banner -i "$o" -vn -af loudnorm=I=-22:TP=-2:LRA=11:print_format=json -f null - 2> "$d/loudness.txt"
awk -F'"' '/"input_i"/{i=$4+0;ni++} /"input_tp"/{p=$4+0;np++} END{printf "Final: %.2f LUFS, %.2f dBTP\n",i,p;if(ni!=1||np!=1||i < -24 || i > -20 || p > -2)exit 1}' "$d/loudness.txt"
# Inspect the join numerically: sample-to-sample discontinuity of source PCM
# at the join, and decoded AAC RMS error for each segment (no timing shift).
ffmpeg -v error -y -i "$o" -map 0:a:0 -af 'atrim=end_sample=3832000' -ac 2 -c:a pcm_s24le -f s24le "$d/decoded.pcm"
[[ "$(wc -c < "$d/decoded.pcm")" == 22992000 ]]
# Compare in FFmpeg using time-aligned PSNR-equivalent audio error statistics.
for k in intro body; do
  start=0; end=173600; [[ "$k" == intro ]] || { start=173600; end=3832000; }
  ffmpeg -hide_banner -f s24le -ar 48000 -ac 2 -i "$d/$k.pcm" -f s24le -ar 48000 -ac 2 -i "$d/decoded.pcm" -filter_complex "[1:a]atrim=start_sample=$start:end_sample=$end,asetpts=PTS-STARTPTS[decoded];[0:a][decoded]amix=inputs=2:weights='1 -1':normalize=0,astats=metadata=0:reset=0" -f null - 2> "$d/$k-audio-error.txt"
done
# Preserve a short join preview for editorial QA; this is not the master.
ffmpeg -v error -y -i "$o" -t 8 -vf scale=1280:720 -c:v libx264 -crf 20 -c:a aac -b:a 192k -movflags +faststart "$d/join-preview.mp4"
sha256sum "$o" > "$d/sha256.txt"
echo "Verified all 4790 decoded pictures and continuous presentation timestamps."
