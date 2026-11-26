[Console]::OutputEncoding = [Text.Encoding]::UTF8
$g = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2'
$t = [datetime]'2026-11-27 08:10'
Get-ChildItem $g -Recurse -File -ErrorAction SilentlyContinue | Where-Object { $_.LastWriteTime -gt $t } | ForEach-Object { 'game ' + $_.FullName.Substring($g.Length) + ' ' + $_.Length + ' ' + $_.LastWriteTime.ToString('HH:mm:ss') }
Get-ChildItem 'C:\Users\Owner\AppData\Roaming\TeamSamoyed\TeamfightManager2' -Recurse -File -ErrorAction SilentlyContinue | Where-Object { $_.LastWriteTime -gt $t } | ForEach-Object { 'data ' + $_.Name + ' ' + $_.Length + ' ' + $_.LastWriteTime.ToString('HH:mm:ss') }
Get-Process TeamfightManager2, python, adb -ErrorAction SilentlyContinue | ForEach-Object { 'proc ' + $_.Name + ' ' + $_.Id }
