# -*- coding: utf-8 -*-
"""0.7.3 뷰 등록 함수(RVA 0x22a64e0)를 읽기 전용으로 추상 해석해 등록 이름 -> 등록 객체(그림 키/태그/수치) 표를 만든다.

게임 코드를 실행하지 않는다. exe 파일의 명령을 순서대로 읽어 상수 레지스터/메모리만 따라간다.
- 등록 함수는 할당 실패 분기(je 오류 처리)만 있는 직선 코드라 분기는 타지 않는다(fallthrough).
- 모르는 값은 None 바이트로 두고 결과에 '?'로 남긴다(추측해서 채우지 않음).
"""
import bisect
import hashlib
import json
import re
import struct
import sys
from pathlib import Path

import capstone
import pefile
from capstone import x86 as X

ROOT = Path(__file__).resolve().parents[1]
EXE = r'C:/Program Files (x86)/Steam/steamapps/common/Teamfight Manager2/TeamfightManager2.exe'
EXPECT = '629609b59ba96a918fbad40ba7bc5694a31a28f8e9fccf3ec3e7156df4cfd846'
FUNC = int(sys.argv[1], 16) if len(sys.argv) > 1 else 0x22a64e0
ALLOC = 0x3673310
BASE = 0x140000000
STACK = 0x70000000
HEAP0 = 0x80000000

raw = Path(EXE).read_bytes()
assert hashlib.sha256(raw).hexdigest() == EXPECT, '게임 exe 해시가 0.7.3 기준과 다름'
pe = pefile.PE(data=raw, fast_load=True)
pe.parse_data_directories(directories=[3])
secs = [(s.VirtualAddress, s.VirtualAddress + max(s.Misc_VirtualSize, s.SizeOfRawData), s.get_data(), s.Name.rstrip(b'\0').decode()) for s in pe.sections]
fn = [(x.struct.BeginAddress, x.struct.EndAddress) for x in pe.DIRECTORY_ENTRY_EXCEPTION]
starts = [a for a, _ in fn]
begin, end = fn[bisect.bisect_right(starts, FUNC) - 1]


def img(rva, n):
    for a, b, d, _ in secs:
        if a <= rva and rva + n <= b:
            o = rva - a
            out = d[o:o + n]
            return out + b'\0' * (n - len(out))
    return None


def sec_name(rva):
    for a, b, _, n in secs:
        if a <= rva < b:
            return n
    return None


md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_64)
md.detail = True
code = img(begin, end - begin)

R = {}
XM = {}
MEM = {}
heap_next = HEAP0
blocks = {}
entries = []
unknown_ops = {}
SUB = {}
for base64_, names in {
    'rax': ('eax', 'ax', 'al'), 'rbx': ('ebx', 'bx', 'bl'), 'rcx': ('ecx', 'cx', 'cl'), 'rdx': ('edx', 'dx', 'dl'),
    'rsi': ('esi', 'si', 'sil'), 'rdi': ('edi', 'di', 'dil'), 'rbp': ('ebp', 'bp', 'bpl'), 'rsp': ('esp', 'sp', 'spl')}.items():
    SUB[base64_] = (base64_, 8)
    for n, w in zip(names, (4, 2, 1)):
        SUB[n] = (base64_, w)
for i in range(8, 16):
    SUB[f'r{i}'] = (f'r{i}', 8)
    SUB[f'r{i}d'] = (f'r{i}', 4)
    SUB[f'r{i}w'] = (f'r{i}', 2)
    SUB[f'r{i}b'] = (f'r{i}', 1)

R['rsp'] = list(struct.pack('<Q', STACK))


def getreg(name):
    if name.startswith('xmm') or name.startswith('ymm'):
        return list(XM.get(name[1:], [None] * 16))
    b, w = SUB[name]
    return list(R.get(b, [None] * 8)[:w])


def setreg(name, v):
    if name.startswith('xmm') or name.startswith('ymm'):
        XM[name[1:]] = (v + [None] * 16)[:16]
        return
    b, w = SUB[name]
    if w == 8:
        R[b] = (v + [None] * 8)[:8]
    elif w == 4:
        R[b] = (v + [None] * 4)[:4] + [0] * 4
    else:
        cur = list(R.get(b, [None] * 8))
        cur[:w] = v[:w]
        R[b] = cur


def num(v):
    if v is None or any(x is None for x in v):
        return None
    return int.from_bytes(bytes(v), 'little')


def addr_of(ins, op):
    m = op.mem
    if m.base == X.X86_REG_RIP:
        return BASE + ins.address + ins.size + m.disp
    total = m.disp
    if m.base:
        b = num(getreg(ins.reg_name(m.base)))
        if b is None:
            return None
        total += b
    if m.index:
        k = num(getreg(ins.reg_name(m.index)))
        if k is None:
            return None
        total += k * m.scale
    return total & 0xffffffffffffffff


def load(a, n):
    if a is None:
        return [None] * n
    if BASE <= a < BASE + 0x10000000:
        d = img(a - BASE, n)
        return list(d) if d is not None else [None] * n
    return [MEM.get(a + i) for i in range(n)]


def store(a, v):
    if a is None:
        return
    for i, x in enumerate(v):
        MEM[a + i] = x


def string_at(p, n):
    b = load(p, n)
    if any(x is None for x in b):
        return None
    try:
        s = bytes(b).decode('utf-8')
    except UnicodeDecodeError:
        return None
    return s


def describe(p, depth=0):
    """힙 블록을 8바이트 칸으로 풀고 String(cap,ptr,len)을 문자열로 표시."""
    size = blocks.get(p)
    if size is None:
        return None
    out = []
    o = 0
    while o + 8 <= size:
        q = [num(load(p + o + 8 * k, 8)) for k in range(3)] if o + 24 <= size else [num(load(p + o, 8)), None, None]
        if q[1] in blocks and q[2] is not None and 0 < q[2] <= 200 and blocks[q[1]] >= q[2] and q[0] is not None and (q[2] <= q[0] <= 4096 or q[0] in (0, 0xffffffffffffffff)):
            s = string_at(q[1], q[2])
            if s is not None and re.fullmatch(r'[ -~]+', s):
                out.append({'o': o, 's': s, **({} if q[2] <= q[0] <= 4096 else {'capWord': q[0]})})
                o += 24
                continue
        v = q[0]
        item = {'o': o}
        if v is None:
            item['raw'] = ''.join('??' if x is None else f'{x:02x}' for x in load(p + o, 8))
        elif BASE <= v < BASE + 0x10000000:
            item['rva'] = hex(v - BASE)
        elif v in blocks and depth < 3:
            item['box'] = describe(v, depth + 1)
        else:
            item['u'] = v
            item['hex'] = ''.join(f'{x:02x}' for x in struct.pack('<Q', v))
            lo, hi = v & 0xffffffff, v >> 32
            f = [struct.unpack('<f', struct.pack('<I', k))[0] for k in (lo, hi)]
            if any(1e-4 < abs(k) < 1e5 for k in f):
                item['f32'] = [round(k, 6) for k in f]
        out.append(item)
        o += 8
    return out


def check_entry(a, pc):
    """a 에 8바이트가 저장된 직후: a-0x20..a 가 String + data 포인터면 등록 항목."""
    vt = num(load(a, 8))
    if vt is None or not (BASE <= vt < BASE + 0x10000000) or sec_name(vt - BASE) != '.rdata':
        return
    cap, ptr, n, data = (num(load(a - 0x20 + 8 * k, 8)) for k in range(4))
    if cap is None or ptr not in blocks or n is None or not (0 < n <= 100) or cap < n:
        return
    name = string_at(ptr, n)
    if not name or not re.fullmatch(r'[A-Za-z0-9_]+', name):
        return
    if entries and entries[-1]['name'] == name and entries[-1]['slot'] == a:
        return
    entries.append({'name': name, 'pc': hex(pc), 'slot': a, 'vtable': hex(vt - BASE),
                    'data': describe(data) if data in blocks else ('zst' if data in (1, 2, 4, 8) else None if data is None else hex(data)),
                    'size': blocks.get(data)})


def interpret(start, stop):
    global heap_next
    n_ins = 0
    for ins in md.disasm(img(start, stop - start), start):
        n_ins += 1
        mn = ins.mnemonic
        ops = ins.operands
        if mn in ('mov', 'movabs', 'movups', 'movaps', 'movdqu', 'movdqa', 'movupd', 'movapd', 'movss', 'movsd', 'movq', 'movd', 'movzx'):
            d, s = ops[0], ops[1]
            if s.type == X.X86_OP_IMM:
                v = list(struct.pack('<Q', s.imm & 0xffffffffffffffff))[:max(d.size, 1)]
            elif s.type == X.X86_OP_REG:
                v = getreg(ins.reg_name(s.reg))
            else:
                v = load(addr_of(ins, s), s.size)
            if mn == 'movzx':
                v = v + [0] * (d.size - len(v))
            if d.type == X.X86_OP_REG:
                nm = ins.reg_name(d.reg)
                if nm.startswith('xmm') and mn in ('movss', 'movsd', 'movq', 'movd') and s.type != X.X86_OP_REG:
                    v = v[:s.size] + [0] * (16 - s.size)
                elif nm.startswith('xmm') and mn in ('movq', 'movd'):
                    v = v[:s.size] + [0] * (16 - s.size)
                elif nm.startswith('xmm') and mn in ('movss', 'movsd'):
                    cur = getreg(nm)
                    w = 4 if mn == 'movss' else 8
                    v = v[:w] + cur[w:]
                setreg(nm, v if len(v) >= d.size else v + [None] * (d.size - len(v)))
            else:
                a = addr_of(ins, d)
                store(a, v[:d.size])
                if a is not None and d.size >= 8:
                    check_entry(a, ins.address)
                    if d.size == 16:
                        check_entry(a + 8, ins.address)
        elif mn == 'lea':
            a = addr_of(ins, ops[1])
            setreg(ins.reg_name(ops[0].reg), list(struct.pack('<Q', a)) if a is not None else [None] * 8)
        elif mn in ('xor', 'pxor', 'xorps', 'xorpd') and ops[0].type == ops[1].type == X.X86_OP_REG and ops[0].reg == ops[1].reg:
            setreg(ins.reg_name(ops[0].reg), [0] * ops[0].size)
        elif mn == 'call':
            tgt = ops[0].imm if ops[0].type == X.X86_OP_IMM else None
            if tgt == ALLOC:
                n = num(getreg('r8')) or 0
                p = heap_next
                heap_next += (n + 0x3f) & ~0x1f
                blocks[p] = n
                keep = list(struct.pack('<Q', p))
            else:
                keep = [None] * 8
                # 문자열 복제/포맷 등 다른 호출은 모른다: 출력 인자(rcx)가 스택이면 앞 24바이트를 모름으로
                c = num(getreg('rcx'))
                if c is not None and STACK - 0x100000 < c < STACK + 0x100000:
                    store(c, [None] * 24)
            for k in ('rcx', 'rdx', 'r8', 'r9', 'r10', 'r11'):
                R[k] = [None] * 8
            for k in ('mm0', 'mm1', 'mm2', 'mm3', 'mm4', 'mm5'):
                XM.pop(k, None)
            R['rax'] = keep
        elif mn in ('sub', 'add') and ops[0].type == X.X86_OP_REG and ops[1].type == X.X86_OP_IMM:
            nm = ins.reg_name(ops[0].reg)
            v = num(getreg(nm))
            w = ops[0].size
            setreg(nm, list(struct.pack('<Q', (v + (ops[1].imm if mn == 'add' else -ops[1].imm)) & 0xffffffffffffffff))[:w] if v is not None else [None] * w)
        elif mn == 'sub' and ins.reg_name(ops[0].reg) == 'rsp':
            # 큰 스택 확보(mov eax,N; call __chkstk; sub rsp,rax): 절대값은 필요 없으므로 새 기준을 준다
            R['rsp'] = list(struct.pack('<Q', STACK))
        elif mn == 'push':
            v = num(R['rsp'])
            R['rsp'] = list(struct.pack('<Q', v - 8))
        elif mn in ('test', 'cmp', 'nop', 'je', 'jne', 'jmp', 'jb', 'jae', 'ja', 'jbe', 'int3', 'ud2', 'ret', 'pop', 'js', 'jns', 'jo'):
            pass
        else:
            unknown_ops[mn] = unknown_ops.get(mn, 0) + 1
            if ops and ops[0].type == X.X86_OP_REG:
                nm = ins.reg_name(ops[0].reg)
                if nm in SUB or nm.startswith('xmm'):
                    setreg(nm, [None] * ops[0].size)
    return n_ins


def reset():
    global R, XM, MEM, blocks, heap_next, entries
    R.clear(); XM.clear(); MEM.clear(); blocks.clear(); entries.clear()
    heap_next = HEAP0
    R['rsp'] = list(struct.pack('<Q', STACK))
    R['rcx'] = list(struct.pack('<Q', STACK + 0x10000))


def closure(vt):
    """클로저 vtable -> 호출 함수가 만드는 (문자열들, 함수). 실행하지 않고 할당 블록의 글자만 모은다."""
    w = struct.unpack('<8Q', img(vt, 64))
    f = w[5] - BASE
    if sec_name(f) != '.text':
        return None
    i = bisect.bisect_right(starts, f) - 1
    stop = fn[i][1] if fn[i][0] == f else f + 0x200
    reset()
    interpret(f, stop)
    out = []
    for p, n in blocks.items():
        t = string_at(p, n)
        if t and re.fullmatch(r'[ -~]+', t):
            out.append(t)
    return {'fn': hex(f), 'strings': out}


count = interpret(begin, end)
main = list(entries)
cache = {}
for e in main:
    if not isinstance(e['data'], list):
        continue
    for x in e['data']:
        if 'rva' in x:
            k = int(x['rva'], 16)
            if k not in cache:
                try:
                    cache[k] = closure(k)
                except Exception as ex:
                    cache[k] = {'error': str(ex)}
            if cache[k] and cache[k].get('strings'):
                e.setdefault('closures', {})[x['rva']] = cache[k]
entries = main
# 같은 항목이 임시 자리에서 최종 배열로 복사될 때 두 번 보인다 -> 내용 기준으로 한 번만
seen = set(); uniq = []
for e in entries:
    k = json.dumps([e['name'], e['vtable'], e['data']], sort_keys=True)
    if k not in seen:
        seen.add(k); uniq.append(e)

out = ROOT / '_tmp/logs' / f'view_registry_{begin:x}_073.json'
out.write_text(json.dumps({'exe': EXPECT, 'function': hex(begin), 'end': hex(end), 'instructions': count, 'unhandled': unknown_ops, 'entries': uniq}, ensure_ascii=False, indent=1), 'utf-8')
print(f'함수 {begin:x}..{end:x} 명령 {count} 등록 {len(uniq)} 고유이름 {len(set(e["name"] for e in entries))} vtable종류 {len(set(e["vtable"] for e in entries))} 미처리 {unknown_ops}')
