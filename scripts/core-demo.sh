#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --offline --locked -p anteroom-tracer --bins
for scenario in pair offline recover brief
do
    "${CARGO_TARGET_DIR:-target}/debug/anteroom-trace" "$scenario"
done
