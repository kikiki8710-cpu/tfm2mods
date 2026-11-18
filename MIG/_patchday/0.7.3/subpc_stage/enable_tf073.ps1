[Console]::OutputEncoding = [Text.Encoding]::UTF8
# 0.7.3 인게임 검증 동안만 1호기 mods.json 에 tfm2_transfer_fix 를 켠다 (원본 = mods.json.bak_073_20261118 · 끝나면 after073.ps1 로 원복)
$ErrorActionPreference = 'Stop'
$g = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2'
if (Get-Process TeamfightManager2 -ErrorAction SilentlyContinue) { throw 'game is running' }
$c = "$g\config\game"
$bak = "$c\mods.json.bak_073_20261118"
if (-not (Test-Path $bak)) { throw 'no backup' }
$t = [IO.File]::ReadAllText("$c\mods.json", (New-Object Text.UTF8Encoding $false))
if ($t -notmatch '"tfm2_transfer_fix"') {
  $t = $t -replace '"enabled_mods":\[', '"enabled_mods":["tfm2_transfer_fix",'
}
[IO.File]::WriteAllText("$c\mods.json", $t, (New-Object Text.UTF8Encoding $false))
'first ' + ('{0:x2}' -f [IO.File]::ReadAllBytes("$c\mods.json")[0])
$j = Get-Content "$c\mods.json" -Raw | ConvertFrom-Json
'transfer_fix enabled=' + ($j.enabled_mods -contains 'tfm2_transfer_fix')
'bak ' + (Get-FileHash $bak -Algorithm SHA256).Hash.Substring(0, 12) + ' now ' + (Get-FileHash "$c\mods.json" -Algorithm SHA256).Hash.Substring(0, 12)
# 로그 크기 기준선(이번 회차 분만 보려고)
foreach ($p in 'tfm2_elemental_serpen\serpen_probe.txt', 'tfm2_transfer_fix\tfm2_transfer_fix.txt', 'tfm2_champ_pos_lock\champ_pos_lock_log.txt', 'tfm2_level_cap\tfm2_level_cap.txt') {
  $f = "$g\mods\$p"
  if (Test-Path $f) { '{0} {1}B {2}' -f $p, (Get-Item $f).Length, (Get-Item $f).LastWriteTime.ToString('MM-dd HH:mm') } else { "$p (없음)" }
}
