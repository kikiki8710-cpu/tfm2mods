[Console]::OutputEncoding=[Text.Encoding]::UTF8; $ProgressPreference='SilentlyContinue'
$g='C:/Program Files (x86)/Steam/steamapps/common/Teamfight Manager2/mods'
Copy-Item "$g/tfm2_elemental_serpen/serpen_probe.txt" C:/tfm2_stage/074/serpen_probe_1.txt -Force
Get-Content "$g/tfm2_elemental_serpen/serpen_probe.txt" -Encoding UTF8 | % { if($_.Length -gt 260){$_.Substring(0,260)}else{$_} } | select -first 45
'...'
Get-Content "$g/tfm2_elemental_serpen/serpen_probe.txt" -Encoding UTF8 | ? {$_ -match '재생경기 선택|웨이브|처형|◆킬|스킨|장로' } | % { if($_.Length -gt 200){$_.Substring(0,200)}else{$_} } | select -last 25
Get-Content "$g/tfm2_transfer_fix/tfm2_transfer_fix.txt" -Encoding UTF8 -Tail 2
Get-Content "$g/tfm2_level_cap/tfm2_level_cap.txt" -Encoding UTF8 -Tail 2
