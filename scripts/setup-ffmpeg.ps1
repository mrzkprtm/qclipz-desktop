# Puts the ffmpeg sidecar where Tauri expects it: src-tauri/binaries/ffmpeg-x86_64-pc-windows-msvc.exe
# The installer bundles this file, so end users never install ffmpeg themselves; this is only for
# building from source. The file (~100 MB) is git-ignored.
#
#   npm run setup:ffmpeg                       # download the gyan.dev essentials build
#   npm run setup:ffmpeg -- -From C:\ffmpeg\bin\ffmpeg.exe   # or copy one you already have
param([string]$From = "")

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$dest = Join-Path $root "src-tauri\binaries\ffmpeg-x86_64-pc-windows-msvc.exe"
New-Item -ItemType Directory -Force (Split-Path $dest) | Out-Null

if ($From) {
    Copy-Item $From $dest -Force
} else {
    $url = "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip"
    $tmp = Join-Path ([IO.Path]::GetTempPath()) "qclipz-ffmpeg-$([guid]::NewGuid())"
    New-Item -ItemType Directory $tmp | Out-Null
    try {
        $zip = Join-Path $tmp "ffmpeg.zip"
        Write-Host "Downloading $url"
        Invoke-WebRequest $url -OutFile $zip -UseBasicParsing
        $expected = (Invoke-WebRequest "$url.sha256" -UseBasicParsing).Content.Trim().Split()[0]
        $actual = (Get-FileHash $zip -Algorithm SHA256).Hash
        if ($actual -ne $expected) { throw "Checksum mismatch: expected $expected, got $actual" }
        Expand-Archive $zip -DestinationPath $tmp
        $exe = Get-ChildItem $tmp -Recurse -Filter ffmpeg.exe | Select-Object -First 1
        if (-not $exe) { throw "ffmpeg.exe not found in the download" }
        Copy-Item $exe.FullName $dest -Force
    } finally {
        Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
    }
}

# QClipz needs Desktop Duplication capture, GDI capture and libx264.
$filters = & $dest -hide_banner -filters 2>$null | Out-String
$encoders = & $dest -hide_banner -encoders 2>$null | Out-String
$devices = & $dest -hide_banner -devices 2>$null | Out-String
$missing = @()
if ($filters -notmatch "\bddagrab\b") { $missing += "ddagrab" }
if ($encoders -notmatch "\blibx264\b") { $missing += "libx264" }
if ($devices -notmatch "\bgdigrab\b") { $missing += "gdigrab" }
if ($missing) { throw "This ffmpeg build lacks: $($missing -join ', '). Use a full or essentials build from gyan.dev." }

Write-Host "ffmpeg ready: $dest"
& $dest -hide_banner -version | Select-Object -First 1
