# G3 빌드(배포 안 함) — cargo +nightly-2026-05-24 build --release · 테스트 있는 모드는 cargo test 도
# custom_playoffs 는 build.ps1 -Test (게임 SDK 를 .sdk 로 복사 · target\package 로 묶기만 · 게임 폴더 쓰기 없음)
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
    & $cargo $tc build --release 2>&1 | Select-Object -Last 15 | Out-Host
    $b = $LASTEXITCODE
    $t = 'n/a'
    if ($tests -contains $m) {
        "===== TEST $m" | Out-Host
        & $cargo $tc test --release 2>&1 | Select-String -Pattern 'test result|error|FAILED|panicked' | Out-Host
        $t = $LASTEXITCODE
    }
    $res += "$m build=$b test=$t"
    Pop-Location
}
"===== BUILD tfm2_custom_playoffs (build.ps1 -Test)" | Out-Host
$env:PATH = (Join-Path $env:USERPROFILE '.cargo\bin') + ';' + $env:PATH
$env:RUSTUP_TOOLCHAIN = 'nightly-2026-05-24'
& powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $root 'tfm2_custom_playoffs\build.ps1') -Test 2>&1 | Select-Object -Last 25 | Out-Host
$res += "tfm2_custom_playoffs build.ps1=$LASTEXITCODE"
Remove-Item Env:RUSTUP_TOOLCHAIN
"===== RESULT" | Out-Host
$res | Out-Host
