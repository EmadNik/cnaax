# CNAAX Rollback

CNAAX rollback restores backups created during a transaction.

Rollback is transaction-scoped.

It does not attempt to reverse arbitrary system changes made outside CNAAX.

If rollback fails, CNAAX reports:

```text
ROLLBACK_FAILED
```

Rollback failures are not hidden.