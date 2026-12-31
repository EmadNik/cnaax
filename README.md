<p align="center">
  <a href="docs/wiki/index.html">
    <img src="docs/wiki/assets/cnaax-logo.png" alt="CNAAX — Linux Security Audit &amp; Hardening" width="420">
  </a>
</p>

# CNAAX 1.3

CNAAX is a Linux security audit and hardening engine. It evaluates a host
against versioned YAML controls, resolves role-aware profiles, plans every
remediation explicitly, and applies a narrow set of guarded changes inside
transactions that can be verified and rolled back.

It is built as a structured security engine, not a collection of shell
commands. Rules are data, profiles are data, and safety policy lives in one
place: the engine.

## Documentation (Early Access)

Documentation is available in **early access**. The bilingual visual hub and
topic pages are usable today and are still being refined; some pages may
trail the 1.3 release while the wiki is finalized.

- **Visual documentation hub (early access):** [`docs/wiki/index.html`](docs/wiki/index.html) — English and Persian, one page per topic.
- **Topic index:** [`WIKI.md`](WIKI.md).
- **License:** [`LICENSE`](LICENSE) and [`docs/wiki/licensing.html`](docs/wiki/licensing.html).

Every documentation topic has a complete English page and a complete Persian
(`فارسی`) page. The HTML site is generated from Markdown sources under
`docs/wiki/`; see [Development](docs/wiki/development.html) for the build
workflow.

## What CNAAX does

- Detects the operating system and relevant security components.
- Audits the host against structured, validated rules.
- Groups rules into inheritable profiles.
- Applies server-role constraints to determine what is applicable.
- Produces an explicit remediation plan with typed actions.
- Supports read-only dry runs.
- Applies a small, controlled set of remediations.
- Backs up files before mutation and records their metadata.
- Verifies applied changes by re-running the control.
- Records transaction history and supports rollback.

## What CNAAX does not do

CNAAX does not claim that a system is secure. It reports whether the selected
controls passed, failed, were unsupported, or were not applicable. A score is
an indicator over evaluated controls, not a security verdict.

CNAAX has no daemon, no remote control plane, and no network dependency at
runtime. It audits the local host and reports what it observed.

## Supported systems

CNAAX 1.3 targets modern systemd-based Linux systems, especially:

- Debian
- Ubuntu
- Fedora
- RHEL-compatible distributions

Unsupported platforms and unavailable facilities are reported explicitly as
`UNSUPPORTED` or `NOT_APPLICABLE`; they are never treated as passes.

## Install

The installer builds the binary and installs the rules and profiles beside it.
Every installed file is recorded in manifests, so the uninstaller removes
exactly what CNAAX installed rather than a guessed set.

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
`XDG_STATE_HOME`.

Reinstalling is the upgrade path. The installer reconciles the data directory:
files that a previous release shipped but this one no longer ships are pruned.
It validates the installed rules and profiles and runs `detect` as a smoke
test before reporting success.

Transaction state survives uninstall so applied changes can still be rolled
back. `scripts/uninstall.sh --purge` removes it after interactive
confirmation.

## Quick start

```sh
make build

./bin/cnaax detect
./bin/cnaax audit --profile standard --role web-server
./bin/cnaax audit --profile strict --json
./bin/cnaax plan --profile standard --dry-run

sudo ./bin/cnaax apply --profile standard --safe
sudo ./bin/cnaax history
sudo ./bin/cnaax show <transaction-id>
sudo ./bin/cnaax rollback <transaction-id>
```

`detect`, `audit`, `verify`, `plan`, `history`, `show`, the rule/profile
inspection commands, and the TUI are read-only. Only `apply` and `rollback`
mutate the host, and both are transactional.

The TUI is a read-only inspection surface. Use `Tab` / `Shift-Tab` or
`a` `d` `p` `b` `t` to switch views, `Enter` / `Space` to expand details,
`f` to filter findings, and `?` for the full key map. It never applies changes
and never requests privilege escalation.

## Server roles

Rules can be constrained to or excluded from server roles:

- `generic-server` (default)
- `web-server`
- `database-server`
- `reverse-proxy`
- `bastion`
- `container-host`
- `vpn-server`

Unknown roles are rejected with an error. This is deliberate: a misspelled
role must not silently turn role-constrained rules into `NOT_APPLICABLE`
findings and weaken the report.

```sh
./bin/cnaax audit --profile standard --role web-server
```

## Safety model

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
the shipped 1.3 catalog that is `FS-001`, `FS-002`, `SUDO-001`, `SSH-003` and
`SSH-004` when they fail. High-impact SSH changes require confirmation and are
assessed against the administrator's available SSH keys before being applied.

Every mutation is recorded in a transaction with its backups, verification
results, and final status. A failed item is restored immediately from its
backups. Rollback is an explicit recovery action, not a general undo.

## Rules and profiles

Rules are YAML documents with stable IDs, severity, change risk, platform and
requirement gates, role constraints, a check handler, and optionally a
remediation handler. Profiles are named, inheritable rule sets stored as YAML.
Both are validated at load time and can be extended without recompiling the
engine; new handler behavior requires Rust code and tests.

The shipped catalog contains 12 controls: 8 with automatic remediation and 4
audit-only. The shipped profiles are `basic`, `standard`, `strict`,
`high-security`, `web`, `database`, `proxy`, `bastion`, and `container-host`.

## Build and test

CNAAX is a Rust project built with Cargo.

```sh
make build     # bin/cnaax (cargo build --release)
make test      # cargo test
make fmt       # cargo fmt
make vet       # cargo clippy --all-targets -- -D warnings
```

Full checks:

```sh
sh scripts/test.sh        # cargo fmt check + cargo clippy + cargo test
sh scripts/dev-check.sh   # build + clippy + tests + rule/profile validation
```

## Licensing

CNAAX is source-available under the **CNAAX Source License (CSL) 1.0 —
Draft**. Non-commercial use, modification, and distribution are permitted
under the license terms. Commercial use requires prior written authorization
from the copyright holder.

Read the full text in [`LICENSE`](LICENSE). The operational guide is
[`docs/wiki/licensing.html`](docs/wiki/licensing.html). The license text
governs in all cases.
