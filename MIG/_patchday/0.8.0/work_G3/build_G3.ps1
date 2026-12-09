# 0.8.0 정식 G3 빌드(배포 안 함) — cargo +nightly-2026-05-24 build --release · 테스트 있는 모드는 cargo test 도
$ErrorActionPreference = 'Continue'
$root = 'F:\claude\tfm2mods'
$tc = '+nightly-2026-05-24'
$cargo = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
$mods = @('training_view_plus','facility_view_plus','custom_tier_assignment','banpick_view_plus','tfm2_level_cap','tfm2_champion_exclude','tfm2_champ_pos_lock')
$tests = @('training_view_plus','facility_view_plus','custom_tier_assignment','tfm2_champ_pos_lock')
$res = @()
foreach ($m in $mods) {
    Push-Location (Join-Path $root $m)
    "===== BUILD $m" | Out-Host
    & $cargo $tc build --release 2>&1 | Select-String -Pattern '^(warning: unused|error)|Finished|could not compile' | Out-Host
    $b = $LASTEXITCODE
    $t = 'n/a'
    if ($tests -contains $m) {
        "===== TEST $m" | Out-Host
        & $cargo $tc test --release 2>&1 | Select-String -Pattern 'test result|^error|FAILED|panicked' | Out-Host
        $t = $LASTEXITCODE
    }
    $dll = Join-Path (Join-Path $root $m) ("target\release\" + $m + ".dll")
    if (Test-Path $dll) {
        $fi = Get-Item $dll; $h = (Get-FileHash $dll -Algorithm SHA256).Hash
        $res += "$m build=$b test=$t dll=$($fi.FullName) len=$($fi.Length) mtime=$($fi.LastWriteTime.ToString('yyyy-MM-dd HH:mm:ss')) sha256=$h"
    } else { $res += "$m build=$b test=$t dll=MISSING" }
    Pop-Location
}
"===== RESULT" | Out-Host
$res | Out-Host
