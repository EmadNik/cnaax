<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../wiki/assets/cnaax-logo-dark.png">
    <img src="../wiki/assets/cnaax-logo.png" alt="CNAAX — Linux Security Audit &amp; Hardening" width="420">
  </picture>
</p>

<h1 align="center">CNAAX 1.3.5 — First Stable Release</h1>

<p align="center">
  <img alt="Version 1.3.5" src="https://img.shields.io/badge/version-1.3.5-2ea043?style=for-the-badge">
  <img alt="First stable release" src="https://img.shields.io/badge/status-first%20stable%20release-1f6feb?style=for-the-badge">
  <img alt="License CSL 1.0 Draft" src="https://img.shields.io/badge/license-CSL%201.0%20Draft-f0a020?style=for-the-badge">
</p>

> [!IMPORTANT]
> **CNAAX 1.3.5 is the first stable release of the Rust-native CNAAX engine.** It delivers one static Linux x86_64 binary with 12 validated controls, 9 inheritable profiles, 7 server roles, safe-only previews, transactional apply and verified rollback, honest coverage-aware scoring, reproducible `.deb`/`.rpm`/`.tar.gz` packages, and complete English + Persian documentation. The release tag is `v1.3.5` and the release commit is `20afe284bb16c03c29532e2e4941c87d66019c69`.

## Release Highlights

- **Stable Rust engine** — single Cargo crate with locked dependencies, typed actions, transactional locking, atomic writes with authoritative file modes, and `0600` backups.
- **Safer changes** — `apply --safe --dry-run` matches `apply --safe`; high-impact SSH changes are confirmation-gated and lockout-aware; failed verification restores backups automatically.
- **Honest reporting** — human, JSON, and TUI output share one coverage/grade helper; partial coverage is marked `(PARTIAL)` and never reported as `EXCELLENT`.
- **Automation-ready CLI** — default `audit` exits `0`; opt-in `--exit-code` and `--fail-on` thresholds provide deterministic automation exit states.
- **Native packages** — static `x86_64-unknown-linux-musl` binary packaged as `.deb`, `.rpm`, and portable `.tar.gz`, with pinned timestamps, deterministic metadata, provenance, and SHA-256 checksums.
- **Clean upgrades and rollback** — package install/upgrade/downgrade/purge preserves `/var/lib/cnaax` transaction state; portable bundles reconcile shipped data on upgrade.
- **Bilingual documentation** — regenerated English and Persian visual wiki, release install guide, README, CLI reference, safety model, rule catalog, and roadmap.
- **Legacy cleanup** — the unsupported Go implementation has been removed; the Rust crate and Cargo scripts are the sole implementation.

## Release Artifacts

| Artifact | Target | Verify |
|---|---|---|
| `cnaax-1.3.5-linux-x86_64.tar.gz` | Any Linux x86_64, per-user or system-wide | `sha256sum -c SHA256SUMS` |
| `cnaax_1.3.5-1_amd64.deb` | Debian, Ubuntu | `sudo apt install ./cnaax_1.3.5-1_amd64.deb` |
| `cnaax-1.3.5-1.x86_64.rpm` | Fedora, Rocky Linux, RHEL-compatible | `sudo dnf install ./cnaax-1.3.5-1.x86_64.rpm` |
| `cnaax-1.3.5-linux-x86_64.PROVENANCE` | Audit trail | Commit, target, build date, compiler versions, tree hashes |

### Verified Checksums

```text
68d4fce73d734c743c6153d84a97a8ce4d76b194d101ecb4b3b8c749cc831e0b  cnaax-1.3.5-linux-x86_64.tar.gz
737c057797a1d4669ef8c8b1eddda3dfe722d14ab81da00b708468dd9c38535e  cnaax_1.3.5-1_amd64.deb
02d5f9cef74c0e6979c0c2000bb5d51adb7ac5f699eb06e89848343720447abf  cnaax-1.3.5-1.x86_64.rpm
978dc3ec02a39b39007086db376d0004ec188c81ef696257fbe407c50c53da1d  cnaax-1.3.5-linux-x86_64.PROVENANCE
```

## Install in One Line

```sh
# Debian / Ubuntu
sudo apt install ./cnaax_1.3.5-1_amd64.deb

# Fedora / Rocky Linux / RHEL-compatible
sudo dnf install ./cnaax-1.3.5-1.x86_64.rpm

# Portable bundle
tar -xzf cnaax-1.3.5-linux-x86_64.tar.gz
cd cnaax-1.3.5-linux-x86_64
sudo ./scripts/install.sh
```

See the [install guide](INSTALL.md) for verification, package layout, upgrade, rollback, uninstall, and non-root installation details.

## Quick Verification

```sh
cnaax version
cnaax rules validate
cnaax profile validate
cnaax audit --profile standard --role generic-server
cnaax apply --safe --dry-run --profile standard --role generic-server
```

`version`, `help`, `detect`, `audit`, `plan --dry-run`, `history`, `show`, validation, and the TUI are read-only. Only `apply` and `rollback` mutate the host.

## Validation Matrix

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked` — 102 tests passed
- Release build and integration smoke test
- Reproducible package build with matching checksums
- Container lifecycle coverage on **Debian 12**, **Ubuntu 22.04**, **Ubuntu 24.04**, **Fedora 44**, and **Rocky Linux 9**
- Package install, non-root audit, upgrade, downgrade/rollback, purge, state preservation, and bundle install/uninstall verified
- External Debian 13 host package lifecycle test completed with original host data restored exactly

## Compatibility & Notes

- **Package naming:** `cnaax_1.3.5-1_amd64.deb`, `cnaax-1.3.5-1.x86_64.rpm`, and `cnaax-1.3.5-linux-x86_64.tar.gz`.
- **Runtime data resolution:** non-root uses a populated per-user XDG data directory first, then packaged `/usr/share/cnaax`; root always uses `/usr/share/cnaax`. Non-root state uses `$XDG_STATE_HOME/cnaax`, defaulting to `~/.local/state/cnaax`.
- **State safety:** packages never own `/var/lib/cnaax`; uninstall, purge, upgrade, and downgrade preserve transaction history and backups for `cnaax rollback`.
- **License:** `LICENSE` text and terms are unchanged; package metadata uses `LicenseRef-CSL-1.0-Draft`, and every artifact includes the verbatim license file.
- **Repository:** [`github.com/EmadNik/cnaax`](https://github.com/EmadNik/cnaax)
