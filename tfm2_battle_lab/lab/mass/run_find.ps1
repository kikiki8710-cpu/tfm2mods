param([int]$Seeds = 10, [int]$Par = 12, [string]$M = 'C:\Users\jungs\AppData\Local\Temp\claude\s\600266908654\scratchpad\mass')
# scene search (12-09): T condition (top flash+teleport) with dodge/miss logs, no frames
$tp = 'flash+teleport,flash+ghost,flash+barrier,flash+heal,flash+exhaust'
$jobs = @()
foreach ($k in 5, 6, 7) { foreach ($s in 1..$Seeds) { foreach ($t in 0, 1) {
  $jobs += , @('-Key', $k, '-Seed', "$s", '-Name', "F_${k}_${s}_$t", '-Team', "$t", '-Set', $tp)
} } }
"total $($jobs.Count) games, par $Par"
$run = @(); $t0 = Get-Date
foreach ($j in $jobs) {
  while (($run | Where-Object { -not $_.HasExited }).Count -ge $Par) { Start-Sleep -Milliseconds 300 }
  $run = @($run | Where-Object { -not $_.HasExited })
  $run += Start-Process powershell -ArgumentList (@('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "$M\one.ps1") + $j) -WindowStyle Hidden -PassThru
}
$run | ForEach-Object { $_.WaitForExit() }
"done $([int]((Get-Date) - $t0).TotalSeconds)s"
