# PC1: steam / game / uploader state before a Workshop upload (read only)
[Console]::OutputEncoding = [Text.Encoding]::UTF8
Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'steam|TeamfightManager2|Uploader' } | ForEach-Object { "$($_.ProcessId) $($_.Name) $($_.ExecutablePath)" }
$g = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2'
'uploader exe: ' + (Test-Path -LiteralPath "$g\TFM2ModUploader.exe")
$lu = 'C:\Program Files (x86)\Steam\config\loginusers.vdf'
if (Test-Path -LiteralPath $lu) { Select-String -LiteralPath $lu -Pattern 'AccountName|PersonaName|MostRecent|RememberPassword|AllowAutoLogin' | ForEach-Object { $_.Line.Trim() } } else { 'no loginusers.vdf' }
'game ver: ' + ((Get-Item -LiteralPath "$g\TeamfightManager2.exe").LastWriteTime)
