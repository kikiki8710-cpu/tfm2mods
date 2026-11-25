param([int]$Sec = 420)
# 1호기: latest_match.js 가 바뀔 때마다 C:\tfm2_stage\074\crm\w\<유닉스초.밀리>.js 로 사본(읽기 전용 관찰)
$f = 'C:\Program Files (x86)\Steam\steamapps\common\Teamfight Manager2\mods\community_reaction_mod\latest_match.js'
$o = 'C:\tfm2_stage\074\crm\w'
New-Item -ItemType Directory -Force $o | Out-Null
$last = ''
$end = (Get-Date).AddSeconds($Sec)
while ((Get-Date) -lt $end) {
  try {
    $b = [IO.File]::ReadAllBytes($f)
    $h = [BitConverter]::ToString([Security.Cryptography.MD5]::Create().ComputeHash($b))
    if ($h -ne $last) { $last = $h; $t = [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds(); [IO.File]::WriteAllBytes("$o\$t.js", $b) }
  } catch {}
  Start-Sleep -Milliseconds 500
}
