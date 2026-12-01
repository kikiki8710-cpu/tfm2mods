param([switch]$Long)
$ErrorActionPreference='Stop'
$taskRoot=Split-Path -Parent $PSScriptRoot
Set-Location -LiteralPath $taskRoot
$env:TEMP=Join-Path $taskRoot '_tmp';$env:TMP=$env:TEMP
$taskExe=Join-Path $taskRoot 'native\target_next\release\tfm2_vr_viewer.exe'
$cases=if($Long){@(@{Label='before600';Seconds=600;Extra=@('--sync-hud')},@{Label='after600';Seconds=600;Extra=@()})}else{@(@{Label='sync_no_projectiles';Seconds=25;Extra=@('--sync-hud','--no-projectiles')},@{Label='sync_no_hud';Seconds=25;Extra=@('--sync-hud','--no-hud')},@{Label='async_scale1_msaa4';Seconds=25;Extra=@('--profile-scale','1','--profile-msaa','4')},@{Label='async_scale14_msaa1';Seconds=25;Extra=@('--profile-scale','1.4','--profile-msaa','1')},@{Label='async_scale1_msaa1';Seconds=25;Extra=@('--profile-scale','1','--profile-msaa','1')},@{Label='sync_paused';Seconds=25;Extra=@('--sync-hud','--paused')})}
foreach($case in $cases){
 if(@(Get-CimInstance Win32_Process -Filter "Name = 'tfm2_vr_viewer.exe'").Count -gt 0){throw '다른 뷰어가 실행 중이어서 격리 검사를 시작하지 않습니다.'}
 $label=$case.Label
 $arguments=@('--desktop','--headset-pair','--soak-seconds',[string]$case.Seconds,'--perf-label',$label)+$case.Extra
 $started=Start-Process -FilePath $taskExe -ArgumentList $arguments -WorkingDirectory $taskRoot -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $taskRoot "_tmp\logs\native_perf_${label}_run.txt") -RedirectStandardError (Join-Path $taskRoot "_tmp\logs\native_perf_${label}_stderr.txt")
 $ownedHandle=$started.Handle
 Write-Output "격리 검사 시작: $label · 직접 시작한 PID=$($started.Id) · $($case.Seconds)초"
 $clock=[Diagnostics.Stopwatch]::StartNew();$lastCheck=0.0
 while(-not $started.WaitForExit(1000)){
  if($clock.Elapsed.TotalSeconds-$lastCheck -ge 5){$lastCheck=$clock.Elapsed.TotalSeconds;$others=@(Get-CimInstance Win32_Process -Filter "Name = 'tfm2_vr_viewer.exe'" | Where-Object {$_.ProcessId -ne $started.Id});if($others.Count -gt 0){if(-not $started.HasExited){Stop-Process -Id $started.Id};throw '다른 뷰어 실행 감지: 직접 시작한 검사 PID만 중단. 사용자 뷰어 유지.'}}
  if($clock.Elapsed.TotalSeconds -gt $case.Seconds+60){if(-not $started.HasExited){Stop-Process -Id $started.Id};throw "자체 검사 $label 시간 제한 종료"}
 }
 $started.WaitForExit();if($started.ExitCode -ne 0){throw "자체 검사 $label 종료코드=$($started.ExitCode)"}
 Write-Output "격리 검사 완료: $label · $([Math]::Round($clock.Elapsed.TotalSeconds,3))초"
}
