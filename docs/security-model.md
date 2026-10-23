# CNAAX Security Model

CNAAX is a privileged security tool.

Its own security is a first-class concern.

## Principles

- least privilege where possible
- explicit privilege requirements
- no untrusted shell execution
- strict validation of rule data
- safe temporary files
- restricted backup permissions
- atomic writes where practical
- backup before mutation
- verification after mutation
- rollback on failure
- conservative failure behavior

## Lockout protection

SSH changes that may remove administrative access require confirmation.

CNAAX uses heuristics such as:

- current administrative user
- presence of authorized_keys
- selected SSH restriction
- role context

## Role validation

CNAAX rejects unknown server roles before any evaluation. A misspelled role
must not silently mark role-constrained rules as NOT_APPLICABLE and weaken
the audit.

## Rule of restriction

Permission remediation only removes access. CNAAX never widens file
permissions to reach an advertised mode.

This is a risk-reduction mechanism, not a guarantee.