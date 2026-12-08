<p align="center">
  <a href="index.html">
    <img src="assets/cnaax-logo.png" alt="CNAAX — Security Audit &amp; Hardening" width="420">
  </a>
</p>

<p align="center">
  <strong>CNAAX Wiki</strong> ·
  <a href="index.html">Home</a> ·
  <a href="fa/Glossary.md" lang="fa" dir="rtl">فارسی</a>
</p>

---

# Glossary

| Term | Definition |
|------|------------|
| **Rule** | A YAML control with an ID, metadata, a check handler, and optionally a remediation. Rules are the unit of evaluation. |
| **Profile** | A named, inheritable collection of rules. Profiles select *which* rules are considered. |
| **Role** | A description of the server's purpose (`web-server`, `bastion`, …) used to decide whether a rule applies. |
| **Check handler** | The engine function that observes the system and produces a status (`file.permission`, `sshd.config`, `sysctl.value`, …). |
| **Remediation handler** | The engine function that produces a typed action to fix a failing rule (`file_permission`, `sshd_config`, `sysctl`). |
| **Finding** | A rule result with a non-passing status, carrying severity and observed/expected values. |
| **Status** | One of `PASS`, `FAIL`, `WARN`, `NOT_APPLICABLE`, `UNSUPPORTED`, `ERROR`, `SKIPPED`. |
| **Snapshot** | The read-only system inventory collected by `detect`: OS, kernel, packages, services, users, firewall, SSH, MAC, mounts. |
| **Plan** | The ordered set of `PlanItem`s for failing/warning rules, including actions, affected files/services, warnings, and rollback availability. |
| **Plan item** | One rule's remediation proposal inside a plan. |
| **Action** | A typed, parameterized operation (`file_permission`, `sshd_config`, `sysctl`). Never a shell string. |
| **Apply** | Execute a filtered, confirmed plan inside a transaction with backups and verification. |
| **Transaction** | The recorded unit of mutation: selected items, backups, verification results, and final status. |
| **Transaction ID** | `YYYYmmddThhmmssZ-<pid>-<random-hex>`, validated before use. |
| **Backup** | A recorded copy of an existing file (content, mode, uid, gid, SHA-256) under the state directory. |
| **Rollback** | Restore one transaction's backups in reverse order and remove regular files it created. |
| **State directory** | Where transactions, backups, and locks live: `/var/lib/cnaax` or `~/.local/state/cnaax`. |
| **Lock** | `cnaax.lock` in the state directory (`O_EXCL`, mode 0600, PID) that serializes privileged operations. |
| **Safe mode** | `apply --safe` filter that keeps only low-risk, confirmation-free, rollback-capable items. |
| **Change risk** | How disruptive a remediation can be: `LOW`, `MEDIUM`, `HIGH`, `CRITICAL`. |
| **Lockout risk** | How likely a change is to remove administrative access: `LOW`, `MEDIUM`, `HIGH`, `CRITICAL`. |
| **Severity** | The finding's importance: `INFO`, `LOW`, `MEDIUM`, `HIGH`, `CRITICAL`. |
| **Confirmation** | An interactive `y/N` gate for permitted but risky operations; bypassed only by `--yes`. |
| **Score** | `max(0, 100 - penalties)`, an indicator of evaluated controls only. |
| **Restriction-only** | Permission remediation computes `current & advertised`; it never widens access. |
| **Audit-only** | A rule without a remediation handler; it reports but does not change anything. |
| **Fail-closed** | On a hard failure, stop the run rather than continue into an unknown state. |
| **Atomic write** | Write a temporary file, then rename it into place, so readers never see a partial file. |
| **Idempotent** | Re-running the operation leaves the same end state (installer, uninstaller, remediation). |

## See also

- [Architecture](Architecture.md) — how the terms fit together
- [CLI Reference](CLI-Reference.md) — commands and statuses in output
- [Safety Model](Safety-Model.md) — risk fields and enforcement
