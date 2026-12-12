#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo build --offline --locked -p anteroom-tracer --bins
for scenario in pair offline recover brief
do
    "${CARGO_TARGET_DIR:-target}/debug/anteroom-trace" "$scenario"
done
# Exercise both sources together using only the fixture executable and loopback fake.
cargo test --quiet --offline --locked -p anteroom-tracer --test axi -- two_adapters --exact --nocapture
