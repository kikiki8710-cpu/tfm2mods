[Console]::OutputEncoding=[Text.Encoding]::UTF8; $ProgressPreference='SilentlyContinue'
ls C:/tfm2_stage/073,C:/tfm2_stage/vr | select FullName,Length,LastWriteTime | ft -auto | out-string -width 200
Get-Content C:/tfm2_stage/073/install073.ps1 -TotalCount 3
quser
