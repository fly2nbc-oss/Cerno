#Requires -Version 7
<#
.SYNOPSIS
Installs the GStreamer that `--features video` builds against and that build.ps1 ships.

.DESCRIPTION
The official MSVC build (runtime and development files in one Inno Setup installer since
1.28), for the current user - no admin rights - into
%LOCALAPPDATA%\Programs\gstreamer\1.0\msvc_x86_64. The installer is checked against the
pinned SHA-256 first. Nothing happens when that version is installed already.

Prints the root folder. In GitHub Actions it is also written to $GITHUB_ENV as
GSTREAMER_ROOT; each step sets PKG_CONFIG (and PATH, where it runs the player) itself, so
the package's self-test never finds this installation by accident.

Developers: run it once, then before `cargo build --features video`:

    $gst = "$env:LOCALAPPDATA\Programs\gstreamer\1.0\msvc_x86_64"
    $env:PKG_CONFIG = "$gst\bin\pkg-config.exe"; $env:PKG_CONFIG_PATH = "$gst\lib\pkgconfig"
    $env:PATH = "$gst\bin;$env:PATH"   # for cargo run / cargo test

-Download keeps the installer in that folder (CI caches it there); a copy already there with
the pinned SHA-256 is used without downloading.

-Slim (CI) deletes from a fresh installation what neither the build, the tests nor build.ps1
read: static libraries, debug symbols, headers, introspection data and the Python modules -
most of its 2 GB. An installation found in place stays as it is.
#>
# The root folder is this script's output, which callers read; the progress lines go to the
# host so they never join it.
[Diagnostics.CodeAnalysis.SuppressMessageAttribute('PSAvoidUsingWriteHost', '',
    Justification = 'Progress lines must stay out of the output, which is the root folder')]
param(
    [string]$Version = "1.28.8",
    [string]$Sha256 = "e4c41ee6ee9c6c32a45d198463ec08d79bac3bd5fa58adc93d13fe4a08abc9d9",
    # Where the installer is kept; empty: the temp folder, deleted after the install.
    [string]$Download = "",
    # Keep only what building, testing and packing Cerno needs.
    [switch]$Slim
)

$ErrorActionPreference = "Stop"
$root = "$env:LOCALAPPDATA\Programs\gstreamer\1.0\msvc_x86_64"
$installed = "$root\bin\gstreamer-1.0-0.dll"
# Written below after an install. The pkg-config file was asked before, and on a CI runner it did
# not match: the installer ran again over a tree from the cache.
$stamp = "$root\cerno-installed-version.txt"
$current = if (Test-Path $stamp) { (Get-Content -Raw $stamp).Trim() }
if ((Test-Path $installed) -and $current -eq $Version) {
    Write-Host "GStreamer $Version is installed: $root"
} else {
    $pc = "$root\lib\pkgconfig\gstreamer-1.0.pc"
    $said = if (Test-Path $pc) { "pkg-config: " + (Select-String -Path $pc -Pattern '^Version:').Line } else { "no pkg-config file" }
    Write-Host "GStreamer $Version is not installed (library: $(Test-Path $installed), stamp: '$current', $said)"
    $file = "gstreamer-1.0-msvc-x86_64-$Version.exe"
    $keep = [bool]$Download
    $folder = if ($keep) { (New-Item -ItemType Directory -Force $Download).FullName } else { [IO.Path]::GetTempPath() }
    $setup = Join-Path $folder $file
    $url = "https://gstreamer.freedesktop.org/data/pkg/windows/$Version/msvc/$file"
    $done = (Test-Path $setup) -and (Get-FileHash -Algorithm SHA256 $setup).Hash.ToLower() -eq $Sha256
    if ($done) { Write-Host "GStreamer installer from $folder" }
    elseif (Test-Path $setup) { Remove-Item $setup }
    # The server sometimes ends a transfer after a few MB ("response ended prematurely",
    # 2026-11-09). curl.exe (part of Windows since 10 1803) picks up where it stopped (`-C -`,
    # a Range request); the SHA-256 below checks the joined file.
    foreach ($attempt in 1..60) {
        if ($done) { break }
        & curl.exe --fail --silent --show-error --location --continue-at - --max-time 300 `
            --output $setup $url
        if ($LASTEXITCODE -eq 0) { $done = $true; break }
        Write-Host "GStreamer download stopped (curl $LASTEXITCODE), attempt $attempt - resuming"
        Start-Sleep -Seconds 2
    }
    if (-not $done) { throw "could not download $url" }
    $hash = (Get-FileHash -Algorithm SHA256 $setup).Hash.ToLower()
    if ($hash -ne $Sha256) { throw "$file has SHA-256 $hash, expected $Sha256" }
    # `devel`: runtime and development files (headers, import libraries, pkg-config).
    $p = Start-Process -FilePath $setup -Wait -PassThru -ArgumentList `
        "/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/CURRENTUSER", "/TYPE=devel"
    if ($p.ExitCode) { throw "the GStreamer installer failed ($($p.ExitCode))" }
    if (-not $keep) { Remove-Item $setup }
    if (-not (Test-Path $installed)) { throw "GStreamer is not in $root after the installer" }
    if ($Slim) {
        foreach ($part in "include", "share\gir-1.0", "lib\site-packages") {
            if (Test-Path "$root\$part") { Remove-Item -Recurse -Force "$root\$part" }
        }
        Get-ChildItem $root -Recurse -File -Force | Where-Object Extension -in ".a", ".pdb" | Remove-Item -Force
        Write-Host ("slim: {0:N0} MB kept" -f ((Get-ChildItem $root -Recurse -File | Measure-Object Length -Sum).Sum / 1MB))
    }
    Set-Content -Path $stamp -Value $Version
    Write-Host "GStreamer $Version installed: $root"
}
if ($env:GITHUB_ENV) { "GSTREAMER_ROOT=$root" | Out-File -Append -Encoding utf8 $env:GITHUB_ENV }
$root
