# Points an installed 2.3.14 at the local test server. Changes nothing else.
# A patched app installs whatever that server offers, so use it on a test machine only.
param(
	[string]$Folder = "$env:ProgramFiles\DNS Changer",

	[int]$Port = 8765,

	# Needed on a physical spare machine; virtual machines are recognised.
	[switch]$ThisIsATestMachine
)

$ErrorActionPreference = 'Stop'

$computer = Get-CimInstance Win32_ComputerSystem

if (-not $ThisIsATestMachine -and "$($computer.Manufacturer) $($computer.Model)" -notmatch 'Virtual|VMware|QEMU|KVM|Parallels') {
	throw 'This does not look like a virtual machine. On a spare test machine, add -ThisIsATestMachine.'
}

$asar = "$Folder\resources\app.asar"
$old = '{provider:`github`,owner:`DnsChanger`,repo:`dnsChanger-desktop`}'
$new = "{provider:``generic``,url:``http://localhost:$Port``"
# Same length, so nothing else in the archive moves.
$new = $new.PadRight($old.Length - 1) + '}'

Get-Process -Name 'DNS Changer' -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Seconds 1

# Latin-1 maps every byte to one character and back.
$latin = [Text.Encoding]::GetEncoding(28591)
$text = $latin.GetString([IO.File]::ReadAllBytes($asar))
$at = $text.IndexOf($old, [StringComparison]::Ordinal)

if ($at -lt 0 -or $text.IndexOf($old, $at + 1, [StringComparison]::Ordinal) -ge 0) {
	throw 'This is not an unpatched 2.3.14.'
}

Copy-Item $asar "$asar.original" -Force
[IO.File]::WriteAllBytes($asar, $latin.GetBytes($text.Remove($at, $old.Length).Insert($at, $new)))

"Patched. 2.3.14 now takes updates from http://localhost:$Port"
