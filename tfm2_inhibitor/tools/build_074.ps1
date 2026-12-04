# tfm2_inhibitor 게임 0.7.4 판 빌드 (한 소스 두 버전 — 0.7.4 판 = 커밋 9ef4ff8 의 tfm2_inhibitor 트리 그대로)
#
# 왜: 0.8.0b 재핀 커밋 9391b48 은 RVA·구조체 오프셋·버전 문구만 바꿨다(기능 변화 0 — 2026-12-04 diff 전수 확인).
#     그래서 v0.2.0 의 0.7.4 판은 9391b48 직전 커밋 9ef4ff8 소스를 그대로 빌드하면 된다. 작업 폴더는 0.8.0b 판이라
#     여기서 빌드하지 않고 git archive 로 꺼낸 사본(_tmp\inhib074)에서 빌드한다. 메인 PC 게임 폴더에 배포하지 않는다.
# 사본에서 바꾸는 것 = 상대 경로 2곳뿐(폴더 깊이가 2단 깊어서): Cargo.toml 의 sdk_073_stable · lib.rs 의 common\log_dir.rs.
# 0.7.4 기능 수정이 생기면: 이 커밋 기준값($Rev)을 새 0.7.4 커밋으로 바꾸거나, 0.8.0b 판 수정을 0.7.4 상수로 되돌려 반영할 것.
#
# 사용: powershell -NoProfile -ExecutionPolicy Bypass -File F:\claude\tfm2mods\tfm2_inhibitor\tools\build_074.ps1
# 산출: F:\claude\tfm2mods\_tmp\inhib074\tfm2_inhibitor\target\release\tfm2_inhibitor.dll
#   2026-12-04 판 = 365,056B · SHA256 9B8B1F8899C1855D9B8B5E392589D3C43BF0ECB90D858EEB679DB40180247666 · 단위 테스트 6/6
#   ⚠다시 빌드하면 크기는 같고 SHA256 만 바뀐다 — PE 링크 시각·PDB GUID(24B)만 다름(2026-12-04 두 빌드 대조). 릴리스 zip 안 dll = 위 9B8B1F88…
param([string]$Rev = '9ef4ff8')
$ErrorActionPreference = 'Stop'
$repo = 'F:\claude\tfm2mods'
$out  = Join-Path $repo '_tmp\inhib074'
$src  = Join-Path $out 'tfm2_inhibitor'
$utf8 = New-Object Text.UTF8Encoding $false

New-Item -ItemType Directory -Force $out | Out-Null
$tar = Join-Path $out 'src.tar'
git -C $repo archive --format=tar -o $tar $Rev tfm2_inhibitor/Cargo.toml tfm2_inhibitor/Cargo.lock tfm2_inhibitor/src tfm2_inhibitor/tools tfm2_inhibitor/mod.mod_info
if ($LASTEXITCODE -ne 0) { throw "git archive 실패 ($Rev)" }
tar -x -f $tar -C $out
if ($LASTEXITCODE -ne 0) { throw 'tar 풀기 실패' }
Remove-Item $tar

function Set-Rel([string]$path, [string]$from, [string]$to) {
    $t = [IO.File]::ReadAllText($path, $utf8)
    if (-not $t.Contains($from)) { if ($t.Contains($to)) { return }; throw "치환 대상 없음: $path :: $from" }
    [IO.File]::WriteAllText($path, $t.Replace($from, $to), $utf8)
}
Set-Rel (Join-Path $src 'Cargo.toml') 'path = "../sdk_073_stable/mod-api-stable"' 'path = "../../../sdk_073_stable/mod-api-stable"'
Set-Rel (Join-Path $src 'src\lib.rs') '#[path = "../../common/log_dir.rs"]' '#[path = "../../../../common/log_dir.rs"]'

$cargo = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
Push-Location $src
try {
    & $cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "cargo build 실패 ($LASTEXITCODE)" }
    & $cargo test --release --lib
    if ($LASTEXITCODE -ne 0) { throw "cargo test 실패 ($LASTEXITCODE)" }
} finally { Pop-Location }
$dll = Join-Path $src 'target\release\tfm2_inhibitor.dll'
$i = Get-Item $dll
'OK: built {0} {1}B {2}' -f $i.FullName, $i.Length, (Get-FileHash $dll).Hash
