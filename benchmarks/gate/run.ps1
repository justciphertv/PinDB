# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 Hive Foundry LLC
#
# Windows twin of benchmarks/gate/run.sh: every matched PinDB/SQLite pair of the release gate
# (docs/COMPETITIVE_PERFORMANCE_REQUIREMENTS.md) in alternating order, then one scoreboard.
#
#   $env:SQLITE_AMALGAMATION = 'D:\sqlite-amalgamation-3550000'
#   $env:PINBENCH_WORK_DIR   = 'C:\pindb-gate-scratch'   # on the measured device
#   pwsh -NoProfile -File benchmarks/gate/run.ps1 -Out D:\pindb-build\gate-run -Rounds 4
#
# Needs: the pinned Rust toolchain, MinGW-w64 gcc on PATH, Python 3 (python or py), and the
# SQLite amalgamation (sqlite3.c and sqlite3.h). The gate's target is SQLite 3.55.0, and any other
# version is reported Provisional. Honors CARGO_TARGET_DIR (AGENTS.md puts it on D:).
#
# PINBENCH_WORK_DIR names an existing directory on the measured device; the run uses and then
# removes only a new gate-* subdirectory inside it.
# Parameters and environment, as run.sh: -Rounds (default 4); GATE_ROWS (default
# "100000 1000000"); GATE_THREADS (default 1,4,8,16); GATE_PINDB_FORMATS (default
# "--key-format 2 --row-format 3 --leaf-format 2 --wal 2"); GATE_QUICK=1 for tiny counts that only check the
# script. -MinFreeGiB is the free-space floor checked by bench-env.ps1 before anything runs.
#
# Memory: Windows has no per-cell high-water mark, so this script samples each concbench
# process's peak working set every 50 ms and appends it to that CSV as
# "# process_peak_rss_kib=N". It covers the whole process, fixture load included, for both engines.
param(
    [Parameter(Mandatory = $true)][string]$Out,
    [int]$Rounds = 4,
    [double]$MinFreeGiB = 4
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version 3

# Native tools write progress to stderr. Windows PowerShell 5.1 turns redirected stderr into
# errors, which 'Stop' would make fatal, so native calls run under 'Continue' and are judged
# by their exit code alone.
function Invoke-Native([scriptblock]$Block) {
    $saved = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try { & $Block } finally { $ErrorActionPreference = $saved }
}

$repo = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
New-Item -ItemType Directory -Force -Path $Out | Out-Null
$Out = (Resolve-Path $Out).Path
if (Get-ChildItem -Force -LiteralPath $Out) { throw "$Out is not empty" }
# The run works in a new subdirectory of PINBENCH_WORK_DIR (default <Out>\scratch) and removes
# only that subdirectory at the end, never the directory it was given.
$workRoot = if ($env:PINBENCH_WORK_DIR) { $env:PINBENCH_WORK_DIR } else { Join-Path $Out 'scratch' }
New-Item -ItemType Directory -Force -Path $workRoot, (Join-Path $Out 'bin') | Out-Null
$workRoot = (Resolve-Path $workRoot).Path
$workDir = Join-Path $workRoot ("gate-{0}-{1}" -f (Get-Date -Format 'yyyyMMdd-HHmmss'), $PID)
New-Item -ItemType Directory -Path $workDir | Out-Null
$env:PINBENCH_WORK_DIR = $workDir
$amalgamation = $env:SQLITE_AMALGAMATION
if (-not $amalgamation -or -not (Test-Path (Join-Path $amalgamation 'sqlite3.c'))) {
    throw 'set SQLITE_AMALGAMATION to a directory holding sqlite3.c and sqlite3.h (SQLite 3.55.0 for the gate)'
}

$rowsList = if ($env:GATE_ROWS) { $env:GATE_ROWS -split '\s+' } else { @('100000', '1000000') }
$threads = if ($env:GATE_THREADS) { $env:GATE_THREADS } else { '1,4,8,16' }
$formats = if ($env:GATE_PINDB_FORMATS) { $env:GATE_PINDB_FORMATS -split '\s+' } else { @('--key-format', '2', '--row-format', '3', '--leaf-format', '2', '--wal', '2') }
$quick = $env:GATE_QUICK -eq '1'
if ($quick) {
    $idxFlags = '--ops 300 --trials 1 --update-ops 30 --insert-batches 4 --cache-mib 16' -split ' '
    $sqlFlags = '--ops 300 --trials 1 --update-ops 30 --cache-mib 16' -split ' '
    $concFlags = '--read-ops 2000 --update-ops 40 --startup-trials 3' -split ' '
} else {
    $idxFlags = '--ops 3000 --trials 3 --update-ops 300 --insert-batches 20 --cache-mib 16' -split ' '
    $sqlFlags = '--ops 3000 --trials 3 --update-ops 300 --cache-mib 16' -split ' '
    $concFlags = '--read-ops 20000 --update-ops 200 --startup-trials 9' -split ' '
}

# The machine record: bench-env.ps1's CSV (it refuses to start below the free-space floor),
# plus env.txt in the keys summary.py reads.
& (Join-Path $repo 'benchmarks\bench-env.ps1') -WorkDir $env:PINBENCH_WORK_DIR -MinFreeGiB $MinFreeGiB |
    Set-Content -Encoding utf8 (Join-Path $Out 'env.csv')
if ($LASTEXITCODE -and $LASTEXITCODE -ne 0) { throw "bench-env.ps1 failed ($LASTEXITCODE)" }
$device = Import-Csv (Join-Path $Out 'env.csv') | Select-Object -First 1
$volume = Get-Volume -DriveLetter ((Resolve-Path $env:PINBENCH_WORK_DIR).Path.Substring(0, 1))
$freePct = [math]::Floor(100 * $volume.SizeRemaining / $volume.Size)
$commit = (Invoke-Native { git -C $repo rev-parse --short HEAD }).Trim()
Invoke-Native { git -C $repo diff --quiet }
if ($LASTEXITCODE -ne 0) { $commit += '-dirty' }
$memKib = [math]::Round((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory / 1KB)
@(
    "date_utc=$((Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ'))"
    "commit=$commit"
    "uname=$([System.Environment]::OSVersion.VersionString)"
    "cpu=$($device.cpu)"
    "cpus_online=$([System.Environment]::ProcessorCount)"
    "mem_kib=$memKib"
    "work_dir=$env:PINBENCH_WORK_DIR"
    "work_fs=$($device.filesystem) on $($device.drive)"
    "work_free_pct=$freePct"
    "device=$($device.drive) model=$($device.model) bus=$($device.bus) media=$($device.media)"
    "write_cache=see Device Manager write-caching policy"
    "rustc=$((Invoke-Native { rustc --version }).Trim())"
    "gcc=$((Invoke-Native { gcc --version } | Select-Object -First 1).Trim())"
    "sqlite_source=$amalgamation"
    "rounds=$Rounds"
    "idx_rows=$($rowsList -join ' ')"
    "threads=$threads"
    "quick=$(if ($quick) { 1 } else { 0 })"
    "pindb_formats=$($formats -join ' ')"
) | Set-Content -Encoding utf8 (Join-Path $Out 'env.txt')

# Builds.
$buildLog = Join-Path $Out 'build.log'
Push-Location $repo
try {
    Invoke-Native { cargo build --locked --profile latency -p pinsql --example idxbench --example sqlbench --example concbench *> $buildLog }
    if ($LASTEXITCODE -ne 0) { Get-Content $buildLog -Tail 20; throw 'cargo build failed' }
} finally { Pop-Location }
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $repo 'target' }
foreach ($b in 'idxbench', 'sqlbench', 'concbench') {
    Copy-Item (Join-Path $target "latency\examples\$b.exe") (Join-Path $Out "bin\pindb-$b.exe")
    $source = Join-Path $repo "benchmarks\sqlite-$b.c"
    $exe = Join-Path $Out "bin\sqlite-$b.exe"
    Invoke-Native {
        gcc -O2 -std=c17 -Wall -Wextra -Werror -DPINBENCH_SQLITE_AMALGAMATION "-I$amalgamation" $source `
            (Join-Path $amalgamation 'sqlite3.c') -o $exe *>> $buildLog
    }
    if ($LASTEXITCODE -ne 0) { Get-Content $buildLog -Tail 20; throw "gcc failed for $b" }
}

function Invoke-Pair([string]$Engine, [string]$Bench, [string]$Label, [int]$Round, [string[]]$Arguments, [switch]$Peak) {
    $csv = Join-Path $Out "$Engine-$Label-r$Round.csv"
    $log = Join-Path $Out "$Engine-$Label-r$Round.log"
    $exe = Join-Path $Out "bin\$Engine-$Bench.exe"
    $process = Start-Process -FilePath $exe -ArgumentList $Arguments -NoNewWindow -PassThru `
        -RedirectStandardOutput $csv -RedirectStandardError $log
    $null = $process.Handle # keeps the exit code readable after exit
    $peakBytes = 0
    while (-not $process.HasExited) {
        try {
            $process.Refresh()
            if ($process.PeakWorkingSet64 -gt $peakBytes) { $peakBytes = $process.PeakWorkingSet64 }
        } catch [System.InvalidOperationException] { }
        Start-Sleep -Milliseconds 50
    }
    $process.WaitForExit()
    if ($process.ExitCode -ne 0) {
        Get-Content $log -Tail 5
        throw "FAIL $Engine $Label round $Round (exit $($process.ExitCode))"
    }
    if ($Peak) { Add-Content -LiteralPath $csv -Value "# process_peak_rss_kib=$([math]::Round($peakBytes / 1KB))" }
}

$started = Get-Date
for ($round = 1; $round -le $Rounds; $round++) {
    $order = if ($round % 2 -eq 1) { 'pindb', 'sqlite' } else { 'sqlite', 'pindb' }
    foreach ($engine in $order) {
        foreach ($rows in $rowsList) {
            $flags = @('--rows', $rows) + $idxFlags
            if ($engine -eq 'pindb') { $flags += $formats } else { $flags += @('--checkpoint-frames', '8168') }
            Invoke-Pair $engine 'idxbench' "idx-$rows" $round $flags
        }
        Invoke-Pair $engine 'sqlbench' 'sql' $round (@('--rows', '100000') + $sqlFlags)
        $flags = @('--rows', '100000', '--threads', $threads, '--cache-mib', '16') + $concFlags
        if ($engine -eq 'pindb') { $flags += $formats } else { $flags += @('--checkpoint-frames', '8168') }
        Invoke-Pair $engine 'concbench' 'conc' $round $flags -Peak
    }
    Write-Output "round $round done after $([math]::Round(((Get-Date) - $started).TotalSeconds)) s"
}
Remove-Item -LiteralPath $workDir -Recurse -Force

if (Get-Command python -ErrorAction SilentlyContinue) { $py = 'python'; $pyArgs = @() } else { $py = 'py'; $pyArgs = @('-3') }
$scoreboard = Join-Path $Out 'scoreboard.md'
Invoke-Native { & $py @pyArgs (Join-Path $repo 'benchmarks\gate\summary.py') $Out $scoreboard }
if ($LASTEXITCODE -ne 0) { throw 'summary.py failed' }
Write-Output "wrote $scoreboard"
