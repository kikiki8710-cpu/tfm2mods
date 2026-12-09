param([int]$Key, [string]$Seed, [string]$Team, [int]$Until, [string]$Id, [string]$Set = 'flash+teleport,flash+ghost,flash+barrier,flash+heal,flash+exhaust')
# one game with frames into the app's runs\<Id>\ (viewer: battle_lab.exe app)
$dir = "F:\claude\tfm2mods\tfm2_battle_lab\runs\$Id"
New-Item -ItemType Directory -Force $dir | Out-Null
$f = { param($n) ("$dir\$n" -replace '\\', '/') }
@("key $Key", "seed $Seed", "until $Until", ("frames 1 " + (& $f 'frames.bin')), ("out " + (& $f 'run.ndjson'))) -join "`n" | Set-Content -Encoding ascii "$dir\scenario.txt"
$env:LAB_SCENARIO = "$dir\scenario.txt"
foreach ($v in 'LAB_PROJLOG', 'LAB_SPELLS_CFG') { Remove-Item "Env:$v" -ErrorAction SilentlyContinue }
$env:LAB_SPELLS = '1'; $env:LAB_SPELLS_TEAM = $Team; $env:LAB_SPELLS_SET = $Set; $env:LAB_HOOKRET = '1'
$env:LAB_BP = '0xfbd7f0,0xf79e40,0x1052070,0x121f070,0x1f4ad50,0x1f3ba80,0x1f428a0,0x1051290,0x104e7c0,0xfa8780,0x10784f0,0x1086f90,0x1071870,0x1086140'
& F:\cache\battle_lab_tp\release\battle_lab_host.exe 'C:\Users\jungs\AppData\Local\Temp\claude\s\600266908654\scratchpad\bpcount\beta.data' *> "$dir\log.txt"
"$Id exit $LASTEXITCODE"
