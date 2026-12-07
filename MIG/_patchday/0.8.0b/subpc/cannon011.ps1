# PC1: tfm2_cannon_minion v0.1.1 (smaller cannon sprite) in-game check, 0.8.0b test folder + 0.7.4 Steam install.
# C:\tfm2_stage\cannon011\pkg080\tfm2_cannon_minion , pkg074\tfm2_cannon_minion = release packages (uploaded by scp)
#   install <080|074> : back up mods.json/view.json -> C:\tfm2_stage\cannon011\bak_<v>, copy cannon folder,
#                       test cfg (cannon every wave from 0:00), enabled_mods = [tfm2_cannon_minion] only
#   check   <080|074> : cannon status file + art files hash
#   restore <080|074> : keep status file, remove cannon folder, mods.json/view.json back (hash check)
param([ValidateSet('install', 'check', 'restore')][string]$Mode = 'check', [ValidateSet('080', '074')][string]$V = '080')
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$ErrorActionPreference = 'Stop'
$st = 'C:\tfm2_stage\cannon011'
if ($V -eq '080') { $g = 'C:\tfm2_stage\inhib080b\game' } else { $g = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2' }
$mc = "$g\mods\tfm2_cannon_minion"
$c = "$g\config\game"
$bak = "$st\bak_$V"
$u8 = New-Object Text.UTF8Encoding $false
function Get-Sha12($p) { if (Test-Path -LiteralPath $p) { (Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash.Substring(0, 12) } else { '-' } }
'game procs: ' + ((Get-CimInstance Win32_Process -Filter "Name='TeamfightManager2.exe'" | ForEach-Object { $_.ProcessId.ToString() + '@' + $_.ExecutablePath }) -join ' | ')
if ($Mode -eq 'install') {
    if (Get-CimInstance Win32_Process -Filter "Name='TeamfightManager2.exe'" | Where-Object { $_.ExecutablePath -like "$g\*" }) { throw 'this game copy is running' }
    if (Test-Path -LiteralPath $mc) { throw "$mc exists" }
    if (Test-Path -LiteralPath $bak) { throw "$bak exists (restore first)" }
    New-Item -ItemType Directory $bak | Out-Null
    Copy-Item -LiteralPath "$c\mods.json" "$bak\mods.json"
    Copy-Item -LiteralPath "$c\view.json" "$bak\view.json"
    robocopy "$st\pkg$V\tfm2_cannon_minion" $mc /E /R:0 /W:0 /NP /NFL /NDL /NJH /NJS | Out-Null
    if ($LASTEXITCODE -ge 8) { throw "robocopy rc=$LASTEXITCODE" }
    $cfg = "$mc\config\cannon_minion.cfg"
    $t = [IO.File]::ReadAllText($cfg)
    $t = $t -replace '(?m)^cannon_every_early = \d+', 'cannon_every_early = 1' -replace '(?m)^cannon_every_mid = \d+', 'cannon_every_mid = 1'
    [IO.File]::WriteAllText($cfg, $t, $u8)
    $j = [IO.File]::ReadAllText("$c\mods.json")
    $j = ([regex]'"enabled_mods"\s*:\s*\[[^\]]*\]').Replace($j, '"enabled_mods":["tfm2_cannon_minion"]', 1)
    if ($j -notmatch '"accepted_code_mod_warnings"\s*:\s*\[[^\]]*"tfm2_cannon_minion"') {
        $j = ([regex]'("accepted_code_mod_warnings"\s*:\s*\[)').Replace($j, '$1"tfm2_cannon_minion",', 1)
    }
    [IO.File]::WriteAllText("$c\mods.json", $j, $u8)
    $null = $j | ConvertFrom-Json
    'mods.json ' + $j
    'cfg: ' + ((Select-String -LiteralPath $cfg -Pattern '^cannon_every|^cannon_mid_min|^cannon_late_min' | ForEach-Object { $_.Line }) -join ' ; ')
}
if ($Mode -eq 'restore') {
    if (Get-CimInstance Win32_Process -Filter "Name='TeamfightManager2.exe'" | Where-Object { $_.ExecutablePath -like "$g\*" }) { throw 'this game copy is running' }
    if (-not (Test-Path -LiteralPath "$bak\mods.json")) { throw 'no backup' }
    New-Item -ItemType Directory -Force "$st\logs" | Out-Null
    foreach ($f in "$mc\cannon_minion_status.txt", "$mc\config\cannon_minion.cfg") { if (Test-Path -LiteralPath $f) { Copy-Item -LiteralPath $f ("$st\logs\${V}_" + (Split-Path $f -Leaf)) -Force; 'kept ' + $f } }
    Get-ChildItem "$g\mods" -Recurse -File -Include crash_log.txt, panic_log.txt -ErrorAction SilentlyContinue | Where-Object { $_.LastWriteTime -gt (Get-Item -LiteralPath $bak).CreationTime } | ForEach-Object { 'CRASH LOG ' + $_.FullName }
    if (Test-Path -LiteralPath $mc) { Remove-Item -LiteralPath $mc -Recurse -Force; 'removed cannon folder' }
    Copy-Item -LiteralPath "$bak\mods.json" "$c\mods.json" -Force
    if ((Get-Sha12 "$c\view.json") -ne (Get-Sha12 "$bak\view.json")) { Copy-Item -LiteralPath "$bak\view.json" "$c\view.json" -Force; 'view.json restored' }
    $ok = ((Get-Sha12 "$c\mods.json") -eq (Get-Sha12 "$bak\mods.json")) -and ((Get-Sha12 "$c\view.json") -eq (Get-Sha12 "$bak\view.json"))
    'restored same=' + $ok
    if ($ok) { Remove-Item -LiteralPath $bak -Recurse -Force; 'backup removed' }
}
'enabled ' + ([regex]::Match([IO.File]::ReadAllText("$c\mods.json"), '"enabled_mods"\s*:\s*\[[^\]]*\]').Value)
'cannon folder: dll ' + (Get-Sha12 "$mc\tfm2_cannon_minion.dll") + ' sheet ' + (Get-Sha12 "$mc\s\cm#sheet.png") + ' fanim ' + (Get-Sha12 "$mc\s\cm#anim.fanim")
if ($Mode -eq 'check' -and (Test-Path -LiteralPath "$mc\cannon_minion_status.txt")) { '--- cannon status'; Get-Content -LiteralPath "$mc\cannon_minion_status.txt" -Encoding UTF8 | Select-Object -First 30 }
