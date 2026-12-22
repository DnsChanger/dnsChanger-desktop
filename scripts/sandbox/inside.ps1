# Runs inside Windows Sandbox, started by run.ps1. It changes DNS, so it refuses to run elsewhere.
if ($env:USERNAME -ne 'WDAGUtilityAccount') {
	throw 'This script only runs inside Windows Sandbox.'
}

$log = 'C:\dnsc\results\results.txt'
$folder = "$env:ProgramFiles\DNS Changer"

function Write-Step([string]$Name, [scriptblock]$Command) {
	$global:LASTEXITCODE = 0
	$output = & $Command 2>&1 | Out-String
	$state = if ($LASTEXITCODE) { 'FAIL' } else { 'ok' }

	"[$state] $Name", $output.Trim() | Tee-Object $log -Append
}

New-Item -ItemType Directory -Force $folder | Out-Null
Copy-Item C:\dnsc\app\*.exe $folder

Write-Step 'DNS round trip' { & "$folder\round_trip.exe" --ignored }
Write-Step 'Install the service' { & "$folder\dnsc-service.exe" install }
Start-Sleep -Seconds 3
Write-Step 'DNS round trip through the service' { & "$folder\service_round_trip.exe" --ignored }

$client = 'Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'

if (-not (Test-Path "HKLM:\SOFTWARE\WOW6432Node\$client")) {
	$env:WEBVIEW2_BROWSER_EXECUTABLE_FOLDER = 'C:\dnsc\webview2'
}

Start-Process "$folder\dnsc-app.exe"
'Finished. The app is open for manual testing; closing the Sandbox discards everything.' | Tee-Object $log -Append
