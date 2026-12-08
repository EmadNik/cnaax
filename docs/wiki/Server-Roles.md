<p align="center">
  <a href="index.html">
    <img src="assets/cnaax-logo.png" alt="CNAAX — Security Audit &amp; Hardening" width="420">
  </a>
</p>

<p align="center">
  <strong>CNAAX Wiki</strong> ·
  <a href="index.html">Home</a> ·
  <a href="fa/Server-Roles.md" lang="fa" dir="rtl">فارسی</a>
</p>

---

# Server Roles

A role describes what kind of server is being audited. Roles let rules stand
down where they would break the server's purpose — a NAT/VPN gateway
legitimately forwards packets, so a "disable ip_forward" rule must not flag
or remediate it.

## Valid roles

| Role | Documented in rules as |
|------|------------------------|
| `generic-server` | default role; allowed by the SSH rules |
| `web-server` | allowed by the SSH rules |
| `database-server` | allowed by the SSH rules |
| `reverse-proxy` | allowed by the SSH rules; excluded by the ip_forward rule |
| `bastion` | allowed by the SSH rules |
| `container-host` | allowed only by rules without an allowlist; excluded by the ip_forward rule |
| `vpn-server` | excluded by the ip_forward rule |

Role matching is case-insensitive; the default is `generic-server`.

## Constraint semantics

Per rule, in `role_constraints`:

- `allowed` — if set, the role **must** be in this list.
- `excluded` — the role must not be in this list.

Both are checked after platform support and before requirements. A rule that
does not match is reported as `NOT_APPLICABLE` with the details string
"Rule is not applicable to the selected server role." — it is visible in
reports and JSON, never hidden.

```yaml
role_constraints:
  allowed:  [generic-server, web-server, database-server, reverse-proxy, bastion]
  excluded: [container-host, vpn-server]
```

If `allowed` is absent, the rule is eligible for every role except those in
`excluded`. If both are absent, the rule is role-neutral.

## Validation

Unknown roles are **rejected with an error** before evaluation:

```console
$ cnaax audit --role webserver
Error: unknown server role "webserver" (valid roles: generic-server, web-server,
database-server, reverse-proxy, bastion, container-host, vpn-server)
```

This is deliberate. If a typo silently degraded concealment — marking
role-constrained rules NOT_APPLICABLE — an audit would look better without
being any safer. The strict error trades convenience for reporting honesty.

## Interaction with profiles

Profiles and roles are orthogonal:

- **Profiles** answer "which controls do we consider?" (rule sets, usually
  mirrored to the organization's intent for a server class).
- **Roles** answer "may this control apply to this server?" per rule.

They are not cross-checked: `--profile database --role bastion` is your call
and audited as stated. Role profiles such as `profiles/server/web.yaml`
exist as convenient starting points; applying role constraints inside rules
keeps enforcement in one, data-driven place.

## Choosing a role

| Server purpose | Suggested role |
|----------------|----------------|
| Unknown or mixed | `generic-server` |
| HTTP/HTTPS application host | `web-server` |
| Database host | `database-server` |
| Reverse proxy / load balancer | `reverse-proxy` |
| Administrative jump host | `bastion` |
| Container runtime host | `container-host` |
| VPN / NAT gateway | `vpn-server` |

When in doubt, use `generic-server`; the report will tell you which controls
were considered inapplicable and why.

## See also

- [Profiles](Profiles.md) — rule selection
- [Rule Catalog](Rule-Catalog.md) — role constraints per rule
- [CLI Reference](CLI-Reference.md) — `--role` flag
