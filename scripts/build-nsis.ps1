param(
  [string]$InstallerScript = "installer.nsi"
)

$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot -Parent
Set-Location $root

function Resolve-MakeNSIS {
  param([string]$Override)

  if ($Override -and (Test-Path -LiteralPath $Override)) {
    return (Resolve-Path -LiteralPath $Override).Path
  }

  $onPath = Get-Command -Name "makensis.exe" -CommandType Application -ErrorAction SilentlyContinue |
    Select-Object -First 1
  if ($onPath) {
    return $onPath.Source
  }

  $tauriDir = Join-Path $env:LOCALAPPDATA "Tauri"
  if (Test-Path -LiteralPath $tauriDir) {
    $nsisDirs = Get-ChildItem -Directory -Path $tauriDir -Filter "NSIS-*" -ErrorAction SilentlyContinue |
      Where-Object { Test-Path -LiteralPath (Join-Path $_.FullName "makensis.exe") } |
      Sort-Object -Property { [version]($_.Name -replace '^NSIS-', '') } -Descending
    if ($nsisDirs) {
      return (Join-Path $nsisDirs[0].FullName "makensis.exe")
    }
  }

  foreach ($candidate in @(
    "C:\Program Files (x86)\NSIS\makensis.exe",
    "C:\Program Files\NSIS\makensis.exe"
  )) {
    if (Test-Path -LiteralPath $candidate) {
      return $candidate
    }
  }

  return $null
}

$appExe = Join-Path $root "src-tauri\target\release\rustypass.exe"
$hostExe = Join-Path $root "native-host\target\release\rustypass-native-host.exe"
foreach ($required in @($appExe, $hostExe)) {
  if (-not (Test-Path -LiteralPath $required)) {
    throw "Missing $required. Build the app and native host first."
  }
}

$makensis = Resolve-MakeNSIS -Override $env:MAKENSIS
if (-not $makensis) {
  throw "makensis.exe not found. Install NSIS or set the MAKENSIS environment variable."
}

Write-Host "Using $makensis"
& $makensis $InstallerScript
if ($LASTEXITCODE -ne 0) {
  exit $LASTEXITCODE
}

$output = Join-Path $root "installer.exe"
if (-not (Test-Path -LiteralPath $output)) {
  throw "Installer was not created at $output"
}

Write-Host "Built $output"