#!/bin/sh
set -eu
cd "$(dirname "$0")"
CARGO=${CARGO:-cargo}
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$PWD/target"}
"$CARGO" build --locked --release --bin verdict-api
mkdir -p build
cp "$CARGO_TARGET_DIR/release/verdict-api" build/verdict-api
sha256sum build/verdict-api
