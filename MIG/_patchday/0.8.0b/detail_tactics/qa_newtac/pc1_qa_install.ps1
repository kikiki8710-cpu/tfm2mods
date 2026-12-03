# 1호기: mig080b 시험 폴더에 상세전술 QA 빌드(0.3.0-qa1 · 기존 236창 + 새 전술 후보 42창 · replay_ab 켬)를 설치/원복한다.
# 사용(1호기에서): powershell -File pc1_qa_install.ps1 -Mode install|restore
# 전제: 패키지 = C:\tfm2_stage\mig080b\qa_dt080\pkg\(dll·mod.mod_info·README.md·detail_tactics_values.cfg) — 메인 PC 에서 scp.
# 설치본 0.7.4·sr080b·다른 세션 세이브는 건드리지 않는다. 원복 = mods.json 원본 복구 + QA 폴더 이름을 바꿔 치움(삭제 안 함).
param([Parameter(Mandatory = $true)][ValidateSet('install', 'restore')][string]$Mode)
[Console]::OutputEncoding = [Text.Encoding]::UTF8
# (12-03 QA 실행 세션: param 앞에 실행문이 있으면 param 이 명령으로 해석돼 $Mode 가 빈 채 restore 로 빠졌다 → 이 줄을 param 뒤로 옮김)
$ErrorActionPreference = 'Stop'
$st = 'C:\tfm2_stage\mig080b'
$qa = "$st\qa_dt080"
$mods = "$st\game\mods"
$dst = "$mods\tfm2_detail_tactics"
$mj = "$st\game\config\game\mods.json"
if (Get-Process TeamfightManager2 -ErrorAction SilentlyContinue) { throw 'game is running' }
New-Item -ItemType Directory -Force "$qa\backup" | Out-Null
if ($Mode -eq 'install') {
  if (Test-Path "$qa\backup\mods.json") { throw 'backup exists - restore first' }
  Copy-Item $mj "$qa\backup\mods.json"
  if (Test-Path $dst) { Rename-Item $dst ($dst + '.pre_qa080') }
  New-Item -ItemType Directory -Force $dst | Out-Null
  foreach ($n in 'tfm2_detail_tactics.dll', 'mod.mod_info', 'README.md', 'detail_tactics_values.cfg') { Copy-Item "$qa\pkg\$n" "$dst\$n" }
  $j = Get-Content $mj -Raw -Encoding UTF8 | ConvertFrom-Json
  $j.enabled_mods = @(@($j.enabled_mods) + 'tfm2_detail_tactics' | Select-Object -Unique)
  $j.accepted_code_mod_warnings = @(@($j.accepted_code_mod_warnings) + 'tfm2_detail_tactics' | Select-Object -Unique)
  [IO.File]::WriteAllText($mj, ($j | ConvertTo-Json -Depth 10 -Compress), (New-Object Text.UTF8Encoding $false))
  'installed dll ' + (Get-FileHash "$dst\tfm2_detail_tactics.dll").Hash
  'mod_info first byte ' + [IO.File]::ReadAllBytes("$dst\mod.mod_info")[0]
  'mods.json first byte ' + [IO.File]::ReadAllBytes($mj)[0]
} else {
  if (-not (Test-Path "$qa\backup\mods.json")) { throw 'no backup' }
  Copy-Item "$qa\backup\mods.json" $mj -Force
  $stamp = Get-Date -Format 'yyyyMMdd_HHmmss'
  if (Test-Path $dst) { Rename-Item $dst ("tfm2_detail_tactics.qa080_used_$stamp") }
  if (Test-Path ($dst + '.pre_qa080')) { Rename-Item ($dst + '.pre_qa080') 'tfm2_detail_tactics' }
  Rename-Item "$qa\backup\mods.json" ("mods.json.restored_$stamp")
  'restored mods.json ' + (Get-FileHash $mj).Hash
}
