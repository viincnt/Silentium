#!/bin/sh
# Silentium installer for macOS.
# https://usesilentium.vercel.app/download
#
# Usage:
#   curl -fsSL https://usesilentium.vercel.app/install.sh | sh
#   curl -fsSL https://usesilentium.vercel.app/install.sh | sh -s -- --uninstall
#   curl -fsSL https://usesilentium.vercel.app/install.sh | sh -s -- --version 1.0.0
#
# What it does:
#   1. Finds the latest release of https://github.com/viincnt/Silentium (or the
#      one you ask for with --version).
#   2. Downloads Silentium-<version>-macos-<arch>.zip and SHA256SUMS.txt from
#      that release, into a temporary directory that is removed on exit.
#   3. Checks the zip against its published SHA-256. On a mismatch it stops
#      before installing anything.
#   4. Replaces /Applications/Silentium.app (or ~/Applications when
#      /Applications is not writable) with the app in the zip.
#
# It needs curl, unzip or ditto, and shasum. It refuses to run as root, talks
# only to github.com, and writes only to the applications folder and its
# temporary directory.
#
# For testing, SILENTIUM_BASE (a URL or file:// path that holds the two files)
# and SILENTIUM_DIR (where the app goes) override the defaults.

# Behave as POSIX sh when piped to zsh.
if [ -n "${ZSH_VERSION:-}" ]; then emulate sh; fi

set -eu
umask 022

REPO=viincnt/Silentium
APP=Silentium.app

if [ -t 1 ] && [ -z "${NO_COLOR:-}" ] && [ "${TERM:-dumb}" != dumb ]; then
  esc=$(printf '\033')
  BOLD="${esc}[1m" DIM="${esc}[2m" RED="${esc}[31m" GREEN="${esc}[32m" RESET="${esc}[0m"
else
  BOLD='' DIM='' RED='' GREEN='' RESET=''
fi

say() { printf '%s\n' "$*"; }
step() { printf '  %s%-11s%s %s\n' "$GREEN" "$1" "$RESET" "$2"; }
die() {
  printf '\n  %sx%s  %s\n' "$RED" "$RESET" "$1" >&2
  shift
  for line in "$@"; do printf '     %s\n' "$line" >&2; done
  printf '\n' >&2
  exit 1
}

uninstall=0
version=${SILENTIUM_VERSION:-}
while [ $# -gt 0 ]; do
  case $1 in
    --uninstall) uninstall=1 ;;
    --version) shift; version=${1:-} ;;
    --version=*) version=${1#--version=} ;;
    -h | --help)
      say "Usage: install.sh [--version X.Y.Z] [--uninstall]"
      exit 0 ;;
    *) die "Unknown option: $1" "Try --help." ;;
  esac
  shift
done

say ''
say "  ${BOLD}Silentium${RESET}"
say "  ${DIM}a terminal emulator written in Rust${RESET}"
say ''

[ "$(uname -s)" = Darwin ] || die "This installer is for macOS." \
  "Windows: irm https://usesilentium.vercel.app/install.ps1 | iex" \
  "Linux has no build yet."
[ "$(id -u)" -ne 0 ] || die "Do not run this as root." "It installs for your own user."

# Where the app goes.
if [ -n "${SILENTIUM_DIR:-}" ]; then
  dir=$SILENTIUM_DIR
elif [ -w /Applications ]; then
  dir=/Applications
else
  dir=$HOME/Applications
fi
target=$dir/$APP

if [ "$uninstall" = 1 ]; then
  if [ -d "$target" ]; then
    rm -rf "$target"
    step "removed" "$target"
  else
    step "nothing to remove" "$target is not there"
  fi
  say "  ${DIM}Settings stay in ~/.config/silentium; delete the folder to remove them too.${RESET}"
  say ''
  exit 0
fi

case $(uname -m) in
  arm64 | aarch64) arch=aarch64 ;;
  *) die "Silentium for macOS needs an Apple silicon Mac (this one is $(uname -m))." ;;
esac

command -v curl >/dev/null 2>&1 || die "curl is required."
command -v shasum >/dev/null 2>&1 || die "shasum is required."

# The version: the one asked for, or where the "latest" page of the repository
# leads (no API, so no rate limit and no JSON to parse).
if [ -z "$version" ]; then
  final=$(curl -fsSL -o /dev/null -w '%{url_effective}' "https://github.com/$REPO/releases/latest") \
    || die "Could not reach github.com." "Check your connection and try again."
  tag=${final##*/}
  version=${tag#v}
  case $version in
    [0-9]*.[0-9]*.[0-9]*) ;;
    *) die "Silentium has no published release yet." "See https://github.com/$REPO/releases" ;;
  esac
fi
version=${version#v}

zip=Silentium-$version-macos-$arch.zip
base=${SILENTIUM_BASE:-https://github.com/$REPO/releases/download/v$version}

work=$(mktemp -d "${TMPDIR:-/tmp}/silentium.XXXXXX")
trap 'rm -rf "$work"' EXIT INT TERM

step "version" "$version for macOS ($arch)"

curl -fsSL "$base/$zip" -o "$work/$zip" 2>/dev/null \
  || die "Could not download $zip." \
    "This release may have no build for your Mac: $base"
curl -fsSL "$base/SHA256SUMS.txt" -o "$work/SHA256SUMS.txt" 2>/dev/null \
  || die "Could not download the checksums of this release." "Nothing was installed."
step "downloaded" "$zip"

expected=$(awk -v f="$zip" '$2 == f || $2 == "*" f { print $1; exit }' "$work/SHA256SUMS.txt")
[ -n "$expected" ] || die "The release publishes no checksum for $zip." "Nothing was installed."
actual=$(shasum -a 256 "$work/$zip" | awk '{ print $1 }')
[ "$expected" = "$actual" ] || die "The download does not match its checksum." \
  "expected $expected" "got      $actual" "Nothing was installed."
step "verified" "SHA-256 $(printf '%s' "$actual" | cut -c1-16)..."

mkdir -p "$work/out"
if command -v ditto >/dev/null 2>&1; then
  ditto -x -k "$work/$zip" "$work/out"
else
  unzip -q "$work/$zip" -d "$work/out"
fi
[ -d "$work/out/$APP" ] || die "The download holds no $APP." "Nothing was installed."

mkdir -p "$dir"
if [ -d "$target" ]; then
  # The new app takes its place by a rename, so a failed copy never leaves
  # half of an app there.
  mv "$target" "$work/old.app"
fi
if ! ditto "$work/out/$APP" "$target" 2>/dev/null && ! cp -R "$work/out/$APP" "$target"; then
  [ -d "$work/old.app" ] && mv "$work/old.app" "$target"
  die "Could not write $target." "The previous version, if any, was put back."
fi
xattr -dr com.apple.quarantine "$target" 2>/dev/null || true
step "installed" "$target"

say ''
say "  ${BOLD}Open it:${RESET} open \"$target\""
say "  ${DIM}It is not notarized yet; if macOS asks, right-click it and choose Open.${RESET}"
say ''
