#!/usr/bin/env bash
# Builds the iPhone app on a Mac with Xcode, xcodegen and rustup.
#   ./build.sh project   Rust core for the simulator (debug), Swift bindings, Xcode project
#   ./build.sh device    unsigned release app for iPhone in build/device/DevKit.app
set -euo pipefail
cd "$(dirname "$0")"
what=${1:-project}
# A Homebrew Rust has no iOS targets and may come first in PATH.
if command -v rustup >/dev/null; then PATH="$(dirname "$(rustup which cargo)"):$PATH"; fi
export IPHONEOS_DEPLOYMENT_TARGET=26.0
DEVKIT_VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' ../Cargo.toml | head -1)
export DEVKIT_VERSION
target=$(cd .. && cargo metadata --no-deps --format-version 1 | sed 's/.*"target_directory":"\([^"]*\)".*/\1/')

core() { # platform, Rust target, profile folder, cargo flags
  local platform=$1 triple=$2 folder=$3; shift 3
  (cd .. && cargo rustc -q -p devkit-ffi --lib --crate-type staticlib --target "$triple" "$@")
  mkdir -p "Core/$platform"
  cp "$target/$triple/$folder/libdevkit_ffi.a" "Core/$platform/"
  (cd .. && cargo run -q -p devkit-ffi --features bindgen --bin uniffi-bindgen -- generate \
    --library "$target/$triple/$folder/libdevkit_ffi.a" --language swift --out-dir "$target/bindings")
  cp "$target/bindings/devkit_ffi.swift" "$target/bindings/devkit_ffiFFI.h" Core/
  cp "$target/bindings/devkit_ffiFFI.modulemap" Core/module.modulemap
}

case $what in
  project)
    core iphonesimulator aarch64-apple-ios-sim debug
    xcodegen generate --quiet
    ;;
  device)
    core iphoneos aarch64-apple-ios release --release
    xcodegen generate --quiet
    xcodebuild -quiet -project DevKit.xcodeproj -scheme DevKit -configuration Release \
      -destination generic/platform=iOS -derivedDataPath build/derived CODE_SIGNING_ALLOWED=NO build
    rm -rf build/device && mkdir -p build/device
    cp -R build/derived/Build/Products/Release-iphoneos/DevKit.app build/device/
    ;;
  *) sed -n '2,4p' "$0"; exit 1 ;;
esac
