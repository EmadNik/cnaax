# Safety Model

CNAAX changes privileged system state, so its own behavior is part of the
security model. This page describes the boundaries the engine enforces: what
it will not do, how safe mode decides, how lockout risk is assessed, and how
concurrent runs are serialized.

## Operating principles

- **Observation before mutation.** Audits and plans are read-only. Only
  `apply` and `rollback` mutate the host, and both are transactional.
- **Typed actions only.** Rules cannot supply shell fragments. The engine
  executes three remediation handlers with explicit parameters.
- **Validate at load.** Malformed rules, unknown handlers, missing profiles,
  and dangling references fail before any host inspection.
- **Back up before writing.** Every existing target is copied with its mode,
  ownership, and SHA-256 before a mutation.
- **Verify after writing.** A change is successful only when the rule's check
  passes against a fresh observation.
- **Roll back immediately.** A failed action or verification restores the
  item's backups and removes files it created.
- **Fail explicitly.** Unknown roles, unreadable data, stale locks, and
  unsupported facilities produce errors, not silent passes.

## What CNAAX refuses to do automatically

- delete user accounts;
- remove packages;
- flush firewall rules or replace a firewall backend;
- recurse across the filesystem;
- disable unknown services;
- rewrite entire configuration directories;
- execute arbitrary commands from rule data.

These are product boundaries, not missing flags. Implementing them would turn
an auditable hardening engine into an unbounded remote shell.

## Safe mode (`apply --safe`)

Safe mode is a single centralized filter applied to the plan before
confirmation and execution. An item is retained only when **all** of the
following are true:

1. it has at least one planned action;
2. the rule's `change_risk` is `LOW`;
3. the check's lockout risk is `LOW` or unset;
4. `confirmation_required` is false;
5. rollback is available for the item.

| Rule | Change risk | Lockout risk | Confirmation | Retained by `--safe`? |
|------|-------------|--------------|--------------|-----------------------|
| `FS-001`, `FS-002`, `SUDO-001` | LOW | LOW | No | Yes |
| `SSH-003`, `SSH-004` | LOW | LOW | No | Yes |
| `NET-001` | MEDIUM | LOW | Yes | No |
| `SSH-001` | MEDIUM | MEDIUM | Yes | No |
| `SSH-002` | HIGH | HIGH | Yes | No |

The filter is authoritative. Safe mode does not print a per-item explanation
for excluded controls; run `cnaax plan` first to see the complete set, then
run `apply --safe` and inspect the resulting transaction for what actually
executed. Audit-only rules are always excluded because they have no actions.

Safe mode is a conservative default, not a compliance claim and not a
substitute for reading the plan.

## Confirmation

`apply` prompts for every item whose `confirmation_required` flag is set.
The prompt shows the rule ID and name, severities and risks, rollback
availability, and accumulated warnings. Answering no skips that item and
continues with the rest; the transaction records only applied items.

`--yes` assumes consent for all confirmable items in the plan. It does not
widen safe mode: `--safe --yes` still applies only the safe subset. Use
`--yes` only for reviewed, non-interactive runs.

## Lockout protection

For SSH changes that can remove administrative access, the check handler
assesses whether the invoking administrator retains a usable key:

- the account is taken from `SUDO_USER`, falling back to `USER`;
- if the account is root or unknown, no escalation is made;
- if the account's home directory cannot be determined, lockout risk is
  raised to `MEDIUM`;
- if `~/.ssh/authorized_keys` is missing or empty, lockout risk is raised to
  `HIGH`.

| Situation | Assessed risk |
|-----------|---------------|
| Invoking user is root or unset | LOW |
| Home directory unknown | MEDIUM |
| No non-empty `authorized_keys` | HIGH |

Lockout-relevant directives are `PasswordAuthentication no`,
`PermitRootLogin no`, `AllowUsers`, and `AllowGroups`. An elevated assessment
sets `ConfirmationRequired` and records the reason in the result details.

These heuristics reduce the chance of a mistake. They cannot prove that the
SSH daemon will accept your key after the change. Keep an out-of-band console
or provider rescue path before touching SSH authentication.

## The restriction rule

Permission remediation never widens access. For checks using
`compare: restrictive`, the applied mode is the bitwise intersection of the
current and advertised modes:

```text
applied = current & advertised
```

A `0000` `/etc/shadow` remains `0000` rather than being “corrected” to
`0640`. Ownership changes to root are applied because they tighten control
rather than broaden it. The check's comparison and the remediation's
restriction flag come from the same rule, so a future rule cannot silently
loosen this behavior without changing its check semantics.

## Concurrency control

`apply` and `rollback` serialize through a lock file in the state directory:

```text
apply ──▶ acquire cnaax.lock ──▶ plan / confirm / mutate ──▶ release
                 │
                 ├── live owner: error
                 └── dead owner: recover and retry
```

The lock is created with `O_CREATE|O_EXCL`, mode `0600`, and contains the
owner's PID. If the file exists but its PID no longer responds to signal 0,
the lock is removed and acquisition retried, up to three attempts. A lock
owned by a live process, including a process owned by another user, produces
`CNAAX is already performing a privileged transaction`.

An unparseable lock is treated as live. Removing an ambiguous lock is riskier
than refusing to run.

## Backup and permission hygiene

- Transaction state is created under the state directory: `/var/lib/cnaax`
  for root, `~/.local/state/cnaax` otherwise.
- Privileged installs create the state directory and transaction directory
  with mode `0700`.
- Backup files are written with mode `0600` inside the transaction directory.
- Each backup records original content, mode, UID, GID, SHA-256, and creation
  time. Restore rewrites content, mode, and ownership atomically.
- Configuration writes use a temporary file in the target directory followed
  by `rename`, so a reader never observes a partial file.
- Created files are recorded so rollback can remove them; non-regular files
  are never deleted by rollback.

## Failure semantics

Apply stops the transaction when an item ends in `ERROR`, `FAILED`, or
`ROLLBACK_FAILED`. An item whose action or verification fails but whose
rollback succeeds ends in `ROLLBACK_COMPLETED`; the host is back at its
pre-item state and the engine continues with the next independent item. The
final transaction status is `COMPLETED` when every item either passed or was
cleanly rolled back, and `FAILED` when any item could not be restored or
completed.

This is fail-closed at the item level: a mutation is never left half-applied
without a recorded rollback result. It is not all-or-nothing across the whole
plan; already completed items remain applied. Use `rollback <id>` to restore
the entire transaction when that is the desired outcome.

## Reporting honesty

- Findings are statuses, not prose: `PASS`, `FAIL`, `WARN`,
  `NOT_APPLICABLE`, `UNSUPPORTED`, `ERROR`, `SKIPPED`.
- `NOT_APPLICABLE` and `UNSUPPORTED` are visible and explained, never
  converted into passes.
- The score reflects evaluated controls only and cannot exceed the evidence.
- An audit never mutates the host.
- Transaction records distinguish applied, verified, rolled back, and failed
  states.

## Trust boundary

CNAAX assumes a trusted local operator on a Linux host of unknown posture. It
defends against accidental lockout, partial writes, stale locks,
unverifiable changes, and dishonest reporting. It does not defend against a
malicious root user, a compromised build toolchain, a tampered binary, or an
operator who edits rule files to remove controls. Those are outside its trust
boundary.

CNAAX is not a remote management system, an endpoint agent, an intrusion
detection system, or a compliance certification. It evaluates the controls it
is given, on the host where it runs, and records what it changed.

## See also

- [Transactions & Rollback](Transactions-and-Rollback.md) — records and recovery
- [Rules & Handlers](Rules-and-Handlers.md) — risk metadata and handlers
- [CLI Reference](CLI-Reference.md) — `--safe`, `--yes`, `--dry-run`
- [Troubleshooting](Troubleshooting.md) — lock and permission errors
