#Requires -Version 7
<#
.SYNOPSIS
Packs a Windows release build into dist\windows.

.DESCRIPTION
Run after `cargo build --release --features heic,video`. Produces

  Cerno\                           the portable folder: exe, DLLs, ExifTool, licenses
  cerno_<version>_x64-portable.zip that folder as a zip
  cerno_<version>_x64-setup.exe    NSIS installer of the same folder (cargo-packager)

GStreamer (video playback) comes from the installation install-gstreamer.ps1 makes: the
plugins named below go into Cerno\gstreamer-1.0, every DLL they and cerno.exe import from
GStreamer's bin folder next to cerno.exe (Windows finds a plugin's DLLs in the exe's
folder), their licence texts into licenses\gstreamer. The package then plays a test clip
with only its own files (`cerno --check-video`).

The VC++ runtime DLLs that cerno.exe and the libraries import are copied from Visual
Studio's redist folder (app-local deployment), so neither the zip nor the installer needs
the VC++ Redistributable on the target machine. Every import of every DLL in the folder
(and in gstreamer-1.0) is then checked: it must be in the folder or part of Windows.
ExifTool is the official Windows package src\tools.rs pins (downloaded into
-ExifToolDownload when not there, checked by size and SHA-256), as exiftool.exe and
exiftool_files beside cerno.exe; it must answer with its version.

The PE headers must say x64 for every binary and GUI subsystem for cerno.exe, and
`cerno --version` must print the version without creating a data folder.
#>
param(
    # The cargo output directory with cerno.exe, the DLLs and licenses\.
    [string]$Target = "target\release",
    # Microsoft.VC14x.CRT folder; found through vswhere when not given.
    [string]$CrtDir,
    # Only the folder and the zip, no installer.
    [switch]$NoInstaller,
    # zlib instead of LZMA: a bigger installer in a fraction of the time, for CI runs that
    # only test it. Never for a release.
    [switch]$QuickInstaller,
    # GStreamer's MSVC folder (install-gstreamer.ps1).
    [string]$GStreamer = $(if ($env:GSTREAMER_ROOT) { $env:GSTREAMER_ROOT } else {
        "$env:LOCALAPPDATA\Programs\gstreamer\1.0\msvc_x86_64" }),
    # Where the ExifTool package src\tools.rs pins is kept: downloaded there when absent.
    [string]$ExifToolDownload = "target\exiftool-download"
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest
Set-Location (Resolve-Path "$PSScriptRoot\..\..")

$version = (cargo metadata --no-deps --format-version 1 | ConvertFrom-Json).packages[0].version
$dist = "dist\windows"
$stage = "$dist\Cerno"
if (Test-Path $dist) { Remove-Item -Recurse -Force $dist }
New-Item -ItemType Directory -Force $stage | Out-Null

# --- The build's files ------------------------------------------------------
foreach ($name in "cerno.exe", "DirectML.dll", "heif.dll", "libde265.dll") {
    $src = Join-Path $Target $name
    if (-not (Test-Path $src)) {
        throw "$src is missing - run: cargo build --release --features heic,video"
    }
    # File.Copy follows symlinks: ort's copy-dylibs may link DirectML.dll into its cache.
    [System.IO.File]::Copy((Resolve-Path $src).Path, (Join-Path (Resolve-Path $stage).Path $name))
}
if ((Get-Item "$stage\DirectML.dll").Length -lt 1MB) {
    throw "DirectML.dll is suspiciously small - a link instead of the library?"
}
Copy-Item -Recurse (Join-Path $Target "licenses") "$stage\licenses"

# --- Visual Studio tools ----------------------------------------------------
$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
$vs = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if (-not $vs) { throw "no Visual Studio with the C++ tools found" }
$dumpbin = Get-ChildItem "$vs\VC\Tools\MSVC\*\bin\Hostx64\x64\dumpbin.exe" |
    Sort-Object { [version]$_.Directory.Parent.Parent.Parent.Name } | Select-Object -Last 1
if (-not $dumpbin) { throw "dumpbin.exe not found under $vs" }
if (-not $CrtDir) {
    $crt = Get-ChildItem "$vs\VC\Redist\MSVC\*\x64\Microsoft.VC*.CRT" -Directory -ErrorAction SilentlyContinue |
        Where-Object { $_.Parent.Parent.Name -match '^\d+(\.\d+)+$' } |
        Sort-Object { [version]$_.Parent.Parent.Name }, Name | Select-Object -Last 1
    if (-not $crt) { throw "no VC++ redist folder under $vs\VC\Redist\MSVC - pass -CrtDir" }
    $CrtDir = $crt.FullName
}
Write-Output "dumpbin: $($dumpbin.FullName)"
Write-Output "VC++ runtime: $CrtDir"

function Get-ImportedDll([string]$File) {
    $lines = & $dumpbin.FullName /nologo /dependents $File
    if ($LASTEXITCODE) { throw "dumpbin failed on $File" }
    $lines | ForEach-Object { $_.Trim() } | Where-Object { $_ -match '^[\w.-]+\.dll$' }
}

function Get-PackageBinary { Get-ChildItem $stage -File -Recurse | Where-Object Extension -in ".exe", ".dll" }

# --- GStreamer (video playback) ------------------------------------------------------
# The plugins playback needs, each licence-checked (LGPL; dav1d MIT/BSD; libogg, libvorbis, Opus BSD): the pipeline,
# containers (MP4/MOV, MKV/WebM, AVI, MTS/M2TS, WMV), parsers, decoders (FFmpeg's, D3D12's,
# VP8/VP9, AV1, Vorbis, Opus), conversion on GPU and CPU, sound out. Not mpegpsdemux (.mpg): it declares
# no licence.
$plugins = @(
    "coreelements", "playback", "typefindfunctions", "app", "autodetect",
    "isomp4", "matroska", "avi", "mpegtsdemux", "asf",
    # The photo show's music: MP3 with tags, WAV, Ogg Vorbis and Opus.
    "id3demux", "wavparse", "ogg", "vorbis", "opus",
    "videoparsersbad", "audioparsers", "libav", "d3d12", "vpx", "dav1d",
    "videoconvertscale", "videofilter", "deinterlace",
    "audioconvert", "audioresample", "volume", "wasapi2",
    # Exporting the photo show: H.264 and HEVC through Windows (the graphics card's encoder, else
    # Microsoft's); AAC and MP4 come from libav and isomp4.
    "mediafoundation"
)
if (-not (Test-Path "$GStreamer\bin\gstreamer-1.0-0.dll")) {
    throw "no GStreamer in $GStreamer - run packaging\windows\install-gstreamer.ps1"
}
New-Item -ItemType Directory -Force "$stage\gstreamer-1.0" | Out-Null
foreach ($plugin in $plugins) {
    Copy-Item "$GStreamer\lib\gstreamer-1.0\gst$plugin.dll" "$stage\gstreamer-1.0\"
}
# What cerno.exe and the plugins import from GStreamer's bin folder, until nothing new is.
do {
    $added = $false
    foreach ($binary in Get-PackageBinary) {
        foreach ($dll in Get-ImportedDll $binary.FullName) {
            if (Test-Path "$stage\$dll") { continue }
            if (Test-Path "$GStreamer\bin\$dll") {
                Copy-Item "$GStreamer\bin\$dll" $stage
                $added = $true
            }
        }
    }
} while ($added)
# Their licence texts, per project, as GStreamer's installer has them.
$licenses = "$stage\licenses\gstreamer"
New-Item -ItemType Directory -Force $licenses | Out-Null
foreach ($project in "gstreamer-1.0", "gst-plugins-base-1.0", "gst-plugins-bad-1.0", "gst-plugins-rs",
    "ffmpeg", "glib", "libffi", "pcre2", "proxy-libintl", "orc", "zlib", "bzip2", "libvpx", "dav1d",
    "libogg", "libvorbis", "opus") {
    Copy-Item -Recurse "$GStreamer\share\licenses\$project" "$licenses\$project"
}

# --- App-local VC++ runtime ----------------------------------------------------
# Copy what is imported until nothing new is (msvcp140 itself imports vcruntime140).
do {
    $added = $false
    foreach ($binary in Get-PackageBinary) {
        foreach ($dll in Get-ImportedDll $binary.FullName) {
            if (Test-Path "$stage\$dll") { continue }
            if (Test-Path "$CrtDir\$dll") {
                Copy-Item "$CrtDir\$dll" $stage
                $added = $true
            }
        }
    }
} while ($added)

# --- Every import is in the folder or part of Windows -------------------------------
# The VC++ runtime is installed on most machines (and on CI runners) but is not part
# of Windows, so finding it in System32 does not count.
$vcRuntime = '^(msvcp|vcruntime|concrt|vccorlib|vcomp)\d'
$missing = foreach ($binary in Get-PackageBinary) {
    foreach ($dll in Get-ImportedDll $binary.FullName) {
        if (Test-Path "$stage\$dll") { continue }
        if ($dll -match '^(api|ext)-ms-win-') { continue } # API sets, resolved by Windows
        if ($dll -notmatch $vcRuntime -and (Test-Path "$env:SystemRoot\System32\$dll")) { continue }
        "$($binary.Name) -> $dll"
    }
}
if ($missing) {
    throw "imports that are neither in the package nor part of Windows:`n  $($missing -join "`n  ")"
}
Get-ChildItem $stage -Recurse -File | ForEach-Object {
    "{0,10:N0}  {1}" -f $_.Length, $_.FullName.Substring((Resolve-Path $stage).Path.Length + 1)
}
"{0:N1} MB in the folder, GStreamer {1:N1} MB" -f `
    ((Get-ChildItem $stage -Recurse -File | Measure-Object Length -Sum).Sum / 1MB),
    ((Get-ChildItem $stage -Recurse -File | Where-Object {
        $_.DirectoryName -like "*gstreamer-1.0" -or (Test-Path "$GStreamer\bin\$($_.Name)") } |
        Measure-Object Length -Sum).Sum / 1MB)

# --- 64-bit, and cerno.exe a GUI program ----------------------------------------------
# From the PE headers: an x86 file, or a cerno.exe built without `windows_subsystem` (a debug
# build: a console window beside Cerno), must not ship.
function Get-PeHeader([string]$File) {
    $stream = [IO.File]::OpenRead($File)
    try {
        $reader = [IO.BinaryReader]::new($stream)
        if ($reader.ReadUInt16() -ne 0x5A4D) { throw "$File is no PE file (no MZ header)" }
        $stream.Position = 0x3C
        $pe = $reader.ReadUInt32()
        $stream.Position = $pe
        if ($reader.ReadUInt32() -ne 0x00004550) { throw "$File is no PE file (no PE signature)" }
        $machine = $reader.ReadUInt16()
        # The optional header follows the 20-byte file header; Subsystem is at offset 68 in
        # PE32 and PE32+ alike.
        $stream.Position = $pe + 24
        $magic = $reader.ReadUInt16()
        $stream.Position = $pe + 24 + 68
        [pscustomobject]@{ Machine = $machine; Magic = $magic; Subsystem = $reader.ReadUInt16() }
    } finally {
        $stream.Dispose()
    }
}
$notX64 = foreach ($binary in Get-PackageBinary) {
    $header = Get-PeHeader $binary.FullName
    # IMAGE_FILE_MACHINE_AMD64, PE32+
    if ($header.Machine -ne 0x8664 -or $header.Magic -ne 0x20B) {
        "{0} (machine 0x{1:X4}, magic 0x{2:X3})" -f $binary.Name, $header.Machine, $header.Magic
    }
}
if ($notX64) { throw "not x64:`n  $($notX64 -join "`n  ")" }
$subsystem = (Get-PeHeader "$stage\cerno.exe").Subsystem
# IMAGE_SUBSYSTEM_WINDOWS_GUI
if ($subsystem -ne 2) { throw "cerno.exe is no GUI program (subsystem $subsystem, expected 2)" }
Write-Output "PE headers: every binary x64, cerno.exe a GUI program"

# --- The exe starts and knows its version ---------------------------------------------
# `--version` opens no window and creates no data folder: a fresh CERNO_DATA_DIR must stay
# absent. A GUI program has no console, so its line comes through a redirect.
$dataDir = $env:CERNO_DATA_DIR
try {
    $env:CERNO_DATA_DIR = Join-Path ([IO.Path]::GetTempPath()) "cerno-version-$([guid]::NewGuid())"
    $out = New-TemporaryFile
    $run = Start-Process -FilePath "$stage\cerno.exe" -ArgumentList "--version" -Wait -PassThru `
        -NoNewWindow -RedirectStandardOutput $out
    $said = "$(Get-Content -Raw $out)".Trim()
    Remove-Item $out
    if ($run.ExitCode -or $said -ne "cerno $version") {
        throw "cerno --version said '$said' (exit $($run.ExitCode)), expected 'cerno $version'"
    }
    if (Test-Path $env:CERNO_DATA_DIR) { throw "cerno --version created a data folder" }
    Write-Output "cerno --version: $said"
} finally {
    $env:CERNO_DATA_DIR = $dataDir
}

# --- The package plays a video with its own files ------------------------------------
# No GStreamer of the system on PATH, so a missing DLL or plugin shows here. The exe is a
# GUI program: its output comes through a redirect.
$path = $env:PATH
try {
    $env:PATH = ($env:PATH -split ';' | Where-Object { $_ -and $_ -notmatch 'gstreamer' }) -join ';'
    $out = New-TemporaryFile
    $check = Start-Process -FilePath "$stage\cerno.exe" -Wait -PassThru -NoNewWindow `
        -ArgumentList "--check-video", "`"$((Resolve-Path tests\fixtures\tiny.mp4).Path)`"" `
        -RedirectStandardOutput $out -RedirectStandardError "$out.err"
    Get-Content $out, "$out.err"
    if ($check.ExitCode) { throw "the package cannot play a video (cerno --check-video: $($check.ExitCode))" }
} finally {
    $env:PATH = $path
}

# --- ExifTool (writes every mark) -------------------------------------------------
# The official Windows package src\tools.rs pins – the one source of its name, addresses, size
# and SHA-256 –, unpacked beside cerno.exe as exiftool.exe with its exiftool_files folder, where
# Cerno looks before its data folder (`exiftool::locate`). Added after the import checks: its
# Perl DLLs import each other inside exiftool_files, and the GStreamer loop must not fill up
# from them. SourceForge keeps only the last few versions, so CI caches the zip.
$tools = Get-Content -Raw src\tools.rs
function Get-ExifToolPin([string]$Pattern, [string]$What) {
    if ($tools -notmatch "(?s)pub const EXIFTOOL: RemoteFile = RemoteFile \{.*?$Pattern") {
        throw "src\tools.rs names no $What for EXIFTOOL"
    }
    $Matches[1]
}
$exifName = Get-ExifToolPin 'name:\s*"([^"]+)"' "name"
$exifUrls = @((Get-ExifToolPin 'url:\s*"([^"]+)"' "url"), (Get-ExifToolPin 'mirror:\s*Some\("([^"]+)"\)' "mirror"))
$exifBytes = [long]((Get-ExifToolPin 'bytes:\s*([\d_]+)' "size") -replace '_', '')
$exifSha = Get-ExifToolPin 'sha256:\s*"([0-9a-f]{64})"' "SHA-256"
if ($tools -notmatch 'pub const EXIFTOOL_VERSION: &str = "([^"]+)"') { throw "src\tools.rs names no EXIFTOOL_VERSION" }
$exifVersion = $Matches[1]
New-Item -ItemType Directory -Force $ExifToolDownload | Out-Null
$exifZip = Join-Path $ExifToolDownload $exifName
function Test-ExifToolZip {
    (Test-Path $exifZip) -and (Get-Item $exifZip).Length -eq $exifBytes -and
        (Get-FileHash $exifZip SHA256).Hash.ToLower() -eq $exifSha
}
if (-not (Test-ExifToolZip)) {
    foreach ($url in $exifUrls) {
        try {
            Invoke-WebRequest -Uri $url -OutFile $exifZip -UserAgent "Cerno" -MaximumRetryCount 2
        } catch {
            Write-Warning "ExifTool from $url failed: $_"
        }
        if (Test-ExifToolZip) { break }
    }
    if (-not (Test-ExifToolZip)) {
        if (Test-Path $exifZip) { Remove-Item $exifZip }
        throw "no $exifName with $exifBytes bytes and SHA-256 $exifSha - SourceForge may have dropped it: pin a newer ExifTool in src\tools.rs"
    }
}
$unpacked = Join-Path ([IO.Path]::GetTempPath()) "cerno-exiftool-$([guid]::NewGuid())"
try {
    Expand-Archive -Path $exifZip -DestinationPath $unpacked
    $top = Join-Path $unpacked ($exifName -replace '\.zip$', '')
    if (-not (Test-Path "$top\exiftool(-k).exe") -or -not (Test-Path "$top\exiftool_files\exiftool.pl")) {
        throw "$exifName has not the layout Cerno expects (exiftool(-k).exe, exiftool_files)"
    }
    Copy-Item -LiteralPath "$top\exiftool(-k).exe" "$stage\exiftool.exe"
    Copy-Item -Recurse "$top\exiftool_files" "$stage\exiftool_files"
} finally {
    if (Test-Path $unpacked) { Remove-Item -Recurse -Force $unpacked }
}
# The package's copy answers with its version, without a Perl of the system on PATH.
$path = $env:PATH
try {
    $env:PATH = ($env:PATH -split ';' | Where-Object { $_ -and $_ -notmatch 'perl' }) -join ';'
    $said = "$(& "$stage\exiftool.exe" -ver)".Trim()
    if ($LASTEXITCODE -or $said -ne $exifVersion) {
        throw "the package's exiftool.exe said '$said' (exit $LASTEXITCODE), expected $exifVersion"
    }
    Write-Output "ExifTool: $said beside cerno.exe"
} finally {
    $env:PATH = $path
}

# --- Zip and installer ----------------------------------------------------------
# Both only read the folder, so the zip is written while the installer is packed. A job has its
# own working directory: full paths.
$folder = (Resolve-Path $stage).Path
$zip = "$((Resolve-Path $dist).Path)\cerno_${version}_x64-portable.zip"
$zipping = Start-ThreadJob {
    $ErrorActionPreference = "Stop"
    Compress-Archive -Path $using:folder -DestinationPath $using:zip
}
if (-not $NoInstaller) {
    # Folder, resources, icon and languages are configured in Cargo.toml.
    if ($QuickInstaller) {
        # Cargo.toml's configuration with one more key. A configuration from the command line
        # isn't filled up from the package, so name, version and binary are named here.
        $package = (cargo metadata --no-deps --format-version 1 | ConvertFrom-Json -AsHashtable).packages[0]
        $config = $package.metadata.packager
        $config.name = $package.name
        $config.version = $version
        $config.description = $package.description
        $config.binaries = @(@{ path = "cerno"; main = $true })
        $config.nsis.compression = "zlib"
        cargo packager --release --formats nsis --config (ConvertTo-Json -Compress -Depth 10 $config)
    } else {
        cargo packager --release --formats nsis
    }
    if ($LASTEXITCODE) { throw "cargo packager failed" }
}
Receive-Job $zipping -Wait -AutoRemoveJob
Get-ChildItem $dist -File | ForEach-Object {
    "{0}  {1,12:N0}  {2}" -f (Get-FileHash $_.FullName SHA256).Hash.ToLower(), $_.Length, $_.Name
}
