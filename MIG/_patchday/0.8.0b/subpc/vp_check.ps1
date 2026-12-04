# 1호기: 12-04 view_plus 0.6.5 / custom_playoffs 0.2.9 시험 전 inhib080b 상태 조사 (읽기만)
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$st = 'C:\tfm2_stage\inhib080b'
'running: ' + ((Get-Process TeamfightManager2, steam -ErrorAction SilentlyContinue).Name -join ', ')
'stage: ' + ((Get-ChildItem C:\tfm2_stage -Directory).Name -join ', ')
$mods = Get-ChildItem "$st\game\mods" -Directory
'mods: ' + ($mods.Name -join ', ')
foreach ($m in $mods) {
    $n = (Get-ChildItem $m.FullName -Recurse -File -Filter *.data_champion -ErrorAction SilentlyContinue).Count
    if ($n) { "  champ files $($m.Name) = $n" }
}
'mods.json: ' + (Get-Content "$st\game\config\game\mods.json" -Raw)
foreach ($m in 'banpick_view_plus', 'tfm2_custom_playoffs') {
    $f = "$st\game\mods\$m\$m.dll"
    if (Test-Path $f) { "$m dll " + (Get-Item $f).Length + ' ' + (Get-FileHash $f).Hash.Substring(0, 16) } else { "$m dll none" }
}
Get-ChildItem "$st\profile\TeamSamoyed\TeamfightManager2\data" -Filter 'save_*.data' -ErrorAction SilentlyContinue | ForEach-Object { $_.Name + ' ' + $_.Length + ' ' + $_.LastWriteTime.ToString('MM-dd HH:mm') }
'ws: ' + (Test-Path 'C:\Program Files (x86)\Steam\steamapps\workshop\content\3009300')
