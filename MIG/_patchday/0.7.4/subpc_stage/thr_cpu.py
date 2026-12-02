# -*- coding: utf-8 -*-
"""thr_cpu.py — 게임 프로세스의 스레드별 CPU 시간을 주기적으로 기록 (2026-12-02 · 협곡 처리 속도 조사)
게임 메모리는 읽지도 쓰지도 않는다(OpenThread QUERY_LIMITED_INFORMATION + GetThreadTimes 만).
사용: python thr_cpu.py <초> <간격초> <출력.tsv>
출력: 표본마다 '시각(초)<TAB>tid<TAB>누적CPUms' 줄 · 끝에 '#SUM' 으로 스레드별 합계(바쁜 순)."""
import ctypes, ctypes.wintypes as W, sys, time

k32 = ctypes.WinDLL('kernel32', use_last_error=True)
TH32CS_SNAPTHREAD = 0x4
class THREADENTRY32(ctypes.Structure):
    _fields_ = [('dwSize', W.DWORD), ('cntUsage', W.DWORD), ('th32ThreadID', W.DWORD), ('th32OwnerProcessID', W.DWORD),
                ('tpBasePri', W.LONG), ('tpDeltaPri', W.LONG), ('dwFlags', W.DWORD)]
class PROCESSENTRY32W(ctypes.Structure):
    _fields_ = [('dwSize', W.DWORD), ('cntUsage', W.DWORD), ('th32ProcessID', W.DWORD), ('th32DefaultHeapID', ctypes.c_size_t),
                ('th32ModuleID', W.DWORD), ('cntThreads', W.DWORD), ('th32ParentProcessID', W.DWORD), ('pcPriClassBase', W.LONG),
                ('dwFlags', W.DWORD), ('szExeFile', W.WCHAR * 260)]
k32.CreateToolhelp32Snapshot.restype = W.HANDLE
k32.OpenThread.restype = W.HANDLE
FT = W.FILETIME

def find_pid(name='TeamfightManager2.exe'):
    s = k32.CreateToolhelp32Snapshot(0x2, 0)
    e = PROCESSENTRY32W(); e.dwSize = ctypes.sizeof(e)
    ok = k32.Process32FirstW(s, ctypes.byref(e)); pid = 0
    while ok:
        if e.szExeFile.lower() == name.lower(): pid = e.th32ProcessID
        ok = k32.Process32NextW(s, ctypes.byref(e))
    k32.CloseHandle(s); return pid

def threads(pid):
    s = k32.CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0)
    e = THREADENTRY32(); e.dwSize = ctypes.sizeof(e); out = []
    ok = k32.Thread32First(s, ctypes.byref(e))
    while ok:
        if e.th32OwnerProcessID == pid: out.append(e.th32ThreadID)
        ok = k32.Thread32Next(s, ctypes.byref(e))
    k32.CloseHandle(s); return out

def cpu_ms(tid, cache):
    h = cache.get(tid)
    if h is None:
        h = k32.OpenThread(0x0800, False, tid)  # THREAD_QUERY_LIMITED_INFORMATION
        if not h: return None
        cache[tid] = h
    c, x, kt, ut = FT(), FT(), FT(), FT()
    if not k32.GetThreadTimes(h, ctypes.byref(c), ctypes.byref(x), ctypes.byref(kt), ctypes.byref(ut)): return None
    v = lambda f: (f.dwHighDateTime << 32) | f.dwLowDateTime
    return (v(kt) + v(ut)) // 10000

def main():
    dur, every, out = float(sys.argv[1]), float(sys.argv[2]), sys.argv[3]
    pid = find_pid()
    if not pid: print('게임 없음'); return
    cache, last = {}, {}
    t0 = time.time()
    with open(out, 'w', encoding='utf-8') as f:
        f.write('# pid %d start %s\n' % (pid, time.strftime('%H:%M:%S')))
        while time.time() - t0 < dur:
            t = time.time() - t0
            for tid in threads(pid):
                ms = cpu_ms(tid, cache)
                if ms is None: continue
                if last.get(tid) != ms:
                    f.write('%.1f\t%d\t%d\n' % (t, tid, ms)); last[tid] = ms
            f.flush()
            time.sleep(every)
        f.write('#END %s\n' % time.strftime('%H:%M:%S'))
    for h in cache.values(): k32.CloseHandle(h)

if __name__ == '__main__':
    main()
