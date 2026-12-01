# -*- coding: utf-8 -*-
"""ws_query: 게임 안 core-N.dll 사본들의 페이지가 실제로 어떻게 잡혀 있는지(QueryWorkingSetEx) 읽기만 한다 (2026-12-02 Claude · 1호기용)
섹션별로 상주(Valid) · 공유(Shared) · 사본 고유(Valid && !Shared) 페이지 수.
사용: python -X utf8 ws_query.py [--max 40]"""
import ctypes, os, struct, subprocess, sys, collections
from ctypes import wintypes as W
k32 = ctypes.WinDLL('kernel32', use_last_error=True); psapi = ctypes.WinDLL('psapi', use_last_error=True)
k32.OpenProcess.restype = W.HANDLE
class MODULEINFO(ctypes.Structure):
    _fields_ = [('lpBaseOfDll', ctypes.c_void_p), ('SizeOfImage', W.DWORD), ('EntryPoint', ctypes.c_void_p)]
class WSEX(ctypes.Structure):
    _fields_ = [('VirtualAddress', ctypes.c_void_p), ('VirtualAttributes', ctypes.c_uint64)]
def pid_of(name='TeamfightManager2.exe'):
    out = subprocess.run(['tasklist', '/FI', 'IMAGENAME eq ' + name, '/FO', 'CSV', '/NH'], capture_output=True, text=True).stdout
    for line in out.splitlines():
        p = [x.strip('"') for x in line.split('","')]
        if len(p) > 1 and p[0].lower() == name.lower(): return int(p[1])
mx = int(sys.argv[sys.argv.index('--max') + 1]) if '--max' in sys.argv else 40
pid = pid_of(); h = k32.OpenProcess(0x0400 | 0x0010, False, pid)
arr = (ctypes.c_void_p * 4096)(); need = W.DWORD()
psapi.EnumProcessModulesEx(h, arr, ctypes.sizeof(arr), ctypes.byref(need), 3)
cores = []
for i in range(need.value // 8):
    buf = ctypes.create_unicode_buffer(520); psapi.GetModuleFileNameExW(h, ctypes.c_void_p(arr[i]), buf, 520)
    if os.path.basename(buf.value).lower().startswith('core-'):
        mi = MODULEINFO(); psapi.GetModuleInformation(h, ctypes.c_void_p(arr[i]), ctypes.byref(mi), ctypes.sizeof(mi))
        cores.append((mi.lpBaseOfDll, mi.SizeOfImage, buf.value))
print('pid', pid, 'core 사본', len(cores))
def rd(addr, n):
    b = (ctypes.c_char * n)(); got = ctypes.c_size_t()
    k32.ReadProcessMemory(h, ctypes.c_void_p(addr), b, n, ctypes.byref(got)); return bytes(b[:got.value])
tot = collections.Counter()
for base, size, path in cores[:mx]:
    hdr = rd(base, 0x1000); pe = struct.unpack_from('<I', hdr, 0x3c)[0]
    nsec = struct.unpack_from('<H', hdr, pe + 6)[0]; opt = struct.unpack_from('<H', hdr, pe + 20)[0]
    secs = []
    for s in range(nsec):
        o = pe + 24 + opt + s * 40
        name = hdr[o:o + 8].rstrip(b'\0').decode(); vsz, va = struct.unpack_from('<II', hdr, o + 8)
        secs.append((name, va, vsz))
    row = []
    for name, va, vsz in secs:
        npg = (vsz + 0xfff) // 0x1000
        q = (WSEX * npg)()
        for k in range(npg): q[k].VirtualAddress = base + va + k * 0x1000
        psapi.QueryWorkingSetEx(h, q, ctypes.sizeof(q))
        valid = shared = priv = 0
        for k in range(npg):
            a = q[k].VirtualAttributes
            if a & 1:
                valid += 1
                if (a >> 15) & 1: shared += 1
                else: priv += 1
        tot[(name, 'valid')] += valid; tot[(name, 'shared')] += shared; tot[(name, 'private')] += priv; tot[(name, 'pages')] += npg
        row.append('%s %d/%d(공유%d·고유%d)' % (name, valid, npg, shared, priv))
    print(os.path.basename(path), ' | '.join(row))
print('--- 합계(앞 %d개)' % min(mx, len(cores)))
for name in ('.text', '.rdata', '.data'):
    print('%-6s 페이지 %d · 상주 %d · 공유 %d · 사본 고유 %d (= %.1f MB)' % (name, tot[(name, 'pages')], tot[(name, 'valid')], tot[(name, 'shared')], tot[(name, 'private')], tot[(name, 'private')] * 4 / 1024))
