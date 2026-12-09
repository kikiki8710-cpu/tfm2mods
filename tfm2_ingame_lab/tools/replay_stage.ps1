# 계산기 경기 → 게임 다시보기 시험용 격리 사본 (2026-12-09 · 게임 0.8.0b 베타)
# 설치본·유저 세이브 폴더는 읽기만 한다. 사본에는 tfm2_ingame_lab(Replay 모드) 하나만 켠다.
#   - 경기 훅을 등록하는 모드가 하나라도 있으면 다시보기 결과가 계산기와 달라진다(훅 등록만으로 매 틱 난수 소비).
#   - APPDATA·LOCALAPPDATA 를 사본 안으로 돌려 유저 세이브·설정을 건드리지 않는다(1호기 setup080b.ps1 과 같은 방식).
# 사용: powershell -NoProfile -ExecutionPolicy Bypass -File replay_stage.ps1 -Dll <tfm2_ingame_lab.dll> -Save <세이브.data> -Imports <replay_import*.txt 폴더>
param(
    [Parameter(Mandatory)] [string] $Dll,
    [Parameter(Mandatory)] [string] $Save,
    [Parameter(Mandatory)] [string] $Imports,
    [string] $Stage = "F:\claude\tfm2\_tmp\replay_stage",
    [string] $Install = "C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2"
)
$ErrorActionPreference = "Stop"
$utf8 = New-Object System.Text.UTF8Encoding($false)
$game = Join-Path $Stage "game"
New-Item -ItemType Directory -Force $game, "$Stage\profile", "$Stage\local", "$Stage\logs" | Out-Null

# 1) 게임 본체(exe·번들·steam_api·config) — 모드·분석 산출물 폴더는 빼고
foreach ($f in "TeamfightManager2.exe", "bundle.game_data", "steam_api.dll", "steam_api64.dll") {
    & robocopy $Install $game $f /SJ /SL /NJH /NJS /NP /NFL /NDL | Out-Null
    if ($LASTEXITCODE -ge 8 -or ($LASTEXITCODE -band 0x10)) { throw "robocopy $f rc=$LASTEXITCODE" }
}
& robocopy "$Install\config" "$game\config" /E /SJ /SL /NJH /NJS /NP /NFL /NDL | Out-Null
if ($LASTEXITCODE -ge 8) { throw "robocopy config rc=$LASTEXITCODE" }
[IO.File]::WriteAllText("$game\steam_appid.txt", "3009300", $utf8)
$exeHash = (Get-FileHash "$game\TeamfightManager2.exe").Hash
"exe {0} {1}" -f (Get-Item "$game\TeamfightManager2.exe").Length, $exeHash.Substring(0, 16)

# 2) 모드 = tfm2_ingame_lab 하나 (cfg = Replay)
$mod = "$game\mods\tfm2_ingame_lab"
if (Test-Path "$game\mods") { Get-ChildItem "$game\mods" -Directory | Where-Object Name -ne "tfm2_ingame_lab" | ForEach-Object { throw "사본 mods 에 다른 모드가 있음: $($_.Name)" } }
New-Item -ItemType Directory -Force "$mod\config" | Out-Null
Copy-Item -LiteralPath $Dll "$mod\tfm2_ingame_lab.dll" -Force
Copy-Item -LiteralPath "F:\claude\tfm2mods\tfm2_ingame_lab\mod.mod_info" "$mod\mod.mod_info" -Force
[IO.File]::WriteAllText("$mod\config\ingame_lab.cfg", "Replay", $utf8)
Get-ChildItem "$mod\config" -Filter "replay_import*.txt" | Remove-Item
Get-ChildItem $Imports -Filter "replay_import*.txt" | ForEach-Object { Copy-Item -LiteralPath $_.FullName "$mod\config\$($_.Name)" }
"dll {0} {1} (원본 {2})" -f (Get-Item "$mod\tfm2_ingame_lab.dll").Length, (Get-FileHash "$mod\tfm2_ingame_lab.dll").Hash.Substring(0, 16), (Get-FileHash $Dll).Hash.Substring(0, 16)
"mod_info first byte {0:x2}" -f [IO.File]::ReadAllBytes("$mod\mod.mod_info")[0]
"imports " + ((Get-ChildItem "$mod\config" -Filter "replay_import*.txt").Name -join ", ")

# 3) mods.json = ingame_lab 만 켬 (BOM 없음)
$mj = "$game\config\game\mods.json"
$j = Get-Content $mj -Raw | ConvertFrom-Json
$j.enabled_mods = @("tfm2_ingame_lab")
if ($j.accepted_code_mod_warnings -notcontains "tfm2_ingame_lab") { $j.accepted_code_mod_warnings += "tfm2_ingame_lab" }
[IO.File]::WriteAllText($mj, ($j | ConvertTo-Json -Depth 10 -Compress), $utf8)
"mods.json enabled = " + ((Get-Content $mj -Raw | ConvertFrom-Json).enabled_mods -join ",") + " first byte " + ("{0:x2}" -f [IO.File]::ReadAllBytes($mj)[0])

# 4) 세이브 사본 하나만 (사본 프로필)
$data = "$Stage\profile\TeamSamoyed\TeamfightManager2\data"
New-Item -ItemType Directory -Force $data | Out-Null
Copy-Item -LiteralPath $Save (Join-Path $data (Split-Path $Save -Leaf)) -Force
"save {0} {1}" -f (Split-Path $Save -Leaf), (Get-FileHash $Save).Hash.Substring(0, 16)

# 5) 실행 bat (Steam 없이 · 사본 프로필)
$bat = "@echo off`r`ncd /d `"$game`"`r`nset `"APPDATA=$Stage\profile`"`r`nset `"LOCALAPPDATA=$Stage\local`"`r`nset `"RUST_BACKTRACE=1`"`r`nTeamfightManager2.exe >`"$Stage\logs\stdout.txt`" 2>`"$Stage\logs\stderr.txt`"`r`necho exit %ERRORLEVEL% >>`"$Stage\logs\stderr.txt`"`r`n"
[IO.File]::WriteAllText("$Stage\run_replay_stage.bat", $bat, [Text.Encoding]::ASCII)
"run = $Stage\run_replay_stage.bat"
