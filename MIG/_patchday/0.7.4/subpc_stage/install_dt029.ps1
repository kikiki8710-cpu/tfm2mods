[Console]::OutputEncoding = [Text.Encoding]::UTF8
# 1호기에 상세전술 v0.2.9 설치 (모드의 install.ps1 을 그대로 부른다 · 옛 파일은 모드 폴더 밖에 보관)
$ErrorActionPreference = 'Stop'
$g = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2'
$m = "$g\mods\tfm2_detail_tactics"
$b = 'C:\tfm2_stage\074\dt_bak'
if (Get-Process TeamfightManager2, steam -ErrorAction SilentlyContinue) { throw 'game or steam is running' }
New-Item -ItemType Directory -Force $b | Out-Null
foreach ($f in 'tfm2_detail_tactics.dll', 'mod.mod_info', 'README.md', 'detail_tactics_values.cfg') { if (-not (Test-Path "$b\$f")) { Copy-Item -LiteralPath "$m\$f" -Destination $b } }
& powershell -NoProfile -ExecutionPolicy Bypass -File 'C:\tfm2_stage\074\dt029\install.ps1' -GameDir $g
if ($LASTEXITCODE -ne 0) { throw "install rc=$LASTEXITCODE" }
Get-ChildItem $m -Recurse -File | ForEach-Object { '{0} {1} {2}' -f $_.FullName.Substring($m.Length), $_.Length, (Get-FileHash $_.FullName).Hash.Substring(0, 12) }
'first ' + ('{0:x2}' -f [IO.File]::ReadAllBytes("$m\mod.mod_info")[0])
'cfg sections ' + (Select-String -LiteralPath "$m\detail_tactics_values.cfg" -Pattern '^\[').Count
'cfg same as bak ' + ((Get-FileHash "$m\detail_tactics_values.cfg").Hash -eq (Get-FileHash "$b\detail_tactics_values.cfg").Hash)
'log offset ' + (Get-Item "$m\detail_tactics.log").Length
