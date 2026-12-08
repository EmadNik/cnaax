# CNAAX WIKI

CNAAX **1.2** is a Linux security auditing and hardening foundation.

It is a structured, data-driven security engine — not a loose collection of
shell commands. CNAAX audits a system against YAML-defined rules, groups rules
into inheritable profiles, filters them through server roles, plans
remediations with explicit safety metadata, applies a small set of controlled
changes with backups and verification, and records transactions that can be
rolled back.

**CNAAX does not claim that a system is secure.** It reports whether selected
controls passed, failed, were unsupported, or were not applicable.

## Pages

| Page | Content |
|------|---------|
| [Architecture](docs/wiki/Architecture.md) | Layers, packages, evaluation pipeline, data flow |
| [Install & Build](docs/wiki/Install-and-Build.md) | Installer, make targets, directory layout, environment variables |
| [CLI Reference](docs/wiki/CLI-Reference.md) | Every command, flag, and exit code; JSON output shapes |
| [Rules & Handlers](docs/wiki/Rules-and-Handlers.md) | Rule YAML schema, check/remediation handlers, parameters |
| [Rule Catalog](docs/wiki/Rule-Catalog.md) | All 12 shipped rules with profiles, severities, and roles |
| [Profiles](docs/wiki/Profiles.md) | Profile resolution, inheritance, catalog of shipped profiles |
| [Server Roles](docs/wiki/Server-Roles.md) | Role semantics, constraints, validation |
| [Safety Model](docs/wiki/Safety-Model.md) | Safe mode, confirmations, lockout heuristics, restriction-only changes |
| [Transactions & Rollback](docs/wiki/Transactions-and-Rollback.md) | Transaction lifecycle, backups, rollback guarantees |
| [Troubleshooting](docs/wiki/Troubleshooting.md) | Common symptoms and what they mean |

## Quick start

```sh
# Build (Go 1.24+)
./scripts/install.sh          # system or user install, builds + verifies
# or
make build

# Audit
./bin/cnaax tui                   # interactive dashboard (Tab to switch views, ? for help)
./bin/cnaax detect
./bin/cnaax audit --profile standard --role web-server
./bin/cnaax audit --profile strict --json

# Harden (root)
sudo ./bin/cnaax plan --profile strict --dry-run
sudo ./bin/cnaax apply --profile standard --safe

# Undo
sudo ./bin/cnaax history
sudo ./bin/cnaax show <transaction-id>
sudo ./bin/cnaax rollback <transaction-id>

# Remove
./scripts/uninstall.sh            # keeps transaction state for rollback
./scripts/uninstall.sh --purge    # remove state too (confirmation required)
```

## Design principles

- **Data-driven**: rules, profiles, and role constraints are YAML, editable
  without touching Go code.
- **Explicit over silent**: unsupported platforms, inapplicable findings, and
  rollback failures are reported, never hidden.
- **Restrictive by default**: permission remediation only removes access; it
  never widens permissions.
- **Backup → apply → verify → rollback**: every remediation is verified by
  re-running its check; failures automatically restore backups.
- **No shell interpolation**: external commands are executed with fixed
  argument boundaries.
