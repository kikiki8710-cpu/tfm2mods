param([long]$Offset = 2762642, [string]$Out = 'C:\tfm2_stage\073\dt_run.txt')
# 상세전술 로그에서 Offset 바이트 이후(이번 기동분)만 잘라 저장 (읽기 전용)
$p = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\mods\tfm2_detail_tactics\detail_tactics.log'
$fs = [IO.File]::Open($p, 'Open', 'Read', 'ReadWrite')
try {
  $n = $fs.Length - $Offset
  if ($n -lt 0) { $Offset = 0; $n = $fs.Length }
  $buf = New-Object byte[] $n
  $null = $fs.Seek($Offset, 'Begin')
  $r = 0; while ($r -lt $n) { $k = $fs.Read($buf, $r, $n - $r); if ($k -le 0) { break }; $r += $k }
  [IO.File]::WriteAllBytes($Out, $buf)
  "len=$($fs.Length) wrote=$r"
} finally { $fs.Close() }
