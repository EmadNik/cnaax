# CNAAX Architecture

CNAAX is separated into layers:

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

## Core packages

- `cmd/cnaax`: CLI entrypoint
- `internal/app`: command orchestration
- `internal/engine`: rule lifecycle and transaction engine
- `internal/model`: shared structured types
- `internal/rules`: YAML rule loading
- `internal/policy`: profile loading and resolution
- `internal/sysinfo`: system discovery
- `internal/fsutil`: filesystem abstraction
- `internal/run`: command execution abstraction

## Design constraints

- No shell interpolation.
- Prefer explicit command argument boundaries.
- Prefer atomic configuration writes.
- Backup before mutation.
- Verify after mutation.
- Rollback on verification failure.
- Failures must be explicit.