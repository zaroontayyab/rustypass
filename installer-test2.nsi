; RustyPass Custom NSIS Installer
; Handles process detection, graceful shutdown, native host installation, and data preservation

!define APP_NAME "RustyPass"
!define APP_EXE "rustypass.exe"
!define HOST_NAME "com.rustypass.native"
!define HOST_EXE "rustypass-native-host.exe"
!define VAULT_DIR_NAME "RustyPass"
!define REG_UNINST_ROOT "HKCU"
!define REG_UNINST_SUBKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}"
!define REG_HOST_ROOT "HKCU"
!define REG_HOST_SUBKEY "Software\Mozilla\NativeMessagingHosts\${HOST_NAME}"

!define APP_SOURCE_EXE "src-tauri\target\release\rustypass.exe"
!define HOST_SOURCE_EXE "native-host\target\release\rustypass-native-host.exe"
!define APP_ICON "src-tauri\icons\icon.ico"

Name "RustyPass Installer"
OutFile "installer-test2.exe"
InstallDir "$LOCALAPPDATA\Programs\RustyPass"
RequestExecutionLevel user
Unicode true

!include "WinMessages.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"
!include "MUI2.nsh"

; ---------------------------------------------------------------
; UI Configuration
; ---------------------------------------------------------------
!define MUI_ABORTWARNING
!define MUI_ICON "${APP_ICON}"
!define MUI_UNICON "${APP_ICON}"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_WELCOME
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_UNPAGE_FINISH

!insertmacro MUI_LANGUAGE "English"

; ---------------------------------------------------------------
; Installer Sections
; ---------------------------------------------------------------

Section "MainApplication"
  SetOutPath "$INSTDIR"
  
  ; Copy application binary
  File "${APP_SOURCE_EXE}"
  
  ; Create uninstaller
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  
  ; Register uninstall information
  WriteRegStr ${REG_UNINST_ROOT} "${REG_UNINST_SUBKEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr ${REG_UNINST_ROOT} "${REG_UNINST_SUBKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr ${REG_UNINST_ROOT} "${REG_UNINST_SUBKEY}" "DisplayVersion" "0.1.0"
  WriteRegStr ${REG_UNINST_ROOT} "${REG_UNINST_SUBKEY}" "Publisher" "RustyPass"
  WriteRegStr ${REG_UNINST_ROOT} "${REG_UNINST_SUBKEY}" "InstallLocation" "$INSTDIR"
SectionEnd

Section "NativeHost"
  ; Use runtime variables to expand $LOCALAPPDATA properly
  StrCpy $R0 "$LOCALAPPDATA\RustyPass\NativeHost"
  StrCpy $R1 "$LOCALAPPDATA\RustyPass\NativeHost\${HOST_NAME}.json"
  StrCpy $R2 "$LOCALAPPDATA\RustyPass\NativeHost\${HOST_EXE}"

  ; Create native host directory
  CreateDirectory "$R0"
  
  ; Copy native host executable
  SetOutPath "$R0"
  File "${HOST_SOURCE_EXE}"

  ; Register with Firefox by asking the app to write a valid JSON manifest
  ; (serde_json escapes the Windows path) and the registry value.
  StrCpy $R3 0
  ExecWait '"$INSTDIR\${APP_EXE}" --register-native-host' $R3
${If} $R3 == 0
  ${Else}
    DetailPrint "Native host registration failed"
    MessageBox MB_ICONSTOP "RustyPass could not register the native messaging host. The browser extension will not be able to connect to the app."
    Abort
  ${EndIf}
  IfFileExists "$R1" +2 0
    MessageBox MB_ICONSTOP "RustyPass native messaging manifest was not created. The browser extension will not be able to connect to the app."
    Abort
SectionEnd

Section -Post
  ; Create vault directory (does not overwrite existing vaults)
  CreateDirectory "$LOCALAPPDATA\RustyPass\vaults"
SectionEnd

; ---------------------------------------------------------------
; Installer Functions
; ---------------------------------------------------------------

Function IsRustyPassRunning
  FindWindow $R0 "" "${APP_NAME}"
  ${If} $R0 != ""
    StrCpy $R1 1
  ${Else}
    StrCpy $R1 0
  ${EndIf}
FunctionEnd

Function CloseRustyPassGracefully
  FindWindow $R0 "" "${APP_NAME}"
  ${If} $R0 != ""
    SendMessage $R0 ${WM_CLOSE} 0 0
    Sleep 1500
  ${EndIf}
FunctionEnd

Function ForceCloseRustyPass
  ExecWait 'taskkill /F /IM "${APP_EXE}" /T'
FunctionEnd

Function CheckAndCloseRunningInstance
  Call IsRustyPassRunning
  ${If} $R1 == 1
    ${If} ${Silent}
      Call CloseRustyPassGracefully
      Call IsRustyPassRunning
      ${If} $R1 == 1
        Call ForceCloseRustyPass
        Sleep 1000
        Call IsRustyPassRunning
        ${If} $R1 == 1
          MessageBox MB_ICONSTOP "Installation aborted: ${APP_NAME} is still running. Please close ${APP_NAME} manually and run the installer again."
          Abort
        ${EndIf}
      ${EndIf}
    ${Else}
      MessageBox MB_OKCANCEL|MB_ICONEXCLAMATION "${APP_NAME} is currently running. Please close ${APP_NAME} before installing or upgrading. Click OK to attempt to close ${APP_NAME} automatically, or Cancel to exit the installer." /SD IDOK
      ${If} $R1 == IDOK
        Call CloseRustyPassGracefully
        Call IsRustyPassRunning
        ${If} $R1 == 1
          MessageBox MB_OKCANCEL|MB_ICONEXCLAMATION "${APP_NAME} could not be closed automatically. Click OK to force-close ${APP_NAME}, or Cancel to exit the installer." /SD IDOK
          ${If} $R1 == IDOK
            Call ForceCloseRustyPass
            Sleep 1000
            Call IsRustyPassRunning
            ${If} $R1 == 1
              MessageBox MB_OK|MB_ICONSTOP "Installation aborted: ${APP_NAME} is still running. Please close ${APP_NAME} manually and run the installer again."
              Abort
            ${EndIf}
          ${Else}
            Abort
          ${EndIf}
        ${EndIf}
      ${Else}
        Abort
      ${EndIf}
    ${EndIf}
  ${EndIf}
FunctionEnd

Function .onInit
  Call CheckAndCloseRunningInstance
FunctionEnd

; ---------------------------------------------------------------
; Uninstaller Functions
; ---------------------------------------------------------------

Function un.IsRustyPassRunning
  FindWindow $R0 "" "${APP_NAME}"
  ${If} $R0 != ""
    StrCpy $R1 1
  ${Else}
    StrCpy $R1 0
  ${EndIf}
FunctionEnd

Function un.CloseRustyPassGracefully
  FindWindow $R0 "" "${APP_NAME}"
  ${If} $R0 != ""
    SendMessage $R0 ${WM_CLOSE} 0 0
    Sleep 1500
  ${EndIf}
FunctionEnd

Function un.onInit
  Call un.IsRustyPassRunning
  ${If} $R1 == 1
    ${If} ${Silent}
      Call un.CloseRustyPassGracefully
      Call un.IsRustyPassRunning
      ${If} $R1 == 1
        ExecWait 'taskkill /F /IM "${APP_EXE}" /T'
        Sleep 1000
      ${EndIf}
    ${Else}
      MessageBox MB_OKCANCEL|MB_ICONEXCLAMATION "${APP_NAME} is currently running. Please close ${APP_NAME} before uninstalling." /SD IDOK
      ${If} $R1 == IDOK
        Call un.CloseRustyPassGracefully
        Call un.IsRustyPassRunning
        ${If} $R1 == 1
          MessageBox MB_OK|MB_ICONSTOP "Uninstallation aborted: ${APP_NAME} is still running. Please close ${APP_NAME} manually and run the uninstaller again."
          Abort
        ${EndIf}
      ${Else}
        Abort
      ${EndIf}
    ${EndIf}
  ${EndIf}
FunctionEnd

Function un.installerFinalize
  ; Remove native host (use runtime variables for $LOCALAPPDATA)
  StrCpy $R0 "$LOCALAPPDATA\RustyPass\NativeHost"
  StrCpy $R1 "$LOCALAPPDATA\RustyPass\NativeHost\${HOST_NAME}.json"
  StrCpy $R2 "$LOCALAPPDATA\RustyPass\NativeHost\${HOST_EXE}"
  
  Delete "$R2"
  Delete "$R1"
  RMDir "$R0"
  
  ; Remove Firefox native messaging registration
  DeleteRegKey ${REG_HOST_ROOT} "${REG_HOST_SUBKEY}"
  
  ; Remove uninstall registry entry
  DeleteRegKey ${REG_UNINST_ROOT} "${REG_UNINST_SUBKEY}"
FunctionEnd

; ---------------------------------------------------------------
; Uninstaller Sections
; ---------------------------------------------------------------

Section "Uninstall"
  ; Remove application binary
  Delete "$INSTDIR\${APP_EXE}"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"

  ; NOTE: Vaults at $VAULT_DIR are preserved by default
  ; Native host cleanup handled here (explicit call; NSIS does not auto-invoke it)
  Call un.installerFinalize
SectionEnd
