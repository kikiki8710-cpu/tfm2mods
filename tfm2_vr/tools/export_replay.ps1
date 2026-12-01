param(
    [Parameter(Mandatory=$true)][string]$Save,
    [int]$Key = 0,
    [string]$GameExe = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\TeamfightManager2.exe'
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location -LiteralPath $root
New-Item -ItemType Directory -Force -Path '_tmp\logs','_cache\replay' | Out-Null
if (-not (Test-Path -LiteralPath $Save -PathType Leaf)) { throw '세이브 파일이 없습니다.' }
$expected = '629609B59BA96A918FBAD40BA7BC5694A31A28F8E9FCCF3EC3E7156DF4CFD846'
if ((Get-FileHash -LiteralPath $GameExe -Algorithm SHA256).Hash -ne $expected) { throw '게임 0.7.3 정본 SHA256이 아닙니다. 재생기를 실행하지 않습니다.' }
$env:TEMP = Join-Path $root '_tmp'
$env:TMP = $env:TEMP
$env:CARGO_TARGET_DIR = Join-Path $root 'host\target'
$cargo = Get-Command cargo -ErrorAction SilentlyContinue
$cargoExe = if ($cargo) { $cargo.Source } else { Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe' }
& $cargoExe build --release --offline --manifest-path host/Cargo.toml
if ($LASTEXITCODE -ne 0) { throw '독립 재생기 빌드가 실패했습니다.' }
$env:LAB_SIM_N = '1'
$env:LAB_KEYS = [string]$Key
$env:LAB_REPEAT = '1'
$env:VR_EXPORT = Join-Path $root '_cache\replay\match.ndjson'
& '.\host\target\release\battle_lab_host.exe' $Save $GameExe 2>&1 | Tee-Object -FilePath '_tmp\logs\export_latest.txt'
if ($LASTEXITCODE -ne 0) { throw '독립 재생기 실행이 실패했습니다.' }
node tools/pack_replay.cjs
if ($LASTEXITCODE -ne 0) { throw '재생 데이터 검증과 묶기가 실패했습니다.' }
Write-Output '로컬 재생 데이터가 준비되었습니다.'
