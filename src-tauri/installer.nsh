!include "WinMessages.nsh"
!include "LogicLib.nsh"

!define RUSTYPASS_PROCESS "rustypass.exe"
!define HOST_NAME "com.rustypass.native"
!define NATIVE_HOST_DIR "$LOCALAPPDATA\RustyPass\NativeHost"
!define NATIVE_HOST_EXE "$NATIVE_HOST_DIR\rustypass-native-host.exe"
!define NATIVE_HOST_MANIFEST "$NATIVE_HOST_DIR\com.rustypass.native.json"

# ---------------------------------------------------------------
# Helper: check if RustyPass main window exists
# ---------------------------------------------------------------
Function IsRustyPassRunning
    Push $R0
    Push $R1

    FindWindow $R0 "RustyPass" ""
    ${If} $R0 != ""
        Pop $R1
        Pop $R0
        StrCpy $R1 1
        Exch $R1
    ${Else}
        FindWindow $R0 "#32770" ""
        ${If} $R0 != ""
            Pop $R1
            Pop $R0
            StrCpy $R1 1
            Exch $R1
        ${Else}
            Pop $R1
            Pop $R0
            StrCpy $R1 0
            Exch $R1
        ${EndIf}
    ${EndIf}
FunctionEnd

# ---------------------------------------------------------------
# Graceful close: send WM_CLOSE to RustyPass window(s)
# ---------------------------------------------------------------
Function CloseRustyPassGracefully
    Push $R0

    FindWindow $R0 "RustyPass" ""
    ${If} $R0 != ""
        SendMessage $R0 ${WM_CLOSE} 0 0 ""
        Sleep 1500
    ${EndIf}

    FindWindow $R0 "#32770" ""
    ${If} $R0 != ""
        SendMessage $R0 ${WM_CLOSE} 0 0 ""
        Sleep 1500
    ${EndIf}

    Pop $R0
FunctionEnd

# ---------------------------------------------------------------
# Force close: taskkill rustypass.exe
# ---------------------------------------------------------------
Function ForceCloseRustyPass
    ExecWait 'taskkill /F /IM "rustypass.exe" /T' $R0
FunctionEnd

# ---------------------------------------------------------------
# .onInit: runs before installer UI. Check for running instance.
# ---------------------------------------------------------------
Function .onInit
    Push $R0

    Call IsRustyPassRunning
    Pop $R0
    ${If} $R0 == 1
        MessageBox MB_OKCANCEL|MB_ICONEXCLAMATION "RustyPass is currently running. Please close RustyPass before installing or upgrading. Click OK to attempt to close RustyPass automatically, or Cancel to exit the installer." /SD IDOK IDIDCANCEL
        ${If} $R0 == IDOK
            Call CloseRustyPassGracefully
            Call IsRustyPassRunning
            Pop $R0
            ${If} $R0 == 1
                MessageBox MB_OKCANCEL|MB_ICONEXCLAMATION "RustyPass could not be closed automatically. Click OK to force-close RustyPass, or Cancel to exit the installer." /SD IDOK IDIDCANCEL
                ${If} $R0 == IDOK
                    Call ForceCloseRustyPass
                    Sleep 1000
                    Call IsRustyPassRunning
                    Pop $R0
                    ${If} $R0 == 1
                        MessageBox MB_OK|MB_ICONSTOP "Installation aborted: RustyPass is still running. Please close RustyPass manually and run the installer again."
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

    Pop $R0
FunctionEnd

# ---------------------------------------------------------------
# un.onInit: runs before uninstaller UI. Check for running instance.
# ---------------------------------------------------------------
Function un.onInit
    Push $R0

    Call IsRustyPassRunning
    Pop $R0
    ${If} $R0 == 1
        MessageBox MB_OKCANCEL|MB_ICONEXCLAMATION "RustyPass is currently running. Please close RustyPass before uninstalling." /SD IDOK IDIDCANCEL
        ${If} $R0 == IDOK
            Call CloseRustyPassGracefully
            Call IsRustyPassRunning
            Pop $R0
            ${If} $R0 == 1
                MessageBox MB_OK|MB_ICONSTOP "Uninstallation aborted: RustyPass is still running. Please close RustyPass manually and run the uninstaller again."
                Abort
            ${EndIf}
        ${Else}
            Abort
        ${EndIf}
    ${EndIf}

    Pop $R0
FunctionEnd

# ---------------------------------------------------------------
# InstallNativeHost: copy native host exe, write manifest, register
# ---------------------------------------------------------------
Function InstallNativeHost
    Push $R0
    Push $R1

    CreateDirectory "$NATIVE_HOST_DIR"

    ${If} ${FileExists} "$INSTDIR\rustypass-native-host.exe"
        CopyFiles /SILENT "$INSTDIR\rustypass-native-host.exe" "$NATIVE_HOST_EXE"
    ${Else}
        Pop $R1
        Pop $R0
        Return
    ${EndIf}

    ${If} $R0 == 0
        StrCpy $R0 "{\r\n  \"name\": \"com.rustypass.native\",\r\n  \"description\": \"RustyPass native host\",\r\n  \"path\": \"$NATIVE_HOST_EXE\",\r\n  \"type\": \"stdio\",\r\n  \"allowed_extensions\": [\r\n    \"rustypass@rustypass.local\"\r\n  ]\r\n}"
        FileOpen $R1 "$NATIVE_HOST_MANIFEST" w
        FileWrite $R1 "$R0"
        FileClose $R1

        WriteRegStr HKCU "Software\Mozilla\NativeMessagingHosts\com.rustypass.native" "" "$NATIVE_HOST_MANIFEST"
        DetailPrint "Native host registered with Firefox."
    ${Else}
        DetailPrint "Warning: Failed to install native host."
    ${EndIf}

    Pop $R1
    Pop $R0
FunctionEnd

# ---------------------------------------------------------------
# instFiles: called by Tauri's install section after file copy.
# ---------------------------------------------------------------
Function instFiles
    Call InstallNativeHost
FunctionEnd

# ---------------------------------------------------------------
# un.installerFinalize: cleanup native host on uninstall.
# ---------------------------------------------------------------
Function un.installerFinalize
    Delete "$NATIVE_HOST_EXE"
    Delete "$NATIVE_HOST_MANIFEST"
    RMDir "$NATIVE_HOST_DIR"

    DeleteRegKey HKCU "Software\Mozilla\NativeMessagingHosts\com.rustypass.native"
FunctionEnd