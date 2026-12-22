# The real 2.3.14 updates itself with the test kit: it checks, downloads, quits and installs.
# Runs after test-upgrade.ps1, on the same throwaway CI machine.
param([string]$OldVersion = '2.3.14')

$ErrorActionPreference = 'Stop'

if ($env:GITHUB_ACTIONS -ne 'true') {
	throw 'This test only runs on GitHub Actions.'
}

$root = (Resolve-Path "$PSScriptRoot\..\..").Path
$kit = "$root\rust\target\testkit"
$uninstall = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall'
$oldKey = "$uninstall\0f856e24-5312-559d-97ca-d22d1dafbda4"
$newKey = "$uninstall\DNS Changer"
$folder = "$env:ProgramFiles\DNS Changer"
$oldData = "$env:APPDATA\dnschanger\dnsChangerStore_1.9.0.json"

function Assert-That([bool]$Condition, [string]$Message) {
	if (-not $Condition) {
		Get-Content "$kit\requests.log", "$env:APPDATA\dnschanger\logs\main.log" -Tail 40 -ErrorAction SilentlyContinue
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

# Clear away what the upgrade test installed.
$installed = (Get-ItemProperty $newKey).UninstallString.Trim('"')
Start-Process $installed -ArgumentList '/S' -Wait
Assert-That (Wait-Until { -not (Test-Path $newKey) } 120) 'the machine is clean again'
Remove-Item "$env:APPDATA\com.dnschanger.desktop" -Recurse -Force -ErrorAction SilentlyContinue

Start-Process "$env:RUNNER_TEMP\DNS-Changer-prelease-win-x64-$OldVersion.exe" -ArgumentList '/S', '/allusers' -Wait
Assert-That (Test-Path $oldKey) "$OldVersion installed"

$seed = Get-Content "$root\rust\crates\infrastructure\tests\fixtures\typical.json" -Raw | ConvertFrom-Json
$seed.settings.autoUpdate = $true
$seed.settings.network_interface = 'Auto'
$seed.PSObject.Properties.Remove('defaultServer')
[IO.File]::WriteAllText($oldData, ($seed | ConvertTo-Json -Depth 6))

& "$kit\patch-old.ps1"

$server = Start-Process powershell -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "`"$kit\serve.ps1`"" -PassThru

try {
	# 2.3.14 asks two seconds after it starts, which the server's own start can outlast.
	$listening = Wait-Until { [bool](Get-NetTCPConnection -LocalPort 8765 -State Listen -ErrorAction SilentlyContinue) } 60
	Assert-That $listening 'the test server is listening'

	Start-Process "$folder\DNS Changer.exe"

	Assert-That (Wait-Until { Test-Path $newKey } 600) '2.3.14 downloaded and started the installer'
	Assert-That (Wait-Until { -not (Test-Path $oldKey) }) 'the old version is gone'
	Assert-That (Wait-Until { (Get-Service DnsChangerService -ErrorAction SilentlyContinue).Status -eq 'Running' } 120) 'the service is running'
	Assert-That (Wait-Until { (Get-Process -Name 'DNS Changer' -ErrorAction SilentlyContinue).Path -like '*DNS Changer 3*' } 120) '3.0.0 was opened'
	Assert-That ([bool](Select-String -Path "$kit\requests.log" -Pattern 'GET /latest.yml 200')) 'the release file came from the test server'
	Assert-That ([bool](Select-String -Path "$kit\requests.log" -Pattern 'GET /DNS-Changer-win-x64-.*\.exe 200')) 'the installer came from the test server'
} finally {
	Stop-Process -Id $server.Id -Force -ErrorAction SilentlyContinue
}
