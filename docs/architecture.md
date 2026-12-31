# CNAAX Architecture

CNAAX is a coined project name, not an acronym. CNAAX is separated into layers:

```text
UI
 ↓
Application layer
 ↓
Policy / Rule Engine
 ↓
System abstractions
 ↓
Linux
```

The CLI does not make security decisions.

The engine owns:

- rule evaluation
- applicability
- planning
- backup
- remediation
- verification
- rollback

## Core modules

- `src/main.rs`: CLI entrypoint, flag parsing, dispatch
- `src/app.rs`: command orchestration, safety filter, reporting, locking
- `src/engine.rs`: rule lifecycle and transaction engine
- `src/model.rs`: shared structured types
- `src/rules.rs`: YAML rule loading
- `src/policy.rs`: profile loading and resolution
- `src/sysinfo.rs`: system discovery
- `src/fsutil.rs`: filesystem abstraction
- `src/run.rs`: command execution abstraction
- `src/ui/` and `src/tui/`: terminal rendering and read-only dashboard
- `src/version.rs`: version string
- `src/ui/` and `src/tui/` are read-only presentation layers; no layer above
  the engine makes safety decisions.

See the visual documentation in [`docs/wiki/Architecture.md`](wiki/Architecture.md)
for the full evaluation, planning, apply, and trust-boundary details.

## Design constraints

- No shell interpolation.
- Prefer explicit command argument boundaries.
- Prefer atomic configuration writes.
- Backup before mutation.
- Verify after mutation.
- Rollback on verification failure.
- Failures must be explicit.
