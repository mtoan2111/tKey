#!/bin/sh
set -eu
export MACOSX_DEPLOYMENT_TARGET=13.0
arch=$(uname -m)
rustarch=$(rustc -vV | awk '/^host:/ {print $2}')
cargo build --locked --release --lib --target "$rustarch"
swiftc -D PREVIEW -target "$arch-apple-macosx13.0" -module-cache-path build/swift-cache -import-objc-header core/tkey.h macos/*.swift tests/Preview.swift target/"$rustarch"/release/libtkey.a -Xlinker -dead_strip -o build/preview
