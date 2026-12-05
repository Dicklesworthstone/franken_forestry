#!/usr/bin/env bash
# scripts/host/sealer-user.sh (BD-080, §27.7, LEAD DECISION B3D-WP-02b-05):
# Provision the `fforest-sealer` OS account, groups, 0700 private store/scratch,
# and client-group socket directory on admitted Linux or macOS hosts.
#
#   scripts/host/sealer-user.sh --dry-run [--os linux|macos]   print the exact commands; change nothing
#   sudo scripts/host/sealer-user.sh                           owner runs once on target host
#
# Exit codes: 0 done or dry run; 2 usage; 7 not root (real run only); 5 provisioning command failed.
set -euo pipefail

SERVICE_USER="fforest-sealer"
SERVICE_GROUP="fforest-sealer"
CLIENT_GROUP="fforest-sealer-clients"
DRY_RUN=0
OS_OVERRIDE=""

usage() {
  echo "usage: $0 [--dry-run] [--os linux|macos]" >&2
  exit 2
}

while [ $# -gt 0 ]; do
  case "$1" in
    --dry-run) DRY_RUN=1 ;;
    --os) [ $# -ge 2 ] || usage; OS_OVERRIDE="$2"; shift ;;
    -h|--help) usage ;;
    *) usage ;;
  esac
  shift
done

if [ -n "$OS_OVERRIDE" ]; then
  case "$OS_OVERRIDE" in
    linux|Linux) OS="Linux" ;;
    macos|Darwin|darwin) OS="Darwin" ;;
    *) echo "sealer-user.sh: unsupported --os $OS_OVERRIDE (expected linux or macos)" >&2; exit 2 ;;
  esac
else
  OS="$(uname -s)"
fi

case "$OS" in
  Linux)
    BASE_DIR="/var/lib/fforest-sealer"
    STORE_DIR="/var/lib/fforest-sealer/store"
    SCRATCH_DIR="/var/lib/fforest-sealer/scratch"
    SOCK_PARENT="/run/fforest-sealer"
    SOCK_DIR="/run/fforest-sealer/sock"
    ;;
  Darwin)
    BASE_DIR="/usr/local/var/fforest-sealer"
    STORE_DIR="/usr/local/var/fforest-sealer/store"
    SCRATCH_DIR="/usr/local/var/fforest-sealer/scratch"
    SOCK_PARENT="/usr/local/var/run/fforest-sealer"
    SOCK_DIR="/usr/local/var/run/fforest-sealer/sock"
    ;;
  *)
    echo "sealer-user.sh: unsupported OS $OS (admitted: Linux, Darwin)" >&2
    exit 2
    ;;
esac

act() {
  if [ "$DRY_RUN" -eq 1 ]; then
    printf 'would run:'
    printf ' %q' "$@"
    printf '\n'
  else
    printf 'running:'
    printf ' %q' "$@"
    printf '\n'
    "$@" || { echo "sealer-user.sh: command failed: $*" >&2; exit 5; }
  fi
}

echo "sealer role plan: user=$SERVICE_USER group=$SERVICE_GROUP client_group=$CLIENT_GROUP os=$OS dry_run=$DRY_RUN"
echo "layout: store=$STORE_DIR (0700 $SERVICE_USER:$SERVICE_GROUP) scratch=$SCRATCH_DIR (0700 $SERVICE_USER:$SERVICE_GROUP) sock_dir=$SOCK_DIR (0750 $SERVICE_USER:$CLIENT_GROUP; socket 0660)"

if [ "$DRY_RUN" -eq 0 ] && [ "$(id -u)" -ne 0 ]; then
  echo "sealer-user.sh: run as root (sudo) to provision; use --dry-run to print the plan. Nothing was changed." >&2
  exit 7
fi

case "$OS" in
  Linux)
    if [ "$DRY_RUN" -eq 1 ] || ! getent group "$SERVICE_GROUP" >/dev/null 2>&1; then
      act groupadd --system "$SERVICE_GROUP"
    fi
    if [ "$DRY_RUN" -eq 1 ] || ! getent group "$CLIENT_GROUP" >/dev/null 2>&1; then
      act groupadd --system "$CLIENT_GROUP"
    fi
    if [ "$DRY_RUN" -eq 1 ] || ! id -u "$SERVICE_USER" >/dev/null 2>&1; then
      act useradd --system --gid "$SERVICE_GROUP" --home-dir /var/empty --no-create-home --shell /usr/sbin/nologin "$SERVICE_USER"
    fi
    ;;
  Darwin)
    if [ "$DRY_RUN" -eq 1 ]; then
      SVC_ID="<free-system-id>"
      CLI_GID="<free-client-gid>"
    else
      used="$({ dscl . -list /Users UniqueID | awk '{print $2}'; dscl . -list /Groups PrimaryGroupID | awk '{print $2}'; } 2>/dev/null | sort -n | uniq)"
      n=310
      while printf '%s\n' "$used" | grep -qx "$n"; do n=$((n + 1)); done
      SVC_ID="$n"
      n=$((n + 1))
      while printf '%s\n' "$used" | grep -qx "$n"; do n=$((n + 1)); done
      CLI_GID="$n"
    fi
    if [ "$DRY_RUN" -eq 1 ] || ! dscl . -read "/Groups/$SERVICE_GROUP" >/dev/null 2>&1; then
      act dscl . -create "/Groups/$SERVICE_GROUP"
      act dscl . -create "/Groups/$SERVICE_GROUP" PrimaryGroupID "$SVC_ID"
    fi
    if [ "$DRY_RUN" -eq 1 ] || ! dscl . -read "/Groups/$CLIENT_GROUP" >/dev/null 2>&1; then
      act dscl . -create "/Groups/$CLIENT_GROUP"
      act dscl . -create "/Groups/$CLIENT_GROUP" PrimaryGroupID "$CLI_GID"
    fi
    if [ "$DRY_RUN" -eq 1 ] || ! id -u "$SERVICE_USER" >/dev/null 2>&1; then
      act dscl . -create "/Users/$SERVICE_USER"
      act dscl . -create "/Users/$SERVICE_USER" UniqueID "$SVC_ID"
      act dscl . -create "/Users/$SERVICE_USER" PrimaryGroupID "$SVC_ID"
      act dscl . -create "/Users/$SERVICE_USER" UserShell /usr/bin/false
      act dscl . -create "/Users/$SERVICE_USER" NFSHomeDirectory /var/empty
      act dscl . -create "/Users/$SERVICE_USER" RealName "FrankenForestry sealer role"
      act dscl . -create "/Users/$SERVICE_USER" IsHidden 1
    fi
    ;;
esac

act install -d -o "$SERVICE_USER" -g "$SERVICE_GROUP" -m 0700 "$BASE_DIR"
act install -d -o "$SERVICE_USER" -g "$SERVICE_GROUP" -m 0700 "$STORE_DIR"
act install -d -o "$SERVICE_USER" -g "$SERVICE_GROUP" -m 0700 "$SCRATCH_DIR"
act install -d -o "$SERVICE_USER" -g "$CLIENT_GROUP" -m 0750 "$SOCK_PARENT"
act install -d -o "$SERVICE_USER" -g "$CLIENT_GROUP" -m 0750 "$SOCK_DIR"

if [ "$DRY_RUN" -eq 1 ]; then
  echo "dry run: nothing was changed"
fi
