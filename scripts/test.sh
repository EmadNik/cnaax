#!/bin/sh
# Repository check: formatting, lint, and the full test suite.
set -eu

if cargo fmt --version >/dev/null 2>&1; then
	echo "Running cargo fmt check"
	if ! cargo fmt --check; then
		printf '%s\n' "Formatting differences found; run: make fmt" >&2
		exit 1
	fi
else
	echo "Skipping cargo fmt check (rustfmt not installed)"
fi

if cargo clippy --version >/dev/null 2>&1; then
	echo "Running cargo clippy"
	cargo clippy --locked --all-targets -- -D warnings
else
	echo "Skipping cargo clippy (clippy not installed)"
fi

echo "Running tests"
cargo test --locked
