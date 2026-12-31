# Server Roles

A server role tells CNAAX what the host is for. Roles do not add or remove
rules from a profile; they decide whether a selected rule is applicable. This
separation lets one `standard` profile serve a web tier and a database tier
without pretending their network requirements are identical.

```sh
cnaax audit --profile standard --role web-server
```

## Known roles

| Role | Intended host |
|------|---------------|
| `generic-server` | Default. A general-purpose Linux server with no specialized network function. |
| `web-server` | HTTP/HTTPS front ends and application servers. |
| `database-server` | Database hosts. |
| `reverse-proxy` | Reverse proxies, load balancers, and ingress tiers. |
| `bastion` | Administrative jump hosts. |
| `container-host` | Hosts running container workloads, where forwarding and CNI behavior differ. |
| `vpn-server` | VPN terminators that legitimately route or forward traffic. |

The default is `generic-server`. The value is matched case-insensitively and
surrounding whitespace is ignored, so `Web-Server` and `web-server` are the
same role. An empty value falls back to the default.

## Strict validation

An unknown role is rejected before any rule is evaluated:

```text
Error: unknown server role "web" (valid roles: generic-server, web-server,
database-server, reverse-proxy, bastion, container-host, vpn-server)
```

This is deliberate. If a typo silently selected no role, role-constrained
rules could become `NOT_APPLICABLE` and the report would look cleaner than
the host. The engine refuses the ambiguity instead.

Role validation applies to `audit`, `verify`, `plan`, `apply`, and the TUI.
`detect`, `history`, `show`, and the data inspection commands do not evaluate
rules and do not need a role.

## How a role is applied

A rule may declare:

```yaml
role_constraints:
  allowed:
    - generic-server
    - web-server
    - bastion
  excluded:
    - container-host
```

Evaluation proceeds in this order:

1. If `allowed` is non-empty, the selected role must appear in it.
2. If the role appears in `excluded`, the rule is not applicable even when it
   is also allowed.
3. Otherwise the rule applies.

A mismatch produces `NOT_APPLICABLE` with the reason recorded in `details`.
The result remains visible in the report and contributes no score penalty.

## Applicability of the shipped catalog

Seven controls have no role constraints and therefore apply to every role:
`CNAAX-USR-001`, `CNAAX-SUDO-001`, `CNAAX-FS-001`, `CNAAX-FS-002`,
`CNAAX-SVC-001`, `CNAAX-LOG-001`, and `CNAAX-FW-001`.

The SSH controls (`CNAAX-SSH-001` through `CNAAX-SSH-004`) are allowed only
for `generic-server`, `web-server`, `database-server`, `reverse-proxy`, and
`bastion`.

`CNAAX-NET-001` (IPv4 forwarding) is excluded for `container-host`,
`vpn-server`, and `reverse-proxy`.

The resulting full-catalog applicability:

| Role | Applicable controls | Not applicable |
|------|--------------------:|----------------|
| `generic-server` | 12 | — |
| `web-server` | 12 | — |
| `database-server` | 12 | — |
| `bastion` | 12 | — |
| `reverse-proxy` | 11 | `NET-001` |
| `container-host` | 7 | SSH controls, `NET-001` |
| `vpn-server` | 7 | SSH controls, `NET-001` |

This table describes rule-level applicability with `--profile all`. A profile
selects a subset first, so the counts in a real run can be lower. For example,
`--profile container-host --role container-host` selects ten rules and
evaluates seven; the three SSH rules in that profile are `NOT_APPLICABLE`.

## Why container hosts differ

Container hosts commonly enable IP forwarding and manage firewall rules
through the container runtime. Disabling forwarding blindly would break pod
networking, and SSH controls are excluded because many container hosts are
managed through an orchestrator rather than direct SSH. Rather than guess,
CNAAX reports those controls as not applicable and leaves the decision to an
operator who knows the platform.

## Why reverse proxies exclude forwarding

A reverse proxy may terminate or route traffic in ways that require
forwarding, depending on the deployment. The shipped catalog takes the
conservative path: `NET-001` is not applied to `reverse-proxy`, and the
operator can add a custom rule or profile if the host is a pure HTTP proxy
that should have forwarding disabled.

## Choosing a role

Choose the narrowest role that describes the host's primary function:

- A host running both a web front end and a database should use
  `generic-server` or a custom rule set; CNAAX does not model multi-role hosts.
- A jump host should be `bastion`, even if it also runs a web service.
- A Kubernetes node is `container-host`, not `generic-server`, because
  forwarding and SSH expectations differ.
- A WireGuard or OpenVPN endpoint is `vpn-server`.
- When unsure, use `generic-server` and read the `NOT_APPLICABLE` reasons in
  the report. They tell you exactly which constraints were skipped.

## See also

- [Rules & Handlers](Rules-and-Handlers.md) — `role_constraints` syntax
- [Profiles](Profiles.md) — selection before applicability
- [Rule Catalog](Rule-Catalog.md) — per-rule constraints
- [CLI Reference](CLI-Reference.md) — `--role` parsing and errors
