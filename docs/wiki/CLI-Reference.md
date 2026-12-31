# CLI Reference

The CNAAX command line is a thin, predictable interface over the engine. Every
command either observes the host, inspects the rule data, or performs a
recorded transaction. There are no hidden modes and no network calls.

```text
cnaax <command> [flags] [positional arguments]
```

Flags use a small parser (single or double dash, `--flag=value` or
`--flag value`) and must appear **before** positional arguments:
`cnaax rollback --json <id>`, not `cnaax rollback <id> --json`. Extra
positional arguments are rejected with an error rather than ignored.

## Commands

| Command | Mutates host | Purpose |
|---------|--------------|---------|
| `cnaax detect` | No | Collect and print the system snapshot. |
| `cnaax audit` | No | Evaluate the selected rules and report every status. |
| `cnaax verify` | No | Identical to `audit`; intended for post-change verification. |
| `cnaax plan` | No | Build and print the remediation plan for `FAIL` and `WARN` results. |
| `cnaax apply` | Yes | Execute approved plan items inside a transaction. |
| `cnaax history` | No | List recorded transactions, oldest first. |
| `cnaax show <id>` | No | Print one transaction in detail. |
| `cnaax rollback <id>` | Yes | Restore a transaction's backups and remove files it created. |
| `cnaax rules list` | No | List loaded rules. |
| `cnaax rules validate` | No | Validate and load the rule tree. |
| `cnaax profile list` | No | List loaded profiles. |
| `cnaax profile validate` | No | Resolve every profile and verify all rule references. |
| `cnaax tui` | No | Open the interactive dashboard. |
| `cnaax version` | No | Print the version string. |
| `cnaax help` | No | Print usage. |

`version` and `help` do not create an application context; they work even
when state directories are unwritable. `rules` and `profile` default to the
`list` subcommand when no subcommand is given.

### Read-only workflow

```sh
cnaax detect
cnaax audit --profile standard --role web-server
cnaax plan --profile standard --role web-server --dry-run
```

`detect`, `audit`, `plan`, `history`, `show`, the list/validate commands, and
the TUI never modify host configuration. `plan --dry-run` and
`apply --dry-run` are also non-mutating; `apply --dry-run` acquires the lock
briefly but persists no transaction.

### Privileged workflow

```sh
sudo cnaax audit --profile strict --role generic-server
sudo cnaax plan --profile strict --yes --dry-run
sudo cnaax apply --profile strict --safe
sudo cnaax history
sudo cnaax show <transaction-id>
sudo cnaax rollback <transaction-id>
```

`apply` is the only command that creates transaction state. Run it with
sufficient privileges for the files and services it will touch. A run
performed as a normal user writes state under the user's XDG state directory
and will usually fail on system files; that is an expected permission error,
not a silent success.

## Flags

| Flag | Commands | Meaning |
|------|----------|---------|
| `--rules DIR` | all app commands | Rule directory. Defaults to `$CNAAX_RULES_DIR`, `./rules`, or the installed data directory. |
| `--profiles DIR` | all app commands | Profile directory. Same resolution pattern. |
| `--profile NAME` | audit, verify, plan, apply, tui | Profile to resolve. Default `standard`; `all` selects every loaded rule. |
| `--role ROLE` | audit, verify, plan, apply, tui | Server role. Default `generic-server`; validated against the seven known roles before evaluation. |
| `--json` | detect, audit, verify, plan, history, show, rules list, profile list | Machine-readable output. Never colored. |
| `--no-color` | every command | Disable ANSI styling for this run. |
| `--dry-run` | plan, apply | Print the plan without mutating. `plan` accepts it as an explicit preview label; `apply --dry-run` persists no transaction. |
| `--safe` | apply | Keep only plan items accepted by the central safety filter. |
| `--yes` | apply | Skip interactive confirmation for items that permit it. |
| `--exit-code` | audit, verify | Exit `1` when any result is `FAIL`. Default audit behavior remains exit `0`. |
| `--fail-on POLICY` | audit, verify | Exit `1` when a result matches `POLICY`. If both flags are supplied, `--fail-on` overrides `--exit-code`. |

`--json` is accepted by the parser for every command, but only the commands
listed above emit structured documents. `apply` and `rollback` render a
transaction summary; their results are available as JSON through `show` and
`history`.

### Safe mode

`--safe` is evaluated by `filterSafe` in the application layer. An item is
kept only when **all** of the following hold:

- it has at least one action;
- rule `change_risk` is `LOW`;
- check `lockout_risk` is `LOW` or unset;
- `confirmation_required` is false;
- `rollback_available` is true.

In the shipped catalog this selects `CNAAX-FS-001`, `CNAAX-FS-002`,
`CNAAX-SUDO-001`, `CNAAX-SSH-003`, and `CNAAX-SSH-004`. Rules with higher
change risk or lockout risk, and rules with no remediation, are excluded even
when they would otherwise be safe to skip. Safe mode is a conservative
filter, not a compliance statement.

## Exit codes

| Code | Meaning |
|------|---------|
| `0` | Success. An audit with `FAIL` findings still exits `0`; findings are output, not process errors. |
| `1` | Runtime or usage error: invalid role, unknown profile, unreadable data, unknown command, unknown subcommand, extra positional argument, invalid transaction ID, failed transaction, rollback failure. |
| `2` | Invocation error: no command, missing `<transaction-id>`, or a flag parse failure. |

The distinction matters for automation. By default, `0` means the requested
operation ran to completion. It does not mean the host passed. Parse
`summary.fail`, `summary.warn`, or the `results` array to decide posture.

### `--fail-on` policies

`--fail-on` is opt-in and applies to `audit` and `verify`. A matching result
changes the exit status to `1` after the report is printed; the report itself
is unchanged.

| Policy aliases | Exit `1` when any result is |
|----------------|-----------------------------|
| `fail`, `failure` | `FAIL` |
| `warn`, `warning` | `FAIL` or `WARN` |
| `error` | `FAIL`, `WARN`, or `ERROR` |
| `unsupported` | `FAIL`, `WARN`, `ERROR`, or `UNSUPPORTED` |
| `skipped`, `skip` | `FAIL`, `WARN`, `ERROR`, `UNSUPPORTED`, or `SKIPPED` |
| `not-applicable`, `not_applicable`, `na`, `any` | any status other than `PASS` |
| `info`, `low`, `medium`, `high`, `critical` | a `FAIL`/`WARN` whose severity is at least that rank |

Severity ranks are `INFO` < `LOW` < `MEDIUM` < `HIGH` < `CRITICAL`. A status
match is inclusive of higher-concern statuses as shown. Invalid policy values
and missing values fail during flag parsing with exit `2`. `--exit-code` is
equivalent to `--fail-on fail`; `--fail-on` wins if both are supplied.

## JSON output

All JSON is emitted with two-space indentation and a trailing newline.

| Command | Shape |
|---------|-------|
| `detect --json` | A single `SystemSnapshot`: `os`, `kernel`, `virtualization`, `systemd`, `package_manager`, `services`, `users`, `listening_ports`, `firewall`, `ssh`, `mac`, `filesystems`, `collected_at`. |
| `audit --json`, `verify --json` | A single `AuditReport`: `generated_at`, `system`, `profile`, `role`, `results[]`, `summary`, `coverage`, `categories[]`, `score`, `grade`. |
| `plan --json` | An array of `PlanItem`. |
| `history --json` | An array of `Transaction`. |
| `show --json` | One `Transaction`. |
| `rules list --json` | An array of `Rule`. |
| `profile list --json` | An object keyed by profile name. |

### Audit result fields

Each entry in `results` is a `CheckResult`:

| Field | Type | Notes |
|-------|------|-------|
| `rule_id` | string | Stable control identifier, for example `CNAAX-SSH-001`. |
| `category` | string | Rule category, mirrored from the rule. |
| `status` | enum | `PASS`, `FAIL`, `WARN`, `NOT_APPLICABLE`, `UNSUPPORTED`, `ERROR`, or `SKIPPED`. |
| `severity` | enum | `CRITICAL`, `HIGH`, `MEDIUM`, `LOW`, or `INFO`. |
| `change_risk` | enum | Risk of applying the remediation. |
| `lockout_risk` | enum | Risk of losing administrative access. |
| `current` | string | Observed value, when the handler can report one. |
| `expected` | string | Required value or condition. |
| `details` | string | Human-readable context from the check. |
| `error` | string | Check error, when applicable. |
| `remediation_available` | bool | Rule defines a remediation step. |
| `automatic_remediation` | bool | CNAAX can execute that remediation with a known handler. |
| `confirmation_required` | bool | The planned item will prompt unless `--yes` is set. |

`summary` contains per-status counters plus per-severity counters for
`FAIL`/`WARN` findings: `critical`, `high`, `medium`, `low`, `info`, `pass`,
`fail`, `warn`, `not_applicable`, `unsupported`, `error`, `skipped`.
`categories` groups the same counters by rule category, sorted by name.
`coverage` contains `total`, `evaluated`, `percent`, and per-status counters
(`pass`, `fail`, `warn`, `not_applicable`, `unsupported`, `error`, `skipped`).
`evaluated` counts only `PASS`, `FAIL`, and `WARN`; `percent` is integer
`evaluated * 100 / total`.

### Statuses and severities

| Status | Counts as evaluated | Meaning |
|--------|---------------------|---------|
| `PASS` | Yes | The control is satisfied. |
| `FAIL` | Yes | The control is violated. |
| `WARN` | Yes | Partial or conditional violation; penalty is halved. |
| `NOT_APPLICABLE` | No | Platform, role, or requirement excludes the control. |
| `UNSUPPORTED` | No | Required facility is unavailable or observation is impossible. |
| `ERROR` | No | The check itself failed. |
| `SKIPPED` | No | Evaluation was deliberately skipped. |

Severities are `INFO`, `LOW`, `MEDIUM`, `HIGH`, and `CRITICAL`, ranked in that
order. Severity drives `FAIL`/`WARN` score penalties and severity-based
`--fail-on` thresholds. A missing or unreadable facility stays visible as
`UNSUPPORTED`/`NOT_APPLICABLE` and is never converted into a pass.

### Transaction fields

A `Transaction` records `id`, `started_at`, `completed_at`, `profile`,
`role`, `system_fingerprint`, `dry_run`, `safe`, `status`, `items[]`,
`backups[]`, and `created_files[]`. Each item records `rule_id`,
`description`, `status`, `actions[]`, `backups[]`, `created_files[]`,
`verify_status`, and `error`. Each backup records the original path, backup
path, mode, UID, GID, SHA-256, and creation time.

## Score model

The audit score is a posture indicator over evaluated controls, not a
security guarantee:

| Severity | `FAIL` penalty | `WARN` penalty |
|----------|----------------|----------------|
| `CRITICAL` | 25 | 12 |
| `HIGH` | 10 | 5 |
| `MEDIUM` | 5 | 2 |
| `LOW` | 2 | 1 |
| `INFO` | 0 | 0 |

`score = max(0, 100 - total penalty)`. `PASS`, `NOT_APPLICABLE`,
`UNSUPPORTED`, `ERROR`, and `SKIPPED` contribute nothing. A host can score
100 while controls are `UNSUPPORTED`, so read the summary and `coverage`
alongside the score.

### Grade and coverage honesty

`grade` is computed from the score and `coverage` with one shared helper used
by human output, the TUI, and JSON:

| Score | Complete coverage (`evaluated == total`) | Partial/none evaluated |
|-------|------------------------------------------|-------------------------|
| 90–100 | `EXCELLENT` | `GOOD (PARTIAL)` |
| 80–89 | `GOOD` | `GOOD (PARTIAL)` |
| 60–79 | `FAIR` | `FAIR (PARTIAL)` |
| 40–59 | `AT RISK` | `AT RISK (PARTIAL)` |
| 0–39 | `CRITICAL` | `CRITICAL (PARTIAL)` |

If no rules were selected (`total == 0`), the grade is `NOT EVALUATED`. If
rules were selected but none were evaluated (`evaluated == 0`), the grade is
`NO EVALUATED CONTROLS`. A report with `NOT_APPLICABLE`, `UNSUPPORTED`,
`ERROR`, or `SKIPPED` results is partial coverage and can never display
`EXCELLENT`. The human view prints `coverage N% (evaluated/total evaluated)`
plus any non-evaluated status counts.

### Real sample audit output

The following is actual non-colored output from CNAAX 1.3.5 on a Fedora host
running as an unprivileged user. Findings depend on the host's configuration;
this sample is not a universal baseline. The ASCII banner is omitted for
brevity.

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

  ▌ Categories
  Filesystem        ██████████████████████████  2 pass
  Firewall          ██████████████████████████  1 pass
  Logging           ██████████████████████████  1 pass
  Network           ██████████████████████████  1 pass
  Services          ░░░░░░░░░░░░░░░░░░░░░░░░░░  1 fail
  SSH               ████████░░░░░░░░░░░░░░░░░░  2 fail  · 1 pass
  Sudo              ██████████████████████████  1 pass
  Users             ██████████████████████████  1 pass

  ▌ Findings  (3)

  ╭─ [FAIL] [MEDIUM] CNAAX-SVC-001 ──────────────────────────────────────────╮
  │ ● clamav-freshclam.service loaded failed failed ClamAV virus database u… │
  │ Current    failed units present                                          │
  │ Expected   no failed systemd units                                       │
  │                                                                          │
  │ change LOW   lockout LOW   remediation audit only                        │
  ╰──────────────────────────────────────────────────────────────────────────╯

  ╭─ [FAIL] [HIGH] CNAAX-SSH-001 ────────────────────────────────────────────╮
  │ no non-empty authorized_keys file found for administrative user chi3f    │
  │ Current    PermitRootLogin=prohibit-password                             │
  │ Expected   PermitRootLogin=no                                            │
  │                                                                          │
  │ change MEDIUM   lockout HIGH   remediation available                     │
  ╰──────────────────────────────────────────────────────────────────────────╯

  ╭─ [FAIL] [MEDIUM] CNAAX-SSH-004 ──────────────────────────────────────────╮
  │ Current    MaxAuthTries=6                                                │
  │ Expected   MaxAuthTries=4                                                │
  │                                                                          │
  │ change LOW   lockout LOW   remediation available                         │
  ╰──────────────────────────────────────────────────────────────────────────╯

  This score is an indicator of evaluated controls only.
  It is not proof that the system is secure.
```

## Interactive dashboard

`cnaax tui` opens a full-screen, keyboard-driven view over the same engine
calls as the CLI. It is strictly read-only: no apply or rollback action, no
privilege escalation, and no state mutation.

| Key | Action |
|-----|--------|
| `Tab` / `Shift-Tab`, `←` / `→` | Next / previous view. |
| `a` `d` `p` `b` `t` | Jump to dashboard, findings, plan, rules, history. |
| `↑` `↓`, `k` `j` | Move the cursor. |
| `PgUp` / `PgDn` | Move by one screen. |
| `Home` / `End`, `g` / `G` | First / last row. |
| `Enter` or `Space` | Expand or collapse the selected row. |
| `f` | Cycle the findings filter: ALL, FAIL, WARN, ERROR, N/A, UNSUPPORTED. |
| `r` | Recompute audit, plan, rules, and history caches. |
| `?` | Toggle help. |
| `q` twice, or `Esc` twice | Quit; the first press arms the quit. |
| `Ctrl-C` | Quit immediately. |

The layout adapts to the terminal. Below 46 × 10 cells the TUI shows a resize
notice instead of a cramped frame. Styling follows the same color rules as
the rest of the CLI.

## Color control

Human-readable output is styled only when writing to a terminal. Color is
disabled automatically for non-interactive output, `TERM=dumb`, and when any
of these apply:

- `NO_COLOR` is set to any non-empty value (the de-facto standard);
- `CNAAX_NO_COLOR` is truthy;
- `CLICOLOR=0`.

Color can be forced with `CNAAX_COLOR` or `CLICOLOR_FORCE` set to a truthy
value (`1`, `on`, `yes`, `true`). `--no-color` disables styling per
invocation. JSON output is never colored, regardless of environment.

## Directory resolution

Rules and profiles are resolved in this order:

1. `--rules` / `--profiles` flags.
2. `CNAAX_RULES_DIR` / `CNAAX_PROFILES_DIR`.
3. `./rules` and `./profiles` in the current directory, for repository use.
4. Installed data:
   - as root, always `/usr/share/cnaax`;
   - as non-root, a populated `$XDG_DATA_HOME/cnaax` (default
     `~/.local/share/cnaax`) first, then `/usr/share/cnaax` when a native
     package or root install provides it, otherwise the per-user path.

Transaction state is always separate: `/var/lib/cnaax` for root and
`$XDG_STATE_HOME/cnaax` (default `~/.local/state/cnaax`; an empty value is
ignored) otherwise. The two histories intentionally never mix, and native
package removal preserves `/var/lib/cnaax` for rollback.

## Privileged fidelity

Some checks need root to observe the host accurately: the main SSH
configuration, CNI directories, firewall state, and several system files.
Without privileges the engine falls back to documented sshd defaults and
reports the limitation in `details` rather than claiming a pass. Run audits
with `sudo` when the result will be used for a decision.

## See also

- [Install & Build](Install-and-Build.md) — directories, upgrades, removal
- [Rules & Handlers](Rules-and-Handlers.md) — the rule language
- [Profiles](Profiles.md) — profile inheritance and resolution
- [Server Roles](Server-Roles.md) — role constraints
- [Safety Model](Safety-Model.md) — the safe-mode boundary
- [Transactions & Rollback](Transactions-and-Rollback.md) — transaction records and recovery
- [Troubleshooting](Troubleshooting.md) — common runtime errors
- [Roadmap](Roadmap.md) — prioritized future coverage
