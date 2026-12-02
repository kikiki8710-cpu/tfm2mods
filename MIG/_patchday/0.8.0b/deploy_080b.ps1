# 0.8.0b migration deploy (main PC) - main session 2026-12-03
# (ASCII only: PowerShell 5.1 reads BOM-less .ps1 as the ANSI code page)
# copies already-built artifacts (no build here) -> game mods\<MOD>\<MOD>.dll + source mod.mod_info + listed assets,
# then prints Length/mtime/SHA256 artifact-vs-deployed. detail_tactics / battle_lab / ingame_lab are NOT deployed.
$root = 'F:\claude\tfm2mods'
$gameMods = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\mods'
if (Get-Process | Where-Object { $_.ProcessName -like 'TeamfightManager*' }) { 'GAME RUNNING - abort'; exit 2 }
$mods = 'tfm2_level_cap','tfm2_champion_exclude','banpick_view_plus','tfm2_comptest_unlock','tfm2_elemental_serpen','tfm2_champ_pos_lock','training_view_plus','facility_view_plus','custom_tier_assignment','tfm2_transfer_fix','tfm2_inhibitor','tfm2_custom_playoffs','tfm2_summoner_spells','tfm2_probe_080b'
$assets = @{ 'banpick_view_plus' = @('ui\layout\banpick\layout.ui'); 'tfm2_transfer_fix' = @('README.txt') }
$fail = 0
foreach ($m in $mods) {
    $src = Join-Path $root "$m\target\release\$m.dll"
    if (-not (Test-Path $src)) { "NO ARTIFACT $m"; $fail++; continue }
    $dstDir = Join-Path $gameMods $m
    New-Item -ItemType Directory -Force $dstDir | Out-Null
    $dst = Join-Path $dstDir "$m.dll"
    if (Test-Path $dst) { Copy-Item -LiteralPath $dst -Destination "$dst.bak_pre080b" -Force }
    Copy-Item -LiteralPath $src -Destination $dst -Force
    $mi = Join-Path $root "$m\mod.mod_info"
    $miDst = Join-Path $dstDir 'mod.mod_info'
    if (Test-Path $miDst) { Copy-Item -LiteralPath $miDst -Destination "$miDst.bak_pre080b" -Force }
    Copy-Item -LiteralPath $mi -Destination $miDst -Force
    $b0 = [IO.File]::ReadAllBytes($miDst)[0]
    if ($assets.ContainsKey($m)) {
        foreach ($a in $assets[$m]) {
            $as = Join-Path $root "$m\$a"; $ad = Join-Path $dstDir $a
            New-Item -ItemType Directory -Force (Split-Path $ad) | Out-Null
            if (Test-Path $ad) { Copy-Item -LiteralPath $ad -Destination "$ad.bak_pre080b" -Force }
            Copy-Item -LiteralPath $as -Destination $ad -Force
        }
    }
    $h1 = (Get-FileHash $src -Algorithm SHA256).Hash
    $h2 = (Get-FileHash $dst -Algorithm SHA256).Hash
    $it = Get-Item $dst
    $same = 'SHA256 MATCH'
    if ($h1 -ne $h2) { $same = 'SHA256 MISMATCH'; $fail++ }
    $bom = 'mod_info first byte 0x{0:x2}' -f $b0
    if ($b0 -ne 0x7b) { $bom = $bom + ' BAD'; $fail++ }
    "{0,-24} {1,9:N0}B  {2}  {3}  {4}  {5}" -f $m, $it.Length, $it.LastWriteTime.ToString('yyyy-MM-dd HH:mm:ss'), $h2.Substring(0,16), $same, $bom
}
"FAIL $fail"
exit $fail
