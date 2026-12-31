#!/bin/sh
# Install-test the CNAAX release artifacts in clean distribution containers.
#
# Usage: scripts/test-packages.sh [DIST_DIR]
#
# DIST_DIR defaults to ./dist. The directory must contain SHA256SUMS, the
# tar.gz bundle, the .deb package, the .rpm package, and the PROVENANCE file
# produced by scripts/package-release.sh.
#
# The script builds a synthetic newer-version package pair from the bundled
# binary so it can exercise package upgrade and rollback as well as install,
# non-root use, read-only audits, and removal. It uses podman or docker
# (override with CNAAX_CONTAINER_RUNTIME). Everything runs inside throwaway
# containers; host configuration and host package databases are never
# modified.

set -eu

ROOT=$(cd "$(dirname "$0")/.." && pwd)
DIST=${1:-$ROOT/dist}
case $DIST in
/*) ;;
*) DIST=$(pwd)/$DIST ;;
esac
[ -d "$DIST" ] || { printf 'test-packages.sh: distribution directory not found: %s\n' "$DIST" >&2; exit 1; }
DIST=$(cd "$DIST" && pwd)

if [ -n "${CNAAX_CONTAINER_RUNTIME:-}" ]; then
	RUNTIME=$CNAAX_CONTAINER_RUNTIME
elif command -v podman >/dev/null 2>&1 && podman info >/dev/null 2>&1; then
	RUNTIME=podman
elif command -v docker >/dev/null 2>&1 && docker info >/dev/null 2>&1; then
	RUNTIME=docker
else
	printf 'test-packages.sh: no working podman or docker runtime found\n' >&2
	exit 1
fi

fail() {
	printf 'test-packages.sh: %s\n' "$*" >&2
	exit 1
}

find_one() {
	dir=$1
	file_glob=$2
	label=$3
	found=$(find "$dir" -maxdepth 1 -type f -name "$file_glob" -print)
	count=$(printf '%s\n' "$found" | grep -c . || true)
	[ "$count" -eq 1 ] || fail "expected exactly one $label artifact in $dir"
	printf '%s\n' "$found"
}

for tool in tar sha256sum; do
	command -v "$tool" >/dev/null 2>&1 || fail "required host tool not found: $tool"
done
[ -x "$ROOT/scripts/package-release.sh" ] ||
	fail "missing packager: $ROOT/scripts/package-release.sh"
for tool in dpkg-deb rpmbuild; do
	command -v "$tool" >/dev/null 2>&1 ||
		fail "required host packaging tool not found: $tool (needed for the upgrade test)"
done

TARBALL=$(find_one "$DIST" 'cnaax-*-linux-x86_64.tar.gz' 'tar.gz')
DEB=$(find_one "$DIST" 'cnaax_*_amd64.deb' 'Debian package (.deb)')
RPM=$(find_one "$DIST" 'cnaax-*.x86_64.rpm' 'RPM package (.rpm)')
PROVENANCE=$(find_one "$DIST" '*.PROVENANCE' 'PROVENANCE')

BASE_VERSION=$(sed -n 's/^version=//p' "$PROVENANCE" | head -n 1)
[ -n "$BASE_VERSION" ] || fail "PROVENANCE has no version field: $PROVENANCE"
PACKAGE_RELEASE=$(sed -n 's/^package_release=//p' "$PROVENANCE" | head -n 1)
[ -n "$PACKAGE_RELEASE" ] || PACKAGE_RELEASE=1
HUMAN_VERSION=$(tr -d '\r\n' <"$ROOT/VERSION")
case $HUMAN_VERSION in
*"CNAAX "*) ;;
*) fail "VERSION must start with CNAAX: $HUMAN_VERSION" ;;
esac
BASE_PKG_VERSION="${BASE_VERSION}-${PACKAGE_RELEASE}"
if [ -n "${CNAAX_UPGRADE_VERSION:-}" ]; then
	UPGRADE_VERSION=$CNAAX_UPGRADE_VERSION
else
	UPGRADE_VERSION=$(printf '%s\n' "$BASE_VERSION" |
		awk -F. 'BEGIN { OFS = "." } { $NF = $NF + 1; print }')
fi
[ -n "$UPGRADE_VERSION" ] || fail "cannot determine synthetic upgrade version"
[ "$UPGRADE_VERSION" != "$BASE_VERSION" ] ||
	fail "upgrade version must differ from base version $BASE_VERSION"
UPGRADE_PKG_VERSION="${UPGRADE_VERSION}-${PACKAGE_RELEASE}"

WORK_DIR=""
CURRENT=""
cleanup() {
	if [ -n "$CURRENT" ]; then
		"$RUNTIME" rm -f "$CURRENT" >/dev/null 2>&1 || true
	fi
	if [ -n "$WORK_DIR" ]; then
		rm -rf "$WORK_DIR"
	fi
}
trap cleanup EXIT HUP INT TERM
WORK_DIR=$(mktemp -d "${TMPDIR:-/tmp}/cnaax-pkgtest.XXXXXX")

printf 'Verifying SHA256SUMS...\n'
(
	cd "$DIST"
	sha256sum -c SHA256SUMS
)

printf 'Building synthetic upgrade packages for %s...\n' "$UPGRADE_VERSION"
mkdir -p "$WORK_DIR/extract"
tar -xzf "$TARBALL" -C "$WORK_DIR/extract"
UPGRADE_BINARY=$(find "$WORK_DIR/extract" -type f -path '*/bin/cnaax' | head -n 1)
[ -n "$UPGRADE_BINARY" ] && [ -x "$UPGRADE_BINARY" ] ||
	fail "bundled release binary not found in $TARBALL"
UPGRADE_DIST="$WORK_DIR/upgrade-dist"
"$ROOT/scripts/package-release.sh" \
	--skip-build \
	--binary "$UPGRADE_BINARY" \
	--version "$UPGRADE_VERSION" \
	--formats deb,rpm \
	--output "$UPGRADE_DIST" >/dev/null
[ -f "$UPGRADE_DIST/cnaax_${UPGRADE_PKG_VERSION}_amd64.deb" ] ||
	fail "synthetic upgrade .deb was not built"
[ -f "$UPGRADE_DIST/cnaax-${UPGRADE_PKG_VERSION}.x86_64.rpm" ] ||
	fail "synthetic upgrade .rpm was not built"
(
	cd "$UPGRADE_DIST"
	sha256sum -c SHA256SUMS >/dev/null
)

start_container() {
	image=$1
	name="cnaax-pkg-test-$$"
	CURRENT=$name
	"$RUNTIME" rm -f "$name" >/dev/null 2>&1 || true
	set -- -d --name "$name"
	if [ "$RUNTIME" = podman ]; then
		set -- "$@" --security-opt label=disable
	fi
	"$RUNTIME" run "$@" \
		-v "$DIST:/pkg:ro" \
		-v "$UPGRADE_DIST:/upgrade:ro" \
		"$image" sleep 3600 >/dev/null
}

stop_container() {
	"$RUNTIME" rm -f "$CURRENT" >/dev/null 2>&1 || true
	CURRENT=""
}

container_exec() {
	"$RUNTIME" exec \
		-e "CNAAX_TEST_BASE_VERSION=$BASE_VERSION" \
		-e "CNAAX_TEST_PACKAGE_RELEASE=$PACKAGE_RELEASE" \
		-e "CNAAX_TEST_BASE_PKG_VERSION=$BASE_PKG_VERSION" \
		-e "CNAAX_TEST_UPGRADE_VERSION=$UPGRADE_VERSION" \
		-e "CNAAX_TEST_UPGRADE_PKG_VERSION=$UPGRADE_PKG_VERSION" \
		-e "CNAAX_TEST_HUMAN_VERSION=$HUMAN_VERSION" \
		"$CURRENT" sh -c "$1"
}

container_exec_nonroot() {
	"$RUNTIME" exec --user 65534:65534 "$CURRENT" \
		env HOME=/tmp/cnaax-test-home NO_COLOR=1 "$@"
}

check_common_installed() {
	container_exec '
set -eu
mkdir -p /tmp/cnaax-test-home
chmod 0777 /tmp/cnaax-test-home
test -x /usr/bin/cnaax
test -f /usr/share/cnaax/rules/ssh/CNAAX-SSH-001.yaml
test -f /usr/share/cnaax/profiles/standard.yaml
stderr=$(NO_COLOR=1 /usr/bin/cnaax version 2>&1 >/dev/null)
test -z "$stderr"
[ "$(NO_COLOR=1 /usr/bin/cnaax version)" = "$CNAAX_TEST_HUMAN_VERSION" ]
NO_COLOR=1 /usr/bin/cnaax rules validate >/dev/null
NO_COLOR=1 /usr/bin/cnaax profile validate >/dev/null
NO_COLOR=1 /usr/bin/cnaax audit --profile standard --role generic-server --json >/tmp/cnaax-audit-root.json
grep -q "\"score\"" /tmp/cnaax-audit-root.json
grep -q "\"grade\"" /tmp/cnaax-audit-root.json
grep -q "\"coverage\"" /tmp/cnaax-audit-root.json
test -d /var/lib/cnaax/transactions
'
	container_exec_nonroot /usr/bin/cnaax version | grep -qxF "$HUMAN_VERSION" ||
		fail "non-root version failed in $CURRENT"
	container_exec_nonroot /usr/bin/cnaax profile validate >/dev/null ||
		fail "non-root profile validation failed in $CURRENT"
	container_exec_nonroot /usr/bin/cnaax audit --profile standard --role generic-server --json >"$WORK_DIR/nonroot.json" ||
		fail "non-root audit failed in $CURRENT"
	grep -q '"grade"' "$WORK_DIR/nonroot.json" ||
		fail "non-root audit JSON missing grade in $CURRENT"
	container_exec '
set -eu
test -d /tmp/cnaax-test-home/.local/state/cnaax/transactions
test -d /var/lib/cnaax/transactions
'
}

check_tar_install() {
	container_exec '
set -eu
mkdir -p /tmp/cnaax-tar
tar -xzf /pkg/cnaax-*-linux-x86_64.tar.gz -C /tmp/cnaax-tar
bundle=$(find /tmp/cnaax-tar -mindepth 1 -maxdepth 1 -type d | head -n 1)
cd "$bundle"
./scripts/install.sh --prefix /tmp/cnaax-tar-prefix --state-dir /tmp/cnaax-tar-state >/tmp/cnaax-tar-install.log
[ "$(/tmp/cnaax-tar-prefix/bin/cnaax version)" = "$CNAAX_TEST_HUMAN_VERSION" ]
CNAAX_RULES_DIR=/tmp/cnaax-tar-prefix/share/cnaax/rules /tmp/cnaax-tar-prefix/bin/cnaax rules validate >/dev/null
CNAAX_PROFILES_DIR=/tmp/cnaax-tar-prefix/share/cnaax/profiles /tmp/cnaax-tar-prefix/bin/cnaax profile validate >/dev/null
./scripts/uninstall.sh --state-dir /tmp/cnaax-tar-state --purge --yes >/tmp/cnaax-tar-uninstall.log
test ! -e /tmp/cnaax-tar-prefix/bin/cnaax
test ! -e /tmp/cnaax-tar-state
'
}

test_deb() {
	image=$1
	with_tar=${2:-0}
	printf '=== %s: .deb ===\n' "$image"
	start_container "$image"
	container_exec '
set -eu
deb=$(find /pkg -maxdepth 1 -type f -name "cnaax_*_amd64.deb" | sort | head -n 1)
dpkg -i "$deb" >/dev/null
dpkg -s cnaax | grep -q "^Status: install ok installed$"
[ "$(dpkg-query -W -f="\${Version}" cnaax)" = "$CNAAX_TEST_BASE_PKG_VERSION" ]
dpkg -L cnaax | grep -qxF "/usr/bin/cnaax"
dpkg -L cnaax | grep -qxF "/usr/share/cnaax/rules/ssh/CNAAX-SSH-001.yaml"
dpkg -L cnaax | grep -qxF "/usr/share/cnaax/profiles/standard.yaml"
test -f /usr/share/doc/cnaax/copyright
grep -q "LicenseRef-CSL-1.0-Draft" /usr/share/doc/cnaax/copyright
# Minimal Ubuntu images filter /usr/share/doc files that are not copyright.
if [ -f /usr/share/doc/cnaax/README.md ]; then
	test -f /usr/share/doc/cnaax/INSTALL.md
	test -f /usr/share/doc/cnaax/LICENSE
	test -f /usr/share/doc/cnaax/PROVENANCE
	grep -q "^version=$CNAAX_TEST_BASE_VERSION$" /usr/share/doc/cnaax/PROVENANCE
	grep -q "^license=LicenseRef-CSL-1.0-Draft$" /usr/share/doc/cnaax/PROVENANCE
	cd /
	md5sum -c --quiet /var/lib/dpkg/info/cnaax.md5sums
fi
'
	check_common_installed
	container_exec '
set -eu
printf "keep-across-package-lifecycle\n" > /var/lib/cnaax/transactions/package-marker
updeb=$(find /upgrade -maxdepth 1 -type f -name "cnaax_*_amd64.deb" | sort | head -n 1)
dpkg -i "$updeb" >/dev/null
[ "$(dpkg-query -W -f="\${Version}" cnaax)" = "$CNAAX_TEST_UPGRADE_PKG_VERSION" ]
[ "$(NO_COLOR=1 /usr/bin/cnaax version)" = "$CNAAX_TEST_HUMAN_VERSION" ]
NO_COLOR=1 /usr/bin/cnaax rules validate >/dev/null
NO_COLOR=1 /usr/bin/cnaax profile validate >/dev/null
grep -q "^keep-across-package-lifecycle$" /var/lib/cnaax/transactions/package-marker
if [ -f /usr/share/doc/cnaax/README.md ]; then
	grep -q "^version=$CNAAX_TEST_UPGRADE_VERSION$" /usr/share/doc/cnaax/PROVENANCE
	cd /
	md5sum -c --quiet /var/lib/dpkg/info/cnaax.md5sums
fi
basedeb=$(find /pkg -maxdepth 1 -type f -name "cnaax_*_amd64.deb" | sort | head -n 1)
dpkg -i "$basedeb" >/dev/null
[ "$(dpkg-query -W -f="\${Version}" cnaax)" = "$CNAAX_TEST_BASE_PKG_VERSION" ]
[ "$(NO_COLOR=1 /usr/bin/cnaax version)" = "$CNAAX_TEST_HUMAN_VERSION" ]
NO_COLOR=1 /usr/bin/cnaax profile validate >/dev/null
grep -q "^keep-across-package-lifecycle$" /var/lib/cnaax/transactions/package-marker
dpkg --purge cnaax >/dev/null
! dpkg-query -W cnaax >/dev/null 2>&1
test ! -e /usr/bin/cnaax
test ! -e /usr/share/cnaax/rules
test ! -e /usr/share/doc/cnaax
# Package removal preserves transaction state for CNAAX rollback.
test -d /var/lib/cnaax/transactions
test -f /var/lib/cnaax/transactions/package-marker
rm -rf /var/lib/cnaax
'
	if [ "$with_tar" -eq 1 ]; then
		printf '=== %s: tar.gz ===\n' "$image"
		check_tar_install
	fi
	stop_container
}

test_rpm() {
	image=$1
	with_tar=${2:-0}
	printf '=== %s: .rpm ===\n' "$image"
	start_container "$image"
	container_exec '
set -eu
rpmfile=$(find /pkg -maxdepth 1 -type f -name "cnaax-*.x86_64.rpm" | sort | head -n 1)
rpm -ivh "$rpmfile" >/dev/null
[ "$(rpm -q --qf "%{VERSION}-%{RELEASE}.%{ARCH}" cnaax)" = "${CNAAX_TEST_BASE_VERSION}-${CNAAX_TEST_PACKAGE_RELEASE}.x86_64" ]
[ "$(rpm -q --qf "%{LICENSE}" cnaax)" = "LicenseRef-CSL-1.0-Draft" ]
test -f /usr/share/licenses/cnaax/LICENSE
test -f /usr/share/doc/cnaax/README.md
test -f /usr/share/doc/cnaax/INSTALL.md
test -f /usr/share/doc/cnaax/PROVENANCE
grep -q "^version=$CNAAX_TEST_BASE_VERSION$" /usr/share/doc/cnaax/PROVENANCE
grep -q "^license=LicenseRef-CSL-1.0-Draft$" /usr/share/doc/cnaax/PROVENANCE
rpm -V cnaax
'
	check_common_installed
	container_exec '
set -eu
printf "keep-across-package-lifecycle\n" > /var/lib/cnaax/transactions/package-marker
uprpm=$(find /upgrade -maxdepth 1 -type f -name "cnaax-*.x86_64.rpm" | sort | head -n 1)
rpm -Uvh "$uprpm" >/dev/null
[ "$(rpm -q --qf "%{VERSION}-%{RELEASE}.%{ARCH}" cnaax)" = "${CNAAX_TEST_UPGRADE_VERSION}-${CNAAX_TEST_PACKAGE_RELEASE}.x86_64" ]
grep -q "^version=$CNAAX_TEST_UPGRADE_VERSION$" /usr/share/doc/cnaax/PROVENANCE
[ "$(NO_COLOR=1 /usr/bin/cnaax version)" = "$CNAAX_TEST_HUMAN_VERSION" ]
NO_COLOR=1 /usr/bin/cnaax rules validate >/dev/null
NO_COLOR=1 /usr/bin/cnaax profile validate >/dev/null
grep -q "^keep-across-package-lifecycle$" /var/lib/cnaax/transactions/package-marker
rpm -V cnaax
baserpm=$(find /pkg -maxdepth 1 -type f -name "cnaax-*.x86_64.rpm" | sort | head -n 1)
rpm -Uvh --oldpackage "$baserpm" >/dev/null
[ "$(rpm -q --qf "%{VERSION}-%{RELEASE}.%{ARCH}" cnaax)" = "${CNAAX_TEST_BASE_VERSION}-${CNAAX_TEST_PACKAGE_RELEASE}.x86_64" ]
[ "$(NO_COLOR=1 /usr/bin/cnaax version)" = "$CNAAX_TEST_HUMAN_VERSION" ]
NO_COLOR=1 /usr/bin/cnaax profile validate >/dev/null
grep -q "^keep-across-package-lifecycle$" /var/lib/cnaax/transactions/package-marker
rpm -V cnaax
rpm -e cnaax
! rpm -q cnaax >/dev/null 2>&1
test ! -e /usr/bin/cnaax
test ! -e /usr/share/cnaax/rules
test ! -e /usr/share/licenses/cnaax/LICENSE
# Package removal preserves transaction state for CNAAX rollback.
test -d /var/lib/cnaax/transactions
test -f /var/lib/cnaax/transactions/package-marker
rm -rf /var/lib/cnaax
'
	if [ "$with_tar" -eq 1 ]; then
		printf '=== %s: tar.gz ===\n' "$image"
		check_tar_install
	fi
	stop_container
}

test_deb debian:12 1
test_deb ubuntu:22.04 0
test_deb ubuntu:24.04 1
test_rpm fedora:44 1
test_rpm quay.io/rockylinux/rockylinux:9 0

printf 'All package tests passed (base %s, upgrade %s).\n' "$BASE_VERSION" "$UPGRADE_VERSION"
