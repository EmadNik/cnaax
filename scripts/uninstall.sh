#!/bin/sh
#
# CNAAX uninstaller.
#
# Removes exactly what scripts/install.sh recorded:
#   * the cnaax binary (from the install manifest or --bin-dir),
#   * rule/profile data files (from the data directory manifest),
#   * empty directories CNAAX created.
#
# The state directory (transactions and backups) is preserved by default:
# it is required to roll back applied changes. Use --purge to discard it.
#
# Usage:
#   scripts/uninstall.sh [--bin-dir DIR] [--data-dir DIR] [--state-dir DIR]
#                        [--purge] [--yes] [--help]
#
# Exit codes: 0 success, 1 failure, 2 usage error.

set -eu

SCRIPT_DIR=$(cd "$(dirname "$0")" && pwd)
REPO_DIR=$(cd "$SCRIPT_DIR/.." && pwd)

BIN_DIR=""
DATA_DIR=""
STATE_DIR=""
PURGE=0
CONFIRMED=0

# ---------------------------------------------------------------------------
# messaging helpers
# ---------------------------------------------------------------------------

IS_TTY="0"
if [ -t 1 ] && [ -z "${NO_COLOR:-}" ]; then
	IS_TTY="1"
fi

if [ "$IS_TTY" = "1" ]; then
	c_ok=$(printf '\033[32m')
	c_err=$(printf '\033[31m')
	c_warn=$(printf '\033[33m')
	c_reset=$(printf '\033[0m')
else
	c_ok=""
	c_err=""
	c_warn=""
	c_reset=""
fi

step() {
	printf '%s\n' "==> $*"
}

ok() {
	printf '%s\n' "${c_ok}ok:${c_reset} $*"
}

warn() {
	printf '%s\n' "${c_warn}note:${c_reset} $*"
}

fail() {
	printf 'uninstall.sh: %s\n' "error: $*" >&2
	exit 1
}

usage() {
	cat <<'EOF'
Usage: uninstall.sh [options]

Remove a CNAAX installation. Locations come from the install manifest
written by scripts/install.sh; explicit options override it.

Options:
  --bin-dir DIR    Override where the cnaax binary lives
  --data-dir DIR   Override the rules/profiles data directory
  --state-dir DIR  Override the transaction/state directory
  --purge          Also remove the state directory (transactions, backups).
                   Rollback of applied changes is no longer possible.
  --yes            Skip the --purge confirmation prompt
  -h, --help       Show this help

Removed by default:
  binary, rules, profiles, empty CNAAX directories

Survives uninstall by design (rollback safety):
  transactions and file backups under the state directory
EOF
}

# ---------------------------------------------------------------------------
# option parsing
# ---------------------------------------------------------------------------

while [ $# -gt 0 ]; do
	case $1 in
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
	--purge)
		PURGE=1
		shift
		;;
	--yes)
		CONFIRMED=1
		shift
		;;
	-h|--help)
		usage
		exit 0
		;;
	*)
		usage >&2
		printf 'uninstall.sh: %s\n' "error: unknown option $1" >&2
		exit 2
		;;
	esac
done

# ---------------------------------------------------------------------------
# locate the installation
# ---------------------------------------------------------------------------

IS_ROOT=0
if [ "$(id -u)" -eq 0 ]; then
	IS_ROOT=1
fi

resolve_defaults() {
	if [ "$IS_ROOT" -eq 1 ]; then
		DEFAULT_STATE_DIR=/var/lib/cnaax
	else
		DEFAULT_STATE_DIR="${XDG_STATE_HOME:-$HOME/.local/state}/cnaax"
	fi
}

STATE_MANIFEST=""
FOUND_VIA=""

find_state_manifest() {
	# Prefer an explicit override, then the default location. Keep the
	# checks separate so paths containing spaces stay intact.
	if [ -n "$STATE_DIR" ] && [ -f "$STATE_DIR/install-manifest" ]; then
		STATE_MANIFEST="$STATE_DIR/install-manifest"
		FOUND_VIA="$STATE_DIR"
		return 0
	fi
	if [ -f "$DEFAULT_STATE_DIR/install-manifest" ]; then
		STATE_MANIFEST="$DEFAULT_STATE_DIR/install-manifest"
		FOUND_VIA="$DEFAULT_STATE_DIR"
	fi
	return 0
}

resolve_defaults
find_state_manifest

# The manifest is authoritative when the caller did not override paths.
# It records bin, data and state locations in one file.
MAN_BIN=""
MAN_DATA=""
MAN_STATE=""

contain_manifest() {
	MAN_BIN=""
	MAN_DATA=""
	MAN_STATE=""
	[ -f "$1" ] || return 0
	while IFS='=' read -r key value; do
		case $key in
		bin)   MAN_BIN=$value ;;
		data)  MAN_DATA=$value ;;
		state) MAN_STATE=$value ;;
		esac
	done < "$1"
}

if [ -n "$STATE_MANIFEST" ]; then
	contain_manifest "$STATE_MANIFEST"
	if [ -z "$MAN_BIN" ] || [ -z "$MAN_DATA" ]; then
		warn "install manifest at $STATE_MANIFEST is missing bin/data entries"
	fi
	if [ -z "$BIN_DIR" ] && [ -n "$MAN_BIN" ]; then
		# The manifest records the full binary path; accept a bare
		# directory too, in case of older manifests.
		case $MAN_BIN in
		*/cnaax) BIN_DIR=${MAN_BIN%/cnaax} ;;
		*)       BIN_DIR=$MAN_BIN ;;
		esac
	fi
	if [ -z "$DATA_DIR" ] && [ -n "$MAN_DATA" ]; then DATA_DIR=$MAN_DATA ; fi
	if [ -n "$STATE_DIR" ] && [ "$STATE_DIR" != "${MAN_STATE:-}" ]; then
		warn "--state-dir override used instead of manifest state $MAN_STATE"
	fi
	if [ -z "$STATE_DIR" ]; then
		STATE_DIR=${MAN_STATE:-"$DEFAULT_STATE_DIR"}
	fi
fi

if [ -z "$BIN_DIR" ] || [ -z "$DATA_DIR" ]; then
	# No manifest: fall back to the standard locations.
	if [ "$IS_ROOT" -eq 1 ]; then
		[ -n "$BIN_DIR" ]  || BIN_DIR=/usr/local/bin
		[ -n "$DATA_DIR" ] || DATA_DIR=/usr/share/cnaax
	else
		[ -n "$BIN_DIR" ]  || BIN_DIR="$HOME/.local/bin"
		[ -n "$DATA_DIR" ] || DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/cnaax"
	fi
	warn "no install manifest found${FOUND_VIA:+ in $FOUND_VIA}; using standard locations"
fi

[ -n "$STATE_DIR" ] || STATE_DIR=$DEFAULT_STATE_DIR

# Refuse the filesystem root outright; nothing sane lives there.
for loc in "$BIN_DIR" "$DATA_DIR" "$STATE_DIR"; do
	[ -n "$loc" ] || continue
	case ${loc%/} in
	"") fail "refusing to operate on the filesystem root" ;;
	esac
done

printf 'CNAAX uninstaller\n'
printf '%s\n' "==================================="
printf '%s\n' "binary: $BIN_DIR/cnaax"
printf '%s\n' "data:   $DATA_DIR"
printf '%s\n' "state:  $STATE_DIR"

# ---------------------------------------------------------------------------
# safety rails
# ---------------------------------------------------------------------------

# refuse_wholesale returns 0 when a whole-tree removal of the path must be
# refused: the filesystem root, any top-level entry, and system roots or
# their direct children. Deeper paths (for example /var/lib/cnaax, the
# default root state directory, or /usr/share/cnaax/rules) stay reachable
# because they are explicit, CNAAX-owned install locations. Relative and
# ambiguous paths are refused for wholesale operations.
refuse_wholesale() {
	case $1 in
	"" | / | . | ..)
		return 0
		;;
	*/)
		return 0
		;;
	/*)
		: ;;
	*)
		return 0
		;;
	esac
	case $1 in
	/etc|/usr|/var|/boot|/dev|/proc|/sys|/run|/bin|/sbin|/lib|/lib64|/opt|/home|/root)
		return 0
		;;
	esac
	case ${1#/} in
	*/*) : ;;
	*)
		return 0 # a top-level directory, e.g. /srv
		;;
	esac
	parent=$(dirname "$1")
	case $parent in
	/etc|/usr|/var|/boot|/dev|/proc|/sys|/run|/bin|/sbin|/lib|/lib64|/opt|/home)
		return 0 # direct children of system roots, e.g. /var/lib
		;;
	esac
	return 1
}

# ---------------------------------------------------------------------------
# remove the binary
# ---------------------------------------------------------------------------

step "Removing binary"

if [ -f "$BIN_DIR/cnaax" ]; then
	if rm -f "$BIN_DIR/cnaax" 2>/dev/null; then
		ok "removed $BIN_DIR/cnaax"
	else
		fail "cannot remove $BIN_DIR/cnaax"
	fi
else
	warn "$BIN_DIR/cnaax not found (nothing to remove)"
fi

# Remove a stale temporary binary if an install died mid-copy.
for stale in "$BIN_DIR"/.cnaax.tmp.*; do
	if [ -f "$stale" ]; then
		rm -f "$stale"
		ok "removed leftover temporary $stale"
	fi
done

# Prune a directory if uninstall made it empty. Refuses protected paths.
safely_rmdir() {
	if [ -d "$1" ] && ! refuse_wholesale "$1" && ! prune_blocked "$1"; then
		if rmdir "$1" 2>/dev/null; then
			ok "removed empty directory $1"
		fi
	fi
}

# Shared XDG roots are left alone even when empty: they predate CNAAX and
# other applications expect them to exist.
prune_blocked() {
	case $1 in
	"$HOME"/.local | "$HOME"/.local/share | "$HOME"/.local/state | \
	"$HOME"/.local/bin | "$HOME"/.config | "$HOME"/.cache)
		return 0
		;;
	esac
	return 1
}

safely_rmdir "$BIN_DIR"

# ---------------------------------------------------------------------------
# remove the data directory
# ---------------------------------------------------------------------------

step "Removing rules and profiles"

remove_recorded_files() {
	manifest=$1
	base=$2

	removed=0
	while IFS= read -r rel; do
		[ -n "$rel" ] || continue
		case $rel in
		rules/*|profiles/*) ;;
		*) continue ;;
		esac
		if [ -f "$base/$rel" ]; then
			rm -f "$base/$rel"
			removed=$((removed + 1))
		fi
	done <"$manifest"

	if [ "$removed" -gt 0 ]; then
		ok "removed $removed data file(s)"
	elif [ -f "$manifest" ]; then
		ok "no recorded data file(s) present (already clean)"
	fi

	# Prune the directories CNAAX created for its own layout, deepest
	# first. rmdir only succeeds on truly empty directories, so anything
	# that is not empty after the removal above is left untouched.
	dirs=$(while IFS= read -r rel; do
		case $rel in
		rules/*|profiles/*) ;;
		*) continue ;;
		esac
		dir=${rel%/*}
		printf '%s\n' "$dir"
	done <"$manifest" | sort -r -u)

	for dir in $dirs; do
		cur=$dir
		while [ -n "$cur" ]; do
			if [ -d "$base/$cur" ]; then
				rmdir "$base/$cur" 2>/dev/null || break
			fi
			case $cur in
			*/*) cur=${cur%/*} ;;
			*)   cur="" ;;
			esac
		done
	done
}

if [ -f "$DATA_DIR/.manifest" ]; then
	remove_recorded_files "$DATA_DIR/.manifest" "$DATA_DIR"
elif [ -d "$DATA_DIR" ]; then
	# No manifest (very old install): remove only the CNAAX-owned trees.
	remove_own_trees() {
		removed=0
		for sub in rules profiles; do
			tree=$DATA_DIR/$sub
			[ -d "$tree" ] || continue
			find "$tree" -type f \( -name '*.yaml' -o -name '*.yml' \) -exec rm -f {} +
			nleft=$(find "$tree" -type f 2>/dev/null | wc -l | tr -d ' ')
			if [ "$nleft" -gt 0 ]; then
				warn "$tree still holds $nleft non-YAML file(s); left untouched"
			elif refuse_wholesale "$tree"; then
				warn "refusing wholesale removal of $tree; remove it manually if desired"
			else
				rm -rf "$tree"
				removed=$((removed + 1))
			fi
		done
		if [ "$removed" -gt 0 ]; then
			ok "removed CNAAX-owned rules/profiles trees (legacy layout)"
		fi
	}
	remove_own_trees
	warn "no .manifest found; only the rules/ and profiles/ trees were touched"
fi

if [ -f "$DATA_DIR/.manifest" ]; then
	rm -f "$DATA_DIR/.manifest"
	ok "removed $DATA_DIR/.manifest"
fi

safely_rmdir "$DATA_DIR"

if [ -d "$DATA_DIR" ]; then
	left=$(find "$DATA_DIR" -type f 2>/dev/null | wc -l | tr -d ' ')
	if [ "$left" -gt 0 ]; then
		warn "$DATA_DIR still holds $left file(s) not installed by CNAAX; left untouched"
	else
		warn "$DATA_DIR contains only empty directories; left untouched"
	fi
fi

# Prune an empty share (or equivalent) parent directory.
safely_rmdir "$(dirname "$DATA_DIR")"

# ---------------------------------------------------------------------------
# state directory
# ---------------------------------------------------------------------------

step "Handling state"

if [ "$PURGE" -eq 1 ]; then
	if [ "$IS_TTY" = "1" ] && [ "$CONFIRMED" -eq 0 ]; then
		printf '%s' "Purge $STATE_DIR including transactions and backups? [y/N]: "
		answer=""
		IFS= read -r answer < /dev/tty 2>/dev/null || true
		case $answer in
		[Yy]*)
			ok "confirmed"
			;;
		*)
			warn "keeping $STATE_DIR (--purge requires confirmation)"
			PURGE=0
			;;
		esac
	elif [ "$CONFIRMED" -eq 0 ]; then
		fail "--purge would delete transactions and backups; re-run with --yes to confirm"
	fi

	if [ "$PURGE" -eq 1 ]; then
		if refuse_wholesale "$STATE_DIR"; then
			fail "refusing wholesale removal of $STATE_DIR; pass an absolute, dedicated --state-dir"
		fi
		if [ -d "$STATE_DIR" ]; then
			rm -rf "$STATE_DIR" && ok "purged $STATE_DIR" || fail "cannot purge $STATE_DIR"
		else
			warn "$STATE_DIR not found (nothing to purge)"
		fi
	fi
else
	if [ -d "$STATE_DIR" ]; then
		txn_count=0
		if [ -d "$STATE_DIR/transactions" ]; then
			txn_count=$(find "$STATE_DIR/transactions" -type f -name '*.json' 2>/dev/null | wc -l | tr -d ' ')
		fi
		if [ "$txn_count" -gt 0 ]; then
			warn "$STATE_DIR preserved: $txn_count transaction(s) remain for rollback"
			warn "remove them with --purge when you are certain they are not needed"
		else
			warn "$STATE_DIR preserved (no transactions found)"
		fi
	else
		ok "no state directory at $STATE_DIR (nothing preserved)"
	fi
fi

# The install manifest documents where the preserved state lives; reruns and
# later --purge invocations rely on it. It is removed together with the state
# directory on --purge.
if [ -n "$STATE_MANIFEST" ] && [ "$PURGE" -eq 0 ]; then
	ok "install manifest kept at $STATE_MANIFEST (state preserved)"
fi

step "Uninstall complete"
printf '%s\n' ""
warn "PATH entries pointing at $BIN_DIR can stay; they simply become inert."
