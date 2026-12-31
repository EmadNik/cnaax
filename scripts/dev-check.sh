#!/bin/sh
# Development check: build, lint, test, then validate the shipped data.
set -eu

echo "Building CNAAX"
cargo build

if cargo clippy --version >/dev/null 2>&1; then
	echo "Running cargo clippy"
	cargo clippy --all-targets -- -D warnings
else
	echo "Skipping cargo clippy (clippy not installed)"
fi

echo "Running unit tests"
cargo test

echo "Validating rules and profiles"
cargo run --quiet -- rules validate
cargo run --quiet -- profile validate
