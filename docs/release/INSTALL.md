<h1 align="center">CNAAX 1.3.5 · Installation Guide</h1>

<p align="center">
  <strong>Native packages, portable bundle, upgrade, rollback, and removal</strong><br>
  <em>First stable release · Linux x86_64 · no Rust or Cargo required at install time</em>
</p>

> [!IMPORTANT]
> **Release 1.3.5 is the first stable CNAAX release.** All three artifacts contain the same static `x86_64-unknown-linux-musl` binary, validated rules, and profiles. Native packages never own `/var/lib/cnaax`, so transaction state survives upgrade, downgrade, removal, and purge. See the [release notes](https://github.com/EmadNik/cnaax/blob/main/docs/release/RELEASE_NOTES.md).

## Quick Navigation

- [Artifacts](#artifacts)
- [Verify the download](#verify-the-download)
- [Native packages](#native-packages)
- [Installed layout](#installed-layout)
- [Verify an installation](#verify-an-installation)
- [Upgrade and package rollback](#upgrade-and-package-rollback)
- [Remove a native package](#remove-a-native-package)
- [Portable release bundle](#portable-release-bundle-targz)
- [Bundle upgrade and rollback](#bundle-upgrade-and-rollback)
- [Bundle uninstall](#bundle-uninstall)
- [First read-only check](#first-read-only-check)

---

## Artifacts

| Artifact | Target systems | Installation method |
|---|---|---|
| `cnaax-1.3.5-linux-x86_64.tar.gz` | Any Linux x86_64, including per-user installs | Extract and run `scripts/install.sh` |
| `cnaax_1.3.5-1_amd64.deb` | Debian, Ubuntu | `sudo apt install ./cnaax_1.3.5-1_amd64.deb` |
| `cnaax-1.3.5-1.x86_64.rpm` | Fedora, Rocky Linux, RHEL-compatible | `sudo dnf install ./cnaax-1.3.5-1.x86_64.rpm` |

The release directory also contains `cnaax-1.3.5-linux-x86_64.PROVENANCE`,
per-artifact `.sha256` files, and `SHA256SUMS`.

## Verify the Download

Run the checksum check from the directory containing the artifacts and
`SHA256SUMS`:

```sh
sha256sum -c SHA256SUMS
```

> [!NOTE]
> `PROVENANCE` records the source commit, target, version, build date
> (`SOURCE_DATE_EPOCH`), compiler versions, and binary/rules/profiles tree
> hashes. Package metadata uses `LicenseRef-CSL-1.0-Draft`, and every artifact
> includes the verbatim `LICENSE`.

## Native Packages

### Debian and Ubuntu (`.deb`)

```sh
sudo apt install ./cnaax_1.3.5-1_amd64.deb
```

### Fedora, Rocky Linux, and RHEL-Compatible (`.rpm`)

```sh
sudo dnf install ./cnaax-1.3.5-1.x86_64.rpm
```

## Installed Layout

| Path | Contents |
|---|---|
| `/usr/bin/cnaax` | Static release binary, mode `0755`. |
| `/usr/share/cnaax/rules/` | Shipped rule YAML. |
| `/usr/share/cnaax/profiles/` | Shipped profile YAML. |
| `/usr/share/doc/cnaax/README.md` | Main README. |
| `/usr/share/doc/cnaax/INSTALL.md` | This install guide. |
| `/usr/share/doc/cnaax/PROVENANCE` | Build provenance and tree hashes. |
| `/usr/share/doc/cnaax/LICENSE` and `copyright` | Debian package license files. |
| `/usr/share/licenses/cnaax/LICENSE` | RPM package license file. |

> [!WARNING]
> The packages own only the files above. Transaction state under
> `/var/lib/cnaax` is not package-owned and is never deleted by install,
> upgrade, reinstall, or removal.

## Verify an Installation

```sh
cnaax version
cnaax rules validate
cnaax profile validate
cnaax audit --profile standard --role generic-server
```

Non-root users can run read-only commands against packaged data because
command resolution falls back to `/usr/share/cnaax`; their transaction state
lives under `$XDG_STATE_HOME/cnaax` (default `~/.local/state/cnaax`). Root
always uses `/usr/share/cnaax` for data and `/var/lib/cnaax` for state.

## Upgrade and Package Rollback

Install a newer package to upgrade; reinstall an older package to roll back
the binary and shipped data:

```sh
# Debian / Ubuntu
sudo apt install ./cnaax_1.3.6-1_amd64.deb            # upgrade
sudo apt install ./cnaax_1.3.5-1_amd64.deb            # package rollback

# Fedora / RHEL-compatible
sudo dnf upgrade ./cnaax-1.3.6-1.x86_64.rpm           # upgrade
sudo rpm -Uvh --oldpackage ./cnaax-1.3.5-1.x86_64.rpm # package rollback
```

> [!IMPORTANT]
> Package changes replace the binary and shipped data trees only. They do not
> undo host configuration changes made by CNAAX; use
> `cnaax rollback <transaction-id>` against the preserved state for that.
> There is no self-updating daemon or network updater.

## Remove a Native Package

```sh
# Debian / Ubuntu
sudo apt remove cnaax      # binary, data, and docs; keeps /var/lib/cnaax
sudo apt purge cnaax       # same package files; /var/lib/cnaax still remains

# Fedora / RHEL-compatible
sudo dnf remove cnaax
```

`/var/lib/cnaax` remains after removal so applied changes can still be rolled
back. Delete it manually only when the transaction history and backups are no
longer needed.

## Portable Release Bundle (`.tar.gz`)

The tarball contains `bin/cnaax`, `rules/`, `profiles/`, `scripts/install.sh`,
`scripts/uninstall.sh`, `LICENSE`, `README.md`, `INSTALL.md`, `VERSION`, and
`PROVENANCE`. Use it for per-user installs or systems without a package
manager.

### System-Wide Install (Root)

Binary in `/usr/local/bin/cnaax`, data in `/usr/share/cnaax`, state in
`/var/lib/cnaax`:

```sh
tar -xzf cnaax-1.3.5-linux-x86_64.tar.gz
cd cnaax-1.3.5-linux-x86_64
sudo ./scripts/install.sh
```

### Per-User Install (No Root)

Binary in `~/.local/bin/cnaax`, data in `~/.local/share/cnaax`, state in
`~/.local/state/cnaax`:

```sh
./scripts/install.sh
```

### Explicit Destinations

The installer records exactly what it installed:

```sh
./scripts/install.sh --prefix /opt/cnaax --state-dir /var/lib/cnaax
./scripts/install.sh --bin-dir /opt/cnaax/bin --data-dir /opt/cnaax/data
```

The bundled installer detects the release layout and uses the included
`bin/cnaax`; it validates the installed rules/profiles and runs `detect` as a
smoke test before reporting success.

## Bundle Upgrade and Rollback

The installer is the upgrade path. Re-run the new release bundle's
`scripts/install.sh` with the same destinations. The previous data manifest
reconciles files: rules and profiles that are no longer shipped are pruned,
while transaction state and backups are preserved.

```sh
sudo ./scripts/install.sh
cnaax version
cnaax profile validate
cnaax audit --profile standard --role generic-server
```

> [!NOTE]
> There is no self-updating daemon or network updater. To roll back the binary
> to a previous release bundle, install that bundle again with the same
> destinations (or keep the old `bin/cnaax` and copy it back atomically). To
> roll back host changes made by CNAAX, use `cnaax rollback <transaction-id>`
> against the preserved state; installing an older binary does not undo host
> changes.

## Bundle Uninstall

```sh
sudo ./scripts/uninstall.sh            # keep transaction state for rollback
sudo ./scripts/uninstall.sh --purge    # also remove state (confirmation required)
```

`--purge --yes` skips the interactive confirmation for automation.

## First Read-Only Check

```sh
cnaax version
cnaax detect
cnaax audit --profile standard --role generic-server
cnaax plan --profile standard --dry-run
```

`audit` and `plan --dry-run` never modify the host. Only `apply` and `rollback`
mutate configuration. See `README.md` and the documentation wiki for the full
safety model, rules, profiles, and transaction details.
