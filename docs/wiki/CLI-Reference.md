# CLI Reference

## Commands

| Command | Purpose |
|---------|---------|
| `cnaax detect` | Print the discovered system snapshot |
| `cnaax audit` | Evaluate the selected profile against the system |
| `cnaax plan` | Print the remediation plan for failed/warn items |
| `cnaax apply` | Execute the plan inside a transaction |
| `cnaax verify` | Re-run the audit |
| `cnaax history` | List transactions |
| `cnaax show <id>` | Print one transaction |
| `cnaax rollback <id>` | Restore a transaction's backups and remove its created files |
| `cnaax rules list` / `rules validate` | List rules / validate the rule tree |
| `cnaax profile list` / `profile validate` | List profiles / validate inheritance and references |
| `cnaax version`, `cnaax help` | Version tag / usage |

`version` and `help` work without touching state directories.

## Flags

Flags use standard Go parsing and must be given **before** positional
arguments (e.g. `cnaax rollback --json <id>`).

| Flag | Applies to | Description |
|------|------------|-------------|
| `--rules DIR`, `--profiles DIR` | all app commands | override the data directories (see [Install & Build](Install-and-Build.md)) |
| `--profile NAME` | audit, plan, apply | profile to select; the special name `all` selects every rule |
| `--role ROLE` | audit, plan, apply | server role; validated against [known roles](Server-Roles.md), default `generic-server` |
| `--json` | detect, audit, plan, rules list, profile list, history, show | machine-readable output |
| `--dry-run` | plan, apply | preview; for `apply` no transaction state is persisted |
| `--safe` | apply | keep only items accepted by the centralized safety policy (see [Safety Model](Safety-Model.md)) |
| `--yes` | apply | assume confirmation for permitted operations |

Commands that take no arguments reject extra positional arguments with an
error instead of silently ignoring them.

## Exit codes

| Code | Meaning |
|------|---------|
| `0` | success (a run with FAIL findings still exits 0 — findings are output, not errors) |
| `1` | runtime error (invalid role, unreadable data, failed transaction, …) |
| `2` | usage error (unknown command, missing positional argument) |

## JSON output shapes

- `detect —json` → `SystemSnapshot` (os, kernel, systemd, package manager,
  services, users, firewall, ssh, MAC, filesystems, `collected_at`).
- `audit --json` → `AuditReport`: `generated_at`, `system`, `profile`, `role`,
  `results[]`, `summary` (per-status counts + per-severity finding counts),
  `categories[]`, `score` (0–100).
- `plan --json` → array of `PlanItem` (rule, check, actions, affected files /
  services, warnings, confirmation flag).
- `history --json` → array of `Transaction`.
- `show --json` → one `Transaction`.
- `rules list --json` → array of `Rule`.
- `profile list --json` → object keyed by profile name.

`apply`, `rollback`, and the two `validate` commands print human-readable
output only.

## Score model

The audit score is an indicator of evaluated controls only — not proof of
security:

| Finding severity | Penalty | WARN case |
|------------------|---------|-----------|
| CRITICAL | 25 | 12 |
| HIGH | 10 | 5 |
| MEDIUM | 5 | 2 |
| LOW | 2 | 1 |
| INFO | 0 | 0 |

`PASS`, `NOT_APPLICABLE`, `UNSUPPORTED`, `ERROR` and `SKIPPED` contribute no
penalty. `score = max(0, 100 - total penalty)`.

## Readability of privileged checks

Run audits with `sudo` (or as root) for full fidelity: SSH main config, CNI
directories, and some firewall state are unreadable to unprivileged users.
Without privileges, checks fall back to sshd built-in defaults and clearly
report the limitation.
