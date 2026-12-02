param([int]$Tail = 25, [string]$Since = '')
[Console]::OutputEncoding = [Text.Encoding]::UTF8
# 1호기 mig080b: 기동 뒤 새로 쓰인 로그 파일 목록 + 각 파일 끝부분
$st = 'C:\tfm2_stage\mig080b'
$t0 = if ($Since) { [datetime]$Since } else { (Get-Item "$st\run080b.bat").LastWriteTime }
$files = Get-ChildItem "$st\game\mods", "$st\logs", "$st\profile", "$st\local" -Recurse -File -ErrorAction SilentlyContinue | Where-Object { $_.LastWriteTime -gt $t0 -and $_.Extension -in '.log', '.txt', '' -and $_.Length -lt 50MB }
foreach ($f in $files) {
  '===== ' + $f.FullName.Replace($st, '') + ' (' + $f.Length + 'B ' + $f.LastWriteTime.ToString('HH:mm:ss') + ')'
  Get-Content -LiteralPath $f.FullName -Tail $Tail -Encoding UTF8
}
