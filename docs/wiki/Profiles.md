# Profiles

A profile is a named selection of rules. Profiles make the catalog operable:
operators choose a posture by intent (`standard`, `strict`, `web`) instead of
listing control IDs on every command.

```yaml
name: standard

description: >
  Standard server security posture suitable for many production systems.

inherits:
  - basic

rules:
  - CNAAX-SSH-001
  - CNAAX-SSH-003
  - CNAAX-SSH-004
  - CNAAX-NET-001
  - CNAAX-FW-001
```

Profiles live in the profiles directory (`profiles/` by default), which is
searched recursively. Each `.yaml` or `.yml` file defines one profile.

## Resolution model

`--profile NAME` resolves as follows:

1. `NAME` is empty or case-insensitively equals `all`: every loaded rule is
   selected, sorted by rule ID.
2. Otherwise the profile is looked up by exact, case-sensitive name.
3. Parents listed in `inherits` are resolved first, depth-first, in the order
   written.
4. The profile's own rules are appended in file order.
5. Duplicate rule IDs are ignored after the first occurrence.

Inheritance is cumulative, not overriding. A child cannot remove a rule that
a parent selected; use a different profile when the posture differs. The
shipped `standard` profile, for example, contains six rules from `basic` plus
five of its own.

Resolution is validated before use. A missing parent, an unknown rule
reference, or a cycle aborts the command with an error. Nothing is silently
skipped.

## Shipped profiles

| Profile | Inherits | Own rules | Resolved | Intended use |
|---------|----------|-----------|----------|--------------|
| `basic` | — | 6 | 6 | Conservative baseline with low operational risk. |
| `standard` | `basic` | 5 | 11 | Default posture for general production servers. |
| `strict` | `standard` | 1 | 12 | Managed servers with key-based SSH access. |
| `high-security` | `strict` | 0 | 12 | Alias posture for controlled environments; same rules as strict. |
| `web` | `standard` | 0 | 11 | General web servers. |
| `database` | `standard` | 0 | 11 | Database servers. |
| `proxy` | `standard` | 0 | 11 | Reverse proxies and load balancers. |
| `bastion` | `strict` | 0 | 12 | Administrative jump hosts. |
| `container-host` | `basic` | 4 | 10 | Container hosts; excludes IPv4 forwarding. |

Role constraints still apply after selection. `container-host` selects
`CNAAX-SSH-001`, `CNAAX-SSH-003`, and `CNAAX-SSH-004`, but those rules allow
only generic, web, database, reverse-proxy, and bastion roles. Auditing with
`--profile container-host --role container-host` therefore reports them as
`NOT_APPLICABLE`. This is intentional: a profile is a rule set, while a role
is an applicability boundary.

## Commands

```sh
cnaax profile list
cnaax profile list --json
cnaax profile validate
cnaax audit --profile strict --role generic-server
cnaax plan --profile all --dry-run
```

`profile list` shows each profile's description and rule count. In JSON the
output is an object keyed by profile name; each value contains `name`,
`description`, `inherits`, and `rules`.

`profile validate` loads the rule catalog, loads every profile, and resolves
each one. It fails if any profile references a rule that is not loaded, if a
parent is missing, if a name is duplicated, or if inheritance is circular.
It does not modify anything.

`--profile all` bypasses profiles entirely. It is useful for catalog-wide
audits and for validating a new rule, but it is rarely the right choice for
day-to-day posture because it selects controls that may not fit the host's
role.

## Validation rules

A profile is rejected when:

- `name` is empty;
- two files define the same name;
- `inherits` names a profile that does not exist;
- `rules` names a rule that is not loaded;
- inheritance forms a cycle, directly or indirectly.

A profile is accepted when:

- it inherits rules that are also inherited elsewhere (deduplicated);
- it lists the same rule twice (deduplicated, not an error);
- it defines no rules of its own and relies entirely on inheritance;
- its name contains dots, dashes, or mixed case (names are exact strings).

Empty entries in `rules` are ignored. Whitespace around rule IDs is trimmed.

## Designing a profile

A profile should encode a posture, not a host. Keep these principles:

1. **Start from a parent.** Inherit `basic` or `standard` and add only what
   the posture requires. Duplicating the parent's list makes drift likely.
2. **Do not fight role constraints.** If a control is excluded for a role,
   adding it to the role's profile produces `NOT_APPLICABLE`, not coverage.
3. **Respect lockout risk.** Adding `CNAAX-SSH-002` to a profile means every
   apply run will require a confirmation for it. That is appropriate only
   when key access is already proven.
4. **Keep names stable.** Profiles are referenced by operators and scripts;
   renaming one breaks both.
5. **Validate both trees.** `cnaax profile validate` catches dangling
   references, but only `cnaax rules validate` catches a malformed new rule
   before profiles are resolved.

## Adding a profile

```yaml
# profiles/server/app-server.yaml
name: app-server

description: >
  Application servers with standard SSH hardening but no forwarding changes.

inherits:
  - standard

rules: []
```

The file is picked up on the next command; there is no registry to update.
Run `cnaax profile validate` and then a dry run:

```sh
cnaax profile validate
cnaax audit --profile app-server --role generic-server
cnaax plan --profile app-server --dry-run
```

## Relationship to rules

Rule files also carry a `profiles` list. That field is declarative metadata
for readers and the TUI; selection is driven exclusively by the profile
files. When adding a rule to a profile, edit the profile, not the rule's
metadata, and keep both consistent for documentation.

## See also

- [Rules & Handlers](Rules-and-Handlers.md) — rule validation and handlers
- [Rule Catalog](Rule-Catalog.md) — which rules each profile selects
- [Server Roles](Server-Roles.md) — applicability after selection
- [CLI Reference](CLI-Reference.md) — `--profile` behavior
