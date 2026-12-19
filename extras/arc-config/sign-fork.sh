#!/usr/bin/env bash
set -euo pipefail
src="${1:?usage: sign-fork.sh <built Ardia.app> <signed Ardia.app>}"
out="${2:?usage: sign-fork.sh <built Ardia.app> <signed Ardia.app>}"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
identity="${ARDIA_FORK_IDENTITY:-Apple Development}"
version="$(git -C "$root" describe --tags --abbrev=0 --match 'v[0-9]*' | sed 's/^v//; s/-.*//')"
[[ ! -e "$out" ]] || { echo "$out exists" >&2; exit 1; }
mkdir -p "$(dirname "$out")"
cp -cR "$src" "$out"
plist="$out/Contents/Info.plist"
mv "$out/Contents/MacOS/ardia" "$out/Contents/MacOS/Ardia.partial"
mv "$out/Contents/MacOS/Ardia.partial" "$out/Contents/MacOS/Ardia"
for pair in "CFBundleIdentifier com.ardia.browser" "CFBundleExecutable Ardia" "CFBundleName Ardia" \
  "CFBundleDisplayName Ardia" "CFBundleShortVersionString $version" \
  "ArdiaForkCommit $(git -C "$root" rev-parse --short=12 HEAD)"; do
  plutil -replace "${pair%% *}" -string "${pair#* }" "$plist"
done
sign() { codesign --force --timestamp=none --sign "$identity" "$@"; }
ent="$root/packages/ardiacore/scripts/signing"
fw="$out/Contents/Frameworks/Chromium Framework.framework"
fwv="$(cd "$fw/Versions/Current" && pwd -P)"
for lib in "$fwv"/Libraries/*.dylib; do sign "$lib"; done
for helper in "$fwv"/Helpers/*.app; do
  case "$(basename "$helper")" in
    *"Renderer).app") sign --options restrict,kill,runtime --entitlements "$ent/renderer.entitlements" "$helper" ;;
    *"GPU).app") sign --options restrict,kill,runtime --entitlements "$ent/gpu.entitlements" "$helper" ;;
    *) sign --options restrict,library,kill,runtime "$helper" ;;
  esac
done
for tool in chrome_crashpad_handler app_mode_loader; do
  sign --options restrict,library,kill,runtime "$fwv/Helpers/$tool"
done
[[ ! -e "$fwv/Helpers/web_app_shortcut_copier" ]] || sign --options restrict,library,kill,runtime \
  --identifier com.ardia.browser.web_app_shortcut_copier "$fwv/Helpers/web_app_shortcut_copier"
sign "$fw"
sign --options runtime --entitlements "$root/crates/ardia-app/resources/Ardia.entitlements" "$out"
codesign --verify --deep --strict "$out"
codesign -dv "$out" 2>&1 | grep -E '^Identifier|TeamIdentifier'
