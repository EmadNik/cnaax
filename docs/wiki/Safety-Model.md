<p align="center">
  <a href="index.html">
    <img src="assets/cnaax-logo.png" alt="CNAAX — Security Audit &amp; Hardening" width="420">
  </a>
</p>

<p align="center">
  <strong>CNAAX Wiki</strong> ·
  <a href="index.html">Home</a> ·
  <a href="fa/Safety-Model.md" lang="fa" dir="rtl">فارسی</a>
</p>

---

# Safety Model

CNAAX is a privileged tool; its own behavior is treated as a first-class
security concern. This page explains what the engine refuses to do, how safe
mode decides, how lockout risk is assessed, and how concurrent runs are
serialized.

## Principles

- least privilege where possible
- explicit privilege requirements
- no untrusted shell execution
- strict validation of rule data
- safe temporary files, atomic writes
- restricted backup permissions
- backup before mutation, verification after
- rollback on failure
- conservative, explicit failure behavior

## What CNAAX refuses to do automatically

- delete users
- delete packages
- flush firewall rules
- recursively modify the filesystem
- disable unknown services
- overwrite entire configuration directories

These are product boundaries, not missing flags. Implementing them would turn
an auditable engine into an unbounded remote shell.

## Safe mode (`apply --safe`)

The centralized safety policy keeps an item only when **all** hold:

1. at least one planned action exists,
2. `change_risk` is `LOW`,
3. lockout risk is `LOW` (or unset),
4. the item does not require confirmation,
5. rollback is available.

Everything else is left untouched and the plan output explains why. In 1.2
this means the file-permission remediations for `/etc/passwd`, `/etc/shadow`,
and `/etc/sudoers`, plus the two low-risk SSH directives (`SSH-003` empty
passwords and `SSH-004` `MaxAuthTries`) when they fail. `SSH-001` and
`SSH-002` require confirmation, so they are excluded from safe mode by
construction.

| Rule | Change risk | Lockout risk | Confirmation | In `--safe`? |
|------|-------------|--------------|--------------|--------------|
| FS-001, FS-002, SUDO-001 | LOW | LOW | no | yes |
| NET-001 | MEDIUM | LOW | yes | no |
| SSH-001 | MEDIUM | MEDIUM | yes | no |
| SSH-003, SSH-004 | LOW | LOW | no | yes* |
| SSH-002 | HIGH | HIGH | yes | no |

\* SSH-003/SSH-004 qualify because their rules declare `change_risk: LOW`,
`lockout_risk: LOW`, `requires_confirmation: false`, and a rollback handler.
The engine's filter is authoritative — inspect the plan for the exact
decision.

## Lockout protection

SSH changes that may remove administrative access assess lockout risk with
the following heuristics:

- the invoking administrative user (`SUDO_USER`, else `USER`)
- whether that user's home directory is known
- the presence of a **non-empty** `authorized_keys`

Outcomes that raise the risk cause `ConfirmationRequired` and a warning:

| Situation | Assessed risk |
|-----------|---------------|
| home directory unknown | MEDIUM |
| no non-empty authorized_keys | HIGH |

Lockout-relevant changes: `PasswordAuthentication no`, `PermitRootLogin no`,
and any `AllowUsers`/`AllowGroups` restriction.

Confirmation prompts print the rule, severities, risks, warnings, and the
affected files before asking `Apply this change? [y/N]:`. `--yes` (and only
`--yes`) assumes consent for permitted operations.

> Lockout heuristics reduce risk; they do not guarantee that you will retain
> access. Keep an out-of-band console before changing SSH authentication.

## Rule of restriction

Permission remediation only removes access. For `compare: restrictive`
rules the applied mode is `current & advertised`, so CNAAX never widens
permissions — a `0000` `/etc/shadow` stays `0000` instead of being adjusted
"up" to an advertised `0640`. Ownership corrections (`chown` to root) are
still applied because they tighten.

## Concurrency control

Privileged operations (`apply`, `rollback`) take a lock file in the state
directory (`cnaax.lock`, `O_EXCL`, mode 0600, holds the PID). A "CNAAX is
already performing a privileged transaction" error means a live run holds
it. Locks left by **dead** processes are detected (PID probe) and recovered
automatically.

```text
apply ──▶ acquire cnaax.lock ──▶ transaction ──▶ release
                 │
                 └── live owner? error; dead owner? recover
```

## Backup and permission hygiene

- Backups live under the state directory, which is created with mode `0700`
  for privileged installs.
- Every backed-up file records content, mode, uid, gid, and SHA-256.
- Writes use `tempfile + rename` so a partial write is never observed as the
  target file.
- Temporary staging files are named `.cnaax.tmp.*` and cleaned on uninstall.

## Reporting honesty

- Findings are statuses, not flavor text: `PASS`, `FAIL`, `WARN`,
  `NOT_APPLICABLE`, `UNSUPPORTED`, `ERROR`, `SKIPPED`.
- The security score is an indicator of evaluated controls only.
- Lockout heuristics are risk reduction, not a guarantee.
- An audit never mutates the host.
- A failed verification rolls the item back immediately instead of leaving a
  half-applied state.

## Threat model in one paragraph

CNAAX assumes a trusted local operator on a compromised-or-unknown Linux
host. It defends against accidental lockout, partial writes, stale locks,
unverifiable changes, and dishonest reporting. It does **not** defend against
a malicious root user, a compromised Go toolchain, or someone editing the
rule files — those are outside its trust boundary.

## See also

- [Transactions & Rollback](Transactions-and-Rollback.md) — how failure is undone
- [Rules & Handlers](Rules-and-Handlers.md) — risk metadata fields
- [CLI Reference](CLI-Reference.md) — `--safe`, `--yes`, `--dry-run`
