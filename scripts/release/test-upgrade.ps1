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
foreach ($entry in 'com.dnschanger.desktop', 'dnschanger') {
	New-ItemProperty $run -Name $entry -Value "`"$folder\DNS Changer.exe`"" -Force | Out-Null
}

# 2. An update that cannot succeed: the old uninstaller is replaced by a program that fails.
$uninstaller = "$folder\Uninstall DNS Changer.exe"
Copy-Item $uninstaller "$env:RUNNER_TEMP\uninstaller.backup"
Copy-Item "$env:SystemRoot\System32\where.exe" $uninstaller -Force

Start-Update
Assert-That (Wait-Until { [bool](Select-String -Path $oldData -Pattern '"autoUpdate":\s*false') } 120) 'the old auto update is off while installing'

# Close the error message, then the failed installer, as a user would.
$closed = Wait-Until {
	Get-Process -Name $installerName -ErrorAction SilentlyContinue | ForEach-Object { $_.CloseMainWindow() | Out-Null }
	Start-Sleep -Seconds 3

	-not (Test-InstallerRunning)
} 180
Assert-That $closed 'the failed installer can be closed'
Assert-That (Test-Path $oldKey) 'the old version is still installed'
Assert-That ([bool](Select-String -Path $oldData -Pattern '"autoUpdate":\s*false')) 'the old auto update stays off'
Assert-That (Wait-Until { Get-Process -Name 'DNS Changer' -ErrorAction SilentlyContinue } 60) 'the old app was opened again'

Get-Process -Name 'DNS Changer' | Stop-Process -Force
Copy-Item "$env:RUNNER_TEMP\uninstaller.backup" $uninstaller -Force
[IO.File]::WriteAllText($oldData, ($seed | ConvertTo-Json -Depth 6))

# 3. The update as it should go.
Start-Update
Assert-That (Wait-Until { -not (Test-InstallerRunning) }) 'the installer finished by itself'
Assert-That (-not (Test-Path $oldKey)) 'the old version is gone'
Assert-That (Test-Path $newKey) 'the new version is registered'
Assert-That (Test-Path "$folder\DNS Changer.exe") 'the app is in the same folder'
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
Start-Process "$folder\uninstall.exe" -ArgumentList '/S'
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
