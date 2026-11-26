param([string]$Mode = 'install')
[Console]::OutputEncoding = [Text.Encoding]::UTF8
# 창작마당 그림 촬영(2026-11-27) — 1호기를 영어 화면 + 창작마당과 같은 모드 이름으로 잠시 바꾼다.
#   install: 백업(mods.json·base.json·바꿀 mod_info 8개·세이브 2개) → mod_info 를 소스판(영어 이름)으로 → base.json lang=en
#            → mods.json enabled = 우리 모드를 앞으로 + Spectator_Chat 끔(창작마당에 안 올림 · 채팅 창이 화면을 가림)
#   restore: 전부 백업으로 되돌리고 해시 대조
$ErrorActionPreference = 'Stop'
$g = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2'
$s = 'C:\tfm2_stage\ws1127'
$b = "$s\bak"
$c = "$g\config\game"
$d = 'C:\Users\Owner\AppData\Roaming\TeamSamoyed\TeamfightManager2\data'
$u8 = New-Object Text.UTF8Encoding($false)
$mods = 'tfm2_mod_order', 'tfm2_detail_tactics', 'tfm2_champ_pos_lock', 'tfm2_elemental_serpen', 'tfm2_level_cap', 'tfm2_champion_exclude', 'tfm2_comptest_unlock', 'tfm2_transfer_fix'
$saves = 'save_20261125_231104.data', 'save_20261125_235512.data'
if (Get-Process TeamfightManager2 -ErrorAction SilentlyContinue) { throw 'game is running' }
function Get-Hash16($p) { (Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash.Substring(0, 16) }
$pairs = @(@("$c\mods.json", "$b\mods.json"), @("$c\base.json", "$b\base.json"))
foreach ($m in $mods) { $pairs += , @("$g\mods\$m\mod.mod_info", "$b\$m.mod_info") }
foreach ($v in $saves) { $pairs += , @("$d\$v", "$b\$v") }
if ($Mode -eq 'install') {
  New-Item -ItemType Directory -Force $b | Out-Null
  foreach ($p in $pairs) { if (-not (Test-Path -LiteralPath $p[1])) { Copy-Item -LiteralPath $p[0] -Destination $p[1] } }
  foreach ($p in $pairs) { if ((Get-Hash16 $p[0]) -ne (Get-Hash16 $p[1])) { throw ('backup differs: ' + $p[0]) } }
  'backup ok ' + $pairs.Count
  foreach ($m in $mods) {
    $src = "$s\mi\$m.mod_info"
    if ([IO.File]::ReadAllBytes($src)[0] -ne 0x7b) { throw "BOM/format $m" }
    Copy-Item -LiteralPath $src -Destination "$g\mods\$m\mod.mod_info" -Force
    $k = [IO.File]::ReadAllText("$g\mods\$m\mod.mod_info", $u8) | ConvertFrom-Json
    '{0,-24} v{1,-6} {2}' -f $m, $k.version, $k.name
  }
  $t = [IO.File]::ReadAllText("$c\base.json", $u8)
  $t = [regex]::Replace($t, '"lang"\s*:\s*"[^"]*"', '"lang":"en"')
  [IO.File]::WriteAllText("$c\base.json", $t, $u8)
  'base.json ' + ([regex]::Match($t, '"lang"\s*:\s*"[^"]*"')).Value
  $j = [IO.File]::ReadAllText("$c\mods.json", $u8) | ConvertFrom-Json
  $front = 'tfm2_mod_order', 'tfm2_detail_tactics', 'tfm2_champ_pos_lock', 'tfm2_elemental_serpen', 'tfm2_level_cap', 'tfm2_champion_exclude', 'tfm2_comptest_unlock'
  $rest = @($j.enabled_mods | Where-Object { $front -notcontains $_ -and $_ -ne 'Spectator_Chat' })
  $j.enabled_mods = @($front) + $rest
  [IO.File]::WriteAllText("$c\mods.json", ($j | ConvertTo-Json -Depth 8 -Compress), $u8)
  'enabled ' + ($j.enabled_mods -join ',')
  'mods.json first=' + ('{0:x2}' -f [IO.File]::ReadAllBytes("$c\mods.json")[0])
} else {
  foreach ($p in $pairs) {
    Copy-Item -LiteralPath $p[1] -Destination $p[0] -Force
    '{0,-40} same={1}' -f (Split-Path $p[0] -Leaf), ((Get-Hash16 $p[0]) -eq (Get-Hash16 $p[1]))
  }
  'mods.json ' + (Get-Hash16 "$c\mods.json")
  'base.json ' + ([regex]::Match([IO.File]::ReadAllText("$c\base.json", $u8), '"lang"\s*:\s*"[^"]*"')).Value
  Get-ChildItem $d -File | Where-Object { $_.LastWriteTime -gt (Get-Date).AddHours(-3) } | ForEach-Object { 'changed data ' + $_.Name + ' ' + $_.LastWriteTime }
}
