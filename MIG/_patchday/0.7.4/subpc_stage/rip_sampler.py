# -*- coding: utf-8 -*-
"""rip_sampler: 실행 중인 게임의 스레드 실행 위치(RIP)를 주기적으로 표본 추출하는 가벼운 프로파일러 (2026-12-02 Claude · 1호기용)
게임 메모리에 쓰지 않는다. 각 스레드를 잠깐 SuspendThread → GetThreadContext(CONTROL) → ResumeThread.
사용: python -X utf8 rip_sampler.py --seconds 60 --hz 100 --out C:\\tfm2_stage\\prof\\day_advance.json [--pid N]
출력 JSON: modules=[{name,path,base,size}] · samples={"모듈이름|RVA16진수": 횟수} · per_thread 표본 수 · 메타.
모듈 이름 core-N.dll 은 모두 같은 이미지라 "core.dll" 로 합쳐 센다."""
import argparse, ctypes, json, os, sys, time, collections
from ctypes import wintypes as W

k32 = ctypes.WinDLL('kernel32', use_last_error=True)
psapi = ctypes.WinDLL('psapi', use_last_error=True)
TH32CS_SNAPTHREAD = 0x4
THREAD_ALL = 0x0002 | 0x0008 | 0x0040   # SUSPEND_RESUME | GET_CONTEXT | QUERY_INFORMATION
PROCESS_QI_VMREAD = 0x0400 | 0x0010
CONTEXT_AMD64 = 0x00100000
CONTEXT_CONTROL = CONTEXT_AMD64 | 0x1

class THREADENTRY32(ctypes.Structure):
    _fields_ = [('dwSize', W.DWORD), ('cntUsage', W.DWORD), ('th32ThreadID', W.DWORD), ('th32OwnerProcessID', W.DWORD),
                ('tpBasePri', W.LONG), ('tpDeltaPri', W.LONG), ('dwFlags', W.DWORD)]

class M128A(ctypes.Structure):
    _fields_ = [('Low', ctypes.c_uint64), ('High', ctypes.c_int64)]

class CONTEXT(ctypes.Structure):   # x64 CONTEXT, 16바이트 정렬 필요
    _pack_ = 16
    _fields_ = [('P1Home', ctypes.c_uint64), ('P2Home', ctypes.c_uint64), ('P3Home', ctypes.c_uint64), ('P4Home', ctypes.c_uint64),
                ('P5Home', ctypes.c_uint64), ('P6Home', ctypes.c_uint64), ('ContextFlags', W.DWORD), ('MxCsr', W.DWORD),
                ('SegCs', W.WORD), ('SegDs', W.WORD), ('SegEs', W.WORD), ('SegFs', W.WORD), ('SegGs', W.WORD), ('SegSs', W.WORD),
                ('EFlags', W.DWORD), ('Dr0', ctypes.c_uint64), ('Dr1', ctypes.c_uint64), ('Dr2', ctypes.c_uint64), ('Dr3', ctypes.c_uint64),
                ('Dr6', ctypes.c_uint64), ('Dr7', ctypes.c_uint64), ('Rax', ctypes.c_uint64), ('Rcx', ctypes.c_uint64), ('Rdx', ctypes.c_uint64),
                ('Rbx', ctypes.c_uint64), ('Rsp', ctypes.c_uint64), ('Rbp', ctypes.c_uint64), ('Rsi', ctypes.c_uint64), ('Rdi', ctypes.c_uint64),
                ('R8', ctypes.c_uint64), ('R9', ctypes.c_uint64), ('R10', ctypes.c_uint64), ('R11', ctypes.c_uint64), ('R12', ctypes.c_uint64),
                ('R13', ctypes.c_uint64), ('R14', ctypes.c_uint64), ('R15', ctypes.c_uint64), ('Rip', ctypes.c_uint64),
                ('FltSave', ctypes.c_byte * 512), ('VectorRegister', M128A * 26), ('VectorControl', ctypes.c_uint64),
                ('DebugControl', ctypes.c_uint64), ('LastBranchToRip', ctypes.c_uint64), ('LastBranchFromRip', ctypes.c_uint64),
                ('LastExceptionToRip', ctypes.c_uint64), ('LastExceptionFromRip', ctypes.c_uint64)]

class MODULEINFO(ctypes.Structure):
    _fields_ = [('lpBaseOfDll', ctypes.c_void_p), ('SizeOfImage', W.DWORD), ('EntryPoint', ctypes.c_void_p)]

k32.OpenThread.restype = W.HANDLE
k32.OpenProcess.restype = W.HANDLE
k32.CreateToolhelp32Snapshot.restype = W.HANDLE

def find_pid(name='TeamfightManager2.exe'):
    import subprocess
    out = subprocess.run(['tasklist', '/FI', 'IMAGENAME eq ' + name, '/FO', 'CSV', '/NH'], capture_output=True, text=True).stdout
    for line in out.splitlines():
        parts = [p.strip('"') for p in line.split('","')]
        if len(parts) > 1 and parts[0].lower() == name.lower():
            return int(parts[1])
    return None

def threads_of(pid):
    snap = k32.CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0)
    te = THREADENTRY32(); te.dwSize = ctypes.sizeof(te); out = []
    ok = k32.Thread32First(snap, ctypes.byref(te))
    while ok:
        if te.th32OwnerProcessID == pid: out.append(te.th32ThreadID)
        ok = k32.Thread32Next(snap, ctypes.byref(te))
    k32.CloseHandle(snap); return out

def modules_of(hproc):
    arr = (ctypes.c_void_p * 4096)(); need = W.DWORD()
    psapi.EnumProcessModulesEx(hproc, arr, ctypes.sizeof(arr), ctypes.byref(need), 3)
    mods = []
    for i in range(min(need.value // 8, 4096)):
        h = arr[i]
        if not h: continue
        buf = ctypes.create_unicode_buffer(520)
        psapi.GetModuleFileNameExW(hproc, ctypes.c_void_p(h), buf, 520)
        mi = MODULEINFO(); psapi.GetModuleInformation(hproc, ctypes.c_void_p(h), ctypes.byref(mi), ctypes.sizeof(mi))
        mods.append({'path': buf.value, 'name': os.path.basename(buf.value), 'base': mi.lpBaseOfDll or 0, 'size': mi.SizeOfImage})
    mods.sort(key=lambda m: m['base']); return mods

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--seconds', type=float, default=60); ap.add_argument('--hz', type=float, default=100)
    ap.add_argument('--out', required=True); ap.add_argument('--pid', type=int)
    ap.add_argument('--stack', action='store_true', help='스택 위 512B 에서 호출자 추정값 3개도 센다(ReadProcessMemory · 읽기만)')
    ap.add_argument('--stackall', action='store_true', help='대기 중(ntdll 등) 표본도 호출자를 세고, 스레드별 상태·시작 주소를 기록')
    a = ap.parse_args()
    IDLE_MODS = {'ntdll.dll', 'win32u.dll', 'KERNELBASE.dll', 'KERNEL32.DLL', 'user32.dll'}
    CODE_MODS = {'TeamfightManager2.exe', "Summoner's Rift.dll", 'core.dll'}
    ap2 = None
    stk = (ctypes.c_uint64 * 64)(); callers = collections.Counter(); thr_state = collections.defaultdict(collections.Counter); thr_start = {}
    ntdll = ctypes.WinDLL('ntdll')
    pid = a.pid or find_pid()
    if not pid: print('게임 프로세스 없음'); return 2
    hproc = k32.OpenProcess(PROCESS_QI_VMREAD, False, pid)
    mods = modules_of(hproc); mods_t = time.time()
    bases = [m['base'] for m in mods]
    import bisect
    def where(rip):
        i = bisect.bisect_right(bases, rip) - 1
        if i >= 0 and rip < mods[i]['base'] + mods[i]['size']:
            n = mods[i]['name']
            if n.lower().startswith('core-') and n.lower().endswith('.dll'): n = 'core.dll'
            return n, rip - mods[i]['base']
        return '?', rip
    samples = collections.Counter(); per_thread = collections.Counter(); handles = {}
    ctx = CONTEXT(); ctx.ContextFlags = CONTEXT_CONTROL
    end = time.time() + a.seconds; period = 1.0 / a.hz; ticks = 0; miss = 0
    tids, tids_t = threads_of(pid), time.time()
    while time.time() < end:
        t0 = time.time()
        if t0 - mods_t > 5:                       # core 사본이 새로 올라오므로 5초마다 모듈 목록 갱신
            mods = modules_of(hproc); bases = [m['base'] for m in mods]; mods_t = t0
        if t0 - tids_t > 1:                       # 스레드 목록은 1초마다(스냅숏이 느려서)
            tids, tids_t = threads_of(pid), t0
        for tid in tids:
            h = handles.get(tid)
            if h is None:
                h = k32.OpenThread(THREAD_ALL, False, tid); handles[tid] = h
            if not h: continue
            if a.stackall and tid not in thr_start:
                sa = ctypes.c_uint64(); ntdll.NtQueryInformationThread(ctypes.c_void_p(h), 9, ctypes.byref(sa), 8, None)
                m0, r0 = where(sa.value); thr_start[tid] = '%s|%x' % (m0, r0)
            if k32.SuspendThread(h) == 0xFFFFFFFF: miss += 1; continue
            try:
                if k32.GetThreadContext(h, ctypes.byref(ctx)):
                    n, rva = where(ctx.Rip)
                    samples['%s|%x' % (n, rva)] += 1; per_thread[tid] += 1
                    if a.stack and (a.stackall or n not in IDLE_MODS):
                        # 스택 위쪽에서 코드 모듈을 가리키는 값 최대 3개(호출자 추정 · 읽기만)
                        got = ctypes.c_size_t()
                        if k32.ReadProcessMemory(hproc, ctypes.c_void_p(ctx.Rsp), stk, ctypes.sizeof(stk), ctypes.byref(got)):
                            cs = []
                            for q in stk[:got.value // 8]:
                                m2, r2 = where(q)
                                if m2 in CODE_MODS:
                                    cs.append('%s|%x' % (m2, r2))
                                    if len(cs) == 3: break
                            if cs: callers['%s|%x' % (n, rva) + ' <- ' + ' <- '.join(cs)] += 1
                            if a.stackall: thr_state[tid]['%s <- %s' % (n if n in IDLE_MODS else 'RUN:' + n, cs[0] if cs else '-')] += 1
                else:
                    miss += 1
            finally:
                k32.ResumeThread(h)
        ticks += 1
        dt = time.time() - t0
        if dt < period: time.sleep(period - dt)
    for h in handles.values():
        if h: k32.CloseHandle(h)
    names = collections.Counter()
    for k, v in samples.items(): names[k.split('|')[0]] += v
    out = {'pid': pid, 'seconds': a.seconds, 'hz': a.hz, 'rounds': ticks, 'miss': miss,
           'by_module': names.most_common(), 'per_thread': per_thread.most_common(),
           'modules': [{'name': m['name'], 'path': m['path'], 'base': m['base'], 'size': m['size']} for m in mods if not m['name'].lower().startswith('core-')][:400],
           'core_count': sum(1 for m in mods if m['name'].lower().startswith('core-')),
           'samples': dict(samples), 'callers': dict(callers), 'thr_state': {str(k): dict(v) for k, v in thr_state.items()}, 'thr_start': {str(k): v for k, v in thr_start.items()}}
    os.makedirs(os.path.dirname(a.out), exist_ok=True)
    json.dump(out, open(a.out, 'w', encoding='utf-8'))
    print('rounds', ticks, 'samples', sum(samples.values()), 'miss', miss)
    for n, v in names.most_common(12): print('%8d %s' % (v, n))
    return 0

if __name__ == '__main__':
    sys.exit(main())
