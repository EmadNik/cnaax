# CNAAX Rules

A rule is a structured security control.

Rule IDs are immutable.

Rules are written in YAML.

Each rule must define:

- ID
- name
- description
- category
- severity
- change risk
- check handler

Rules may define:

- remediation handler
- verification handler
- rollback handler
- role constraints
- platform constraints
- dependencies
- conflicts
- lockout risk

## Severity

Severity describes the security impact of a finding.

## Change risk

Change risk describes operational danger caused by applying the remediation.

These are separate concepts.

## File permission comparison

The `file.permission` check accepts a `compare` parameter:

- `equals` (default): the file mode must exactly match the expected mode.
- `restrictive`: the file must not grant any permission beyond the expected
  mode. Modes at least as restrictive as the expectation are compliant.

CNAAX never widens permissions. For restrictive rules the remediation applies
the intersection of the current and the advertised mode, so a file that is
already tighter than the rule expects (for example `/etc/shadow` with mode
0000) is left untouched.