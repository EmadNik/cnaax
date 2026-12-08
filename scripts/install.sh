#!/bin/sh
#
# CNAAX installer.
#
# Installs the cnaax binary plus its rules and profiles into either the
# system locations (run as root) or the user XDG locations. The exact set of
# installed files is recorded in manifests that scripts/uninstall.sh
# consumes, so removal always matches what was really installed, never a
# guessed set.
#
# Usage:
#   scripts/install.sh [--prefix DIR] [--bin-dir DIR] [--data-dir DIR]
#                      [--state-dir DIR] [--no-build] [--help]
#
# Defaults:
#   root : binary /usr/local/bin/cnaax, data /usr/share/cnaax,
#          state /var/lib/cnaax
#   user : binary ~/.local/bin/cnaax, data ~/.local/share/cnaax,
#          state ~/.local/state/cnaax
#
# Exit codes: 0 success, 1 failure, 2 usage error.

set -eu

SCRIPT_DIR=$(cd "$(dirname "$0")" && pwd)
REPO_DIR=$(cd "$SCRIPT_DIR/.." && pwd)

GO_MIN_MAJOR=1
GO_MIN_MINOR=24

PREFIX=""
PREFIX_SET=0
BIN_DIR=""
DATA_DIR=""
STATE_DIR=""
DO_BUILD=1

step() {
	printf '%s\n' "==> $*"
}

fail() {
	printf 'install.sh: %s\n' "error: $*" >&2
	exit 1
}

detail() {
	printf '%s\n' "    $*"
}

pathhint() {
	printf '%s\n' "    $*"
}

usage() {
	cat <<'EOF'
Usage: install.sh [options]

Install the CNAAX auditing tool, its rule catalog and its profiles.

Options:
  --prefix DIR      Installation prefix
                    (default: /usr/local for root, ~/.local for user)
  --bin-dir DIR     Directory for the cnaax binary (default: PREFIX/bin)
  --data-dir DIR    Directory for rules and profiles
                    (default: /usr/share/cnaax for root,
                    $XDG_DATA_HOME/cnaax or ~/.local/share/cnaax for user,
                    PREFIX/share/cnaax with an explicit --prefix)
  --state-dir DIR   State directory for transactions, backups and the
                    install manifest
                    (default: /var/lib/cnaax for root,
                    $XDG_STATE_HOME/cnaax or ~/.local/state/cnaax for user)
  --no-build        Reuse the existing ./bin/cnaax binary instead of
                    building a new one
  -h, --help        Show this help

Environment overrides honored by the binary itself:
  CNAAX_RULES_DIR, CNAAX_PROFILES_DIR, CNAAX_COLOR, XDG_DATA_HOME,
  XDG_STATE_HOME

Removal is handled by scripts/uninstall.sh.
EOF
}

# ---------------------------------------------------------------------------
# option parsing
# ---------------------------------------------------------------------------

while [ $# -gt 0 ]; do
	case $1 in
	--prefix)
		[ $# -ge 2 ] || fail "--prefix requires an argument"
		PREFIX=$2
		PREFIX_SET=1
		shift 2
		;;
	--bin-dir)
		[ $# -ge 2 ] || fail "--bin-dir requires an argument"
		BIN_DIR=$2
		shift 2
		;;
	--data-dir)
		[ $# -ge 2 ] || fail "--data-dir requires an argument"
		DATA_DIR=$2
		shift 2
		;;
	--state-dir)
		[ $# -ge 2 ] || fail "--state-dir requires an argument"
		STATE_DIR=$2
		shift 2
		;;
	--no-build)
		DO_BUILD=0
		shift
		;;
	--uninstall)
		printf 'install.sh: %s\n' "note: removal moved to scripts/uninstall.sh" >&2
		shift
		exec "$SCRIPT_DIR/uninstall.sh" "$@"
		;;
	-h|--help)
		usage
		exit 0
		;;
	*)
		usage >&2
		printf 'install.sh: %s\n' "error: unknown option $1" >&2
		exit 2
		;;
	esac
done

IS_ROOT=0
if [ "$(id -u)" -eq 0 ]; then
	IS_ROOT=1
fi

TMPDIR=$(mktemp -d 2>/dev/null || mktemp -d -t cnaax)
trap 'rm -rf "$TMPDIR"' EXIT

# ---------------------------------------------------------------------------
# default locations
# ---------------------------------------------------------------------------

resolve_defaults() {
	if [ "$IS_ROOT" -eq 1 ]; then
		DEFAULT_PREFIX=/usr/local
		DEFAULT_BIN_DIR=/usr/local/bin
		DEFAULT_DATA_DIR=/usr/share/cnaax
		DEFAULT_STATE_DIR=/var/lib/cnaax
	else
		DEFAULT_PREFIX="$HOME/.local"
		DEFAULT_BIN_DIR="$HOME/.local/bin"
		DEFAULT_DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/cnaax"
		DEFAULT_STATE_DIR="${XDG_STATE_HOME:-$HOME/.local/state}/cnaax"
	fi
}

resolve_defaults

if [ -z "$PREFIX" ]; then
	PREFIX=$DEFAULT_PREFIX
fi

# An explicit --prefix places both the binary and the data below that
# prefix. Without one, use the platform-standard locations, which honor
# XDG_DATA_HOME/XDG_STATE_HOME independently of the binary location.
if [ -z "$BIN_DIR" ]; then
	if [ "$PREFIX_SET" -eq 1 ]; then
		BIN_DIR="$PREFIX/bin"
	else
		BIN_DIR=$DEFAULT_BIN_DIR
	fi
fi

if [ -z "$DATA_DIR" ]; then
	if [ "$PREFIX_SET" -eq 1 ]; then
		DATA_DIR="$PREFIX/share/cnaax"
	else
		DATA_DIR=$DEFAULT_DATA_DIR
	fi
fi

if [ -z "$STATE_DIR" ]; then
	STATE_DIR=$DEFAULT_STATE_DIR
fi

# ---------------------------------------------------------------------------
# prerequisite checks
# ---------------------------------------------------------------------------

need_repo() {
	for probe in cmd/cnaax rules profiles; do
		if [ ! -e "$REPO_DIR/$probe" ]; then
			fail "incomplete CNAAX repository at $REPO_DIR (missing $probe)"
		fi
	done
}

need_util() {
	if ! command -v "$1" >/dev/null 2>&1; then
		fail "required utility '$1' not found on PATH"
	fi
}

check_go_version() {
	description=$(go version 2>/dev/null || printf 'unknown')
	token=$(printf '%s' "$description" | cut -d' ' -f3)
	case $token in
	go[0-9]*.*)
		ver=${token#go}
		major=${ver%%.*}
		rest=${ver#*.}
		minor=${rest%%[a-z]*}

		case $major in
		''|*[!0-9]*) return 0 ;;
		esac
		case $minor in
		''|*[!0-9]*) return 0 ;;
		esac

		if [ "$major" -gt "$GO_MIN_MAJOR" ]; then
			return 0
		fi
		if [ "$major" -eq "$GO_MIN_MAJOR" ] && [ "$minor" -ge "$GO_MIN_MINOR" ]; then
			return 0
		fi
		fail "Go ${GO_MIN_MAJOR}.${GO_MIN_MINOR}+ required, found $description"
		;;
	*)
		# Unrecognized version string: continue and let the build produce an
		# explicit error if it is genuinely too old.
		return 0
		;;
	esac
}

build_binary() {
	need_util go
	check_go_version

	detail "go build ./cmd/cnaax (colored audit output, no codegen)"
	(
		cd "$REPO_DIR"
		CGO_ENABLED=0 go build -trimpath -ldflags '-s -w' -o "$TMPDIR/cnaax" ./cmd/cnaax
	) || fail "go build failed"

	"$TMPDIR/cnaax" version >/dev/null || fail "built binary does not appear to be executable"

	# Stage into the repository so --no-build reinstallations and make
	# targets see the fresh artifact.
	mkdir -p "$REPO_DIR/bin" || fail "cannot create $REPO_DIR/bin"
	cp "$TMPDIR/cnaax" "$REPO_DIR/bin/cnaax.next" || fail "cannot stage bin/cnaax.next"
	mv -f "$REPO_DIR/bin/cnaax.next" "$REPO_DIR/bin/cnaax" || fail "cannot finalize bin/cnaax"
	detail "built bin/cnaax"
}

copy_file_tree() {
	# copy_file_tree SRC DST RELPREFIX MANIFEST
	# Copies YAML files preserving relative layout and appends each
	# installed file (relative to DST, prefixed by RELPREFIX) to MANIFEST.
	src=$1
	dst=$2
	relprefix=$3
	manifest=$4

	if [ ! -d "$src" ]; then
		fail "missing $src"
	fi

	mkdir -p "$dst"

	find "$src" -type f \( -name '*.yaml' -o -name '*.yml' \) >"$TMPDIR/files" || true

	copied=0
	while IFS= read -r path; do
		[ -n "$path" ] || continue
		rel=${path#"$src"/}
		dir=$(dirname "$rel")
		mkdir -p "$dst/$dir"
		cp -p "$path" "$dst/$rel"
		printf '%s/%s\n' "$relprefix" "$rel" >>"$manifest"
		copied=$((copied + 1))
	done <"$TMPDIR/files"

	if [ "$copied" -eq 0 ]; then
		fail "no YAML files found under $src"
	fi
}

# ---------------------------------------------------------------------------
# main
# ---------------------------------------------------------------------------

banner() {
	printf 'CNAAX installer\n'
	printf '%s\n' "==============================="
}

# A populated destination that predates CNAAX is refused: manuals and other
# project files must never be mixed into the CNAAX data directory.
check_data_dir_safety() {
	if [ -d "$DATA_DIR" ] && [ ! -f "$DATA_DIR/.manifest" ]; then
		foreign=$(find "$DATA_DIR" -type f \
			! -name '*.yaml' ! -name '*.yml' ! -name '.manifest*' 2>/dev/null |
			grep -v -e '/\.manifest' | wc -l | tr -d ' ')
		if [ "$foreign" -gt 0 ]; then
			fail "$DATA_DIR already contains $foreign non-CNAAX file(s); refusing to merge. Choose a different --data-dir or clean it first."
		fi
	fi
}

# Ensure required utilities are present before mutating anything.
need_repo
need_util id
need_util dirname
need_util basename
need_util find
need_util cp
need_util mv
need_util mkdir
need_util rm
need_util chmod
need_util grep
need_util cut
need_util wc
need_util sed
need_util date

banner

if [ "$DO_BUILD" -eq 1 ]; then
	step "Building cnaax"
	build_binary
else
	if [ ! -x "$REPO_DIR/bin/cnaax" ]; then
		fail "--no-build requires ./bin/cnaax to already exist (run: make build)"
	fi
	step "Reusing existing ./bin/cnaax"
fi

# Target writability is checked before anything is installed so failures
# surface before partial state.
step "Preparing destinations"

# Refuse a foreign data directory before creating anything else, so a failed
# install leaves no half-made binary/state directories behind.
check_data_dir_safety

if ! mkdir -p "$BIN_DIR" "$DATA_DIR" 2>/dev/null; then
	if [ "$IS_ROOT" -eq 0 ]; then
		fail "cannot create $BIN_DIR or $DATA_DIR (try running with sudo)"
	fi
	fail "cannot create $BIN_DIR or $DATA_DIR"
fi

mkdir -p "$STATE_DIR/transactions" 2>/dev/null || fail "cannot create $STATE_DIR"
if [ "$IS_ROOT" -eq 1 ]; then
	chmod 0700 "$STATE_DIR" "$STATE_DIR/transactions" 2>/dev/null || true
fi

step "Installing binary"

TARGET="$BIN_DIR/cnaax"
TVTMP="$BIN_DIR/.cnaax.tmp.$$"
cp -p "$REPO_DIR/bin/cnaax" "$TVTMP" || fail "cannot copy binary into $BIN_DIR"
chmod 0755 "$TVTMP" || fail "cannot chmod binary"
mv -f "$TVTMP" "$TARGET" || fail "cannot finalize $TARGET"
detail "installed $TARGET"

step "Installing rules and profiles"

MANIFEST="$DATA_DIR/.manifest"
PREV_MANIFEST="$DATA_DIR/.manifest.prev"
rm -f "$PREV_MANIFEST"
if [ -f "$MANIFEST" ]; then
	mv -f "$MANIFEST" "$PREV_MANIFEST"
fi

MANIFEST_NEW="$DATA_DIR/.manifest.new"
: >"$MANIFEST_NEW"

copy_file_tree "$REPO_DIR/rules" "$DATA_DIR/rules" "rules" "$MANIFEST_NEW"
copy_file_tree "$REPO_DIR/profiles" "$DATA_DIR/profiles" "profiles" "$MANIFEST_NEW"

# Reconcile: drop files that a previous install laid down but this release
# no longer ships. Only manifest-recorded paths are considered.
if [ -f "$PREV_MANIFEST" ]; then
	removed=0
	while IFS= read -r rel; do
		case $rel in
		rules/*|profiles/*) ;;
		*) continue ;;
		esac

		if grep -qxF "$rel" "$MANIFEST_NEW"; then
			continue
		fi
		if [ -f "$DATA_DIR/$rel" ]; then
			rm -f "$DATA_DIR/$rel"
			removed=$((removed + 1))
			detail "removed stale $rel"
		fi
	done <"$PREV_MANIFEST"
	if [ "$removed" -gt 0 ]; then
		detail "$removed stale file(s) pruned"
	fi
fi

mv -f "$MANIFEST_NEW" "$MANIFEST"
rm -f "$PREV_MANIFEST"

inst_count=$(wc -l <"$MANIFEST" | tr -d ' ')
detail "$inst_count file(s) installed and recorded in $MANIFEST"

step "Recording install manifest"

STATE_MANIFEST="$STATE_DIR/install-manifest"
if ! {
	printf 'version=1\n'
	printf 'bin=%s\n' "$TARGET"
	printf 'data=%s\n' "$DATA_DIR"
	printf 'state=%s\n' "$STATE_DIR"
	printf 'installed=%s\n' "$(date +%Y-%m-%dT%H:%M:%S%z 2>/dev/null || date 2>/dev/null || echo unknown)"
} >"$STATE_MANIFEST" 2>/dev/null; then
	fail "cannot write install manifest $STATE_MANIFEST"
fi
detail "$STATE_MANIFEST"

step "Verifying installation"

if ! "$TARGET" version >/dev/null 2>&1; then
	fail "installed binary at $TARGET does not run"
fi
detail "binary runs"

if ! CNAAX_RULES_DIR="$DATA_DIR/rules" "$TARGET" rules validate >/dev/null 2>&1; then
	fail "installed rules failed validation (rules dir: $DATA_DIR/rules)"
fi
detail "rules validate"

if ! CNAAX_PROFILES_DIR="$DATA_DIR/profiles" "$TARGET" profile validate >/dev/null 2>&1; then
	fail "installed profiles failed validation (profiles dir: $DATA_DIR/profiles)"
fi
detail "profiles validate"

if CNAAX_RULES_DIR="$DATA_DIR/rules" CNAAX_PROFILES_DIR="$DATA_DIR/profiles" "$TARGET" detect >/dev/null 2>&1; then
	detail "detect runs"
else
	printf 'install.sh: %s\n' "note: detect produced limited output (expected under non-privileged or restricted shells)" >&2
fi

step "Install complete"

VERSION=$(cat "$REPO_DIR/VERSION" 2>/dev/null || printf 'unknown')
detail "$VERSION installed at:"
detail "  binary:  $TARGET"
detail "  data:    $DATA_DIR/rules, $DATA_DIR/profiles"
detail "  state:   $STATE_DIR"

if [ "$IS_ROOT" -eq 0 ]; then
	case ":$PATH:" in
	*":$BIN_DIR:"*) ;;
	*)
		printf '%s\n' ""
		pathhint "note: $BIN_DIR is not on your \$PATH. Add it with:"
		pathhint "      export PATH=\"$BIN_DIR:\$PATH\""
		;;
	esac
fi

printf '%s\n' ""
step "Next steps"
printf '  cnaax detect\n'
printf '  cnaax audit --profile standard\n'
printf '  sudo cnaax plan --profile strict --dry-run\n'
printf '  sudo cnaax apply --profile standard --safe\n'
printf '%s\n' ""
printf 'To uninstall, run: scripts/uninstall.sh\n'
