$hostName = "com.rustypass.native"
$regPath = "HKCU:\Software\Mozilla\NativeMessagingHosts\$hostName"
Remove-Item -Path $regPath -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -Recurse -Force "$env:LOCALAPPDATA\RustyPass\NativeHost" -ErrorAction SilentlyContinue
Write-Host "Uninstalled native host"
