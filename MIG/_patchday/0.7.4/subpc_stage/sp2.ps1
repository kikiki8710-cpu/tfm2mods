[Console]::OutputEncoding=[Text.Encoding]::UTF8; $ProgressPreference='SilentlyContinue'
$g='C:/Program Files (x86)/Steam/steamapps/common/Teamfight Manager2/mods'
Copy-Item "$g/tfm2_elemental_serpen/serpen_probe.txt" C:/tfm2_stage/074/serpen_probe_2.txt -Force
Get-Content "$g/tfm2_elemental_serpen/serpen_probe.txt" -Encoding UTF8 | % { if($_.Length -gt 330){$_.Substring(0,330)}else{$_} } | select -first 26
'...'
Get-Content "$g/tfm2_elemental_serpen/serpen_probe.txt" -Encoding UTF8 | ? {$_ -match '501e5f846ac3f64d|재생경기 선택|착지검증|화면적중|★★' } | % { if($_.Length -gt 220){$_.Substring(0,220)}else{$_} } | select -last 25
