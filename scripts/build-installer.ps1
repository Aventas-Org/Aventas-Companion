# Packs target\release\AventasCompanion.exe into dist\AventasCompanionSetup.exe.
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot
$version = (cargo metadata --no-deps --format-version 1 --manifest-path "$root\Cargo.toml" | ConvertFrom-Json).packages[0].version
$iscc = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
if (-not (Test-Path $iscc)) {
    choco install innosetup --no-progress -y | Out-Null
    if ($LASTEXITCODE) { throw "Inno Setup 6 could not be installed" }
}
& $iscc /Q "/DAppVersion=$version" "/DExe=$root\target\release\AventasCompanion.exe" "$root\installer\companion.iss"
if ($LASTEXITCODE) { throw "Installer build failed" }
Get-Item "$root\dist\AventasCompanionSetup.exe"
