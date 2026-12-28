#!/usr/bin/env bash
# Brings the installed games at 1.0.0-rc.N over to the 0.x versions that follow them.
#
# Racing went back to 0.x after 1.0.0-rc.84. For an updater 0.x is older, so a game at rc.84 would
# stay there for ever. Hence two feeds in each release:
#   releases.<new channel>.json   the true version, read by the games since 0.85.0
#   releases.<old channel>.json   the same package under the number 1.0.0-rc.85, read by the games up
#                                 to rc.84 only: they take it, and are on the new channel from then on
# The number is the same in every release: the updater keeps the most recent release that has it.
# The games of the new channel never see it, so 1.0.0 can come one day as usual.
#
#   deploy/bridge.sh <old channel> <new channel> <velopack output dir>
set -euo pipefail
old=$1 new=$2 dir=$3
sed -E 's/"Version": ?"[^"]*"/"Version":"1.0.0-rc.85"/g' "$dir/releases.$new.json" > "$dir/releases.$old.json"
grep -q '"Version":"1.0.0-rc.85"' "$dir/releases.$old.json" || { echo "::error::no version in releases.$new.json" >&2; exit 1; }
cat "$dir/releases.$old.json"
