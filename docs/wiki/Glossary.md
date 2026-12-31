# Glossary

| Term | Definition |
|------|------------|
| **CNAAX** | A coined project name, not an acronym; it has no required expansion. |
| **Coverage** | Serialized `EvaluationCoverage` counts for selected versus evaluated controls. Only `PASS`, `FAIL`, and `WARN` count as evaluated; `NOT_APPLICABLE`, `UNSUPPORTED`, `ERROR`, and `SKIPPED` are reported separately. |
| **Grade** | The rating derived from score and coverage by one shared helper for human, TUI, and JSON output: `EXCELLENT`, `GOOD`, `FAIR`, `AT RISK`, `CRITICAL`, partial variants such as `GOOD (PARTIAL)`, `NOT EVALUATED`, or `NO EVALUATED CONTROLS`. Partial coverage never reports `EXCELLENT`. |
| **Fail-on policy** | Opt-in audit/verify exit behavior set by `--fail-on` (status or severity threshold) or `--exit-code` (`fail`). Default audit exit remains `0`; `--fail-on` overrides `--exit-code` when both are present. |
| **Rule** | A YAML control with a stable ID, metadata, a check handler, and optionally a remediation. The unit of evaluation. |
| **Rule catalog** | The complete set of loaded rule files. The shipped catalog contains twelve controls. |
| **Profile** | A named, inheritable collection of rule IDs. Profiles select *which* rules are considered. |
| **Inheritance** | A profile's `inherits` list. Parent rules resolve first; duplicates are deduplicated. |
| **Role** | A description of the host's purpose (`web-server`, `bastion`, …) used to decide whether a rule applies. |
| **Applicability** | Whether a selected rule applies to this host after platform, role, and requirement gates. Mismatches are `NOT_APPLICABLE` or `UNSUPPORTED`, not passes. |
| **Platform gate** | The `supported_platforms` check against `os-release` `ID` and `ID_LIKE`. |
| **Requirement gate** | The `requires` check for facilities such as `openssh-server` or `systemd`. |
| **Check handler** | The engine function that observes the host and returns a status (`file.permission`, `sshd.config`, `sysctl.value`, `users.uid0`, `service.active`, `firewall.backend`, `systemd.failed`). |
| **Remediation handler** | The engine function that produces a typed action (`file.permission`, `sshd.config`, `sysctl.value`). |
| **Action** | A typed, parameterized operation inside a plan item. Never a shell string. |
| **Finding** | A rule result that is not `PASS`, carrying severity, current value, expected value, and context. |
| **Status** | `PASS`, `FAIL`, `WARN`, `NOT_APPLICABLE`, `UNSUPPORTED`, `ERROR`, or `SKIPPED`. Transactions add `PENDING`, `COMPLETED`, `FAILED`, `ROLLBACK_COMPLETED`, and `ROLLBACK_FAILED`. |
| **Snapshot** | The read-only inventory collected by `detect`: OS, kernel, systemd, package manager, services, users, ports, firewall, SSH, MAC, and filesystems. |
| **Detect** | The command that collects and renders a snapshot. Read-only. |
| **Audit** | The command that evaluates selected rules against a snapshot. Read-only. |
| **Verify** | An alias of `audit`, intended for re-checking after a change. It runs the same evaluation and emits the same JSON. |
| **Plan** | The ordered set of `PlanItem`s for `FAIL` and `WARN` results, including actions, affected files and services, warnings, and rollback availability. |
| **Plan item** | One rule's remediation proposal inside a plan. |
| **Apply** | Execute a filtered, confirmed plan inside a transaction with backups and verification. |
| **Safe mode** | `apply --safe` filter retaining only low change risk, low lockout risk, confirmation-free, rollback-capable items with actions. |
| **Change risk** | How disruptive a remediation can be: `LOW`, `MEDIUM`, `HIGH`, `CRITICAL`. |
| **Lockout risk** | How likely a change is to remove administrative access: `LOW`, `MEDIUM`, `HIGH`, `CRITICAL`. |
| **Severity** | The finding's importance: `INFO`, `LOW`, `MEDIUM`, `HIGH`, `CRITICAL`. Drives score penalties. |
| **Risk class** | A descriptive label on a rule, such as `access-control` or `file-integrity`. Informational. |
| **Transaction** | The recorded unit of mutation: selected items, actions, backups, verification results, and final status. |
| **Transaction item** | One rule's execution record inside a transaction. |
| **Transaction ID** | `YYYYmmddThhmmssZ-<pid>-<random-hex>`, validated before use to prevent path traversal. |
| **Backup** | A copy of an existing file with content, mode, UID, GID, SHA-256, and timestamp, stored under the state directory. |
| **Created file** | A path that did not exist before the transaction and was created by it. Rollback removes it if it is still a regular file. |
| **Rollback** | Restore one transaction's backups in reverse order and remove created regular files. |
| **State directory** | Where transactions, backups, and the lock live: `/var/lib/cnaax` or `~/.local/state/cnaax`. |
| **Lock** | `cnaax.lock` in the state directory (`O_EXCL`, mode `0600`, containing the PID) that serializes `apply` and `rollback`. |
| **Stale lock** | A lock whose recorded PID no longer exists. Recovered automatically when safely identifiable. |
| **Confirmation** | An interactive `y/N` gate for items that require it. `--yes` assumes consent for all confirmable items. |
| **Score** | `max(0, 100 - penalties)`. `FAIL` penalties are 25/10/5/2/0; `WARN` halves them. An indicator over evaluated controls only; always read alongside coverage and grade. |
| **Restriction-only** | Permission remediation computes `current & advertised`, so it never widens access. |
| **Audit-only** | A rule without a remediation handler. It reports but never changes the host. |
| **Fail-closed** | On a hard failure, stop rather than continue into an unknown state. An item whose rollback succeeds is recorded and the run continues. |
| **Atomic write** | Write a temporary file in the target directory, then rename it into place, so readers never observe a partial file. |
| **Drop-in** | A managed file under `/etc/ssh/sshd_config.d` or `/etc/sysctl.d` used instead of rewriting the main configuration. |
| **Manifest** | Installer records that list exactly which binary and data files CNAAX installed, used by upgrades and uninstall. |
| **Idempotent** | Re-running the operation converges to the same state. The installer and uninstaller are designed this way; transactional rollback is an explicit recovery action, not a repeated-apply guarantee. |
| **Drift** | A difference between the observed state and the control's expected state, reported as `FAIL` or `WARN`. |

## See also

- [Architecture](Architecture.md) — how the terms fit together
- [CLI Reference](CLI-Reference.md) — commands, statuses, and output
- [Rules & Handlers](Rules-and-Handlers.md) — handler contracts
- [Safety Model](Safety-Model.md) — risk fields and enforcement
- [Transactions & Rollback](Transactions-and-Rollback.md) — mutation records
- [Roadmap](Roadmap.md) — prioritized future coverage
