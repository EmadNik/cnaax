# Transactions & Rollback

Every mutation CNAAX performs belongs to a transaction. A transaction is a
JSON record of what was planned, what was backed up, what executed, what was
verified, and what happened when something failed. It is the audit trail that
makes `apply` reviewable after the fact.

## Transaction lifecycle

```text
PENDING
  │
  ├─ all items pass ─────────────────────────▶ COMPLETED
  │
  ├─ item action/verify fails, restore ok ──▶ item ROLLBACK_COMPLETED
  │                                            (run continues)
  │
  └─ item fails and restore fails ──────────▶ FAILED
                                               (run stops)
```

`COMPLETED` means every item either passed verification or was cleanly rolled
back. It does not mean every control was fixed; inspect each item's status.
`FAILED` means at least one item ended in `ERROR`, `FAILED`, or
`ROLLBACK_FAILED` and the run stopped.

Transaction statuses: `PENDING`, `COMPLETED`, `FAILED`,
`ROLLBACK_COMPLETED`, `ROLLBACK_FAILED`. Item statuses use the same
vocabulary plus `PASS`, `UNSUPPORTED`, and others from the audit model.

## Identity and storage

Transaction IDs are generated from UTC time, the process ID, and six random
hexadecimal characters:

```text
20261208T164233Z-48121-9f3c07
```

They are filesystem-safe and sort chronologically. The engine accepts only
IDs matching `[A-Za-z0-9._-]{1,128}` with no `..`, which prevents path
traversal through `show` and `rollback`.

State lives under:

| Install | State directory |
|---------|-----------------|
| System (root) | `/var/lib/cnaax` |
| Per-user | `$XDG_STATE_HOME/cnaax` or `~/.local/state/cnaax` |

Each transaction is stored as:

```text
<state>/transactions/<id>.json       record
<state>/transactions/<id>/backups/   copied files
```

The JSON record is written after every item, not only at the end. A crash or
power loss therefore leaves a readable record of what had been attempted up
to that point. Backups stay on disk until the state directory is removed.

## What a transaction records

| Field | Meaning |
|-------|---------|
| `id` | Generated identifier. |
| `started_at`, `completed_at` | UTC timestamps. |
| `profile`, `role` | Selection used for the run. |
| `system_fingerprint` | OS ID, version, kernel release, and hostname. |
| `dry_run` | Always false for persisted apply transactions. |
| `safe` | Whether safe mode filtered the plan. |
| `status` | Transaction status. |
| `items[]` | Per-rule results, actions, backups, verification, and errors. |
| `backups[]` | Every backed-up file with metadata. |
| `created_files[]` | Files that did not exist before the transaction. |

Each backup entry contains `id`, `original_path`, `backup_path`, `mode`,
`uid`, `gid`, `sha256`, and `created_at`. The digest is recorded when the
backup is taken; it documents the content that was copied.

## Applying

1. The plan is rebuilt from a fresh audit of the selected rules.
2. Safe mode filters it when `--safe` is set.
3. Items that require confirmation are prompted; declined items are skipped.
4. For each retained item, every target path is inspected:
   - existing files are copied into the transaction backup directory with
     content, mode, UID, GID, and SHA-256;
   - missing paths are recorded as created files.
5. Typed actions execute in order.
6. The rule's check is re-run against a fresh observation.
7. On success the item is `PASS`; on failure the backups are restored, the
   created files are removed, and the item becomes `ROLLBACK_COMPLETED` or
   `ROLLBACK_FAILED`.
8. The record is saved. The run stops only on `ERROR`, `FAILED`, or
   `ROLLBACK_FAILED`.

`apply --dry-run` prints the plan and persists nothing. `plan` never creates
a transaction directory.

## Inspecting

```sh
cnaax history
cnaax history --json
cnaax show <transaction-id>
cnaax show --json <transaction-id>
```

`history` lists records in ID order, oldest first. `--json` returns the full
array of transactions; `show` returns one. The human view summarizes status,
profile, role, item counts, backups, and verification outcomes.

`show` does not require root when the state directory is readable. On a
system install, the directory is mode `0700`, so read access normally
requires root as well.

## Rolling back

```sh
sudo cnaax rollback <transaction-id>
```

Rollback performs these steps in order:

1. Load and validate the transaction record.
2. Acquire the same lock used by `apply`.
3. Restore every backup in reverse transaction order, writing content, mode,
   UID, and GID atomically.
4. Remove created files in reverse order. Non-regular files are refused.
5. If any SSH path was restored or removed, validate the SSH configuration
   and reload the service.
6. Set the transaction status to `ROLLBACK_COMPLETED` and save it.

If a restore or removal fails, the status becomes `ROLLBACK_FAILED`, the
error is returned, and the command exits non-zero. Partial restoration is
possible; the record preserves which backups were already restored because
the loop stops at the failing entry.

Rollback is explicit and does not consult the current state. Restoring an old
transaction after someone else has edited the same file overwrites those
later edits with the backed-up content. Treat rollback as a deliberate
recovery action, not an undo button that is always safe.

## Recovery after a crash

The state directory is the recovery source:

- A leftover `cnaax.lock` whose PID is dead is detected and recovered
  automatically on the next privileged run.
- A transaction JSON that exists but has no `completed_at` indicates an
  interrupted run. `show` displays its last persisted state.
- Backups for that transaction remain under
  `transactions/<id>/backups/` and can be restored with `rollback <id>`, even
  if the process died mid-item.
- If the JSON itself is unreadable, `history` skips that record. The backup
  directory is still on disk; recovery becomes a manual filesystem operation.

There is no background daemon and no automatic repair. Recovery is an
operator action, using the evidence the engine recorded.

## Retention and removal

Transactions are never pruned automatically. They accumulate until the state
directory is removed:

```sh
sudo make uninstall-purge          # confirmation required
sudo ./scripts/uninstall.sh --purge --yes
```

Removing state deletes the rollback capability for every transaction. Export
the JSON records first if they are needed as evidence. Overwriting or
deleting a transaction directory makes its rollback impossible; CNAAX does not
attempt to reconstruct backups from the current host.

## Design limits

- A transaction is a sequence of independent items, not an atomic
  all-or-nothing unit. Completed items remain applied when a later item fails
  and is rolled back.
- Backups cover regular files that the engine writes. They do not snapshot
  directories, databases, or service state.
- Verification re-runs the check handler. A handler that cannot observe the
  post-change state reports `UNSUPPORTED`, and the item is treated as failed
  for verification purposes.
- Rollback restores what was recorded. It cannot restore a file that was
  changed by another process between backup and restore.
- The engine keeps no remote copy. State protection is the host's filesystem
  and permissions.

## See also

- [Safety Model](Safety-Model.md) — filtering, confirmation, and lockout risk
- [Rules & Handlers](Rules-and-Handlers.md) — the actions being recorded
- [CLI Reference](CLI-Reference.md) — `apply`, `history`, `show`, `rollback`
- [Troubleshooting](Troubleshooting.md) — lock and rollback errors
