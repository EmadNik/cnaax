# CNAAX Beta 0.0.1

CNAAX is a Linux security auditing and hardening foundation.

It is designed as a structured security engine, not a collection of shell commands.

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

CNAAX Beta 1.0.0 targets modern systemd-based Linux systems, especially:

- Debian
- Ubuntu
- Fedora
- RHEL-compatible distributions

Unsupported conditions are reported explicitly.

## Build

```sh
go mod tidy
make build
```

## Basic usage

```sh
./bin/cnaax detect
./bin/cnaax audit --profile standard
./bin/cnaax plan --profile strict --dry-run
sudo ./bin/cnaax apply --profile standard --safe
./bin/cnaax history
./bin/cnaax show <transaction-id>
./bin/cnaax rollback <transaction-id>
```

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

Beta 0.0.1 is a foundation.

The following areas are intentionally limited:

- firewall remediation is audit-first only
- package vulnerability intelligence is not implemented
- MAC policy generation is not implemented
- remote systems are not supported
- TUI is not implemented
- full CIS/STIG compliance mapping is not claimed

## Development

Run:

```sh
make fmt
make vet
make test
```
