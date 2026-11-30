# ShazamSignature for Apple platforms

This fork's `ios` branch builds the fingerprinting of shazamio-core into a C static library and
ships it as `ShazamSignature.xcframework` (iOS, iOS simulator, macOS) for Swift Package Manager.

- The `ffi` feature compiles only the fingerprinting, without Python or decoding. The default
  `python` feature keeps the upstream wheel build unchanged.
- C API (`apple/include/shazam_signature.h`): `shazam_signature_uri` takes 16 kHz mono `int16`
  samples and returns the `data:audio/vnd.shazam.sig;base64,…` URI; free it with
  `shazam_string_free`.
- Build locally: `apple/build-xcframework.sh` (needs the five Apple Rust targets).
- Release: push an `apple-v*` tag; `.github/workflows/apple-xcframework.yml` builds the zip and
  publishes it with its SwiftPM checksum.

```swift
.binaryTarget(
    name: "ShazamSignature",
    url: "https://github.com/seiry/shazamio-core/releases/download/apple-v0.1.0/ShazamSignature.xcframework.zip",
    checksum: "<from the release notes>"
)
```
