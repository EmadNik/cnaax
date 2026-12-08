<p align="center">
  <a href="docs/wiki/index.html">
    <img src="docs/wiki/assets/cnaax-logo.png" alt="CNAAX — Security Audit &amp; Hardening" width="420">
  </a>
</p>

<p align="center">
  <strong>CNAAX Wiki</strong> ·
  <a href="docs/wiki/index.html">Visual wiki (EN / فارسی)</a> ·
  <a href="docs/wiki/Architecture.md">English</a> ·
  <a href="docs/wiki/fa/Architecture.md" lang="fa" dir="rtl">فارسی</a>
</p>

---

# CNAAX WIKI

CNAAX **1.2** is a Linux security auditing and hardening foundation.

It is a structured, data-driven security engine — not a loose collection of
shell commands. CNAAX audits a system against YAML-defined rules, groups rules
into inheritable profiles, filters them through server roles, plans
remediations with explicit safety metadata, applies a small set of controlled
changes with backups and verification, and records transactions that can be
rolled back.

**CNAAX does not claim that a system is secure.** It reports whether selected
controls passed, failed, were unsupported, or were not applicable.

> **Bilingual documentation.** Every topic has a complete English page and a
> complete Persian (`فارسی`) page. The visual hub at
> [`docs/wiki/index.html`](docs/wiki/index.html) includes a language toggle,
> a cream/night theme toggle, and the Shield-X logotype.

## Pages

| # | English | فارسی |
|---|---------|-------|
| 01 | [Architecture](docs/wiki/Architecture.md) | [معماری](docs/wiki/fa/Architecture.md) |
| 02 | [Install & Build](docs/wiki/Install-and-Build.md) | [نصب و ساخت](docs/wiki/fa/Install-and-Build.md) |
| 03 | [CLI Reference](docs/wiki/CLI-Reference.md) | [مرجع خط فرمان](docs/wiki/fa/CLI-Reference.md) |
| 04 | [Rules & Handlers](docs/wiki/Rules-and-Handlers.md) | [قواعد و هندلرها](docs/wiki/fa/Rules-and-Handlers.md) |
| 05 | [Rule Catalog](docs/wiki/Rule-Catalog.md) | [فهرست قواعد](docs/wiki/fa/Rule-Catalog.md) |
| 06 | [Profiles](docs/wiki/Profiles.md) | [پروفایل‌ها](docs/wiki/fa/Profiles.md) |
| 07 | [Server Roles](docs/wiki/Server-Roles.md) | [نقش‌های سرور](docs/wiki/fa/Server-Roles.md) |
| 08 | [Safety Model](docs/wiki/Safety-Model.md) | [مدل ایمنی](docs/wiki/fa/Safety-Model.md) |
| 09 | [Transactions & Rollback](docs/wiki/Transactions-and-Rollback.md) | [تراکنش‌ها و بازگردانی](docs/wiki/fa/Transactions-and-Rollback.md) |
| 10 | [Troubleshooting](docs/wiki/Troubleshooting.md) | [عیب‌یابی](docs/wiki/fa/Troubleshooting.md) |
| 11 | [Development](docs/wiki/Development.md) | [توسعه](docs/wiki/fa/Development.md) |
| 12 | [FAQ](docs/wiki/FAQ.md) | [پرسش‌های متداول](docs/wiki/fa/FAQ.md) |
| 13 | [Glossary](docs/wiki/Glossary.md) | [واژه‌نامه](docs/wiki/fa/Glossary.md) |

## Quick start

```sh
# Build (Go 1.24+)
./scripts/install.sh          # system or user install, builds + verifies
# or
make build

# Audit
./bin/cnaax tui                   # interactive dashboard (Tab to switch views, ? for help)
./bin/cnaax detect
./bin/cnaax audit --profile standard --role web-server
./bin/cnaax audit --profile strict --json

# Harden (root)
sudo ./bin/cnaax plan --profile strict --dry-run
sudo ./bin/cnaax apply --profile standard --safe

# Undo
sudo ./bin/cnaax history
sudo ./bin/cnaax show <transaction-id>
sudo ./bin/cnaax rollback <transaction-id>

# Remove
./scripts/uninstall.sh            # keeps transaction state for rollback
./scripts/uninstall.sh --purge    # remove state too (confirmation required)
```

## Design principles

- **Data-driven**: rules, profiles, and role constraints are YAML, editable
  without touching Go code.
- **Explicit over silent**: unsupported platforms, inapplicable findings, and
  rollback failures are reported, never hidden.
- **Restrictive by default**: permission remediation only removes access; it
  never widens permissions.
- **Backup → apply → verify → rollback**: every remediation is verified by
  re-running its check; failures automatically restore backups.
- **No shell interpolation**: external commands are executed with fixed
  argument boundaries.

## Visual identity

The documentation uses two colours and only two colours:

| Token | Hex | Use |
|-------|-----|-----|
| Black | `#080808` | Ink, night background, primary controls |
| Cream | `#FAF0DF` | Paper, day background, inverted text |

The Shield-X logotype is used at its native 1254 × 313 aspect ratio; every
display size preserves that ratio. See
[`docs/wiki/index.html`](docs/wiki/index.html) for the visual system.
