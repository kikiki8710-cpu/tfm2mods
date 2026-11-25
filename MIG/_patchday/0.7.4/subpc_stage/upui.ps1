[Console]::OutputEncoding=[Text.Encoding]::UTF8; $ProgressPreference='SilentlyContinue'
if (Get-Process TeamfightManager2 -EA SilentlyContinue) { 'RUNNING'; exit }
$u='C:/Program Files (x86)/Steam/steamapps/common/Teamfight Manager2/mods/banpick_view_plus/ui/layout/banpick'
foreach($f in 'blue_pick_slot.ui','red_pick_slot.ui'){ if(-not(Test-Path "C:/tfm2_stage/074/$f.before")){Copy-Item "$u/$f" "C:/tfm2_stage/074/$f.before"}; Copy-Item "C:/tfm2_stage/074/$f" "$u/$f" -Force; $f+' '+(Get-FileHash "$u/$f").Hash.Substring(0,12) }
Copy-Item C:/Users/Owner/AppData/Roaming/TeamSamoyed/TeamfightManager2/data/log.log C:/tfm2_stage/074/log_run1.log -Force
