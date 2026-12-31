# Troubleshooting

Errors in CNAAX are intentionally specific: they name the rule, path, role,
or profile that failed. This page maps the common failures to causes and
actions. Start with the command that failed, then inspect the data it used.

## Diagnostic commands

```sh
cnaax version
cnaax detect
cnaax detect --json
cnaax rules validate
cnaax profile validate
cnaax audit --profile standard --role generic-server
cnaax plan --profile standard --dry-run
cnaax history
cnaax show <transaction-id>
```

`version` and `help` work without loading data or creating state. The
validation commands isolate rule and profile defects from host defects.

## Selection errors

### `unknown server role "..."`

The role is not one of the seven known roles. Roles are validated strictly so
a typo cannot silently turn role-constrained rules into `NOT_APPLICABLE`.
Use one of: `generic-server`, `web-server`, `database-server`,
`reverse-proxy`, `bastion`, `container-host`, `vpn-server`. See
[Server Roles](Server-Roles.md).

### `unknown profile "..."`

The profile name does not exist in the loaded profile directory, or the name
case does not match. Profile lookup is case-sensitive; `Standard` is not
`standard`. Run `cnaax profile list` to see what is actually loaded.

### `profile "..." references unknown rule "..."`

The profile selects a rule ID that is not in the loaded rule tree. This can
happen after removing or renaming a rule. Fix the profile or restore the
rule; `cnaax rules list` shows loaded IDs.

### `circular profile inheritance involving "..."`

Two or more profiles inherit each other. Inheritance must form a DAG. Break
the cycle in the YAML files.

### `duplicate rule ID "..."` or `duplicate profile name "..."`

Two files define the same identifier. The loader refuses the ambiguity.
Rename or remove one file.

### `rule ... uses unknown check handler ...`

The rule names a handler the engine does not implement. Typos and
catalog versions that expect a newer binary are the usual causes. Check the
handler list in [Rules & Handlers](Rules-and-Handlers.md) and the installed
binary version.

## Audit findings

### `SSH-001` reports `PermitRootLogin=prohibit-password` as `FAIL`

The control requires `no`, not OpenSSH's default `prohibit-password`. An
unconfigured host therefore fails. This is the intended finding, not a parser
bug.

### `MaxAuthTries` fails on a default host

OpenSSH defaults to `6`; `CNAAX-SSH-004` requires the value to be at most `4`.
The check uses `compare: lte`, so `4` or lower passes.

### Results change between `sudo` and a normal user

Some observations require root: the main SSH configuration, firewall state,
and parts of the filesystem metadata. Unprivileged runs fall back to
documented defaults and report the limitation. Run audits with `sudo` when
the result will be used for a decision.

### `UNSUPPORTED` instead of `FAIL`

`UNSUPPORTED` means the engine could not make the observation: a missing
systemd, an unreadable file, an unavailable sysctl key, or an unknown
platform. It is not a pass. Read `details` and `error` in the result.

### `NOT_APPLICABLE` for a rule I expected

Three gates can exclude a rule, in order: unsupported platform, role
constraint, or a missing requirement (`openssh-server`, `systemd`). The
`details` string states which one applied.

### The score dropped after a configuration change

Findings affect the score; `WARN` halves the severity penalty and
`UNSUPPORTED`/`NOT_APPLICABLE` contribute nothing. Re-read the per-status
counts rather than comparing raw scores from different profiles or roles.

## Apply and rollback errors

### `CNAAX is already performing a privileged transaction`

A live process holds `cnaax.lock` in the state directory. Wait for it to
finish. If the process is gone, CNAAX detects the dead PID and recovers the
lock automatically; if it cannot remove the file, remove it manually only
after confirming no CNAAX process is running.

### `cannot create transaction directory` or `permission denied`

The state directory is not writable by the current user. Root uses
`/var/lib/cnaax` (mode `0700`); users use `~/.local/state/cnaax`. Run the
privileged operation with `sudo`, or fix ownership of the user state
directory.

### `backup failed for ...`

The target exists but cannot be read, or the transaction directory cannot be
written. Backups run before any action; nothing was changed for that item.
Check permissions and free space.

### `verification failed; rollback completed`

The action ran but the rule's check still did not pass, so the item was
restored. Common causes: another process reverted the file, the check reads a
different path than the action writes, or `sshd` did not reload. Inspect the
transaction item and the check's `current` value.

### `verification failed and rollback failed`

The host may be in a partially changed state. The error names the failing
operations. Restore from your own backup or configuration management, then
inspect `cnaax show <id>` for exactly which files were involved.

### `SSH drop-in configuration unavailable: ...`

The remediation refuses to write the drop-in when it cannot confirm that
`/etc/ssh/sshd_config` includes `/etc/ssh/sshd_config.d`. This is usually a
privilege problem reading the main config or a distribution that does not
enable the include. Fix the include or use configuration management; the
engine will not edit the main file.

### `sshd binary not found; cannot validate SSH configuration`

The SSH handler validates changes with `/usr/sbin/sshd -t` or
`/usr/bin/sshd -t`. On a host without the server binary, the action fails and
is rolled back. Install the SSH server or avoid SSH remediation there.

### `unable to reload SSH service`

Neither `systemctl reload ssh` nor `systemctl reload sshd` succeeded. The
configuration may already be valid, but the engine treats a failed reload as
a failed action and rolls back. Check the service manager state.

### `a transaction failed and later items were not applied`

The run stops on `ERROR`, `FAILED`, or `ROLLBACK_FAILED`. An item that failed
and was cleanly rolled back ends in `ROLLBACK_COMPLETED` and the run
continues. Inspect `cnaax show <id>` to see which item stopped the run and
which earlier items remain applied.

### `rollback` did not restore what I expected

Rollback restores the exact backups recorded by that transaction. If another
process changed the files after the transaction, rollback overwrites those
later changes with the pre-transaction content. Rollback is a deliberate
recovery action, not a merge. See
[Transactions & Rollback](Transactions-and-Rollback.md).

## Data and installation errors

### Rules or profiles load from the wrong directory

Resolution order is `--rules`/`--profiles` flags, `CNAAX_RULES_DIR`/
`CNAAX_PROFILES_DIR`, `./rules` and `./profiles` in the current working
directory, then installed data. As root, installed data is always
`/usr/share/cnaax`. As non-root, a populated `$XDG_DATA_HOME/cnaax` (default
`~/.local/share/cnaax`) takes precedence, then `/usr/share/cnaax` from a native
package or root install, then the per-user path. Running from a repository
checkout silently prefers the checkout. Use explicit flags in scripts.

### Non-root command cannot find installed rules or profiles

Check that `/usr/share/cnaax/rules` and `/usr/share/cnaax/profiles` exist when
using a native package, or install the data per-user. If both exist, a
per-user data tree overrides the system tree by design; pass explicit
`--rules`/`--profiles` flags or remove the stale per-user tree.

### Package removal keeps `/var/lib/cnaax`

This is intentional: transaction state and backups are not owned by the `.deb`
or `.rpm` package, so removal and upgrades preserve them for `cnaax rollback`.
Remove `/var/lib/cnaax` manually only when the history is no longer needed.

### `--no-build requires ./bin/cnaax`

The installer was asked to reuse a binary that does not exist. Run
`make build`, or omit `--no-build`.

### `already contains N non-CNAAX file(s)`

The data directory has foreign files and no CNAAX manifest. Use a dedicated
`--data-dir` or clean the directory. The installer refuses to overwrite
unknown data.

### `cannot write install manifest`

The state directory is not writable. Fix permissions or pass `--state-dir`.

### Uninstall cannot find the installation

The uninstaller reads the install manifest from the state directory. If the
install used custom paths, pass `--bin-dir`, `--data-dir`, and `--state-dir`
explicitly.

### State remains after uninstall

Transaction state is preserved by design so changes can still be rolled
back. Use `make uninstall-purge` or `./scripts/uninstall.sh --purge --yes`
when the history is no longer needed.

## TUI problems

- Below 46 × 10 cells the TUI shows a resize notice rather than a broken
  frame.
- Missing color: check `NO_COLOR`, `CNAAX_NO_COLOR`, `TERM=dumb`, and
  `--no-color`.
- Keys do nothing: ensure the terminal has focus and is not in multiplexer
  copy mode.
- `q` arms on the first press and quits on the second; `Ctrl-C` quits
  immediately.
- The TUI is read-only. There is no hidden apply key; use the CLI for
  mutations.

## Collecting a support bundle

```sh
cnaax version
cnaax detect --json > snapshot.json
cnaax audit --profile standard --role generic-server --json > audit.json
cnaax plan --profile standard --role generic-server --dry-run > plan.txt
cnaax history --json > history.json
```

Include the failing command, its exit code, and the exact error text. Redact
hostnames, usernames, paths, and any configuration content before sharing.
Never paste `/etc/shadow`, private keys, or full `sshd_config` files.

## See also

- [Install & Build](Install-and-Build.md) — installer behavior
- [CLI Reference](CLI-Reference.md) — flags, exit codes, JSON
- [Safety Model](Safety-Model.md) — locking and confirmation
- [Transactions & Rollback](Transactions-and-Rollback.md) — recovery details
