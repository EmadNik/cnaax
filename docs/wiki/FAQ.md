<p align="center">
  <a href="index.html">
    <img src="assets/cnaax-logo.png" alt="CNAAX — Security Audit &amp; Hardening" width="420">
  </a>
</p>

<p align="center">
  <strong>CNAAX Wiki</strong> ·
  <a href="index.html">Home</a> ·
  <a href="fa/FAQ.md" lang="fa" dir="rtl">فارسی</a>
</p>

---

# Frequently Asked Questions

<details>
<summary><strong>Does a passing audit mean my server is secure?</strong></summary>

No. CNAAX reports whether the selected controls passed, failed, were
unsupported, or were not applicable. The score is an indicator of evaluated
controls, not a security verdict. See [Safety Model](Safety-Model.md).
</details>

<details>
<summary><strong>Does <code>cnaax audit</code> change anything?</strong></summary>

No. Detect and audit are read-only. Only `apply` and `rollback` mutate the
host, and both are transactional and backed up.
</details>

<details>
<summary><strong>Do I need root?</strong></summary>

Audits run unprivileged but with reduced fidelity. `apply` and `rollback`
require root (or the ability to write the affected files and the state
directory). Run `sudo cnaax audit` for the complete picture.
</details>

<details>
<summary><strong>What is the difference between a profile and a role?</strong></summary>

A profile selects **which rules** are considered. A role decides **whether a
rule applies** to this server type. See [Profiles](Profiles.md) and
[Server Roles](Server-Roles.md).
</details>

<details>
<summary><strong>What does <code>apply --safe</code> keep?</strong></summary>

Only items with at least one action, `change_risk: LOW`, lockout risk `LOW`
or unset, no confirmation requirement, and available rollback. In 1.2 that is
the file-permission fixes for `/etc/passwd`, `/etc/shadow`, and
`/etc/sudoers`, plus `SSH-003` and `SSH-004` when they fail. See
[Safety Model](Safety-Model.md).
</details>

<details>
<summary><strong>Why does SSH-001 fail when I never changed SSH?</strong></summary>

Most distributions default `PermitRootLogin` to `prohibit-password`. The
strict expectation is `no`, so an unconfigured host is reported as failing.
That is the point of the control.
</details>

<details>
<summary><strong>Can I add my own rules and profiles?</strong></summary>

Yes. Rules and profiles are YAML data. Add a file, validate with
`cnaax rules validate` and `cnaax profile validate`, and select the profile.
See [Rules & Handlers](Rules-and-Handlers.md).
</details>

<details>
<summary><strong>Does the TUI apply changes?</strong></summary>

No. The dashboard is read-only. Use `cnaax plan` and `cnaax apply` from the
CLI when you are ready.
</details>

<details>
<summary><strong>Where does CNAAX store state and backups?</strong></summary>

`/var/lib/cnaax` as root, `~/.local/state/cnaax` as a user. Backups live under
`transactions/<id>/backups/`. The state survives uninstall so rollback remains
possible; `uninstall-purge` removes it after confirmation.
</details>

<details>
<summary><strong>How do I get machine-readable output?</strong></summary>

Use `--json` with `detect`, `audit`, `plan`, `history`, `show`, `rules list`,
or `profile list`. JSON is never colored. See
[CLI Reference](CLI-Reference.md).
</details>

<details>
<summary><strong>Which distributions are supported?</strong></summary>

Modern systemd-based Linux, especially Debian, Ubuntu, Fedora, and
RHEL-compatible distributions. Unsupported conditions are reported
explicitly.
</details>

<details>
<summary><strong>Does CNAAX manage remote hosts?</strong></summary>

No. It audits and hardens the local host only.
</details>

<details>
<summary><strong>What happens if one remediation fails?</strong></summary>

The item is rolled back immediately, the run stops (fail-closed), and the
transaction is marked `FAILED`. Previously applied items were verified. See
[Transactions & Rollback](Transactions-and-Rollback.md).
</details>

<details>
<summary><strong>Can rollback undo anything?</strong></summary>

Rollback restores CNAAX-recorded backups for one transaction and removes
regular files that transaction created. It does not revert changes made
outside CNAAX, and it never touches directories wholesale.
</details>

<details>
<summary><strong>Why did my score change between runs?</strong></summary>

The score reflects evaluated controls and findings. `WARN` halves the
severity penalty; `UNSUPPORTED`, `NOT_APPLICABLE`, `ERROR`, and `SKIPPED`
contribute nothing. Different privileges or a different role/profile can
change which controls are evaluated.
</details>

<details>
<summary><strong>How do I uninstall completely?</strong></summary>

```sh
sudo make uninstall          # keep state for rollback
sudo make uninstall-purge    # remove state too (confirmation required)
```

See [Install & Build](Install-and-Build.md).
</details>

## See also

- [Glossary](Glossary.md) — precise definitions
- [Troubleshooting](Troubleshooting.md) — specific error messages
