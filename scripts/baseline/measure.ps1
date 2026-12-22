param(
	[Parameter(Mandatory)][string]$ExePath,
	[int]$Runs = 5,
	[int]$SettleSeconds = 30,
	[switch]$SizeOnly
)

$ErrorActionPreference = 'Stop'

$exe = Get-Item -LiteralPath $ExePath
$bytes = (Get-ChildItem -LiteralPath $exe.DirectoryName -Recurse -File | Measure-Object Length -Sum).Sum

"Version:        $($exe.VersionInfo.ProductVersion)"
"Install folder: {0:N1} MB" -f ($bytes / 1MB)

if ($SizeOnly) {
	return
}

$name = $exe.BaseName

if (Get-Process -Name $name -ErrorAction SilentlyContinue) {
	throw "$name is already running. Quit it (also from the tray) and run again."
}

# The app and everything it started: WebView2 runs under other names.
function Get-ProcessTree([int[]]$roots) {
	$all = Get-CimInstance Win32_Process
	$ids = @($roots)

	do {
		$children = @($all | Where-Object { $ids -contains $_.ParentProcessId -and $ids -notcontains $_.ProcessId })
		$ids += @($children | ForEach-Object ProcessId)
	} while ($children)

	Get-Process -Id $ids -ErrorAction SilentlyContinue
}

$startups = @()
$memory = @()
$counts = @()

for ($run = 1; $run -le $Runs; $run++) {
	$watch = [Diagnostics.Stopwatch]::StartNew()
	Start-Process -FilePath $exe.FullName

	try {
		do {
			Start-Sleep -Milliseconds 50

			if ($watch.Elapsed.TotalSeconds -gt 120) {
				throw 'No window appeared within 120 seconds.'
			}

			$window = Get-Process -Name $name -ErrorAction SilentlyContinue |
				Where-Object { $_.MainWindowHandle -ne 0 }
		} until ($window)

		$startups += $watch.Elapsed.TotalSeconds

		Start-Sleep -Seconds $SettleSeconds

		$processes = @(Get-ProcessTree (Get-Process -Name $name).Id)
		$counts += $processes.Count
		$memory += ($processes | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB
	} finally {
		Get-Process -Name $name -ErrorAction SilentlyContinue | Stop-Process -Force
		Start-Sleep -Seconds 3
	}
}

function Get-Median([double[]]$values) {
	$sorted = @($values | Sort-Object)

	$sorted[[math]::Floor($sorted.Count / 2)]
}

"Processes:      $(Get-Median $counts)"
"Private memory: {0:N0} MB" -f (Get-Median $memory)
"Window shown:   {0:N1} s" -f (Get-Median $startups)
