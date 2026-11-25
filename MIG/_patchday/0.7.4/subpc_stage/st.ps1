[Console]::OutputEncoding=[Text.Encoding]::UTF8; $ProgressPreference='SilentlyContinue'
Get-Process TeamfightManager2 | select Id,CPU,Responding,WorkingSet64,MainWindowTitle | fl | out-string
Start-Sleep 3
Get-Process TeamfightManager2 | select CPU | fl | out-string
Get-Content 'C:/Program Files (x86)/Steam/steamapps/common/Teamfight Manager2/mods/tfm2_level_cap/tfm2_level_cap.txt' -Tail 3
Get-Content 'C:/Users/Owner/AppData/Roaming/TeamSamoyed/TeamfightManager2/data/log.log' -Tail 6
ls 'C:/Users/Owner/AppData/Roaming/TeamSamoyed/TeamfightManager2/data' | sort LastWriteTime | select -last 4 Name,Length,LastWriteTime | ft -auto | out-string -width 200
