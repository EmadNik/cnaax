<p align="center">
  <a href="index.html">
    <img src="assets/cnaax-logo.png" alt="CNAAX — Security Audit &amp; Hardening" width="420">
  </a>
</p>

<p align="center">
  <strong>CNAAX Wiki</strong> ·
  <a href="index.html">Home</a> ·
  <a href="fa/Development.md" lang="fa" dir="rtl">فارسی</a>
</p>

---

# Development

## Requirements

- Go 1.24 or newer
- Linux development host (the engine targets Linux; tests use fakes where
  possible)
- `make`
- POSIX `sh` for the installer and check scripts

The only Go dependency is `gopkg.in/yaml.v3`. The project intentionally
avoids a large dependency tree; the TUI and terminal styling are implemented
with the standard library and raw ANSI/termios.

## Repository layout

```text
cmd/cnaax/           CLI entrypoint and command dispatch
internal/app/        orchestration, locking, printing
internal/engine/     evaluation, planning, apply, verify, rollback
internal/model/      shared types and canonical enums
internal/rules/      YAML rule loader
internal/policy/     profile loader and inheritance
internal/sysinfo/    system discovery
internal/fsutil/     atomic filesystem abstraction
internal/run/        command runner abstraction
internal/ui/         CLI theming and rendering
internal/tui/        interactive dashboard
internal/version/    version string
rules/               shipped rule YAML
profiles/            shipped profile YAML
schemas/             data schemas
scripts/             install, uninstall, checks
docs/wiki/           this documentation (English + Persian)
```

## Build and test

```sh
make build     # bin/cnaax
make test      # go test ./...
make fmt       # gofmt -w .
make vet       # go vet ./...
make clean     # remove bin/
```

Full checks:

```sh
sh scripts/test.sh        # formatting check + vet + tests
sh scripts/dev-check.sh   # build + vet + tests + rule/profile validation
```

`scripts/test.sh` exits non-zero if any file needs formatting. Keep the tree
`gofmt`-clean before committing.

## Adding a rule

1. Create `rules/<category>/CNAAX-<CAT>-<NNN>.yaml`.
2. Use a stable, unique ID.
3. Define the check handler and parameters.
4. Define remediation only if the result can be verified.
5. Fill in severity, change risk, lockout risk, impact, and confirmation.
6. Add the rule to the appropriate profiles.
7. Validate:

```sh
make build
./bin/cnaax rules validate
./bin/cnaax profile validate
./bin/cnaax audit --profile all --json > /tmp/audit.json
```

8. Document it in [Rule Catalog](Rule-Catalog.md) and, if it introduces a new
   behavior, in [Rules & Handlers](Rules-and-Handlers.md).

## Adding a profile

```yaml
# profiles/custom/my-server.yaml
name: my-server
description: Baseline plus the controls our servers need.
inherits:
  - standard
rules:
  - CNAAX-SUDO-001
```

Profile names are globally unique; inheritance cycles are rejected. Validate
with `./bin/cnaax profile validate`.

## Code conventions

- Keep policy out of the CLI; handlers belong to the engine.
- No shell interpolation. Use the runner abstraction with explicit argument
  slices.
- Mutations go through `fsutil` atomic writes.
- Back up before mutating; verify after; roll back on failure.
- Return explicit errors with context; do not silently skip.
- Add table-driven tests near the package under test.
- Update this wiki when behavior, flags, or data formats change.

## Documentation conventions

- English pages live in `docs/wiki/*.md`.
- Persian pages live in `docs/wiki/fa/*.md` and mirror the English structure.
- Both versions must be updated in the same change.
- The visual hub is `docs/wiki/index.html` with shared `assets/wiki.css` and
  `assets/wiki.js`.
- Internal links are relative; keep them working from both language trees.
- Use the palette `#080808` / `#FAF0DF`; do not introduce new brand colors.

## Versioning

`internal/version/version.go` is the single source of truth; `VERSION` mirrors
it. Update both and the docs when releasing.

## See also

- [Architecture](Architecture.md) — package responsibilities
- [Rules & Handlers](Rules-and-Handlers.md) — schema details
- [Profiles](Profiles.md) — inheritance rules
- [Install & Build](Install-and-Build.md) — installer internals
