.PHONY: build test fmt vet clean install uninstall

build:
	go build -o bin/cnaax ./cmd/cnaax

test:
	go test ./...

fmt:
	gofmt -w .

vet:
	go vet ./...

install:
	./scripts/install.sh

uninstall:
	./scripts/install.sh --uninstall

clean:
	rm -rf bin