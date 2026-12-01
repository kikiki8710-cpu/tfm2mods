$ErrorActionPreference='Stop'
$root=Split-Path -Parent $PSScriptRoot
$env:TEMP=Join-Path $root '_tmp'
$env:TMP=$env:TEMP
$env:CARGO_TARGET_DIR=Join-Path $PSScriptRoot 'target'
$cargo=Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
if (-not (Test-Path -LiteralPath $cargo)) { throw 'cargo.exe not found' }
& $cargo build --release --locked --manifest-path (Join-Path $PSScriptRoot 'Cargo.toml')
if ($LASTEXITCODE -ne 0) { throw 'Native cube build failed' }
