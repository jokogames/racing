#!/usr/bin/env bash
# Cuts the trailer of the twelve circuits: 43 seconds, 1280x720 and a true 60 images a second, on
# the bars of its own music (worlds.rs, 140 BPM). The takes are films of races recorded with
# --record-video and --record-slow, the player's view in <take>/a and a spectator's in <take>/b,
# each a film.mp4 and its sound.wav; tools/film/worlds-cuts.txt says what is cut from which.
#
#     FILM_LANG=fr SITE=example.org/racing \
#         bash tools/film/make-worlds.sh <folder of takes> <music.wav> <out.mp4>
#
# FILM_LANG is en (the default) or fr. The site's address written at the end is given when the film
# is made, never stored here.
set -euo pipefail
TAKES=$(realpath "$1") MUSIC=$(realpath "$2") OUT=$(realpath -m "$3")
CUTS=$(realpath "${CUTS:-tools/film/worlds-cuts.txt}")
SITE=${SITE:- }
if [ "${FILM_LANG:-en}" = fr ]; then
    OPENING="DOUZE NOUVEAUX CIRCUITS" PLAY="LE 1ER JANVIER 2027, DANS TON NAVIGATEUR"
else
    OPENING="TWELVE NEW CIRCUITS" PLAY="JANUARY 1, 2027, IN YOUR BROWSER"
fi
WORK=$(mktemp -d)
cp client/assets/fonts/Saira-Italic.ttf "$WORK/saira.ttf"
cd "$WORK"

# In images: a bar is 4 beats of 140 BPM. Each cut falls on the image nearest to its beat.
at_bar() { awk -v bar="$1" 'BEGIN { printf "%d", bar * 60 * 240 / 140 + 0.5 }'; }
seconds() { awk -v image="$1" 'BEGIN { printf "%.4f", image / 60 }'; }

chain="" inputs=() graph="" sound="" captions="" bar=0 n=0 number=0
while read -r take first bars name; do
    case "$take" in ''|'#'*) continue ;; esac
    from=$(at_bar "$bar")
    bar=$(awk -v a="$bar" -v b="$bars" 'BEGIN { print a + b }')
    to=$(at_bar "$bar")
    length=$((to - from))
    start=$(awk -v f="$first" 'BEGIN { printf "%.5f", (f > 0 ? f - 0.25 : 0) / 60 }')
    inputs+=(-ss "$start" -t "$(seconds $((length + 6)))" -i "$TAKES/${PREFIX:-}$take/film.mp4")
    inputs+=(-ss "$(seconds "$first")" -t "$(seconds $((length + 6)))" -i "$TAKES/${PREFIX:-}$take/sound.wav")
    graph+="[$((2 * n)):v]trim=end_frame=$length,setpts=N/(60*TB),setsar=1[v$n];"
    graph+="[$((2 * n + 1)):a]aformat=sample_rates=48000:channel_layouts=stereo,apad,"
    graph+="atrim=duration=$(seconds "$length"),asetpts=PTS-STARTPTS,"
    graph+="afade=t=in:d=0.015,afade=t=out:st=$(seconds $((length - 2))):d=0.03[a$n];"
    chain+="[v$n][a$n]"
    if [ -n "${name:-}" ]; then
        # The name of the circuit slides in on the cut, its number over it.
        number=$((number + 1))
        begin=$(seconds "$from") end=$(seconds "$to")
        look="fontfile=saira.ttf:shadowcolor=black@0.75:enable='between(t,$begin,$end)'"
        slide="x='64-90*pow(1-clip((t-$begin)/0.28,0,1),3)':alpha='clip((t-$begin)/0.16,0,1)'"
        captions+=",drawtext=$look:text='$(printf '%02d' $number)':fontsize=30:fontcolor=0x7FE8FF:borderw=1:bordercolor=0x7FE8FF:shadowx=2:shadowy=2:$slide:y=566"
        captions+=",drawtext=$look:text='$name':fontsize=78:fontcolor=white:borderw=3:bordercolor=white:shadowx=4:shadowy=4:$slide:y=596"
    fi
    n=$((n + 1))
done < <(tr -d '\r' < "$CUTS")
images=$(at_bar "$bar")
length=$(seconds "$images")

# The opening line, then the title over the last shot.
seen() { echo "alpha='clip((t-$1)/0.5,0,1)*clip(($2-t)/0.4,0,1)'"; }
title=$(seconds "$(at_bar 22)")
later() { awk -v a="$title" -v b="$1" 'BEGIN { print a + b }'; }
type="fontfile=saira.ttf:shadowcolor=black@0.8:shadowx=4:shadowy=4:x=(w-text_w)/2"
captions+=",drawtext=$type:text='$OPENING':fontsize=66:fontcolor=white:borderw=3:bordercolor=white:y=(h-text_h)/2-10:$(seen 0.9 3.3)"
captions+=",eq=contrast=0.8:brightness=-0.07:saturation=1.15:enable='gte(t,$title)'"
captions+=",drawtext=$type:text='RACING':fontsize=176:fontcolor=white:borderw=8:bordercolor=white:y=208:$(seen "$title" 99)"
captions+=",drawtext=$type:text='$PLAY':fontsize=38:fontcolor=0x7FE8FF:borderw=1:bordercolor=0x7FE8FF:y=410:$(seen "$(later 0.86)" 99)"
captions+=",drawtext=$type:text='$SITE':fontsize=48:fontcolor=white:borderw=1:bordercolor=white:y=468:$(seen "$(later 0.86)" 99)"

graph+="${chain}concat=n=$n:v=1:a=1[cut][game];"
graph+="[cut]null$captions,fade=t=in:d=0.6,fade=t=out:st=$(seconds $((images - 54))):d=0.9,"
graph+="scale=in_color_matrix=bt601:out_color_matrix=bt709,format=yuv420p[v];"
graph+="[$((2 * n)):a]atrim=duration=$length,aformat=sample_rates=48000:channel_layouts=stereo,volume=0.72[music];"
graph+="[game]volume=0.5[race];[race][music]amix=inputs=2:normalize=0,alimiter=limit=0.9,"
graph+="afade=t=out:st=$(seconds $((images - 72))):d=1.2[a]"
echo "$graph" > graph.txt

"${FFMPEG:-ffmpeg}" -y -nostdin -loglevel error "${inputs[@]}" -i "$MUSIC" \
    -filter_complex_threads 1 -/filter_complex graph.txt -map "[v]" -map "[a]" -t "$length" -r 60 \
    -c:v libx264 -preset slow -crf "${CRF:-17}" -threads "${THREADS:-2}" \
    -colorspace bt709 -color_primaries bt709 -color_trc bt709 \
    -c:a aac -b:a 192k -movflags +faststart "$OUT"
rm -r "$WORK"
echo "$OUT: $images images, $length s"
