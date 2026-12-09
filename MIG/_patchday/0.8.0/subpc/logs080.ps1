param([int]$Tail = 12, [string]$Since = '', [string]$Pattern = '')
[Console]::OutputEncoding = [Text.Encoding]::UTF8
# 1호기 mig080: 기동 뒤 새로 쓰인 로그 파일 목록 + 각 파일 끝부분(-Pattern 이면 그 줄만)
$st = 'C:\tfm2_stage\mig080'
$t0 = if ($Since) { [datetime]$Since } else { (Get-Process TeamfightManager2 -ErrorAction SilentlyContinue | Select-Object -First 1).StartTime }
if (-not $t0) { $t0 = (Get-Date).AddHours(-1) }
$files = Get-ChildItem "$st\game\mods", "$st\logs", "$st\profile", "$st\local" -Recurse -File -ErrorAction SilentlyContinue | Where-Object { $_.LastWriteTime -gt $t0 -and $_.Extension -in '.log', '.txt', '' -and $_.Length -lt 50MB }
foreach ($f in $files) {
  '===== ' + $f.FullName.Replace($st, '') + ' (' + $f.Length + 'B ' + $f.LastWriteTime.ToString('HH:mm:ss') + ')'
  if ($Pattern) { Select-String -LiteralPath $f.FullName -Pattern $Pattern -Encoding UTF8 | Select-Object -Last $Tail | ForEach-Object Line }
  else { Get-Content -LiteralPath $f.FullName -Tail $Tail -Encoding UTF8 }
}
