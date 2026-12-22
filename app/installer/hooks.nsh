; Upgrade from the Electron 2.3.x install, and the background service.
!include "FileFunc.nsh"
!include "LogicLib.nsh"

; electron-builder derived these from the old app id.
!define OLD_APP_KEY "0f856e24-5312-559d-97ca-d22d1dafbda4"
!define OLD_UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${OLD_APP_KEY}"

; Fixed and admin-only, wherever the app itself goes: the service runs as SYSTEM.
!define SERVICE_FOLDER "$PROGRAMFILES64\DNS Changer Service"
!define SERVICE_SOURCE "${__FILEDIR__}\..\..\rust\target\release\dnsc-service.exe"

; The 2.3.x updater starts us with `--updated --force-run`. Start again passive,
; so an update shows progress instead of asking questions.
!define MUI_CUSTOMFUNCTION_GUIINIT RelaunchForUpdate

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

!macro NSIS_HOOK_PREINSTALL
	${If} ${FileExists} "${SERVICE_FOLDER}\dnsc-service.exe"
		ExecWait '"${SERVICE_FOLDER}\dnsc-service.exe" stop' $0

		${If} $0 <> 0
			MessageBox MB_ICONSTOP "The DNS Changer service could not be stopped. Restart Windows and try again." /SD IDOK
			Abort
		${EndIf}
	${EndIf}

	SetRegView 64
	ReadRegStr $0 HKLM "${OLD_UNINSTALL_KEY}" "UninstallString"

	${If} $0 != ""
		ReadRegStr $1 HKLM "Software\${OLD_APP_KEY}" "InstallLocation"

		${If} $1 == ""
			StrCpy $1 "$PROGRAMFILES64\DNS Changer"
		${EndIf}

		nsExec::Exec '"$SYSDIR\taskkill.exe" /F /IM "DNS Changer.exe"'
		Pop $2
		Sleep 1500

		; The old uninstaller keeps the data when given --updated. This copy is in case it does not.
		SetShellVarContext current
		CopyFiles /SILENT "$APPDATA\dnschanger\dnsChangerStore_1.9.0.json" "$APPDATA\dnschanger\dnsChangerStore_1.9.0.backup.json"
		SetShellVarContext all

		InitPluginsDir
		CopyFiles /SILENT "$1\Uninstall DNS Changer.exe" "$PLUGINSDIR\old-uninstaller.exe"

		ClearErrors
		ExecWait '"$PLUGINSDIR\old-uninstaller.exe" /S /KEEP_APP_DATA /allusers --updated _?=$1' $2

		${If} ${Errors}
		${OrIf} $2 <> 0
			MessageBox MB_ICONSTOP "The previous version could not be removed. It has been left in place." /SD IDOK
			Abort
		${EndIf}

		; Stay in the folder the user chose before.
		StrCpy $INSTDIR $1
		SetOutPath $INSTDIR
	${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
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
