[Console]::OutputEncoding = [Text.Encoding]::UTF8
# 창작마당 그림 촬영 전 1호기 상태 (읽기 전용)
$g = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2'
$u8 = New-Object Text.UTF8Encoding($false)
'game=' + [bool](Get-Process TeamfightManager2 -ErrorAction SilentlyContinue) + ' steam=' + [bool](Get-Process steam -ErrorAction SilentlyContinue)
$mj = "$g\config\game\mods.json"
'mods.json ' + (Get-FileHash $mj).Hash.Substring(0, 16)
$j = [IO.File]::ReadAllText($mj, $u8) | ConvertFrom-Json
'enabled ' + ($j.enabled_mods -join ',')
'base.json ' + ([regex]::Match([IO.File]::ReadAllText("$g\config\game\base.json", $u8), '"lang"\s*:\s*"[^"]*"')).Value
Get-ChildItem "$g\config\game" -Filter '*.bak*' | ForEach-Object { 'bak ' + $_.Name }
foreach ($d in Get-ChildItem "$g\mods" -Directory) {
  $i = Join-Path $d.FullName 'mod.mod_info'
  $dl = Get-ChildItem $d.FullName -Filter *.dll -File | Select-Object -First 1
  $n = ''; $v = ''
  if (Test-Path $i) { try { $k = [IO.File]::ReadAllText($i, $u8) | ConvertFrom-Json; $n = $k.name; $v = $k.version } catch { $n = 'PARSE-ERR' } }
  $h = ''; if ($dl) { $h = (Get-FileHash $dl.FullName).Hash.Substring(0, 12) + ' ' + $dl.Length }
  '{0,-26} v{1,-7} {2,-40} {3}' -f $d.Name, $v, $n, $h
}
Get-ChildItem 'C:\Users\Owner\AppData\Roaming\TeamSamoyed\TeamfightManager2\data' -File | Sort-Object LastWriteTime | Select-Object -Last 6 | ForEach-Object { 'data ' + $_.Name + ' ' + $_.Length + ' ' + $_.LastWriteTime }
