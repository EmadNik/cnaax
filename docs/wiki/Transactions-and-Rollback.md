<p align="center">
  <a href="index.html">
    <img src="assets/cnaax-logo.png" alt="CNAAX — Security Audit &amp; Hardening" width="420">
  </a>
</p>

<p align="center">
  <strong>CNAAX Wiki</strong> ·
  <a href="index.html">Home</a> ·
  <a href="fa/Transactions-and-Rollback.md" lang="fa" dir="rtl">فارسی</a>
</p>

---

# Transactions & Rollback

## Lifecycle

```text
apply --safe
      │
      ├── cnaax.lock acquired (stale locks recovered)
      │
      ├── plan built (profile + role + system snapshot)
      │           │
      │           ├── --dry-run → printed, no state written
      │           ├── --safe → centralized safety filter
      │           └── interactive confirmations (skipped with --yes)
      │
      ├── transaction created: state dir + transactions/<ID>/backups/
      │
      ├── per item:  backup → apply → verify → (auto-)rollback on failure
      │              [transaction JSON saved after every item]
      │
      └── status: COMPLETED | FAILED (first hard failure stops the run)
```

Transaction IDs are `YYYYmmddThhmmssZ-<pid>-<random-hex>` and are generated
collision-safe. IDs are validated by `show`/`rollback` — path tricks are
refused.

## Statuses

| Status | Meaning |
|--------|---------|
| `PENDING` | transaction/item started |
| `COMPLETED` | all items applied and verified |
| `FAILED` | an item errored hard; transaction aborted (fail-closed) |
| `ROLLBACK_COMPLETED` | the item/transaction was undone |
| `ROLLBACK_FAILED` | undo failed — reported, never hidden |
| `SKIPPED` | dry-run marker |
| `PASS` | item applied and its check now passes |
| `UNSUPPORTED`/`ERROR` | no available action / execution error |

## Backups

For every **existing** file that an item will touch, a backup is taken in
`<state>/transactions/<ID>/backups/` storing:

- the original content
- mode, uid, gid
- SHA-256 of the content

Files that did **not** exist before the transaction are recorded as
created; rollback removes them again (never directories, only regular
files). This holds for the SSH drop-in `/etc/ssh/sshd_config.d/00-cnaax.conf`
and `/etc/sysctl.d/99-cnaax-*.conf` alike.

```text
<state>/transactions/<ID>/
├── transaction.json          # incrementally saved
└── backups/
    ├── etc/ssh/sshd_config.d/00-cnaax.conf
    └── etc/sysctl.d/99-cnaax-net.ipv4.ip_forward.conf
```

## Verification

After applying an item, the engine re-runs the rule's **check** handler. A
pass marks the item `PASS`; anything else triggers the item rollback
immediately (restore backups, remove created files, and for SSH actions:
`sshd -t` + service reload again).

The transaction JSON is saved incrementally, so a crash mid-run leaves a
readable record and usable backups.

## Rollback

```sh
sudo cnaax history
sudo cnaax show 20260101T101010Z-4321-0ab1c2
sudo cnaax rollback 20260101T101010Z-4321-0ab1c2
```

Rollback restores that transaction's backups in reverse order and removes
the files it had created. After restoration it re-validates the SSH config
and reloads `ssh`/`sshd` when `/etc/ssh/` was involved.

Guarantees and limits:

- rollback is transaction-scoped; it never reverts changes made outside
  CNAAX
- the state (directories) stay untouched; only CNAAX-recorded regular files
  are involved
- if any restore fails, the run stops there and the transaction is marked
  `ROLLBACK_FAILED`
- rollback does not restore deleted packages, users, or services — CNAAX
  never deletes those in the first place

## Crash safety

| Moment of crash | Result |
|-----------------|--------|
| Before the transaction directory exists | No state change. |
| After backup, before mutation | Backups exist; the item remains `PENDING`. Safe to inspect and roll back. |
| Mid-mutation | The item is `PENDING`/`FAILED`; backups are complete and rollback restores them. |
| After apply, before verify | Verification is re-run on rollback; the recorded backup is authoritative. |

## Operational checklist

1. `cnaax audit` and read the findings.
2. `cnaax plan --dry-run` and read every warning.
3. Start with `--safe` or a single low-risk item.
4. Verify with `cnaax audit` or `cnaax verify`.
5. Keep the transaction ID until you are satisfied.
6. Roll back with `cnaax rollback <id>` if anything regresses.

## See also

- [Safety Model](Safety-Model.md) — confirmations and safe mode
- [CLI Reference](CLI-Reference.md) — `history`, `show`, `rollback`
- [Troubleshooting](Troubleshooting.md) — failed transactions and locks
