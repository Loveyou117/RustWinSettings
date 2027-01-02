param(
    [string]$Version = "0.1.7",
    [switch]$SkipCargoBuild
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
Set-Location $RepoRoot

# Ensure Rust, CMake, Windows SDK (fxc.exe), and Inno Setup 6 are on PATH
$extraPaths = @(
    "$env:USERPROFILE\.cargo\bin",
    "C:\Program Files\CMake\bin",
    "C:\Program Files (x86)\Inno Setup 6",
    "$env:LOCALAPPDATA\Programs\Inno Setup 6"
)
$fxc = Get-ChildItem "C:\Program Files (x86)\Windows Kits\10\bin\*\x64\fxc.exe" -ErrorAction SilentlyContinue |
    Sort-Object FullName -Descending | Select-Object -First 1
if ($fxc) {
    $extraPaths += $fxc.Directory.FullName
}
$env:Path = ($extraPaths -join ";") + ";" + $env:Path

# Stop running processes to prevent file locks
Get-Process RustWinSettings, rws-hotkey -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue

if (-not $SkipCargoBuild) {
    Write-Host "=== [1/5] Building RustWinSettings v$Version (release) ===" -ForegroundColor Cyan
    cargo build --release --workspace
    if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed" }
}

$distRoot = Join-Path $RepoRoot "dist"
$distDir = Join-Path $distRoot "v$Version"
New-Item -ItemType Directory -Force -Path $distRoot | Out-Null
# Only refresh the current version's directory; always preserve previous versions in dist\v*
if (Test-Path $distDir) { Remove-Item $distDir -Recurse -Force }
New-Item -ItemType Directory -Force -Path $distDir | Out-Null

$mainExe = Join-Path $RepoRoot "target\release\RustWinSettings.exe"
$hotkeyExe = Join-Path $RepoRoot "target\release\rws-hotkey.exe"
if (-not (Test-Path $mainExe)) { throw "Missing $mainExe" }
if (-not (Test-Path $hotkeyExe)) { throw "Missing $hotkeyExe" }

Write-Host "=== [2/5] Packaging standalone x64 EXE ===" -ForegroundColor Cyan
$standalonePath = Join-Path $distDir "RustWinSettings-$Version-x64.exe"
Copy-Item $mainExe $standalonePath -Force

Write-Host "=== [3/5] Packaging portable x64 ZIP ===" -ForegroundColor Cyan
$stageDir = Join-Path $distDir "portable-stage"
New-Item -ItemType Directory -Force -Path $stageDir | Out-Null
Copy-Item $mainExe "$stageDir\RustWinSettings.exe" -Force
Copy-Item $hotkeyExe "$stageDir\rws-hotkey.exe" -Force
Copy-Item (Join-Path $RepoRoot "LICENSE") "$stageDir\LICENSE" -Force
Copy-Item (Join-Path $RepoRoot "README.md") "$stageDir\README.md" -Force
$portableZip = Join-Path $distDir "RustWinSettings-$Version-x64-portable.zip"
Compress-Archive -Path "$stageDir\*" -DestinationPath $portableZip -CompressionLevel Optimal -Force
Remove-Item $stageDir -Recurse -Force

Write-Host "=== [4/5] Building Inno Setup x64 Installer (.exe) ===" -ForegroundColor Cyan
$iscc = Get-Command ISCC.exe -ErrorAction SilentlyContinue
if ($iscc) {
    & $iscc.Source "/DMyAppVersion=$Version" "/DMyAppOutputDir=$distDir" (Join-Path $PSScriptRoot "installer.iss")
    if ($LASTEXITCODE -ne 0) { throw "ISCC.exe failed" }
} else {
    Write-Warning "ISCC.exe not found; skipping Inno Setup installer."
}

Write-Host "=== [5/5] Generating release notes & SHA256SUMS.txt ===" -ForegroundColor Cyan
Copy-Item (Join-Path $PSScriptRoot "release-notes.zh-CN.md") (Join-Path $distDir "release-notes.zh-CN.md") -Force

$hashLines = Get-ChildItem $distDir -File |
    Where-Object { $_.Name -like "RustWinSettings-*" } |
    Sort-Object Name |
    ForEach-Object {
        $h = (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
        "$h  $($_.Name)"
    }
$utf8NoBom = New-Object System.Text.UTF8Encoding($false)
[System.IO.File]::WriteAllText((Join-Path $distDir "SHA256SUMS.txt"), (($hashLines -join "`n") + "`n"), $utf8NoBom)

Write-Host "`nRelease artifacts ready in $distDir :" -ForegroundColor Green
Get-ChildItem $distDir | Format-Table Name, Length, LastWriteTime
