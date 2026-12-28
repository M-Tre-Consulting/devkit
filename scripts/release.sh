#!/usr/bin/env bash
# Build, sign and publish a release from this computer. GitHub Actions is not involved.
#
#   scripts/release.sh v0.4.0 [notes.md]
#
# Signing key (never commit it):
#   KEYSTORE_PATH       path of the release keystore
#   KEYSTORE_PASSWORD   its password
#   KEY_ALIAS           alias of the key
#   KEY_PASSWORD        password of the key, if different
#
# Set DRY_RUN=1 to build and check everything without tagging or uploading.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

fail() { echo "Error: $*" >&2; exit 1; }

TAG="${1:-}"
NOTES="${2:-}"
[[ "$TAG" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] || fail "usage: scripts/release.sh vX.Y.Z [notes.md]"
VERSION="${TAG#v}"

grep -q "^version = \"$VERSION\"" Cargo.toml || fail "Cargo.toml is not at version $VERSION"
grep -q "versionName \"$VERSION\"" android/app/build.gradle || fail "android/app/build.gradle is not at version $VERSION"
: "${KEYSTORE_PATH:?set KEYSTORE_PATH}" "${KEYSTORE_PASSWORD:?set KEYSTORE_PASSWORD}" "${KEY_ALIAS:?set KEY_ALIAS}"
export KEY_PASSWORD="${KEY_PASSWORD:-$KEYSTORE_PASSWORD}"
export KEYSTORE_PASSWORD KEYSTORE_PATH KEY_ALIAS
[ -f "$KEYSTORE_PATH" ] || fail "no keystore at $KEYSTORE_PATH"

export ANDROID_HOME="${ANDROID_HOME:-$HOME/Android/Sdk}"
APKSIGNER="$(find "$ANDROID_HOME/build-tools" -name apksigner -type f | sort -V | tail -n 1)"
[ -x "$APKSIGNER" ] || fail "apksigner not found in $ANDROID_HOME/build-tools"

# Slint's Skia needs the C++ runtime of NDK 29 or later. With an older one the app builds, but
# crashes when it starts.
export ANDROID_NDK_ROOT="${ANDROID_NDK_ROOT:-$(find "$ANDROID_HOME/ndk" -maxdepth 1 -mindepth 1 -type d | sort -V | tail -n 1)}"
export ANDROID_NDK_HOME="$ANDROID_NDK_ROOT"
NDK_VERSION="$(sed -n 's/^Pkg.Revision *= *//p' "$ANDROID_NDK_ROOT/source.properties")"
[ "${NDK_VERSION%%.*}" -ge 29 ] || fail "NDK 29 or later is needed, not $NDK_VERSION"

if [ -z "${DRY_RUN:-}" ]; then
    [ -z "$(git status --porcelain)" ] || fail "commit your changes first"
    # The tag triggers .github/workflows/release.yml unless the tagged commit says otherwise.
    git log -1 --format=%B | grep -qF "[skip ci]" || fail "the last commit message must contain [skip ci]"
fi

APK=target/release/apk/devkit.apk
AAB=target/release/bundle/devkit.aab

echo "==> Building the APK"
# cargo-apk signs with the first key of the keystore; apksigner then signs with the right alias.
export CARGO_APK_RELEASE_KEYSTORE="$KEYSTORE_PATH" CARGO_APK_RELEASE_KEYSTORE_PASSWORD="$KEYSTORE_PASSWORD"
cargo apk build --release --target aarch64-linux-android --lib
"$APKSIGNER" sign --ks "$KEYSTORE_PATH" --ks-key-alias "$KEY_ALIAS" \
    --ks-pass env:KEYSTORE_PASSWORD --key-pass env:KEY_PASSWORD "$APK"
# Android refuses an update signed with a different key than the installed app.
CERTIFICATE="c57a07e9f71e098fbd03f3a023862c4f3a8e0cb0b1dc07ca03ff923b8f2a302d"
"$APKSIGNER" verify --print-certs "$APK" 2>/dev/null | grep -q "$CERTIFICATE" \
    || fail "this is not the key that signed the published releases"

echo "==> Building the app bundle"
mkdir -p "$(dirname "$AAB")"
scripts/build-aab.sh "$APK" "$AAB"

if [ -n "${DRY_RUN:-}" ]; then
    echo "Dry run: nothing was tagged or uploaded."
    exit 0
fi

echo "==> Publishing $TAG"
git push origin HEAD
git tag -a "$TAG" -m "DevKit $TAG"
git push origin "$TAG"
if [ -n "$NOTES" ]; then
    gh release create "$TAG" "$APK" "$AAB" --title "DevKit $TAG" --notes-file "$NOTES"
else
    gh release create "$TAG" "$APK" "$AAB" --title "DevKit $TAG" --generate-notes
fi
