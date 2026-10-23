# Safety Model

CNAAX is a privileged tool; its own behavior is treated as a first-class
security concern.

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

## Safe mode (`apply --safe`)

The centralized safety policy keeps an item only when **all** hold:

1. at least one planned action exists,
2. `change_risk` is `LOW`,
3. lockout risk is `LOW` (or unset),
4. the item does not require confirmation,
5. rollback is available.

Everything else is left untouched and the plan output explains why. In 1.2
this means one file-permission remediation: rules for `/etc/passwd`,
`/etc/shadow`, and `/etc/sudoers`. All SSH remediations always require
confirmation, so they are excluded from safe mode by construction.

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

## Reporting honesty

- Findings are statuses, not flavor text: `PASS`, `FAIL`, `WARN`,
  `NOT_APPLICABLE`, `UNSUPPORTED`, `ERROR`, `SKIPPED`.
- The security score is an indicator of evaluated controls only.
- Lockout heuristics are risk reduction, not a guarantee.
