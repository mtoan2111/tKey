#!/bin/sh
set -eu
export MACOSX_DEPLOYMENT_TARGET=13.0
cargo build --locked --release --lib
swiftc -parse-as-library -module-cache-path build/swift-cache -import-objc-header core/tkey.h tests/WebInput.swift target/release/libtkey.a -Xlinker -dead_strip -o build/web-test
