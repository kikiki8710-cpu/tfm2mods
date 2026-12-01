param([int]$Seconds = 1500, [int]$Every = 30, [string]$Out = 'C:\tfm2_stage\share_test\memwatch.txt')
# 게임 메모리 감시(읽기 전용 · 2026-12-02 Claude): 작업 집합·전용(커밋)·core 모듈 수·CPU 를 주기적으로 한 줄씩
$end = (Get-Date).AddSeconds($Seconds)
$lastCpu = $null; $lastT = $null
while ((Get-Date) -lt $end) {
  $p = Get-Process TeamfightManager2 -ErrorAction SilentlyContinue | Select-Object -First 1
  if ($p) {
    $now = Get-Date
    $cpu = $p.CPU
    $cores = if ($lastCpu -ne $null) { [math]::Round(($cpu - $lastCpu) / ($now - $lastT).TotalSeconds, 2) } else { 0 }
    $lastCpu = $cpu; $lastT = $now
    $mods = @($p.Modules | Where-Object { $_.ModuleName -match '^core-' }).Count
    $os = Get-CimInstance Win32_OperatingSystem
    $line = '{0} pid={1} ws_mb={2} private_mb={3} core_modules={4} cpu_cores={5} free_mb={6}' -f $now.ToString('HH:mm:ss'), $p.Id, [int]($p.WorkingSet64 / 1MB), [int]($p.PrivateMemorySize64 / 1MB), $mods, $cores, [int]($os.FreePhysicalMemory / 1KB)
    Add-Content -Path $Out -Value $line -Encoding UTF8
  }
  Start-Sleep -Seconds $Every
}
