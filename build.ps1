$ErrorActionPreference = "Stop"
$env:Path = "$env:USERPROFILE\.cargo\bin;C:\Program Files\CMake\bin;C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64;$env:Path"
Set-Location $PSScriptRoot
cargo build --release --workspace
Write-Host "Main app : $PSScriptRoot\target\release\RustWinSettings.exe" -ForegroundColor Green
Write-Host "Hotkey   : $PSScriptRoot\target\release\rws-hotkey.exe" -ForegroundColor Green
