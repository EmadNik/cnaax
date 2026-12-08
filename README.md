<p align="center">
  <a href="docs/wiki/index.html">
    <img src="docs/wiki/assets/cnaax-logo.png" alt="CNAAX — Security Audit &amp; Hardening" width="420">
  </a>
</p>

# CNAAX 1.2

CNAAX is a Linux security auditing and hardening foundation.

It is designed as a structured security engine, not a collection of shell commands.

The full project documentation lives in [WIKI.md](WIKI.md) and the
[docs/wiki](docs/wiki) pages. Open the visual, bilingual hub at
[`docs/wiki/index.html`](docs/wiki/index.html) — it includes an English/Persian
language toggle, a cream/night theme toggle, and the Shield-X logotype. Every
topic has a complete English page and a complete Persian (`فارسی`) page.

## What CNAAX does

- Detects the operating system and relevant security components.
- Audits the system using structured rules.
- Groups rules into profiles.
- Supports server roles.
- Generates an explicit hardening plan.
- Supports dry-run preview.
- Applies a small set of controlled remediations.
- Creates backups before file mutation.
- Verifies applied changes.
- Maintains transaction history.
- Supports rollback of CNAAX-created backups.
- Produces human-readable and JSON reports.

## What CNAAX does not do

CNAAX does not claim that a system is secure.

It reports whether selected controls passed, failed, were unsupported, or were not applicable.

## Supported systems

CNAAX 1.2 targets modern systemd-based Linux systems, especially:

- Debian
- Ubuntu
- Fedora
- RHEL-compatible distributions

Unsupported conditions are reported explicitly.

## Install

CNAAX ships a small installer that builds the binary (fast, incremental) and
installs rules and profiles next to it. Every installed file is recorded in
manifests, so the uninstaller removes exactly what was installed — never a
guessed set:

```sh
sudo make install          # root install: /usr/local/bin/cnaax + /usr/share/cnaax
./scripts/install.sh --help
sudo make uninstall        # keep transaction state for rollback
sudo make uninstall-purge  # remove state too (confirmation required)
```

Makefile variables `PREFIX`, `BIN_DIR`, `DATA_DIR` and `STATE_DIR` pass
straight through to the scripts, and `ARGS` carries any extra flag:
`make install PREFIX=/opt/cnaax ARGS=--no-build`.

Defaults follow privileges. A root install places the binary in
`/usr/local/bin`, data in `/usr/share/cnaax` and pre-creates
`/var/lib/cnaax`. A user install places the binary in `~/.local/bin` and data
in `~/.local/share/cnaax`; the binary resolves these locations automatically
and honors `CNAAX_RULES_DIR`, `CNAAX_PROFILES_DIR` and `XDG_DATA_HOME`.

Custom locations are supported with `--prefix`, `--bin-dir` and `--data-dir`.
Reinstalling reconciles the data directory: rule/profile files that a previous
release shipped but this one no longer does are pruned. The installer verifies
the build and validates the installed rules and profiles before reporting
success.

The transaction state (`/var/lib/cnaax` or `~/.local/state/cnaax`) survives
uninstall so applied changes can still be rolled back. `scripts/uninstall.sh
--purge` removes it as well, after an interactive confirmation.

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
role must not silently turn role-constrained rules into NOT_APPLICABLE
findings and weaken the audit.

```sh
./bin/cnaax audit --profile standard --role web-server
```

## Build

```sh
go mod tidy
make build
```

## Basic usage

```sh
./bin/cnaax tui            # interactive full-screen dashboard
./bin/cnaax detect
./bin/cnaax audit --profile standard
./bin/cnaax plan --profile strict --dry-run
sudo ./bin/cnaax apply --profile standard --safe
./bin/cnaax history
./bin/cnaax show <transaction-id>
./bin/cnaax rollback <transaction-id>
```

The TUI is read-only: use `Tab` / `Shift-Tab` or `a` `d` `p` `b` `t` to
switch views, `Enter` / `Space` to expand details, `f` to filter findings,
and `?` for the full key map. It adapts to the terminal size and never
applies changes.

Color follows the terminal: human-readable output is themed when the
terminal supports it, `--no-color` disables styling for a single run, and
`NO_COLOR` (or `CNAAX_NO_COLOR`) disables it for good. JSON output is never
colored.

## Safety model

CNAAX uses conservative defaults.

It does not automatically:

- delete users
- delete packages
- flush firewall rules
- recursively modify the filesystem
- disable unknown services
- overwrite entire configuration directories

SSH changes require confirmation and are protected by lockout heuristics.

## Rule architecture

Rules are YAML documents.

Each rule defines:

- ID
- metadata
- severity
- change risk
- supported platforms
- role constraints
- check handler
- remediation handler
- verification handler
- rollback handler
- impact
- lockout risk

Rules are loaded and validated by the engine.

## Profiles

Profiles are named collections of rules.

Profiles support inheritance.

Profiles are editable without modifying Go code.

## Transactions

Every mutation is associated with a transaction.

Transactions store:

- selected rules
- planned actions
- backups
- verification results
- final status

## Rollback

Rollback restores backups associated with a CNAAX transaction.

Rollback is limited to state that CNAAX backed up.

Rollback failures are reported explicitly.

## Limitations

CNAAX 1.2 is a foundation.

The following areas are intentionally limited:

- firewall remediation is audit-first only
- package vulnerability intelligence is not implemented
- MAC policy generation is not implemented
- remote systems are not supported
- the TUI covers inspect + plan surfaces only (no apply from the TUI)
- full CIS/STIG compliance mapping is not claimed

## Development

Run:

```sh
make fmt
make vet
make test
```
