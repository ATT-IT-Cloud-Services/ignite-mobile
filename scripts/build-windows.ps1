# Builds one app on Windows: MSI + NSIS (exe) and, when the Windows SDK is
# present, MSIX. Run from the app directory:
#
#   pwsh ../../scripts/build-windows.ps1
#   pwsh ../../scripts/build-windows.ps1 -AppDir . -Version 1.0.0
#
# Works on GitHub-hosted windows-latest and on a self-hosted Windows runner.
# WebView2 is required at runtime; the NSIS bootstrapper installs it if missing.
param(
  [string]$AppDir = (Get-Location).Path,
  [string]$Version = "",
  [string]$OutDir = "dist",
  [switch]$SkipMsix
)

$ErrorActionPreference = "Stop"
$appDir = (Resolve-Path $AppDir).Path
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot "../..")).Path

Set-Location $appDir

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
  throw "Rust is missing. Install Rust 1.100.0 first."
}
if (-not (Get-Command dx -ErrorAction SilentlyContinue)) {
  cargo install dioxus-cli --version 0.7.10 --locked
}

$appName = (Select-String -Path "Cargo.toml" -Pattern '^name = "(.*)"').Matches[0].Groups[1].Value
if (-not $Version) {
  $Version = (Select-String -Path "Cargo.toml" -Pattern '^version = "(.*)"').Matches[0].Groups[1].Value
}

dx bundle --desktop --package-types msi --package-types nsis --out-dir $OutDir
if ($LASTEXITCODE -ne 0) { throw "dx bundle failed with exit code $LASTEXITCODE" }

if (-not $SkipMsix) {
  $msixScript = Join-Path $appDir "packaging/msix/pack-msix.ps1"
  if (-not (Test-Path $msixScript)) {
    $msixScript = Join-Path $repoRoot "mobile/packaging/msix/pack-msix.ps1"
  }
  if (Test-Path $msixScript) {
    $binary = Join-Path $repoRoot "mobile/target/release/$appName.exe"
    if (-not (Test-Path $binary)) {
      # Standalone repository: target sits next to the crate.
      $binary = Join-Path $appDir "target/release/$appName.exe"
    }
    & $msixScript -App $appName -BinaryPath $binary -Version $Version -OutDir (Join-Path $appDir $OutDir)
  }
}

Write-Host "Artifacts: $(Join-Path $appDir $OutDir)"
