; Velox 2.3.0 installer (NSIS)
Unicode true

!include "MUI2.nsh"

Name "Velox"
OutFile "..\Velox-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\Velox"
InstallDirRegKey HKCU "Software\Velox" "InstallDir"
RequestExecutionLevel user
ShowInstDetails show

VIProductVersion "2.3.0.0"
VIAddVersionKey "ProductName" "Velox"
VIAddVersionKey "FileDescription" "Velox Gaming Launcher installer"
VIAddVersionKey "FileVersion" "2.3.0.0"
VIAddVersionKey "ProductVersion" "2.3.0"
VIAddVersionKey "CompanyName" "Velox"
VIAddVersionKey "LegalCopyright" "MIT License"

!define MUI_ICON "..\assets\velox.ico"
!define MUI_UNICON "..\assets\velox.ico"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\Velox.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Lancer Velox"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "English"

Section "Velox" SecMain
    SectionIn RO
    SetOutPath "$INSTDIR"
    File "..\Velox.exe"
    WriteUninstaller "$INSTDIR\Uninstall.exe"

    CreateShortcut "$DESKTOP\Velox.lnk" "$INSTDIR\Velox.exe" "" "$INSTDIR\Velox.exe" 0
    CreateDirectory "$SMPROGRAMS\Velox"
    CreateShortcut "$SMPROGRAMS\Velox\Velox.lnk" "$INSTDIR\Velox.exe" "" "$INSTDIR\Velox.exe" 0
    CreateShortcut "$SMPROGRAMS\Velox\Désinstaller Velox.lnk" "$INSTDIR\Uninstall.exe"

    WriteRegStr HKCU "Software\Velox" "InstallDir" "$INSTDIR"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Velox" "DisplayName" "Velox"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Velox" "DisplayVersion" "2.3.0"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Velox" "Publisher" "Velox"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Velox" "DisplayIcon" "$INSTDIR\Velox.exe"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Velox" "InstallLocation" "$INSTDIR"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Velox" "UninstallString" '"$INSTDIR\Uninstall.exe"'
    WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Velox" "NoModify" 1
    WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Velox" "NoRepair" 1
SectionEnd

Section "Uninstall"
    Delete "$INSTDIR\Velox.exe"
    Delete "$INSTDIR\Uninstall.exe"
    Delete "$DESKTOP\Velox.lnk"
    Delete "$SMPROGRAMS\Velox\Velox.lnk"
    Delete "$SMPROGRAMS\Velox\Désinstaller Velox.lnk"
    RMDir "$SMPROGRAMS\Velox"
    ; Keep launcher.db and velox.cfg (game list and settings) if present.
    RMDir "$INSTDIR"
    DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Velox"
    DeleteRegKey HKCU "Software\Velox"
SectionEnd
