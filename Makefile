.PHONY: build test fmt vet clean install uninstall uninstall-purge

# Installation destinations. Empty values fall back to the privilege-aware
# defaults in scripts/install.sh, so `sudo make install` does the right thing.
PREFIX ?=
BIN_DIR ?=
DATA_DIR ?=
STATE_DIR ?=
# Extra flags passed to the installer or uninstaller, e.g. ARGS=--no-build.
ARGS ?=

INSTALL_ARGS := \
	$(if $(PREFIX),--prefix "$(PREFIX)") \
	$(if $(BIN_DIR),--bin-dir "$(BIN_DIR)") \
	$(if $(DATA_DIR),--data-dir "$(DATA_DIR)") \
	$(if $(STATE_DIR),--state-dir "$(STATE_DIR)") \
	$(ARGS)

build:
	@mkdir -p bin
	cargo build --locked --release
	cp target/release/cnaax bin/cnaax

test:
	cargo test --locked

fmt:
	cargo fmt

vet:
	cargo clippy --locked --all-targets -- -D warnings

install:
	./scripts/install.sh $(INSTALL_ARGS)

uninstall:
	./scripts/uninstall.sh $(INSTALL_ARGS)

uninstall-purge:
	./scripts/uninstall.sh $(INSTALL_ARGS) --purge

clean:
	rm -rf bin
