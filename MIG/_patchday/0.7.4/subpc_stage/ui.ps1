$ProgressPreference='SilentlyContinue'
$g='C:/Program Files (x86)/Steam/steamapps/common/Teamfight Manager2/mods/banpick_view_plus'
ls $g -Recurse -File | ? {$_.Extension -in '.ui','.i18n','.style','.mod_info','.override_info','.dll','.cfg'} | % { '{0} {1} {2} {3}' -f $_.FullName.Substring($g.Length),$_.Length,$_.LastWriteTime,(Get-FileHash $_.FullName).Hash.Substring(0,12) }
