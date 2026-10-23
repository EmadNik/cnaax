# CNAAX Rollback

CNAAX rollback restores backups created during a transaction.

Rollback is transaction-scoped.

Files that did not exist before a transaction and were created by it (for
example an SSH drop-in or a sysctl configuration file) are removed by
rollback, so rolling back a transaction restores the previous system state.

It does not attempt to reverse arbitrary system changes made outside CNAAX.

If rollback fails, CNAAX reports:

```text
ROLLBACK_FAILED
```

Rollback failures are not hidden.