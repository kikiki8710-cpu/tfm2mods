param([int]$TimeoutSeconds=90)
$ErrorActionPreference='Stop'
$taskRoot=Split-Path -Parent $PSScriptRoot
if(@(Get-CimInstance Win32_Process -Filter "Name = 'tfm2_vr_viewer.exe'").Count -gt 0){throw '다른 뷰어 실행 중: 별도 시연 검사를 보류합니다.'}
$taskExe=Join-Path $taskRoot 'native\target_next\release\tfm2_vr_viewer.exe'
$env:TEMP=Join-Path $taskRoot '_tmp';$env:TMP=$env:TEMP
$started=Start-Process -FilePath $taskExe -ArgumentList @('--effect-demo-compare') -WorkingDirectory $taskRoot -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $taskRoot '_tmp\logs\effect_demo_run.txt') -RedirectStandardError (Join-Path $taskRoot '_tmp\logs\effect_demo_stderr.txt')
$ownedHandle=$started.Handle
@{SHA256=(Get-FileHash -LiteralPath $taskExe -Algorithm SHA256).Hash.ToLowerInvariant();PID=$started.Id;mode='--effect-demo-compare';timeout=$TimeoutSeconds;actualSession=$false;time=(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')} | ConvertTo-Json | Set-Content -Encoding UTF8 -LiteralPath (Join-Path $taskRoot '_tmp\logs\effect_demo_run_conditions.json')
Write-Output "별도 오프스크린 시연 시작 · 직접 시작한 PID=$($started.Id)"
$watch=[Diagnostics.Stopwatch]::StartNew()
while(-not $started.WaitForExit(1000)){
 if($watch.Elapsed.TotalSeconds -gt $TimeoutSeconds){if(-not $started.HasExited){Stop-Process -Id $started.Id};throw '시연 시간 제한: 직접 시작한 PID만 종료했습니다.'}
}
$started.WaitForExit()
if($started.ExitCode -ne 0){throw "별도 시연 종료코드=$($started.ExitCode)"}
Write-Output '별도 오프스크린 시연 완료'
