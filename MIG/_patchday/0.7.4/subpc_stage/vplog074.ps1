[Console]::OutputEncoding = [Text.Encoding]::UTF8
$m = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\mods\banpick_view_plus'
$l = Join-Path $m 'debug.log'
'len ' + (Get-Item $l).Length
Get-Content $l -Encoding UTF8 -TotalCount 25
'--- grep'
Select-String -Path $l -Encoding UTF8 -Pattern 'sheet|hook|prolog|SKIP|fail|panic|showcase|fx_set|card_draw|illust' | Select-Object -First 30 | ForEach-Object { $_.Line }
'--- crash/panic files'
Get-ChildItem $m -File | Where-Object { $_.Name -match 'panic|crash' } | ForEach-Object { $_.Name + ' ' + $_.Length + ' ' + $_.LastWriteTime }
