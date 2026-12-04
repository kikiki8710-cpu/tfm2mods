# 1호기: 억제기 v0.2.2(대포 · 모르가드 대포) 인게임 확인 — 내 시험 폴더 C:\tfm2_stage\inhib080b 에만 넣는다.
# C:\tfm2_stage\inhib022.tar = tfm2_inhibitor.dll · mod.mod_info · s\(8개)
#   install : 지금 상태를 *.v_pre022 로 백업 → v0.2.2 넣기 → mods.json = tfm2_inhibitor 하나 → 시험 cfg(매 웨이브 대포) 덧붙임
#   check   : 상태 파일·cfg 끝·해시
#   restore : *.v_pre022 로 되돌림(mods.json·dll·mod_info·s·cfg)
#   -Tar C:\tfm2_stage\inhib022d.tar = 진단 빌드(12-05 · inhibitor_diag.log) — check 가 진단 로그 끝도 보여 준다
param([ValidateSet('install', 'check', 'restore')][string]$Mode = 'check', [string]$Tar = 'C:\tfm2_stage\inhib022.tar')
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$ErrorActionPreference = 'Stop'
$st = 'C:\tfm2_stage\inhib080b'
$md = "$st\game\mods\tfm2_inhibitor"
$mj = "$st\game\config\game\mods.json"
$cfg = "$md\config\inhibitor.cfg"
$tmp = 'C:\tfm2_stage\_inhib022_in'
$sfiles = 'bi#sheet.png', 'bi#anim.fanim', 'ri#sheet.png', 'ri#anim.fanim', 'sm#sheet.png', 'sm#anim.fanim', 'cm#sheet.png', 'cm#anim.fanim'
function Get-Sha12($p) { if (Test-Path -LiteralPath $p) { (Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash.Substring(0, 12) } else { '-' } }
'running: ' + ((Get-Process TeamfightManager2 -ErrorAction SilentlyContinue).Name -join ', ')
if ($Mode -eq 'install') {
    if (Get-Process TeamfightManager2 -ErrorAction SilentlyContinue) { throw 'game is running' }
    if (Test-Path $tmp) { throw "$tmp exists" }
    New-Item -ItemType Directory $tmp | Out-Null
    tar -xf $Tar -C $tmp
    if ($LASTEXITCODE -ne 0) { throw "tar rc=$LASTEXITCODE" }
    $bk = @("$md\tfm2_inhibitor.dll", "$md\mod.mod_info", $mj, $cfg) + ($sfiles | ForEach-Object { "$md\s\$_" })
    foreach ($p in $bk) { if ((Test-Path -LiteralPath $p) -and -not (Test-Path -LiteralPath "$p.v_pre022")) { Copy-Item -LiteralPath $p "$p.v_pre022" } }
    New-Item -ItemType Directory -Force "$md\s" | Out-Null
    Copy-Item "$tmp\tfm2_inhibitor.dll" "$md\tfm2_inhibitor.dll" -Force
    Copy-Item "$tmp\mod.mod_info" "$md\mod.mod_info" -Force
    foreach ($f in $sfiles) { Copy-Item -LiteralPath "$tmp\s\$f" "$md\s\$f" -Force }
    $j = Get-Content $mj -Raw | ConvertFrom-Json
    $j.enabled_mods = @('tfm2_inhibitor')
    $j.accepted_code_mod_warnings = @(@($j.accepted_code_mod_warnings) + 'tfm2_inhibitor' | Select-Object -Unique)
    [IO.File]::WriteAllText($mj, ($j | ConvertTo-Json -Depth 10 -Compress), (New-Object Text.UTF8Encoding $false))
    if (Test-Path $cfg) {
        # 시험: 대포를 매 웨이브(뒤에 쓴 줄이 이긴다) — 모르가드 사거리·관문은 기본값.
        # cannon_minion·cannon_morgard_range 줄도 같이 써야 모드가 옛 cfg 로 보고 기본값 절(= 3웨이브)을 뒤에 덧붙이지 않는다(12-04 시행착오).
        [IO.File]::AppendAllText($cfg, "`n# test 12-05 (inhib022.ps1)`ncannon_minion = 1`ncannon_every_early = 1`ncannon_morgard_range = 50000`n", (New-Object Text.UTF8Encoding $false))
    } else { 'cfg 없음 — 첫 실행 때 기본값으로 생김(대포 3웨이브마다)' }
    Remove-Item $tmp -Recurse -Force
    Remove-Item "$md\inhibitor_status.txt" -ErrorAction SilentlyContinue
    Remove-Item "$md\inhibitor_diag.log" -ErrorAction SilentlyContinue
}
if ($Mode -eq 'restore') {
    if (Get-Process TeamfightManager2 -ErrorAction SilentlyContinue) { throw 'game is running' }
    $bk = @("$md\tfm2_inhibitor.dll", "$md\mod.mod_info", $mj, $cfg) + ($sfiles | ForEach-Object { "$md\s\$_" })
    foreach ($p in $bk) { if (Test-Path -LiteralPath "$p.v_pre022") { Move-Item -LiteralPath "$p.v_pre022" $p -Force; 'restored ' + (Split-Path $p -Leaf) } }
}
'mods.json first byte ' + [IO.File]::ReadAllBytes($mj)[0] + ' enabled=' + ((Get-Content $mj -Raw | ConvertFrom-Json).enabled_mods -join ',')
'dll ' + (Get-Item "$md\tfm2_inhibitor.dll").Length + ' ' + (Get-Sha12 "$md\tfm2_inhibitor.dll") + ' | mod_info ' + (Get-Sha12 "$md\mod.mod_info") + ' | cm ' + (Get-Sha12 "$md\s\cm#sheet.png")
if (Test-Path $cfg) { 'cfg tail: ' + ((Get-Content $cfg -Tail 4) -join ' / ') }
if (Test-Path "$md\inhibitor_diag.log") { '--- diag (' + (Get-Item "$md\inhibitor_diag.log").Length + 'B) tail'; Get-Content "$md\inhibitor_diag.log" -Encoding UTF8 -Tail 6 }
if (Test-Path "$md\inhibitor_status.txt") { '--- status'; Get-Content "$md\inhibitor_status.txt" -Encoding UTF8 | Select-Object -First 40 }
