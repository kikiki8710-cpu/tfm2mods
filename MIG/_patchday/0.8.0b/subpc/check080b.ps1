[Console]::OutputEncoding = [Text.Encoding]::UTF8
# 1호기 mig080b 전용 폴더 해시 점검
$st = 'C:\tfm2_stage\mig080b'
foreach ($f in 'TeamfightManager2.exe', 'bundle.game_data', 'mod-sdk-stable\base_version.txt') { $f + ' ' + (Get-FileHash (Join-Path "$st\game" $f) -Algorithm SHA256).Hash.Substring(0, 16) }
foreach ($m in 'tfm2_level_cap','tfm2_champion_exclude','banpick_view_plus','tfm2_comptest_unlock','tfm2_elemental_serpen','tfm2_champ_pos_lock','training_view_plus','facility_view_plus','custom_tier_assignment','tfm2_transfer_fix','tfm2_inhibitor','tfm2_custom_playoffs','tfm2_summoner_spells','tfm2_probe_080b') {
  $f = Join-Path "$st\game\mods\$m" "$m.dll"; $i = Join-Path "$st\game\mods\$m" 'mod.mod_info'
  '{0,-24} {1,9} {2} first={3:x2} dlls={4}' -f $m, (Get-Item $f).Length, (Get-FileHash $f -Algorithm SHA256).Hash.Substring(0, 16), [IO.File]::ReadAllBytes($i)[0], @(Get-ChildItem "$st\game\mods\$m" -Recurse -Filter *.dll).Count
}
'layout.ui ' + (Get-FileHash "$st\game\mods\banpick_view_plus\ui\layout\banpick\layout.ui").Hash.Substring(0, 16)
