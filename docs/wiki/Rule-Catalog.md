<p align="center">
  <a href="index.html">
    <img src="assets/cnaax-logo.png" alt="CNAAX — Security Audit &amp; Hardening" width="420">
  </a>
</p>

<p align="center">
  <strong>CNAAX Wiki</strong> ·
  <a href="index.html">Home</a> ·
  <a href="fa/Rule-Catalog.md" lang="fa" dir="rtl">فارسی</a>
</p>

---

# Rule Catalog

The 12 rules shipped with CNAAX 1.2. IDs are stable identifiers.

| ID | Name | Category | Severity | Change risk | Lockout risk | Remediation | Profiles |
|----|------|----------|----------|-------------|--------------|-------------|----------|
| CNAAX-USR-001 | Only one UID 0 account | users | CRITICAL | LOW | LOW | audit-only | all |
| CNAAX-SUDO-001 | Restrict sudoers permissions | sudo | HIGH | LOW | LOW | yes | all |
| CNAAX-FS-001 | Restrict /etc/passwd permissions | filesystem | MEDIUM | LOW | LOW | yes | all |
| CNAAX-FS-002 | Restrict /etc/shadow permissions | filesystem | HIGH | LOW | LOW | yes | all |
| CNAAX-SVC-001 | No failed systemd units | services | MEDIUM | LOW | LOW | audit-only | all |
| CNAAX-LOG-001 | systemd journal active | logging | MEDIUM | LOW | LOW | audit-only | all |
| CNAAX-SSH-001 | Disable direct root SSH login | ssh | HIGH | MEDIUM | MEDIUM | yes | standard+ |
| CNAAX-SSH-003 | Prohibit empty SSH passwords | ssh | HIGH | LOW | LOW | yes | standard+ |
| CNAAX-SSH-004 | Limit SSH authentication attempts | ssh | MEDIUM | LOW | LOW | yes | standard+ |
| CNAAX-NET-001 | Disable IPv4 forwarding unless required | network | MEDIUM | MEDIUM | LOW | yes | standard+ |
| CNAAX-FW-001 | Detect active firewall backend | firewall | HIGH | LOW | LOW | audit-only | standard+ |
| CNAAX-SSH-002 | Disable SSH password authentication | ssh | HIGH | HIGH | HIGH | yes | strict+ |

"all" = basic, standard, strict, high-security. "standard+" = the server
profiles (web, database, proxy, bastion, container-host) that inherit from
standard, too. See [Profiles](Profiles.md) for exact resolution.

## Summary

- **Remediated (8):** SUDO-001, FS-001, FS-002, SSH-001, SSH-002, SSH-003,
  SSH-004, NET-001.
- **Audit-only (4):** USR-001, SVC-001, LOG-001, FW-001. Audit-only rules
  intentionally have no automatic action.
- **Highest operational risk:** SSH-002 (change risk HIGH, lockout risk HIGH),
  then SSH-001 (MEDIUM/MEDIUM) and NET-001 (MEDIUM/LOW).
- **Always part of `basic`:** the six baseline controls (USR, SUDO, FS-001,
  FS-002, SVC, LOG).

## Details

- **CNAAX-FS-001** — `/etc/passwd`, restrictive `mode<=0644`, owner
  `root:root`.
- **CNAAX-FS-002** — `/etc/shadow`, restrictive `mode<=0640`, owner `root`.
  A system with a stricter mode (such as `0000`) passes and is never loosened.
- **CNAAX-SUDO-001** — `/etc/sudoers`, restrictive `mode<=0440`, owner
  `root:root`.
- **CNAAX-SSH-001** — `PermitRootLogin no`; requires `openssh-server`; allowed
  roles: generic-server, web-server, database-server, reverse-proxy, bastion;
  confirmation required.
- **CNAAX-SSH-002** — `PasswordAuthentication no`; requires
  `openssh-server`; change risk HIGH, lockout risk HIGH; strict profiles only;
  confirmation required.
- **CNAAX-SSH-003** — `PermitEmptyPasswords no`; requires `openssh-server`.
- **CNAAX-SSH-004** — `MaxAuthTries <= 4` (numeric `lte` compare); requires
  `openssh-server`.
- **CNAAX-NET-001** — `net.ipv4.ip_forward = 0`; excluded roles:
  container-host, vpn-server, reverse-proxy; change risk MEDIUM with
  confirmation required (host-dependent).
- **CNAAX-FW-001** — active firewall backend (firewalld/nftables/iptables
  detected); audit-only.
- **CNAAX-LOG-001** — `systemd-journald` active; requires systemd.
- **CNAAX-SVC-001** — no failed systemd units; requires systemd.
- **CNAAX-USR-001** — exactly one UID 0 account (`root`); audit-only by
  design: CNAAX never deletes users.

## Reading the columns

| Column | Meaning |
|--------|---------|
| Severity | Impact of the finding on the audit score and the report. |
| Change risk | How disruptive applying the remediation can be. |
| Lockout risk | Chance the change removes your own administrative access. |
| Remediation | `yes` means a verified, rollback-capable action exists. |
| Profiles | Which shipped profiles select the rule by default. |

> A rule being `audit-only` is a deliberate design decision, not a missing
> feature. CNAAX would rather report a real problem than perform an
> unverifiable or destructive fix.

## See also

- [Rules & Handlers](Rules-and-Handlers.md) — schema and handler behavior
- [Profiles](Profiles.md) — effective rule sets
- [Server Roles](Server-Roles.md) — why some rules are excluded by role
