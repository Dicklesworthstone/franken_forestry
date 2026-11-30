#!/usr/bin/env bash
# scripts/host/mirror-user.sh (BD-115, B3D-WP-03-48): provision the `fforest-mirror` OS account and its directories.
#
#   scripts/host/mirror-user.sh --dry-run [--root DIR]    print the plan; change nothing
#   sudo scripts/host/mirror-user.sh [--root DIR]         the owner runs this once in M0 week 1, before the capture
#
# The mirror role is held only by the OS account `fforest-mirror` (INV-DATA-9). tools/week1/capture.py checks the
# effective uid against this account before any I/O (FFOREST-REF-330 otherwise); nothing here or there lets a flag or
# an environment variable assert the role. The account has no login shell and no home. `mirror/` is owned by it and
# readable by others (T1/T2 bytes and receipts); `custody/` is owned by it, mode 0700, unreadable by agent accounts
# (protected bytes and raw headers).
#
# NOTE: scripts/host/sealer-user.sh (BD-080) did not exist when this was written, so this follows the bead text.
# Exit codes: 0 done or dry run; 2 usage; 7 not root (a real run only); 5 a provisioning command failed.
set -euo pipefail

USER_NAME="fforest-mirror"
GROUP_NAME="fforest-mirror"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
DRY_RUN=0

usage() { echo "usage: $0 [--dry-run] [--root DIR]" >&2; exit 2; }

while [ $# -gt 0 ]; do
  case "$1" in
    --dry-run) DRY_RUN=1 ;;
    --root) [ $# -ge 2 ] || usage; ROOT="$2"; shift ;;
    -h|--help) usage ;;
    *) usage ;;
  esac
  shift
done

OS="$(uname -s)"

# act CMD...: print the command (dry run) or print and run it. A failure is exit 5.
act() {
  if [ "$DRY_RUN" -eq 1 ]; then
    printf 'would run:'; printf ' %q' "$@"; printf '\n'
  else
    printf 'running:'; printf ' %q' "$@"; printf '\n'
    "$@" || { echo "mirror-user.sh: command failed: $*" >&2; exit 5; }
  fi
}

account_exists() { id -u "$USER_NAME" >/dev/null 2>&1; }

# next_free_id: the first id from 300 up that no user or group uses (macOS directory service; read-only).
next_free_id() {
  local used n
  used="$( { dscl . -list /Users UniqueID | awk '{print $2}'; dscl . -list /Groups PrimaryGroupID | awk '{print $2}'; } 2>/dev/null | sort -n | uniq)"
  n=300
  while printf '%s\n' "$used" | grep -qx "$n"; do n=$((n + 1)); done
  echo "$n"
}

echo "mirror role plan: user=$USER_NAME group=$GROUP_NAME root=$ROOT os=$OS dry_run=$DRY_RUN"
echo "ownership: $ROOT/mirror -> $USER_NAME:$GROUP_NAME mode 0755; $ROOT/custody -> $USER_NAME:$GROUP_NAME mode 0700"

if [ "$DRY_RUN" -eq 0 ] && [ "$(id -u)" -ne 0 ]; then
  echo "mirror-user.sh: run as root (sudo) to provision; use --dry-run to print the plan. Nothing was changed." >&2
  exit 7
fi

if account_exists; then
  echo "account $USER_NAME already exists: account creation skipped"
else
  case "$OS" in
    Linux)
      act groupadd --system "$GROUP_NAME"
      act useradd --system --gid "$GROUP_NAME" --home-dir /var/empty --no-create-home --shell /usr/sbin/nologin "$USER_NAME"
      ;;
    Darwin)
      ID="$(next_free_id 2>/dev/null || echo 300)"
      act dscl . -create "/Groups/$GROUP_NAME"
      act dscl . -create "/Groups/$GROUP_NAME" PrimaryGroupID "$ID"
      act dscl . -create "/Users/$USER_NAME"
      act dscl . -create "/Users/$USER_NAME" UniqueID "$ID"
      act dscl . -create "/Users/$USER_NAME" PrimaryGroupID "$ID"
      act dscl . -create "/Users/$USER_NAME" UserShell /usr/bin/false
      act dscl . -create "/Users/$USER_NAME" NFSHomeDirectory /var/empty
      act dscl . -create "/Users/$USER_NAME" RealName "FrankenForestry mirror role"
      act dscl . -create "/Users/$USER_NAME" IsHidden 1
      ;;
    *)
      echo "mirror-user.sh: unsupported OS $OS" >&2
      exit 2
      ;;
  esac
fi

# The directories. install -d creates missing parents with the same owner and mode; custody stays 0700.
act install -d -o "$USER_NAME" -g "$GROUP_NAME" -m 0755 "$ROOT/mirror" "$ROOT/mirror/week1"
act install -d -o "$USER_NAME" -g "$GROUP_NAME" -m 0700 "$ROOT/custody" "$ROOT/custody/week1"

echo "next: the owner sets user_agent, redirect_hosts and max_requests_per_s in registries/mirror_identity.toml,"
echo "then runs, as $USER_NAME: python3 -I tools/week1/capture.py --manifest registries/m0_week1_mirror.toml"
if [ "$DRY_RUN" -eq 1 ]; then echo "dry run: nothing was changed"; fi
