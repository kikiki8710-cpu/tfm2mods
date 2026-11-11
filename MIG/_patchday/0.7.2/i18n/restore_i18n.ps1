[Console]::OutputEncoding = [Text.Encoding]::UTF8
# 1호기 i18n 테스트 원복 — 게임 언어(base.json) 백업본으로, 바꿨던 모드 파일은 i18n_bak 원본으로 되돌린다. 크래시 흔적도 본다.
$ErrorActionPreference = 'Stop'
$g = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2'
$s = 'C:\tfm2_stage\072'
$bak = Join-Path $s 'i18n_bak'
if (Get-Process TeamfightManager2 -ErrorAction SilentlyContinue) { throw 'game is running' }
$b = "$g\config\game\base.json"
Copy-Item -LiteralPath "$b.bak_i18n_20261111" -Destination $b -Force
'base.json lang=' + ([regex]::Match([IO.File]::ReadAllText($b), '"lang"\s*:\s*"([^"]*)"').Groups[1].Value) + ' = bak ' + ((Get-FileHash $b).Hash -eq (Get-FileHash "$b.bak_i18n_20261111").Hash)
$n = 0
Get-ChildItem $bak -Recurse -File | ForEach-Object {
  $rel = $_.FullName.Substring($bak.Length + 1)
  $dst = Join-Path $g $rel
  Copy-Item -LiteralPath $_.FullName -Destination $dst -Force
  if ((Get-FileHash -LiteralPath $_.FullName).Hash -ne (Get-FileHash -LiteralPath $dst).Hash) { 'MISMATCH ' + $rel } else { $n++ }
}
'restored ' + $n + ' files'
$since = [datetime]'2026-11-11 22:20'
Get-ChildItem "$g\mods" -Recurse -File -Include crash_log.txt, panic_log.txt, *_crash.txt -ErrorAction SilentlyContinue | Where-Object { $_.LastWriteTime -gt $since } | ForEach-Object { 'crash ' + $_.FullName }
Get-ChildItem 'C:\ProgramData\Microsoft\Windows\WER\ReportArchive' -Directory -ErrorAction SilentlyContinue | Where-Object { $_.Name -like '*Teamfight*' -and $_.LastWriteTime -gt $since } | ForEach-Object { 'WER ' + $_.Name }
Copy-Item -LiteralPath 'C:\Users\Owner\AppData\Roaming\TeamSamoyed\TeamfightManager2\data\log.log' -Destination "$s\log_i18n.log" -Force
'crash 검사 끝'
