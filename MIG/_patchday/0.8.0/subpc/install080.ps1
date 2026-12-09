[Console]::OutputEncoding = [Text.Encoding]::UTF8
# 1호기: C:\tfm2_stage\mig080\game\mods 에 0.8.0 마이그 모드를 깐다(setup080.ps1 다음). 설치본은 읽기만.
# 밴픽 일러스트(2.2GB)는 1호기 설치본에서 복사하고, 나머지는 _in\overlay080.tar 로 덮는다.
$ErrorActionPreference = 'Stop'
$inst = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2'
$st = 'C:\tfm2_stage\mig080'
$mods = "$st\game\mods"
if (Get-Process TeamfightManager2 -ErrorAction SilentlyContinue) { throw 'game is running' }
$mig = 'tfm2_level_cap','tfm2_champion_exclude','tfm2_champ_pos_lock','banpick_view_plus','training_view_plus','facility_view_plus','custom_tier_assignment','tfm2_comptest_unlock','tfm2_elemental_serpen','tfm2_custom_playoffs','tfm2_transfer_fix','tfm2_salary_rework','tfm2_inhibitor','tfm2_cannon_minion','tfm2_detail_tactics'
$pure = 'roster_view_plus','coaching_staff_view_plus','recruitment_view_plus','tfm2_mod_order','Spectator_Chat'
$ill = "$inst\mods\banpick_view_plus\illust"
if (Test-Path $ill) {
  & robocopy $ill "$mods\banpick_view_plus\illust" /E /SJ /SL /NJH /NJS /NP /NFL /NDL | Out-Null
  if ($LASTEXITCODE -ge 8) { throw "robocopy illust rc=$LASTEXITCODE" }
}
& tar -xf "$st\_in\overlay080.tar" -C $mods
if ($LASTEXITCODE -ne 0) { throw "tar rc=$LASTEXITCODE" }
# mods.json (BOM 없이) — 마이그 15 + 순수 5. 상호 배타: salary_rework 와 transfer_fix 는 같이 켜지 않는다(salary 우선, transfer 는 따로 시험)
$en = @($mig | Where-Object { $_ -ne 'tfm2_transfer_fix' }) + $pure
$mj = "$st\game\config\game\mods.json"
$j = Get-Content $mj -Raw | ConvertFrom-Json
$j.enabled_mods = $en
$acc = @($j.accepted_code_mod_warnings) + $mig + $pure | Select-Object -Unique
$j.accepted_code_mod_warnings = @($acc)
[IO.File]::WriteAllText($mj, ($j | ConvertTo-Json -Depth 10 -Compress), (New-Object Text.UTF8Encoding $false))
'mods.json first byte ' + [IO.File]::ReadAllBytes($mj)[0]
foreach ($m in $mig) {
  $f = "$mods\$m\$m.dll"; $i = "$mods\$m\mod.mod_info"
  $v = (Get-Content $i -Raw -Encoding UTF8 | ConvertFrom-Json).version
  '{0,-24} v{1,-8} {2,9} {3} first={4:x2}' -f $m, $v, (Get-Item $f).Length, (Get-FileHash $f -Algorithm SHA256).Hash.Substring(0, 16), [IO.File]::ReadAllBytes($i)[0]
}
'illust files ' + @(Get-ChildItem "$mods\banpick_view_plus\illust" -Recurse -File).Count
'enabled ' + ((Get-Content $mj -Raw | ConvertFrom-Json).enabled_mods -join ',')
