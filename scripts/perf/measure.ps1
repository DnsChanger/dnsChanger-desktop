# Installs one release and measures it. It installs software, so it only runs on a CI machine.
param(
	[Parameter(Mandatory)]
	[string]$Installer,

	[string[]]$InstallArguments = @('/S'),

	[Parameter(Mandatory)]
	[string]$Label,

	[int]$Runs = 5,

	# Seconds the app is left alone before its memory is read.
	[int]$Settle = 30
)

$ErrorActionPreference = 'Stop'

if ($env:GITHUB_ACTIONS -ne 'true') {
	throw 'This measurement only runs on GitHub Actions.'
}

function Get-Median([double[]]$Values) {
	$sorted = @($Values | Sort-Object)

	$sorted[[int][math]::Floor($sorted.Count / 2)]
}

# The app, everything it started (renderers, WebView2) and its service.
function Get-AppProcess([int]$Root) {
	$all = Get-CimInstance Win32_Process
	$ids = @($Root)

	do {
		$children = @($all | Where-Object { $ids -contains $_.ParentProcessId -and $ids -notcontains $_.ProcessId })
		$ids += $children.ProcessId
	} while ($children)

	$all | Where-Object { $ids -contains $_.ProcessId -or $_.Name -eq 'dnsc-service.exe' }
}

Start-Process $Installer -ArgumentList $InstallArguments -Wait

$exe = Get-ChildItem "$env:ProgramFiles\DNS Changer*\DNS Changer.exe" | Select-Object -First 1

if (-not $exe) {
	throw 'The installed app was not found'
}

# The installer may have started it.
Start-Sleep -Seconds 10
Get-Process -Name 'DNS Changer' -ErrorAction SilentlyContinue | Stop-Process -Force

$installed = (Get-ChildItem $exe.DirectoryName -Recurse -File | Measure-Object Length -Sum).Sum / 1MB
$memory = @()
$startup = @()
$count = @()

foreach ($run in 1..$Runs) {
	Start-Sleep -Seconds 5

	$clock = [Diagnostics.Stopwatch]::StartNew()
	$app = Start-Process $exe.FullName -PassThru

	while ($app.MainWindowHandle -eq 0 -and $clock.Elapsed.TotalSeconds -lt 60) {
		Start-Sleep -Milliseconds 50
		$app.Refresh()
	}

	if ($app.MainWindowHandle -eq 0) {
		throw 'No window appeared'
	}

	$startup += $clock.Elapsed.TotalSeconds
	Start-Sleep -Seconds $Settle

	$processes = @(Get-AppProcess $app.Id)
	$ids = $processes.ProcessId
	$private = Get-CimInstance Win32_PerfRawData_PerfProc_Process |
		Where-Object { $ids -contains $_.IDProcess } |
		Measure-Object WorkingSetPrivate -Sum

	$memory += $private.Sum / 1MB
	$count += $processes.Count

	$processes | Where-Object { $_.Name -ne 'dnsc-service.exe' } | ForEach-Object {
		Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue
	}
}

$report = @(
	"### $Label (median of $Runs starts)"
	''
	'| Measure | Value |'
	'|---|---|'
	('| Installed size | {0:N0} MB |' -f $installed)
	('| Memory after {0} s (private working set) | {1:N0} MB |' -f $Settle, (Get-Median $memory))
	('| Processes | {0:N0} |' -f (Get-Median $count))
	('| Time until the window appears | {0:N2} s |' -f (Get-Median $startup))
)

$report
$report | Add-Content $env:GITHUB_STEP_SUMMARY
