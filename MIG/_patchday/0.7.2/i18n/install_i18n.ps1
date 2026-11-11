param([string]$Lang = 'en')
[Console]::OutputEncoding = [Text.Encoding]::UTF8
# 1호기 i18n 테스트 설치 — 바꿀 파일을 먼저 백업(이미 있으면 덮지 않음) → tar 풀기 → 게임 언어(base.json lang) 설정
$ErrorActionPreference = 'Stop'
$g = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2'
$s = 'C:\tfm2_stage\072'
$bak = Join-Path $s 'i18n_bak'
if (Get-Process TeamfightManager2 -ErrorAction SilentlyContinue) { throw 'game is running' }
$list = & tar -tf "$s\i18n_test.tar"
foreach ($rel in $list) {
  if ($rel.EndsWith('/')) { continue }
  $src = Join-Path $g ($rel -replace '/', '\')
  $dst = Join-Path $bak ($rel -replace '/', '\')
  if ((Test-Path -LiteralPath $src) -and -not (Test-Path -LiteralPath $dst)) {
    New-Item -ItemType Directory -Force (Split-Path $dst) | Out-Null
    Copy-Item -LiteralPath $src -Destination $dst
  }
}
& tar -xf "$s\i18n_test.tar" -C "$g"
if ($LASTEXITCODE -ne 0) { throw "tar rc=$LASTEXITCODE" }
foreach ($rel in $list) {
  if ($rel.EndsWith('/')) { continue }
  $p = Join-Path $g ($rel -replace '/', '\')
  '{0,-58} {1,9} {2}' -f $rel, (Get-Item -LiteralPath $p).Length, (Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash.Substring(0, 12)
}
$b = "$g\config\game\base.json"
$bb = "$b.bak_i18n_20261111"
if (-not (Test-Path $bb)) { Copy-Item -LiteralPath $b -Destination $bb }
$t = [IO.File]::ReadAllText($b, (New-Object Text.UTF8Encoding($false)))
$t2 = [regex]::Replace($t, '"lang"\s*:\s*"[^"]*"', ('"lang":"' + $Lang + '"'))
[IO.File]::WriteAllText($b, $t2, (New-Object Text.UTF8Encoding($false)))
'base.json lang=' + ([regex]::Match($t2, '"lang"\s*:\s*"([^"]*)"').Groups[1].Value) + ' first=' + ('{0:x2}' -f [IO.File]::ReadAllBytes($b)[0]) + ' bak=' + (Test-Path $bb)
