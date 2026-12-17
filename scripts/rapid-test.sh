#!/bin/sh
set -eu
mkdir -p build
swiftc -parse-as-library -module-cache-path build/swift-cache tests/RapidInput.swift -o build/rapid-test
