[Console]::OutputEncoding = [Text.Encoding]::UTF8
# 1호기 mig080b: custom_playoffs v0.2.5(0.8.0b 빌드) 올리기 — 업로드 폴더 C:\tfm2_stage\cpo025 의 dll·mod_info 를 복사
$ErrorActionPreference = 'Stop'
$st = 'C:\tfm2_stage\mig080b'
$m = "$st\game\mods\tfm2_custom_playoffs"
if (Get-Process TeamfightManager2 -ErrorAction SilentlyContinue) { throw 'game is running' }
if (-not (Test-Path "$m\tfm2_custom_playoffs.dll.bak_pre025")) {
  Copy-Item -LiteralPath "$m\tfm2_custom_playoffs.dll" -Destination "$m\tfm2_custom_playoffs.dll.bak_pre025"
  Copy-Item -LiteralPath "$m\mod.mod_info" -Destination "$m\mod.mod_info.bak_pre025"
}
Copy-Item -LiteralPath 'C:\tfm2_stage\cpo025\tfm2_custom_playoffs.dll' -Destination "$m\tfm2_custom_playoffs.dll" -Force
Copy-Item -LiteralPath 'C:\tfm2_stage\cpo025\mod.mod_info' -Destination "$m\mod.mod_info" -Force
"dll " + (Get-Item "$m\tfm2_custom_playoffs.dll").Length + " " + (Get-FileHash "$m\tfm2_custom_playoffs.dll").Hash
"mod_info first=" + ('{0:x2}' -f [IO.File]::ReadAllBytes("$m\mod.mod_info")[0]) + " " + ((Get-Content "$m\mod.mod_info" -Raw | ConvertFrom-Json).version)
