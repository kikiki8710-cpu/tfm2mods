[Console]::OutputEncoding = [Text.Encoding]::UTF8
# 1호기 mig080b: custom_playoffs v0.2.5 확인 전 상태 점검(읽기만)
$st = 'C:\tfm2_stage\mig080b'
"game running: " + [bool](Get-Process TeamfightManager2 -ErrorAction SilentlyContinue)
"steam running: " + [bool](Get-Process steam -ErrorAction SilentlyContinue)
"exe " + (Get-FileHash "$st\game\TeamfightManager2.exe").Hash.Substring(0, 16)
Get-ChildItem "$st\game\mods\tfm2_custom_playoffs" | ForEach-Object { '{0,-40} {1,10} {2}' -f $_.Name, $_.Length, $_.LastWriteTime.ToString('MM-dd HH:mm') }
"dll sha " + (Get-FileHash "$st\game\mods\tfm2_custom_playoffs\tfm2_custom_playoffs.dll").Hash.Substring(0, 16)
$mj = Get-Content "$st\game\config\game\mods.json" -Raw | ConvertFrom-Json
"enabled custom_playoffs: " + ($mj.enabled_mods -contains 'tfm2_custom_playoffs')
'--- saves'
Get-ChildItem "$st\profile\TeamSamoyed\TeamfightManager2\data" -ErrorAction SilentlyContinue | ForEach-Object { '{0,-40} {1,12} {2}' -f $_.Name, $_.Length, $_.LastWriteTime.ToString('MM-dd HH:mm') }
'--- logs dir'
Get-ChildItem "$st\logs" -ErrorAction SilentlyContinue | ForEach-Object { '{0,-40} {1,10} {2}' -f $_.Name, $_.Length, $_.LastWriteTime.ToString('MM-dd HH:mm') }
