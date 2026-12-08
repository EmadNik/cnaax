<p align="center">
  <a href="index.html">
    <img src="assets/cnaax-logo.png" alt="CNAAX — Security Audit &amp; Hardening" width="420">
  </a>
</p>

<p align="center">
  <strong>CNAAX Wiki</strong> ·
  <a href="index.html">Home</a> ·
  <a href="fa/Install-and-Build.md" lang="fa" dir="rtl">فارسی</a>
</p>

---

# Install & Build

## Requirements

- Go 1.24 or newer (skip this if you already have a built binary)
- Linux host; runtime targets are systemd distributions
- Coreutils (`cp`, `mv`, `mkdir`, `find`) for the installer; POSIX `sh` for
  install/uninstall
- `make` for the convenience targets

## Build

```sh
go mod tidy
make build
```

The binary lands in `bin/cnaax`. `make build` creates `bin/` first, so it
works after `make clean`. For development iteration:

```sh
make test     # go test ./...
make fmt      # gofmt -w .
make vet      # go vet ./...
make clean    # remove bin/
sh scripts/test.sh        # fmt check + vet + tests
sh scripts/dev-check.sh   # build + vet + tests + rule/profile validation
```

`scripts/test.sh` fails when any file needs formatting; it does not merely
print the list. `scripts/dev-check.sh` also validates the shipped rule and
profile data.

## Installer

```sh
sudo make install             # equivalently: sudo ./scripts/install.sh
sudo make uninstall           # equivalently: sudo ./scripts/uninstall.sh
sudo make uninstall-purge     # also delete transaction state (prompts)

# Pass destinations or extra flags through make:
make install PREFIX=/opt/cnaax ARGS=--no-build
make uninstall STATE_DIR=/opt/cnaax/state ARGS=--yes
```

The `make` variables `PREFIX`, `BIN_DIR`, `DATA_DIR`, `STATE_DIR` map to the
installer options of the same name; `ARGS` is appended verbatim. Empty
variables keep the privilege-aware defaults.

The installer:

1. Builds the binary with `go build -trimpath -ldflags "-s -w"` (incremental
   and cached, typically ~1 s warm). With `--no-build` it reuses
   `./bin/cnaax` instead.
2. Installs the binary atomically (staged under `.cnaax.tmp.$$`, then renamed)
   and copies the rule/profile trees.
3. Pre-creates the state directory for privileged runs.
4. **Verifies** the installation and fails on error: `cnaax version`,
   `rules validate`, `profile validate`, and a `detect` smoke test.

The exact set of installed files is recorded in two manifests:

- `$DATA_DIR/.manifest` — every rule/profile file copied into the data
  directory. Reinstalling uses the previous manifest to **reconcile**: files a
  prior install laid down but this release no longer ships are pruned.
- `$STATE_DIR/install-manifest` — the binary, data and state locations the
  uninstaller reads to find the installation without re-deriving paths.

> **Safety check:** if the data directory already exists without a CNAAX
> manifest and contains non-YAML files, the installer refuses to merge into it.
> Choose another `--data-dir` or clean it first. The check runs before any
> destination directory is created.

### Locations

| Mode | Binary | Rules/Profiles | State | Notes |
|------|--------|----------------|-------|-------|
| root (default) | `/usr/local/bin/cnaax` | `/usr/share/cnaax` | `/var/lib/cnaax` | created with mode 0700 |
| user (default) | `~/.local/bin/cnaax` | `~/.local/share/cnaax` | `~/.local/state/cnaax` | installer prints a PATH hint |
| explicit `--prefix P` | `P/bin` | `P/share/cnaax` | (state unaffected) | works for root and user |

Finer control:

```sh
./scripts/install.sh --bin-dir /opt/cnaax/bin --data-dir /opt/cnaax/data
./scripts/install.sh --state-dir /srv/cnaax/state
./scripts/install.sh --help
```

Environment variables honored by the binary at runtime:
`CNAAX_RULES_DIR`, `CNAAX_PROFILES_DIR`, `CNAAX_COLOR`, `CNAAX_NO_COLOR`,
`XDG_DATA_HOME`, and `XDG_STATE_HOME`.

### Uninstaller

`scripts/uninstall.sh` reads the install manifest (or the same default
locations, or explicit `--bin-dir/--data-dir/--state-dir` overrides) and
removes:

- the binary and any stale `.cnaax.tmp.*` staging file,
- exactly the rule/profile files the data manifest recorded (files CNAAX did
  not install are left untouched),
- directories that became empty — never shared XDG roots such as
  `~/.local/share`, and never a wholesale directory if it still holds files
  CNAAX did not create.

The transaction state is preserved by design so applied changes can still be
rolled back; `--purge` (interactive confirmation, or `--yes`) removes the
state directory too. Repeated runs are idempotent.

The uninstaller refuses to operate on the filesystem root and on protected
top-level system paths. Manifest discovery is space-safe, so install prefixes
and state directories containing spaces work.

### Install troubleshooting

| Symptom | Cause | Fix |
|---------|-------|-----|
| `--no-build requires ./bin/cnaax` | No artifact exists | Run `make build`, or drop `--no-build` |
| `Go 1.24+ required` | Toolchain too old | Upgrade Go, or install an existing binary |
| `already contains N non-CNAAX file(s)` | Foreign data directory | Use a dedicated `--data-dir` |
| `cannot create ... (try running with sudo)` | Privileged destination | Re-run with `sudo` |
| PATH hint after user install | `~/.local/bin` not on `PATH` | Add the printed `export PATH=...` line |
| Manifest write failure | Unwritable state directory | Fix permissions or choose another `--state-dir` |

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

## See also

- [CLI Reference](CLI-Reference.md) — commands and flags
- [Troubleshooting](Troubleshooting.md) — runtime symptoms
- [Development](Development.md) — build and contribution workflow
