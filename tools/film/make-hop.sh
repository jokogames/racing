#!/usr/bin/env bash
# Cuts the bunny hop film of Racing: thirty seconds from the green light of Halo, 1280x720 and a
# true 60 images a second. It takes two films of the same race, in step with each other, recorded
# with --record-video, --record-slow and --record-from=-0.6: a/film.mp4, the player,
# and b/film.mp4, a spectator with --camera tv; and the first drop of the music of worlds.rs.
#
#     bash tools/film/make-hop.sh <folder of a and b> <music.wav> <out.mp4>
set -euo pipefail
TAKES=$1 MUSIC=$2 OUT=$3
FONT=$(mktemp -d)
cp client/assets/fonts/Saira.ttf "$FONT/saira.ttf"

# Which take, from which image to which: on the music's beats, 25.7 images apart, the green light
# being image 36.
CUTS="a 20 113
b 113 190
a 190 653
b 653 962
a 962 1065
b 1065 1219
a 1219 1322
b 1322 1476
a 1476 1820"

graph="" chain="" n=0
while read -r take from to; do
    input=0; [ "$take" = b ] && input=1
    graph="$graph[$input:v]trim=start_frame=$from:end_frame=$to,setpts=PTS-STARTPTS[v$n];"
    chain="$chain[v$n]"
    n=$((n + 1))
done <<< "$CUTS"
appear() { echo "alpha='clip((t-$1)/0.3,0,1)'"; }
graph="$graph${chain}concat=n=$n:v=1:a=0,\
drawtext=fontfile=saira.ttf:text='30 s of bunny hopping':fontsize=58:fontcolor=white:borderw=2:bordercolor=white:shadowcolor=black@0.8:shadowx=4:shadowy=4:x=(w-text_w)/2:y=76:$(appear 26.35),\
drawtext=fontfile=saira.ttf:text='40.5 s to drift as far':fontsize=36:fontcolor=0x7FE8FF:borderw=1:bordercolor=0x7FE8FF:shadowcolor=black@0.8:shadowx=3:shadowy=3:x=(w-text_w)/2:y=142:$(appear 27.2),\
fade=t=in:st=0:d=0.15,fade=t=out:st=29.5:d=0.5,\
scale=in_color_matrix=bt601:out_color_matrix=bt709,format=yuv420p[v];\
[2:a]atrim=start=0.3333:duration=30,asetpts=PTS-STARTPTS,volume=0.75,aformat=channel_layouts=stereo[game];\
[3:a]atrim=start=6.5905:duration=30,asetpts=PTS-STARTPTS,volume=0.6,aformat=channel_layouts=stereo[music];\
[game][music]amix=inputs=2:normalize=0,alimiter=limit=0.9,afade=t=out:st=28.8:d=1.2[a]"

TAKES=$(realpath "$TAKES") MUSIC=$(realpath "$MUSIC") OUT=$(realpath -m "$OUT")
cd "$FONT"
"${FFMPEG:-ffmpeg}" -y -nostdin -loglevel error -threads 2 -i "$TAKES/a/film.mp4" -i "$TAKES/b/film.mp4" \
    -i "$TAKES/a/sound.wav" -i "$MUSIC" -filter_complex "$graph" -map "[v]" -map "[a]" -t 30 -r 60 \
    -c:v libx264 -preset slow -crf 17 -threads 2 -colorspace bt709 -color_primaries bt709 -color_trc bt709 \
    -c:a aac -b:a 192k -movflags +faststart "$OUT"
rm -r "$FONT"
echo "$OUT"
