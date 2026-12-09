param([int]$Seeds = 30, [int]$Par = 8)
# 대량 시험(12-09): 한 팀만 주문(LAB_SPELLS_TEAM) · 조건
#   N  = 주문 없음(기준)
#   I  = 기본 배정(탑 점멸+점화) · 새 유체화 발동 끔
#   G  = 기본 배정 + 새 유체화 발동(합류 늦음·멂·기지 방어)
#   T  = 탑 점멸+텔레포트 + 새 유체화 발동
$m = 'C:\Users\jungs\AppData\Local\Temp\claude\s\600266908654\scratchpad\mass'
$def = 'flash+ignite,flash+ghost,flash+barrier,flash+heal,flash+exhaust'
$tp = 'flash+teleport,flash+ghost,flash+barrier,flash+heal,flash+exhaust'
$jobs = @()
foreach ($k in 5, 6, 7) { foreach ($s in 1..$Seeds) {
  $jobs += , @('-Key', $k, '-Seed', "$s", '-Name', "N_${k}_$s", '-Off')
  foreach ($t in 0, 1) {
    $jobs += , @('-Key', $k, '-Seed', "$s", '-Name', "I_${k}_${s}_$t", '-Team', "$t", '-Set', $def, '-Cfg', "$m\ghost_off.jsonc")
    $jobs += , @('-Key', $k, '-Seed', "$s", '-Name', "G_${k}_${s}_$t", '-Team', "$t", '-Set', $def)
    $jobs += , @('-Key', $k, '-Seed', "$s", '-Name', "T_${k}_${s}_$t", '-Team', "$t", '-Set', $tp)
  }
} }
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
  if ($done % 50 -eq 0) { "$done / $($jobs.Count) $([int]((Get-Date) - $t0).TotalSeconds)s" }
}
$run | ForEach-Object { $_.WaitForExit() }
"done $([int]((Get-Date) - $t0).TotalSeconds)s"
