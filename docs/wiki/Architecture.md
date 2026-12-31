# Architecture

CNAAX is a layered security engine. Higher layers interpret intent and
present results; they do not decide whether a change is safe. The engine owns
the rule lifecycle from observation through rollback, and every privileged
mutation passes through it.

CNAAX is a coined project name, not an acronym; it has no required expansion.

## Layered design

```text
CLI (src/main.rs)            parse input, dispatch commands, print results
 ↓
Application (src/app.rs)     load data, select rules, confirm, lock, report
 ↓
Engine (src/engine.rs)       evaluate, plan, back up, apply, verify, roll back
 ↓
System abstraction           src/fsutil.rs, src/run.rs, src/sysinfo.rs
 ↓
Linux                        files, sysctl, systemd, sshd
```

> **Design rule:** the command line never decides whether a change is safe.
> It asks the engine for a plan and prints it. Safety policy lives in one
> place.

This separation is deliberate. A security tool that embeds policy in its
output layer eventually develops inconsistent policy. CNAAX keeps evaluation,
risk classification, safe-mode filtering, confirmation, and rollback in the
same crate so they can be reviewed together.

## Core modules

CNAAX is a single Rust crate built with Cargo.

| Module | Responsibility |
|--------|----------------|
| `src/main.rs` | Entrypoint, flag parsing, command dispatch, usage text, default directory resolution. |
| `src/app.rs` | Orchestration: data loading, profile selection, safety filter, confirmations, locking, report assembly, exit-code decisions, terminal output. |
| `src/engine.rs` | Rule evaluation, applicability checks, planning, backups, typed actions, verification, rollback, transaction persistence. |
| `src/model.rs` | Shared types and canonical enumerations for rules, profiles, snapshots, results, coverage, plans, and transactions. |
| `src/rules.rs` | Recursive YAML rule loading and validation. |
| `src/policy.rs` | Profile loading and cycle-safe inheritance resolution. |
| `src/sysinfo.rs` | System discovery: OS, kernel, systemd, package manager, services, users, ports, firewall, SSH, SELinux/AppArmor, filesystems. |
| `src/fsutil.rs` | Filesystem abstraction with atomic writes (`tempfile` + `rename`) and explicit mode preservation. |
| `src/run.rs` | Command execution interface with timeouts; a fake runner is used in tests. |
| `src/ui/` | Terminal theming and human-readable rendering. |
| `src/tui/` | Read-only interactive dashboard. |
| `src/version.rs` | Single source of truth for the version string. |
| `src/util.rs` | Small shared helpers. |

## Evaluation pipeline

For each selected rule, the engine evaluates in a fixed order. The order
matters: a rule that does not apply to the platform should not produce a
security finding, and a rule excluded by role should not be remediated.

1. **Platform support.** `supported_platforms` is matched against
   `os-release` `ID` and `ID_LIKE`. No match produces `UNSUPPORTED`.
2. **Role applicability.** `role_constraints.allowed` and `.excluded` are
   matched against the selected server role. A mismatch produces
   `NOT_APPLICABLE`.
3. **Requirements.** Entries in `requires` are checked against the system
   snapshot. Unmet requirements produce `NOT_APPLICABLE`.
4. **Check handler.** The rule's `check.handler` observes the system and
   returns a status with current and expected values.

The resulting status vocabulary is shared by the CLI, the TUI, and JSON:

| Status | Meaning |
|--------|---------|
| `PASS` | The observed state satisfies the control. |
| `FAIL` | The observed state violates the control. |
| `WARN` | A partial or conditional violation that warrants review. |
| `NOT_APPLICABLE` | The role, platform, or a requirement excludes the control. |
| `UNSUPPORTED` | A required facility is unavailable or the observation cannot be made. |
| `ERROR` | The check itself failed, for example because data was unreadable. |
| `SKIPPED` | Evaluation was deliberately not performed. |

No status is silently converted into a pass. A `NOT_APPLICABLE` control is
visible in the report with a reason, and it contributes no score penalty.

## Coverage and rating

The numeric score and evaluation coverage are separate facts. `PASS`, `FAIL`,
and `WARN` count as evaluated controls; `NOT_APPLICABLE`, `UNSUPPORTED`,
`ERROR`, and `SKIPPED` are reported in coverage but do not count as failed
evaluations.

`AuditReport` carries a serialized `coverage` object (`total`, `evaluated`,
`percent`, and per-status counts) and a `grade` string. Human output, TUI, and
JSON all derive the grade from the same shared helper. A partial-coverage
result is labelled with `(PARTIAL)`: for example, a high score with only half
the selected controls evaluated reports `GOOD (PARTIAL)`, never `EXCELLENT`.
If no controls were evaluated, the grade is `NO EVALUATED CONTROLS`, not a
falsely confident rating.

## Planning pipeline

`plan` and `apply` evaluate the selected rules and retain only `FAIL` and
`WARN` results. For each retained result the engine builds a `PlanItem`
containing:

- typed actions with explicit parameters;
- affected files and services;
- backup and rollback availability;
- confirmation requirements and warnings;
- severity, change risk, lockout risk, and impact metadata from the rule.

The plan is data, not a shell script. `plan` prints the items. `apply`
performs safe-mode filtering and confirmation, then executes approved items
inside a transaction. Safe mode is applied in the same ordering as the real
apply, so `apply --safe --dry-run` previews exactly what `apply --safe` would
consider.

## Apply pipeline

1. A lock is acquired in the state directory (`cnaax.lock`, `O_EXCL`, mode
   `0600`, containing the PID). A lock held by a dead process is recovered.
2. The plan is rebuilt and, with `--safe`, reduced to items accepted by the
   central safety filter.
3. For each item, every existing target file is backed up with content, mode,
   uid, gid, and SHA-256. Paths that do not exist yet are recorded as created.
4. Typed actions execute. On action failure the item's backups are restored
   and created files are removed immediately.
5. The rule's check handler runs again as verification. A failed verification
   triggers the same item-level rollback.
6. The transaction JSON is saved after every item. A crash leaves a readable
   record and usable backups.
7. An item that cannot be applied or verified is rolled back immediately. A
   cleanly restored item is recorded as `ROLLBACK_COMPLETED` and the run
   continues; `ERROR`, `FAILED`, or `ROLLBACK_FAILED` stops the run and marks
   the transaction `FAILED`.

`apply --dry-run` builds and prints the plan without creating transaction
state.

## Data flow

```text
rules/*.yaml ─────────────┐
profiles/*.yaml ──────────┼──▶ validation ──▶ selected rules
system snapshot ──────────┘                         │
                                                   ▼
                                        evaluation (statuses)
                                                   │
                                      FAIL / WARN ──▶ plan items
                                                   │
                                  safety filter + confirmations
                                                   │
                                                   ▼
                                transaction: backup → apply → verify
                                                   │
                                                   ▼
                                          history / rollback
```

## Design constraints

- **No shell interpolation.** Handlers call executables with explicit
  argument slices; rules cannot inject shell syntax.
- **Atomic writes.** File mutations use a temporary file in the target
  directory followed by `rename`, so readers never observe a partial write.
- **Explicit modes.** Atomic writes and backups apply their intended modes
  explicitly rather than depending on the process umask.
- **Backup before mutation.** Existing files are copied before any action,
  and their metadata is recorded.
- **Verification after mutation.** A change is not considered successful
  until the rule's check passes.
- **Immediate rollback on failure.** An item that fails to apply or verify is
  restored before the engine continues or aborts.
- **Validation at load time.** Malformed rules are rejected instead of being
  partially interpreted.
- **Explicit failure.** Missing profiles, unknown rule references, unknown
  roles, unreadable data, and unsupported handlers produce errors, not
  silent defaults.

## Trust boundary and limitations

CNAAX assumes a trusted local operator on a Linux host of unknown posture. It
is designed to reduce accidental lockout, partial writes, stale locks,
unverifiable changes, and dishonest reporting. It does not protect against a
malicious root user, a compromised build toolchain, or an operator who edits
rule files to remove controls. Those are outside its trust boundary.

CNAAX is not a remote management system, an endpoint agent, an intrusion
detection system, or a compliance certification. It evaluates the controls it
is given, on the host where it runs. Its catalog is intentionally small:
twelve controls in 1.3.5, focused on permissions, SSH, systemd, forwarding, and
firewall detection. It is not a full CIS/STIG benchmark, does not mutate
firewall or package state, and audits rather than enforces every available
security setting. Unprivileged runs have reduced observation fidelity and say
so in the result details. See [Roadmap](Roadmap.md) for prioritized coverage
that may follow in later releases.

## See also

- [Rules & Handlers](Rules-and-Handlers.md) — the rule language and handler behavior
- [Safety Model](Safety-Model.md) — the decisions the engine will not make
- [Transactions & Rollback](Transactions-and-Rollback.md) — mutation records and recovery
- [CLI Reference](CLI-Reference.md) — commands, flags, and output shapes
- [Roadmap](Roadmap.md) — prioritized future coverage
