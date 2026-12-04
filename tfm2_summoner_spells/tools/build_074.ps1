# 게임 0.7.4 판 소환사 주문 빌드 (2026-12-04)
# 0.7.4 판 소스 = 0.8.0b 재핀 커밋 9391b48 의 바로 앞 트리(9391b48~1) + 0.8.0 판에서 한 「화면 노드 덤프 끔」(065105d dump.rs)
# 작업 폴더의 소스는 0.8.0b 용(RVA·오프셋이 0.8.0)이라 0.7.4 판은 이 스크립트로만 만든다.
#   -Version  mod_info 에 넣을 버전 (deps 는 옛 트리 그대로 >=0.7.4, <0.7.5)
# 산출물: tfm2_summoner_spells\_tmp\v074\tfm2_summoner_spells\target\release\tfm2_summoner_spells.dll (게임 폴더엔 배포하지 않는다)
param([string]$Version = "0.2.2", [string]$Date = (Get-Date -Format "yyyy-MM-dd"))
$ErrorActionPreference = "Stop"
$root = "F:\claude\tfm2mods"
$base = "9391b48~1"
$stage = Join-Path $root "tfm2_summoner_spells\_tmp\v074"
if (Test-Path $stage) {
    & powershell -NoProfile -ExecutionPolicy Bypass -File F:\claude\_tools\storage\remove_tree_safe.ps1 -Path $stage -Execute | Out-Null
    if (Test-Path $stage) { throw "스테이징 삭제 실패: $stage" }
}
New-Item -ItemType Directory -Force $stage | Out-Null
Push-Location $root
try {
    $tar = Join-Path $stage "src.tar"
    git archive --format=tar -o $tar $base tfm2_summoner_spells ui_kit/draft_scene_stable.rs ui_kit/dropdown_stable.rs common/log_dir.rs
    if ($LASTEXITCODE -ne 0) { throw "git archive 실패" }
    tar -xf $tar -C $stage
    if ($LASTEXITCODE -ne 0) { throw "tar 풀기 실패" }
    Remove-Item $tar
} finally { Pop-Location }

$mod = Join-Path $stage "tfm2_summoner_spells"
# 1) 화면 노드 덤프 2종 끔 (0.8.0 판 065105d 와 같은 변경)
$dump = Join-Path $mod "src\dump.rs"
$t = [IO.File]::ReadAllText($dump)
$n = 0
foreach ($k in "DONE_STRAT", "DONE_GAME") {
    $old = "if !$k.load(Relaxed)"
    if ($t.Contains($old)) { $t = $t.Replace($old, "if false && !$k.load(Relaxed)"); $n++ }
}
if ($n -ne 2) { throw "dump.rs 치환 $n/2" }
$t = $t.Replace("    if false && !DONE_STRAT", "    // 0.7.4 판 v${Version}: 화면 노드 덤프 2종 끔(0.8.0 판 065105d 와 같음)`n    if false && !DONE_STRAT")
[IO.File]::WriteAllText($dump, $t, (New-Object Text.UTF8Encoding $false))
# 2) SDK 경로 = 작업 폴더의 sdk_073_stable (git 미추적이라 절대 경로로)
$cargo = Join-Path $mod "Cargo.toml"
$c = [IO.File]::ReadAllText($cargo).Replace('path = "../sdk_073_stable/mod-api-stable"', 'path = "F:/claude/tfm2mods/sdk_073_stable/mod-api-stable"')
if (-not $c.Contains("F:/claude/tfm2mods/sdk_073_stable")) { throw "Cargo.toml SDK 경로 치환 실패" }
[IO.File]::WriteAllText($cargo, $c, (New-Object Text.UTF8Encoding $false))
# 3) mod_info: version·last_updated 만
$mi = Join-Path $mod "mod.mod_info"
$j = [IO.File]::ReadAllText($mi)
if ($j -notmatch '>=0\.7\.4, <0\.7\.5') { throw "mod_info deps 가 0.7.4 가 아님" }
$j = ([regex]'"version": "[^"]*"').Replace($j, ('"version": "' + $Version + '"'), 1)  # 첫 항목(모드 버전)만 — deps 의 version 은 그대로
if ($j -notmatch '"version": ">=0\.7\.4, <0\.7\.5"') { throw "mod_info deps 가 바뀜" }
$j = [regex]::Replace($j, '"last_updated": "[^"]*"', ('"last_updated": "' + $Date + '"'))
[IO.File]::WriteAllText($mi, $j, (New-Object Text.UTF8Encoding $false))
# 4) 빌드
Push-Location $mod
try {
    $cargo = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'; $env:PATH = (Split-Path -Parent $cargo) + ';' + $env:PATH
    & $cargo +nightly-2026-05-24 rustc --release --lib --offline -- -C linker-flavor=lld-link -C linker=rust-lld
    if ($LASTEXITCODE -ne 0) { throw "cargo 빌드 실패" }
} finally { Pop-Location }
$dll = Join-Path $mod "target\release\tfm2_summoner_spells.dll"
$f = Get-Item $dll
"OK: built $($f.FullName) $($f.Length)B $($f.LastWriteTime) SHA256 $((Get-FileHash $dll).Hash)"
