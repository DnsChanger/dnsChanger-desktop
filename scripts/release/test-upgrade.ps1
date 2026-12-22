# Installs 2.3.x, updates it the way its own updater would, and checks what is left.
# It installs software and changes DNS, so it only runs on a throwaway CI machine.
param(
	[Parameter(Mandatory)]
	[string]$Installer,

	[string]$OldVersion = '2.3.14'
)

$ErrorActionPreference = 'Stop'

if ($env:GITHUB_ACTIONS -ne 'true') {
	throw 'This test only runs on GitHub Actions.'
}

$root = (Resolve-Path "$PSScriptRoot\..\..").Path
$uninstall = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall'
$oldKey = "$uninstall\0f856e24-5312-559d-97ca-d22d1dafbda4"
$newKey = "$uninstall\DNS Changer"
$folder = "$env:ProgramFiles\DNS Changer"
$newFolder = "$env:ProgramFiles\DNS Changer 3"
$run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$oldData = "$env:APPDATA\dnschanger\dnsChangerStore_1.9.0.json"
$newData = "$env:APPDATA\com.dnschanger.desktop\app-data.json"

function Assert-That([bool]$Condition, [string]$Message) {
	if (-not $Condition) {
		throw "FAILED: $Message"
	}

	"ok: $Message"
}

function Wait-Until([scriptblock]$Condition, [int]$Seconds = 300) {
	$deadline = (Get-Date).AddSeconds($Seconds)

	while (-not (& $Condition)) {
		if ((Get-Date) -gt $deadline) {
			return $false
		}

		Start-Sleep -Seconds 2
	}

	$true
}

function Get-OldAsset([string]$Name) {
	gh release download "v$OldVersion" --repo DnsChanger/dnsChanger-desktop --pattern $Name --dir $env:RUNNER_TEMP --clobber

	if ($LASTEXITCODE) {
		throw "Could not download $Name"
	}

	"$env:RUNNER_TEMP\$Name"
}

# The registration an MSI install leaves, wherever it chose to install.
function Get-MsiEntry {
	Get-ItemProperty "$uninstall\*", 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue |
		Where-Object { $_.DisplayName -eq 'DNS Changer' -and $_.WindowsInstaller -eq 1 }
}

# What electron-updater does. No -Wait: it would also wait for the app that gets started.
function Start-Update {
	Start-Process $Installer -ArgumentList '--updated', '--force-run'
	Start-Sleep -Seconds 5
}

Add-Type @'
using System;
using System.Runtime.InteropServices;

public static class Windows {
	private delegate bool Visit(IntPtr window, IntPtr data);

	[DllImport("user32.dll")] private static extern bool EnumWindows(Visit visit, IntPtr data);
	[DllImport("user32.dll")] private static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
	[DllImport("user32.dll")] private static extern bool IsWindowVisible(IntPtr window);
	[DllImport("user32.dll")] private static extern bool IsWindowEnabled(IntPtr window);
	[DllImport("user32.dll")] private static extern bool PostMessage(IntPtr window, uint message, IntPtr w, IntPtr l);

	// Closes the window a user could act on: a message box disables the one behind it.
	public static void Close(int id) {
		EnumWindows((window, data) => {
			uint owner;
			GetWindowThreadProcessId(window, out owner);

			if (owner == id && IsWindowVisible(window) && IsWindowEnabled(window)) {
				PostMessage(window, 0x0010, IntPtr.Zero, IntPtr.Zero);
			}

			return true;
		}, IntPtr.Zero);
	}
}
'@

function Get-ShortcutTarget {
	(New-Object -ComObject WScript.Shell).CreateShortcut("$env:PUBLIC\Desktop\DNS Changer.lnk").TargetPath
}

$installerName = [IO.Path]::GetFileNameWithoutExtension($Installer)

function Test-InstallerRunning {
	[bool](Get-Process -Name $installerName -ErrorAction SilentlyContinue)
}

# 1. The old release, with a user's data and its start entries.
$old = Get-OldAsset "DNS-Changer-prelease-win-x64-$OldVersion.exe"
Start-Process $old -ArgumentList '/S', '/allusers' -Wait
Assert-That (Test-Path $oldKey) "$OldVersion installed"

$seed = Get-Content "$root\rust\crates\infrastructure\tests\fixtures\typical.json" -Raw | ConvertFrom-Json
$seed.settings.network_interface = 'Auto'
$seed.settings.autoUpdate = $true
# The fixture's default server would cut this machine off on disconnect.
$seed.PSObject.Properties.Remove('defaultServer')

New-Item -ItemType Directory -Force (Split-Path $oldData) | Out-Null
[IO.File]::WriteAllText($oldData, ($seed | ConvertTo-Json -Depth 6))
$before = (Get-FileHash $oldData).Hash
# A fresh machine may not have the key yet.
if (-not (Test-Path $run)) {
	New-Item $run -Force | Out-Null
}

foreach ($entry in 'com.dnschanger.desktop', 'dnschanger') {
	New-ItemProperty $run -Name $entry -Value "`"$folder\DNS Changer.exe`"" -Force | Out-Null
}

# 2. A new version that cannot start: it cannot read this data, while 2.3.x still launches.
$broken = $seed | ConvertTo-Json -Depth 6 | ConvertFrom-Json
$broken.dnsList = 'unreadable'
[IO.File]::WriteAllText($oldData, ($broken | ConvertTo-Json -Depth 6))

Start-Update
Assert-That (Wait-Until { [bool](Select-String -Path $oldData -Pattern '"autoUpdate":\s*false') } 120) 'the old auto update is off while installing'

# Close the error message as a user would.
$closed = Wait-Until {
	Get-Process -Name $installerName -ErrorAction SilentlyContinue | ForEach-Object { [Windows]::Close($_.Id) }
	Start-Sleep -Seconds 3

	-not (Test-InstallerRunning)
} 300
Assert-That $closed 'the failed installer ends once its message is closed'
Assert-That (Test-Path $oldKey) 'the old version is still registered'
Assert-That (Test-Path "$folder\DNS Changer.exe") 'the old app is still on disk'
Assert-That (-not (Test-Path $newKey)) 'the new version was taken back out'
Assert-That (-not (Test-Path "$newFolder\DNS Changer.exe")) 'no new app is left behind'
Assert-That ((Get-ShortcutTarget) -eq "$folder\DNS Changer.exe") 'the desktop shortcut still opens the old app'
Assert-That ([bool](Select-String -Path $oldData -Pattern '"autoUpdate":\s*false')) 'the old auto update stays off'
Assert-That (Wait-Until { Get-Process -Name 'DNS Changer' -ErrorAction SilentlyContinue } 60) 'the old app was opened again'

Get-Process -Name 'DNS Changer' | Stop-Process -Force
[IO.File]::WriteAllText($oldData, ($seed | ConvertTo-Json -Depth 6))

# 3. The update as it should go.
Start-Update
Assert-That (Wait-Until { -not (Test-InstallerRunning) }) 'the installer finished by itself'
Assert-That (-not (Test-Path $oldKey)) 'the old version is gone'
Assert-That (Test-Path $newKey) 'the new version is registered'
Assert-That (Test-Path "$newFolder\DNS Changer.exe") 'the new app is in its own folder'
Assert-That (-not (Test-Path "$folder\DNS Changer.exe")) 'the old app is off the disk'
Assert-That ((Get-ShortcutTarget) -eq "$newFolder\DNS Changer.exe") 'the desktop shortcut opens the new app'
Assert-That ((Get-FileHash $oldData).Hash -eq $before) 'the old data is untouched'
Assert-That (Wait-Until { (Get-Service DnsChangerService -ErrorAction SilentlyContinue).Status -eq 'Running' } 60) 'the service is running'
Assert-That (Wait-Until { Get-Process -Name 'DNS Changer' -ErrorAction SilentlyContinue } 60) 'the app was started again'

Start-Sleep -Seconds 10
$entries = Get-ItemProperty $run
Assert-That ($null -eq $entries.'com.dnschanger.desktop' -and $null -eq $entries.'dnschanger') 'the old start entries are gone'
Assert-That ($entries.'DNS Changer' -like '*--startup') 'start with Windows carried over'

# 4. The data is readable by the new code, and the installed service works.
Get-Process -Name 'DNS Changer' | Stop-Process -Force

cargo run --manifest-path "$root\rust\Cargo.toml" --release -q -p dnsc-cli -- connect mine
Assert-That ($LASTEXITCODE -eq 0) 'connected with a server imported from the old data'
Assert-That ([bool](Select-String -Path $newData -SimpleMatch '149.112.112.112')) 'the imported server was saved'
cargo run --manifest-path "$root\rust\Cargo.toml" --release -q -p dnsc-cli -- disconnect

cargo test --manifest-path "$root\rust\Cargo.toml" --release -p dnsc-infrastructure --test service_round_trip -- --ignored
Assert-That ($LASTEXITCODE -eq 0) 'the installed service changes DNS'

# 5. Removing the new version leaves no service behind.
Start-Process "$newFolder\uninstall.exe" -ArgumentList '/S'
Assert-That (Wait-Until { -not (Get-Service DnsChangerService -ErrorAction SilentlyContinue) } 120) 'uninstalling removes the service'

# 6. An MSI install of the old release is removed too.
Assert-That (Wait-Until { -not (Test-Path $newKey) } 120) 'the new version is uninstalled'
Remove-Item (Split-Path $newData) -Recurse -Force

$msi = Get-OldAsset "DNS-Changer-prelease-win-x64-$OldVersion.msi"
Start-Process msiexec.exe -ArgumentList '/i', "`"$msi`"", '/qn', '/norestart' -Wait
Assert-That ([bool](Get-MsiEntry)) "the $OldVersion MSI installed"
[IO.File]::WriteAllText($oldData, ($seed | ConvertTo-Json -Depth 6))

Start-Update
Assert-That (Wait-Until { -not (Test-InstallerRunning) }) 'the installer finished after the MSI'
Assert-That (-not (Get-MsiEntry)) 'the MSI install is gone'
Assert-That (Test-Path $newKey) 'the new version is registered after the MSI'
