# Roadmap

CNAAX 1.3.5 ships twelve controls. This page records prioritized opportunities
for future control coverage; it is a planning document, not a release
commitment. New controls are added only when the observation is reliable,
the result can be verified, cross-distribution fixtures exist, and the safety
metadata is honest.

Nothing on this page is part of the CNAAX 1.3.5 scope.

## Shipped baseline (1.3.5)

The 1.3.5 catalog covers four areas:

- **Filesystem permissions** — account files, sudoers, SSH private key
  permissions.
- **Accounts** — no extra UID 0 accounts.
- **SSH configuration** — root login, password authentication, and
  authentication attempt limits.
- **Host state** — failed systemd units, IPv4 forwarding, and firewall
  backend detection.

Preview the exact shipped catalog with [`Rule Catalog`](Rule-Catalog.md) or
`cnaax rules list`.

## Prioritization criteria

Candidates are ranked by:

1. **Safety** — can the control be observed read-only without risky mutation?
2. **Reuse** — does an existing handler or a small extension cover it?
3. **Verifiability** — can a remediation be confirmed by re-running the same
   check on a fresh observation?
4. **Cross-distro clarity** — do Debian/Ubuntu and Fedora/RHEL-compatible
   fixtures agree on the expected state?
5. **Evidence value** — does the control close a meaningful gap in the
   current twelve-control catalog?

## Priority 1 — reuse existing handlers

These candidates fit the existing check/remediation model and need primarily
rule data, fixtures, and parser coverage.

| Opportunity | Area | Notes |
|-------------|------|-------|
| Additional SSH directives | SSH | `PermitEmptyPasswords`, `X11Forwarding`, `MaxStartups`, `ClientAliveInterval`, `LoginGraceTime`, `PubkeyAuthentication`. Start audit-only where verification is not guaranteed. |
| File ownership and mode checks | Filesystem | `/etc/passwd`, `/etc/group`, `/etc/hosts`, cron directories, and SSH host-key modes using the existing permission handler. |
| Additional sysctl controls | Network / kernel | `net.ipv4.conf.all.rp_filter`, `net.ipv4.tcp_syncookies`, `kernel.randomize_va_space`, ICMP redirect handling. Keep audit-only until each action is safely verified. |
| Service-state checks | Services | `service.active` for expected logging, SSH, or firewall services, with `requires` gates so missing facilities stay `UNSUPPORTED`/`NOT_APPLICABLE`. |

## Priority 2 — small engine extensions

These need a focused handler or parser addition plus full fixture coverage.

| Opportunity | Area | Notes |
|-------------|------|-------|
| UID and shell hygiene | Accounts | Locked/empty-password accounts, duplicate UID 0, and login shells for system accounts. Requires a read-only account handler. |
| SSH configuration robustness | SSH | Check include/drop-in resolution, `Match` block boundaries, and conflicting directive precedence before expanding the SSH catalog. |
| Firewall detail | Firewall | Report active policy or default-deny posture for nftables, firewalld, and ufw without rewriting rules. Detection, not auto-remediation. |
| Journald and rsyslog posture | Logging | Persistent journal storage and remote logging configuration as audit-only checks. |
| Mandatory access control | MAC | SELinux and AppArmor enabled/enforcing state as explicit statuses; remediation remains out of scope. |

## Priority 3 — larger design work

These are intentionally deferred. Each needs new abstractions, broad
fixtures, and a clear safety case before shipping.

| Opportunity | Area | Notes |
|-------------|------|-------|
| Patch and package posture | Packages | Requires a package-manager abstraction across apt, dnf, and yum. Audit-only at first; no automatic package changes. |
| Mount and filesystem options | Storage | `/tmp`, `/var/tmp`, and `/home` mount-option checks across container and VM layouts. |
| Audit rule configuration | Logging / audit | Validate auditd rule files and service state without rewriting host policy. |
| Sudoers semantics | Sudo | Beyond file permission: parse effective sudo policy read-only. |

## Explicit non-goals

The following remain outside the control roadmap:

- remote fleet management, agents, or a control plane;
- daemon-based continuous monitoring;
- automatic user deletion, package removal, or firewall rewrites;
- arbitrary shell execution from YAML;
- compliance certification claims.

Packaging, installation, upgrade, and rollback are documented in
[Install & Build](Install-and-Build.md) and are separate from this
control-coverage roadmap.

## How to propose a control

Open an issue or pull request that names the candidate, the distributions it
targets, the read-only observation, the proposed check handler, whether a
remediation can be verified, and the fixtures that prove the behavior. A new
control is welcome only with tests for pass, fail, unsupported, error, and
boundary conditions, plus documentation updates in both English and Persian.

## See also

- [Rule Catalog](Rule-Catalog.md) — the shipped 1.3.5 controls
- [Rules & Handlers](Rules-and-Handlers.md) — handler contracts
- [Development](Development.md) — adding rules, handlers, and tests
- [Architecture](Architecture.md) — limitations and trust boundary
