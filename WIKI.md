<p align="center">
  <a href="docs/wiki/index.html">
    <img src="docs/wiki/assets/cnaax-logo.png" alt="CNAAX — Linux Security Audit &amp; Hardening" width="420">
  </a>
</p>

<p align="center">
  <a href="docs/release/RELEASE_NOTES.md"><img alt="Release 1.3.5 — First stable release" src="https://img.shields.io/badge/release-1.3.5-2ea043?style=for-the-badge&logo=github"></a>
  <a href="LICENSE"><img alt="License: CSL 1.0 Draft" src="https://img.shields.io/badge/license-CSL%201.0%20Draft-f0a020?style=for-the-badge"></a>
  <a href="docs/wiki/index.html"><img alt="Docs: English and Persian" src="https://img.shields.io/badge/docs-English%20%2F%20%D9%81%D8%A7%D8%B1%D8%B3%DB%8C-0f9d9d?style=for-the-badge"></a>
</p>

<p align="center">
  <strong>CNAAX Documentation</strong> ·
  <a href="docs/wiki/index.html">Documentation hub</a> ·
  <a href="docs/release/RELEASE_NOTES.md">Release notes</a> ·
  <a href="docs/release/INSTALL.md">Install guide</a> ·
  <a href="README.md">README</a> ·
  <a href="LICENSE">License</a>
</p>

---

# CNAAX Documentation

CNAAX **1.3.5** is the first stable release of the Linux security audit and
hardening engine. It evaluates a
host against versioned YAML controls, resolves role-aware profiles, plans
remediations with explicit safety metadata, applies a narrow set of guarded
changes with backups and verification, and records transactions that can be
rolled back.

CNAAX is a coined project name, not an acronym, and has no required expansion.

**CNAAX does not claim that a system is secure.** It reports whether selected
controls passed, failed, warned, were unsupported, were not applicable,
errored, or were skipped, together with coverage and a grade. Partial coverage
is marked `(PARTIAL)` and never reports `EXCELLENT`.

Every topic below has a complete English page and a complete Persian
(`فارسی`) page. The documentation is generated as static HTML from Markdown
sources and is intended to be read in a browser at
[`docs/wiki/index.html`](docs/wiki/index.html).

## Topic index

| # | Topic | English | فارسی |
|---|-------|---------|-------|
| 01 | Architecture | [Architecture](docs/wiki/architecture.html) | [معماری](docs/wiki/fa/architecture.html) |
| 02 | Install & Build | [Install & Build](docs/wiki/install-and-build.html) | [نصب و ساخت](docs/wiki/fa/install-and-build.html) |
| 03 | CLI Reference | [CLI Reference](docs/wiki/cli-reference.html) | [مرجع خط فرمان](docs/wiki/fa/cli-reference.html) |
| 04 | Rules & Handlers | [Rules & Handlers](docs/wiki/rules-and-handlers.html) | [قواعد و هندلرها](docs/wiki/fa/rules-and-handlers.html) |
| 05 | Rule Catalog | [Rule Catalog](docs/wiki/rule-catalog.html) | [فهرست قواعد](docs/wiki/fa/rule-catalog.html) |
| 06 | Profiles | [Profiles](docs/wiki/profiles.html) | [پروفایل‌ها](docs/wiki/fa/profiles.html) |
| 07 | Server Roles | [Server Roles](docs/wiki/server-roles.html) | [نقش‌های سرور](docs/wiki/fa/server-roles.html) |
| 08 | Safety Model | [Safety Model](docs/wiki/safety-model.html) | [مدل ایمنی](docs/wiki/fa/safety-model.html) |
| 09 | Transactions & Rollback | [Transactions & Rollback](docs/wiki/transactions-and-rollback.html) | [تراکنش‌ها و بازگردانی](docs/wiki/fa/transactions-and-rollback.html) |
| 10 | Troubleshooting | [Troubleshooting](docs/wiki/troubleshooting.html) | [عیب‌یابی](docs/wiki/fa/troubleshooting.html) |
| 11 | Development | [Development](docs/wiki/development.html) | [توسعه](docs/wiki/fa/development.html) |
| 12 | FAQ | [FAQ](docs/wiki/faq.html) | [پرسش‌های متداول](docs/wiki/fa/faq.html) |
| 13 | Roadmap | [Roadmap](docs/wiki/roadmap.html) | [نقشه راه](docs/wiki/fa/roadmap.html) |
| 14 | Glossary | [Glossary](docs/wiki/glossary.html) | [واژه‌نامه](docs/wiki/fa/glossary.html) |
| 15 | Licensing | [Licensing](docs/wiki/licensing.html) | [مجوز](docs/wiki/fa/licensing.html) |

## Quick start

```sh
# Build (Rust stable + Cargo, locked dependencies)
make build

# Read-only audit (no root required)
./bin/cnaax tui                   # interactive dashboard, ? for help
./bin/cnaax detect
./bin/cnaax audit --profile standard --role generic-server
./bin/cnaax audit --profile strict --role generic-server --json
./bin/cnaax audit --profile standard --role generic-server --fail-on high
./bin/cnaax plan --profile standard --role generic-server --dry-run

# Harden (root; review first; dry-run creates no state)
sudo ./bin/cnaax apply --profile standard --safe --dry-run
sudo ./bin/cnaax apply --profile standard --safe

# Inspect and recover
sudo ./bin/cnaax history
sudo ./bin/cnaax show <transaction-id>
sudo ./bin/cnaax rollback <transaction-id>

# Install and remove
sudo make install
sudo make uninstall               # keep transaction state for rollback
sudo make uninstall-purge         # remove state too (confirmation required)

# Or build prebuilt release packages (tar.gz, .deb, .rpm; no Cargo needed to install)
scripts/package-release.sh
(cd dist && sha256sum -c SHA256SUMS)
sudo apt install ./dist/cnaax_1.3.5-1_amd64.deb   # Debian/Ubuntu
sudo dnf install ./dist/cnaax-1.3.5-1.x86_64.rpm  # Fedora/Rocky/RHEL
```
See [Install & Build](docs/wiki/install-and-build.html) and
[`docs/release/INSTALL.md`](docs/release/INSTALL.md) for release package
verification, native package and bundle installation, upgrade, rollback, and
uninstall.

## Design principles

- **Data-driven:** rules, profiles, and role constraints are YAML and can be
  extended without recompiling the engine.
- **Explicit over silent:** unsupported platforms, inapplicable findings,
  partial coverage, and rollback failures are reported, never hidden.
- **Narrow scope:** 12 controls in 1.3.5; no package changes, firewall rewrites,
  user deletion, arbitrary shell execution, daemon, or remote control plane.
  Unprivileged audits report reduced observation fidelity.
- **Restrictive by default:** permission remediation only removes access; it
  never widens permissions.
- **Backup → apply → verify → rollback:** every remediation is verified by
  re-running its check; failures restore the item's backups immediately.
- **No shell interpolation:** external commands are executed with fixed
  argument boundaries.
- **Local by design:** no daemon, no remote control plane, and no network
  calls at runtime. The trust boundary is a trusted local operator; a malicious
  root user or compromised toolchain is outside it.
- **Opt-in automation:** audit exits 0 by default; `--exit-code` and
  `--fail-on` opt into non-zero exit for findings, with `--fail-on` winning if
  both are supplied.

## Editing the documentation

The generated HTML is not edited by hand. The sources are the Markdown files
in [`docs/wiki/`](docs/wiki) and [`docs/wiki/fa/`](docs/wiki/fa). To rebuild
the site and search index:

```sh
pip install markdown
python3 docs/wiki/build.py
```

The build reads the page manifest in `docs/wiki/build.py`, renders both
language trees, rewrites cross-page links, generates the landing pages, and
regenerates `docs/wiki/assets/search-index.js`. Add or rename a page in the
manifest so navigation, pagination, and search remain consistent. See
[Development](docs/wiki/development.html) for the full workflow.

## Licensing

CNAAX is source-available under the **CNAAX Source License (CSL) 1.0 —
Draft**. Non-commercial use, modification, and distribution are permitted
under the license terms. Commercial use requires prior written authorization
from the copyright holder.

The authoritative terms are in [`LICENSE`](LICENSE). The operational guide is
[Licensing](docs/wiki/licensing.html). The license text governs in all cases.
