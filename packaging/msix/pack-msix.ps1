# Packs the Windows build of one app into an MSIX package.
#
# Dioxus emits MSI/NSIS itself; MSIX needs the Windows SDK (MakeAppx.exe).
# Run from the monorepo root on a Windows runner:
#
#   powershell -File mobile/packaging/msix/pack-msix.ps1 `
#     -App ignite-mobile -BinaryPath mobile/target/release/ignite-mobile.exe -Version 1.0.0
#
# Optional signing: set IGNITE_MSIX_CERT (PFX path) and IGNITE_MSIX_CERT_PASSWORD.
# The publisher in the manifest must match the certificate subject.

param(
  [Parameter(Mandatory = $true)][string]$App,
  [Parameter(Mandatory = $true)][string]$BinaryPath,
  [string]$Version = "1.0.0",
  [string]$OutDir = "dist",
  [string]$Publisher = $(if ($env:IGNITE_MSIX_PUBLISHER) { $env:IGNITE_MSIX_PUBLISHER } else { "CN=873B2C9D-4A16-4295-8AC1-79853C7D1957" }),
  [string]$CertificatePath = $env:IGNITE_MSIX_CERT,
  [string]$CertificatePassword = $env:IGNITE_MSIX_CERT_PASSWORD
)

$ErrorActionPreference = "Stop"

$apps = @{
  "ignite-mobile" = @{
    Identity = "ZEMAGG.igniteMobile"
    Display = "Ignite"
    Description = "Alle Hosting-Unternehmen in einer App"
    Exe = "ignite-mobile.exe"
  }
  "ignite-admin-mobile" = @{
    Identity = "ZEMAGG.igniteAdmin"
    Display = "Ignite Admin"
    Description = "Hoster und Marken unterwegs verwalten"
    Exe = "ignite-admin-mobile.exe"
  }
  "elizon-discoverer" = @{
    Identity = "ZEMAGG.elizonDiscoverer"
    Display = "elizon"
    Description = "elizon entdecken"
    Exe = "elizon-discoverer.exe"
  }
}

if (-not $apps.ContainsKey($App)) {
  throw "Unknown app '$App'. Expected one of: $($apps.Keys -join ', ')"
}
$meta = $apps[$App]
$candidate = Resolve-Path (Join-Path $PSScriptRoot "../../..")
if (Test-Path (Join-Path $candidate "mobile/$App")) {
  $repoRoot = $candidate
  $appRoot = Join-Path $repoRoot "mobile/$App"
} else {
  # Standalone mirror repository: the app crate is the repository root.
  $repoRoot = Resolve-Path (Join-Path $PSScriptRoot "../..")
  $appRoot = $repoRoot
}
$binary = $BinaryPath

if (-not (Test-Path $binary)) {
  throw "Binary not found: $BinaryPath"
}

$parts = $Version.Split(".")
while ($parts.Length -lt 4) { $parts += "0" }
$msixVersion = ($parts[0..3] -join ".")

$makeappxCommand = Get-Command makeappx.exe -ErrorAction SilentlyContinue
$makeappx = if ($makeappxCommand) { $makeappxCommand.Source } else { $null }
if (-not $makeappx) {
  $kits = @("${env:ProgramFiles(x86)}\Windows Kits\10\bin", "$env:ProgramFiles\Windows Kits\10\bin")
  $candidate = Get-ChildItem -Path $kits -Recurse -Filter makeappx.exe -ErrorAction SilentlyContinue |
    Where-Object { $_.FullName -match "\\x64\\" } | Select-Object -First 1
  if (-not $candidate) { throw "MakeAppx.exe not found. Install the Windows 10/11 SDK." }
  $makeappx = $candidate.FullName
}

$out = if ([System.IO.Path]::IsPathRooted($OutDir)) { $OutDir } else { Join-Path $repoRoot $OutDir }
New-Item -ItemType Directory -Force -Path $out | Out-Null
$layout = Join-Path $out "$App.msix-layout"
if (Test-Path $layout) { Remove-Item -Recurse -Force $layout }
New-Item -ItemType Directory -Force -Path (Join-Path $layout "assets") | Out-Null

Copy-Item $binary -Destination (Join-Path $layout $meta.Exe)
$binaryDir = Split-Path $binary
Get-ChildItem -Path $binaryDir -Filter "*.dll" | Where-Object { $_.Name -match "WebView2|vcruntime|msvcp" } |
  ForEach-Object { Copy-Item $_.FullName -Destination $layout }

$tileSource = Join-Path $appRoot "packaging/windows/assets"
Copy-Item (Join-Path $tileSource "*") -Destination (Join-Path $layout "assets")

$manifest = @"
<?xml version="1.0" encoding="utf-8"?>
<Package
  xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10"
  xmlns:uap="http://schemas.microsoft.com/appx/manifest/uap/windows10"
  xmlns:rescap="http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities"
  IgnorableNamespaces="uap rescap">
  <Identity Name="$($meta.Identity)" Publisher="$Publisher" Version="$msixVersion" ProcessorArchitecture="x64" />
  <Properties>
    <DisplayName>$($meta.Display)</DisplayName>
    <PublisherDisplayName>ZEMAGG</PublisherDisplayName>
    <Logo>assets\StoreLogo.png</Logo>
  </Properties>
  <Dependencies>
    <TargetDeviceFamily Name="Windows.Desktop" MinVersion="10.0.17763.0" MaxVersionTested="10.0.22621.0" />
  </Dependencies>
  <Resources>
    <Resource Language="de-DE" />
    <Resource Language="en-US" />
  </Resources>
  <Applications>
    <Application Id="App" Executable="$($meta.Exe)" EntryPoint="Windows.FullTrustApplication">
      <uap:VisualElements
        DisplayName="$($meta.Display)"
        Description="$($meta.Description)"
        BackgroundColor="transparent"
        Square150x150Logo="assets\Square150x150Logo.png"
        Square44x44Logo="assets\Square44x44Logo.png">
        <uap:DefaultTile Wide310x150Logo="assets\Wide310x150Logo.png" />
      </uap:VisualElements>
    </Application>
  </Applications>
  <Capabilities>
    <rescap:Capability Name="runFullTrust" />
    <Capability Name="internetClient" />
  </Capabilities>
</Package>
"@
Set-Content -Path (Join-Path $layout "AppxManifest.xml") -Value $manifest -Encoding UTF8

$msix = Join-Path $out "$App-$Version.msix"
& $makeappx pack /d $layout /p $msix /o
if ($LASTEXITCODE -ne 0) { throw "makeappx failed with exit code $LASTEXITCODE" }

if ($CertificatePath) {
  $signtoolCommand = Get-Command signtool.exe -ErrorAction SilentlyContinue
  $signtool = if ($signtoolCommand) { $signtoolCommand.Source } else { $null }
  if (-not $signtool) {
    $candidate = Get-ChildItem -Path ${env:ProgramFiles(x86)}\Windows Kits\10\bin -Recurse -Filter signtool.exe -ErrorAction SilentlyContinue |
      Where-Object { $_.FullName -match "\\x64\\" } | Select-Object -First 1
    if ($candidate) { $signtool = $candidate.FullName }
  }
  if (-not $signtool) { throw "signtool.exe not found. Install the Windows SDK." }
  if ($CertificatePassword) {
    & $signtool sign /fd SHA256 /f $CertificatePath /p $CertificatePassword $msix
  } else {
    & $signtool sign /fd SHA256 /f $CertificatePath $msix
  }
  if ($LASTEXITCODE -ne 0) { throw "signtool failed with exit code $LASTEXITCODE" }
}

Remove-Item -Recurse -Force $layout
Write-Host "MSIX: $msix"
