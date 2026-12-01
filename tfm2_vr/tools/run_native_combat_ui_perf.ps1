param([int]$Seconds=600)
$ErrorActionPreference='Stop'
$taskRoot=Split-Path -Parent $PSScriptRoot
if($Seconds -lt 25 -or $Seconds -gt 600){throw '성능 검사 시간은25~600초'}
if(@(Get-CimInstance Win32_Process -Filter "Name = 'tfm2_vr_viewer.exe'").Count -gt 0){throw '다른 뷰어 실행 중: 독립 성능 검사 보류'}
$taskExe=Join-Path $taskRoot 'native\target_next\release\tfm2_vr_viewer.exe'
$env:TEMP=Join-Path $taskRoot '_tmp';$env:TMP=$env:TEMP
$label="combat_ui$Seconds"
$arguments=@('--desktop','--headset-pair','--soak-seconds',[string]$Seconds,'--perf-label',$label)
@{SHA256=(Get-FileHash -LiteralPath $taskExe -Algorithm SHA256).Hash.ToLowerInvariant();arguments=$arguments;renderSize=@(2285,2464);MSAA=4;time=(Get-Date -Format 'yyyy-MM-dd HH:mm:ss');actualSession=$false} | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $taskRoot "_tmp\logs\native_perf_${label}_conditions.json") -Encoding UTF8
$started=Start-Process -FilePath $taskExe -ArgumentList $arguments -WorkingDirectory $taskRoot -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $taskRoot "_tmp\logs\native_perf_${label}_run.txt") -RedirectStandardError (Join-Path $taskRoot "_tmp\logs\native_perf_${label}_stderr.txt")
$ownedHandle=$started.Handle;$clock=[Diagnostics.Stopwatch]::StartNew();$lastCheck=0
Write-Output "전투 UI 두 눈 검사 시작 · 직접 시작한 PID=$($started.Id) · ${Seconds}초"
while(-not $started.WaitForExit(1000)){
 if($clock.Elapsed.TotalSeconds-$lastCheck -ge 5){$lastCheck=$clock.Elapsed.TotalSeconds;if(@(Get-CimInstance Win32_Process -Filter "Name = 'tfm2_vr_viewer.exe'" | Where-Object {$_.ProcessId -ne $started.Id}).Count -gt 0){if(-not $started.HasExited){Stop-Process -Id $started.Id};throw '다른 뷰어 실행 감지: 직접 시작한 검사 PID만 중단. 사용자 뷰어 유지.'}}
 if($clock.Elapsed.TotalSeconds -gt $Seconds+60){if(-not $started.HasExited){Stop-Process -Id $started.Id};throw '직접 시작한 전투 UI 검사 시간 초과'}
}
$started.WaitForExit();if($started.ExitCode -ne 0){throw "자체 검사 종료코드=$($started.ExitCode)"}
Write-Output "전투 UI 두 눈 검사 완료 · ${Seconds}초 · $([Math]::Round($clock.Elapsed.TotalSeconds,3))초 경과"
