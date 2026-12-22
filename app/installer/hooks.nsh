; Upgrade from the Electron 2.3.x install, and the background service.
!include "FileFunc.nsh"
!include "LogicLib.nsh"

; electron-builder derived these from the old app id.
!define OLD_APP_KEY "0f856e24-5312-559d-97ca-d22d1dafbda4"
!define UNINSTALL_ROOT "Software\Microsoft\Windows\CurrentVersion\Uninstall"
!define OLD_UNINSTALL_KEY "${UNINSTALL_ROOT}\${OLD_APP_KEY}"

; Fixed and admin-only, wherever the app itself goes: the service runs as SYSTEM.
!define SERVICE_FOLDER "$PROGRAMFILES64\DNS Changer Service"
!define SERVICE_SOURCE "${__FILEDIR__}\..\..\rust\target\release\dnsc-service.exe"

; The 2.3.x updater starts us with `--updated --force-run`. Start again passive,
; so an update shows progress instead of asking questions.
!define MUI_CUSTOMFUNCTION_GUIINIT RelaunchForUpdate

!define OLD_DATA "$APPDATA\dnschanger\dnsChangerStore_1.9.0.json"

; Set while an update from 2.3.x is running.
Var OldUpdatesHeld
Var OldFolder

; What of 2.3.x is installed.
Var OldExeInstalled
Var OldMsiCode

; 2.3.x quits and runs the downloaded installer at every start, so an install that
; cannot succeed would leave the app unusable. Its auto update stays off until we succeed.
Function HoldOldUpdates
	SetShellVarContext current

	${If} ${FileExists} "${OLD_DATA}"
		InitPluginsDir
		File "/oname=$PLUGINSDIR\dnsc-helper.exe" "${SERVICE_SOURCE}"
		ExecWait '"$PLUGINSDIR\dnsc-helper.exe" old-updates-off "${OLD_DATA}"'
		StrCpy $OldUpdatesHeld 1
	${EndIf}

	SetShellVarContext all

	SetRegView 64
	ReadRegStr $OldFolder HKLM "Software\${OLD_APP_KEY}" "InstallLocation"
FunctionEnd

; The user gets the old app back.
Function ReopenOld
	${If} $OldUpdatesHeld == 1
	${AndIf} $OldFolder != ""
	${AndIf} ${FileExists} "$OldFolder\DNS Changer.exe"
		nsis_tauri_utils::RunAsUser "$OldFolder\DNS Changer.exe" ""
	${EndIf}
FunctionEnd

; Failures outside our own steps, such as WebView2.
Function .onInstFailed
	Call ReopenOld
FunctionEnd

; Our own failures end the installer, so nobody has to close it to get the old app back.
!macro GiveUp MESSAGE
	MessageBox MB_ICONSTOP "${MESSAGE}" /SD IDOK
	Call ReopenOld
	SetErrorLevel 2
	Quit
!macroend

Function RelaunchForUpdate
	${GetParameters} $R0

	ClearErrors
	${GetOptions} $R0 "--updated" $R1
	${If} ${Errors}
		Return
	${EndIf}

	ClearErrors
	${GetOptions} $R0 "/P" $R1
	${IfNot} ${Errors}
		Call HoldOldUpdates
		Return
	${EndIf}

	StrCpy $R2 "/P"

	ClearErrors
	${GetOptions} $R0 "--force-run" $R1
	${IfNot} ${Errors}
		StrCpy $R2 "/P /R"
	${EndIf}

	Exec '"$EXEPATH" $R2 $R0'
	Quit
FunctionEnd

; 2.3.x was also shipped as an MSI, which registers under a product code.
!macro FindOldMsi ROOT
	StrCpy $3 0

	${Do}
		EnumRegKey $4 ${ROOT} "${UNINSTALL_ROOT}" $3

		${If} $4 == ""
			${ExitDo}
		${EndIf}

		IntOp $3 $3 + 1
		ReadRegStr $5 ${ROOT} "${UNINSTALL_ROOT}\$4" "DisplayName"
		ReadRegDWORD $6 ${ROOT} "${UNINSTALL_ROOT}\$4" "WindowsInstaller"

		${If} $5 == "DNS Changer"
		${AndIf} $6 = 1
			StrCpy $OldMsiCode $4
			${ExitDo}
		${EndIf}
	${Loop}
!macroend

; Runs only after 3.0.0 has proved it works, so a failure here leaves two copies, not none.
!macro RemoveOld
	nsExec::Exec '"$SYSDIR\taskkill.exe" /F /IM "DNS Changer.exe"'
	Pop $2
	Sleep 1500

	${If} $OldMsiCode != ""
		ExecWait '"$SYSDIR\msiexec.exe" /x $OldMsiCode /qn /norestart'
	${EndIf}

	${If} $OldExeInstalled == 1
		InitPluginsDir
		CopyFiles /SILENT "$OldFolder\Uninstall DNS Changer.exe" "$PLUGINSDIR\old-uninstaller.exe"
		ExecWait '"$PLUGINSDIR\old-uninstaller.exe" /S /KEEP_APP_DATA /allusers --updated _?=$OldFolder'
		Delete "$OldFolder\Uninstall DNS Changer.exe"
		RMDir "$OldFolder"
	${EndIf}
!macroend

!macro NSIS_HOOK_PREINSTALL
	${If} ${FileExists} "${SERVICE_FOLDER}\dnsc-service.exe"
		ExecWait '"${SERVICE_FOLDER}\dnsc-service.exe" stop' $0

		${If} $0 <> 0
			!insertmacro GiveUp "The DNS Changer service could not be stopped. Restart Windows and try again."
		${EndIf}
	${EndIf}

	SetRegView 64
	!insertmacro FindOldMsi HKLM
	!insertmacro FindOldMsi HKCU
	SetRegView 32
	!insertmacro FindOldMsi HKLM
	SetRegView 64

	ReadRegStr $0 HKLM "${OLD_UNINSTALL_KEY}" "UninstallString"

	${If} $0 != ""
		StrCpy $OldExeInstalled 1
		ReadRegStr $OldFolder HKLM "Software\${OLD_APP_KEY}" "InstallLocation"

		${If} $OldFolder == ""
			StrCpy $OldFolder "$PROGRAMFILES64\DNS Changer"
		${EndIf}

		; The old uninstaller keeps the data when given --updated. This copy is in case it does not.
		SetShellVarContext current
		CopyFiles /SILENT "${OLD_DATA}" "$APPDATA\dnschanger\dnsChangerStore_1.9.0.backup.json"
		SetShellVarContext all
	${EndIf}

	; 2.3.x stays untouched until the new version has run, so it needs a folder of its own,
	; and the shortcuts must keep pointing at the old one until then.
	${If} $OldExeInstalled == 1
	${OrIf} $OldMsiCode != ""
		${If} $INSTDIR == "$PROGRAMFILES64\DNS Changer"
		${OrIf} $INSTDIR == $OldFolder
			StrCpy $INSTDIR "$PROGRAMFILES64\DNS Changer 3"
		${EndIf}

		SetOutPath $INSTDIR
		StrCpy $NoShortcutMode 1
	${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
	${If} $OldExeInstalled == 1
	${OrIf} $OldMsiCode != ""
		ClearErrors
		ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --verify' $0

		${If} ${Errors}
		${OrIf} $0 <> 0
			ExecWait '"$INSTDIR\uninstall.exe" /S _?=$INSTDIR'
			Delete "$INSTDIR\uninstall.exe"
			SetOutPath $TEMP
			RMDir "$INSTDIR"
			!insertmacro GiveUp "The new version did not start on this computer. The previous version has been left in place."
		${EndIf}

		${If} $OldUpdatesHeld == 1
			SetShellVarContext current
			ExecWait '"$PLUGINSDIR\dnsc-helper.exe" old-updates-on "${OLD_DATA}"'
			SetShellVarContext all
		${EndIf}

		; Twice: now in case removing is interrupted, and again because it removes them.
		StrCpy $NoShortcutMode 0
		Call CreateOrUpdateStartMenuShortcut
		Call CreateOrUpdateDesktopShortcut
		!insertmacro RemoveOld
		Call CreateOrUpdateStartMenuShortcut
		Call CreateOrUpdateDesktopShortcut
	${EndIf}

	SetOutPath "${SERVICE_FOLDER}"
	File "${SERVICE_SOURCE}"
	SetOutPath $INSTDIR

	ExecWait '"${SERVICE_FOLDER}\dnsc-service.exe" install' $0

	${If} $0 <> 0
		MessageBox MB_ICONEXCLAMATION "The DNS Changer service could not be installed. Connecting will need administrator rights." /SD IDOK
	${EndIf}
!macroend

!macro NSIS_HOOK_PREUNINSTALL
	${If} $UpdateMode <> 1
		${If} ${FileExists} "${SERVICE_FOLDER}\dnsc-service.exe"
			ExecWait '"${SERVICE_FOLDER}\dnsc-service.exe" stop'
			ExecWait '"${SERVICE_FOLDER}\dnsc-service.exe" uninstall'
			Delete "${SERVICE_FOLDER}\dnsc-service.exe"
			RMDir "${SERVICE_FOLDER}"
		${EndIf}

		DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "DNS Changer"
	${EndIf}
!macroend
