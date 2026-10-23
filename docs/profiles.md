# CNAAX Profiles

Profiles select rules.

Profiles are data-driven.

Profiles support inheritance.

Profiles must not contain engine logic.

Example:

```yaml
name: standard
inherits:
  - basic
rules:
  - CNAAX-SSH-001
```