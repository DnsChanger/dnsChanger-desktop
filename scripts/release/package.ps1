# Builds the Windows installers and latest.yml into rust/target/release/package. Publishes nothing.
#
# The small installer is what updates use: it downloads WebView2 if the machine has none.
param(
	# Also build the installer that carries WebView2, for people who download it by hand.
	[switch]$Offline,

	# Offer the update to this percentage of users.
	[ValidateRange(0, 100)]
	[int]$Staging = 0
)

$ErrorActionPreference = 'Stop'

$root = (Resolve-Path "$PSScriptRoot\..\..").Path
$release = "$root\rust\target\release"
$package = "$release\package"

function Invoke-Checked([scriptblock]$Command) {
	& $Command

	if ($LASTEXITCODE) {
		throw "Command failed with exit code $LASTEXITCODE"
	}
}

function Build-Installer([string]$Mode, [string]$Name) {
	$override = "$package\webview.conf.json"
	Set-Content $override "{`"bundle`":{`"windows`":{`"webviewInstallMode`":{`"type`":`"$Mode`",`"silent`":true}}}}" -Encoding ascii

	Remove-Item "$release\bundle\nsis\*.exe" -ErrorAction SilentlyContinue

	Push-Location "$root\rust\crates\app"
	Invoke-Checked { npx tauri build --config tauri.bundle.conf.json --config $override | Out-Host }
	Pop-Location

	Copy-Item "$release\bundle\nsis\*.exe" "$package\$Name"

	"{0}  ({1:N1} MB)" -f "$package\$Name", ((Get-Item "$package\$Name").Length / 1MB) | Out-Host
}

New-Item -ItemType Directory -Force $package | Out-Null
Remove-Item "$package\*" -Recurse -Force

Invoke-Checked { cargo build --manifest-path "$root\rust\Cargo.toml" --release -p dnsc-service }

$version = (Get-Content "$root\rust\crates\app\tauri.conf.json" -Raw | ConvertFrom-Json).version
$name = "DNS-Changer-win-x64-$version"

Build-Installer 'embedBootstrapper' "$name.exe"

$share = if ($Staging) { @("$Staging") } else { @() }
Invoke-Checked { node "$PSScriptRoot\latest-yml.mjs" "$package\$name.exe" $version @share }

if ($Offline) {
	Build-Installer 'offlineInstaller' "$name-offline.exe"
}
