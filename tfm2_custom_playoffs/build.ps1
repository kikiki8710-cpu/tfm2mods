param(
    [string] $GameDir,
    [switch] $Test
)

$ErrorActionPreference = 'Stop'
$working = $PSScriptRoot
if (-not $GameDir) {
    $steam = (Get-ItemProperty 'HKCU:\Software\Valve\Steam' -ErrorAction SilentlyContinue).SteamPath
    if (-not $steam) {
        throw 'Pass the Teamfight Manager 2 installation directory with -GameDir.'
    }
    $GameDir = Join-Path $steam 'steamapps\common\Teamfight Manager2'
}
$sdkRoot = Join-Path $GameDir 'mod-sdk-stable'
$sdkVersion = (Get-Content -LiteralPath (Join-Path $sdkRoot 'base_version.txt') -Raw).Trim()
if ($sdkVersion -ne '0.8.0') {
    throw "The native integration requires the 0.8.0 SDK. Found $sdkVersion."
}
$localSdk = Join-Path $working '.sdk'
New-Item -ItemType Directory -Force -Path $localSdk | Out-Null
Copy-Item -LiteralPath (Join-Path $sdkRoot 'mod-api-stable') -Destination $localSdk -Recurse -Force

$cargo = Get-Command cargo -ErrorAction SilentlyContinue
$cargoPath = if ($cargo) { $cargo.Source } else { Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe' }
Push-Location $working
try {
    if ($Test) {
        & $cargoPath test --locked -- --test-threads=1
        if ($LASTEXITCODE -ne 0) { throw 'Playoff tests failed.' }
    }
    & $cargoPath build --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'Playoff build failed.' }
    $package = Join-Path $working 'target\package\tfm2_custom_playoffs'
    New-Item -ItemType Directory -Force -Path $package | Out-Null
    $files = @(
        'target\release\tfm2_custom_playoffs.dll',
        'mod.mod_info',
        'playoffs.example.json',
        'README.md',
        'README_en.md'
    )
    foreach ($file in $files) {
        Copy-Item -LiteralPath (Join-Path $working $file) -Destination $package -Force
    }
    Get-ChildItem -LiteralPath $package | Select-Object Name, Length
} finally {
    Pop-Location
}
