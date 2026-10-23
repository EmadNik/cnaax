# Install & Build

## Requirements

- Go 1.24 or newer (skip this if you already have a built binary)
- Linux host; runtime targets are systemd distributions
- Coreutils (`install`, `find`) for the installer

## Build

```sh
go mod tidy
make build
```

The binary lands in `bin/cnaax`. For development iteration:

```sh
make test     # go test ./...
make fmt      # gofmt -w .
make vet      # go vet ./...
sh scripts/dev-check.sh   # build + tests + rule and profile validation
```

## Installer

```sh
sudo make install     # equivalently: sudo ./scripts/install.sh
make uninstall        # equivalently: ./scripts/install.sh --uninstall
```

The installer:

1. Builds the binary with `go build -trimpath -ldflags "-s -w"` (incremental
   and cached, typically ~1 s warm). With `--no-build` it reuses
   `./bin/cnaax` instead.
2. Installs the binary and the rule/profile trees next to it.
3. Pre-creates the state directory for privileged runs.
4. **Verifies** the installation and fails on error: `cnaax version`,
   `rules validate`, `profile validate`, and a `detect` smoke test.

### Locations

| Mode | Binary | Rules/Profiles | State | Notes |
|------|--------|----------------|-------|-------|
| root (default) | `/usr/local/bin/cnaax` | `/usr/share/cnaax` | `/var/lib/cnaax` | created with mode 0700 |
| user (default) | `~/.local/bin/cnaax` | `~/.local/share/cnaax` | `~/.local/state/cnaax` | installer prints a PATH hint |
| explicit `--prefix P` | `P/bin` | `P/share/cnaax` | (state unaffected) | |

Finer control:

```sh
./scripts/install.sh --bin-dir /opt/cnaax/bin --data-dir /opt/cnaax/data
```

Uninstall removes the binary, the CNAAX data directory, and prunes directories
that became empty. The transaction history (`state`) is preserved on purpose.

## Default directory resolution (runtime)

The binary resolves rules/profiles in this order:

1. `--rules` / `--profiles` CLI flags
2. `CNAAX_RULES_DIR` / `CNAAX_PROFILES_DIR` environment variables
3. `./rules` / `./profiles` in the current directory (dev convenience —
   running from a repository checkout)
4. Installed location: `/usr/share/cnaax/<...>` for root, otherwise
   `$XDG_DATA_HOME/cnaax/<...>` (default `~/.local/share/cnaax/<...>`)

Transaction state (history, backups) is always in the state directory:
`/var/lib/cnaax` as root, `~/.local/state/cnaax` otherwise. Root and user
histories are separate by design.

## Versioning

The version lives in `internal/version/version.go` (`CNAAX 1.2`) and is the
single source of truth; the text `VERSION` file mirrors it. All command
output, warnings, and docs print the same string.
