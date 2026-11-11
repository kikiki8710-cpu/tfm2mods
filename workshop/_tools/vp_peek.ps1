[Console]::OutputEncoding = [Text.Encoding]::UTF8
# 1호기 통합판 상태 보기 — 폴더 구성 · illust\raw 팩별 파일 수 · ? 그림 복사 여부 · 로그 끝부분
$d = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\mods\daram2_view_plus'
Get-ChildItem -LiteralPath $d | ForEach-Object { 'item ' + $_.Name }
$raw = Join-Path $d 'illust\raw'
if (Test-Path -LiteralPath $raw) {
  Get-ChildItem -LiteralPath $raw -Directory | ForEach-Object { 'pack ' + $_.Name + ' ' + (Get-ChildItem -LiteralPath $_.FullName -File -Recurse).Count }
}
'q_blue ' + (Test-Path -LiteralPath (Join-Path $raw 'User_Splash_Art\question_blue.png'))
Get-ChildItem -LiteralPath $d -Filter *.log | ForEach-Object { '== ' + $_.Name; Get-Content -LiteralPath $_.FullName -Encoding UTF8 | Select-String -Pattern 'illust|question|cache|raw|pack|일러|캐시|복사|banpick' | Select-Object -Last 25 | ForEach-Object { $_.Line } }
