[Console]::OutputEncoding = [Text.Encoding]::UTF8
$g = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2'
$f = "$g\mods\tfm2_mod_order\mod_order.txt"
$b = 'C:\tfm2_stage\ws1127\bak\mod_order.txt'
if ($args[0] -eq 'restore') {
  Copy-Item -LiteralPath $b -Destination $f -Force
} elseif (-not (Test-Path -LiteralPath $b)) {
  Copy-Item -LiteralPath $f -Destination $b
}
'cur ' + (Get-FileHash -LiteralPath $f).Hash.Substring(0, 16) + ' bak ' + (Get-FileHash -LiteralPath $b).Hash.Substring(0, 16)
Get-Content -LiteralPath $f -Encoding UTF8
