# 0.7.3 Tank (ABI 11) - sdk_073_stable switch. main session 2026-11-18
# (ASCII only: PowerShell 5.1 reads BOM-less .ps1 as the ANSI code page)
# deploy set  = 4 mods with Tank code changes -> cargo build --release -> deploy_stable.py -> artifact vs deployed SHA256
# compile set = view_plus family whose Cargo path moved to sdk_073 (daram2_view_plus links them) -> build only, NO deploy
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
$root = 'F:\claude\tfm2mods'
$logdir = Join-Path $root 'MIG\_patchday\0.7.3\build_tank'
New-Item -ItemType Directory -Force $logdir | Out-Null
$gameMods = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\mods'
$deploy = 'tfm2_champion_exclude','tfm2_champ_pos_lock','training_view_plus','custom_tier_assignment'
$compile = 'banpick_view_plus','facility_view_plus','roster_view_plus','coaching_staff_view_plus','recruitment_view_plus','daram2_view_plus'
if (Get-Process | Where-Object { $_.ProcessName -like 'TeamfightManager*' }) { 'GAME RUNNING - abort'; exit 2 }
$fail = 0
foreach ($m in $compile) {
    Push-Location (Join-Path $root $m)
    cmd /c "cargo build --release > `"$logdir\$m.log`" 2>&1"
    $code = $LASTEXITCODE
    Pop-Location
    if ($code -ne 0) { "BUILD FAIL  $m  (cargo $code) -> $logdir\$m.log"; $fail++ } else { "compile OK  $m  (not deployed)" }
}
foreach ($m in $deploy) {
    Push-Location (Join-Path $root $m)
    cmd /c "cargo build --release > `"$logdir\$m.log`" 2>&1"
    $code = $LASTEXITCODE
    Pop-Location
    if ($code -ne 0) { "BUILD FAIL  $m  (cargo $code) -> $logdir\$m.log"; $fail++; continue }
    $dll = Get-ChildItem (Join-Path $root "$m\target\release") -Filter *.dll | Sort-Object LastWriteTime -Descending | Select-Object -First 1
    $dep = python -X utf8 (Join-Path $root 'deploy_stable.py') $m --dll $dll.FullName 2>&1
    $dep | Out-File -Encoding utf8 "$logdir\$m.deploy.log"
    $ok = $dep | Select-String '^OK: deployed'
    $dst = Join-Path $gameMods "$m\$m.dll"
    $h1 = (Get-FileHash $dll.FullName -Algorithm SHA256).Hash
    $h2 = 'NONE'
    if (Test-Path $dst) { $h2 = (Get-FileHash $dst -Algorithm SHA256).Hash }
    $it = Get-Item $dst -ErrorAction SilentlyContinue
    $same = 'SHA256 MATCH'
    if ($h1 -ne $h2) { $same = 'SHA256 MISMATCH'; $fail++ }
    $dtag = 'deploy OK'
    if (-not $ok) { $dtag = 'NO deploy line'; $fail++ }
    $ts = $it.LastWriteTime.ToString("yyyy-MM-dd HH:mm:ss")
    "{0,-24} {1,9:N0}B  {2}  {3}  {4}  {5}  src={6} {7:N0}B" -f $m, $it.Length, $ts, $h2.Substring(0,12), $same, $dtag, $dll.Name, $dll.Length
}
"FAIL $fail"
exit $fail
