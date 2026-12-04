[Console]::OutputEncoding = [Text.Encoding]::UTF8
$m = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\mods\banpick_view_plus'
$l = Join-Path $m 'debug.log'
'len ' + (Get-Item $l).Length + ' lines ' + (Get-Content $l -Encoding UTF8).Count
Get-Content $l -Encoding UTF8 | Where-Object { $_ -notmatch 'captain name|splash set' } | Select-Object -Last 40
'--- running ' + ((Get-Process TeamfightManager2 -ErrorAction SilentlyContinue | ForEach-Object { $_.Id.ToString() + ' resp=' + $_.Responding }) -join ',')
Get-ChildItem $m -File | Where-Object { $_.Name -match 'panic|crash' } | ForEach-Object { $_.Name + ' ' + $_.Length + ' ' + $_.LastWriteTime }
