param([int]$Seeds = 50, [int]$Par = 12)
# top-only spell value (teleport vs ignite) + T with early-join limit 60s
$m = 'C:\Users\jungs\AppData\Local\Temp\claude\s\600266908654\scratchpad\mass'
$tp = 'flash+teleport,flash+ghost,flash+barrier,flash+heal,flash+exhaust'
$jobs = @()
foreach ($k in 5, 6, 7) { foreach ($s in 1..$Seeds) { foreach ($t in 0, 1) {
  $jobs += , @('-Key', $k, '-Seed', "$s", '-Name', "U_${k}_${s}_$t", '-Team', "$t", '-Set', $tp, '-Cfg', "$m\tp60.jsonc")
  $jobs += , @('-Key', $k, '-Seed', "$s", '-Name', "OT_${k}_${s}_$t", '-Team', "$t", '-Set', 'teleport,x,x,x,x')
  $jobs += , @('-Key', $k, '-Seed', "$s", '-Name', "OP_${k}_${s}_$t", '-Team', "$t", '-Set', 'ignite,x,x,x,x')
} } }
"total $($jobs.Count) games, par $Par"
$run = @(); $done = 0; $t0 = Get-Date
foreach ($j in $jobs) {
  $name = $j[5]
  if (Test-Path "$m\out\$name.ndjson") { if (Select-String -Path "$m\out\$name.ndjson" -Pattern '"t":"end"' -Quiet) { $done++; continue } }
  while (($run | Where-Object { -not $_.HasExited }).Count -ge $Par) { Start-Sleep -Milliseconds 300 }
  $run = @($run | Where-Object { -not $_.HasExited })
  $args2 = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "$m\one.ps1") + $j
  $run += Start-Process powershell -ArgumentList $args2 -WindowStyle Hidden -PassThru
  $done++
  if ($done % 100 -eq 0) { "$done / $($jobs.Count) $([int]((Get-Date) - $t0).TotalSeconds)s" }
}
$run | ForEach-Object { $_.WaitForExit() }
"done $([int]((Get-Date) - $t0).TotalSeconds)s"
