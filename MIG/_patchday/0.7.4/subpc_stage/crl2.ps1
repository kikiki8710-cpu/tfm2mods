[Console]::OutputEncoding=[Text.Encoding]::UTF8; $ProgressPreference='SilentlyContinue'
$L=Get-Content 'C:/Program Files (x86)/Steam/steamapps/common/Teamfight Manager2/mods/community_reaction_mod/debug.log' -Encoding UTF8
$p=''; $out=@(); foreach($l in $L){ if($l -match '\[server\] (.*)$'){ $k=($matches[1] -replace '^opp=\d+\|#\d+ ','' -replace '\(\d+ms\)',''); if($k -ne $p){$out+=$l;$p=$k} } elseif($l -match '\[diag\]|    match|MatchReplay|dirty=true|hl\]|finalize'){ $out+=$l } }
$out | select -last 70
