# Frequently Asked Questions

<details markdown="1">
<summary><strong>Does a passing audit mean the server is secure?</strong></summary>

No. CNAAX reports whether the selected controls passed, failed, were
unsupported, or were not applicable. The score is an indicator over evaluated
controls, not a security verdict. A host can score 100 while controls are
`UNSUPPORTED`. Read the summary and the per-control details. See
[Safety Model](Safety-Model.md).

</details>

<details markdown="1">
<summary><strong>Does <code>cnaax audit</code> change anything?</strong></summary>

No. `detect`, `audit`, `verify`, `plan`, `history`, `show`, the list/validate
commands, and the TUI are read-only. Only `apply` and `rollback` mutate the
host, and both are transactional.

</details>

<details markdown="1">
<summary><strong>Do I need root?</strong></summary>

Audits run unprivileged but with reduced fidelity: some SSH configuration,
firewall state, and file metadata are unreadable without root. `apply` and
`rollback` need privileges for the files and services they touch and for the
state directory. Use `sudo` when the result will drive a decision.

</details>

<details markdown="1">
<summary><strong>How do I install CNAAX?</strong></summary>

Use a release `.deb` on Debian/Ubuntu, a release `.rpm` on Fedora and
RHEL-compatible systems, or the portable `.tar.gz` for a per-user or
package-manager-free install. Prebuilt artifacts are static Linux x86_64
binaries and do not require Rust or Cargo. Build them with
`scripts/package-release.sh` and verify `SHA256SUMS` before installing. See
[Install & Build](Install-and-Build.md) and `docs/release/INSTALL.md`.

</details>

<details markdown="1">
<summary><strong>What is the difference between a profile and a role?</strong></summary>

A profile selects **which rules** are evaluated. A role decides **whether a
selected rule applies** to this host type. A profile can include an SSH rule
that a `container-host` role then marks `NOT_APPLICABLE`. See
[Profiles](Profiles.md) and [Server Roles](Server-Roles.md).

</details>

<details markdown="1">
<summary><strong>What does <code>apply --safe</code> keep?</strong></summary>

Only items with at least one action, `change_risk: LOW`, lockout risk `LOW`
or unset, no confirmation requirement, and available rollback. In 1.3.5 that is
`FS-001`, `FS-002`, `SUDO-001`, `SSH-003`, and `SSH-004` when they fail. The
filter is authoritative; run `cnaax plan` first to see the full set. See
[Safety Model](Safety-Model.md).

</details>

<details markdown="1">
<summary><strong>Why does SSH-001 fail when I never changed SSH?</strong></summary>

Most distributions default `PermitRootLogin` to `prohibit-password`. The
control requires `no`, so an unconfigured host fails. That is the purpose of
the rule: it makes the current default visible instead of assuming it is
acceptable.

</details>

<details markdown="1">
<summary><strong>Why does <code>MaxAuthTries</code> fail on a default host?</strong></summary>

OpenSSH defaults to `6`; `CNAAX-SSH-004` requires at most `4`. The check uses
a numeric `lte` comparison, so `4` passes and `5` fails.

</details>

<details markdown="1">
<summary><strong>Can I add my own rules and profiles?</strong></summary>

Yes. Rules and profiles are YAML data loaded at runtime. Add a rule under
`rules/`, add it to a profile, and validate with `cnaax rules validate` and
`cnaax profile validate`. A new rule can only use existing handlers; new
behavior requires engine code. See [Rules & Handlers](Rules-and-Handlers.md).

</details>

<details markdown="1">
<summary><strong>Does the TUI apply changes?</strong></summary>

No. The dashboard is read-only. Use `cnaax plan` and `cnaax apply` from the
CLI. The TUI has no apply key and never requests privilege escalation.

</details>

<details markdown="1">
<summary><strong>Where does CNAAX store state and backups?</strong></summary>

`/var/lib/cnaax` when run as root; `~/.local/state/cnaax` (or
`$XDG_STATE_HOME/cnaax`) otherwise. Backups live under
`transactions/<id>/backups/`. State survives native package removal and
uninstall so rollback remains possible; script installs can use
`uninstall-purge`, while native packages require manual `/var/lib/cnaax`
cleanup when the history is no longer needed.

</details>

<details markdown="1">
<summary><strong>How do I get machine-readable output?</strong></summary>

Use `--json` with `detect`, `audit`, `verify`, `plan`, `history`, `show`,
`rules list`, or `profile list`. JSON is never colored. `apply` and `rollback`
print transaction summaries; use `show <id> --json` or `history --json` for
structured transaction data. See [CLI Reference](CLI-Reference.md).

</details>

<details markdown="1">
<summary><strong>Which Linux distributions are supported?</strong></summary>

Modern systemd-based Linux, with shipped platform gates for Debian, Ubuntu,
Fedora, and RHEL-compatible distributions. Other platforms are reported as
`UNSUPPORTED` rather than guessed.

</details>

<details markdown="1">
<summary><strong>Does CNAAX manage remote hosts or run as an agent?</strong></summary>

No. It runs locally, audits the local host, and makes no network calls. It
has no daemon and no remote control plane.

</details>

<details markdown="1">
<summary><strong>What happens if one remediation fails?</strong></summary>

The item is restored immediately from its backups. If rollback succeeds the
item ends `ROLLBACK_COMPLETED` and the run continues with independent items;
if rollback fails the run stops and the transaction is `FAILED`. See
[Transactions & Rollback](Transactions-and-Rollback.md).

</details>

<details markdown="1">
<summary><strong>Can rollback undo anything?</strong></summary>

It restores the backups recorded for one transaction and removes regular
files that transaction created. It does not revert changes made outside
CNAAX, and it overwrites later edits to the same files with the recorded
pre-transaction content. Treat it as deliberate recovery, not a general undo.

</details>

<details markdown="1">
<summary><strong>Why did my score change between runs?</strong></summary>

The score reflects evaluated controls and findings. `WARN` halves the severity
penalty; `UNSUPPORTED`, `NOT_APPLICABLE`, `ERROR`, and `SKIPPED` contribute
nothing. A different profile, role, or privilege level changes which controls
are evaluated.

</details>

<details markdown="1">
<summary><strong>What are the exit codes?</strong></summary>

`0` for a completed operation, including audits with findings by default;
`1` for runtime or usage errors such as an unknown role or command, or for an
audit that matches an opt-in `--exit-code` / `--fail-on` policy; `2` for a
missing command, missing transaction ID, or flag parse failure. `--fail-on`
supports `fail`, `warn`, `error`, `unsupported`, `skipped`, `not-applicable`,
`any`, and severity thresholds. See [CLI Reference](CLI-Reference.md).

</details>

<details markdown="1">
<summary><strong>What license applies to CNAAX?</strong></summary>

The CNAAX Source License (CSL) 1.0 Draft. Non-commercial use, modification,
and distribution are permitted under its terms. Commercial use requires prior
written authorization from the copyright holder. See
[Licensing](Licensing.md).

</details>

<details markdown="1">
<summary><strong>How do I uninstall completely?</strong></summary>

```sh
# Native packages (remove binary, data, and docs)
sudo apt remove cnaax        # Debian/Ubuntu; apt purge works too
sudo dnf remove cnaax        # Fedora/RHEL-compatible

# Source or release bundle installs
sudo make uninstall          # remove files, keep state for rollback
sudo make uninstall-purge    # remove state too (confirmation required)
```

Native package removal always keeps `/var/lib/cnaax`; delete it manually only
when the transaction history and backups are no longer needed. See
[Install & Build](Install-and-Build.md).

</details>

<details markdown="1">
<summary><strong>What is CNAAX? Is it an acronym?</strong></summary>

CNAAX is a coined project name, not an acronym, and has no required expansion.
It refers to the project, CLI binary, rule language, and documentation as a
whole.

</details>

<details markdown="1">
<summary><strong>What is the difference between score, coverage, and grade?</strong></summary>

The score is the numeric posture indicator over evaluated controls.
`coverage` records how many selected controls were actually evaluated
(`PASS`, `FAIL`, and `WARN`) versus `NOT_APPLICABLE`, `UNSUPPORTED`, `ERROR`,
or `SKIPPED`. `grade` summarizes both: partial coverage is marked
`(PARTIAL)` and can never display `EXCELLENT`; no evaluated controls reports
`NO EVALUATED CONTROLS`. Human output, TUI, and JSON use the same values. See
[CLI Reference](CLI-Reference.md).

</details>

<details markdown="1">
<summary><strong>What are CNAAX's current limitations?</strong></summary>

CNAAX 1.3.5 ships twelve controls focused on file permissions, UID 0 accounts,
SSH, systemd state, IPv4 forwarding, and firewall detection. It is not a full
CIS/STIG benchmark and does not apply package changes, firewall rewrites, user
deletions, or arbitrary shell commands. Unprivileged audits have reduced
observation fidelity and report that in result details. It only audits and
modifies the local host, does not manage remote fleets, and is not a
compliance certification. See [Roadmap](Roadmap.md) for prioritized future
coverage.

</details>

## See also

- [Glossary](Glossary.md) — precise definitions
- [Troubleshooting](Troubleshooting.md) — specific error messages
- [Licensing](Licensing.md) — CSL terms in operational language
- [Roadmap](Roadmap.md) — prioritized future coverage
