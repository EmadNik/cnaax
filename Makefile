.PHONY: build test fmt vet clean

build:
	go build -o bin/cnaax ./cmd/cnaax

test:
	go test ./...

fmt:
	gofmt -w .

vet:
	go vet ./...

clean:
	rm -rf bin