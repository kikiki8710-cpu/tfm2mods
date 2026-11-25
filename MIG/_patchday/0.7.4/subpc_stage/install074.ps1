[Console]::OutputEncoding = [Text.Encoding]::UTF8
# 1호기에 0.7.4 게임 4파일 + 10모드(상세전술 제외) 설치 — install073.ps1 과 같은 방식 · 메인 PC 배포본과 해시 대조
$ErrorActionPreference = 'Stop'
$g = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2'
$s = 'C:\tfm2_stage\074'
if (Get-Process TeamfightManager2 -ErrorAction SilentlyContinue) { throw 'game is running' }
if (Get-Process steam -ErrorAction SilentlyContinue) { throw 'steam is running' }
$mj = "$g\config\game\mods.json"
$bak = "$mj.bak_074_20261125"
if (-not (Test-Path $bak)) { Copy-Item -LiteralPath $mj -Destination $bak }
$bb = "$g\config\game\base.json.bak_074_20261125"
if (-not (Test-Path $bb)) { Copy-Item -LiteralPath "$g\config\game\base.json" -Destination $bb }
foreach ($m in 'training_view_plus', 'custom_tier_assignment') {
  $c = "$g\mods\$m\$m.cfg"
  if ((Test-Path $c) -and -not (Test-Path "$s\$m.cfg.before")) { Copy-Item -LiteralPath $c -Destination "$s\$m.cfg.before" }
}
'mods.json.bak ' + (Get-FileHash $bak -Algorithm SHA256).Hash.Substring(0, 12)
Copy-Item "$s\TeamfightManager2.exe" "$g\TeamfightManager2.exe" -Force
Copy-Item "$s\bundle.game_data" "$g\bundle.game_data" -Force
Copy-Item "$s\TFM2ModUploader.exe" "$g\TFM2ModUploader.exe" -Force
Copy-Item "$s\base_version.txt" "$g\mod-sdk-stable\base_version.txt" -Force
& tar -xf "$s\mods074.tar" -C "$g"
if ($LASTEXITCODE -ne 0) { throw "tar rc=$LASTEXITCODE" }
foreach ($f in 'TeamfightManager2.exe', 'bundle.game_data', 'TFM2ModUploader.exe', 'mod-sdk-stable\base_version.txt') { "$f " + (Get-FileHash "$g\$f" -Algorithm SHA256).Hash }
'base ' + (Get-Content "$g\mod-sdk-stable\base_version.txt")
foreach ($m in 'tfm2_level_cap','tfm2_champion_exclude','banpick_view_plus','tfm2_comptest_unlock','tfm2_elemental_serpen','tfm2_champ_pos_lock','training_view_plus','facility_view_plus','custom_tier_assignment','tfm2_transfer_fix') {
  $f = "$g\mods\$m\$m.dll"
  $i = "$g\mods\$m\mod.mod_info"
  '{0} {1} {2} info={3} first={4:x2} dlls={5}' -f $m, (Get-Item $f).Length, (Get-FileHash $f -Algorithm SHA256).Hash, (Get-FileHash $i -Algorithm SHA256).Hash, [IO.File]::ReadAllBytes($i)[0], @(Get-ChildItem "$g\mods\$m" -Recurse -Filter *.dll).Count
}
$j = Get-Content $mj -Raw | ConvertFrom-Json
'enabled ' + ($j.enabled_mods -join ',')
Get-Process python, adb -ErrorAction SilentlyContinue | ForEach-Object { $_.Name + ' ' + $_.Id }
