[Console]::OutputEncoding = [Text.Encoding]::UTF8
# 2호기(subma): pc2_copy080.sh 다음. mods.json·base.json(창 모드)·실행 배치를 만들고 해시를 찍는다.
# 모드 목록 = 1호기 install080.ps1 과 같음(마이그 15 + 순수 5 · transfer_fix 는 salary_rework 와 배타라 끔)
$ErrorActionPreference = 'Stop'
$st = 'C:\tfm2_stage\mig080'
$g = "$st\game"
$mods = "$g\mods"
if (Get-Process TeamfightManager2 -ErrorAction SilentlyContinue) { throw 'game is running' }
$mig = 'tfm2_level_cap','tfm2_champion_exclude','tfm2_champ_pos_lock','banpick_view_plus','training_view_plus','facility_view_plus','custom_tier_assignment','tfm2_comptest_unlock','tfm2_elemental_serpen','tfm2_custom_playoffs','tfm2_transfer_fix','tfm2_salary_rework','tfm2_inhibitor','tfm2_cannon_minion','tfm2_detail_tactics'
$pure = 'roster_view_plus','coaching_staff_view_plus','recruitment_view_plus','tfm2_mod_order','Spectator_Chat'
$utf8 = New-Object Text.UTF8Encoding $false
$mj = "$g\config\game\mods.json"
$j = Get-Content $mj -Raw | ConvertFrom-Json
$j.enabled_mods = @(@($mig | Where-Object { $_ -ne 'tfm2_transfer_fix' }) + $pure)
$j.accepted_code_mod_warnings = @(@($j.accepted_code_mod_warnings) + $mig + $pure | Select-Object -Unique)
[IO.File]::WriteAllText($mj, ($j | ConvertTo-Json -Depth 10 -Compress), $utf8)
# VNC 캡처에 잡히도록 창 모드(Borderless 는 검은 화면 · 12-09 교훈)
$bj = "$g\config\game\base.json"
$b = Get-Content $bj -Raw | ConvertFrom-Json
$b.screen_mode = 'Windowed'; $b.width = 1600; $b.height = 900; $b.master_mute = $true
[IO.File]::WriteAllText($bj, ($b | ConvertTo-Json -Depth 10 -Compress), $utf8)
$bat = "@echo off`r`ncd /d `"$g`"`r`nset `"RUST_BACKTRACE=1`"`r`nTeamfightManager2.exe >`"$st\logs\stdout.txt`" 2>`"$st\logs\stderr.txt`"`r`necho exit %ERRORLEVEL% >>`"$st\logs\stderr.txt`"`r`n"
[IO.File]::WriteAllText("$st\run080.bat", $bat, [Text.Encoding]::ASCII)
'mods.json first byte ' + [IO.File]::ReadAllBytes($mj)[0] + ' / base.json ' + [IO.File]::ReadAllBytes($bj)[0]
$want = @{ 'TeamfightManager2.exe' = '7AA5B1308F7527B7DE09196EF351A5552546084D93130F5AF46EB0F6F779C794'; 'bundle.game_data' = 'FA041BC6C57354AD4061EB588DEAC4BD1F42B0BE5A27FC1171D19897EE9F669D' }
foreach ($k in $want.Keys) { $h = (Get-FileHash "$g\$k" -Algorithm SHA256).Hash; '{0} {1}' -f $k, $(if ($h -eq $want[$k]) { 'OK' } else { "MISMATCH $h" }) }
'base_version ' + (Get-Content "$g\mod-sdk-stable\base_version.txt" -Raw).Trim()
'top ' + ((Get-ChildItem $g | ForEach-Object Name) -join ',')
foreach ($m in $mig + $pure) {
  $i = "$mods\$m\mod.mod_info"
  if (-not (Test-Path $i)) { "{0,-24} MISSING mod_info" -f $m; continue }
  $v = (Get-Content $i -Raw -Encoding UTF8 | ConvertFrom-Json).version
  $f = "$mods\$m\$m.dll"
  if (Test-Path $f) { '{0,-24} v{1,-8} {2,9} {3} first={4:x2}' -f $m, $v, (Get-Item $f).Length, (Get-FileHash $f -Algorithm SHA256).Hash.Substring(0, 16), [IO.File]::ReadAllBytes($i)[0] }
  else { '{0,-24} v{1,-8} (dll 없음 · 자산 모드) first={2:x2}' -f $m, $v, [IO.File]::ReadAllBytes($i)[0] }
}
'illust files ' + @(Get-ChildItem "$mods\banpick_view_plus\illust" -Recurse -File).Count
Get-ChildItem "$env:APPDATA\TeamSamoyed\TeamfightManager2\data" | ForEach-Object { $_.Name + ' ' + $_.Length }
'C free GB ' + [math]::Round((Get-PSDrive C).Free / 1GB, 1)
