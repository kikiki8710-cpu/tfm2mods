# 1호기: 12-04 view_plus 0.6.5(진단판) / custom_playoffs 0.2.9 를 내 시험 폴더 inhib080b 에만 넣는다.
# C:\tfm2_stage\vp065.tar = vp065\(dll·mod_info) + leefs_variety2\(창작마당 3743143109 사본 · 모드 챔프 2종)
param([switch]$Execute)
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$ErrorActionPreference = 'Stop'
$st = 'C:\tfm2_stage\inhib080b'
$m = "$st\game\mods"
$tmp = 'C:\tfm2_stage\_vp065_in'
'running: ' + ((Get-Process TeamfightManager2 -ErrorAction SilentlyContinue).Name -join ', ')
if (-not $Execute) { return }
if (Get-Process TeamfightManager2 -ErrorAction SilentlyContinue) { throw 'game is running' }
if (Test-Path $tmp) { throw "$tmp exists" }
New-Item -ItemType Directory $tmp | Out-Null
tar -xf C:\tfm2_stage\vp065.tar -C $tmp
if ($LASTEXITCODE -ne 0) { throw "tar rc=$LASTEXITCODE" }
foreach ($id in 'banpick_view_plus', 'tfm2_custom_playoffs') {
    $d = "$m\$id\$id.dll"
    if (-not (Test-Path "$d.v_pre1204")) { Move-Item $d "$d.v_pre1204" }
    if (-not (Test-Path "$m\$id\mod.mod_info.v_pre1204")) { Move-Item "$m\$id\mod.mod_info" "$m\$id\mod.mod_info.v_pre1204" }
}
Copy-Item "$tmp\vp065\banpick_view_plus_diag.dll" "$m\banpick_view_plus\banpick_view_plus.dll"
Copy-Item "$tmp\vp065\bvp.mod_info" "$m\banpick_view_plus\mod.mod_info"
Copy-Item "$tmp\vp065\tfm2_custom_playoffs.dll" "$m\tfm2_custom_playoffs\tfm2_custom_playoffs.dll"
Copy-Item "$tmp\vp065\cpo.mod_info" "$m\tfm2_custom_playoffs\mod.mod_info"
if (Test-Path "$m\leefs_variety2") { throw 'leefs_variety2 exists' }
Move-Item "$tmp\leefs_variety2" "$m\leefs_variety2"
[IO.File]::WriteAllText("$m\banpick_view_plus\bp_diag.flag", '1')
Remove-Item "$m\banpick_view_plus\debug.log", "$m\banpick_view_plus\radar_dump.txt" -ErrorAction SilentlyContinue
$mj = "$st\game\config\game\mods.json"
Copy-Item $mj "$mj.v_pre1204" -Force
$j = Get-Content $mj -Raw | ConvertFrom-Json
$j.enabled_mods = @('banpick_view_plus', 'tfm2_custom_playoffs', 'leefs_variety2')
$j.accepted_code_mod_warnings = @(@($j.accepted_code_mod_warnings) + 'banpick_view_plus' + 'tfm2_custom_playoffs' | Select-Object -Unique)
[IO.File]::WriteAllText($mj, ($j | ConvertTo-Json -Depth 10 -Compress), (New-Object Text.UTF8Encoding $false))
'mods.json first byte ' + [IO.File]::ReadAllBytes($mj)[0] + ' enabled=' + ((Get-Content $mj -Raw | ConvertFrom-Json).enabled_mods -join ',')
foreach ($f in "$m\banpick_view_plus\banpick_view_plus.dll", "$m\tfm2_custom_playoffs\tfm2_custom_playoffs.dll") { (Split-Path $f -Leaf) + ' ' + (Get-Item $f).Length + ' ' + (Get-FileHash $f).Hash.Substring(0, 16) }
'leefs_variety2 files ' + (Get-ChildItem "$m\leefs_variety2" -Recurse -File).Count
Remove-Item $tmp -Recurse -Force
