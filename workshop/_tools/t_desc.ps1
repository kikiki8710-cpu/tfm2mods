param([string]$Desc, [string]$Name = '')
[Console]::OutputEncoding = [Text.Encoding]::UTF8
# 1호기 시험(2026-11-12) — tfm2_mod_order mod.mod_info 의 description(·name)만 바꾼다. 원본 = t_072b.ps1 이 만든 .bak_i18ntest_20261112 (restore 가 되돌린다)
$ErrorActionPreference = 'Stop'
$mo = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\mods\tfm2_mod_order\mod.mod_info'
if (-not (Test-Path -LiteralPath "$mo.bak_i18ntest_20261112")) { throw 'no backup' }
$u8 = New-Object Text.UTF8Encoding($false)
$j = [IO.File]::ReadAllText($mo, $u8) | ConvertFrom-Json
$j.description = $Desc
if ($Name) { $j.name = $Name }
[IO.File]::WriteAllText($mo, ($j | ConvertTo-Json -Depth 8 -Compress), $u8)
'name=' + $j.name + ' / desc=' + $j.description
