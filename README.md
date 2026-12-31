<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/wiki/assets/cnaax-logo-dark.png">
    <img src="docs/wiki/assets/cnaax-logo.png" alt="CNAAX — Linux Security Audit &amp; Hardening" width="460">
  </picture>
</p>

<h1 align="center">CNAAX · Linux Security Audit &amp; Hardening</h1>

<p align="center">
  <strong>Structured YAML controls · role-aware profiles · safe previews · transactional remediation · verifiable rollback</strong>
</p>

<p align="center">
  <a href="docs/release/RELEASE_NOTES.md"><img alt="Release 1.3.5 — First stable release" src="https://img.shields.io/badge/release-1.3.5-2ea043?style=for-the-badge&logo=github"></a>
  <a href="LICENSE"><img alt="License: CSL 1.0 Draft" src="https://img.shields.io/badge/license-CSL%201.0%20Draft-f0a020?style=for-the-badge"></a>
  <a href="#supported-systems"><img alt="Platform: Linux x86_64" src="https://img.shields.io/badge/platform-Linux%20x86__64-1f6feb?style=for-the-badge&logo=linux&logoColor=white"></a>
  <a href="docs/wiki/index.html"><img alt="Docs: English and Persian" src="https://img.shields.io/badge/docs-English%20%2F%20%D9%81%D8%A7%D8%B1%D8%B3%DB%8C-0f9d9d?style=for-the-badge"></a>
</p>

> [!IMPORTANT]
> **CNAAX 1.3.5 · First Stable Release** — A static Rust security engine with 12 validated controls, 9 inheritable profiles, role-aware evaluation, safe-only previews, transactional `apply` with verification and rollback, honest coverage-aware scoring, and reproducible `.deb`, `.rpm`, and `.tar.gz` release packages tested across Debian, Ubuntu, Fedora, and Rocky Linux. Read the [release notes](docs/release/RELEASE_NOTES.md).

<p align="center">
  <a href="#install"><strong>Install</strong></a> ·
  <a href="#quick-start"><strong>Quick Start</strong></a> ·
  <a href="#safety-model"><strong>Safety Model</strong></a> ·
  <a href="docs/wiki/index.html"><strong>Documentation</strong></a> ·
  <a href="docs/release/RELEASE_NOTES.md"><strong>Release Notes</strong></a>
</p>

---

## At a Glance

| | |
|---|---|
| **Stable release** | `v1.3.5` — first stable release, [release notes](docs/release/RELEASE_NOTES.md) |
| **Engine** | Single Rust 2021 crate; static `x86_64-unknown-linux-musl` release binary |
| **Catalog** | 12 controls — 8 with guarded automation, 4 audit-only |
| **Policy model** | 9 inheritable profiles, 7 server roles, safe mode, confirmation gates |
| **Packages** | `.tar.gz`, `.deb`, `.rpm` with `SHA256SUMS` and `PROVENANCE` |
| **Verification** | Reproducible builds and lifecycle tests on Debian 12, Ubuntu 22.04/24.04, Fedora 44, Rocky Linux 9 |
| **Documentation** | Bilingual English and Persian (`فارسی`) visual wiki and release guide |
| **License** | CNAAX Source License (CSL) 1.0 — Draft, [`LICENSE`](LICENSE) |

## Why CNAAX

CNAAX is a Linux security audit and hardening engine. It evaluates a host
against versioned YAML controls, resolves role-aware profiles, plans every
remediation explicitly, and applies a narrow set of guarded changes inside
transactions that can be verified and rolled back.

CNAAX is a coined project name, not an acronym, and has no required expansion.
It is built as a structured security engine, not a collection of shell
commands. Rules are data, profiles are data, and safety policy lives in one
place: the engine.

## Documentation

The bilingual documentation covers CNAAX 1.3.5 in English and Persian (`فارسی`).
Every topic has a matching English and Persian page. The HTML site is generated
from Markdown sources under `docs/wiki/`; see [Development](docs/wiki/development.html)
for the build workflow.

| Resource | What it covers |
|---|---|
| [Documentation hub](docs/wiki/index.html) | The full visual wiki |
| [Wiki topic index](WIKI.md) | Plain-Markdown topic map |
| [Release notes](docs/release/RELEASE_NOTES.md) | What shipped in the first stable release |
| [Install, upgrade & rollback](docs/release/INSTALL.md) | Native packages, portable bundle, verification, and removal |
| [CLI reference](docs/wiki/CLI-Reference.md) | Commands, flags, JSON shapes, exit codes, and status vocabulary |
| [Safety model](docs/wiki/Safety-Model.md) | Risks, safe mode, confirmation, lockout protection, and trust boundaries |
| [Licensing](docs/wiki/Licensing.md) | CNAAX Source License 1.0 — Draft guide |

## What CNAAX Does

- Detects the operating system and relevant security components.
- Audits the host against structured, validated rules.
- Groups rules into inheritable profiles.
- Applies server-role constraints to determine what is applicable.
- Reports honest coverage and a grade alongside the score; partial coverage
  is labelled `(PARTIAL)` and never displays `EXCELLENT`.
- Produces an explicit remediation plan with typed actions.
- Supports read-only dry runs and an opt-in audit exit-code policy
  (`--exit-code`, `--fail-on`).
- Applies a small, controlled set of remediations.
- Backs up files before mutation and records their metadata.
- Verifies applied changes by re-running the control.
- Records transaction history and supports rollback.

## Scope & Safety Boundaries

CNAAX does not claim that a system is secure. It reports whether the selected
controls passed, failed, were unsupported, not applicable, errored, or were
skipped. A score and grade are indicators over evaluated controls, not a
security verdict.

CNAAX 1.3.5 is intentionally narrow:

- The catalog has twelve controls in filesystem permissions, accounts, SSH
  configuration, systemd state, IPv4 forwarding, and firewall backend
  detection. It is not a full CIS/STIG benchmark.
- It does not apply package changes, rewrite firewall policy, delete users,
  disable unknown services, or execute arbitrary commands from YAML.
- It detects firewall state; it does not manage firewall rules.
- Unprivileged audits have reduced observation fidelity and say so in result
  details.
- It audits and modifies the local host only. There is no daemon, agent,
  remote control plane, intrusion detection, or compliance certification.
- It does not defend against a malicious root user, a compromised build
  toolchain, a tampered binary, or an operator who edits rule data. See the
  [roadmap](docs/wiki/roadmap.html) for prioritized future control coverage.

> [!NOTE]
> Only `apply` and `rollback` mutate the host, and both are transactional.
> Everything else is read-only or a preview.

## Supported Systems

CNAAX 1.3.5 targets modern systemd-based Linux systems, especially Debian,
Ubuntu, Fedora, and RHEL-compatible distributions. Unsupported platforms and
unavailable facilities are reported explicitly as `UNSUPPORTED` or
`NOT_APPLICABLE`; they are never treated as passes.

## Install

> [!TIP]
> Prebuilt release artifacts include a static binary and validated rules/profiles.
> They do **not** require Rust, Cargo, or a specific host glibc version.

### Prebuilt Release Packages

`scripts/package-release.sh` builds reproducible Linux x86_64 artifacts from
a static `x86_64-unknown-linux-musl` binary:

| Artifact | Purpose |
|---|---|
| `cnaax-1.3.5-linux-x86_64.tar.gz` | Portable bundle with binary, rules, profiles, installer/uninstaller, license, README, install guide, version, and provenance |
| `cnaax_1.3.5-1_amd64.deb` | Native package for Debian and Ubuntu |
| `cnaax-1.3.5-1.x86_64.rpm` | Native package for Fedora and RHEL-compatible distributions |
| `cnaax-1.3.5-linux-x86_64.PROVENANCE` | Commit, target, build date, compiler versions, and binary/data tree hashes |
| `SHA256SUMS` + `*.sha256` | Verification checksums for every artifact |

Verify the checksums before installing:

```sh
scripts/package-release.sh
(cd dist && sha256sum -c SHA256SUMS)
```

Install the native package, or unpack the portable bundle for a system-wide
or per-user install without a package manager:

```sh
sudo apt install ./dist/cnaax_1.3.5-1_amd64.deb   # Debian/Ubuntu
sudo dnf install ./dist/cnaax-1.3.5-1.x86_64.rpm  # Fedora/Rocky/RHEL

tar -xzf dist/cnaax-1.3.5-linux-x86_64.tar.gz
cd cnaax-1.3.5-linux-x86_64
sudo ./scripts/install.sh        # or ./scripts/install.sh for a user install
```

Native packages install `/usr/bin/cnaax`, rules and profiles under
`/usr/share/cnaax`, and documentation plus provenance under
`/usr/share/doc/cnaax` (RPM also installs
`/usr/share/licenses/cnaax/LICENSE`). The static binary does not depend on the
host glibc version, and non-root audits fall back to the packaged
`/usr/share/cnaax` data.

Package upgrades replace the binary and data trees; they do not undo host
configuration changes, so use `cnaax rollback <transaction-id>` against the
preserved state for that. Package removal keeps `/var/lib/cnaax` transaction
state. See [`docs/release/INSTALL.md`](docs/release/INSTALL.md) for verification,
installation, upgrade, package rollback, uninstall, and package-contents
details.

### From Source

The installer builds with locked dependencies and installs the rules and
profiles beside the binary. Every installed file is recorded in manifests, so
the uninstaller removes exactly what CNAAX installed rather than a guessed
set.

```sh
sudo make install          # root install: /usr/local/bin/cnaax + /usr/share/cnaax
make install               # user install under ~/.local
./scripts/install.sh --help
sudo make uninstall        # keep transaction state for rollback
sudo make uninstall-purge  # remove state too (confirmation required)
```

Makefile variables `PREFIX`, `BIN_DIR`, `DATA_DIR` and `STATE_DIR` pass
through to the scripts, and `ARGS` carries any extra flag:

```sh
make install PREFIX=/opt/cnaax ARGS=--no-build
```

Defaults follow privileges. A root install places the binary in
`/usr/local/bin`, data in `/usr/share/cnaax` and state in `/var/lib/cnaax`.
A user install places the binary in `~/.local/bin`, data in
`~/.local/share/cnaax` and state in `~/.local/state/cnaax`. The binary honors
`CNAAX_RULES_DIR`, `CNAAX_PROFILES_DIR`, `XDG_DATA_HOME` and
`XDG_STATE_HOME`. For non-root command resolution, a populated per-user data
directory takes precedence; otherwise a system installation in
`/usr/share/cnaax` is used. Root always uses `/usr/share/cnaax`.

Reinstalling is the upgrade path. The installer reconciles the data directory:
files that a previous release shipped but this one no longer ships are pruned.
It validates the installed rules and profiles and runs `detect` as a smoke
test before reporting success. There is no self-updating daemon or network
updater; to roll back a binary, reinstall the previous release bundle with the
same destinations. Native package users can instead install the previous
package version (`apt install ./older.deb` or
`rpm -Uvh --oldpackage ./older.rpm`); see
[`docs/release/INSTALL.md`](docs/release/INSTALL.md).

Transaction state survives uninstall so applied changes can still be rolled
back. `scripts/uninstall.sh --purge` removes it after interactive
confirmation. Native packages never own `/var/lib/cnaax`, so package removal
and purge preserve state; delete it manually only when the history is no
longer needed.

## Quick Start

```sh
make build                          # cargo build --locked --release -> bin/cnaax

# Read-only audit
./bin/cnaax detect
./bin/cnaax audit --profile standard --role generic-server
./bin/cnaax audit --profile strict --role generic-server --json
./bin/cnaax plan --profile standard --role generic-server --dry-run

# Opt-in automation exit status (default audit still exits 0)
./bin/cnaax audit --profile standard --role generic-server --fail-on high
./bin/cnaax audit --profile standard --role generic-server --exit-code

# Apply and recover (root)
sudo ./bin/cnaax plan --profile standard --dry-run
sudo ./bin/cnaax apply --profile standard --safe --dry-run
sudo ./bin/cnaax apply --profile standard --safe
sudo ./bin/cnaax history --json
sudo ./bin/cnaax show <transaction-id>
sudo ./bin/cnaax rollback <transaction-id>
```

`detect`, `audit`, `verify`, `plan`, `history`, `show`, the rule/profile
inspection commands, and the TUI are read-only. Only `apply` and `rollback`
mutate the host, and both are transactional. `apply --safe --dry-run`
previews exactly the safe-filtered set that `apply --safe` would consider and
does not create transaction state.

By default `audit` exits `0` after printing its report, even with findings.
`--exit-code` exits `1` when any result is `FAIL`; `--fail-on POLICY` supports
status thresholds (`fail`, `warn`, `error`, `unsupported`, `skipped`,
`not-applicable`, `any`) and severity thresholds (`info` through `critical`).
If both flags are supplied, `--fail-on` wins. Invalid invocation exits `2`.

The TUI is a read-only inspection surface. Use `Tab` / `Shift-Tab` or
`a` `d` `p` `b` `t` to switch views, `Enter` / `Space` to expand details,
`f` to filter findings, and `?` for the full key map. It never applies changes
and never requests privilege escalation.

### Real Sample Audit Output

Actual non-colored output from CNAAX 1.3.5 on a Fedora host as an unprivileged
user. Findings depend on host configuration; this is not a universal baseline
(banner omitted; the complete sample is in the CLI reference).

```text
$ NO_COLOR=1 cnaax audit --profile standard --role generic-server
  Linux security audit & hardening  ·  1.3.5
  ────────────────────────────────────────────────────────────────────────────

  ╭─ Security posture ───────────────────────────────────────────────────────╮
  │                                                                          │
  │     80 / 100   GOOD                                                      │
  │    ██████████████████████████████████████████████░░░░░░░░░░░░            │
  │    coverage 100% (11/11 evaluated)                                       │
  │                                                                          │
  │    profile standard   role generic-server                                │
  ╰──────────────────────────────────────────────────────────────────────────╯

  [PASS 8] [FAIL 3]

  ▌ Findings  (3)

  ╭─ [FAIL] [MEDIUM] CNAAX-SVC-001 ──────────────────────────────────────────╮
  │ ● clamav-freshclam.service loaded failed failed ClamAV virus database u… │
  │ Current    failed units present                                          │
  │ Expected   no failed systemd units                                       │
  │                                                                          │
  │ change LOW   lockout LOW   remediation audit only                        │
  ╰──────────────────────────────────────────────────────────────────────────╯

  This score is an indicator of evaluated controls only.
  It is not proof that the system is secure.
```

In JSON, the same report includes `score`, `grade`, and a `coverage` object
with `total`, `evaluated`, `percent`, and per-status counts. Only `PASS`,
`FAIL`, and `WARN` count as evaluated. A report containing
`NOT_APPLICABLE`, `UNSUPPORTED`, `ERROR`, or `SKIPPED` is partial coverage:
the grade is marked `(PARTIAL)` and never says `EXCELLENT`. With no evaluated
controls, the grade is `NO EVALUATED CONTROLS`. Human output, TUI, and JSON all
use the same coverage/grade helper.

## Server Roles

Rules can be constrained to or excluded from server roles:

`generic-server` (default) · `web-server` · `database-server` ·
`reverse-proxy` · `bastion` · `container-host` · `vpn-server`

Unknown roles are rejected with an error. This is deliberate: a misspelled
role must not silently turn role-constrained rules into `NOT_APPLICABLE`
findings and weaken the report.

```sh
./bin/cnaax audit --profile standard --role web-server
```

## Safety Model

CNAAX uses conservative defaults. It does not automatically:

- delete user accounts;
- remove packages;
- flush firewall rules or replace a firewall backend;
- recursively modify the filesystem;
- disable unknown services;
- overwrite entire configuration directories;
- execute arbitrary commands from rule data.

`apply --safe` keeps only items with at least one action, low change risk, low
or unset lockout risk, no confirmation requirement, and available rollback. In
the shipped 1.3.5 catalog that is `FS-001`, `FS-002`, `SUDO-001`, `SSH-003` and
`SSH-004` when they fail. High-impact SSH changes require confirmation and are
assessed against the administrator's available SSH keys before being applied.

Every mutation is recorded in a transaction with its backups, verification
results, and final status. A failed item is restored immediately from its
backups. Rollback is an explicit recovery action, not a general undo. See
[Safety Model](docs/wiki/safety-model.html) and
[Transactions & Rollback](docs/wiki/transactions-and-rollback.html).

## Rules & Profiles

Rules are YAML documents with stable IDs, severity, change risk, platform and
requirement gates, role constraints, a check handler, and optionally a
remediation handler. Profiles are named, inheritable rule sets stored as YAML.
Both are validated at load time and can be extended without recompiling the
engine; new handler behavior requires Rust code and tests.

The shipped catalog contains 12 controls: 8 with automatic remediation and 4
audit-only. The shipped profiles are `basic`, `standard`, `strict`,
`high-security`, `web`, `database`, `proxy`, `bastion`, and `container-host`.
See the [Rule Catalog](docs/wiki/rule-catalog.html) and
[Roadmap](docs/wiki/roadmap.html) for prioritized future coverage.

## Build & Test

CNAAX is a Rust project built with Cargo and locked dependencies.

```sh
make build     # bin/cnaax (cargo build --locked --release)
make test      # cargo test --locked
make fmt       # cargo fmt
make vet       # cargo clippy --locked --all-targets -- -D warnings
```

Full checks:

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
sh scripts/test.sh
sh scripts/dev-check.sh
sh scripts/integration-smoke.sh
scripts/package-release.sh
scripts/test-packages.sh dist
```

Release packaging builds `x86_64-unknown-linux-musl` and requires that Rust
target plus `dpkg-deb` and `rpmbuild`; see [Development](docs/wiki/development.html)
for details. `scripts/test-packages.sh` installs the generated `.tar.gz`,
`.deb`, and `.rpm` artifacts in throwaway Debian 12, Ubuntu 22.04/24.04,
Fedora 44, and Rocky Linux 9 containers and checks non-root audits, package
metadata, upgrade, rollback, uninstall, and state preservation. CI covers
Ubuntu format/clippy/tests, release package builds, and a Linux container
matrix with fixture and integration coverage.

## Licensing

CNAAX is source-available under the **CNAAX Source License (CSL) 1.0 —
Draft**. Non-commercial use, modification, and distribution are permitted
under the license terms. Commercial use requires prior written authorization
from the copyright holder.

Read the full text in [`LICENSE`](LICENSE). The operational guide is
[`docs/wiki/licensing.html`](docs/wiki/licensing.html). The license text
governs in all cases.

---

<p align="center">
  <sub><strong>CNAAX 1.3.5</strong> — Linux security audit &amp; hardening · <a href="docs/release/RELEASE_NOTES.md">Release notes</a> · <a href="docs/release/INSTALL.md">Install guide</a> · <a href="docs/wiki/index.html">Documentation</a></sub>
</p>
