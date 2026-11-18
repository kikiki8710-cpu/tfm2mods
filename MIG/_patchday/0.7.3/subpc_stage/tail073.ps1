param([string]$Mod = 'tfm2_elemental_serpen', [string]$File = 'serpen_probe.txt', [int]$Tail = 60, [string]$Pattern = '')
[Console]::OutputEncoding = [Text.Encoding]::UTF8
# 1호기 모드 로그 끝부분 읽기 (읽기 전용 · -Pattern 을 주면 그 줄만)
$p = Join-Path 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\mods' (Join-Path $Mod $File)
'=== ' + $p + ' ' + (Get-Item -LiteralPath $p).Length + 'B ' + (Get-Item -LiteralPath $p).LastWriteTime.ToString('HH:mm:ss')
if ($Pattern) { Select-String -LiteralPath $p -Pattern $Pattern -Encoding UTF8 | Select-Object -Last $Tail | ForEach-Object { $_.Line } }
else { Get-Content -LiteralPath $p -Encoding UTF8 -Tail $Tail }
