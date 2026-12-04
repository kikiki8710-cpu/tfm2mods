# 1호기: 억제기 v0.2.3(대포 시각 기본 5/8분 · 분 소수 · 옛 cfg 한 번 올리기) 인게임 확인 — 시험 폴더 C:\tfm2_stage\inhib080b 에만 넣는다.
# C:\tfm2_stage\inhib023d.tar = tfm2_inhibitor.dll(진단 빌드 · WAVE 줄) · mod.mod_info · s\(8개) · cfg022.cfg(v0.2.2 판이 처음 만드는 cfg 그대로)
#   install : 지금 상태를 *.v_pre023 로 백업 → v0.2.3 진단판 넣기 → mods.json = tfm2_inhibitor 하나 → cfg = v0.2.2 기본 cfg(15/25 · 옛 설명)
#   check   : cfg 의 대포 시각 줄·상태 파일·진단 로그 크기
#   restore : *.v_pre023 로 되돌림(mods.json·dll·mod_info·s·cfg) · 진단 로그 지움
param([ValidateSet('install', 'check', 'restore')][string]$Mode = 'check', [string]$Tar = 'C:\tfm2_stage\inhib023d.tar')
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$ErrorActionPreference = 'Stop'
$st = 'C:\tfm2_stage\inhib080b'
$md = "$st\game\mods\tfm2_inhibitor"
$mj = "$st\game\config\game\mods.json"
$cfg = "$md\config\inhibitor.cfg"
$tmp = 'C:\tfm2_stage\_inhib023_in'
$sfiles = 'bi#sheet.png', 'bi#anim.fanim', 'ri#sheet.png', 'ri#anim.fanim', 'sm#sheet.png', 'sm#anim.fanim', 'cm#sheet.png', 'cm#anim.fanim'
function Get-Sha12($p) { if (Test-Path -LiteralPath $p) { (Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash.Substring(0, 12) } else { '-' } }
'running: ' + ((Get-Process TeamfightManager2 -ErrorAction SilentlyContinue).Name -join ', ')
$bk = @("$md\tfm2_inhibitor.dll", "$md\mod.mod_info", $mj, $cfg) + ($sfiles | ForEach-Object { "$md\s\$_" })
if ($Mode -eq 'install') {
    if (Get-Process TeamfightManager2 -ErrorAction SilentlyContinue) { throw 'game is running' }
    if (Test-Path $tmp) { throw "$tmp exists" }
    New-Item -ItemType Directory $tmp | Out-Null
    tar -xf $Tar -C $tmp
    if ($LASTEXITCODE -ne 0) { throw "tar rc=$LASTEXITCODE" }
    foreach ($p in $bk) { if ((Test-Path -LiteralPath $p) -and -not (Test-Path -LiteralPath "$p.v_pre023")) { Copy-Item -LiteralPath $p "$p.v_pre023" } }
    New-Item -ItemType Directory -Force "$md\s", "$md\config" | Out-Null
    Copy-Item "$tmp\tfm2_inhibitor.dll" "$md\tfm2_inhibitor.dll" -Force
    Copy-Item "$tmp\mod.mod_info" "$md\mod.mod_info" -Force
    foreach ($f in $sfiles) { Copy-Item -LiteralPath "$tmp\s\$f" "$md\s\$f" -Force }
    Copy-Item "$tmp\cfg022.cfg" $cfg -Force
    $j = Get-Content $mj -Raw | ConvertFrom-Json
    $j.enabled_mods = @('tfm2_inhibitor')
    $j.accepted_code_mod_warnings = @(@($j.accepted_code_mod_warnings) + 'tfm2_inhibitor' | Select-Object -Unique)
    [IO.File]::WriteAllText($mj, ($j | ConvertTo-Json -Depth 10 -Compress), (New-Object Text.UTF8Encoding $false))
    Remove-Item $tmp -Recurse -Force
    Remove-Item "$md\inhibitor_status.txt" -ErrorAction SilentlyContinue
    Remove-Item "$md\inhibitor_diag.log" -ErrorAction SilentlyContinue
}
if ($Mode -eq 'restore') {
    if (Get-Process TeamfightManager2 -ErrorAction SilentlyContinue) { throw 'game is running' }
    foreach ($p in $bk) {
        if (Test-Path -LiteralPath "$p.v_pre023") { Move-Item -LiteralPath "$p.v_pre023" $p -Force; 'restored ' + (Split-Path $p -Leaf) }
        elseif ($p -eq $cfg -and (Test-Path -LiteralPath $p)) { Remove-Item -LiteralPath $p; 'removed cfg (none before)' }
    }
    Remove-Item "$md\inhibitor_diag.log" -ErrorAction SilentlyContinue
}
'mods.json first byte ' + [IO.File]::ReadAllBytes($mj)[0] + ' enabled=' + ((Get-Content $mj -Raw | ConvertFrom-Json).enabled_mods -join ',')
'dll ' + (Get-Item "$md\tfm2_inhibitor.dll").Length + ' ' + (Get-Sha12 "$md\tfm2_inhibitor.dll") + ' | mod_info ' + (Get-Sha12 "$md\mod.mod_info") + ' | cfg ' + (Get-Sha12 $cfg)
if (Test-Path $cfg) {
    '--- cfg cannon timing'
    Select-String -LiteralPath $cfg -Encoding UTF8 -Pattern 'cannon_(mid|late)_min|cannon_every_|LoL = every|LoL uses|Minutes may' | ForEach-Object { '  ' + $_.LineNumber + ': ' + $_.Line }
}
if (Test-Path "$md\inhibitor_diag.log") { 'diag ' + (Get-Item "$md\inhibitor_diag.log").Length + 'B · WAVE lines ' + (Select-String -LiteralPath "$md\inhibitor_diag.log" -SimpleMatch 'WAVE w=').Count }
if (Test-Path "$md\inhibitor_status.txt") { '--- status'; Get-Content "$md\inhibitor_status.txt" -Encoding UTF8 | Select-Object -First 14 }
