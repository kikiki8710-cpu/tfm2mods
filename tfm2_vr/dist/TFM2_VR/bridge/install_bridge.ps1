# TFM2 VR - 게임 폴더를 찾아 mods\tfm2_vr_bridge 에 브리지 모드를 넣는다. / Installs the bridge mod into <game>\mods\tfm2_vr_bridge.
$ErrorActionPreference = 'Stop'
$AppId = '3009300'
$Exe = 'TeamfightManager2.exe'
$src = Join-Path $PSScriptRoot 'tfm2_vr_bridge'
$Ko = (Get-UICulture).Name -like 'ko*'
function Say($ko, $en) { if ($Ko) { Write-Host $ko } else { Write-Host $en } }

function Find-Game {
    $c = New-Object System.Collections.Generic.List[string]
    foreach ($k in @("HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\Steam App $AppId",
                     "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Steam App $AppId")) {
        try { $v = (Get-ItemProperty $k -ErrorAction Stop).InstallLocation; if ($v) { $c.Add($v) } } catch {}
    }
    $steam = $null
    try { $steam = (Get-ItemProperty 'HKCU:\Software\Valve\Steam' -ErrorAction Stop).SteamPath } catch {}
    if (-not $steam) { try { $steam = (Get-ItemProperty 'HKLM:\SOFTWARE\WOW6432Node\Valve\Steam' -ErrorAction Stop).InstallPath } catch {} }
    if ($steam) {
        $libs = New-Object System.Collections.Generic.List[string]
        $libs.Add($steam)
        $vdf = Join-Path $steam 'steamapps\libraryfolders.vdf'
        if (Test-Path $vdf) {
            foreach ($m in [regex]::Matches((Get-Content $vdf -Raw), '"path"\s+"([^"]+)"')) { $libs.Add(($m.Groups[1].Value -replace '\\\\', '\')) }
        }
        foreach ($l in $libs) { $c.Add((Join-Path $l 'steamapps\common\Teamfight Manager2')) }
    }
    foreach ($d in $c) { if ($d -and (Test-Path (Join-Path $d $Exe))) { return (Resolve-Path $d).Path } }
    return $null
}

if (-not (Test-Path (Join-Path $src 'tfm2_vr_bridge.dll'))) { Say "[오류] $src 에 tfm2_vr_bridge.dll 이 없습니다. 압축을 다시 풀어 주세요." "[Error] tfm2_vr_bridge.dll is missing in $src. Please extract the zip again."; exit 1 }
if (Get-Process -Name 'TeamfightManager2' -ErrorAction SilentlyContinue) { Say '[오류] 게임이 켜져 있습니다. 게임을 끄고 다시 실행해 주세요.' '[Error] The game is running. Close the game and run this again.'; exit 2 }

$game = Find-Game
if (-not $game) {
    Say '[오류] 팀파이트 매니저 2 설치 폴더를 찾지 못했습니다.' '[Error] Could not find the Teamfight Manager 2 install folder.'
    Say "  bridge\tfm2_vr_bridge 폴더를 통째로 <게임 설치 폴더>\mods\ 안에 복사해 주세요." "  Copy the whole bridge\tfm2_vr_bridge folder into <game folder>\mods\ yourself."
    exit 3
}
$dst = Join-Path $game 'mods\tfm2_vr_bridge'
New-Item -ItemType Directory -Force $dst | Out-Null
foreach ($f in @('tfm2_vr_bridge.dll', 'mod.mod_info')) { Copy-Item -LiteralPath (Join-Path $src $f) -Destination (Join-Path $dst $f) -Force }
foreach ($f in @('tfm2_vr_bridge.dll', 'mod.mod_info')) {
    if ((Get-FileHash (Join-Path $src $f)).Hash -ne (Get-FileHash (Join-Path $dst $f)).Hash) { Say "[오류] $f 복사가 제대로 되지 않았습니다: $dst" "[Error] $f was not copied correctly: $dst"; exit 4 }
}
Say "설치했습니다: $dst" "Installed: $dst"
Write-Host ''
Say '이제 게임을 켜서 모드 메뉴에서 TFM2 VR 을 켜고, 게임을 다시 시작해 주세요.' 'Now start the game, enable TFM2 VR in the Mods menu, and restart the game.'
Say '그 다음부터는 TFM2_VR.bat 으로 실행하면 됩니다.' 'After that, just run TFM2_VR.bat.'
exit 0
