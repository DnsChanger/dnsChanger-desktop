# Puts the test kit together in rust/target/testkit.
param(
	# Use the installer that is already built.
	[switch]$NoBuild
)

$ErrorActionPreference = 'Stop'

$root = (Resolve-Path "$PSScriptRoot\..\..\..").Path
$package = "$root\rust\target\release\package"
$kit = "$root\rust\target\testkit"

if (-not $NoBuild) {
	& "$PSScriptRoot\..\package.ps1"
}

New-Item -ItemType Directory -Force $kit | Out-Null
Remove-Item "$kit\*" -Recurse -Force
Copy-Item "$package\*.exe", "$package\latest.yml" $kit
Copy-Item "$PSScriptRoot\patch-old.ps1", "$PSScriptRoot\serve.ps1", "$PSScriptRoot\README.md" $kit

"Test kit: $kit"
