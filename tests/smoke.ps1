# Installs, updates and removes a built copy the way a user or winget would, and checks that
# nothing is left behind. CI runs it on a clean machine before a release is published.
# Locally: build with HUSHWATT_APP=HushWattTest and pass -App HushWattTest.
param([Parameter(Mandatory)][string]$Exe, [string]$App = 'HushWatt')
$ErrorActionPreference = 'Stop'
$Exe = (Resolve-Path $Exe).Path
$dir = "$env:LOCALAPPDATA\Programs\$App"; $file = "$dir\hushwatt.exe"
$link = "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\$App.lnk"
$entry = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\$App"
$setting = '75b0ae3f-bce0-45a7-8c89-c9611c25e100'

function Check($what, $ok) { if ($ok) { "ok    $what" } else { throw "FAILED: $what" } }
function Run($path, $arguments) {
    $p = Start-Process $path -ArgumentList $arguments -PassThru; $null = $p.Handle
    if (-not $p.WaitForExit(20000)) { $p.Kill(); throw "FAILED: $arguments did not finish" }
    $p.ExitCode
}
function Copies { @(Get-Process hushwatt -ErrorAction SilentlyContinue | Where-Object Path -eq $file) }
function Limits { (powercfg /qh SCHEME_CURRENT SUB_PROCESSOR $setting | Select-String '0x[0-9a-f]{8}').Line -join '|' }
function Wait-For($test) { foreach ($i in 1..40) { if (& $test) { return $true }; Start-Sleep -Milliseconds 250 }; $false }

$bytes = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($Exe))
Check 'needs no Visual C++ runtime' ($bytes -notmatch '(?i)vcruntime\d+|api-ms-win-crt')
Check "is not installed yet" (-not (Test-Path $file))

# Asked of Windows itself, so a broken check in the program can't pass as an old Windows.
Add-Type -Namespace Smoke -Name Native -MemberDefinition @'
[DllImport("kernel32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr LoadLibraryW(string n);
[DllImport("kernel32.dll", CharSet = CharSet.Ansi)] public static extern IntPtr GetProcAddress(IntPtr m, string n);
'@
$dll = [Smoke.Native]::LoadLibraryW('powrprof.dll')
$supported = [Smoke.Native]::GetProcAddress($dll, 'PowerSetUserConfiguredDCPowerMode') -ne [IntPtr]::Zero

$limits = Limits
Check 'the speed limit setting can be read' ($limits.Length -gt 0)
$code = Run $Exe '--install --silent'
if (-not $supported) {
    Check 'refuses an unsupported Windows' ($code -eq 2 -and -not (Test-Path $file))
    '::warning::This Windows has no separate power modes, so install, update and removal were not tested.'
    exit 0
}
Check 'silent install' ($code -eq 0 -and (Test-Path $file) -and (Test-Path $link))
Check 'entry in Installed apps' ((Get-ItemProperty $entry).QuietUninstallString -like "*$App*--uninstall --silent")
Check 'silent install starts nothing' ((Copies).Count -eq 0)

# A limit left behind by a crash. Only on CI, because this changes the power plan.
$crash = $env:CI -and $App -eq 'HushWatt'
if ($crash) {
    $plan = [regex]::Match((powercfg /getactivescheme), '[0-9a-f-]{36}').Value
    $ac = [Convert]::ToInt32(@([regex]::Matches($limits, '0x[0-9a-f]{8}'))[-2].Value, 16)
    powercfg /setacvalueindex $plan SUB_PROCESSOR $setting 3000; powercfg /setactive $plan
    New-Item -ItemType Directory -Force "$env:LOCALAPPDATA\$App" | Out-Null
    [IO.File]::WriteAllText("$env:LOCALAPPDATA\$App\restore.txt", "$($plan -replace '-') ac $ac 3000`n")
    Check 'the plan is limited now' ((Limits) -ne $limits)
}
Start-Process $file '--startup'
Check 'starts' (Wait-For { (Copies).Count -eq 1 })
Start-Sleep 2
$first = (Copies).Id
Check 'keeps running' ($null -ne $first)
if ($crash) { Check 'the original limit is back after a crash' (Wait-For { (Limits) -eq $limits }) }
Check 'silent update' ((Run $Exe '--install --silent') -eq 0)
$admin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole('Administrators')
if ($admin) { Start-Sleep 2; Check 'elevated update starts nothing' ((Copies).Count -eq 0) }
else { Check 'update restarts the running copy' (Wait-For { $c = Copies; $c.Count -eq 1 -and $c.Id -ne $first }) }
Check 'no leftover update file' (-not (Test-Path "$dir\hushwatt.new"))

Check 'silent uninstall' ((Run $file '--uninstall --silent') -eq 0)
Check 'program is gone' (Wait-For { -not (Test-Path $dir) -and (Copies).Count -eq 0 })
Check 'entry, link and settings are gone' (Wait-For { -not (Test-Path $entry) -and -not (Test-Path $link) -and -not (Test-Path "$env:LOCALAPPDATA\$App") })
Check 'power plan is unchanged' ((Limits) -eq $limits)
