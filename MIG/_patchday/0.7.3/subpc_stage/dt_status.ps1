[Console]::OutputEncoding = [Text.Encoding]::UTF8
# 1호기 상세전술 설치 상태 읽기 (읽기 전용)
$g = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\mods\tfm2_detail_tactics'
Get-ChildItem $g -File | ForEach-Object { '{0} {1} {2} {3}' -f $_.Name, $_.Length, $_.LastWriteTime.ToString('MM-dd HH:mm'), (Get-FileHash $_.FullName).Hash.Substring(0, 12) }
Get-ChildItem (Join-Path $g '_bak_pre028') -ErrorAction SilentlyContinue | ForEach-Object { 'bak ' + $_.Name + ' ' + $_.Length }
'mod_info first=' + ('{0:x2}' -f [IO.File]::ReadAllBytes((Join-Path $g 'mod.mod_info'))[0])
'cfg sections=' + (Select-String -LiteralPath (Join-Path $g 'detail_tactics_values.cfg') -Pattern '^\[').Count
'log_root=' + (Test-Path 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\mods\_log_root.txt')
Get-ChildItem $g -Recurse -Filter '*.log' | ForEach-Object { 'log ' + $_.FullName + ' ' + $_.Length + ' ' + $_.LastWriteTime.ToString('MM-dd HH:mm') }
