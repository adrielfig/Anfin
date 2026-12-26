<#
.SYNOPSIS
  Measures the processor and memory use of Anfin while playing, waiting, paused and with its window open.
.DESCRIPTION
  Counts processor cycles, which is far more precise than the usual CPU time (that one only moves
  in steps of about 16 ms). Close Anfin first, and leave the PC silent. Takes about 2 minutes.
  It does not look for updates meanwhile, because that would fall into one of the states.
.EXAMPLE
  .\scripts\benchmark.ps1 -Music "$HOME\Music"
#>
#Requires -Version 7
param(
    [string]$Exe = "$PSScriptRoot\..\target\release\anfin.exe",
    [Parameter(Mandatory)][string]$Music,
    [int]$Seconds = 12
)
$ErrorActionPreference = 'Stop'

Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices;
public static class Native {
    [DllImport("kernel32.dll")] static extern bool QueryProcessCycleTime(IntPtr process, out ulong cycles);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowW(string cls, string title);
    [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr window, uint msg, IntPtr w, IntPtr l);
    public static ulong Cycles(IntPtr process) { ulong c; QueryProcessCycleTime(process, out c); return c; }
}
'@

if (Get-Process anfin -ErrorAction SilentlyContinue) { throw 'Close Anfin first.' }
$work = New-Item -ItemType Directory -Path (Join-Path $env:TEMP "anfin-bench-$PID")
$cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
$cores = [Environment]::ProcessorCount
$hz = 1e6 * (Get-ItemProperty 'HKLM:\HARDWARE\DESCRIPTION\System\CentralProcessor\0').'~MHz'

# A tone too low and quiet to notice, played by another program to keep Anfin waiting.
$rate = 8000; $count = $rate * 120
$tone = [IO.BinaryWriter]::new([IO.File]::Create("$work\tone.wav"))
$tone.Write([Text.Encoding]::ASCII.GetBytes('RIFF')); $tone.Write([int](36 + $count * 2))
$tone.Write([Text.Encoding]::ASCII.GetBytes('WAVEfmt ')); $tone.Write([int]16)
$tone.Write([int16]1); $tone.Write([int16]1); $tone.Write([int]$rate); $tone.Write([int]($rate * 2))
$tone.Write([int16]2); $tone.Write([int16]16)
$tone.Write([Text.Encoding]::ASCII.GetBytes('data')); $tone.Write([int]($count * 2))
foreach ($i in 0..($count - 1)) { $tone.Write([int16](130 * [Math]::Sin(2 * [Math]::PI * 40 * $i / $rate))) }
$tone.Close()

Set-Content "$work\bench.ini" "folder=$Music`nvolume=20`nshuffle=1`nresume_after_seconds=1`npause_for_microphone=0`npause_for_full_screen=0`nauto_update=0`nignored_apps=AutumnDeck;FxSound;HasteClip;obs64"

function Measure-State([string]$State) {
    $before = [Native]::Cycles($app.Handle); $clock = [Diagnostics.Stopwatch]::StartNew()
    Start-Sleep $Seconds
    $used = ([Native]::Cycles($app.Handle) - $before) / $hz / $clock.Elapsed.TotalSeconds * 100
    $app.Refresh()
    [pscustomobject]@{
        State            = $State
        'CPU, one core'  = '{0:N2}%' -f $used
        'CPU, whole PC'  = '{0:N2}%' -f ($used / $cores)
        'Private memory' = '{0:N1} MB' -f ($app.PrivateMemorySize64 / 1MB)
        'Working set'    = '{0:N1} MB' -f ($app.WorkingSet64 / 1MB)
    }
}

$app = $other = $null
try {
    $app = Start-Process $Exe -ArgumentList '--config', "`"$work\bench.ini`"", '--log', '--background' -PassThru
    Start-Sleep 6
    if (-not (Select-String 'playing from' "$work\bench.log")) { throw 'Anfin is not playing. Is another app making sound?' }
    $rows = @(Measure-State 'Playing')

    $other = Start-Process powershell.exe -WindowStyle Hidden -PassThru -ArgumentList '-NoProfile', '-Command',
        "(New-Object Media.SoundPlayer '$work\tone.wav').PlaySync()"
    Start-Sleep 36 # the song is put away after 30 seconds
    $rows += Measure-State 'Waiting (another app is playing)'

    $window = [Native]::FindWindowW('AnfinWindow', 'Anfin')
    [void][Native]::PostMessageW($window, 0x312, 0, 0) # the shortcut to pause or resume
    Start-Sleep 4
    $rows += Measure-State 'Paused by the user'

    Stop-Process -Id $other.Id
    [void][Native]::PostMessageW($window, 0x312, 0, 0)
    [void][Native]::PostMessageW($window, 0x8000, 0, 0x202) # click on the tray icon
    Start-Sleep 6
    $rows += Measure-State 'Playing, with the window open'
}
finally {
    $window = [Native]::FindWindowW('AnfinWindow', 'Anfin')
    if ($app -and $window -ne 0) { [void][Native]::PostMessageW($window, 0x10, 0, 0); [void]$app.WaitForExit(3000) }
    foreach ($p in $app, $other) { if ($p -and -not $p.HasExited) { Stop-Process -Id $p.Id } }
}
"$($cpu.Name.Trim()), $cores threads, $((Get-CimInstance Win32_OperatingSystem).Caption)"
$rows | Format-Table -AutoSize | Out-String
Get-Content "$work\bench.log" | Where-Object { $_ -notmatch 'song:' }
Remove-Item $work -Recurse
