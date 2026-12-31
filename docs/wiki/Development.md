# Development

CNAAX is a Rust project with a deliberately small surface: one crate, locked
dependencies, no daemon, no code generation, and a static documentation build.
This page describes the repository, the check workflow, and the conventions a
change is expected to follow.

## Requirements

| Tool | Version | Used for |
|------|---------|----------|
| Rust | Stable | Building and testing the engine. |
| Cargo | Bundled with Rust | Dependency management, build, tests, clippy. |
| `rustfmt` | Matching stable toolchain | Formatting checks. |
| `clippy` | Matching stable toolchain | Lint checks with warnings denied. |
| Make | Any POSIX-compatible version | Convenience targets. |
| POSIX `sh` | Any | Installer, uninstaller, packaging, and check scripts. |
| Python | 3.9+ | Regenerating the HTML documentation. |
| `python-markdown` | Current | Rendering the wiki sources (`pip install markdown`). |
| `dpkg-deb` / `rpmbuild` | Host packages | Building `.deb`/`.rpm` release artifacts. |
| Podman or Docker | Current | Running `scripts/test-packages.sh` integration tests. |

Linux is the target platform. Tests use fake filesystems and runners where
the behavior under test does not require a real host. The Rust crate in
`src/` is the sole implementation.

## Repository layout

```text
src/main.rs          CLI entrypoint, parsing, dispatch
src/app.rs           orchestration, locking, safety filter, rendering, exit rules
src/engine.rs        evaluation, planning, apply, verify, rollback
src/model.rs         shared types and canonical enumerations
src/rules.rs         recursive YAML rule loader
src/policy.rs        profile loader and inheritance resolution
src/sysinfo.rs       system discovery
src/fsutil.rs        filesystem abstraction and atomic writes
src/run.rs           command runner abstraction
src/ui/              terminal theming and human-readable output
src/tui/             read-only interactive dashboard
src/version.rs       version string
tests/               integration, fixture, and script tests
rules/               shipped rule YAML, grouped by category
profiles/            shipped profiles, including profiles/server
schemas/             rule and profile JSON schemas
scripts/             install, uninstall, check, smoke, and release packaging
docs/wiki/           Markdown sources, build script, assets
docs/release/        release package and bundle install instructions
.github/workflows/   Linux CI matrix
```

## Build and test

```sh
make build     # cargo build --locked --release -> bin/cnaax
make test      # cargo test --locked
make fmt       # cargo fmt
make vet       # cargo clippy --locked --all-targets -- -D warnings
make clean     # remove bin/
```

Full checks:

```sh
sh scripts/test.sh        # cargo fmt --check + locked clippy + locked tests
sh scripts/dev-check.sh   # locked build + clippy + tests + rule/profile validation
```

`scripts/test.sh` fails if any file needs formatting; it does not merely print
a list. CI runs these checks on Ubuntu, builds and reproduces the release
packages, and exercises the build and read-only integration smoke test in
Debian, Ubuntu, Fedora, and Rocky Linux (RHEL-compatible) containers. The
fixture tests cover SSH present/absent, nftables/firewalld/no firewall,
firewall and MAC status classification, umask variants, non-root audit
behavior, safe-mode dry-run ordering, and the audit exit-code matrix. Run the
local check scripts before opening a pull request.

## Release packaging

Release artifacts are built reproducibly for Linux x86_64 from a static
`x86_64-unknown-linux-musl` binary:

```sh
scripts/package-release.sh
```

Set `SOURCE_DATE_EPOCH` to pin archive and package timestamps; otherwise the
latest commit time is used. The script builds with `--locked --release` for
`x86_64-unknown-linux-musl`, remaps the repository path, and writes into
`dist/`:

- `cnaax-<version>-linux-x86_64.tar.gz` (plus `.sha256`)
- `cnaax_<version>-1_amd64.deb` (plus `.sha256`)
- `cnaax-<version>-1.x86_64.rpm` (plus `.sha256`)
- `cnaax-<version>-linux-x86_64.PROVENANCE`
- `SHA256SUMS`

Options include `--output DIR`, `--formats tar,deb,rpm` (or a subset),
`--skip-build`, `--binary PATH`, and `--version VERSION` for release
engineering and tests. `dpkg-deb` and `rpmbuild` are host-provided. The Debian
package pins file mtimes, computes `Installed-Size` deterministically from file
sizes, and writes `md5sums`; the RPM spec pins `_buildhost`, enables
`SOURCE_DATE_EPOCH` buildtime and mtime clamping, selects the xzdio payload,
disables debuginfo/build-id post-processing, and sets `AutoReqProv: no`. Two
builds with the same `SOURCE_DATE_EPOCH` produce byte-identical artifacts.

The tarball contains the binary, rule and profile trees,
installer/uninstaller scripts, `LICENSE`, `README.md`, `INSTALL.md`, `VERSION`,
and `PROVENANCE`. The `.deb` and `.rpm` install `/usr/bin/cnaax`, rule and
profile data under `/usr/share/cnaax`, documentation under
`/usr/share/doc/cnaax`, and the license under `/usr/share/doc/cnaax/LICENSE`
(Debian) or `/usr/share/licenses/cnaax/LICENSE` (RPM). Package metadata uses
`LicenseRef-CSL-1.0-Draft` and bundles the verbatim `LICENSE`.

The release integration test packages the current binary, validates metadata,
contents, checksums, deterministic `Installed-Size`, license identity, and
byte-for-byte reproducibility, then extracts the tarball, installs it into a
temporary prefix, runs the installed binary, and verifies uninstall/--purge
cleanup.

`scripts/test-packages.sh [DIST_DIR]` install-tests the generated artifacts in
throwaway Debian 12, Ubuntu 22.04/24.04, Fedora 44, and Rocky Linux 9
containers using podman or docker (override with `CNAAX_CONTAINER_RUNTIME`).
It builds a synthetic newer-version package pair from the bundled binary and
checks package metadata and document paths, root and non-root read-only
version/audit, rule/profile validation, install, upgrade, downgrade/package
rollback, purge/removal, tarball install/uninstall, and that `/var/lib/cnaax`
transaction state survives package removal.

The artifacts install without Rust or Cargo. See
[Install & Build](Install-and-Build.md) for package and bundle lifecycle
guidance.

## Documentation build

The HTML site is generated from Markdown. Do not edit the generated HTML by
hand.

```sh
pip install markdown
python3 docs/wiki/build.py
```

The build:

1. reads every page listed in `PAGES` from `docs/wiki/*.md` and
   `docs/wiki/fa/*.md`;
2. renders Markdown with tables, fenced code, admonitions, and a table of
   contents;
3. rewrites links between pages and language trees;
4. wraps the result in the shared shell from `docs/wiki/build.py`;
5. writes one HTML file per page plus `docs/wiki/index.html` and
   `docs/wiki/fa/index.html`;
6. regenerates `docs/wiki/assets/search-index.js`.

Sources are the only editable documentation artifacts. If a page is added or
renamed, update `PAGES` and `GROUPS` in `docs/wiki/build.py` so navigation,
search, language links, and pagers stay consistent. English and Persian pages
must keep matching structure and current behavior.

The build fails when a source file is missing. It does not verify outgoing
links, so run a link check after structural changes:

```sh
python3 docs/wiki/build.py
python3 - <<'PY'
from pathlib import Path
import re
root = Path("docs/wiki")
for page in list(root.glob("*.html")) + list(root.glob("fa/*.html")):
    html = page.read_text(encoding="utf-8")
    for href in re.findall(r'href="([^"#]+)', html):
        if href.startswith(("http", "mailto:", "//")):
            continue
        target = (page.parent / href.split("?")[0]).resolve()
        if not target.exists():
            print(f"{page}: missing {href}")
PY
```

## Adding a rule

1. Create `rules/<category>/CNAAX-<CAT>-<NNN>.yaml`.
2. Use a unique, stable ID.
3. Choose an existing check handler; a new handler requires engine code and
   tests, not YAML.
4. Add remediation only if the check can verify the result.
5. Set severity, change risk, lockout risk, impact, and confirmation
   honestly.
6. Add the ID to the relevant profiles.
7. Validate:

```sh
make build
./bin/cnaax rules validate
./bin/cnaax profile validate
./bin/cnaax audit --profile all --role generic-server --json > /tmp/audit.json
./bin/cnaax plan --profile all --role generic-server --dry-run
```

8. Document the control in [Rule Catalog](Rule-Catalog.md), and any new
   behavior in [Rules & Handlers](Rules-and-Handlers.md).

A rule that cannot observe its own success must remain audit-only. Prioritize
new coverage using [Roadmap](Roadmap.md); do not rush new controls into the
shipped profiles without fixtures and verification.

## Adding a profile

```yaml
# profiles/server/app-server.yaml
name: app-server
description: Application servers with standard SSH hardening.
inherits:
  - standard
rules: []
```

Profile names are unique across the tree. Inheritance cycles and unknown rule
references are rejected. Validate with `./bin/cnaax profile validate`.

## Adding a handler

Handlers are compiled into the engine. To add one:

1. Add the name to the check or remediation handler dispatch in
   `src/engine.rs`.
2. Implement the observation or action with the filesystem and runner
   abstractions, never with shell interpolation.
3. Add table-driven tests for pass, fail, unsupported, error, and boundary
   cases.
4. Document the parameters and semantics in
   [Rules & Handlers](Rules-and-Handlers.md).
5. Decide how verification behaves. If the handler cannot be verified, do not
   expose it as a remediation.

## Code conventions

- **Policy stays in the engine.** The CLI parses and prints; it does not
  decide whether a change is safe.
- **No shell interpolation.** Call executables with explicit argument slices
  through `src/run.rs`.
- **Atomic mutations.** Writes go through `fsutil::atomic_write`, with modes
  applied explicitly.
- **Backup, apply, verify, roll back.** Preserve the invariant when adding an
  action type.
- **Fail explicitly.** Return errors with path, rule, or profile context; do
  not silently skip malformed data.
- **Honest reporting.** Coverage and grade must never overstate partial
  results; keep human, JSON, and TUI renderers on the same helpers.
- **Keep the dependency surface small.** New crates need a clear
  justification.
- **Tests cover behavior.** Prefer fixture/table-driven tests over
  environment-dependent tests.
- **No secret capture.** Diagnostics must not print file contents that may
  contain credentials.

## Versioning

`Cargo.toml` and `Cargo.lock` carry the crate version; `src/version.rs` and
`VERSION` provide the human release string. Release output, the installer,
and the documentation must agree. Update all of them together, and update the
version mentions in `docs/wiki/build.py` when the displayed version changes.

## Commit checklist

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
sh scripts/dev-check.sh
scripts/package-release.sh
scripts/test-packages.sh dist
python3 docs/wiki/build.py
git diff --check
git status --short
```

The working tree should contain no generated `__pycache__`, no local
binaries, and no unrelated session files. Documentation changes should update
both language trees, even when the Persian text is a faithful translation of
the same structure.

## See also

- [Architecture](Architecture.md) — module responsibilities
- [Rules & Handlers](Rules-and-Handlers.md) — handler contracts
- [Profiles](Profiles.md) — inheritance rules
- [Install & Build](Install-and-Build.md) — installer, packages, and release bundle
- [Roadmap](Roadmap.md) — prioritized coverage opportunities
- [Glossary](Glossary.md) — terminology
