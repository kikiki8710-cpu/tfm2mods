param([int]$Key=0,[switch]$Probe,[int]$TimeoutSeconds=240,[string]$Ranges="0-1")
$ErrorActionPreference='Stop'
$taskRoot=Split-Path -Parent $PSScriptRoot
$gameFile='C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\TeamfightManager2.exe'
$saveFile='F:\claude\tfm2mods\tfm2_battle_lab\_tmp\subpc_saves\save_20261123_055607.data'
if($Key -lt 0 -or $Key -gt 9999){throw '검사 경기 키 범위 오류'}
if((Get-FileHash -LiteralPath $gameFile -Algorithm SHA256).Hash -ne '629609B59BA96A918FBAD40BA7BC5694A31A28F8E9FCCF3EC3E7156DF4CFD846'){throw '원본0.7.3 실행 파일 해시 불일치'}
$label=if($Probe){'probe'}else{'baseline'}
$name="fx_key${Key}_${label}"
$cache=Join-Path $taskRoot '_cache\fx_read';New-Item -ItemType Directory -Force -Path $cache | Out-Null
$env:TEMP=Join-Path $taskRoot '_tmp';$env:TMP=$env:TEMP
$env:LAB_SIM_N='1';$env:LAB_KEYS=[string]$Key;$env:LAB_REPEAT='1';$env:LAB_BP=''
$env:VR_READ_PROBE='0'
$env:VR_FX_RECORD='1'
$env:VR_FX=Join-Path $cache "key${Key}_fx.ndjson"
$env:VR_FX_RANGES=$Ranges
$env:VR_EXPORT=Join-Path $cache "key${Key}_${label}.ndjson"
$taskExe=Join-Path $taskRoot 'host_fx\target\release\battle_lab_host.exe'
$started=Start-Process -FilePath $taskExe -ArgumentList @(('"'+$saveFile+'"'),('"'+$gameFile+'"')) -WorkingDirectory $taskRoot -WindowStyle Hidden -PassThru -RedirectStandardOutput (Join-Path $taskRoot "_tmp\logs\${name}_stdout.txt") -RedirectStandardError (Join-Path $taskRoot "_tmp\logs\${name}_stderr.txt")
$ownedHandle=$started.Handle
@{key=$Key;probe=$Probe.IsPresent;PID=$started.Id;timeout=$TimeoutSeconds;hostSHA256=(Get-FileHash -LiteralPath $taskExe -Algorithm SHA256).Hash.ToLowerInvariant();time=(Get-Date -Format 'yyyy-MM-dd HH:mm:ss');hook=$false;bytePatch=$false;output=$env:VR_EXPORT} | ConvertTo-Json | Set-Content -Encoding UTF8 -LiteralPath (Join-Path $taskRoot "_tmp\logs\${name}_conditions.json")
Write-Output "독립 재생기 읽기 검사 · key=$Key · $label · 직접 시작한 PID=$($started.Id) · 제한${TimeoutSeconds}초"
$watch=[Diagnostics.Stopwatch]::StartNew()
while(-not $started.WaitForExit(1000)){if($watch.Elapsed.TotalSeconds -gt $TimeoutSeconds){if(-not $started.HasExited){Stop-Process -Id $started.Id};throw '읽기 검사 시간 초과: 직접 시작한 PID만 종료'} }
$started.WaitForExit();if($started.ExitCode -ne 0){throw "읽기 검사 종료코드=$($started.ExitCode)"}
$lastLine=Get-Content -LiteralPath $env:VR_EXPORT -Encoding UTF8 -Tail 1
if($lastLine -notmatch '^\{"type":"result"'){throw '완주 결과 footer가 없음: 계측 오류를 완료로 처리하지 않습니다.'}
$result=$lastLine | ConvertFrom-Json
if($result.type -ne 'result' -or $result.frames -lt 1){throw '완주 결과 footer가 없음: 계측 오류를 완료로 처리하지 않습니다.'}
if(-not (Select-String -LiteralPath (Join-Path $taskRoot "_tmp\logs\${name}_stdout.txt") -Pattern '^RESULT PASS$' -Quiet)){throw '독립 재생기의 기본 재현 검사 실패'}
Write-Output "독립 재생기 읽기 검사 프로세스 완료 · key=$Key · $label"
