[Console]::OutputEncoding = [Text.Encoding]::UTF8
# 1호기: 0.8.0b 마이그 모드 인게임 확인용 전용 폴더 C:\tfm2_stage\mig080b 구성 (설치된 0.7.4·sr080b 는 읽기만)
# game = sr080b\game(0.8.0b 원본 · 해시 메인 PC 와 일치) 사본 + 설치본 config + 설치본 모드 폴더 사본 위에 0.8.0b 덮어쓰기
$ErrorActionPreference = 'Stop'
$inst = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2'
$src = 'C:\tfm2_stage\sr080b\game'
$st = 'C:\tfm2_stage\mig080b'
if (Get-Process TeamfightManager2 -ErrorAction SilentlyContinue) { throw 'game is running' }
if (Get-Process steam -ErrorAction SilentlyContinue) { throw 'steam is running' }
foreach ($d in 'game', 'profile', 'local', 'logs') { New-Item -ItemType Directory -Force "$st\$d" | Out-Null }
& robocopy $src "$st\game" /E /NJH /NJS /NP /NFL /NDL | Out-Null
if ($LASTEXITCODE -ge 8) { throw "robocopy game rc=$LASTEXITCODE" }
& robocopy "$inst\config" "$st\game\config" /E /NJH /NJS /NP /NFL /NDL | Out-Null
if ($LASTEXITCODE -ge 8) { throw "robocopy config rc=$LASTEXITCODE" }
$mig = 'tfm2_level_cap','tfm2_champion_exclude','banpick_view_plus','tfm2_comptest_unlock','tfm2_elemental_serpen','tfm2_champ_pos_lock','training_view_plus','facility_view_plus','custom_tier_assignment','tfm2_transfer_fix','tfm2_inhibitor','tfm2_custom_playoffs','tfm2_summoner_spells'
$pure = 'roster_view_plus','coaching_staff_view_plus','recruitment_view_plus','tfm2_mod_order','Spectator_Chat'
foreach ($m in $mig + $pure) {
  if (-not (Test-Path "$inst\mods\$m")) { "missing in install: $m"; continue }
  & robocopy "$inst\mods\$m" "$st\game\mods\$m" /E /XF *.log *.bak* *.prev* /NJH /NJS /NP /NFL /NDL | Out-Null
  if ($LASTEXITCODE -ge 8) { throw "robocopy $m rc=$LASTEXITCODE" }
}
& tar -xf "$st\overlay080b.tar" -C "$st\game\mods"
if ($LASTEXITCODE -ne 0) { throw "tar rc=$LASTEXITCODE" }
# mods.json (BOM 없이)
$mj = "$st\game\config\game\mods.json"
$j = Get-Content $mj -Raw | ConvertFrom-Json
$en = @($mig + $pure + 'tfm2_probe_080b')
$j.enabled_mods = $en
$acc = @($j.accepted_code_mod_warnings) + $en | Select-Object -Unique
$j.accepted_code_mod_warnings = @($acc)
[IO.File]::WriteAllText($mj, ($j | ConvertTo-Json -Depth 10 -Compress), (New-Object Text.UTF8Encoding $false))
'mods.json first byte ' + [IO.File]::ReadAllBytes($mj)[0]
# 세이브(테스트용) 사본
$ad = 'C:\Users\Owner\AppData\Roaming\TeamSamoyed'
if (Test-Path $ad) { & robocopy $ad "$st\profile\TeamSamoyed" /E /NJH /NJS /NP /NFL /NDL | Out-Null; "profile copy rc=$LASTEXITCODE" } else { 'no roaming TeamSamoyed' }
$la = 'C:\Users\Owner\AppData\LocalLow\TeamSamoyed'
# 실행 배치(ASCII)
$bat = "@echo off`r`ncd /d `"$st\game`"`r`nset `"APPDATA=$st\profile`"`r`nset `"LOCALAPPDATA=$st\local`"`r`nset `"RUST_BACKTRACE=1`"`r`nTeamfightManager2.exe >`"$st\logs\stdout.txt`" 2>`"$st\logs\stderr.txt`"`r`necho exit %ERRORLEVEL% >>`"$st\logs\stderr.txt`"`r`n"
[IO.File]::WriteAllText("$st\run080b.bat", $bat, [Text.Encoding]::ASCII)
# 확인
foreach ($f in 'TeamfightManager2.exe', 'bundle.game_data', 'mod-sdk-stable\base_version.txt') { "$f " + (Get-FileHash "$st\game\$f" -Algorithm SHA256).Hash.Substring(0, 16) }
foreach ($m in $mig + 'tfm2_probe_080b') {
  $f = "$st\game\mods\$m\$m.dll"; $i = "$st\game\mods\$m\mod.mod_info"
  '{0,-24} {1,9} {2} first={3:x2} dlls={4}' -f $m, (Get-Item $f).Length, (Get-FileHash $f -Algorithm SHA256).Hash.Substring(0, 16), [IO.File]::ReadAllBytes($i)[0], @(Get-ChildItem "$st\game\mods\$m" -Recurse -Filter *.dll).Count
}
'enabled ' + ((Get-Content $mj -Raw | ConvertFrom-Json).enabled_mods -join ',')
Get-ChildItem "$st\profile\TeamSamoyed\TeamfightManager2\data" -Filter 'save_*.data' -ErrorAction SilentlyContinue | ForEach-Object { $_.Name + ' ' + $_.LastWriteTime.ToString('MM-dd HH:mm') }
