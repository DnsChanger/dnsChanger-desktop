# Tries the real app, service and DNS changes inside Windows Sandbox. This computer is not changed.
param(
	[switch]$StageOnly
)

$ErrorActionPreference = 'Stop'

$root = (Resolve-Path "$PSScriptRoot\..\..").Path
$target = "$root\rust\target\sandbox"
$stage = "$target\stage"
$results = "$target\results"

function Invoke-Checked([scriptblock]$Command) {
	& $Command

	if ($LASTEXITCODE) {
		throw "Command failed with exit code $LASTEXITCODE"
	}
}

# The Sandbox has no Visual C++ runtime, so it is linked into the programs.
$env:RUSTFLAGS = '-C target-feature=+crt-static'

Push-Location "$root\rust\crates\app"
Invoke-Checked { npx tauri build -- --target-dir $target }
Pop-Location

Invoke-Checked { cargo build --manifest-path "$root\rust\Cargo.toml" --release -p dnsc-service --target-dir $target }

$messages = cargo test --manifest-path "$root\rust\Cargo.toml" --release --no-run -p dnsc-infrastructure `
	--test round_trip --test service_round_trip --target-dir $target --message-format=json

if ($LASTEXITCODE) {
	throw 'The DNS tests did not build.'
}

New-Item -ItemType Directory -Force $stage, $results | Out-Null
Remove-Item "$stage\*", "$results\*" -Recurse -Force

Copy-Item "$target\release\dnsc-app.exe", "$target\release\dnsc-service.exe", "$PSScriptRoot\inside.ps1" $stage

$tests = $messages | ForEach-Object { $_ | ConvertFrom-Json } |
	Where-Object { $_.reason -eq 'compiler-artifact' -and $_.executable -and $_.target.kind -contains 'test' }

foreach ($test in $tests) {
	Copy-Item $test.executable "$stage\$($test.target.name).exe"
}

# The Sandbox may lack WebView2; lend it the copy installed here, so nothing is downloaded.
$client = 'Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
$version = (Get-ItemProperty "HKLM:\SOFTWARE\WOW6432Node\$client").pv
$webview = "${env:ProgramFiles(x86)}\Microsoft\EdgeWebView\Application\$version"

function Get-Mapping([string]$HostFolder, [string]$SandboxFolder, [bool]$ReadOnly) {
	@"
		<MappedFolder>
			<HostFolder>$([Security.SecurityElement]::Escape($HostFolder))</HostFolder>
			<SandboxFolder>$SandboxFolder</SandboxFolder>
			<ReadOnly>$($ReadOnly.ToString().ToLower())</ReadOnly>
		</MappedFolder>
"@
}

$configuration = @"
<Configuration>
	<MappedFolders>
$(Get-Mapping $stage 'C:\dnsc\app' $true)
$(Get-Mapping $webview 'C:\dnsc\webview2' $true)
$(Get-Mapping $results 'C:\dnsc\results' $false)
	</MappedFolders>
	<LogonCommand>
		<Command>cmd /c start powershell -NoExit -ExecutionPolicy Bypass -File C:\dnsc\app\inside.ps1</Command>
	</LogonCommand>
</Configuration>
"@

$file = "$target\dnsc.wsb"
Set-Content $file $configuration -Encoding utf8

"Staged in $stage"

if ($StageOnly) {
	return
}

if (-not (Test-Path "$env:SystemRoot\System32\WindowsSandbox.exe")) {
	Write-Warning 'Windows Sandbox is not enabled. In PowerShell as administrator, run the line below, restart, then run this script again.'
	'Enable-WindowsOptionalFeature -Online -FeatureName Containers-DisposableClientVM -All'
	exit 1
}

Start-Process $file
"Results will appear in $results\results.txt"
