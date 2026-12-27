#!/usr/bin/env bash
# Makes the page of the game played alone, for itch.io, out of a module built with `--features solo`.
# The same script in every Joko Games project; CI and run.sh --web --solo call it.
#
#   deploy/web-solo.sh <app> <page> <module.wasm> <dir>
#
# <app> is the game's binary, <page> the folder of its web page. The folder made stands alone: every
# file it names is in it, it talks to no server, and any web host can serve it. wasm-bindgen must be
# the crate's version; the module ships unshrunk without wasm-opt.
set -euo pipefail

app=$1 page=$2 module=$3 out=$4
[ -f "$module" ] || { echo "error: $module is missing" >&2; exit 1; }

rm -rf "$out"
mkdir -p "$out"
cp -r "$page/." "$out/"
wasm-bindgen --target web --no-typescript --out-dir "$out" --out-name "$app" "$module"

# The site's shared script, for the pages that choose their language with it.
if grep -q 'src="/shared/joko.js"' "$out/index.html"; then
    curl -fsS --retry 3 https://jokogames.com/shared/joko.js -o "$out/joko.js"
    sed -i.bak 's#src="/shared/joko.js"#src="joko.js"#' "$out/index.html"
fi
# What the page takes from the site around it is not there.
sed -i.bak '/href="\.\.\//d' "$out/index.html"
rm -f "$out/index.html.bak"
if grep -nE '(src|href)="(/|\.\./|https?:)' "$out/index.html"; then
    echo "error: the page names files that are not beside it" >&2
    exit 1
fi

if command -v wasm-opt >/dev/null; then
    # The profile strips the section naming the WebAssembly features in use: they are named here.
    features="--enable-bulk-memory --enable-sign-ext --enable-nontrapping-float-to-int"
    features="$features --enable-mutable-globals --enable-reference-types --enable-multivalue"
    # shellcheck disable=SC2086
    wasm-opt -Oz $features "$out/${app}_bg.wasm" -o "$out/module.opt"
    mv "$out/module.opt" "$out/${app}_bg.wasm"
else
    echo "warning: wasm-opt is missing, the module ships unshrunk" >&2
fi
du -ah "$out"
