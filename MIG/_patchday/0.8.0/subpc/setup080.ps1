[Console]::OutputEncoding = [Text.Encoding]::UTF8
# 1호기: 0.8.0 정식 마이그 모드 인게임 확인용 전용 폴더 C:\tfm2_stage\mig080\game 구성 (게임 본체만 · 모드는 install080.ps1)
# 바탕 = sr080b\game(0.8.0b · 메인 PC 와 해시 대조 끝) 에서 mods·config·SummonersRift-cache 를 뺀 사본
# 그 위에 _in\ 의 정식 파일(exe·bundle.game_data·TFM2ModUploader·mod-sdk-stable) 을 덮는다. 바뀐 파일은 이 넷뿐(12-09 대조)
$ErrorActionPreference = 'Stop'
$inst = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2'
$src = 'C:\tfm2_stage\sr080b\game'
$st = 'C:\tfm2_stage\mig080'
$in = "$st\_in"
if (Get-Process TeamfightManager2 -ErrorAction SilentlyContinue) { throw 'game is running' }
foreach ($d in 'game', 'profile', 'local', 'logs') { New-Item -ItemType Directory -Force "$st\$d" | Out-Null }
& robocopy $src "$st\game" /E /SJ /SL /XD "$src\mods" "$src\config" "$src\SummonersRift-cache" "$src\mod-sdk-stable" /NJH /NJS /NP /NFL /NDL | Out-Null
if ($LASTEXITCODE -ge 8) { throw "robocopy game rc=$LASTEXITCODE" }
foreach ($f in 'TeamfightManager2.exe', 'bundle.game_data', 'TFM2ModUploader.exe') { Copy-Item "$in\$f" "$st\game\$f" -Force }
if (Test-Path "$st\game\mod-sdk-stable") { throw 'mod-sdk-stable already exists (fresh folder expected)' }
& tar -xf "$in\sdk080.tar" -C "$st\game"
if ($LASTEXITCODE -ne 0) { throw "tar sdk rc=$LASTEXITCODE" }
New-Item -ItemType Directory -Force "$st\game\mods" | Out-Null
& robocopy "$inst\config" "$st\game\config" /E /SJ /SL /NJH /NJS /NP /NFL /NDL | Out-Null
if ($LASTEXITCODE -ge 8) { throw "robocopy config rc=$LASTEXITCODE" }
# 세이브(테스트용) 사본
$ad = 'C:\Users\Owner\AppData\Roaming\TeamSamoyed'
if (Test-Path $ad) { & robocopy $ad "$st\profile\TeamSamoyed" /E /SJ /SL /NJH /NJS /NP /NFL /NDL | Out-Null; "profile copy rc=$LASTEXITCODE" } else { 'no roaming TeamSamoyed' }
# 실행 배치(ASCII)
$bat = "@echo off`r`ncd /d `"$st\game`"`r`nset `"APPDATA=$st\profile`"`r`nset `"LOCALAPPDATA=$st\local`"`r`nset `"RUST_BACKTRACE=1`"`r`nTeamfightManager2.exe >`"$st\logs\stdout.txt`" 2>`"$st\logs\stderr.txt`"`r`necho exit %ERRORLEVEL% >>`"$st\logs\stderr.txt`"`r`n"
[IO.File]::WriteAllText("$st\run080.bat", $bat, [Text.Encoding]::ASCII)
# 확인(메인 PC 정식 설치본 해시)
$want = @{
  'TeamfightManager2.exe' = '7AA5B1308F7527B7DE09196EF351A5552546084D93130F5AF46EB0F6F779C794'
  'bundle.game_data'      = 'FA041BC6C57354AD4061EB588DEAC4BD1F42B0BE5A27FC1171D19897EE9F669D'
  'TFM2ModUploader.exe'   = '2F210107B0545CEE3242B31AA5CE096A81A0CC284269090FDC49A405A64A8193'
}
foreach ($k in $want.Keys) { $h = (Get-FileHash "$st\game\$k" -Algorithm SHA256).Hash; '{0} {1}' -f $k, $(if ($h -eq $want[$k]) { 'OK' } else { "MISMATCH $h" }) }
'base_version ' + (Get-Content "$st\game\mod-sdk-stable\base_version.txt" -Raw).Trim()
'abi13 ' + (Test-Path "$st\game\mod-sdk-stable\mod-api-stable\contract\frozen\abi_level_13.txt")
'top ' + ((Get-ChildItem "$st\game" | ForEach-Object Name) -join ',')
Get-ChildItem "$st\profile\TeamSamoyed\TeamfightManager2\data" -Filter 'save_*.data' -ErrorAction SilentlyContinue | ForEach-Object { $_.Name + ' ' + $_.LastWriteTime.ToString('MM-dd HH:mm') }
