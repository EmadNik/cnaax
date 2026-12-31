# Rule Catalog

CNAAX 1.3.5 ships twelve controls: eight with automatic remediation and four
audit-only. Every rule is a YAML document under `rules/`; this page describes
the behavior of the shipped catalog, not hypothetical controls.

## Summary

| ID | Control | Category | Severity | Change risk | Remediation |
|----|---------|----------|----------|-------------|-------------|
| `CNAAX-USR-001` | Only one UID 0 account | users | CRITICAL | LOW | Audit only |
| `CNAAX-SUDO-001` | Restrict sudoers permissions | sudo | HIGH | LOW | Automatic |
| `CNAAX-FS-001` | Restrict `/etc/passwd` permissions | filesystem | MEDIUM | LOW | Automatic |
| `CNAAX-FS-002` | Restrict `/etc/shadow` permissions | filesystem | HIGH | LOW | Automatic |
| `CNAAX-SVC-001` | No failed systemd units | services | MEDIUM | LOW | Audit only |
| `CNAAX-LOG-001` | systemd journal active | logging | MEDIUM | LOW | Audit only |
| `CNAAX-SSH-001` | Disable direct root SSH login | ssh | HIGH | MEDIUM | Automatic |
| `CNAAX-SSH-002` | Disable SSH password authentication | ssh | HIGH | HIGH | Automatic |
| `CNAAX-SSH-003` | Prohibit empty SSH passwords | ssh | HIGH | LOW | Automatic |
| `CNAAX-SSH-004` | Limit SSH authentication attempts | ssh | MEDIUM | LOW | Automatic |
| `CNAAX-NET-001` | Disable IPv4 forwarding unless required | network | MEDIUM | MEDIUM | Automatic |
| `CNAAX-FW-001` | Detect active firewall backend | firewall | HIGH | LOW | Audit only |

Safe mode retains five of these: `CNAAX-FS-001`, `CNAAX-FS-002`,
`CNAAX-SUDO-001`, `CNAAX-SSH-003`, and `CNAAX-SSH-004`. The other automatic
rules carry elevated change or lockout risk, or require confirmation.

## Profile membership

Because profiles inherit, membership is cumulative:

| Profile | Rules | Count |
|---------|-------|-------|
| `basic` | USR-001, SUDO-001, FS-001, FS-002, SVC-001, LOG-001 | 6 |
| `standard` | `basic` + SSH-001, SSH-003, SSH-004, NET-001, FW-001 | 11 |
| `strict` | `standard` + SSH-002 | 12 |
| `high-security` | `strict` + none | 12 |
| `web` | `standard` | 11 |
| `database` | `standard` | 11 |
| `proxy` | `standard` | 11 |
| `bastion` | `strict` | 12 |
| `container-host` | `basic` + SSH-001, SSH-003, SSH-004, FW-001 | 10 |

Role constraints can still mark a selected rule `NOT_APPLICABLE`. For
example, the SSH controls are limited to generic, web, database, reverse-proxy,
and bastion roles, so selecting the `container-host` profile with
`--role container-host` will not evaluate them.

## Identity and filesystem controls

### CNAAX-USR-001 — Only one UID 0 account

- **Check:** `users.uid0` parses `/etc/passwd` and requires exactly one UID 0
  account, named `root`.
- **Why it matters:** A second UID 0 account is a privilege-escalation
  foothold that bypasses ordinary role separation.
- **Remediation:** none. Changing account identity is a deliberate
  administrative decision, not an automated fix.
- **Profiles:** basic, standard, strict, high-security, and everything that
  inherits them.

### CNAAX-SUDO-001 — Restrict sudoers permissions

- **Check:** `file.permission` on `/etc/sudoers` with `compare: restrictive`,
  `mode: 0440`, `uid: 0`, `gid: 0`.
- **Behavior:** A file more restrictive than `0440` still passes. A file that
  grants write access to group or others fails.
- **Remediation:** `file.permission` applies the intersection of current and
  expected permissions.
- **Safe mode:** included.

### CNAAX-FS-001 — Restrict `/etc/passwd` permissions

- **Check:** `file.permission` on `/etc/passwd`, `compare: restrictive`,
  `mode: 0644`, owner and group root.
- **Remediation:** automatic; never widens existing permissions.
- **Safe mode:** included.

### CNAAX-FS-002 — Restrict `/etc/shadow` permissions

- **Check:** `file.permission` on `/etc/shadow`, `compare: restrictive`,
  `mode: 0640`, owner root. The group is not constrained by the shipped rule.
- **Why it matters:** `/etc/shadow` holds password hashes; broad readability
  turns a file-disclosure bug into offline cracking.
- **Remediation:** automatic; restrictive intersection preserves a stricter
  existing mode.
- **Safe mode:** included.

### CNAAX-SVC-001 — No failed systemd units

- **Check:** `systemd.failed` lists units in the `failed` state.
- **Result:** empty output passes; otherwise the unit list appears in
  `details`. An unavailable systemd query is `UNSUPPORTED`.
- **Remediation:** none. Restarting or masking a failed unit requires
  service-specific judgment.
- **Profiles:** basic and descendants.

### CNAAX-LOG-001 — systemd journal active

- **Check:** `service.active` on `systemd-journald`.
- **Requires:** systemd.
- **Remediation:** none. The rule reports whether security-relevant logging is
  running; it does not start services.
- **Profiles:** basic and descendants, but not `container-host`, which selects
  only a subset of the basic rules.

## SSH controls

All four SSH rules share `requires: openssh-server`, are limited to the
generic-server, web-server, database-server, reverse-proxy, and bastion roles,
and remediate through `/etc/ssh/sshd_config.d/00-cnaax.conf`. Each change is
validated with `sshd -t` and followed by a service reload. Rollback restores
the previous drop-in and reloads SSH.

### CNAAX-SSH-001 — Disable direct root SSH login

- **Check:** `sshd.config`, `PermitRootLogin` equals `no`.
- **Lockout risk:** `MEDIUM`; requires confirmation.
- **Default when unset:** `prohibit-password`, which fails this control.
- **Safe mode:** excluded due to change risk and confirmation.

### CNAAX-SSH-002 — Disable SSH password authentication

- **Check:** `sshd.config`, `PasswordAuthentication` equals `no`.
- **Lockout risk:** `HIGH`; requires confirmation. The check additionally
  inspects the administrative account's `authorized_keys` and may raise
  lockout risk to `HIGH` when no usable key is found.
- **Profiles:** strict, high-security, bastion (which inherits strict).
- **Safe mode:** excluded. This is the control most likely to lock an operator
  out; keep an independent console session before enabling it.

### CNAAX-SSH-003 — Prohibit empty SSH passwords

- **Check:** `sshd.config`, `PermitEmptyPasswords` equals `no`.
- **OpenSSH default:** already `no`; the rule catches explicit weakenings.
- **Lockout risk:** `LOW`; no confirmation.
- **Safe mode:** included.

### CNAAX-SSH-004 — Limit SSH authentication attempts

- **Check:** `sshd.config`, `MaxAuthTries` compared with `lte` to `4`.
- **Behavior:** A value of `4` or lower passes; `5` or higher fails.
- **OpenSSH default:** `6`, so an unconfigured host fails.
- **Lockout risk:** `LOW`; no confirmation.
- **Safe mode:** included.

## Network and firewall controls

### CNAAX-NET-001 — Disable IPv4 forwarding unless required

- **Check:** `sysctl.value`, `net.ipv4.ip_forward` equals `0`.
- **Role constraints:** excluded for `container-host`, `vpn-server`, and
  `reverse-proxy`. Those roles legitimately require forwarding.
- **Remediation:** writes `99-cnaax-net.ipv4.ip_forward.conf` under
  `/etc/sysctl.d` and applies it immediately.
- **Change risk:** `MEDIUM`; requires confirmation.
- **Safe mode:** excluded.

### CNAAX-FW-001 — Detect active firewall backend

- **Check:** `firewall.backend` reads the detected backend and state; `active`
  passes, anything else fails.
- **Remediation:** none. Firewall policy is environment-specific and selecting
  a backend automatically would be irresponsible.
- **Profiles:** standard and descendants, plus `container-host`.
- **Result detail:** names the backend, for example `nftables`, `iptables`, or
  `ufw`, and the observed state.

## Reading the catalog

Severity describes how serious a violation is. Change risk describes how
disruptive the fix is. Lockout risk describes the chance of losing
administrative access. They are deliberately independent: a CRITICAL finding
(`CNAAX-USR-001`) can have no automatic fix, while a MEDIUM finding can carry
a lockout warning.

An `UNSUPPORTED` result is not a pass. It means the engine could not make the
observation — for example, a missing systemd or unreadable file — and the
report should be read accordingly.

## See also

- [Rules & Handlers](Rules-and-Handlers.md) — the language behind these controls
- [Profiles](Profiles.md) — selection and inheritance
- [Server Roles](Server-Roles.md) — why some controls do not apply
- [Safety Model](Safety-Model.md) — how risk metadata is used
- [Roadmap](Roadmap.md) — prioritized future coverage
