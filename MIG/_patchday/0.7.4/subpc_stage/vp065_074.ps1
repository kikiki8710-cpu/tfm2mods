param([string]$Mode = 'check')  # check / install / restore
# PC1 (game 0.7.4 Steam folder): banpick_view_plus v0.6.5 (0.7.4 build) in-game check, 2026-12-04.
# install: back up files the zip overwrites -> extract C:\tfm2_stage\vp065_074\banpick_view_plus.zip over mods\
#          + bp_diag.flag + mods.json enabled = banpick_view_plus, leefs_variety2 (mod champions planemage/tale)
# restore: mods.json back, bp_diag.flag off. The 0.6.5 files stay installed (old files kept in before\).
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$ErrorActionPreference = 'Stop'
$g = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2'
$s = 'C:\tfm2_stage\vp065_074'
$m = "$g\mods\banpick_view_plus"
$mj = "$g\config\game\mods.json"
$bak = "$mj.bak_vp065_20261204"
$zip = "$s\banpick_view_plus.zip"
'running: ' + ((Get-Process TeamfightManager2, steam -ErrorAction SilentlyContinue).Name -join ', ')
'base ' + (Get-Content "$g\mod-sdk-stable\base_version.txt")
if ($Mode -ne 'check' -and (Get-Process TeamfightManager2 -ErrorAction SilentlyContinue)) { throw 'game is running' }
if ($Mode -eq 'install') {
  if (-not (Test-Path $bak)) { Copy-Item -LiteralPath $mj -Destination $bak }
  $before = "$s\before"
  if (Test-Path $before) { throw "$before exists (already installed?)" }
  New-Item -ItemType Directory $before | Out-Null
  Add-Type -AssemblyName System.IO.Compression.FileSystem
  $z = [IO.Compression.ZipFile]::OpenRead($zip)
  foreach ($e in $z.Entries) {
    if ($e.FullName.EndsWith('/')) { continue }
    $rel = $e.FullName.Substring('banpick_view_plus/'.Length).Replace('/', '\')
    $src = Join-Path $m $rel
    if (Test-Path -LiteralPath $src) {
      $dst = Join-Path $before $rel
      New-Item -ItemType Directory -Force (Split-Path $dst) | Out-Null
      Copy-Item -LiteralPath $src -Destination $dst
    }
  }
  $z.Dispose()
  & tar -xf $zip -C "$g\mods"
  if ($LASTEXITCODE -ne 0) { throw "tar rc=$LASTEXITCODE" }
  if (Test-Path "$m\debug.log") { Move-Item -LiteralPath "$m\debug.log" -Destination "$before\debug.log.old" }
  [IO.File]::WriteAllText("$m\bp_diag.flag", '1')
  $j = [IO.File]::ReadAllText($bak, (New-Object Text.UTF8Encoding($false))) | ConvertFrom-Json
  $j.enabled_mods = @('banpick_view_plus', 'leefs_variety2')
  $j.accepted_code_mod_warnings = @(@($j.accepted_code_mod_warnings) + 'banpick_view_plus' | Select-Object -Unique)
  [IO.File]::WriteAllText($mj, ($j | ConvertTo-Json -Depth 10 -Compress), (New-Object Text.UTF8Encoding($false)))
  'backed up: ' + ((Get-ChildItem $before -Recurse -File | ForEach-Object { $_.FullName.Substring($before.Length + 1) }) -join ', ')
}
if ($Mode -eq 'restore') {
  Copy-Item -LiteralPath $bak -Destination $mj -Force
  Remove-Item -LiteralPath "$m\bp_diag.flag" -ErrorAction SilentlyContinue
  'mods.json ' + (Get-FileHash $mj).Hash.Substring(0, 12) + ' = bak ' + (Get-FileHash $bak).Hash.Substring(0, 12)
}
'mods.json first ' + ('{0:x2}' -f [IO.File]::ReadAllBytes($mj)[0]) + ' enabled=' + ((Get-Content $mj -Raw | ConvertFrom-Json).enabled_mods -join ',')
foreach ($f in 'banpick_view_plus.dll', 'mod.mod_info', 'ui\layout\banpick\layout.ui', 'text\bvp.i18n') {
  $p = Join-Path $m $f
  '{0} {1} {2}' -f $f, (Get-Item -LiteralPath $p).Length, (Get-FileHash -LiteralPath $p).Hash.Substring(0, 16)
}
'mod_info first ' + ('{0:x2}' -f [IO.File]::ReadAllBytes("$m\mod.mod_info")[0]) + ' diag=' + (Test-Path "$m\bp_diag.flag")
'champ files leefs_variety2: ' + ((Get-ChildItem "$g\mods\leefs_variety2" -Recurse -File -Filter *.data_champion).Name -join ', ')
