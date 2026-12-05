param([ValidateSet('prep', 'check', 'final')][string]$Mode = 'check')
[Console]::OutputEncoding = [Text.Encoding]::UTF8; $ProgressPreference = 'SilentlyContinue'
# 1호기: 억제기 v0.2.4 0.7.4 판(대포 골드 cannon_gold) 인게임 시험 — Steam 설치본(0.7.4)에 넣고, 끝나면 찾았던 상태로 되돌린다.
#   prep  : 지금 모드 폴더·mods.json·view.json 을 C:\tfm2_stage\inhib074v024 에 백업 → pkg 를 넣음 → cfg = test.cfg(cannon_gold 5000) → enabled 에 tfm2_inhibitor 추가
#   check : 상태 파일·프로세스
#   final : 상태 파일·로그 보관, 크래시 확인, mods.json·view.json·모드 폴더를 찾았던 상태로
$g = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2'
$s = 'C:\tfm2_stage\inhib074v024'
$md = "$g\mods\tfm2_inhibitor"
$c = "$g\config\game"
$u8 = New-Object Text.UTF8Encoding($false)
function Edit-Arr([string]$text, [string]$key, [string]$id) {
  $rx = [regex]('"' + $key + '"\s*:\s*\[([^\]]*)\]')
  $mm = $rx.Match($text)
  if (-not $mm.Success) { throw "no $key" }
  $items = @([regex]::Matches($mm.Groups[1].Value, '"[^"]*"') | ForEach-Object { $_.Value })
  $q = '"' + $id + '"'
  if ($items -notcontains $q) { $items += $q }
  return $text.Substring(0, $mm.Index) + '"' + $key + '":[' + ($items -join ',') + ']' + $text.Substring($mm.Index + $mm.Length)
}
function Show-Dir($d) { Get-ChildItem -LiteralPath $d -Recurse -File | ForEach-Object { '  ' + $_.FullName.Substring($d.Length) + ' ' + $_.Length + ' ' + (Get-FileHash -LiteralPath $_.FullName).Hash.Substring(0, 12) } }
'procs game=' + @(Get-Process TeamfightManager2 -ErrorAction SilentlyContinue).Count + ' steam=' + @(Get-Process steam -ErrorAction SilentlyContinue).Count + ' dnplayer=' + @(Get-Process dnplayer -ErrorAction SilentlyContinue).Count
if ($Mode -eq 'prep') {
  if (Get-Process TeamfightManager2, steam -ErrorAction SilentlyContinue) { 'game/steam running - stop'; exit 1 }
  if (Test-Path -LiteralPath "$s\found_mod") { 'prep already done'; exit 3 }
  'exe ' + (Get-Item "$g\TeamfightManager2.exe").Length + ' base ' + (Get-Content "$g\mod-sdk-stable\base_version.txt")
  robocopy $md "$s\found_mod" /E /SJ /SL /R:0 /W:0 /NP /NFL /NDL /NJH /NJS | Out-Null
  'backup robocopy rc=' + $LASTEXITCODE
  if ($LASTEXITCODE -ge 8) { exit 2 }
  Copy-Item -LiteralPath "$c\mods.json" "$s\mods.json.found"
  Copy-Item -LiteralPath "$c\view.json" "$s\view.json.found"
  robocopy "$s\pkg\tfm2_inhibitor" $md /MIR /SJ /SL /R:0 /W:0 /NP /NFL /NDL /NJH /NJS | Out-Null
  'install robocopy rc=' + $LASTEXITCODE
  Copy-Item -LiteralPath "$s\test.cfg" "$md\config\inhibitor.cfg" -Force
  'test cfg ' + (Select-String -LiteralPath "$md\config\inhibitor.cfg" -Pattern '^cannon_gold').Line
  $t = [IO.File]::ReadAllText("$c\mods.json")
  $n = Edit-Arr (Edit-Arr $t 'enabled_mods' 'tfm2_inhibitor') 'accepted_code_mod_warnings' 'tfm2_inhibitor'
  [IO.File]::WriteAllText("$c\mods.json", $n, $u8)
  $null = $n | ConvertFrom-Json
  'mods.json ' + $n
  Show-Dir $md
  'mod_info first byte ' + ('{0:x2}' -f [IO.File]::ReadAllBytes("$md\mod.mod_info")[0]) + ' version ' + ([IO.File]::ReadAllText("$md\mod.mod_info") | ConvertFrom-Json).version
}
if ($Mode -eq 'check') {
  foreach ($f in 'inhibitor_status.txt') { if (Test-Path -LiteralPath "$md\$f") { Get-Content -LiteralPath "$md\$f" -Encoding UTF8 } else { 'no ' + $f } }
  'cfg ' + (Get-FileHash -LiteralPath "$md\config\inhibitor.cfg").Hash.Substring(0, 12) + ' test ' + (Get-FileHash -LiteralPath "$s\test.cfg").Hash.Substring(0, 12)
}
if ($Mode -eq 'final') {
  if (Get-Process TeamfightManager2, steam -ErrorAction SilentlyContinue) { 'game/steam running - stop'; exit 1 }
  New-Item -ItemType Directory -Force "$s\logs" | Out-Null
  foreach ($f in 'inhibitor_status.txt', 'inhibitor.log', 'config\inhibitor.cfg') { if (Test-Path -LiteralPath "$md\$f") { Copy-Item -LiteralPath "$md\$f" "$s\logs\" -Force; 'kept ' + $f } }
  $since = (Get-Item -LiteralPath "$s\mods.json.found").LastWriteTime
  $since = (Get-Item -LiteralPath "$s\found_mod").CreationTime
  Get-ChildItem "$g\mods" -Recurse -File -Include crash_log.txt, panic_log.txt, *panic* -ErrorAction SilentlyContinue | Where-Object { $_.LastWriteTime -gt $since } | ForEach-Object { 'crash ' + $_.FullName }
  Get-ChildItem 'C:\ProgramData\Microsoft\Windows\WER\ReportArchive', 'C:\ProgramData\Microsoft\Windows\WER\ReportQueue' -Directory -ErrorAction SilentlyContinue | Where-Object { $_.Name -like '*Teamfight*' -and $_.LastWriteTime -gt $since } | ForEach-Object { 'WER ' + $_.Name }
  'crash check end'
  Copy-Item -LiteralPath "$s\mods.json.found" "$c\mods.json" -Force
  'mods.json same=' + ((Get-FileHash -LiteralPath "$c\mods.json").Hash -eq (Get-FileHash -LiteralPath "$s\mods.json.found").Hash)
  if ((Get-FileHash -LiteralPath "$c\view.json").Hash -ne (Get-FileHash -LiteralPath "$s\view.json.found").Hash) { Copy-Item -LiteralPath "$s\view.json.found" "$c\view.json" -Force; 'view.json restored' }
  robocopy "$s\found_mod" $md /MIR /SJ /SL /R:0 /W:0 /NP /NFL /NDL /NJH /NJS | Out-Null
  'restore robocopy rc=' + $LASTEXITCODE
  $a = Get-ChildItem -LiteralPath "$s\found_mod" -Recurse -File | ForEach-Object { $_.FullName.Substring("$s\found_mod".Length) + ' ' + (Get-FileHash -LiteralPath $_.FullName).Hash }
  $b = Get-ChildItem -LiteralPath $md -Recurse -File | ForEach-Object { $_.FullName.Substring($md.Length) + ' ' + (Get-FileHash -LiteralPath $_.FullName).Hash }
  'mod folder same_as_found=' + ($null -eq (Compare-Object $a $b)) + ' files=' + @($b).Count
}
