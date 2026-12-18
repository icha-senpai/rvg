param([string]$WasmBindgen = "wasm-bindgen")

$ErrorActionPreference = "Stop"
Push-Location -LiteralPath $PSScriptRoot
try {
    $version = & $WasmBindgen --version
    if ($LASTEXITCODE -ne 0 -or $version -ne "wasm-bindgen 0.2.130") {
        throw "Install wasm-bindgen-cli 0.2.130 or pass its executable with -WasmBindgen."
    }
    $metadata = cargo metadata --locked --format-version 1 --no-deps
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    $target = ($metadata | ConvertFrom-Json).target_directory
    $module = Join-Path $target 'wasm32-unknown-unknown/release/horizon_gpui_operations.wasm'
    cargo build --locked --release --lib --target wasm32-unknown-unknown
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    New-Item -Force -ItemType Directory build | Out-Null
    & $WasmBindgen --target web --no-typescript --out-dir build $module
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    Copy-Item index.html,Inter-LICENSE.txt build
} finally {
    Pop-Location
}
