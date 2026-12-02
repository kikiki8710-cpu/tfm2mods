param([ValidateSet('old', 'new')] [string] $To)
[Console]::OutputEncoding = [Text.Encoding]::UTF8
# 1호기 mig080b: custom_playoffs dll 을 v0.2.4(마이그 빌드 · .bak_pre025) 또는 v0.2.5(C:\tfm2_stage\cpo025) 로 바꾼다 — A/B 비교용
$ErrorActionPreference = 'Stop'
$m = 'C:\tfm2_stage\mig080b\game\mods\tfm2_custom_playoffs'
if (Get-Process TeamfightManager2 -ErrorAction SilentlyContinue) { throw 'game is running' }
if ($To -eq 'old') {
  Copy-Item -LiteralPath "$m\tfm2_custom_playoffs.dll.bak_pre025" -Destination "$m\tfm2_custom_playoffs.dll" -Force
  Copy-Item -LiteralPath "$m\mod.mod_info.bak_pre025" -Destination "$m\mod.mod_info" -Force
} else {
  Copy-Item -LiteralPath 'C:\tfm2_stage\cpo025\tfm2_custom_playoffs.dll' -Destination "$m\tfm2_custom_playoffs.dll" -Force
  Copy-Item -LiteralPath 'C:\tfm2_stage\cpo025\mod.mod_info' -Destination "$m\mod.mod_info" -Force
}
"dll " + (Get-FileHash "$m\tfm2_custom_playoffs.dll").Hash.Substring(0, 16) + " ver " + ((Get-Content "$m\mod.mod_info" -Raw | ConvertFrom-Json).version)
