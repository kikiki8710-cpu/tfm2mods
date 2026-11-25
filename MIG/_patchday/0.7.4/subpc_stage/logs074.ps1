param([int]$Tail = 25)
[Console]::OutputEncoding = [Text.Encoding]::UTF8
# 1호기 모드 로그 요약(읽기 전용)
$g = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\mods'
Get-ChildItem $g -Recurse -File -Include *.txt, *.log | Where-Object { $_.LastWriteTime -gt (Get-Date).AddHours(-6) } | ForEach-Object { '{0} {1} {2}' -f $_.FullName.Substring($g.Length + 1), $_.Length, $_.LastWriteTime.ToString('HH:mm:ss') }
foreach ($p in 'tfm2_transfer_fix\tfm2_transfer_fix.txt', 'tfm2_elemental_serpen\serpen_probe.txt', 'tfm2_champ_pos_lock\champ_pos_lock_log.txt', 'tfm2_level_cap\tfm2_level_cap.txt', 'training_view_plus\tvp_log.txt') {
  $f = "$g\$p"
  if (Test-Path -LiteralPath $f) { "=== $p"; Get-Content -LiteralPath $f -Encoding UTF8 -Tail $Tail | ForEach-Object { if ($_.Length -gt 300) { $_.Substring(0, 300) } else { $_ } } }
}
'=== log.log'
Get-Content -LiteralPath 'C:\Users\Owner\AppData\Roaming\TeamSamoyed\TeamfightManager2\data\log.log' -Encoding UTF8 -Tail 30
