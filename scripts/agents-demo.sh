#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
# Starts the real owner, two bound stdio servers, a fixture command and a loopback gateway.
cargo test --offline --locked --quiet -p anteroom-tracer --test agents_demo -- --nocapture
