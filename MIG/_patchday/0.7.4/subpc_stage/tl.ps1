[Console]::OutputEncoding=[Text.Encoding]::UTF8; $ProgressPreference='SilentlyContinue'
$g='C:/Program Files (x86)/Steam/steamapps/common/Teamfight Manager2/mods'
Get-Content "$g/tfm2_champ_pos_lock/champ_pos_lock_log.txt" -Encoding UTF8 -Tail 400 | ? {$_ -notmatch '옵션 루트'} | select -last 40 | % { if($_.Length -gt 220){$_.Substring(0,220)}else{$_} }
