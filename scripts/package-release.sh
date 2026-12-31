#!/bin/sh
#
# Build reproducible Linux x86_64 CNAAX release artifacts with provenance
# and checksums.
#
# Usage:
#   scripts/package-release.sh [--output DIR] [--skip-build]
#                              [--binary PATH] [--version VERSION]
#                              [--formats tar,deb,rpm]
#
# Outputs in DIR (default: dist/):
#   cnaax-<version>-linux-x86_64.tar.gz
#   cnaax_<version>-1_amd64.deb
#   cnaax-<version>-1.x86_64.rpm
#   cnaax-<version>-linux-x86_64.PROVENANCE
#   per-artifact .sha256 files and SHA256SUMS
#
# The tarball contains bin/cnaax, rules/, profiles/, scripts/install.sh,
# scripts/uninstall.sh, LICENSE, README.md, INSTALL.md, VERSION, and
# PROVENANCE. The deb and rpm packages install the binary to /usr/bin/cnaax,
# data to /usr/share/cnaax, and documentation to the standard system paths.
#
# Release binaries are built for x86_64-unknown-linux-musl so one static
# binary runs on Debian, Ubuntu, Fedora, and RHEL-compatible systems. Set
# SOURCE_DATE_EPOCH to pin archive/package timestamps; otherwise the current
# commit time is used.

set -eu

SCRIPT_DIR=$(cd "$(dirname "$0")" && pwd)
REPO_DIR=$(cd "$SCRIPT_DIR/.." && pwd)

OUTPUT_DIR="$REPO_DIR/dist"
SKIP_BUILD=0
BINARY=""
VERSION=""
FORMATS="tar,deb,rpm"
PACKAGE_RELEASE=1
RELEASE_TARGET="x86_64-unknown-linux-musl"
MAINTAINER="Emad <chieffearo@gmail.com>"
HOMEPAGE="https://github.com/EmadNik/cnaax"

usage() {
	cat <<'USAGE'
Usage: scripts/package-release.sh [options]

Build reproducible Linux x86_64 CNAAX release artifacts.

Options:
  --output DIR      Output directory (default: ./dist)
  --skip-build      Package an existing binary instead of running cargo build
  --binary PATH     Binary to package with --skip-build
                    (default: ./bin/cnaax)
  --version VER     Override the version read from Cargo.toml
  --formats LIST    Comma-separated formats to build: tar, deb, rpm
                    (default: tar,deb,rpm)
  -h, --help        Show this help

Requirements:
  cargo + Rust target x86_64-unknown-linux-musl (unless --skip-build)
  dpkg-deb (for deb), rpmbuild (for rpm), tar + gzip (for tar)

Environment:
  SOURCE_DATE_EPOCH  Unix timestamp used for archive/package mtimes and
                     provenance build time
USAGE
}

while [ $# -gt 0 ]; do
	case $1 in
	--output)
		[ $# -ge 2 ] || { printf 'package-release.sh: error: --output requires an argument\n' >&2; exit 2; }
		OUTPUT_DIR=$2
		shift 2
		;;
	--skip-build)
		SKIP_BUILD=1
		shift
		;;
	--binary)
		[ $# -ge 2 ] || { printf 'package-release.sh: error: --binary requires an argument\n' >&2; exit 2; }
		BINARY=$2
		shift 2
		;;
	--version)
		[ $# -ge 2 ] || { printf 'package-release.sh: error: --version requires an argument\n' >&2; exit 2; }
		VERSION=$2
		shift 2
		;;
	--formats)
		[ $# -ge 2 ] || { printf 'package-release.sh: error: --formats requires an argument\n' >&2; exit 2; }
		FORMATS=$2
		shift 2
		;;
	-h|--help)
		usage
		exit 0
		;;
	*)
		usage >&2
		printf 'package-release.sh: error: unknown option %s\n' "$1" >&2
		exit 2
		;;
	esac
done

WANT_TAR=0
WANT_DEB=0
WANT_RPM=0
[ -n "$FORMATS" ] || { printf 'package-release.sh: error: --formats must not be empty\n' >&2; exit 2; }
old_ifs=$IFS
IFS=,
for fmt in $FORMATS; do
	case $fmt in
	tar)
		WANT_TAR=1
		;;
	deb)
		WANT_DEB=1
		;;
	rpm)
		WANT_RPM=1
		;;
	'')
		printf 'package-release.sh: error: empty format in --formats %s\n' "$FORMATS" >&2
		exit 2
		;;
	*)
		printf 'package-release.sh: error: unknown format %s (expected tar, deb, rpm)\n' "$fmt" >&2
		exit 2
		;;
	esac
done
IFS=$old_ifs
[ "$WANT_TAR" -eq 1 ] || [ "$WANT_DEB" -eq 1 ] || [ "$WANT_RPM" -eq 1 ] || {
	printf 'package-release.sh: error: no formats selected\n' >&2
	exit 2
}

arch=$(uname -s)/$(uname -m)
if [ "$arch" != "Linux/x86_64" ]; then
	printf 'package-release.sh: error: release artifacts are Linux x86_64, this host is %s\n' "$arch" >&2
	exit 1
fi

if [ -z "$VERSION" ]; then
	VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' "$REPO_DIR/Cargo.toml" | head -n 1)
fi
[ -n "$VERSION" ] || { printf 'package-release.sh: error: cannot determine version\n' >&2; exit 1; }
case $VERSION in
*[!0-9A-Za-z.+~-]*)
	printf 'package-release.sh: error: unsupported version string: %s\n' "$VERSION" >&2
	exit 1
	;;
esac

if [ "$SKIP_BUILD" -eq 1 ]; then
	if [ -z "$BINARY" ]; then
		BINARY="$REPO_DIR/bin/cnaax"
	fi
	[ -x "$BINARY" ] || {
		printf 'package-release.sh: error: binary not executable: %s\n' "$BINARY" >&2
		exit 1
	}
else
	command -v cargo >/dev/null 2>&1 || {
		printf 'package-release.sh: error: cargo not found on PATH\n' >&2
		exit 1
	}
	command -v rustc >/dev/null 2>&1 || {
		printf 'package-release.sh: error: rustc not found on PATH\n' >&2
		exit 1
	}
	target_libdir=$(rustc --print target-libdir --target "$RELEASE_TARGET" 2>/dev/null || true)
	if [ -z "$target_libdir" ] || [ ! -d "$target_libdir" ]; then
		printf 'package-release.sh: error: Rust target %s is not installed\n' "$RELEASE_TARGET" >&2
		printf 'install it with: rustup target add %s\n' "$RELEASE_TARGET" >&2
		exit 1
	fi
	(
		cd "$REPO_DIR"
		CARGO_INCREMENTAL=0 \
		RUSTFLAGS="${RUSTFLAGS:+$RUSTFLAGS }--remap-path-prefix=$REPO_DIR=/cnaax" \
		cargo build --locked --release --target "$RELEASE_TARGET"
	) || {
		printf 'package-release.sh: error: cargo build failed\n' >&2
		exit 1
	}
	BINARY="$REPO_DIR/target/$RELEASE_TARGET/release/cnaax"
fi

if [ "$WANT_TAR" -eq 1 ]; then
	command -v tar >/dev/null 2>&1 || { printf 'package-release.sh: error: tar not found on PATH\n' >&2; exit 1; }
	command -v gzip >/dev/null 2>&1 || { printf 'package-release.sh: error: gzip not found on PATH\n' >&2; exit 1; }
fi
if [ "$WANT_DEB" -eq 1 ]; then
	command -v dpkg-deb >/dev/null 2>&1 || {
		printf 'package-release.sh: error: dpkg-deb is required to build the deb package\n' >&2
		exit 1
	}
fi
if [ "$WANT_RPM" -eq 1 ]; then
	command -v rpmbuild >/dev/null 2>&1 || {
		printf 'package-release.sh: error: rpmbuild is required to build the rpm package\n' >&2
		exit 1
	}
fi

if [ -z "${SOURCE_DATE_EPOCH:-}" ]; then
	if command -v git >/dev/null 2>&1 && git -C "$REPO_DIR" rev-parse --git-dir >/dev/null 2>&1; then
		SOURCE_DATE_EPOCH=$(git -C "$REPO_DIR" log -1 --format=%ct 2>/dev/null || printf '0')
	else
		SOURCE_DATE_EPOCH=0
	fi
fi
case $SOURCE_DATE_EPOCH in
	''|*[!0-9]*)
		printf 'package-release.sh: error: SOURCE_DATE_EPOCH must be an integer\n' >&2
		exit 1
		;;
esac
export SOURCE_DATE_EPOCH

BUILD_DATE=$(date -u -d "@$SOURCE_DATE_EPOCH" +%Y-%m-%dT%H:%M:%SZ 2>/dev/null || printf '%s' "$SOURCE_DATE_EPOCH")

GIT_COMMIT=unknown
GIT_DIRTY=unknown
if command -v git >/dev/null 2>&1 && git -C "$REPO_DIR" rev-parse --git-dir >/dev/null 2>&1; then
	GIT_COMMIT=$(git -C "$REPO_DIR" rev-parse HEAD 2>/dev/null || printf 'unknown')
	if [ -n "$(git -C "$REPO_DIR" status --porcelain 2>/dev/null || true)" ]; then
		GIT_DIRTY=yes
	else
		GIT_DIRTY=no
	fi
fi

RUSTC_VERSION=$(rustc --version 2>/dev/null || printf 'unknown')
CARGO_VERSION=$(cargo --version 2>/dev/null || printf 'unknown')

NAME="cnaax-$VERSION-linux-x86_64"
DEB_VERSION="$VERSION-$PACKAGE_RELEASE"
DEB_FILE="cnaax_${DEB_VERSION}_amd64.deb"
RPM_FILE="cnaax-${VERSION}-${PACKAGE_RELEASE}.x86_64.rpm"
mkdir -p "$OUTPUT_DIR"
OUTPUT_DIR=$(cd "$OUTPUT_DIR" && pwd)
STAGE_PARENT=$(mktemp -d "${TMPDIR:-/tmp}/cnaax-release.XXXXXX")
STAGE="$STAGE_PARENT/$NAME"
cleanup() { rm -rf "$STAGE_PARENT"; }
trap cleanup EXIT HUP INT TERM

if [ "$WANT_TAR" -eq 1 ]; then
	mkdir -p "$STAGE/bin" "$STAGE/rules" "$STAGE/profiles" "$STAGE/scripts"
	cp "$BINARY" "$STAGE/bin/cnaax"
	cp "$REPO_DIR/README.md" "$STAGE/README.md"
	cp "$REPO_DIR/LICENSE" "$STAGE/LICENSE"
	cp "$REPO_DIR/VERSION" "$STAGE/VERSION"
	cp "$REPO_DIR/docs/release/INSTALL.md" "$STAGE/INSTALL.md"
	cp "$REPO_DIR/scripts/install.sh" "$STAGE/scripts/install.sh"
	cp "$REPO_DIR/scripts/uninstall.sh" "$STAGE/scripts/uninstall.sh"
	cp -R "$REPO_DIR/rules/." "$STAGE/rules/"
	cp -R "$REPO_DIR/profiles/." "$STAGE/profiles/"

	find "$STAGE" -type d -exec chmod 0755 {} +
	find "$STAGE" -type f -exec chmod 0644 {} +
	chmod 0755 "$STAGE/bin/cnaax" "$STAGE/scripts/install.sh" "$STAGE/scripts/uninstall.sh"
fi

tree_hash() {
	dir=$1
	(
		cd "$dir"
		find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum | sha256sum | cut -d' ' -f1
	)
}

BINARY_SHA=$(sha256sum "$BINARY" | cut -d' ' -f1)
RULES_SHA=$(tree_hash "$REPO_DIR/rules")
PROFILES_SHA=$(tree_hash "$REPO_DIR/profiles")

PROVENANCE_STAGE="$STAGE_PARENT/PROVENANCE"
{
	printf 'name=cnaax\n'
	printf 'version=%s\n' "$VERSION"
	printf 'package_release=%s\n' "$PACKAGE_RELEASE"
	printf 'target=%s\n' "$RELEASE_TARGET"
	printf 'commit=%s\n' "$GIT_COMMIT"
	printf 'source_dirty=%s\n' "$GIT_DIRTY"
	printf 'build_date=%s\n' "$BUILD_DATE"
	printf 'source_date_epoch=%s\n' "$SOURCE_DATE_EPOCH"
	printf 'rustc=%s\n' "$RUSTC_VERSION"
	printf 'cargo=%s\n' "$CARGO_VERSION"
	printf 'binary_sha256=%s\n' "$BINARY_SHA"
	printf 'rules_tree_sha256=%s\n' "$RULES_SHA"
	printf 'profiles_tree_sha256=%s\n' "$PROFILES_SHA"
	printf 'license=LicenseRef-CSL-1.0-Draft\n'
} >"$PROVENANCE_STAGE"
chmod 0644 "$PROVENANCE_STAGE"

if [ "$WANT_TAR" -eq 1 ]; then
	cp "$PROVENANCE_STAGE" "$STAGE/PROVENANCE"
	chmod 0644 "$STAGE/PROVENANCE"
fi

PROV_OUT="$OUTPUT_DIR/$NAME.PROVENANCE"
cp "$PROVENANCE_STAGE" "$PROV_OUT"

BUILT_ARTIFACTS=""

if [ "$WANT_TAR" -eq 1 ]; then
	TARBALL="$OUTPUT_DIR/$NAME.tar.gz"
	rm -f "$TARBALL"
	(
		umask 022
		tar --sort=name \
			--mtime="@$SOURCE_DATE_EPOCH" \
			--owner=0 --group=0 --numeric-owner \
			-C "$STAGE_PARENT" -cf - "$NAME" | gzip -n -9 >"$TARBALL"
	)
	TARBALL_SHA=$(sha256sum "$TARBALL" | cut -d' ' -f1)
	printf '%s  %s\n' "$TARBALL_SHA" "$NAME.tar.gz" >"$OUTPUT_DIR/$NAME.tar.gz.sha256"
	BUILT_ARTIFACTS="$BUILT_ARTIFACTS $NAME.tar.gz"
	printf 'packaged %s\n' "$TARBALL"
	printf 'sha256  %s\n' "$TARBALL_SHA"
fi

if [ "$WANT_DEB" -eq 1 ] || [ "$WANT_RPM" -eq 1 ]; then
	PKG_ROOT="$STAGE_PARENT/pkgroot"
	mkdir -p "$PKG_ROOT/usr/bin" \
		"$PKG_ROOT/usr/share/cnaax/rules" \
		"$PKG_ROOT/usr/share/cnaax/profiles" \
		"$PKG_ROOT/usr/share/doc/cnaax"
	cp "$BINARY" "$PKG_ROOT/usr/bin/cnaax"
	cp -R "$REPO_DIR/rules/." "$PKG_ROOT/usr/share/cnaax/rules/"
	cp -R "$REPO_DIR/profiles/." "$PKG_ROOT/usr/share/cnaax/profiles/"
	cp "$REPO_DIR/README.md" "$PKG_ROOT/usr/share/doc/cnaax/README.md"
	cp "$REPO_DIR/docs/release/INSTALL.md" "$PKG_ROOT/usr/share/doc/cnaax/INSTALL.md"
	cp "$PROVENANCE_STAGE" "$PKG_ROOT/usr/share/doc/cnaax/PROVENANCE"
fi

if [ "$WANT_DEB" -eq 1 ]; then
	DEB_ROOT="$STAGE_PARENT/debroot"
	cp -R "$PKG_ROOT" "$DEB_ROOT"
	mkdir -p "$DEB_ROOT/DEBIAN"
	cp "$REPO_DIR/LICENSE" "$DEB_ROOT/usr/share/doc/cnaax/LICENSE"
	installed_size=$(find "$DEB_ROOT/usr" -type f -printf '%s\n' |
		awk '{ total += int(($1 + 1023) / 1024) } END { print total + 0 }')
	{
		printf 'Package: cnaax\n'
		printf 'Version: %s\n' "$DEB_VERSION"
		printf 'Architecture: amd64\n'
		printf 'Maintainer: %s\n' "$MAINTAINER"
		printf 'Section: admin\n'
		printf 'Priority: optional\n'
		printf 'Homepage: %s\n' "$HOMEPAGE"
		printf 'Installed-Size: %s\n' "$installed_size"
		printf 'Description: Linux security audit and hardening tool\n'
		printf ' CNAAX provides read-only security auditing and transactional\n'
		printf ' hardening with backups, verification, and rollback. It ships\n'
		printf ' 12 controls and 9 profiles for Debian, Ubuntu, Fedora, and\n'
		printf ' RHEL-compatible systems.\n'
	} >"$DEB_ROOT/DEBIAN/control"
	{
		printf 'Package: cnaax\n'
		printf 'Source: %s\n' "$HOMEPAGE"
		printf 'License: LicenseRef-CSL-1.0-Draft\n'
		printf 'License-Name: CNAAX Source License (CSL) Version 1.0 - Draft\n'
		printf '\n'
		cat "$REPO_DIR/LICENSE"
	} >"$DEB_ROOT/usr/share/doc/cnaax/copyright"

	find "$DEB_ROOT" -type d -exec chmod 0755 {} +
	find "$DEB_ROOT/usr" -type f -exec chmod 0644 {} +
	chmod 0755 "$DEB_ROOT/usr/bin/cnaax"
	chmod 0644 "$DEB_ROOT/DEBIAN/control"
	(
		cd "$DEB_ROOT"
		find usr -type f -print0 | LC_ALL=C sort -z | xargs -0 md5sum >DEBIAN/md5sums
	)
	chmod 0644 "$DEB_ROOT/DEBIAN/md5sums"
	find "$DEB_ROOT" -exec touch -h -d "@$SOURCE_DATE_EPOCH" {} +

	DEB_OUT="$OUTPUT_DIR/$DEB_FILE"
	rm -f "$DEB_OUT"
	SOURCE_DATE_EPOCH=$SOURCE_DATE_EPOCH dpkg-deb --root-owner-group -Zxz --build "$DEB_ROOT" "$DEB_OUT"
	DEB_SHA=$(sha256sum "$DEB_OUT" | cut -d' ' -f1)
	printf '%s  %s\n' "$DEB_SHA" "$DEB_FILE" >"$OUTPUT_DIR/$DEB_FILE.sha256"
	BUILT_ARTIFACTS="$BUILT_ARTIFACTS $DEB_FILE"
	printf 'packaged %s\n' "$DEB_OUT"
	printf 'sha256  %s\n' "$DEB_SHA"
fi

if [ "$WANT_RPM" -eq 1 ]; then
	RPM_ROOT="$STAGE_PARENT/rpmroot"
	cp -R "$PKG_ROOT" "$RPM_ROOT"
	mkdir -p "$RPM_ROOT/usr/share/licenses/cnaax"
	cp "$REPO_DIR/LICENSE" "$RPM_ROOT/usr/share/licenses/cnaax/LICENSE"

	find "$RPM_ROOT" -type d -exec chmod 0755 {} +
	find "$RPM_ROOT/usr" -type f -exec chmod 0644 {} +
	chmod 0755 "$RPM_ROOT/usr/bin/cnaax"

	RPM_TOP="$STAGE_PARENT/rpmbuild"
	mkdir -p "$RPM_TOP/BUILD" "$RPM_TOP/BUILDROOT" "$RPM_TOP/RPMS" \
		"$RPM_TOP/SOURCES" "$RPM_TOP/SPECS" "$RPM_TOP/SRPMS"
	cp -R "$RPM_ROOT" "$RPM_TOP/SOURCES/payload"
	find "$RPM_TOP/SOURCES/payload" -exec touch -h -d "@$SOURCE_DATE_EPOCH" {} +

	RPM_SPEC="$RPM_TOP/SPECS/cnaax.spec"
	{
		printf '%%global debug_package %%{nil}\n'
		printf '%%global __os_install_post %%{nil}\n'
		printf '%%global _build_id_links none\n'
		printf 'Name: cnaax\n'
		printf 'Version: %s\n' "$VERSION"
		printf 'Release: %s\n' "$PACKAGE_RELEASE"
		printf 'Summary: Linux security audit and hardening tool\n'
		printf 'License: LicenseRef-CSL-1.0-Draft\n'
		printf 'URL: %s\n' "$HOMEPAGE"
		printf 'Packager: %s\n' "$MAINTAINER"
		printf 'BuildArch: x86_64\n'
		printf 'AutoReqProv: no\n'
		printf '\n%%description\n'
		printf 'CNAAX provides read-only security auditing and transactional\n'
		printf 'hardening with backups, verification, and rollback. It ships\n'
		printf '12 controls and 9 profiles for Debian, Ubuntu, Fedora, and\n'
		printf 'RHEL-compatible systems.\n'
		printf '\n%%install\n'
		printf 'cp -a %%{_sourcedir}/payload/. %%{buildroot}/\n'
		printf '\n%%files\n'
		printf '%%dir /usr/share/cnaax\n'
		printf '/usr/share/cnaax/rules\n'
		printf '/usr/share/cnaax/profiles\n'
		printf '%%dir /usr/share/doc/cnaax\n'
		printf '%%doc /usr/share/doc/cnaax/README.md\n'
		printf '%%doc /usr/share/doc/cnaax/INSTALL.md\n'
		printf '%%doc /usr/share/doc/cnaax/PROVENANCE\n'
		printf '%%dir /usr/share/licenses/cnaax\n'
		printf '%%license /usr/share/licenses/cnaax/LICENSE\n'
		printf '/usr/bin/cnaax\n'
	} >"$RPM_SPEC"

	rm -rf "$RPM_TOP/BUILD" "$RPM_TOP/BUILDROOT" "$RPM_TOP/RPMS" "$RPM_TOP/SRPMS"
	SOURCE_DATE_EPOCH=$SOURCE_DATE_EPOCH rpmbuild -bb --quiet \
		--define "_topdir $RPM_TOP" \
		--define "_buildhost reproducible" \
		--define "_binary_payload w9.xzdio" \
		--define "use_source_date_epoch_as_buildtime 1" \
		--define "clamp_mtime_to_source_date_epoch 1" \
		"$RPM_SPEC"

	RPM_OUT="$OUTPUT_DIR/$RPM_FILE"
	rm -f "$RPM_OUT"
	cp "$RPM_TOP/RPMS/x86_64/$RPM_FILE" "$RPM_OUT"
	RPM_SHA=$(sha256sum "$RPM_OUT" | cut -d' ' -f1)
	printf '%s  %s\n' "$RPM_SHA" "$RPM_FILE" >"$OUTPUT_DIR/$RPM_FILE.sha256"
	BUILT_ARTIFACTS="$BUILT_ARTIFACTS $RPM_FILE"
	printf 'packaged %s\n' "$RPM_OUT"
	printf 'sha256  %s\n' "$RPM_SHA"
fi

(
	cd "$OUTPUT_DIR"
	# shellcheck disable=SC2086
	sha256sum $BUILT_ARTIFACTS "$NAME.PROVENANCE" >SHA256SUMS
)

printf 'provenance %s\n' "$PROV_OUT"
printf 'checksums  %s\n' "$OUTPUT_DIR/SHA256SUMS"
