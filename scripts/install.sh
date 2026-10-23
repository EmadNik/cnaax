#!/bin/sh
# CNAAX installer and uninstaller.
#
# Default locations:
#   root : binary /usr/local/bin/cnaax, data /usr/share/cnaax, state /var/lib/cnaax
#   user : binary ~/.local/bin/cnaax,   data ~/.local/share/cnaax
#
# Usage:
#   scripts/install.sh [--prefix DIR] [--bin-dir DIR] [--data-dir DIR] [--no-build]
#   scripts/install.sh --uninstall [--prefix DIR | --bin-dir DIR | --data-dir DIR]

set -eu

SCRIPT_DIR=$(cd "$(dirname "$0")" && pwd)
REPO_DIR=$(cd "$SCRIPT_DIR/.." && pwd)

DEFAULT_PREFIX="/usr/local"
USER_PREFIX=$(cd "${XDG_DATA_HOME:-$HOME/.local/share}/.." 2>/dev/null && pwd || echo "$HOME/.local")

PREFIX=""
PREFIX_GIVEN=0
BIN_DIR=""
DATA_DIR=""
STATE_DIR="/var/lib/cnaax"
DO_BUILD=1
UNINSTALL=0

log() {
	printf '%s\n' "$*"
}

die() {
	printf 'install.sh: error: %s\n' "$*" >&2
	exit 1
}

usage() {
	cat <<EOF
Install the CNAAX auditing tool and its rule/profile data.

Options:
  --prefix DIR     Installation prefix (default: /usr/local for root, ~/.local for user)
  --bin-dir DIR    Directory for the cnaax binary (default: PREFIX/bin)
  --data-dir DIR   Directory for rules and profiles (default: root /usr/share/cnaax,
                   user ~/.local/share/cnaax, or PREFIX/share/cnaax with explicit --prefix)
  --no-build       Reuse the existing ./bin/cnaax binary instead of building
  --uninstall      Remove the installed binary and CNAAX data directory
  -h, --help       Show this help
EOF
}

need_go() {
	if ! command -v go >/dev/null 2>&1; then
		if [ -x "$REPO_DIR/bin/cnaax" ]; then
			log "note: go not found, reusing existing $REPO_DIR/bin/cnaax"
			DO_BUILD=0
			return
		fi
		die "go is not installed and no ./bin/cnaax exists (install Go 1.24+ or run: make build)"
	fi
}

build_binary() {
	log "Building cnaax (go build is cached, this is fast)"
	( cd "$REPO_DIR" && go build -trimpath -ldflags "-s -w" -o bin/cnaax ./cmd/cnaax )
}

install_tree() {
	# install_tree SRC DEST  -- copies *.yaml/*.yml preserving the layout
	src_dir=$1
	dst_dir=$2

	mkdir -p "$dst_dir"
	find "$src_dir" -type f \( -name '*.yaml' -o -name '*.yml' \) -print | while IFS= read -r file; do
		rel=${file#"$src_dir"/}
		target_dir=$dst_dir/$(dirname "$rel")
		mkdir -p "$target_dir"
		cp -p "$file" "$dst_dir/$rel"
	done
}

uninstall_paths() {
	bin_dir=$1
	data_dir=$2

	if [ -e "$bin_dir/cnaax" ]; then
		rm -f "$bin_dir/cnaax"
		log "Removed $bin_dir/cnaax"
	else
		log "note: $bin_dir/cnaax not found (nothing to remove)"
	fi

	case $data_dir in
	*/cnaax)
		if [ -d "$data_dir" ]; then
			rm -rf "$data_dir"
			log "Removed $data_dir"
		else
			log "note: $data_dir not found (nothing to remove)"
		fi
		;;
	*)
		log "note: refusing to remove unexpected data dir $data_dir"
		;;
	esac

	# Prune directories that are now empty (rmdir never removes content).
	share_dir=$(dirname "$data_dir")
	if [ "$share_dir" != "/" ] && [ -d "$share_dir" ]; then
		rmdir "$share_dir" 2>/dev/null || true
	fi
	if [ "$bin_dir" != "/" ] && [ -d "$bin_dir" ]; then
		rmdir "$bin_dir" 2>/dev/null || true
	fi
}

main() {
	while [ $# -gt 0 ]; do
		case $1 in
		--prefix)
			[ $# -ge 2 ] || die "--prefix requires an argument"
			PREFIX=$2
			PREFIX_GIVEN=1
			shift 2
			;;
		--bin-dir)
			[ $# -ge 2 ] || die "--bin-dir requires an argument"
			BIN_DIR=$2
			shift 2
			;;
		--data-dir)
			[ $# -ge 2 ] || die "--data-dir requires an argument"
			DATA_DIR=$2
			shift 2
			;;
		--no-build)
			DO_BUILD=0
			shift
			;;
		--uninstall)
			UNINSTALL=1
			shift
			;;
		-h | --help)
			usage
			exit 0
			;;
		*)
			die "unknown option $1 (use --help)"
			;;
		esac
	done

	# Defaults depend on privileges. The Go binary resolves the same default
	# data locations, so user installs work without extra configuration.
	if [ "$(id -u)" -eq 0 ]; then
		[ -n "$PREFIX" ] || PREFIX=$DEFAULT_PREFIX
	else
		[ -n "$PREFIX" ] || PREFIX="$USER_PREFIX"
	fi
	[ -n "$BIN_DIR" ] || BIN_DIR="$PREFIX/bin"
	if [ -z "$DATA_DIR" ]; then
		if [ "$(id -u)" -eq 0 ]; then
			DATA_DIR="/usr/share/cnaax"
		elif [ "$PREFIX_GIVEN" -eq 1 ]; then
			DATA_DIR="$PREFIX/share/cnaax"
		else
			DATA_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/cnaax"
		fi
	fi

	if [ "$UNINSTALL" -eq 1 ]; then
		uninstall_paths "$BIN_DIR" "$DATA_DIR"
		log "Uninstall complete."
		return 0
	fi

	# Sanity checks
	[ -d "$REPO_DIR/cmd/cnaax" ] || die "incomplete CNAAX repository at $REPO_DIR"
	command -v install >/dev/null 2>&1 || die "'install' utility is required"
	command -v find >/dev/null 2>&1 || die "'find' utility is required"

	if [ "$DO_BUILD" -eq 1 ]; then
		need_go
		build_binary
	elif [ ! -x "$REPO_DIR/bin/cnaax" ]; then
		die "--no-build requires an existing $REPO_DIR/bin/cnaax (run: make build)"
	fi

	log "Installing:"
	log "  binary -> $BIN_DIR/cnaax"
	log "  rules   -> $DATA_DIR/rules"
	log "  profiles -> $DATA_DIR/profiles"

	mkdir -p "$BIN_DIR" "$DATA_DIR"
	install -m 0755 "$REPO_DIR/bin/cnaax" "$BIN_DIR/cnaax.new" && mv -f "$BIN_DIR/cnaax.new" "$BIN_DIR/cnaax"

	install_tree "$REPO_DIR/rules" "$DATA_DIR/rules"
	install_tree "$REPO_DIR/profiles" "$DATA_DIR/profiles"

	# Pre-created state directory for privileged runs. The engine also
	# creates it on demand; doing it here keeps permissions explicit.
	if [ "$(id -u)" -eq 0 ]; then
		mkdir -p "$STATE_DIR/transactions"
		chmod 0700 "$STATE_DIR" "$STATE_DIR/transactions"
		log "  state   -> $STATE_DIR"
	fi

	# Verification: installed binary must be runnable and the installed
	# rules and profiles must validate cleanly.
	log "Verifying installation"
	"$BIN_DIR/cnaax" version >/dev/null

	CNAAX_RULES_DIR="$DATA_DIR/rules" CNAAX_PROFILES_DIR="$DATA_DIR/profiles" \
		"$BIN_DIR/cnaax" rules validate
	CNAAX_RULES_DIR="$DATA_DIR/rules" CNAAX_PROFILES_DIR="$DATA_DIR/profiles" \
		"$BIN_DIR/cnaax" profile validate

	"$BIN_DIR/cnaax" detect >/dev/null 2>&1 && log "  detect: ok" || log "  detect: limited (run from an account that can inspect the system)"

	log "Install complete."
	if [ "$(id -u)" -ne 0 ]; then
		case ":$PATH:" in
		*":$BIN_DIR:"*) ;;
		*)
			log "note: $BIN_DIR is not in your PATH. Add it:"
			log "      export PATH=\"$BIN_DIR:\$PATH\""
			;;
		esac
	fi
	log ""
	log "Next steps:"
	log "  $BIN_DIR/cnaax detect"
	log "  $BIN_DIR/cnaax audit --profile standard"
	log "  sudo $BIN_DIR/cnaax plan --profile strict --dry-run"
	log "  sudo $BIN_DIR/cnaax apply --profile standard --safe"
}

main "$@"
