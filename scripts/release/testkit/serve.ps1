# Serves latest.yml and the installer from this folder, to this machine only.
param([int]$Port = 8765)

$ErrorActionPreference = 'Stop'

$listener = New-Object System.Net.HttpListener
$listener.Prefixes.Add("http://localhost:$Port/")
$listener.Start()

"Serving $PSScriptRoot on http://localhost:$Port  (Ctrl+C stops)"

while ($listener.IsListening) {
	$context = $listener.GetContext()
	$name = [Uri]::UnescapeDataString($context.Request.Url.AbsolutePath.TrimStart('/'))
	$response = $context.Response

	try {
		if (($name -eq 'latest.yml' -or $name -like '*.exe') -and $name -notmatch '[\\/]' -and (Test-Path "$PSScriptRoot\$name")) {
			$bytes = [IO.File]::ReadAllBytes("$PSScriptRoot\$name")
			$response.ContentLength64 = $bytes.Length

			if ($context.Request.HttpMethod -ne 'HEAD') {
				$response.OutputStream.Write($bytes, 0, $bytes.Length)
			}
		} else {
			# The updater asks for block maps first and downloads everything without them.
			$response.StatusCode = 404
		}

		$response.Close()
	} catch {
		$response.Abort()
	}

	$line = "$(Get-Date -Format s) $($context.Request.HttpMethod) /$name $($response.StatusCode)"
	$line
	Add-Content "$PSScriptRoot\requests.log" $line
}
