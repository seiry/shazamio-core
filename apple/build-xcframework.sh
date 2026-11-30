#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
out=target/apple
lib=libshazamio_core.a
targets=(aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios aarch64-apple-darwin x86_64-apple-darwin)

export CARGO_PROFILE_RELEASE_STRIP=none
export IPHONEOS_DEPLOYMENT_TARGET=16.0
export MACOSX_DEPLOYMENT_TARGET=13.0

/bin/rm -rf "$out"
mkdir -p "$out/ios" "$out/ios-simulator" "$out/macos"

for target in "${targets[@]}"; do
  cargo rustc --lib --release --no-default-features --features ffi --crate-type staticlib --target "$target"
done

cp "target/aarch64-apple-ios/release/$lib" "$out/ios/libShazamSignature.a"
lipo -create "target/aarch64-apple-ios-sim/release/$lib" "target/x86_64-apple-ios/release/$lib" -output "$out/ios-simulator/libShazamSignature.a"
lipo -create "target/aarch64-apple-darwin/release/$lib" "target/x86_64-apple-darwin/release/$lib" -output "$out/macos/libShazamSignature.a"

xcodebuild -create-xcframework \
  -library "$out/ios/libShazamSignature.a" -headers apple/include \
  -library "$out/ios-simulator/libShazamSignature.a" -headers apple/include \
  -library "$out/macos/libShazamSignature.a" -headers apple/include \
  -output "$out/ShazamSignature.xcframework"

(cd "$out" && zip -qry ShazamSignature.xcframework.zip ShazamSignature.xcframework)
swift package compute-checksum "$out/ShazamSignature.xcframework.zip" > "$out/ShazamSignature.xcframework.zip.checksum"
echo "$out/ShazamSignature.xcframework.zip $(cat "$out/ShazamSignature.xcframework.zip.checksum")"
