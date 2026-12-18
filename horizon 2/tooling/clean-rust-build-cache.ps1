[CmdletBinding(SupportsShouldProcess)]
param(
    [switch]$Apply,
    [ValidateRange(0, 36500)]
    [int]$OlderThanDays = 0
)

$ErrorActionPreference = 'Stop'
$root = 'C:\Rust\build'
$tag = 'Signature: 8a477f597d28d172789f06886806bc55'

function Test-Linked($Item) {
    return ($Item.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0
}

function Get-CacheStats($Directory) {
    $stack = [Collections.Generic.Stack[IO.DirectoryInfo]]::new()
    $stack.Push($Directory)
    $bytes = 0L
    $newest = $Directory.LastWriteTimeUtc
    while ($stack.Count) {
        $current = $stack.Pop()
        if (Test-Linked $current) { throw "Linked path: $($current.FullName)" }
        foreach ($item in $current.EnumerateFileSystemInfos()) {
            if (Test-Linked $item) { throw "Linked path: $($item.FullName)" }
            if ($item.LastWriteTimeUtc -gt $newest) { $newest = $item.LastWriteTimeUtc }
            if ($item -is [IO.DirectoryInfo]) {
                $stack.Push($item)
            } else {
                $bytes += $item.Length
            }
        }
    }
    return @{ Bytes = $bytes; Newest = $newest }
}

if (-not (Test-Path -LiteralPath $root -PathType Container)) {
    Write-Host "No central cache at $root."
    return
}
foreach ($path in (Split-Path -Path $root -Parent), $root) {
    if (Test-Linked (Get-Item -LiteralPath $path -Force)) { throw "Linked cache location: $path" }
}

if ($Apply -and (Get-Process -Name cargo,cargo-clippy,clippy-driver,rustc -ErrorAction SilentlyContinue)) {
    throw 'A Rust build or check is running. Wait for it to finish before clearing the cache.'
}

$cutoff = [DateTime]::UtcNow.AddDays(-$OlderThanDays)
$eligible = 0L
$removed = 0L

# Cargo shards {workspace-path-hash} into a two-digit directory and a fourteen-digit leaf.
# Never delete top-level folders, project target directories, or cache roots without Cargo's tag.
foreach ($shard in Get-ChildItem -LiteralPath $root -Directory -Force) {
    if ($shard.Name -notmatch '^[a-f0-9]{2}$' -or (Test-Linked $shard)) { continue }
    foreach ($leaf in Get-ChildItem -LiteralPath $shard.FullName -Directory -Force) {
        if ($leaf.Name -notmatch '^[a-f0-9]{14}$' -or (Test-Linked $leaf)) { continue }
        $markerPath = Join-Path $leaf.FullName 'CACHEDIR.TAG'
        $marker = Get-Item -LiteralPath $markerPath -Force -ErrorAction SilentlyContinue
        if (-not $marker -or $marker.PSIsContainer -or (Test-Linked $marker)) { continue }
        $header = @(Get-Content -LiteralPath $markerPath -TotalCount 2)
        if ($header.Count -lt 2 -or $header[0] -cne $tag -or
            $header[1] -cne '# This file is a cache directory tag created by cargo.') { continue }
        try {
            $stats = Get-CacheStats $leaf
        } catch {
            Write-Warning "Skipping $($leaf.FullName): $_"
            continue
        }
        if ($OlderThanDays -gt 0 -and $stats.Newest -gt $cutoff) { continue }
        $eligible += $stats.Bytes
        Write-Host ("{0,8:N1} MiB  {1}" -f ($stats.Bytes / 1MB), $leaf.FullName)
        if ($Apply -and $PSCmdlet.ShouldProcess($leaf.FullName, 'Remove Cargo intermediate cache')) {
            Remove-Item -LiteralPath $leaf.FullName -Recurse -Force
            $removed += $stats.Bytes
        }
    }
}

Write-Host ("{0:N1} MiB eligible; {1:N1} MiB removed." -f ($eligible / 1MB), ($removed / 1MB))
if (-not $Apply) { Write-Host 'Preview only. Use -Apply to remove the listed caches.' }
