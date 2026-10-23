# Architecture

CNAAX is organized in strictly separated layers. Higher layers make no
security decisions; the engine owns the rule lifecycle.

```text
CLI (cmd/cnaax)            parsing, usage, exit codes — no policy
 ↓
Application (internal/app) orchestration: load, select, confirm, print
 ↓
Engine (internal/engine)   evaluation, planning, backup, apply, verify, rollback
 ↓
System abstraction         internal/fsutil, internal/run
 ↓
Linux                      files, sysctl, systemd, sshd
```

## Core packages

| Package | Responsibility |
|---------|----------------|
| `cmd/cnaax` | CLI entrypoint: flags, command dispatch, usage text, default directories |
| `internal/app` | Command orchestration, locking, safety filter, report building and printing |
| `internal/engine` | Rule evaluation, applicability, planning, backups, remediation, verification, rollback, transactions |
| `internal/model` | Shared structured types: rules, profiles, snapshots, results, transactions; canonical role/severity/risk enums |
| `internal/rules` | YAML rule loading from a directory tree |
| `internal/policy` | Profile loading, cycle-safe inheritance resolution |
| `internal/sysinfo` | System discovery: OS release, kernel, packages, services, users, firewall, SSH, MAC, mounts |
| `internal/fsutil` | Filesystem interface with atomic writes |
| `internal/run` | Command execution interface (real runner with timeout + fake for tests) |
| `internal/version` | Single source of truth for the version string |

## Evaluation pipeline

For every selected rule the engine evaluates, in order:

1. **Platform support** — rule `supported_platforms` matched against
   `os-release` `ID` and `ID_LIKE`. No match → `UNSUPPORTED`.
2. **Role applicability** — rule `role_constraints.allowed` / `.excluded`
   matched against the selected role. No match → `NOT_APPLICABLE`.
3. **Requirements** — rule `requires` entries (`openssh-server`, `systemd`)
   checked against the system snapshot. Unmet → `NOT_APPLICABLE`.
4. **Check handler** — runs the rule's `check.handler` and produces a
   `CheckResult` with status and observed/expected values.

The resulting statuses are: `PASS`, `FAIL`, `WARN`, `NOT_APPLICABLE`,
`UNSUPPORTED`, `ERROR`, `SKIPPED`.

## Planning pipeline

`plan` / `apply` evaluate every selected rule, keep only `FAIL`/`WARN`
results, and ask the engine to build a `PlanItem`:

- actions (typed, parameterized operations — never shell strings)
- affected files and services
- rollback availability
- confirmation requirements and warnings

`plan` prints these. `apply` (after the safety filter and confirmations)
executes them inside a transaction.

## Apply pipeline

1. A lock is acquired (`cnaax.lock` in the state directory; stale locks from
   dead processes are detected and recovered).
2. A transaction directory is created under `<state>/transactions/<id>`.
3. Per item: existing target files are backed up (content + mode + uid + gid
   + SHA-256), files that do not exist yet are registered as created.
4. Actions execute. On failure or on failed post-verify, the item's backups
   are restored (and created files removed) immediately.
5. Verification re-runs the rule's check handler.
6. The transaction JSON is saved after every item, so even a crash leaves a
   readable record and rollable backups.

## Design constraints

- No shell interpolation; explicit command argument boundaries.
- Atomic writes (`tempfile + rename`) through `fsutil.FS`.
- Backup before every mutation; verify after; rollback on failure.
- Failure behavior is conservative and explicit.
- The CLI never makes security decisions.
