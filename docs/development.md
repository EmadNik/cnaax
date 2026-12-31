# CNAAX Development

## Requirements

- A current stable Rust toolchain with `rustfmt` and `clippy`
- Linux development host
- make

All build and test commands use the locked dependency graph (`--locked`).

## Build

```sh
make build
```

## Test

```sh
make test
sh scripts/test.sh
sh scripts/dev-check.sh
```

## Static analysis

```sh
make fmt
make vet
```

## Adding a rule

1. Create `rules/<category>/CNAAX-<CAT>-<NNN>.yaml`.
2. Use an existing check/remediation handler unless adding engine code and
   tests.
3. Add the rule ID to the relevant profiles.
4. Validate with `./bin/cnaax rules validate` and
   `./bin/cnaax profile validate`.
5. Document the control in the rule catalog and rule handler reference.

Release artifacts (`.tar.gz`, `.deb`, and `.rpm`) are built reproducibly with
`scripts/package-release.sh`, install-tested in containers with
`scripts/test-packages.sh`, and described in
[`docs/release/INSTALL.md`](release/INSTALL.md). See
[`docs/wiki/Development.md`](wiki/Development.md) for the full development
workflow, CI matrix, and documentation build.
