#!/bin/sh
# Repository check: formatting, vet, and the full test suite.
set -eu

echo "Running go fmt check"
unformatted=$(gofmt -l . 2>/dev/null || true)
if [ -n "$unformatted" ]; then
	printf '%s\n' "These files need gofmt:" >&2
	printf '%s\n' "$unformatted" >&2
	printf '%s\n' "run: make fmt" >&2
	exit 1
fi

echo "Running go vet"
go vet ./...

echo "Running tests"
go test ./...
