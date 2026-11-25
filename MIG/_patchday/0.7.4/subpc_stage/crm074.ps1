param([string]$Mode = 'install')
[Console]::OutputEncoding = [Text.Encoding]::UTF8
# 1호기 롤갤모드(community_reaction_mod) 재현용 진단판 — install: 폴더 만들고 켬 / update: dll 만 교체 / restore: mods.json 원복 + 폴더 제거(로그 회수)
$ErrorActionPreference = 'Stop'
$g = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2'
$s = 'C:\tfm2_stage\074\crm'
$mj = "$g\config\game\mods.json"
$bak = "$mj.bak_crm_20261125"
$d = "$g\mods\community_reaction_mod"
if (Get-Process TeamfightManager2 -ErrorAction SilentlyContinue) { throw 'game is running' }
if ($Mode -eq 'install') {
  if (Test-Path $d) { throw "already exists: $d" }
  if (-not (Test-Path $bak)) { Copy-Item -LiteralPath $mj -Destination $bak }
  New-Item -ItemType Directory $d | Out-Null
  Copy-Item "$s\community_reaction_mod.dll", "$s\mod.mod_info" $d
  $u = New-Object Text.UTF8Encoding($false)
  $j = [IO.File]::ReadAllText($mj, $u) | ConvertFrom-Json
  foreach ($k in 'enabled_mods', 'accepted_code_mod_warnings') { if ($j.$k -notcontains 'community_reaction_mod') { $j.$k = @($j.$k) + @('community_reaction_mod') } }
  [IO.File]::WriteAllText($mj, ($j | ConvertTo-Json -Depth 8 -Compress), $u)
  'enabled ' + ($j.enabled_mods -join ',')
} elseif ($Mode -eq 'update') {
  Copy-Item "$s\community_reaction_mod.dll" $d -Force
} else {
  New-Item -ItemType Directory -Force "$s\after" | Out-Null
  Get-ChildItem $d -File | Where-Object { $_.Extension -in '.log', '.js' } | ForEach-Object { Copy-Item $_.FullName "$s\after" -Force }
  if (@(Get-ChildItem $d -Recurse -Force | Where-Object { $_.Attributes -band [IO.FileAttributes]::ReparsePoint }).Count) { throw 'link inside' }
  Remove-Item -LiteralPath $d -Recurse -Force
  Copy-Item -LiteralPath $bak -Destination $mj -Force
  'mods.json ' + (Get-FileHash $mj).Hash.Substring(0, 12) + ' bak ' + (Get-FileHash $bak).Hash.Substring(0, 12) + ' removed ' + (-not (Test-Path $d))
}
if (Test-Path "$d\community_reaction_mod.dll") { 'dll ' + (Get-FileHash "$d\community_reaction_mod.dll").Hash.Substring(0, 12) }
'first ' + ('{0:x2}' -f [IO.File]::ReadAllBytes($mj)[0])
