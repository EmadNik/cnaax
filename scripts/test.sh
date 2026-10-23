#!/bin/sh
set -eu

echo "Running go fmt check"
gofmt -l .

echo "Running go vet"
go vet ./...

echo "Running tests"
go test ./...