param(
    [string] $GameDir,
    [switch] $Test,
    # Build for another game version: path to that version's mod-api-stable folder (0.7.4 = F:\claude\tfm2-sub-mods\mod-api-stable)
    [string] $SdkApi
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
if ($SdkApi) {
    $sdkApiDir = $SdkApi
} else {
    $sdkRoot = Join-Path $GameDir 'mod-sdk-stable'
    $sdkVersion = (Get-Content -LiteralPath (Join-Path $sdkRoot 'base_version.txt') -Raw).Trim()
    if ($sdkVersion -notin @('0.7.4', '0.8.0')) {
        throw "The native integration supports the 0.7.4 and 0.8.0 SDKs. Found $sdkVersion."
    }
    $sdkApiDir = Join-Path $sdkRoot 'mod-api-stable'
}
$localSdk = Join-Path $working '.sdk'
New-Item -ItemType Directory -Force -Path $localSdk | Out-Null
# Mirror so files from a previously used SDK version do not linger (/SJ /SL: never follow links).
robocopy $sdkApiDir (Join-Path $localSdk 'mod-api-stable') /MIR /SJ /SL /NFL /NDL /NJH /NJS /NP | Out-Null
if ($LASTEXITCODE -ge 8) { throw "Copying the SDK failed (robocopy $LASTEXITCODE)." }

$cargo = Get-Command cargo -ErrorAction SilentlyContinue
$cargoPath = if ($cargo) { $cargo.Source } else { Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe' }
Push-Location $working
try {
    # The mirrored SDK keeps its original timestamps, so cargo would not notice a switch between SDK versions.
    $ErrorActionPreference = 'Continue'
    & $cargoPath clean -p mod-api-stable --release 2>&1 | Out-Null
    & $cargoPath clean -p mod-api-stable 2>&1 | Out-Null
    $ErrorActionPreference = 'Stop'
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
