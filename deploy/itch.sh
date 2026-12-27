#!/usr/bin/env bash
# Puts the latest GitHub release on the game's itch.io page.
# The same script in every Joko Games project; itch.yml calls it and gives it its variables.
#
#   deploy/itch.sh look           is the page there? writes found= and published= for the workflow
#   deploy/itch.sh stage <dir>    prepares one folder per itch.io channel
#   deploy/itch.sh push <dir>     sends them with butler
#
# Channels (itch.io reads the system from the name): windows, linux, mac, android, web. The plain
# builds go there, not the installers: itch.io's app installs and updates the game itself, and a game
# that Velopack did not install looks for no update (client's update.rs), so the two never meet.
#
# The browser game there is the one played alone (CI's "Build web (solo)"), not the one of
# jokogames.com/play, which plays on the server.
#
# Environment: TARGET (user/page), TITLE, APP (the game's binary), FILES (start of the release's file
# names); BUTLER_API_KEY to look and push; GH_TOKEN and GH_REPO to stage.
set -euo pipefail

say() { [ -z "${GITHUB_OUTPUT:-}" ] || echo "$1" >> "$GITHUB_OUTPUT"; echo "$1"; }

look() {
    if [ -z "${BUTLER_API_KEY:-}" ]; then
        echo "::warning::itch.io skipped: this repository has no BUTLER_API_KEY secret"
        say found=false
        return
    fi
    local games url page
    # The key goes through stdin, out of the command line.
    games=$(printf 'header = "Authorization: Bearer %s"\n' "$BUTLER_API_KEY" |
        curl -fsS --retry 3 -K - https://api.itch.io/profile/games) ||
        { echo "::error::itch.io refused the key or did not answer"; exit 1; }
    url="https://${TARGET%%/*}.itch.io/${TARGET#*/}"
    # An account without a page gives {} instead of a list.
    page=$(jq -c --arg url "$url" '[(.games // [])[]? | select((.url | ascii_downcase) == ($url | ascii_downcase))][0] // empty' <<< "$games")
    if [ -z "$page" ]; then
        # Only their number: these logs are public, a draft's address is not.
        echo "::warning::itch.io skipped: no page $url on the key's account ($(jq '(.games // []) | length' <<< "$games") page(s) there)"
        say found=false
        return
    fi
    say found=true
    say "published=$(jq -r '.published // false' <<< "$page")"
}

stage() {
    local out=$1 files tag version
    rm -rf "$out"
    mkdir -p "$out"
    files=$(mktemp -d)
    tag=$(gh release view --json tagName -q .tagName)
    version=${tag#v}
    echo "$version" > "$out/version"
    gh release download "$tag" --dir "$files" \
        -p "$FILES-windows-x64.exe" -p "$FILES-linux-x64.tar.gz" -p "$FILES-macos-arm64.tar.gz" -p "$FILES-android.apk" -p "$FILES-web-solo.zip"

    mkdir "$out/windows" "$out/linux"
    mv "$files/$FILES-windows-x64.exe" "$out/windows/$TITLE.exe"
    # The app installs what the game needs before its first start: Visual C++'s runtime.
    cat > "$out/windows/.itch.toml" <<TOML
[[actions]]
name = "play"
path = "$TITLE.exe"

[[prereqs]]
name = "vcredist-v14-x64"
TOML
    tar -xzf "$files/$FILES-linux-x64.tar.gz" -C "$out/linux"
    chmod 755 "$out/linux/$APP"

    # Not every version has them.
    if [ -f "$files/$FILES-macos-arm64.tar.gz" ]; then
        local app="$out/mac/$TITLE.app/Contents"
        mkdir -p "$app/MacOS" "$app/Resources"
        tar -xzf "$files/$FILES-macos-arm64.tar.gz" -C "$app/MacOS"
        chmod 755 "$app/MacOS/$APP"
        cp logo/icon.icns "$app/Resources/icon.icns"
        cat > "$app/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>$TITLE</string>
<key>CFBundleIdentifier</key><string>com.jokogames.itch.$FILES</string>
<key>CFBundleExecutable</key><string>$APP</string>
<key>CFBundleIconFile</key><string>icon</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
    else
        echo "::warning::$tag has no macOS build: itch.io keeps the one it has, if any"
    fi
    if [ -f "$files/$FILES-android.apk" ]; then
        mkdir "$out/android"
        mv "$files/$FILES-android.apk" "$out/android/"
    else
        echo "::warning::$tag has no Android build: itch.io keeps the one it has, if any"
    fi

    if [ -f "$files/$FILES-web-solo.zip" ]; then
        mkdir "$out/web"
        unzip -q "$files/$FILES-web-solo.zip" -d "$out/web"
        [ -f "$out/web/index.html" ] || { echo "::error::the solo browser game has no page"; exit 1; }
    else
        echo "::warning::$tag has no solo browser game: itch.io keeps the one it has, if any"
    fi
    rm -rf "$files"
    du -ah "$out"
}

push() {
    local from=$1 version channel what
    version=$(cat "$from/version")
    for channel in windows linux mac android web; do
        [ -d "$from/$channel" ] || continue
        what="$from/$channel"
        # Alone, the APK is downloaded as it is instead of in a zip.
        [ "$channel" != android ] || what=$(echo "$what"/*.apk)
        butler push "$what" "$TARGET:$channel" --userversion "$version" --if-changed
    done
    butler status "$TARGET"
}

"$@"
