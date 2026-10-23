# Troubleshooting

## "unknown server role …"

Roles are validated strictly on purpose (a typo must not silently drop
role-constrained rules from an audit). Pick one of the roles printed in the
error; see [Server Roles](Server-Roles.md).

## "cannot read /etc/ssh/sshd_config to verify SSH drop-in support (run as root)"

The SSH plan cannot confirm that the drop-in directory is included, so it
refuses to act rather than guessing. Re-run with `sudo`. Unprivileged audits
are still valid; they fall back to sshd built-in defaults and say so.

## "CNAAX is already performing a privileged transaction"

Another live CNAAX process holds the lock. If no process is running (a crash
left the lock), CNAAX recovers it automatically on the next `apply`/`rollback`.

## "unknown profile 'X'" / "profile references unknown rule 'Y'"

Data integrity errors, not runtime luck: the referenced profile or rule ID
does not exist. Check for typos; `cnaax rules list` and
`cnaax profile list` show what is actually loaded.

## SSH-001 shows PermitRootLogin=prohibit-password as FAIL

On most distributions the default (unconfigured) value of `PermitRootLogin`
is `prohibit-password`. The strict expectation `no` is not met until it is
explicitly set — that is the finding when nothing is configured.

## Findings change when using sudo

Some checks depend on privilege: reading `sshd_config`, certain firewall
state, or complete `/etc/shadow` metadata. Run audits under `sudo` for the
complete picture; differences are reported as default fallbacks and
limitations, never silently.

## A transaction failed and other items were not applied

Fail-closed behavior: the first hard item failure aborts the run so a
half-hardened state cannot accumulate unnoticed. Items already applied were
verified (or rolled back). Inspect with `cnaax show <id>` and re-run.

## Rollback left my config in place

Rollback reflects what CNAAX recorded. Files created by a transaction are
removed (regular files only). If a third party modified the same files after
the transaction, recovering CNAAX's backups restores the pre-CNAAX state by
definition — that is the recorded baseline, which is exactly what rollback
promises.

## The security score went down slightly after an audit

Scores only reflect evaluated controls and findings; `WARN` halves the
severity penalty, `UNSUPPORTED`/`NOT_APPLICABLE` contribute nothing. It is
an indicator, not a verdict.

## Frozen data directories

Rules/profiles are resolved as `--flags` → env vars (`CNAAX_RULES_DIR` /
`CNAAX_PROFILES_DIR`) → `./rules` & `./profiles` in CWD → installed
locations (`/usr/share/cnaax` for root, `~/.local/share/cnaax` else). Running
from a repository checkout silently prefers the checkout — that is a dev
convenience, not a bug.
