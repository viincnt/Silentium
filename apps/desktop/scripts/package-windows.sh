#!/bin/sh
# Builds the Windows release and zips it as the updater expects:
# Silentium-<version>-windows-<arch>.zip, holding silentium.exe.
#
# Meant for the CI runner (Git Bash, PowerShell's `Compress-Archive`), and
# works the same on a Windows machine with Rust installed:
#
#   sh scripts/package-windows.sh

set -eu

cd "$(dirname "$0")/.."

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
arch=x86_64

cargo build --release

out=target/release/bundle
rm -rf "$out"
mkdir -p "$out/stage"
cp target/release/silentium.exe "$out/stage/silentium.exe"

zip="Silentium-$version-windows-$arch.zip"
powershell.exe -NoProfile -Command \
  "Compress-Archive -Path '$out/stage/silentium.exe' -DestinationPath '$out/$zip' -Force"
rm -rf "$out/stage"
echo "zipped $out/$zip"
