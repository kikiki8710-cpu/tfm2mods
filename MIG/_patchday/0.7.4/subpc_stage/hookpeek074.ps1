# read-only: first 14 bytes at banpick_view_plus hook sites in the running 0.7.4 game
[Console]::OutputEncoding = [Text.Encoding]::UTF8
Add-Type @"
using System; using System.Runtime.InteropServices;
public static class PK {
  [DllImport("kernel32.dll")] public static extern IntPtr OpenProcess(int a, bool b, int pid);
  [DllImport("kernel32.dll")] public static extern bool ReadProcessMemory(IntPtr h, IntPtr addr, byte[] buf, int n, out int r);
  [DllImport("kernel32.dll")] public static extern bool CloseHandle(IntPtr h);
}
"@
$p = Get-Process TeamfightManager2
$base = $p.MainModule.BaseAddress.ToInt64()
'pid ' + $p.Id + ' base 0x' + $base.ToString('x')
$h = [PK]::OpenProcess(0x0410, $false, $p.Id)
$sites = [ordered]@{ FX_SET = 0x20d0200; CARD_DRAW = 0x20e5640; ILLUST_GET = 0x2125460; DRAFT_UPDATE = 0x219a6f0 }
foreach ($k in $sites.Keys) {
  $b = New-Object byte[] 14; $r = 0
  $ok = [PK]::ReadProcessMemory($h, [IntPtr]($base + $sites[$k]), $b, 14, [ref]$r)
  '{0,-13} 0x{1:x} ok={2} {3}' -f $k, $sites[$k], $ok, (($b | ForEach-Object { $_.ToString('x2') }) -join ' ')
}
[PK]::CloseHandle($h) | Out-Null
