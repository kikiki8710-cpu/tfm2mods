param([int]$TimeoutSeconds=90)
$ErrorActionPreference='Stop'
$taskRoot=Split-Path -Parent $PSScriptRoot
Set-Location -LiteralPath $taskRoot
$saveFile='F:\claude\tfm2mods\tfm2_battle_lab\_tmp\subpc_saves\save_20261123_055607.data'
$gameFile='C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\TeamfightManager2.exe'
$hostFile=Join-Path $taskRoot 'host\target_bullet\release\battle_lab_host.exe'
if((Get-FileHash -LiteralPath $gameFile -Algorithm SHA256).Hash -ne '629609B59BA96A918FBAD40BA7BC5694A31A28F8E9FCCF3EC3E7156DF4CFD846'){throw '게임0.7.3 정본 해시 불일치'}
New-Item -ItemType Directory -Force -Path (Join-Path $taskRoot '_cache\replay_v3') | Out-Null
$env:TEMP=Join-Path $taskRoot '_tmp';$env:TMP=$env:TEMP
$env:LAB_SIM_N='1';$env:LAB_KEYS='0';$env:LAB_REPEAT='1';$env:LAB_BP=''
$env:VR_EXPORT=Join-Path $taskRoot '_cache\replay_v3\match.ndjson'
$arguments=@(('"'+$saveFile+'"'),('"'+$gameFile+'"'))
$started=Start-Process -FilePath $hostFile -ArgumentList $arguments -WorkingDirectory $taskRoot -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $taskRoot '_tmp\logs\bullet_cooldown_export_stdout.txt') -RedirectStandardError (Join-Path $taskRoot '_tmp\logs\bullet_cooldown_export_stderr.txt')
$ownedHandle=$started.Handle
$started.Id | Set-Content -LiteralPath (Join-Path $taskRoot '_tmp\logs\bullet_cooldown_export_own_pid.txt')
$clock=[Diagnostics.Stopwatch]::StartNew()
Write-Output "독립 재생기 PID=$($started.Id) · 제한=${TimeoutSeconds}초 · 게임 진입점 실행 없음"
while(-not $started.WaitForExit(1000)){
 if($clock.Elapsed.TotalSeconds -ge $TimeoutSeconds){if(-not $started.HasExited){Stop-Process -Id $started.Id -ErrorAction Stop};throw "직접 시작한 재생기 PID=$($started.Id) 시간 제한 종료"}
}
$started.WaitForExit()
if($started.ExitCode -ne 0){throw "독립 재생기 종료코드=$($started.ExitCode)"}
Write-Output "투사체 쿨다운 추출 완료 · $([Math]::Round($clock.Elapsed.TotalSeconds,3))초"
