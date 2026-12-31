# Rules & Handlers

A rule is a versioned YAML document that describes one security control: what
to observe, what a compliant system looks like, how to fix a deviation, and
how risky that fix is. Rules are data, not plugins. The engine interprets
them through a fixed set of handlers, so adding a control to the catalog never
requires recompiling CNAAX.

```yaml
id: CNAAX-SSH-004

name: Limit SSH authentication attempts

description: >
  Reduce the maximum number of SSH authentication attempts per connection.

category: ssh
severity: MEDIUM
change_risk: LOW
risk_class: brute-force-protection

supported_platforms:
  - debian
  - ubuntu
  - fedora
  - rhel

requires:
  - openssh-server

tags:
  - ssh
  - brute-force

check:
  handler: sshd.config
  params:
    key: MaxAuthTries
    expected: "4"
    compare: lte

remediation:
  handler: sshd.config
  params:
    key: MaxAuthTries
    value: "4"

verify:
  handler: sshd.config

rollback:
  handler: ssh.restore_previous_config

impact:
  level: low
  description: >
    SSH authentication retry limit is reduced.

lockout_risk: LOW
requires_confirmation: false
```

## Rule fields

| Field | Required | Purpose |
|-------|----------|---------|
| `id` | Yes | Stable identifier. Must be unique across the loaded tree. Convention: `CNAAX-<CATEGORY>-<NNN>`. |
| `name` | Yes | Human-readable control name. |
| `description` | No | Long-form intent. Folded scalars are normalized on load. |
| `category` | Yes | Grouping used in reports, filtering, and category summaries. |
| `severity` | Yes | `CRITICAL`, `HIGH`, `MEDIUM`, `LOW`, or `INFO`. Drives score penalties. |
| `change_risk` | Yes | `LOW`, `MEDIUM`, `HIGH`, or `CRITICAL`. Risk of applying the remediation. |
| `risk_class` | No | Descriptive classification such as `access-control` or `file-integrity`. |
| `supported_platforms` | No | `os-release` `ID` or `ID_LIKE` values. Empty means all platforms. |
| `requires` | No | Capability gates. The engine understands `openssh-server` and `systemd`. |
| `conflicts` | No | Declarative list of rule IDs; currently informational, not enforced by the engine. |
| `tags` | No | Free-form labels surfaced in listings and the TUI. |
| `profiles` | No | Declarative profile list for documentation; actual selection comes from profile files. |
| `role_constraints` | No | `allowed` and `excluded` server roles. |
| `check` | Yes | The observation step. |
| `remediation` | No | The mutation step. An empty handler means audit-only. |
| `verify` | No | Declared verification step; the engine actually re-runs the check handler. |
| `rollback` | No | Declared rollback intent; the engine restores recorded backups. |
| `impact` | No | `level` and `description` used in plan rendering. |
| `lockout_risk` | No | Risk of losing administrative access. Unset is treated as `LOW` in planning. |
| `requires_confirmation` | No | Forces a prompt before applying the item. |

Severity and risk values are validated after YAML parsing. An invalid value
fails the load with an error that names the rule.

## Evaluation order

The engine evaluates every selected rule in a fixed sequence. Earlier gates
prevent misleading findings:

1. **Platform.** If `supported_platforms` is non-empty and neither the OS ID
   nor any `ID_LIKE` entry matches, the result is `UNSUPPORTED` with an
   explanation. No check runs.
2. **Role.** `role_constraints.allowed` is a whitelist; `excluded` always
   wins. A mismatch yields `NOT_APPLICABLE`.
3. **Requirements.** Each `requires` entry is checked against the snapshot.
   `openssh-server` requires an installed SSH server; `systemd` requires
   systemd. An unmet requirement yields `NOT_APPLICABLE`.
4. **Check.** The handler observes the system and returns `PASS`, `FAIL`,
   `WARN`, `UNSUPPORTED`, or `ERROR` with current and expected values.

The order is intentional. A rule that does not apply must not be reported as
a violation, and a rule excluded by role must not be remediated.

## Check handlers

The engine recognizes seven check handlers. A rule that names any other
handler fails validation at load time.

### `file.permission`

Inspects a path's POSIX mode, owner, and group.

| Param | Required | Meaning |
|-------|----------|---------|
| `path` | Yes | Absolute path to inspect. |
| `mode` | No | Octal mode, for example `"0640"`. |
| `uid` | No | Expected numeric owner. |
| `gid` | No | Expected numeric group. |
| `compare` | No | `equals` (default) requires an exact mode; `restrictive` requires the file to grant no permission beyond the advertised mode. |

```yaml
check:
  handler: file.permission
  params:
    compare: restrictive
    path: /etc/shadow
    mode: "0640"
    uid: 0
```

With `restrictive`, a `0600` shadow file passes a `0640` expectation because
it is at least as restrictive. The engine never widens permissions to reach
the advertised mode. A missing path is a `FAIL` with `current: missing`; a
mode or ownership mismatch is a `FAIL` with details listing every deviation.
Invalid octal input is an `ERROR`.

### `sshd.config`

Reads the effective SSH configuration and compares one directive.

| Param | Required | Meaning |
|-------|----------|---------|
| `key` | Yes | Directive name, matched case-insensitively. |
| `expected` | Yes | Expected value. |
| `compare` | No | `equals` (default, case-insensitive), `lte`, or `gte` for numeric values. |

The effective configuration is built by reading every `*.conf` file in
`/etc/ssh/sshd_config.d` in lexical order, then `/etc/ssh/sshd_config`, with
the first occurrence of a key winning. This mirrors OpenSSH's first-match
semantics for the directives CNAAX evaluates. When a directive is absent,
the handler substitutes the documented OpenSSH default:

| Directive | Default |
|-----------|---------|
| `PermitRootLogin` | `prohibit-password` |
| `PasswordAuthentication` | `yes` |
| `PubkeyAuthentication` | `yes` |
| `PermitEmptyPasswords` | `no` |
| `MaxAuthTries` | `6` |
| `X11Forwarding` | `yes` |
| `AllowTcpForwarding` | `yes` |
| `AllowAgentForwarding` | `yes` |
| `PermitUserEnvironment` | `no` |
| `ClientAliveInterval` | `0` |
| `ClientAliveCountMax` | `3` |
| `LoginGraceTime` | `120` |

For lockout-relevant changes (`PasswordAuthentication no`,
`PermitRootLogin no`, `AllowUsers`, `AllowGroups`), the handler assesses the
administrative account: if `SUDO_USER` or `USER` is a non-root user without a
non-empty `~/.ssh/authorized_keys`, the check escalates lockout risk and
requires confirmation.

### `sysctl.value`

Reads a kernel parameter from `/proc/sys`, falling back to `sysctl -n`.

| Param | Required | Meaning |
|-------|----------|---------|
| `key` | Yes | Dotted sysctl name, for example `net.ipv4.ip_forward`. |
| `expected` | Yes | Exact expected value after trimming whitespace. |

An unavailable key is `UNSUPPORTED`; a different value is `FAIL`.

### `users.uid0`

Parses `/etc/passwd` and counts accounts with UID 0. The only compliant state
is exactly one UID 0 account named `root`. Anything else is `FAIL`; an
unreadable file is `UNSUPPORTED`. The handler takes no parameters and has no
remediation.

### `service.active`

Runs `systemctl is-active <name>`.

| Param | Required | Meaning |
|-------|----------|---------|
| `name` | Yes | Unit name, for example `systemd-journald`. |

Exit code 0 is `PASS`, exit code 3 is `FAIL`, and any other outcome is
`UNSUPPORTED`.

### `firewall.backend`

Uses the snapshot's detected firewall backend and state. An `active` state
passes; anything else fails. The result names the backend (for example
`nftables`, `iptables`, or `ufw`) and the observed state. Audit-only.

### `systemd.failed`

Runs `systemctl list-units --state=failed --no-legend --no-pager`. Empty
output passes; any listed unit fails with the unit list in `details`. A failed
query is `UNSUPPORTED`. Audit-only.

## Remediation handlers

Only three remediation handlers are implemented. Any other non-empty handler
fails validation. An empty `remediation.handler` marks an audit-only rule.

### `file.permission`

Changes mode and owner/group for an existing path.

| Param | Required | Meaning |
|-------|----------|---------|
| `path` | Yes | Target path. Missing targets produce a plan warning, not a failed transaction. |
| `mode` | No | Octal mode to apply. |
| `uid`, `gid` | No | Numeric owner/group; `-1` leaves the value unchanged. |

When the check uses `compare: restrictive`, the applied mode is the
intersection of the current and advertised modes. A `0000` file is never
widened to `0640`.

### `sshd.config`

Writes a managed drop-in rather than editing the main configuration:

```text
/etc/ssh/sshd_config.d/00-cnaax.conf
```

The handler requires the main `sshd_config` to contain an `Include` line for
`/etc/ssh/sshd_config.d`; otherwise the plan carries a warning and no action.
It preserves unrelated lines in the drop-in, updates an existing directive
case-insensitively or appends it, writes mode `0600`, validates with
`sshd -t`, and reloads `ssh` (falling back to `sshd`).

| Param | Required | Meaning |
|-------|----------|---------|
| `key` | Yes | Directive to set. |
| `value` | Yes | Value to write. |

### `sysctl.value`

Writes `/etc/sysctl.d/99-cnaax-<sanitized-key>.conf` with mode `0644`, then
applies it with `sysctl -p`; if that fails, it falls back to `sysctl -w`.

| Param | Required | Meaning |
|-------|----------|---------|
| `key` | Yes | Dotted sysctl name. |
| `value` | Yes | Value to set. |

Dots and other unsafe characters in the key are sanitized for the filename;
the key written inside the file is unchanged.

## Verification and rollback semantics

The `verify` and `rollback` blocks document intent, but the engine does not
dispatch them. After applying an item it re-runs the rule's **check handler**
with a fresh observation. If the result is not `PASS`, the item is rolled
back immediately from the transaction's recorded backups.

Rollback restores file content, mode, ownership, and timestamps from the
backup copy, and removes files that did not exist before the transaction. For
SSH actions it re-validates and reloads the service after restoring. This is
why the effective behavior of a rule is determined by its check and
remediation handlers, not by the descriptive `verify` and `rollback` blocks.

## Validation guarantees

Loading a rule tree rejects:

- missing `id`, `name`, `category`, or `check.handler`;
- invalid `severity` or `change_risk`;
- duplicate rule IDs across all YAML files;
- unknown check handlers;
- unknown non-empty remediation handlers.

Loading profiles rejects duplicate names, missing names, circular
inheritance, and references to rules that are not loaded. Duplicate references
to the same rule across an inheritance chain are deduplicated, not rejected.
Profile names and rule references are case-sensitive.

## Writing a catalog rule

1. Choose a category directory under `rules/`.
2. Use a unique `CNAAX-<CATEGORY>-<NNN>` ID.
3. Select an existing check handler. If none fits, the engine needs a new
   handler and tests; a YAML-only rule cannot invent behavior.
4. Declare only the platforms and requirements the check actually supports.
5. Set `change_risk`, `lockout_risk`, and `requires_confirmation` honestly.
   Planning and safe mode depend on them.
6. Add the rule ID to the relevant profile files if it should be selected.
7. Run `cnaax rules validate` and `cnaax profile validate`.
8. Exercise `cnaax audit --profile all --role generic-server` and a
   `cnaax plan --dry-run` before committing.

A rule that cannot be verified should be audit-only. The engine will refuse to
claim success for a change it cannot observe.

## See also

- [Rule Catalog](Rule-Catalog.md) — every shipped control
- [Profiles](Profiles.md) — how rules are selected
- [Server Roles](Server-Roles.md) — applicability boundaries
- [Safety Model](Safety-Model.md) — risk metadata and safe mode
- [Transactions & Rollback](Transactions-and-Rollback.md) — what happens on failure
