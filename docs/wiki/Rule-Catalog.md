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

## Details

- **CNAAX-FS-001** — `/etc/passwd`, restrictive `mode<=0644`, owner `root:root`.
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
