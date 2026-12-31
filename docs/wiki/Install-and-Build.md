# Install & Build

> **First stable release.** CNAAX 1.3.5 is the first stable release of the
> Rust-native engine. See the [release notes](https://github.com/EmadNik/cnaax/blob/main/docs/release/RELEASE_NOTES.md)
> for highlights and verified artifact checksums.

CNAAX ships as a single Rust binary together with two data trees: rules and
profiles. There is no daemon, no database, and no runtime package manager
dependency. Installation is therefore a binary copy plus validated YAML data.

## Requirements

| Requirement | Details |
|-------------|---------|
| Rust | Stable toolchain with Cargo for building from source. Release packaging also needs the `x86_64-unknown-linux-musl` target. Not needed for prebuilt packages or bundles. |
| `rustfmt` / `clippy` | Only for development checks; not needed to build or run. |
| Linux | Modern systemd-based distributions. The shipped rules target Debian, Ubuntu, Fedora, and RHEL-compatible systems. |
| Shell | POSIX `sh` for the installer, uninstaller, packaging, and test scripts. |
| Coreutils | `cp`, `mv`, `mkdir`, `find`, `chmod`, `sha256sum`, `tar`, and standard utilities for installer and packaging. |
| Packaging tools | `dpkg-deb`, `rpmbuild`, `tar`, and `gzip` only when building release packages. |
| Container runtime | Podman or Docker only for `scripts/test-packages.sh`. |
| Make | Optional; the Makefile is a convenience wrapper around Cargo and the scripts. |

The Rust crate uses locked third-party crates recorded in `Cargo.toml` and
`Cargo.lock` (including `serde`, `serde_json`, `serde_yaml`, `chrono`, `rand`,
`sha2`, and `libc`). The TUI and terminal styling use ANSI/termios-style
handling without an external TUI framework.

## Build from source

```sh
git clone https://github.com/EmadNik/cnaax.git
cd cnaax
make build
```

`make build` runs `cargo build --locked --release` and copies the binary to
`bin/cnaax`. It creates `bin/` first, so it works after `make clean`.

Available development targets:

```sh
make build      # cargo build --locked --release -> bin/cnaax
make test       # cargo test --locked
make fmt        # cargo fmt
make vet        # cargo clippy --locked --all-targets -- -D warnings
make clean      # remove bin/
sh scripts/test.sh        # fmt check + locked clippy + locked tests
sh scripts/dev-check.sh   # locked build + clippy + tests + rule/profile validation
```

`scripts/test.sh` exits non-zero when any file needs formatting; it does not
merely print a list. `scripts/dev-check.sh` additionally validates the shipped
rule and profile data.

## Install from prebuilt packages

`scripts/package-release.sh` builds reproducible Linux x86_64 artifacts from a
static `x86_64-unknown-linux-musl` binary:

- `cnaax-1.3.5-linux-x86_64.tar.gz` — portable bundle containing `bin/cnaax`,
  `rules/`, `profiles/`, `scripts/install.sh`, `scripts/uninstall.sh`,
  `LICENSE`, `README.md`, `INSTALL.md`, `VERSION`, and `PROVENANCE`;
- `cnaax_1.3.5-1_amd64.deb` — native package for Debian and Ubuntu;
- `cnaax-1.3.5-1.x86_64.rpm` — native package for Fedora and RHEL-compatible
  systems;
- `cnaax-1.3.5-linux-x86_64.PROVENANCE`, per-artifact `.sha256` files, and
  `SHA256SUMS`.

`PROVENANCE` records the commit, target, build date (`SOURCE_DATE_EPOCH`),
compiler versions, and binary/data tree hashes. `SOURCE_DATE_EPOCH` pins
archive and package timestamps; otherwise the latest commit time is used.
Verify every artifact before installing:

```sh
(cd dist && sha256sum -c SHA256SUMS)
```

The static binary has no host glibc version dependency, so the same package
runs on Debian, Ubuntu, Fedora, and RHEL-compatible releases.

### Native `.deb` and `.rpm` packages

```sh
sudo apt install ./dist/cnaax_1.3.5-1_amd64.deb    # Debian/Ubuntu
sudo dnf install ./dist/cnaax-1.3.5-1.x86_64.rpm   # Fedora/Rocky/RHEL
```

Package layout:

| Path | Contents |
|------|----------|
| `/usr/bin/cnaax` | Static release binary. |
| `/usr/share/cnaax/rules` | Shipped rule YAML. |
| `/usr/share/cnaax/profiles` | Shipped profile YAML. |
| `/usr/share/doc/cnaax/` | `README.md`, `INSTALL.md`, `PROVENANCE`; Debian also installs `LICENSE` and `copyright`. |
| `/usr/share/licenses/cnaax/LICENSE` | License text in the RPM package. |

Both packages record `LicenseRef-CSL-1.0-Draft` in their metadata and include
the verbatim `LICENSE`. They own only the paths above: `/var/lib/cnaax`
transaction state is not part of the package, so removing or upgrading CNAAX
never discards transaction history or backups.

Package upgrades and package rollback replace the binary and shipped data
trees:

```sh
sudo apt install ./cnaax_1.3.6-1_amd64.deb           # upgrade (Debian/Ubuntu)
sudo apt install ./cnaax_1.3.5-1_amd64.deb           # roll back package version
sudo dnf upgrade ./cnaax-1.3.6-1.x86_64.rpm          # upgrade (Fedora/RHEL)
sudo rpm -Uvh --oldpackage ./cnaax-1.3.5-1.x86_64.rpm # roll back package version
```

A package downgrade or binary rollback does not undo host configuration
changes. Use `cnaax rollback <transaction-id>` against the preserved state for
that. Validate after an upgrade:

```sh
cnaax version
cnaax rules validate
cnaax profile validate
cnaax audit --profile standard --role generic-server
```

Non-root users do not need write access to `/usr/share/cnaax`: command data
resolution falls back to the packaged `/usr/share/cnaax` tree, while
transaction state remains per-user under `$XDG_STATE_HOME/cnaax` (default
`~/.local/state/cnaax`).

Remove a native package with:

```sh
sudo apt remove cnaax      # or: sudo apt purge cnaax
sudo dnf remove cnaax
```

Removal deletes the package-owned binary, rules, profiles, and documentation.
`/var/lib/cnaax` remains for rollback; remove it manually only after the
transaction history is no longer needed.

### Portable release bundle

The tarball remains useful when no package manager is available or for a
per-user install. It contains `bin/cnaax`, `rules/`, `profiles/`,
`scripts/install.sh`, `scripts/uninstall.sh`, `LICENSE`, `README.md`,
`INSTALL.md`, `VERSION`, and `PROVENANCE`.

```sh
tar -xzf cnaax-1.3.5-linux-x86_64.tar.gz
cd cnaax-1.3.5-linux-x86_64
sudo ./scripts/install.sh          # or ./scripts/install.sh for a user install
```

The bundle installer detects the release layout, uses the included binary
without needing Rust or Cargo, installs data and scripts, validates
rules/profiles, and runs `detect` as a smoke test.

## Install from source

The installer has two privilege-aware modes and accepts explicit
destinations.

```sh
sudo make install              # system-wide install
make install                   # per-user install
sudo make uninstall            # remove, preserving transaction state
sudo make uninstall-purge      # remove state too (confirmation required)
```

The same operations can call the scripts directly:

```sh
sudo ./scripts/install.sh
./scripts/install.sh
sudo ./scripts/uninstall.sh --purge --yes
./scripts/install.sh --help
./scripts/uninstall.sh --help
```

### Destinations

| Mode | Binary | Rules and profiles | State |
|------|--------|--------------------|-------|
| root (default) | `/usr/local/bin/cnaax` | `/usr/share/cnaax` | `/var/lib/cnaax` |
| user (default) | `~/.local/bin/cnaax` | `~/.local/share/cnaax` | `~/.local/state/cnaax` |
| explicit `--prefix P` | `P/bin` | `P/share/cnaax` | unchanged unless `--state-dir` is given |

`XDG_DATA_HOME` and `XDG_STATE_HOME` are honored for per-user defaults.
Finer-grained control is available:

```sh
./scripts/install.sh --bin-dir /opt/cnaax/bin --data-dir /opt/cnaax/data
./scripts/install.sh --state-dir /srv/cnaax/state
```

Through `make`, the variables `PREFIX`, `BIN_DIR`, `DATA_DIR`, and
`STATE_DIR` map to the installer options of the same name. `ARGS` is appended
verbatim:

```sh
make install PREFIX=/opt/cnaax ARGS=--no-build
make uninstall STATE_DIR=/opt/cnaax/state ARGS=--yes
```

Empty variables keep the privilege-aware defaults.

### What the installer does

1. Detects a source checkout or a release bundle. In a checkout it checks
   Cargo and builds with `cargo build --locked --release` unless `--no-build`
   is given. In a release bundle it uses the included `bin/cnaax`.
2. Reuses `./bin/cnaax` with `--no-build` in a source checkout.
3. Installs the binary atomically: copy to `.cnaax.tmp.$$` in the destination,
   set mode `0755`, then rename over the target.
4. Copies the rule and profile trees into the data directory.
5. Creates the state directory and, for a privileged install, restricts it to
   mode `0700`.
6. Records every installed data file in `$DATA_DIR/.manifest` so later
   installs and removals act on exactly what CNAAX shipped.
7. Writes `$STATE_DIR/install-manifest` with the binary, data, state, version,
   and timestamp so the uninstaller does not have to guess.
8. Verifies the result: the installed binary runs, `rules validate` passes,
   `profile validate` passes, and `detect` is exercised as a smoke test.

> **Foreign data directories are refused.** If the target data directory
> already exists without a CNAAX manifest and contains non-YAML files, the
> installer stops before creating anything. Choose a dedicated `--data-dir` or
> clean the directory first.

### Upgrades and rollback

Re-running the installer is the upgrade path. From a release bundle, extract
the new archive and re-run its `scripts/install.sh` with the same
destinations. The previous data manifest is used to reconcile the directory:
files recorded by an earlier install but no longer shipped are removed, and
the new manifest replaces the old one. State, transaction history, and
backups are preserved. Validate the installed binary and rules after an
upgrade:

```sh
cnaax version
cnaax profile validate
cnaax audit --profile standard --role generic-server
```

There is no self-updating daemon or network updater. To roll back the binary
to an earlier release, install that release bundle again with the same
destinations (or keep the old binary and replace it atomically). Native
`.deb` and `.rpm` packages are also produced for 1.3.5; use the package manager
or `sudo rpm -Uvh --oldpackage` as described above. Installing an older binary
does not undo host configuration changes; use `cnaax rollback <transaction-id>`
against the preserved state for that.

## Uninstall

### Native packages

`apt remove`/`apt purge` or `dnf remove`/`rpm -e` remove the package-owned
binary, data, and documentation. They do not remove `/var/lib/cnaax`
transaction state, so applied changes remain recoverable. Remove that state
manually only when it is no longer needed.

### Bundle and source installs

The uninstaller reads the install manifest and removes:

- the binary and any stale `.cnaax.tmp.*` staging file;
- exactly the rule and profile files recorded in the data manifest;
- directories that became empty, never shared XDG roots and never a directory
  that still holds files CNAAX did not create.

Transaction state is preserved by default so applied changes can still be
rolled back. `--purge` removes it after interactive confirmation; combine it
with `--yes` for automation. Repeated runs are idempotent.

The uninstaller refuses to operate on the filesystem root and on protected
top-level system paths. Manifest parsing is space-safe, so prefixes and state
directories containing spaces work.

### Install troubleshooting

| Symptom | Cause | Resolution |
|---------|-------|------------|
| `--no-build requires ./bin/cnaax` | No artifact exists in a source checkout. | Run `make build`, or omit `--no-build`. |
| Cargo not found | Building from source without a Rust toolchain. | Install Rust/Cargo, or use a prebuilt release bundle. |
| `already contains N non-CNAAX file(s)` | The data directory has foreign files and no manifest. | Use a dedicated `--data-dir` or clean it. |
| `cannot create ... (try running with sudo)` | The destination needs privileges. | Re-run with `sudo`, or choose a user-writable prefix. |
| PATH hint after a user install | `~/.local/bin` is not on `PATH`. | Add the printed `export PATH=...` line to the shell profile. |
| `cannot write install manifest` | The state directory is not writable. | Fix permissions or pass `--state-dir`. |
| Uninstall cannot find the installation | State was installed under a different path. | Pass `--bin-dir`, `--data-dir`, and `--state-dir` explicitly. |
| State remains after uninstall | It is preserved for rollback by design. | Use `--purge` when the history is no longer needed. |

## Runtime directory resolution

Commands that load data resolve directories in this order:

1. `--rules` and `--profiles` flags;
2. `CNAAX_RULES_DIR` and `CNAAX_PROFILES_DIR` environment variables;
3. `./rules` and `./profiles` in the current working directory, for repository
   checkouts;
4. installed locations:
   - root always uses `/usr/share/cnaax`;
   - non-root prefers a populated `$XDG_DATA_HOME/cnaax` (default
     `~/.local/share/cnaax`), then uses `/usr/share/cnaax` when a system
     package or root install provides it, and otherwise falls back to the
     per-user path.

This lets non-root users run the native package's data without read/write
access to `/usr/share/cnaax`, while a deliberate per-user install still takes
precedence. Running a binary from an unpacked release bundle or source checkout
uses `--rules`/`--profiles`, `CNAAX_RULES_DIR`/`CNAAX_PROFILES_DIR`, or the
current directory's `rules`/`profiles` first.

Transaction state is always resolved separately: `/var/lib/cnaax` for root,
`$XDG_STATE_HOME/cnaax` (default `~/.local/state/cnaax`) otherwise; an empty
`XDG_STATE_HOME` is ignored. Root and user histories are intentionally
separate. Native package removal preserves `/var/lib/cnaax` for rollback.

| Variable | Effect |
|----------|--------|
| `CNAAX_RULES_DIR` | Overrides the rules directory. |
| `CNAAX_PROFILES_DIR` | Overrides the profiles directory. |
| `XDG_DATA_HOME` | Changes the per-user data root. |
| `XDG_STATE_HOME` | Changes the per-user state root. |
| `CNAAX_COLOR` | Forces ANSI styling when truthy. |
| `CNAAX_NO_COLOR` | Disables ANSI styling when truthy. |

## Versioning

The crate version lives in `Cargo.toml` and `Cargo.lock`. The human release
string lives in `src/version.rs` and is mirrored in `VERSION`. Release output,
the installer, and the documentation use the same version (`CNAAX 1.3.5`). Update
all of them together when releasing.

## See also

- [CLI Reference](CLI-Reference.md) — commands and flags
- [Troubleshooting](Troubleshooting.md) — runtime diagnostics
- [Development](Development.md) — contribution, tests, and release packaging
- [Roadmap](Roadmap.md) — planned packaging and control coverage
