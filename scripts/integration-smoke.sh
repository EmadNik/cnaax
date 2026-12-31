#!/bin/sh
# Read-only integration smoke test used by CI and release checks.
#
# Usage: scripts/integration-smoke.sh [path-to-cnaax]
#
# It never mutates host configuration. It exercises version detect, rule and
# profile validation, umask variants, a non-root audit, and safe dry-run
# filtering against the shipped catalog. SSH, firewall, SELinux/AppArmor,
# and backup-mode fixtures are covered by the Rust test suite in CI.
set -eu

ROOT=$(cd "$(dirname "$0")/.." && pwd)
BIN=${1:-$ROOT/target/release/cnaax}
case $BIN in
/*) ;;
*) BIN=$(pwd)/$BIN ;;
esac
[ -x "$BIN" ] || { printf 'integration-smoke.sh: binary not executable: %s\n' "$BIN" >&2; exit 1; }
RULES=${CNAAX_RULES_DIR:-$ROOT/rules}
PROFILES=${CNAAX_PROFILES_DIR:-$ROOT/profiles}

TMP=$(mktemp -d "${TMPDIR:-/tmp}/cnaax-smoke.XXXXXX")
trap 'rm -rf "$TMP"' EXIT HUP INT TERM
chmod 0777 "$TMP"
export NO_COLOR=1

fail() {
	printf 'integration-smoke.sh: %s\n' "$*" >&2
	exit 1
}

"$BIN" version | grep -q 'CNAAX 1\.3' || fail "version output mismatch"
"$BIN" detect --json >"$TMP/detect.json"
grep -q '"os"' "$TMP/detect.json" || fail "detect JSON missing os"
grep -q '"firewall"' "$TMP/detect.json" || fail "detect JSON missing firewall"
grep -q '"ssh"' "$TMP/detect.json" || fail "detect JSON missing ssh"
grep -q '"mac"' "$TMP/detect.json" || fail "detect JSON missing mac"
"$BIN" rules --rules "$RULES" validate >/dev/null
"$BIN" profile --profiles "$PROFILES" validate >/dev/null

for mask in 077 000; do
	mkdir -p "$TMP/home-$mask"
	(
		umask "$mask"
		HOME="$TMP/home-$mask" "$BIN" audit --profile standard --role generic-server \
			--rules "$RULES" --profiles "$PROFILES" --json >"$TMP/audit-$mask.json"
	)
	grep -q '"summary"' "$TMP/audit-$mask.json" || fail "audit JSON missing summary under umask $mask"
	grep -q '"coverage"' "$TMP/audit-$mask.json" || fail "audit JSON missing coverage under umask $mask"
	grep -q '"grade"' "$TMP/audit-$mask.json" || fail "audit JSON missing grade under umask $mask"
done

run_as_unprivileged() {
	label=$1
	shift
	mkdir -p "$TMP/$label-home"
	chmod 0777 "$TMP/$label-home"
	if [ "$(id -u)" -eq 0 ]; then
		if command -v su >/dev/null 2>&1 && id nobody >/dev/null 2>&1; then
			su -s /bin/sh nobody -c "HOME='$TMP/$label-home' NO_COLOR=1 '$BIN' $*"
		else
			HOME="$TMP/$label-home" "$BIN" $*
		fi
	else
		HOME="$TMP/$label-home" "$BIN" $*
	fi
}

run_as_unprivileged audit audit --profile standard --role generic-server \
	--rules "$RULES" --profiles "$PROFILES" --json >"$TMP/audit-nonroot.json"
grep -q '"summary"' "$TMP/audit-nonroot.json" || fail "non-root audit JSON missing summary"

safe_cmd="apply --safe --dry-run --profile standard --role generic-server --rules '$RULES' --profiles '$PROFILES'"
if [ "$(id -u)" -eq 0 ] && command -v su >/dev/null 2>&1 && id nobody >/dev/null 2>&1; then
	run_as_unprivileged safe "$safe_cmd" >"$TMP/safe.txt"
else
	HOME="$TMP/safe-home" "$BIN" apply --safe --dry-run --profile standard \
		--role generic-server --rules "$RULES" --profiles "$PROFILES" >"$TMP/safe.txt"
fi
if grep -qE 'CNAAX-(SSH-001|SSH-002|NET-001)' "$TMP/safe.txt"; then
	fail "unsafe rule leaked into apply --safe --dry-run preview"
fi
if find "$TMP" -path '*/.local/state/cnaax/transactions/*.json' -print | grep -q .; then
	fail "apply --safe --dry-run persisted a transaction"
fi
printf 'integration smoke passed: %s\n' "$BIN"
