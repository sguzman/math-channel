#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p out/branding
for font in 'EB Garamond' Inter; do
  family="$(fc-match -f '%{family}' "$font")"
  [[ ",$family," == *",$font,"* ]] || { echo "Missing required font: $font ($family)" >&2; exit 1; }
done
for source in branding/assets/*.svg; do
  name="$(basename "$source" .svg)"
  rsvg-convert "$source" -o "out/branding/$name.png"
done
cp out/branding/proof-form-monogram.png out/branding/avatar-800.png
cp out/branding/banner.png out/branding/banner-2560x1440.png
ffmpeg -v error -y -i out/branding/banner.png -vf 'crop=1546:423:507:508' -frames:v 1 out/branding/banner-mobile-preview.png
for pair in 'avatar-800 800x800' 'banner-2560x1440 2560x1440' 'banner-mobile-preview 1546x423' 'thumbnail-template 1280x720' 'title-composition 2560x1440' 'theorem-card 2560x1440'; do
  read -r name expected <<< "$pair"
  actual="$(ffprobe -v error -select_streams v:0 -show_entries stream=width,height -of csv=s=x:p=0 "out/branding/$name.png")"
  [[ "$actual" == "$expected" ]] || { echo "$name: $actual != $expected" >&2; exit 1; }
done
test "$(stat -c %s out/branding/banner-2560x1440.png)" -lt 6000000
test "$(stat -c %s out/branding/avatar-800.png)" -lt 15000000
actual="$(ffprobe -v error -select_streams v:0 -show_entries stream=width,height,pix_fmt -of csv=p=0 out/branding/proof-form-watermark.png)"
[[ "$actual" == "150,150,rgba" ]] || { echo "Unexpected watermark format: $actual" >&2; exit 1; }
test "$(stat -c %s out/branding/proof-form-watermark.png)" -lt 1000000
rsvg-convert episodes/0006-recursive-riemann/thumbnail.svg -o out/branding/inside-the-error-thumbnail.png
actual="$(ffprobe -v error -select_streams v:0 -show_entries stream=width,height -of csv=s=x:p=0 out/branding/inside-the-error-thumbnail.png)"
[[ "$actual" == "1280x720" ]]
test "$(stat -c %s out/branding/inside-the-error-thumbnail.png)" -lt 2000000
