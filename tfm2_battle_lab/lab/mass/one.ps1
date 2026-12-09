param([int]$Key, [string]$Seed, [string]$Name, [string]$Team = '', [string]$Set = '', [string]$Cfg = '', [switch]$Off)
# 계산기 한 경기: 결과 ndjson = mass\out\<Name>.ndjson
$d = 'C:\Users\jungs\AppData\Local\Temp\claude\s\600266908654\scratchpad'
$m = "$d\mass"
$sc = "$m\sc\$Name.txt"
$lines = @("key $Key")
if ($Seed -ne '') { $lines += "seed $Seed" }
$lines += "out " + ("$m\out\$Name.ndjson" -replace '\\', '/')
$lines -join "`n" | Set-Content -Encoding ascii $sc
$env:LAB_SCENARIO = $sc
foreach ($v in 'LAB_PROJLOG', 'LAB_SPELLS', 'LAB_SPELLS_TEAM', 'LAB_SPELLS_SET', 'LAB_SPELLS_CFG') { Remove-Item "Env:$v" -ErrorAction SilentlyContinue }
if (-not $Off) {
  $env:LAB_SPELLS = '1'
  if ($Team -ne '') { $env:LAB_SPELLS_TEAM = $Team }
  if ($Set -ne '') { $env:LAB_SPELLS_SET = $Set }
  if ($Cfg -ne '') { $env:LAB_SPELLS_CFG = $Cfg }
}
$env:LAB_HOOKRET = '1'
$env:LAB_BP = '0xfdff00,0x117a580,0x1222580,0x118ccb0,0x1ca75f0,0x1c979a0,0x1ca68e0,0x12217b0,0x1218240,0xfca570,0x11678a0,0x1193cd0,0x115c240,0x115c500'
& F:\cache\battle_lab_tp\release\battle_lab_host.exe "$d\bpcount\beta.data" *> "$m\log\$Name.txt"
exit $LASTEXITCODE
