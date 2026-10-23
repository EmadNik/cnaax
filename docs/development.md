# CNAAX Development

## Requirements

- Go 1.24 or newer
- Linux development host
- make

## Build

```sh
make build
```

## Test

```sh
make test
```

## Static analysis

```sh
make fmt
make vet
```

## Adding a rule

1. Create a YAML file under `rules/<category>/`.
2. Use a stable rule ID.
3. Define check behavior.
4. Define remediation only if it can be verified.
5. Define rollback expectations.
6. Add the rule to appropriate profiles.
7. Run validation:

```sh
./bin/cnaax rules validate
./bin/cnaax profile validate
```