param([string]$Mode = 'install')
[Console]::OutputEncoding = [Text.Encoding]::UTF8
# 1호기 시험(2026-11-12) — install_i18n.ps1(영어·i18n dll) 다음에 돌린다.
#   ① 세르펜: 수정 dll + 영어 툴팁 문구 덮어쓰기(mod.override_info · text\serpen_object.i18n — 새 파일)
#   ② mod_info 이름·설명에 i18n 키를 넣으면 모드 메뉴가 풀어 주는지(tfm2_mod_order 의 mod.mod_info 를 잠시 바꿈)
# restore: ①의 새 파일 2개 삭제 · ②의 mod_info 원복 (세르펜 dll 은 restore_i18n.ps1 이 원본으로 되돌린다)
$ErrorActionPreference = 'Stop'
$g = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2'
$s = 'C:\tfm2_stage\072\t072b'
$sd = "$g\mods\tfm2_elemental_serpen"
$mo = "$g\mods\tfm2_mod_order\mod.mod_info"
$moBak = "$mo.bak_i18ntest_20261112"
$u8 = New-Object Text.UTF8Encoding($false)
if (Get-Process TeamfightManager2 -ErrorAction SilentlyContinue) { throw 'game is running' }
if ($Mode -eq 'install') {
  if (Test-Path -LiteralPath "$sd\mod.override_info") { throw 'serpen mod.override_info already exists' }
  Copy-Item -LiteralPath "$s\tfm2_elemental_serpen.dll" -Destination "$sd\tfm2_elemental_serpen.dll" -Force
  Copy-Item -LiteralPath "$s\mod.override_info" -Destination "$sd\mod.override_info"
  Copy-Item -LiteralPath "$s\serpen_object.i18n" -Destination "$sd\text\serpen_object.i18n"
  foreach ($f in "$sd\tfm2_elemental_serpen.dll", "$sd\mod.override_info", "$sd\text\serpen_object.i18n") {
    '{0} {1} {2} first={3:x2}' -f (Split-Path $f -Leaf), (Get-Item -LiteralPath $f).Length, (Get-FileHash -LiteralPath $f).Hash.Substring(0, 12), [IO.File]::ReadAllBytes($f)[0]
  }
  if (-not (Test-Path -LiteralPath $moBak)) { Copy-Item -LiteralPath $mo -Destination $moBak }
  $j = [IO.File]::ReadAllText($mo, $u8) | ConvertFrom-Json
  $j.name = '#asset/base/text/ui?main.champion_info.reset_tier'
  $j.description = '#asset/base/text/object?serpen.buff_desc'
  [IO.File]::WriteAllText($mo, ($j | ConvertTo-Json -Depth 8 -Compress), $u8)
  'mod_order name=' + $j.name + ' / first=' + ('{0:x2}' -f [IO.File]::ReadAllBytes($mo)[0])
} elseif ($Mode -eq 'text') {
  # 덮어쓰기 문구만 다시 올림(스테이지 → 세르펜 text 폴더)
  Copy-Item -LiteralPath "$s\serpen_object.i18n" -Destination "$sd\text\serpen_object.i18n" -Force
  $f = "$sd\text\serpen_object.i18n"
  '{0} {1} {2} first={3:x2}' -f (Split-Path $f -Leaf), (Get-Item -LiteralPath $f).Length, (Get-FileHash -LiteralPath $f).Hash.Substring(0, 12), [IO.File]::ReadAllBytes($f)[0]
} else {
  foreach ($f in "$sd\mod.override_info", "$sd\text\serpen_object.i18n") {
    if (Test-Path -LiteralPath $f) { Remove-Item -LiteralPath $f -Force; 'removed ' + (Split-Path $f -Leaf) }
  }
  if (Test-Path -LiteralPath $moBak) {
    Copy-Item -LiteralPath $moBak -Destination $mo -Force
    'mod_order restored = ' + ((Get-FileHash -LiteralPath $mo).Hash -eq (Get-FileHash -LiteralPath $moBak).Hash)
    Remove-Item -LiteralPath $moBak -Force
  }
}
