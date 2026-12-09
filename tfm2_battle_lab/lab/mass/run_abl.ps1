param([int]$Seeds = 25, [int]$Par = 12)
# ablation: one spell only for all positions, spell team only (LAB_SPELLS_TEAM)
$m = 'C:\Users\jungs\AppData\Local\Temp\claude\s\600266908654\scratchpad\mass'
$conds = [ordered]@{ Z = 'x'; F = 'flash'; H = 'heal'; B = 'barrier'; P = 'ignite'; X = 'exhaust'; S = 'ghost' }
$jobs = @()
foreach ($k in 5, 6, 7) { foreach ($s in 1..$Seeds) { foreach ($t in 0, 1) { foreach ($c in $conds.Keys) {
  $sp = $conds[$c]; $set = (@($sp) * 5) -join ','
  $jobs += , @('-Key', $k, '-Seed', "$s", '-Name', "A${c}_${k}_${s}_$t", '-Team', "$t", '-Set', $set, '-Cfg', "$m\ghost_off.jsonc")
} } } }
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
