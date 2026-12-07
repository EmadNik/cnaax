#!/bin/sh
set -eu

echo "Building CNAAX"
go build ./...

echo "Running unit tests"
go test ./...

echo "Validating rules and profiles"
go run ./cmd/cnaax rules validate
go run ./cmd/cnaax profile validate