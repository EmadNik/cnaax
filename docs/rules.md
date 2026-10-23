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