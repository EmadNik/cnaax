#!/bin/sh
# Development check: build, lint, test, then validate the shipped data.
set -eu

echo "Building CNAAX"
cargo build --locked

if cargo clippy --version >/dev/null 2>&1; then
	echo "Running cargo clippy"
	cargo clippy --locked --all-targets -- -D warnings
else
	echo "Skipping cargo clippy (clippy not installed)"
fi

echo "Running unit tests"
cargo test --locked

echo "Validating rules and profiles"
cargo run --locked --quiet -- rules validate
cargo run --locked --quiet -- profile validate
