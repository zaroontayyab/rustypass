param([string]$ExtId = "rustypass@rustypass.local")
$hostName = "com.rustypass.native"
$installDir = "$env:LOCALAPPDATA\RustyPass\NativeHost"
New-Item -ItemType Directory -Force $installDir | Out-Null
Copy-Item -Path "$PSScriptRoot\..\native-host\target\debug\rustypass-native-host.exe" -Destination "$installDir\rustypass-native-host.exe" -Force
$manifest = @{
  name = $hostName
  description = "RustyPass native host"
  path = "$installDir\rustypass-native-host.exe"
  type = "stdio"
  allowed_extensions = @($ExtId, "f38ddcfe8e4334cbabd0ac80d157d251350d828a@temporary-addon")
} | ConvertTo-Json -Depth 3
$manifestPath = "$installDir\$hostName.json"
Set-Content -Path $manifestPath -Value $manifest
$regPath = "HKCU:\Software\Mozilla\NativeMessagingHosts\$hostName"
New-Item -Path $regPath -Force | Out-Null
Set-Item -Path $regPath -Value $manifestPath
Write-Host "Installed native host"
