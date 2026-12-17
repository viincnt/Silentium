# Silentium installer for Windows (PowerShell 5.1 or later).
# https://usesilentium.vercel.app/download
#
# Usage:
#   irm https://usesilentium.vercel.app/install.ps1 | iex
#
# Options are environment variables, since a piped script takes no arguments:
#   $env:SILENTIUM_VERSION = '1.0.0'; irm https://usesilentium.vercel.app/install.ps1 | iex
#   $env:SILENTIUM_UNINSTALL = '1';   irm https://usesilentium.vercel.app/install.ps1 | iex
#
# What it does:
#   1. Finds the latest release of https://github.com/viincnt/Silentium (or
#      the version in SILENTIUM_VERSION).
#   2. Downloads Silentium-<version>-windows-x86_64.zip and SHA256SUMS.txt from
#      that release into a temporary folder that is removed afterwards.
#   3. Checks the zip against its published SHA-256. On a mismatch it stops
#      before installing anything.
#   4. Puts silentium.exe in %LOCALAPPDATA%\Programs\Silentium and adds a
#      Start menu shortcut. No administrator rights are needed.
#
# It talks only to github.com. For testing, SILENTIUM_BASE (a URL that holds
# the two files) and SILENTIUM_DIR (where the app goes) override the defaults.
# The Windows build is published but has not been run by a person yet.

& {
  $ErrorActionPreference = 'Stop'
  $ProgressPreference = 'SilentlyContinue'
  [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

  $repo = 'viincnt/Silentium'
  $say = { param($mark, $text) Write-Host ("  {0,-11} {1}" -f $mark, $text) }

  function Stop-Install($message, $detail) {
    Write-Host ''
    Write-Host ("  x  {0}" -f $message) -ForegroundColor Red
    if ($detail) { Write-Host ("     {0}" -f $detail) }
    Write-Host ''
    throw 'Silentium was not installed.'
  }

  Write-Host ''
  Write-Host '  Silentium' -ForegroundColor White
  Write-Host '  a terminal emulator written in Rust' -ForegroundColor DarkGray
  Write-Host ''

  if ($env:OS -ne 'Windows_NT') {
    Stop-Install 'This installer is for Windows.' 'macOS: curl -fsSL https://usesilentium.vercel.app/install.sh | sh'
  }

  $dir = if ($env:SILENTIUM_DIR) { $env:SILENTIUM_DIR } else { Join-Path $env:LOCALAPPDATA 'Programs\Silentium' }
  $shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'Silentium.lnk'

  if ($env:SILENTIUM_UNINSTALL) {
    if (Test-Path $dir) { Remove-Item $dir -Recurse -Force; & $say 'removed' $dir }
    else { & $say 'nothing to remove' "$dir is not there" }
    if (Test-Path $shortcut) { Remove-Item $shortcut -Force }
    Write-Host '  Settings stay in %APPDATA%\silentium; delete the folder to remove them too.' -ForegroundColor DarkGray
    Write-Host ''
    return
  }

  $arch = if ([Environment]::Is64BitOperatingSystem) { 'x86_64' } else { Stop-Install 'Only 64-bit Windows is supported.' $null }

  $version = $env:SILENTIUM_VERSION
  if (-not $version) {
    try {
      $latest = Invoke-RestMethod "https://api.github.com/repos/$repo/releases/latest" -Headers @{ 'User-Agent' = 'silentium-installer' }
    } catch {
      Stop-Install 'Could not find the latest release.' "See https://github.com/$repo/releases"
    }
    $version = $latest.tag_name
  }
  $version = $version.TrimStart('v')

  $zip = "Silentium-$version-windows-$arch.zip"
  $base = if ($env:SILENTIUM_BASE) { $env:SILENTIUM_BASE } else { "https://github.com/$repo/releases/download/v$version" }
  & $say 'version' "$version for Windows ($arch)"

  $work = Join-Path ([IO.Path]::GetTempPath()) ("silentium-" + [Guid]::NewGuid().ToString('N'))
  New-Item -ItemType Directory -Path $work | Out-Null
  try {
    try {
      Invoke-WebRequest "$base/$zip" -OutFile (Join-Path $work $zip) -UseBasicParsing
    } catch {
      Stop-Install "Could not download $zip." "This release may have no Windows build: $base"
    }
    try {
      Invoke-WebRequest "$base/SHA256SUMS.txt" -OutFile (Join-Path $work 'SHA256SUMS.txt') -UseBasicParsing
    } catch {
      Stop-Install 'Could not download the checksums of this release.' 'Nothing was installed.'
    }
    & $say 'downloaded' $zip

    $line = Get-Content (Join-Path $work 'SHA256SUMS.txt') | Where-Object { $_ -match ("\s\*?" + [regex]::Escape($zip) + "$") } | Select-Object -First 1
    if (-not $line) { Stop-Install "The release publishes no checksum for $zip." 'Nothing was installed.' }
    $expected = ($line -split '\s+')[0].ToLower()
    $actual = (Get-FileHash (Join-Path $work $zip) -Algorithm SHA256).Hash.ToLower()
    if ($expected -ne $actual) {
      Stop-Install 'The download does not match its checksum.' "expected $expected, got $actual. Nothing was installed."
    }
    & $say 'verified' ("SHA-256 " + $actual.Substring(0, 16) + '...')

    Expand-Archive (Join-Path $work $zip) -DestinationPath (Join-Path $work 'out') -Force
    $exe = Join-Path $work 'out\silentium.exe'
    if (-not (Test-Path $exe)) { Stop-Install 'The download holds no silentium.exe.' 'Nothing was installed.' }

    if (Get-Process silentium -ErrorAction SilentlyContinue) {
      Stop-Install 'Silentium is running.' 'Close it and run the installer again.'
    }
    New-Item -ItemType Directory -Path $dir -Force | Out-Null
    Copy-Item $exe (Join-Path $dir 'silentium.exe') -Force
    & $say 'installed' (Join-Path $dir 'silentium.exe')

    $link = (New-Object -ComObject WScript.Shell).CreateShortcut($shortcut)
    $link.TargetPath = Join-Path $dir 'silentium.exe'
    $link.WorkingDirectory = $env:USERPROFILE
    $link.Save()
    & $say 'shortcut' 'Silentium, in the Start menu'
  } finally {
    Remove-Item $work -Recurse -Force -ErrorAction SilentlyContinue
  }

  Write-Host ''
  Write-Host '  Open it from the Start menu, or run:' -ForegroundColor White
  Write-Host ("  & '{0}'" -f (Join-Path $dir 'silentium.exe'))
  Write-Host '  Windows SmartScreen may warn the first time: the app is not signed yet.' -ForegroundColor DarkGray
  Write-Host ''
}
