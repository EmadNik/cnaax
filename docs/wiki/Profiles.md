# Profiles

Profiles are named rule collections. They are pure data — no engine logic —
and support inheritance. Profiles live in the profiles directory; server-role
profiles sit in the `server/` subdirectory.

## Resolution

Selecting profile `P` resolves:

1. every ancestor in `inherits` (recursively, cycle-safe)
2. then `P`'s own `rules`

in that order, deduplicated, preserving order. Every referenced rule must
exist, or `audit`/`plan`/`apply` fail with an explicit error. Unknown profile
names also fail explicitly — `plan --profile nonexistent` never silently
audits something else. The special name `all` (case-insensitive) selects
every loaded rule.

## Shipped profiles

| Profile | Inherits | Own rules |
|---------|----------|-----------|
| `basic` | — | USR-001, SUDO-001, FS-001, FS-002, SVC-001, LOG-001 |
| `standard` | basic | SSH-001, SSH-003, SSH-004, NET-001, FW-001 |
| `strict` | standard | SSH-002 |
| `high-security` | strict | — (everything strict contains) |
| `web` | standard | — |
| `database` | standard | — |
| `proxy` | standard | — |
| `bastion` | strict | — |
| `container-host` | basic | SSH-001, SSH-003, SSH-004, FW-001 |

Effective rule sets: `basic` = 6 rules, `standard` = 11, `strict` =
`high-security` = 12, `container-host` = 10.

Note: `container-host` includes CNAAX-SSH-001, whose allowed-role list does
not contain `container-host` — so under `--role container-host` that rule is
honestly reported as `NOT_APPLICABLE` instead of silently dropped.

## Creating profiles

```yaml
# profiles/custom/my-server.yaml
name: my-server
description: >
  Baseline plus the controls our servers need.
inherits:
  - standard
rules:
  - CNAAX-SUDO-001
  # add more IDs
```

- Names must be unique across all profile files.
- Nothing is removed by inheritance: a child only adds rules.

Validate at any time:

```sh
./bin/cnaax profile validate
./bin/cnaax audit --profile my-server --role web-server
```

## Profiles vs roles

Profiles choose **which rules** are considered; roles choose **whether a
given rule applies to this server type**. Read more in
[Server Roles](Server-Roles.md).
