#Requires -Version 7.0
param(
    [Parameter(Mandatory)]
    [string]$CrabTimeRoot,
    [switch]$Check
)

$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath $CrabTimeRoot).Path
$files = @(
    'studio/Cargo.toml', 'studio/src/lib.rs', 'studio/src/buffer.rs',
    'studio/src/field.rs', 'studio/src/flow.rs',
    'domain/Cargo.toml', 'domain/src/lib.rs', 'domain/src/blog.rs'
)

foreach ($file in $files) {
    $source = Join-Path $root "crates/$file"
    $destination = Join-Path $PSScriptRoot "vendor/crabtime/$file"
    if (!(Test-Path -LiteralPath $source -PathType Leaf)) {
        throw "Missing CrabTime source: $source"
    }
    if ($Check) {
        # Git may check the two repos out with different line endings.
        if (!(Test-Path -LiteralPath $destination) -or
            ([IO.File]::ReadAllText($source) -replace "`r`n","`n") -cne
            ([IO.File]::ReadAllText($destination) -replace "`r`n","`n")) {
            throw "Studio snapshot is out of date: $file"
        }
    } else {
        $null = New-Item -ItemType Directory -Force (Split-Path -Parent $destination)
        Copy-Item -LiteralPath $source -Destination $destination
    }
}
