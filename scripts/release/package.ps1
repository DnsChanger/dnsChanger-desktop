# Builds the Windows installer and latest.yml into rust/target/release/package. Publishes nothing.
param(
	# offline: needs no internet to install. bootstrapper: small, downloads WebView2 if missing.
	# skip: for checking the build only; never release it.
	[ValidateSet('offline', 'bootstrapper', 'skip')]
	[string]$WebView2 = 'offline',

	# Offer the update to this percentage of 2.3.x users.
	[ValidateRange(0, 100)]
	[int]$Staging = 0
)

$ErrorActionPreference = 'Stop'

$root = (Resolve-Path "$PSScriptRoot\..\..").Path
$release = "$root\rust\target\release"

function Invoke-Checked([scriptblock]$Command) {
	& $Command

	if ($LASTEXITCODE) {
		throw "Command failed with exit code $LASTEXITCODE"
	}
}

Invoke-Checked { cargo build --manifest-path "$root\rust\Cargo.toml" --release -p dnsc-service }

$mode = @{
	offline      = 'offlineInstaller'
	bootstrapper = 'embedBootstrapper'
	skip         = 'skip'
}[$WebView2]

New-Item -ItemType Directory -Force "$release\package" | Out-Null
$override = "$release\package\webview.conf.json"
# `silent` is not allowed with skip; null removes it from the merged configuration.
$silent = if ($WebView2 -eq 'skip') { 'null' } else { 'true' }
Set-Content $override "{`"bundle`":{`"windows`":{`"webviewInstallMode`":{`"type`":`"$mode`",`"silent`":$silent}}}}" -Encoding ascii

Remove-Item "$release\bundle\nsis\*.exe" -ErrorAction SilentlyContinue

Push-Location "$root\rust\crates\app"
Invoke-Checked { npx tauri build --config tauri.bundle.conf.json --config $override }
Pop-Location

$version = (Get-Content "$root\rust\crates\app\tauri.conf.json" -Raw | ConvertFrom-Json).version
$installer = "$release\package\DNS-Changer-win-x64-$version.exe"
Copy-Item "$release\bundle\nsis\*.exe" $installer

$share = if ($Staging) { @("$Staging") } else { @() }
Invoke-Checked { node "$PSScriptRoot\latest-yml.mjs" $installer $version @share }

"{0}  ({1:N1} MB)" -f $installer, ((Get-Item $installer).Length / 1MB)
