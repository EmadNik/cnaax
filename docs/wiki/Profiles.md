<p align="center">
  <a href="index.html">
    <img src="assets/cnaax-logo.png" alt="CNAAX — Security Audit &amp; Hardening" width="420">
  </a>
</p>

<p align="center">
  <strong>CNAAX Wiki</strong> ·
  <a href="index.html">Home</a> ·
  <a href="fa/Profiles.md" lang="fa" dir="rtl">فارسی</a>
</p>

---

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

```sh
cnaax audit --profile standard
cnaax audit --profile all
cnaax plan --profile high-security --dry-run
```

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

Effective rule sets:

| Profile | Rules | Notes |
|---------|-------|-------|
| `basic` | 6 | Lowest-risk baseline. |
| `standard` | 11 | Adds SSH hardening, forwarding, firewall detection. |
| `strict` | 12 | Adds `PasswordAuthentication no`. |
| `high-security` | 12 | Same set as strict. |
| `web` | 11 | Standard set. |
| `database` | 11 | Standard set. |
| `proxy` | 11 | Standard set. |
| `bastion` | 12 | Strict set. |
| `container-host` | 10 | Basic + four standard rules; network exclusions apply by role. |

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
- Inheritance cycles are detected and rejected.
- A profile may live in a subdirectory; loading is recursive.

Validate at any time:

```sh
./bin/cnaax profile validate
./bin/cnaax audit --profile my-server --role web-server
```

## Profiles vs roles

Profiles choose **which rules** are considered; roles choose **whether a
given rule applies to this server type**. They are orthogonal and not
cross-checked:

```sh
# valid: the profile selects rules, the role filters applicability
cnaax audit --profile database --role bastion
```

Read more in [Server Roles](Server-Roles.md).

## Operational guidance

| Goal | Start with |
|------|------------|
| First deployment, minimal risk | `basic` |
| General production server | `standard` |
| Managed server with SSH keys | `strict` |
| Controlled, high-assurance environment | `high-security` |
| Role-specific server | the matching `server/` profile |

> Profiles are starting points, not compliance certificates. Review the
> effective rule set with `cnaax profile list` before applying anything.

## See also

- [Rule Catalog](Rule-Catalog.md) — what each rule does
- [Server Roles](Server-Roles.md) — role semantics
- [CLI Reference](CLI-Reference.md) — `--profile` behavior
