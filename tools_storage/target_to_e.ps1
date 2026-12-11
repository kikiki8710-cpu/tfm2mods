# 크레이트 빌드 산출물(target\)을 E:\claude\tfm2\tfm2mods\<상대경로>\target 에 두고 원위치에 정션을 건다 (2026-10-21, 2026-10-26 개편).
# 공용 CARGO_TARGET_DIR 는 <crate>\target\release\*.dll 을 가정한 스크립트(build_local.ps1·deploy_stable.py·rel_commit.ps1)를 깨므로 쓰지 않는다.
# 사용: powershell -NoProfile -ExecutionPolicy Bypass -File target_to_e.ps1 -Crate F:\claude\tfm2mods\<crate>   (한 크레이트)
#       powershell -NoProfile -ExecutionPolicy Bypass -File target_to_e.ps1 -All    (F:\claude\tfm2mods 와 그 아래 두 단계까지 Cargo.toml 이 있는 폴더 전부)
# 이미 링크면 건너뛴다. target 이 없으면 빈 폴더를 만든 뒤, 있으면 그대로, 공용 도구 F:\claude\_tools\storage\offload_to_e.ps1 로
# E 에 옮기고 정션을 건다 (복사·대조·정션을 Windows API 로 직접, 실패하면 원래대로). 예전 이 스크립트는 원본을 먼저 지운 뒤 cmd mklink 로
# 정션을 만들어, 이름에 & ^ % 가 든 크레이트에서 정션 없이 target 이 사라질 수 있었고, 정션이 생겼는지 확인하지 않았다.
# 결과는 실제 상태로 적는다: MOVED / LINKED(정션이 됨) / ...+CHECK(정션은 됐지만 확인할 것) / FAIL(그대로) / SKIP. FAIL 이 하나라도 있으면 종료 코드 1.
param([string]$Crate, [switch]$All, [string]$Root = 'F:\claude\tfm2mods', [string]$ERoot = 'E:\claude\tfm2\tfm2mods')
$ErrorActionPreference = 'Stop'
$offload = 'F:\claude\_tools\storage\offload_to_e.ps1'
if (-not (Test-Path -LiteralPath $offload)) { throw "공용 도구가 없다: $offload" }
. 'F:\claude\_tools\storage\_lib.ps1'
if (-not (Test-Path -LiteralPath 'E:\claude')) { Write-Output 'E:\claude 없음 — 건너뜀'; exit 0 }
if (Get-Process cargo, rustc -ErrorAction SilentlyContinue) { Write-Output '빌드 중(cargo/rustc) — 끝난 뒤 다시 실행'; exit 2 }

function Get-RealPath([string]$x) { $f = [StorageWalk3]::FinalPath($x); if ($f) { Resolve-SafePath $f } else { Resolve-SafePath $x } }   # C:\tfm2mods\... 같은 옛 경로도 실제 F 경로로
$Root = Get-RealPath $Root
function Find-Crates([string]$root) {
    # $root 와 그 아래 두 단계까지 Cargo.toml 이 있는 폴더. 링크(정션)와 target·_archive·.git 안으로는 들어가지 않는다.
    $found = New-Object System.Collections.Generic.List[string]
    $stack = New-Object System.Collections.Generic.Stack[object]
    $stack.Push(@($root, 0))
    while ($stack.Count -gt 0) {
        $d, $depth = $stack.Pop()
        if (Test-Path -LiteralPath (Join-Path $d 'Cargo.toml') -PathType Leaf) { $found.Add($d) }
        if ($depth -ge 2) { continue }
        foreach ($e in [IO.Directory]::EnumerateDirectories((Get-LongPath $d))) {
            $name = [IO.Path]::GetFileName($e)
            if ($name -in 'target', '_archive', '.git') { continue }
            if ([IO.File]::GetAttributes($e) -band [IO.FileAttributes]::ReparsePoint) { continue }
            $stack.Push(@("$d\$name", ($depth + 1)))
        }
    }
    return ,$found
}

$crates = if ($All) { Find-Crates $Root } elseif ($Crate) { @(Get-RealPath $Crate) } else { throw '-Crate <폴더> 또는 -All 을 줄 것' }
$fails = 0
foreach ($c in $crates) {
    if (-not ([string]::Equals($c, $Root, [StringComparison]::OrdinalIgnoreCase) -or $c.StartsWith($Root + '\', [StringComparison]::OrdinalIgnoreCase))) { Write-Output "SKIP(밖) $c"; continue }
    if (-not (Test-Path -LiteralPath (Join-Path $c 'Cargo.toml') -PathType Leaf)) { Write-Output "FAIL(Cargo.toml 이 없는 폴더) $c"; $fails++; continue }
    $t = "$c\target"
    $rel = $c.Substring($Root.Length).TrimStart('\')
    $dst = if ($rel) { "$ERoot\$rel\target" } else { "$ERoot\target" }
    if ((Test-Exists $t) -and (Get-LinkKind $t)) { Write-Output "SKIP(이미 링크) $t -> $(Get-LinkTarget $t)"; continue }
    $created = $false
    if (-not (Test-Exists $t)) { New-DirectoryExclusive $t; $created = $true }
    $a = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $offload, '-Path', $t, '-Dest', $dst, '-Execute')
    $old = $ErrorActionPreference; $ErrorActionPreference = 'Continue'
    $out = @(& powershell.exe @a 2>&1 | ForEach-Object { "$_" })
    $rc = $LASTEXITCODE; $ErrorActionPreference = $old
    $errLine = $out | Where-Object { $_.Trim() -and $_ -notmatch '^\[\d\d:\d\d:\d\d\]' -and $_ -notmatch '^\s*(At |\+ )' } | Select-Object -First 1
    $msg = if ($rc -eq 1 -and $errLine) { $errLine.Trim() } else { ($out | Where-Object { $_.Trim() } | Select-Object -Last 1) }
    $isJ = $false
    try { $isJ = (Test-Exists $t) -and (Get-LinkKind $t) -eq 'Junction' -and [string]::Equals((Get-LinkTarget $t), $dst, [StringComparison]::OrdinalIgnoreCase) } catch {}
    $word = if ($created) { 'LINKED' } else { 'MOVED' }
    if ($isJ -and $rc -eq 0) { Write-Output "$word $t -> $dst" }
    elseif ($isJ) { Write-Output "$word+CHECK $t -> $dst (종료 코드 $rc — 메시지 확인): $msg" }
    else {
        # 이번 실행이 만든 빈 target 은 치워 처음 상태로 둔다
        if ($created -and (Test-Exists $t) -and -not (Get-LinkKind $t) -and -not [IO.Directory]::EnumerateFileSystemEntries((Get-LongPath $t)).GetEnumerator().MoveNext()) { [IO.Directory]::Delete((Get-LongPath $t), $false) }
        Write-Output "FAIL $t (종료 코드 $rc, 그대로 둠): $msg"; $fails++
    }
    if ($rc -ne 0) { $out | ForEach-Object { Write-Output "    $_" } }
}
exit $(if ($fails) { 1 } else { 0 })
