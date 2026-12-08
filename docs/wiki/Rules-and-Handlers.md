<p align="center">
  <a href="index.html">
    <img src="assets/cnaax-logo.png" alt="CNAAX — Security Audit &amp; Hardening" width="420">
  </a>
</p>

<p align="center">
  <strong>CNAAX Wiki</strong> ·
  <a href="index.html">Home</a> ·
  <a href="fa/Rules-and-Handlers.md" lang="fa" dir="rtl">فارسی</a>
</p>

---

# Rules & Handlers

Rules are YAML documents, loaded recursively from the rules directory. Rule
IDs are stable, API-like identifiers and must be unique. Rules stay
data-driven: adding or editing a rule never requires modifying Go code.

## Rule schema

```yaml
id: CNAAX-SSH-001              # required, immutable
name: Disable direct root SSH login
description: >
  ...
category: ssh                  # required (used for grouping)
severity: HIGH                 # required: INFO LOW MEDIUM HIGH CRITICAL
change_risk: MEDIUM            # required: LOW MEDIUM HIGH CRITICAL — operational danger
risk_class: access-control     # free-form grouping

supported_platforms:           # matched against os-release ID / ID_LIKE
  - debian
  - ubuntu
  - fedora
  - rhel

requires:                      # presence requirements: openssh-server, systemd
  - openssh-server
conflicts: []
tags: []
profiles: []                   # informational; profiles select rules themselves

role_constraints:              # see Server Roles
  allowed:  [generic-server, web-server, bastion]
  excluded: [container-host]

check:                         # required
  handler: sshd.config
  params:
    key: PermitRootLogin
    expected: "no"

remediation:                   # optional; omit to stay audit-only
  handler: sshd.config
  params:
    key: PermitRootLogin
    value: "no"

verify:                        # declarative; verification always re-runs the check handler
  handler: sshd.config

rollback:                      # declarative; the engine restores backups it took
  handler: ssh.restore_previous_config

impact:
  level: medium
  description: >
    ...

lockout_risk: MEDIUM           # LOW MEDIUM HIGH CRITICAL — likelihood of losing admin access
requires_confirmation: true
```

### Field notes

| Field | Required | Purpose |
|-------|----------|---------|
| `id` | yes | Stable unique identifier (`CNAAX-<CAT>-<NNN>` convention). |
| `name` | yes | Short human-readable title. |
| `description` | recommended | Explains why the control matters and what it observes. |
| `category` | yes | Grouping key used by reports and the rule tree. |
| `severity` | yes | Finding severity: `INFO`, `LOW`, `MEDIUM`, `HIGH`, `CRITICAL`. |
| `change_risk` | yes | Operational danger of the remediation. |
| `lockout_risk` | no | Likelihood of losing administrative access. |
| `supported_platforms` | no | `os-release` `ID`/`ID_LIKE` allowlist. |
| `requires` | no | Facilities that must exist (`openssh-server`, `systemd`). |
| `role_constraints` | no | Role allow/exclude lists. |
| `check` | yes | Check handler and parameters. |
| `remediation` | no | Remediation handler; omit for audit-only rules. |
| `verify` / `rollback` | no | Declarative metadata; the engine still verifies by re-running the check and rolls back from its own backups. |
| `impact` | recommended | Human-readable consequence summary. |
| `requires_confirmation` | no | Forces an interactive confirmation. |

## Validation at load time

- `id`, `name`, `category`, `check.handler` must be present.
- `severity` and `change_risk` must be from the documented sets.
- Duplicate rule IDs are rejected.
- `check.handler` and a non-empty `remediation.handler` must be known
  handlers of the engine.
- Profile references are validated separately by `profile validate`.

A malformed rule fails the load. CNAAX does not partially interpret a rule
file or silently drop it.

## Check handlers

| Handler | Required params | Behavior | Result |
|---------|-----------------|----------|--------|
| `file.permission` | `path` | Stat the file, compare `mode` / `uid` / `gid` | FAIL on missing file or mismatch |
| `sshd.config` | `key`, `expected` | Compare against effective sshd config (drop-ins then main file, first-match-wins like sshd); unconfigured keys fall back to sshd built-in defaults | FAIL on mismatch |
| `sysctl.value` | `key`, `expected` | Read `/proc/sys/<key path>` (fallback: `sysctl -n`); exact string compare | FAIL on mismatch, UNSUPPORTED on absence |
| `users.uid0` | — | Parse `/etc/passwd` | PASS only when `root` is the single UID 0 account |
| `service.active` | `name` | `systemctl is-active <name>` | exit 0 PASS, 3 FAIL, other UNSUPPORTED |
| `firewall.backend` | — | Uses the discovered firewall state snapshot | PASS only when state is `active` |
| `systemd.failed` | — | `systemctl list-units --state=failed` | PASS when no failed units |

### file.permission specifics

Params: `path`, `mode` (octal string, e.g. `"0644"`), `uid`, `gid` (all
optional; any subset may be checked), and:

- `compare: equals` (default) — mode must match exactly.
- `compare: restrictive` — the file may not grant any permission beyond
  `mode`; stricter modes are compliant. Ownership still must match exactly.

This comparison exists so a file that is already *tighter* than expected
(e.g. `/etc/shadow` with mode `0000`) passes instead of failing, and so the
remediation never loosens it (see [Safety Model](Safety-Model.md)).

### sshd.config specifics

Effective configuration is built by reading `/etc/ssh/sshd_config.d/*.conf`
(lexicographic order) followed by the main `sshd_config`; the **first
occurrence wins**, mirroring sshd semantics of an `Include` at the top.
`compare` may be `equals` (default), `lte`, or `gte` (numeric comparison for
knobs like `MaxAuthTries`).

### sysctl.value specifics

The key is translated to a `/proc/sys` path (`net.ipv4.ip_forward` →
`/proc/sys/net/ipv4/ip_forward`). Values are compared as exact strings after
trimming whitespace. If the key is absent, the status is `UNSUPPORTED`.

## Remediation handlers

| Handler | Produces action | Effect |
|---------|-----------------|--------|
| `file.permission` | `file_permission` | chmod to the advertised mode (restriction-only for restrictive rules: `current & advertised`), chown when `uid`/`gid` are given |
| `sshd.config` | `sshd_config` | Update or append the directive in `/etc/ssh/sshd_config.d/00-cnaax.conf`, then `sshd -t` validation and `systemctl reload ssh`/`sshd` |
| `sysctl.value` | `sysctl` | Write `/etc/sysctl.d/99-cnaax-<key>.conf`, then `sysctl -p` (fallback `sysctl -w`) |

Remediation params may omit values: `file.permission` falls back to the check
params; `sshd.config`/`sysctl.value` fall back to the check's `key`/`expected`.

Rules whose remediation handler is empty or unknown to the planner stay
audit-only: the plan lists them with `Remediation: NOT AVAILABLE` and a
warning.

## Safety metadata

- **`change_risk`** answers “how dangerous is it to change this?”
- **`lockout_risk`** answers “could this remove my own access?”
- **`requires_confirmation`** forces an explicit `y` even outside `--safe`.
- **`impact`** explains the consequence to the operator.

Safe mode and confirmation logic consume this metadata; they do not
re-derive it from the handler.

## Adding a rule

1. Create `rules/<category>/CNAAX-<CAT>-<NNN>.yaml` with a stable ID.
2. Define the check; define remediation **only if** the result can be
   verified (the engine re-runs the check after applying).
3. Assign severity, change risk, lockout risk, and whether confirmation is
   required.
4. Add the rule to appropriate profiles.
5. Validate:

```sh
./bin/cnaax rules validate
./bin/cnaax profile validate
```

6. Audit it against a representative host and confirm the observed/expected
   values in the output.

## See also

- [Rule Catalog](Rule-Catalog.md) — the 12 shipped rules
- [Profiles](Profiles.md) — selecting rule sets
- [Server Roles](Server-Roles.md) — role constraints
- [Safety Model](Safety-Model.md) — how risk metadata is enforced
