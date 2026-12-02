# cfgrun.ps1 — 1호기에서 sr_core_share 설정 한 벌로 「2/05 복제 → 2/6 선발 화면」 날짜 진행을 돌리고 경과·게임 CPU 초를 잰다 (2026-12-02)
# 사용: powershell -File cfgrun.ps1 -Tag a -Reserve 2 -Los 0
# 전제: 협곡+sr_core_share 켜짐 · 게임 꺼진 상태. 끝나면 게임을 Alt+F4 로 끈다. 결과 줄: RESULT tag reserve los 경과초 CPU초 게임생존
param([string]$Tag = 'x', [int]$Reserve = 2, [int]$Los = 0)
$ErrorActionPreference = 'Continue'
$key = 'C:\Users\jungs\.ssh\subpc_ed25519'; $hostA = 'owner@192.168.11.59'
function Remote([string]$s) {
    $enc = [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($s))
    ssh -o BatchMode=yes -i $key $hostA "powershell -NoProfile -EncodedCommand $enc" 2>$null | ? { $_ -notmatch 'CLIXML|<Objs|</Objs' }
}
Set-Location $PSScriptRoot
Remote @"
`$m='C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\mods\sr_core_share'
`$c="`$m\sr_core_share.cfg"; `$t=[IO.File]::ReadAllText(`$c,[Text.Encoding]::UTF8)
`$t=`$t -replace '(?m)^sr_reserve_workers=\d+','sr_reserve_workers=$Reserve' -replace '(?m)^loscache=\d+','loscache=$Los'
if(`$t -notmatch '(?m)^loscache='){ `$t += "loscache=$Los``r``n" }
[IO.File]::WriteAllText(`$c,`$t,(New-Object Text.UTF8Encoding `$false))
Remove-Item "`$m\sr_core_share.log" -ErrorAction SilentlyContinue
"@ | Out-Null
python -X utf8 v.py "${Tag}_launch" k:win+r w:1.5 t:C:\tfm2_stage\sr074\run_err.bat w:0.5 k:enter w:40 m:1424,504 c:1424,504 w:3 s:900,600,down,8 w:1 p:"${Tag}_load" | Out-Null
# 화면에서 2026.02.05 행을 찾아 복제 → 새 복제본이 맨 위 → 그것을 불러온다
$y = [int](python find0205.py "shots\${Tag}_load.png")
for ($s = 0; $s -lt 8 -and $y -lt 0; $s++) { python -X utf8 v.py "${Tag}_sc" s:900,600,down,4 w:1 p:"${Tag}_load" | Out-Null; $y = [int](python find0205.py "shots\${Tag}_load.png") }
if ($y -lt 0) { "RESULT $Tag 2/05 행 못 찾음"; return }
python -X utf8 v.py "${Tag}_clone" m:1646,$($y*2) c:1646,$($y*2) w:4 p:"${Tag}_cl" | Out-Null
$y2 = [int](python find0205.py "shots\${Tag}_cl.png")
if ($y2 -ne 118) { "RESULT $Tag 복제본이 맨 위가 아님($y2)"; return }
python -X utf8 v.py "${Tag}_open" m:1756,236 c:1756,236 w:3 m:1140,744 c:1140,744 w:20 p:"${Tag}_home" | Out-Null
$cpu0 = [double](Remote "(Get-Process TeamfightManager2).CPU")
$t0 = Get-Date
python -X utf8 v.py "${Tag}_go" m:1806,1036 c:1806,1036 w:22 m:1806,1036 c:1806,1036 w:4 m:1344,376 c:1344,376 w:2 m:1806,1036 c:1806,1036 w:8 m:1806,1036 c:1806,1036 w:10 m:1806,1036 c:1806,1036 w:12 m:1806,1036 c:1806,1036 w:12 | Out-Null
python -X utf8 v.py "${Tag}_m" m:1806,1036 c:1806,1036 w:6 m:1806,1036 c:1806,1036 w:6 | Out-Null
$alive = 'up'; $done = $false
for ($i = 0; $i -lt 40; $i++) {
    python -X utf8 v.py "${Tag}_p" m:1806,1036 c:1806,1036 w:6 p:"${Tag}_p" | Out-Null
    $m = python -c "from PIL import Image,ImageStat; im=Image.open('shots/${Tag}_p.png').convert('L').crop((0,0,480,60)); print(round(ImageStat.Stat(im).mean[0],1))"
    if ([double]$m -gt 19 -and [double]$m -lt 21) { $done = $true; break }
    $alive = Remote "if(Get-Process TeamfightManager2 -EA 0){'up'}else{'down'}"
    if ($alive -ne 'up') { break }
}
$el = [int]((Get-Date) - $t0).TotalSeconds
$cpu1 = [double](Remote "(Get-Process TeamfightManager2 -EA 0).CPU")
$losLine = Remote "Get-Content 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\mods\sr_core_share\sr_core_share.log' -Encoding UTF8 | Select-String 'SCAN' | Select -Last 1 | % { `$_.Line.Substring([Math]::Max(0,`$_.Line.IndexOf('LOS'))) }"
"RESULT $Tag reserve=$Reserve los=$Los 경과=${el}s CPU=$([int]($cpu1-$cpu0))s 선발도착=$done 게임=$alive | $losLine"
python -X utf8 v.py "${Tag}_close" c:960,20 w:0.5 k:alt+f4 w:15 | Out-Null
