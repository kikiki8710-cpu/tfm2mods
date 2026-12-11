# 대용량 데이터(버전 백업·빌드 산출물·로그)를 E:\claude\tfm2 로 옮긴다 (2026-10-21, 2026-10-26 개편).
# 폴더: 공용 도구 F:\claude\_tools\storage\offload_to_e.ps1 를 폴더마다 부른다 — 복사·대조·원본 이름 바꾸기·그 사이 쓰인 것 보충·
#       정션(Windows API 로 직접)·원본 삭제, 어느 단계든 실패하면 원본 제자리. 안쪽에 정션이 있는 폴더도 다룬다.
#       (예전 이 스크립트는 원본을 먼저 지운 뒤 cmd mklink 로 정션을 만들어, 이름에 & ^ % 가 든 폴더에서 정션 없이 원본이 사라질 수 있었다.)
#       계획의 경로가 옛 경로(C:\Users\jungs\Desktop\claude\..., C:\tfm2mods\...)여도 실제 F 경로로 풀어서 넘긴다.
# 파일: 복사 → 크기·수정 시각·SHA256 대조 → 원본 삭제 → 원래 폴더의 _MOVED_TO_E.txt 에 기록. 받는 쪽에 같은 이름이 있으면 덮지 않는다.
# 사용: powershell -NoProfile -ExecutionPolicy Bypass -File move_to_e.ps1 -Plan <move_plan.json> [-Skip <정규식>] [-DryRun] [-Manifest <csv>]
#   move_plan.json = { "dirs": [[kind, src, dst], ...], "files": [[kind, src, dst], ...] }
# 결과: 항목마다 E:\claude\tfm2\MOVE_MANIFEST.csv 에 한 줄 (-DryRun 은 기록하지 않음). 실제 상태로 판단한다:
#   OK(정션이 됨) / OK_CHECK_rc<n>(정션은 됐지만 확인할 것) / FAIL_rc<n>(그대로) / SKIP_already_link.
#   모든 항목이 OK·SKIP 일 때만 종료 코드 0.
param([Parameter(Mandatory)][string]$Plan, [string]$Skip = '', [switch]$DryRun, [string]$Manifest = 'E:\claude\tfm2\MOVE_MANIFEST.csv')
$ErrorActionPreference = 'Stop'
$offload = 'F:\claude\_tools\storage\offload_to_e.ps1'
if (-not (Test-Path -LiteralPath $offload)) { throw "공용 도구가 없다: $offload" }
. 'F:\claude\_tools\storage\_lib.ps1'
if (-not $DryRun -and -not (Test-Path -LiteralPath $Manifest)) { 'utc,kind,type,source,dest,files,bytes,result' | Out-File -LiteralPath $Manifest -Encoding utf8 }
$p = Get-Content -LiteralPath $Plan -Raw -Encoding UTF8 | ConvertFrom-Json
$bad = 0

function Log($kind, $type, $src, $dst, $n, $b, $res) {
    Write-Output "$res $type $src"
    if ($DryRun) { return }
    $line = '{0},{1},{2},"{3}","{4}",{5},{6},{7}' -f (Get-Date).ToUniversalTime().ToString('o'), $kind, $type, $src, $dst, $n, $b, $res
    try { Add-Content -LiteralPath $Manifest -Value $line -Encoding utf8 } catch { Write-Warning "기록 실패 ($Manifest): $($_.Exception.Message)" }
}
function Get-RealPath([string]$x) {
    # 옛 경로(호환용 정션을 거친 경로)를 실제 경로로. 풀 수 없으면 그대로.
    $f = [StorageWalk3]::FinalPath($x)
    if ($f) { return $f } else { return $x }
}

foreach ($d in $p.dirs) {
    $kind, $src, $dst = $d[0], $d[1], $d[2]
    if ($Skip -and $src -match $Skip) { continue }
    if (-not (Test-Path -LiteralPath $src)) { continue }
    if (Get-LinkKind $src) { Log $kind dir $src $dst 0 0 'SKIP_already_link'; continue }
    $real = Get-RealPath $src
    $a = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $offload, '-Path', $real, '-Dest', $dst)
    if (-not $DryRun) { $a += '-Execute' }
    $old = $ErrorActionPreference; $ErrorActionPreference = 'Continue'
    $out = @(& powershell.exe @a 2>&1 | ForEach-Object { "$_" })
    $rc = $LASTEXITCODE; $ErrorActionPreference = $old
    # 실패면 오류 메시지 첫 줄, 아니면 마지막 안내 줄
    $errLine = $out | Where-Object { $_.Trim() -and $_ -notmatch '^\[\d\d:\d\d:\d\d\]' -and $_ -notmatch '^\s*(At |\+ )' } | Select-Object -First 1
    $msg = if ($rc -eq 1 -and $errLine) { $errLine.Trim() } else { ($out | Where-Object { $_.Trim() } | Select-Object -Last 1) }
    if ($DryRun) {
        if ($rc -eq 0) { Write-Output "DRY dir $real -> $dst" } else { Write-Output "NOT_MOVABLE dir $src (종료 코드 $rc): $msg"; $bad++ }
        continue
    }
    # 종료 코드가 아니라 실제 상태로 판단한다
    $isJ = $false
    try { $isJ = (Test-Path -LiteralPath $real) -and (Get-LinkKind $real) -eq 'Junction' -and [string]::Equals((Get-LinkTarget $real), $dst, [StringComparison]::OrdinalIgnoreCase) } catch {}
    $n = 0; $b = 0
    if ($isJ) { try { $m = Measure-TreeNoFollow $dst; $n = $m[0]; $b = $m[1] } catch {} }
    if ($isJ -and $rc -eq 0) { Log $kind dir $src $dst $n $b 'OK' }
    elseif ($isJ) { Log $kind dir $src $dst $n $b "OK_CHECK_rc$rc"; Write-Output "  정션은 됐지만 확인할 것: $msg"; $bad++ }
    else { Log $kind dir $src $dst 0 0 "FAIL_rc$rc"; Write-Output "  그대로 둠: $msg"; $bad++ }
    if ($rc -ne 0) { $out | ForEach-Object { Write-Output "    $_" } }
}

foreach ($f in $p.files) {
    $kind, $src, $dst = $f[0], $f[1], $f[2]
    if ($Skip -and $src -match $Skip) { continue }
    if (-not (Test-Path -LiteralPath $src -PathType Leaf)) { continue }
    if (Get-LinkKind $src) { Log $kind file $src $dst 0 0 'SKIP_link'; continue }
    if ($DryRun) { Write-Output "DRY file $src -> $dst"; continue }
    if (Test-Path -LiteralPath $dst) { Log $kind file $src $dst 1 0 'FAIL_dest_exists'; $bad++; continue }   # 받는 쪽을 덮지 않는다
    $si = Get-Item -LiteralPath $src -Force; $len = $si.Length; $mt = $si.LastWriteTimeUtc
    [void][IO.Directory]::CreateDirectory((Split-Path $dst))
    try { Copy-Item -LiteralPath $src -Destination $dst } catch { Log $kind file $src $dst 1 $len 'FAIL_copy_locked'; $bad++; continue }
    $si2 = Get-Item -LiteralPath $src -Force; $di = Get-Item -LiteralPath $dst -Force
    $same = ($di.Length -eq $len) -and ($si2.Length -eq $len) -and ($si2.LastWriteTimeUtc -eq $mt)
    if ($same) { $same = (Get-FileHash -LiteralPath $src -Algorithm SHA256).Hash -eq (Get-FileHash -LiteralPath $dst -Algorithm SHA256).Hash }
    if (-not $same) { Remove-Item -LiteralPath $dst -Force; Log $kind file $src $dst 1 $len 'FAIL_verify_or_changed'; $bad++; continue }
    try { Remove-Item -LiteralPath $src -Force } catch { Remove-Item -LiteralPath $dst -Force; Log $kind file $src $dst 1 $len 'FAIL_delete_locked'; $bad++; continue }
    Add-Content -LiteralPath (Join-Path (Split-Path $src) '_MOVED_TO_E.txt') -Value ("{0} -> {1}" -f (Split-Path $src -Leaf), $dst) -Encoding utf8
    Log $kind file $src $dst 1 $len 'OK'
}
exit $(if ($bad) { 1 } else { 0 })
