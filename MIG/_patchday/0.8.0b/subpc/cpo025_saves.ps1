[Console]::OutputEncoding = [Text.Encoding]::UTF8
# 1호기 mig080b: 세이브 안에 custom_playoffs 국내 규칙(playoffs.v1.<LC>) 키가 있는지 찾는다(읽기만)
$st = 'C:\tfm2_stage\mig080b'
$dir = "$st\profile\TeamSamoyed\TeamfightManager2\data"
$needle = [Text.Encoding]::ASCII.GetBytes('playoffs.v1.')
Get-ChildItem $dir -Filter 'save_*.data' | Where-Object { $_.LastWriteTime -gt (Get-Date '2026-11-28') } | Sort-Object LastWriteTime | ForEach-Object {
  $b = [IO.File]::ReadAllBytes($_.FullName)
  $s = [Text.Encoding]::ASCII.GetString($b)
  $hits = [regex]::Matches($s, 'playoffs\.v1\.(\d+)') | ForEach-Object { $_.Groups[1].Value } | Select-Object -Unique
  $cups = [regex]::Matches($s, 'cups\.v1\.(\d+)') | ForEach-Object { $_.Groups[1].Value } | Select-Object -Unique
  $head = -join ($b[0..3] | ForEach-Object { '{0:x2}' -f $_ })
  '{0,-34} {1} head={2} league={3} cup={4}' -f $_.Name, $_.LastWriteTime.ToString('MM-dd HH:mm'), $head, ($hits -join ','), ($cups -join ',')
}
