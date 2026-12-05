# 1호기: 억제기 v0.2.4(대포 처치 골드 cannon_gold) 인게임 확인 — 시험 폴더 C:\tfm2_stage\inhib080b 에만 넣는다.
# C:\tfm2_stage\inhib024.tar = tfm2_inhibitor.dll · mod.mod_info · s\(8개) · cfg023.cfg(v0.2.3 판이 처음 만드는 cfg 그대로 · cannon_gold 줄 없음)
#   install : 지금 상태를 *.v_pre024 로 백업 → v0.2.4 넣기 → mods.json = tfm2_inhibitor 하나 → cfg = v0.2.3 기본 cfg
#   setgold : cfg 의 cannon_gold 값을 -Gold 로(줄이 없으면 실패)
#   check   : cfg 의 골드 줄·상태 파일
#   restore : *.v_pre024 로 되돌림(mods.json·dll·mod_info·s·cfg)
param([ValidateSet('install', 'setgold', 'check', 'restore')][string]$Mode = 'check', [string]$Tar = 'C:\tfm2_stage\inhib024.tar', [int]$Gold = -1)
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$ErrorActionPreference = 'Stop'
$st = 'C:\tfm2_stage\inhib080b'
$md = "$st\game\mods\tfm2_inhibitor"
$mj = "$st\game\config\game\mods.json"
$cfg = "$md\config\inhibitor.cfg"
$tmp = 'C:\tfm2_stage\_inhib024_in'
$u8 = New-Object Text.UTF8Encoding $false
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
    foreach ($p in $bk) { if ((Test-Path -LiteralPath $p) -and -not (Test-Path -LiteralPath "$p.v_pre024")) { Copy-Item -LiteralPath $p "$p.v_pre024" } }
    New-Item -ItemType Directory -Force "$md\s", "$md\config" | Out-Null
    Copy-Item "$tmp\tfm2_inhibitor.dll" "$md\tfm2_inhibitor.dll" -Force
    Copy-Item "$tmp\mod.mod_info" "$md\mod.mod_info" -Force
    foreach ($f in $sfiles) { Copy-Item -LiteralPath "$tmp\s\$f" "$md\s\$f" -Force }
    Copy-Item "$tmp\cfg023.cfg" $cfg -Force
    $j = Get-Content $mj -Raw | ConvertFrom-Json
    $j.enabled_mods = @('tfm2_inhibitor')
    $j.accepted_code_mod_warnings = @(@($j.accepted_code_mod_warnings) + 'tfm2_inhibitor' | Select-Object -Unique)
    [IO.File]::WriteAllText($mj, ($j | ConvertTo-Json -Depth 10 -Compress), $u8)
    Remove-Item $tmp -Recurse -Force
    Remove-Item "$md\inhibitor_status.txt" -ErrorAction SilentlyContinue
}
if ($Mode -eq 'setgold') {
    if (Get-Process TeamfightManager2 -ErrorAction SilentlyContinue) { throw 'game is running' }
    $t = [IO.File]::ReadAllText($cfg)
    $n = [regex]::Replace($t, '(?m)^cannon_gold = -?\d+', "cannon_gold = $Gold")
    if ($n -eq $t -and $t -notmatch "(?m)^cannon_gold = $Gold\b") { throw 'cannon_gold line not found' }
    [IO.File]::WriteAllText($cfg, $n, $u8)
    Remove-Item "$md\inhibitor_status.txt" -ErrorAction SilentlyContinue
}
if ($Mode -eq 'restore') {
    if (Get-Process TeamfightManager2 -ErrorAction SilentlyContinue) { throw 'game is running' }
    foreach ($p in $bk) {
        if (Test-Path -LiteralPath "$p.v_pre024") { Move-Item -LiteralPath "$p.v_pre024" $p -Force; 'restored ' + (Split-Path $p -Leaf) }
        elseif ($p -eq $cfg -and (Test-Path -LiteralPath $p)) { Remove-Item -LiteralPath $p; 'removed cfg (none before)' }
    }
}
'mods.json first byte ' + [IO.File]::ReadAllBytes($mj)[0] + ' enabled=' + ((Get-Content $mj -Raw | ConvertFrom-Json).enabled_mods -join ',')
'dll ' + (Get-Item "$md\tfm2_inhibitor.dll").Length + ' ' + (Get-Sha12 "$md\tfm2_inhibitor.dll") + ' | mod_info ' + (Get-Sha12 "$md\mod.mod_info") + ' | cfg ' + (Get-Sha12 $cfg)
if (Test-Path $cfg) {
    '--- cfg gold'
    Select-String -LiteralPath $cfg -Encoding UTF8 -Pattern 'cannon_gold|Gold for killing' | ForEach-Object { '  ' + $_.LineNumber + ': ' + $_.Line }
}
if (Test-Path "$md\inhibitor_status.txt") { '--- status'; Get-Content "$md\inhibitor_status.txt" -Encoding UTF8 | Select-String -Pattern 'VERDICT|errors=|cannon|morgard|art:' | ForEach-Object { '  ' + $_.Line } }
