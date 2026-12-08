<p align="center">
  <a href="index.html">
    <img src="assets/cnaax-logo.png" alt="CNAAX — Security Audit &amp; Hardening" width="420">
  </a>
</p>

<p align="center">
  <strong>CNAAX Wiki</strong> ·
  <a href="index.html">Home</a> ·
  <a href="fa/CLI-Reference.md" lang="fa" dir="rtl">فارسی</a>
</p>

---

# CLI Reference

## Commands

| Command | Purpose |
|---------|---------|
| `cnaax tui` | Interactive full-screen dashboard: audit, findings, plan, rules, history |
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

### Examples

```sh
# Read-only inspection
cnaax detect
cnaax audit --profile standard --role web-server
cnaax rules list
cnaax profile list
cnaax tui

# Machine-readable output
cnaax detect --json > snapshot.json
cnaax audit --profile strict --json > audit.json
cnaax plan --profile standard --json > plan.json
cnaax history --json

# Privileged lifecycle
sudo cnaax plan --profile strict --dry-run
sudo cnaax apply --profile standard --safe
sudo cnaax history
sudo cnaax show <transaction-id>
sudo cnaax rollback <transaction-id>

# Data validation without touching the host
cnaax rules validate
cnaax profile validate
```

### Interactive TUI

`cnaax tui` opens an alternate-screen, keyboard-driven view over the same
data the CLI commands compute (no behavior differs, nothing is applied). A
brief splash runs the first audit, then the dashboard opens. Wide terminals
get a sidebar plus a framed main panel; narrower ones get a tab strip. The
highlighted row, filter, and expanded details follow the cursor.

| Key | Action |
|-----|--------|
| `Tab` / `Shift-Tab`, `←` / `→` | next / previous view |
| `a` `d` `p` `b` `t` | jump to dashboard / findings / plan / rules / history |
| `↑` `↓` / `k` `j` | move the cursor, scrolling when needed |
| `PgUp` / `PgDn` | move by one screen |
| `Home` / `End`, `g` / `G` | jump to the first / last row |
| `Enter` or `Space` | expand or collapse the selected row's details |
| `f` | cycle the findings filter: ALL, FAIL, WARN, ERROR, N/A, UNSUPPORTED |
| `r` | recompute the audit, plan, rules, and history caches |
| `?` | toggle the help overlay |
| `q` twice or `Esc` twice | leave the TUI (the first press arms the quit) |
| `Ctrl-C` | leave immediately |

The TUI renders without color when the terminal lacks support or color is
disabled by the same rules as the CLI (see below). Layout adapts to the
terminal size; below 46 × 10 it shows a resize notice instead of a cramped
frame.

> The TUI is strictly read-only. It has no apply or rollback key and never
> asks for a privilege escalation.

## Flags

Flags use standard Go parsing and must be given **before** positional
arguments (e.g. `cnaax rollback --json <id>`).

| Flag | Applies to | Description |
|------|------------|-------------|
| `--rules DIR`, `--profiles DIR` | all app commands | override the data directories (see [Install & Build](Install-and-Build.md)) |
| `--profile NAME` | audit, plan, apply | profile to select; the special name `all` selects every rule |
| `--role ROLE` | audit, plan, apply | server role; validated against [known roles](Server-Roles.md), default `generic-server` |
| `--json` | detect, audit, verify, plan, rules list, profile list, history, show | machine-readable output (never colored) |
| `--no-color` | all human-readable output | disable ANSI styling for a single run |
| `--dry-run` | plan, apply | preview; for `apply` no transaction state is persisted |
| `--safe` | apply | keep only items accepted by the centralized safety policy (see [Safety Model](Safety-Model.md)) |
| `--yes` | apply | assume confirmation for permitted operations |

Commands that take no arguments reject extra positional arguments with an
error instead of silently ignoring them.

### Color control

Anything written to a terminal as human-readable output is styled; anything
else is plain. Styling turns off automatically for non-interactive output,
for `TERM=dumb`, and when any of the standard signals apply:

- `NO_COLOR=1` (or any value) disables color — the de-facto standard.
- `CNAAX_NO_COLOR=1` does the same, scoped to CNAAX.
- `CLICOLOR=0` disables color.
- `CNAAX_COLOR=1` or `CLICOLOR_FORCE=1` force color on, even when the output
  is not a terminal (useful for pagers or `grep --color=always` pipelines).

JSON output is never colored, regardless of these variables.

## Exit codes

| Code | Meaning |
|------|---------|
| `0` | success (a run with FAIL findings still exits 0 — findings are output, not errors) |
| `1` | runtime error (invalid role, unreadable data, failed transaction, …) |
| `2` | usage error (unknown command, missing positional argument) |

An audit that finds failures is a successful audit. Automation should parse
the report or JSON, not rely on the exit code, to decide whether controls
failed.

## JSON output shapes

- `detect --json` → `SystemSnapshot` (os, kernel, systemd, package manager,
  services, users, firewall, ssh, MAC, filesystems, `collected_at`).
- `audit --json` → `AuditReport`: `generated_at`, `system`, `profile`, `role`,
  `results[]`, `summary` (per-status counts + per-severity finding counts),
  `categories[]`, `score` (0–100). `verify` is the same audit pass, so
  `verify --json` emits the identical shape.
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

## See also

- [Server Roles](Server-Roles.md) — valid roles and strict validation
- [Profiles](Profiles.md) — how `--profile` resolves
- [Safety Model](Safety-Model.md) — what `--safe` keeps
- [Transactions & Rollback](Transactions-and-Rollback.md) — `history`, `show`, `rollback`
