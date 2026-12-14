# SPDX-License-Identifier: MPL-2.0
# Records the storage device behind a benchmark work directory and refuses to
# start when free space is below a floor. Output is one CSV header + one row,
# meant to be saved next to the raw benchmark CSVs.
#
#   pwsh benchmarks/bench-env.ps1 -WorkDir D:/pindb-ab -MinFreeGiB 4 > env.csv
param(
    [Parameter(Mandatory = $true)][string]$WorkDir,
    [double]$MinFreeGiB = 4
)
$ErrorActionPreference = 'Stop'
$full = (Resolve-Path -LiteralPath $WorkDir).Path
$letter = $full.Substring(0, 1)
$volume = Get-Volume -DriveLetter $letter
$partition = Get-Partition -DriveLetter $letter
$disk = Get-Disk -Number $partition.DiskNumber
$physical = Get-PhysicalDisk | Where-Object { $_.DeviceId -eq [string]$disk.Number } | Select-Object -First 1
$freeGiB = [math]::Round($volume.SizeRemaining / 1GB, 2)
$row = [pscustomobject]@{
    timestamp_utc = (Get-Date).ToUniversalTime().ToString('o')
    work_dir      = $full
    drive         = "${letter}:"
    filesystem    = $volume.FileSystem
    model         = $disk.FriendlyName
    bus           = $disk.BusType
    media         = if ($physical) { $physical.MediaType } else { 'unknown' }
    size_gib      = [math]::Round($volume.Size / 1GB, 1)
    free_gib      = $freeGiB
    os            = [System.Environment]::OSVersion.VersionString
    cpu           = (Get-CimInstance Win32_Processor | Select-Object -First 1).Name
}
$row | ConvertTo-Csv -NoTypeInformation
if ($freeGiB -lt $MinFreeGiB) {
    Write-Error "only $freeGiB GiB free on ${letter}: (floor $MinFreeGiB GiB); refusing to benchmark"
    exit 2
}
