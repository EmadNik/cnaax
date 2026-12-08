#!/bin/sh
# Development check: build, vet, test, then validate the shipped data.
set -eu

echo "Building CNAAX"
go build ./...

echo "Running go vet"
go vet ./...

echo "Running unit tests"
go test ./...

echo "Validating rules and profiles"
go run ./cmd/cnaax rules validate
go run ./cmd/cnaax profile validate
