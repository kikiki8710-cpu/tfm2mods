[Console]::OutputEncoding=[Text.Encoding]::UTF8; $ProgressPreference='SilentlyContinue'
$p='C:/Program Files (x86)/Steam/steamapps/common/Teamfight Manager2/mods/tfm2_detail_tactics/detail_tactics.log'
$fs=[IO.File]::Open($p,'Open','Read','ReadWrite'); $o=7055765; if($fs.Length -lt $o){$o=0}; $n=$fs.Length-$o; $buf=New-Object byte[] $n; $null=$fs.Seek($o,'Begin'); $r=0; while($r -lt $n){$k=$fs.Read($buf,$r,$n-$r); if($k -le 0){break}; $r+=$k}; $fs.Close()
[IO.File]::WriteAllBytes('C:/tfm2_stage/074/dt_run.txt',$buf)
"len $n"
