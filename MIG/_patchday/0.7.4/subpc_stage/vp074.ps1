param([string]$Mode = 'install')  # install / both(단독판도 켬) / restore
[Console]::OutputEncoding = [Text.Encoding]::UTF8
# 1호기 통합판(daram2_view_plus) 시험 — install: 패키지 풀기 + mods.json 에서 단독판 7개 끄고 통합판 켬 / restore: mods.json 원복 + 통합판 폴더 제거
$ErrorActionPreference = 'Stop'
$g = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2'
$s = 'C:\tfm2_stage\074'
$mj = "$g\config\game\mods.json"
$bak = "$mj.bak_vp_20261125"
$solo = 'banpick_view_plus','training_view_plus','facility_view_plus','custom_tier_assignment','roster_view_plus','coaching_staff_view_plus','recruitment_view_plus'
if (Get-Process TeamfightManager2 -ErrorAction SilentlyContinue) { throw 'game is running' }
# fresh = install + 단독판 banpick 폴더(유저 그림·일러 캐시)를 잠시 숨겨 새 구독자 상태로 본다 / restore 가 되돌린다
$bvp = "$g\mods\banpick_view_plus"
$bvpHidden = "$g\mods\_hidden_banpick_view_plus_20261112"
if ($Mode -eq 'fresh') {
  if (-not (Test-Path -LiteralPath $bvpHidden)) { Rename-Item -LiteralPath $bvp -NewName (Split-Path $bvpHidden -Leaf) }
  'hidden ' + (Test-Path -LiteralPath $bvpHidden) + ' / bvp ' + (Test-Path -LiteralPath $bvp)
  $Mode = 'install'
}
$both = $Mode -eq 'both'
if ($both) { $Mode = 'install' }
if ($Mode -eq 'install') {
  if (-not (Test-Path $bak)) { Copy-Item -LiteralPath $mj -Destination $bak }
  $dst = "$g\mods\daram2_view_plus"
  if (-not (Test-Path $dst)) { New-Item -ItemType Directory $dst | Out-Null }
  & tar -xf "$s\vp_package.tar" -C "$g\mods"
  if ($LASTEXITCODE -ne 0) { throw "tar rc=$LASTEXITCODE" }
  $raw = [IO.File]::ReadAllText($mj, (New-Object Text.UTF8Encoding($false)))
  $j = $raw | ConvertFrom-Json
  $base = [IO.File]::ReadAllText($bak, (New-Object Text.UTF8Encoding($false))) | ConvertFrom-Json
  $j.enabled_mods = @($base.enabled_mods | Where-Object { ($both -or $solo -notcontains $_) -and $_ -ne 'daram2_view_plus' }) + @('daram2_view_plus')
  if ($j.accepted_code_mod_warnings -notcontains 'daram2_view_plus') { $j.accepted_code_mod_warnings = @($j.accepted_code_mod_warnings) + @('daram2_view_plus') }
  [IO.File]::WriteAllText($mj, ($j | ConvertTo-Json -Depth 8 -Compress), (New-Object Text.UTF8Encoding($false)))
  'enabled ' + ($j.enabled_mods -join ',')
  Get-ChildItem $dst -Recurse -File | ForEach-Object { '{0} {1}' -f $_.FullName.Substring($dst.Length + 1), $_.Length }
} else {
  Copy-Item -LiteralPath $bak -Destination $mj -Force
  'mods.json ' + (Get-FileHash $mj).Hash.Substring(0, 12) + ' = bak ' + (Get-FileHash $bak).Hash.Substring(0, 12)
  $dst = "$g\mods\daram2_view_plus"
  $keep = Join-Path $s 'vp_after'
  New-Item -ItemType Directory -Force $keep | Out-Null
  Get-ChildItem $dst -File -Include *.log, *.txt -Recurse -ErrorAction SilentlyContinue | ForEach-Object { Copy-Item -LiteralPath $_.FullName -Destination $keep -Force }
  if (Test-Path $dst) { Remove-Item -LiteralPath $dst -Recurse -Force }
  'removed ' + (-not (Test-Path $dst))
  if ((Test-Path -LiteralPath $bvpHidden) -and -not (Test-Path -LiteralPath $bvp)) { Rename-Item -LiteralPath $bvpHidden -NewName 'banpick_view_plus' }
  'bvp back ' + (Test-Path -LiteralPath $bvp) + ' / hidden ' + (Test-Path -LiteralPath $bvpHidden)
  Get-ChildItem $keep | ForEach-Object { 'kept ' + $_.Name + ' ' + $_.Length }
}
'first ' + ('{0:x2}' -f [IO.File]::ReadAllBytes($mj)[0])
