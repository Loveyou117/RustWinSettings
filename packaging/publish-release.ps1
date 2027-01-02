param(
    [string]$Version = "0.1.6"
)

$ErrorActionPreference = "Stop"
$env:Path = "C:\Program Files\Git\cmd;C:\Program Files\GitHub CLI;$env:Path"
$RepoRoot = Split-Path -Parent $PSScriptRoot
Set-Location $RepoRoot

gh auth status | Out-Null
if ($LASTEXITCODE -ne 0) {
    throw "请先运行 'gh auth login' 登录 GitHub (账号需拥有 Loveyou117/RustWinSettings 写权限)。"
}

gh auth setup-git

$tag = "v$Version"
git -c http.version=HTTP/1.1 -c http.postBuffer=524288000 push -u origin main
if ($LASTEXITCODE -ne 0) { throw "git push origin main failed" }
git -c http.version=HTTP/1.1 -c http.postBuffer=524288000 push origin $tag --force
if ($LASTEXITCODE -ne 0) { throw "git push origin $tag failed" }

$distDir = "dist\$tag"
$assets = @(
    "$distDir\RustWinSettings-$Version-x64-setup.exe",
    "$distDir\RustWinSettings-$Version-x64-portable.zip",
    "$distDir\RustWinSettings-$Version-x64.exe",
    "$distDir\SHA256SUMS.txt",
    "$distDir\release-notes.zh-CN.md"
)
foreach ($a in $assets) {
    if (-not (Test-Path $a)) { throw "缺少发布文件: $a（请先运行 .\packaging\build-release.ps1 -Version $Version）" }
}

$prevEap = $ErrorActionPreference
$ErrorActionPreference = "Continue"
gh release view $tag *>$null
$relExists = ($LASTEXITCODE -eq 0)
$ErrorActionPreference = $prevEap

if ($relExists) {
    gh release upload $tag @assets --clobber
    if ($LASTEXITCODE -ne 0) { throw "gh release upload failed" }
    gh release edit $tag --title "RustWinSettings $tag" --notes-file "$distDir\release-notes.zh-CN.md"
} else {
    gh release create $tag @assets --title "RustWinSettings $tag" --notes-file "$distDir\release-notes.zh-CN.md"
    if ($LASTEXITCODE -ne 0) { throw "gh release create failed" }
}

Write-Host "`nPublished https://github.com/Loveyou117/RustWinSettings/releases/tag/$tag" -ForegroundColor Green
