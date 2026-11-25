# -*- coding: utf-8 -*-
r"""spec_diff — 명세_073 2,015함수 전부의 0.7.3↔0.7.4 정규화 명령 대조 (2026-11-25 · 읽기 전용)

    python -X utf8 spec_diff.py            # 짝짓기 + 대조 → pairs.json · spec_table.csv · spec_summary.md · diffs\<rva>.txt

짝짓기(위에서부터, 나온 짝은 되돌리지 않는다)
  1) skel 이 구·신 모두 1개  2) 콜슬롯: 명령 니모닉 열이 같은 짝의 k 번째 call/jmp 대상끼리(다수결)
  3) 이웃: 이미 짝인 함수의 바로 앞/뒤 함수가 같은 skel  4) 남은 것은 콜러 투표/크기·니모닉 유사도 → 사람 확인 표시
대조(명령 단위, 전부 값까지)
  같음          = 레지스터·스택 변위·즉치·구조체 변위·호출 대상(짝)·읽기전용 데이터 내용 전부 같음
  레지스터·프레임만 = 니모닉 열 같음 + 레지스터 이름·rsp/rbp 변위·프레임 크기 즉치만 다름
  내용 바뀜      = 그 밖 전부(diffs 폴더에 상세)
  짝 없음
가변 전역(.data)은 내용 대신 「구 주소→신 주소」 1:1 여부를 본다.
"""
import time
import sys, os, csv, json, pickle, collections, difflib, bisect, re
sys.path.insert(0, r'F:\claude\tfm2mods\MIG')
import aidiff as A
from capstone import Cs, CS_ARCH_X86, CS_MODE_64
from capstone.x86 import X86_OP_MEM, X86_OP_IMM, X86_OP_REG, X86_REG_RIP

HERE = os.path.dirname(os.path.abspath(__file__))
OLD = r'F:\claude\tfm2\tfm2_0.7.3\TeamfightManager2.exe'
NEW = r'F:\claude\tfm2\tfm2_0.7.4\TeamfightManager2.exe'
SPEC = r'F:\claude\tfm2\.claude\worktrees\teamfarmacy2-decompile-c7ab05\mods_report\tfm2_judge_verify\명세_073\함수목록.csv'
MODS = r'F:\claude\tfm2mods'
md = Cs(CS_ARCH_X86, CS_MODE_64); md.detail = True
HI = A.BASE + 0x8000000


class V:
    def __init__(s, exe, tok):
        s.img = A.Img(exe)
        P = pickle.load(open(os.path.join(MODS, '_fnidx_%s.pkl' % tok), 'rb'))
        s.idx = P['idx']; s.by_skel = P['by_skel']
        s.cg = pickle.load(open(os.path.join(MODS, '_cg_%s.pkl' % tok), 'rb'))
        pk = os.path.join(HERE, '_loc_%s.pkl' % tok)
        if os.path.exists(pk):
            s.loc = pickle.load(open(pk, 'rb'))
        else:
            s.loc = A.find_locations(s.img); pickle.dump(s.loc, open(pk, 'wb'))
        s.order = sorted(s.idx)
        s.pos = {a: i for i, a in enumerate(s.order)}
        s.leaf = {}              # unwind 없는 함수: rva -> size (call 대상 + 명세 목록)
        s._seq = {}
        s.text = next((va, va + sz) for nm, va, sz, pr in s.img.secs if nm == '.text')

    def sec(s, r):
        for nm, va, sz, pr in s.img.secs:
            if va <= r < va + sz:
                return nm

    def size(s, a):
        return s.idx[a]['size'] if a in s.idx else s.leaf.get(a)

    def leaf_size(s, a):
        """unwind 없는 잎 함수의 끝 = int3/다음 함수 시작 전, 흐름을 따라 마지막 ret/jmp 까지"""
        i = bisect.bisect_right(s.order, a)
        lim = min(s.order[i] if i < len(s.order) else a + 0x1000, a + 0x2000)
        far = a; end = None
        for x in md.disasm(s.img.code(a, lim - a), A.BASE + a):
            r = x.address - A.BASE
            m = x.mnemonic
            if m.startswith('j') and x.operands and x.operands[0].type == X86_OP_IMM:
                t = x.operands[0].imm - A.BASE
                if a <= t < lim:
                    far = max(far, t)
            if (m in ('ret', 'ud2') or m == 'jmp') and r + x.size > far:
                end = r + x.size
                break
        return (end or lim) - a

    def seq(s, a):
        if a not in s._seq:
            n = s.size(a)
            s._seq[a] = list(md.disasm(s.img.code(a, n), A.BASE + a))
        return s._seq[a]


O = V(OLD, '073'); N = V(NEW, '074')
rows = list(csv.DictReader(open(SPEC, encoding='utf-8-sig')))
spec = [int(x['rva_0.7.3'], 16) for x in rows]
for a, x in zip(spec, rows):
    if a not in O.idx:
        O.leaf[a] = int(x['바이트'])

def opcodes(a, b):
    p = 0
    while p < len(a) and p < len(b) and a[p] == b[p]: p += 1
    q = 0
    while q < len(a) - p and q < len(b) - p and a[-1 - q] == b[-1 - q]: q += 1
    out = [('equal', 0, p, 0, p)] if p else []
    ma, mb = a[p:len(a) - q], b[p:len(b) - q]
    for t, i1, i2, j1, j2 in difflib.SequenceMatcher(None, ma, mb, autojunk=False).get_opcodes():
        out.append((t, i1 + p, i2 + p, j1 + p, j2 + p))
    if q: out.append(('equal', len(a) - q, len(a), len(b) - q, len(b)))
    return out


# ───────────────────────────── 짝짓기
pm = {}; how = {}; rev = {}


def put(o, n, h):
    if o in pm or n in rev:
        return False
    pm[o] = n; rev[n] = o; how[o] = h
    return True


for sk, lo in O.by_skel.items():
    ln = N.by_skel.get(sk, ())
    if len(lo) == 1 and len(ln) == 1:
        put(lo[0], ln[0], 'SKEL')
print('SKEL 유일', len(pm))


def isfn(v, r):
    return v.text[0] <= r < v.text[1]


def mn(v, a):
    return [x.mnemonic for x in v.seq(a)]


def calls(v, a):
    b, e = a, a + v.size(a)
    out = []
    for x in v.seq(a):
        t = None
        if x.mnemonic == 'call' or x.mnemonic.startswith('j'):
            if x.operands and x.operands[0].type == X86_OP_IMM:
                t = x.operands[0].imm - A.BASE
        elif x.mnemonic == 'lea' and x.operands[1].type == X86_OP_MEM and x.operands[1].mem.base == X86_REG_RIP:
            t = x.address + x.size + x.operands[1].mem.disp - A.BASE
            if not isfn(v, t):
                t = None
        if t is not None and not (b <= t < e):
            out.append((x.address - A.BASE - b, t))
    return out


def slot_pairs(o, n):
    """같은 니모닉 열이면 명령 위치로, 아니면 정렬 등가 블록 안에서만 콜 대상 짝"""
    a, b = O.seq(o), N.seq(n)
    ma = [x.mnemonic for x in a]; mb = [x.mnemonic for x in b]
    if ma == mb:
        idx = [(i, i) for i in range(len(a))]
    else:
        idx = []
        for tag, i1, i2, j1, j2 in opcodes(ma, mb):
            if tag == 'equal' and i2 - i1 >= 6:
                idx += [(i1 + k, j1 + k) for k in range(i2 - i1)]
    out = []
    for i, j in idx:
        x, y = a[i], b[j]
        tx = ty = None
        for (z, img, base, who) in ((x, O, o, 0), (y, N, n, 1)):
            t = None
            if (z.mnemonic == 'call' or z.mnemonic.startswith('j')) and z.operands and z.operands[0].type == X86_OP_IMM:
                t = z.operands[0].imm - A.BASE
            elif z.mnemonic == 'lea' and z.operands[1].type == X86_OP_MEM and z.operands[1].mem.base == X86_REG_RIP:
                t = z.address + z.size + z.operands[1].mem.disp - A.BASE
                if not isfn(img, t):
                    t = None
            if t is not None and base <= t < base + img.size(base):
                t = None
            if who == 0: tx = t
            else: ty = t
        if tx is not None and ty is not None:
            out.append((tx, ty))
    return out


def ensure(v, a):
    if a in v.idx or a in v.leaf:
        return True
    if not isfn(v, a):
        return False
    i = bisect.bisect_right(v.order, a) - 1
    if i >= 0 and v.order[i] < a < v.order[i] + v.idx[v.order[i]]['size']:
        return False                     # 다른 함수 중간
    v.leaf[a] = v.leaf_size(a)
    return True


# 대상 = 명세 함수 + 그 콜러(직접) + 콜리
want = set(spec)
seen = set()


def vote_round(fns, label):
    votes = collections.defaultdict(collections.Counter)
    for f in fns:
        if f in pm and ensure(O, f) and ensure(N, pm[f]):
            for tx, ty in slot_pairs_c(f, pm[f]):
                votes[tx][ty] += 1
    got = 0
    for tx, c in sorted(votes.items(), key=lambda kv: -sum(kv[1].values())):
        if tx in pm:
            continue
        (ty, k), *rest = c.most_common(2)
        if rest and rest[0][1] * 3 > k:
            continue
        if ensure(O, tx) and ensure(N, ty):
            got += put(tx, ty, '%s(%d/%d)' % (label, k, sum(c.values())))
    return got, votes


def nbr_round():
    got = 0
    for o in list(pm):
        n = pm[o]
        if o not in O.pos or n not in N.pos:
            continue
        for d in (1, -1):
            i, j = O.pos[o] + d, N.pos[n] + d
            while 0 <= i < len(O.order) and 0 <= j < len(N.order):
                a, b = O.order[i], N.order[j]
                if a in pm or b in rev or O.idx[a]['skel'] != N.idx[b]['skel']:
                    break
                put(a, b, 'NBR'); got += 1
                i += d; j += d
    return got


_sp = {}
def slot_pairs_c(o, n):
    if o not in _sp:
        _sp[o] = slot_pairs(o, n)
        if o not in want:
            O._seq.pop(o, None); N._seq.pop(n, None)
    return _sp[o]


def scope_now():
    sc = set(want)
    for a in want:
        if a not in pm:
            sc |= set([c for c in O.cg['caller'].get(a, ()) if c in pm][:40])
    return sc


for k in range(6):
    t0 = time.time()
    g1, votes = vote_round(scope_now(), 'SLOT')
    g2 = nbr_round()
    print('round', k, '%.0fs' % (time.time() - t0), 'slot', g1, 'nbr', g2, '남음', sum(1 for a in want if a not in pm))
    if not g1 and not g2:
        break
# 잎 함수·나머지: 콜러 투표 1건이라도
left = [a for a in want if a not in pm]
print('남은', [hex(x) for x in left])
for a in left:
    for o2, c in votes.get(a, {}).items():
        print('   투표', hex(a), hex(o2), c, '이미 짝=', hex(rev.get(o2, 0)), how.get(rev.get(o2)))
for a in left:
    # 바로 앞뒤 짝 함수의 같은 간격 + 니모닉 열
    i = bisect.bisect_right(O.order, a) - 1
    cand = []
    for d, j in ((-1, i), (1, i + 1)):
        while 0 <= j < len(O.order) and O.order[j] not in pm:
            j += d
        o2 = O.order[j]
        g = a - (o2 + O.idx[o2]['size']) if d < 0 else o2 - a
        n2 = pm[o2]
        lo, hi = (n2 + N.idx[n2]['size'], n2 + N.idx[n2]['size'] + 0x800) if d < 0 else (n2 - 0x1800, n2)
        ma = mn(O, a)
        for r in range((lo + 15) // 16 * 16, hi, 16):
            if r in rev or not ensure(N, r):
                continue
            mb = mn(N, r)
            q = difflib.SequenceMatcher(None, ma, mb, autojunk=False).ratio() if abs(len(ma) - len(mb)) < 40 else 0
            if q > 0.9:
                cand.append((q, r))
    cand = sorted(set(cand), reverse=True)
    print('  ', hex(a), [(round(q, 3), hex(r)) for q, r in cand[:4]])
    if cand and (len(cand) == 1 or cand[0][0] > cand[1][0]):
        put(a, cand[0][1], 'LEAF_NEAR')

# 사람 확정: 같은 본체 사본이 하나로 합쳐진 것(콜 자리 · 명령 열로 확인)
MANUAL = {0xea72b0: 0xea2ee0}
for a, b in MANUAL.items():
    if a not in pm and ensure(O, a) and ensure(N, b):
        pm[a] = b; how[a] = 'MANUAL'

# ───────────────────────────── 대조
glb = collections.defaultdict(collections.Counter)      # 구 .data 주소 → 신
rod = collections.defaultdict(collections.Counter)      # 구 .rdata 주소 → 신
callee_bad = []


def rd(v, t, n):
    return v.img.code(t, n)


def canon_data(t, u, sz, depth=0):
    """구 t 와 신 u 의 읽기전용 데이터가 같은 뜻인가 → (같음, 설명)"""
    L1, L2 = O.loc.get(t), N.loc.get(u)
    if L1 or L2:
        return (L1 == L2, 'LOC %s %s' % (L1, L2))
    s1, s2 = O.sec(t), N.sec(u)
    if s1 != s2:
        return (False, 'sec %s %s' % (s1, s2))
    if s1 == '.text':
        return (pair_ok(t, u), 'fn %x %x' % (t, u))
    if s1 == '.data':
        glb[t][u] += 1
        return (True, 'glb')
    rod[t][u] += 1
    a, b = rd(O, t, sz), rd(N, u, sz)
    if a == b:
        return (True, 'eq')
    # 8바이트 단위로 포인터면 따라간다
    if len(a) >= 8 and len(a) == len(b) and len(a) % 8 == 0:
        for k in range(0, len(a), 8):
            p, q = int.from_bytes(a[k:k + 8], 'little'), int.from_bytes(b[k:k + 8], 'little')
            if p == q:
                continue
            if A.BASE <= p < HI and A.BASE <= q < HI:
                if depth < 3 and canon_data(p - A.BASE, q - A.BASE, 8, depth + 1)[0]:
                    continue
                return (False, 'ptr %x %x' % (p - A.BASE, q - A.BASE))
            if 0x1000 <= p < 0x8000000 and 0x1000 <= q < 0x8000000:          # IAT 이름 RVA
                if rd(O, p + 2, 32).split(b'\0')[0] == rd(N, q + 2, 32).split(b'\0')[0]:
                    continue
            return (False, 'data %s %s' % (a.hex(), b.hex()))
        return (True, 'ptr')
    return (False, 'data %s %s' % (a.hex(), b.hex()))


skel_ok = {}


def pair_ok(t, u):
    if t in pm or u in rev:
        return pm.get(t) == u
    if not (ensure(O, t) and ensure(N, u)):
        # 함수 중간(청크·꼬리)이면 owner 짝 + 같은 오프셋
        fo, fn_ = O.img.owner(t), N.img.owner(u)
        if fo and fn_ and pm.get(fo[0]) == fn_[0]:
            return True
        return False
    k = (t, u)
    if k not in skel_ok:
        if t in O.idx and u in N.idx:
            skel_ok[k] = O.idx[t]['skel'] == N.idx[u]['skel']
        else:
            skel_ok[k] = mn(O, t) == mn(N, u)
    return skel_ok[k]


def jt_entries(v, t, fb, fe, n):
    out = []
    for k in range(n):
        w = int.from_bytes(rd(v, t + 4 * k, 4), 'little', signed=True)
        if not (fb <= t + w < fe):
            break
        out.append(t + w)
    return out


REGCLS = {}


def rc(name):
    if not name: return ''
    if name.startswith('xmm'): return 'X'
    if name.startswith('ymm'): return 'Y'
    if name.startswith('r') and (name[1:].isdigit() or name in ('rax', 'rbx', 'rcx', 'rdx', 'rsi', 'rdi', 'rbp', 'rsp')): return 'Q'
    if name.startswith('e') or name.endswith('d'): return 'D'
    if name.endswith('w') or name in ('ax', 'bx', 'cx', 'dx', 'si', 'di', 'bp', 'sp'): return 'W'
    return 'B'


def stackreg(n):
    return n in ('rsp', 'rbp')


def cmp_fn(o, n):
    """→ dict(cls, n_old, n_new, regs, stack, notes[], diffs[])"""
    a, b = O.seq(o), N.seq(n)
    so, sn = O.size(o), N.size(n)
    ma, mb = [x.mnemonic for x in a], [x.mnemonic for x in b]
    # 구조 정렬용 키(레지스터·스택·rip 무시)
    def key(x, base, size):
        k = []
        for op in x.operands:
            if op.type == X86_OP_REG: k.append(('r', rc(x.reg_name(op.reg))))
            elif op.type == X86_OP_IMM:
                v = op.imm
                if A.BASE <= v < HI: k.append(('rel',) if base <= v - A.BASE < base + size else ('fn',))
                else: k.append(('i', v))
            else:
                m = op.mem
                if m.base == X86_REG_RIP: k.append(('rip', op.size))
                else:
                    bn, ix = x.reg_name(m.base) if m.base else '', x.reg_name(m.index) if m.index else ''
                    st = bn == 'rsp' or (bn == 'rbp' and m.disp and abs(m.disp) >= 0x8)
                    k.append(('m', 'S' if st else 'D', bool(ix), m.scale, None if st else m.disp, op.size))
        return (x.mnemonic, tuple(k))
    ka = [key(x, o, so) for x in a]; kb = [key(x, n, sn) for x in b]
    if ma == mb:
        ops = [('equal', 0, len(a), 0, len(b))]
    else:
        ops = opcodes(ka, kb)
    amap = {}
    ast = {x.address - A.BASE for x in a}; bst = {x.address - A.BASE for x in b}
    for tag, i1, i2, j1, j2 in ops:
        if i2 - i1 == j2 - j1:
            for k in range(i2 - i1):
                amap[a[i1 + k].address - A.BASE] = b[j1 + k].address - A.BASE
    reg = st = 0; soft = []
    notes = []; hard = []; frame = []
    for tag, i1, i2, j1, j2 in ops:
        if tag != 'equal':
            hard.append((tag, i1, i2, j1, j2)); continue
        for k in range(i2 - i1):
            x, y = a[i1 + k], b[j1 + k]
            if len(x.operands) != len(y.operands):
                notes.append(('ops', x, y, '')); continue
            for p, q in zip(x.operands, y.operands):
                if p.type != q.type or p.size != q.size:
                    notes.append(('optype', x, y, '')); continue
                if p.type == X86_OP_REG:
                    if p.reg != q.reg: reg += 1
                elif p.type == X86_OP_IMM:
                    u, w = p.imm, q.imm
                    if A.BASE <= u < HI and A.BASE <= w < HI:
                        t, r = u - A.BASE, w - A.BASE
                        if o <= t < o + so or n <= r < n + sn:
                            if amap.get(t, r) != r: notes.append(('jmp', x, y, '내부 분기 대상 다름'))
                        elif not pair_ok(t, r):
                            notes.append(('callee', x, y, '%x→%x (짝 %s)' % (t, r, '%x' % pm[t] if t in pm else '없음')))
                    elif u != w:
                        if x.mnemonic in ('sub', 'add') and x.operands[0].type == X86_OP_REG and x.reg_name(x.operands[0].reg) == 'rsp':
                            st += 1; frame.append((u, w))
                        elif x.mnemonic in ('mov',) and x.operands[0].type == X86_OP_REG and x.reg_name(x.operands[0].reg) == 'eax' and i1 + k < 20 and any(z.mnemonic == 'call' for z in a[i1 + k:i1 + k + 2]):
                            st += 1; frame.append((u, w))
                        else:
                            notes.append(('imm', x, y, '%x→%x' % (u & (2**64 - 1), w & (2**64 - 1))))
                else:
                    m, l = p.mem, q.mem
                    if (m.base == X86_REG_RIP) != (l.base == X86_REG_RIP):
                        notes.append(('mem', x, y, '')); continue
                    if m.base == X86_REG_RIP:
                        t = x.address + x.size + m.disp - A.BASE; r = y.address + y.size + l.disp - A.BASE
                        sz = p.size if x.mnemonic != 'lea' else 8
                        # 점프표?
                        jt = None
                        if x.mnemonic == 'lea' and O.sec(t) == '.rdata':
                            e1 = jt_entries(O, t, o, o + so, 600); e2 = jt_entries(N, r, n, n + sn, 600)
                            if len(e1) >= 2 and len(e2) >= 2:
                                for z, c in enumerate(e1):           # 명령 시작이 아닌 칸부터는 이웃 표
                                    if c not in ast: e1 = e1[:z]; break
                                for z, c in enumerate(e2):
                                    if c not in bst: e2 = e2[:z]; break
                                bad = [(hex(c), hex(d)) for c, d in zip(e1, e2) if amap.get(c, d) != d]
                                jt = True
                                if bad: notes.append(('jt', x, y, '%d/%d칸 · 다른 %s' % (len(e1), len(e2), bad[:4])))
                                elif len(e1) != len(e2): notes.append(('jtlen', x, y, '%d/%d칸(뒤는 이웃 표일 수 있음)' % (len(e1), len(e2))))
                        if jt is None:
                            ok, why = canon_data(t, r, sz)
                            if not ok and x.mnemonic == 'lea' and why.startswith('data'):
                                da, db = rd(O, t, 8), rd(N, r, 8)
                                e = next((z for z in range(8) if da[z] != db[z]), 8)
                                pa, pb = (t + e) & ~7, (r + e) & ~7
                                qa, qb = int.from_bytes(rd(O, pa, 8), 'little'), int.from_bytes(rd(N, pb, 8), 'little')
                                isp = A.BASE <= qa < HI and A.BASE <= qb < HI
                                if e >= 2 and (isp or e >= 4): ok = True; soft.append((x, y, e, da.hex(), db.hex()))
                            if not ok: notes.append(('data', x, y, '%x→%x %s' % (t, r, why)))
                    else:
                        bx, by = x.reg_name(m.base) if m.base else '', y.reg_name(l.base) if l.base else ''
                        if m.base != l.base or m.index != l.index:
                            reg += 1
                        if m.scale != l.scale:
                            notes.append(('scale', x, y, ''))
                        if m.disp != l.disp:
                            if stackreg(bx) and stackreg(by): st += 1
                            else: notes.append(('disp', x, y, '%x→%x' % (m.disp, l.disp)))
    if hard or notes: cls = '내용 바뀜'
    elif reg or st: cls = '레지스터·프레임만'
    else: cls = '같음'
    return dict(cls=cls, n_old=len(a), n_new=len(b), reg=reg, stack=st, frame=frame, notes=notes, hard=hard, seqs=(a, b), soft=soft)


DD = os.path.join(HERE, 'diffs')
os.makedirs(DD, exist_ok=True)
for f in os.listdir(DD):
    os.remove(os.path.join(DD, f))


def fm(x):
    return '%8x  %s %s' % (x.address - A.BASE, x.mnemonic, x.op_str)


res = []
for a, x in zip(spec, rows):
    if a not in pm:
        res.append(dict(rva=a, cls='짝 없음', row=x, new=None)); continue
    n = pm[a]; ensure(N, n)
    if a in O.leaf and n in N.leaf: N.leaf[n] = O.leaf[a]; N._seq.pop(n, None)
    r = cmp_fn(a, n)
    r.update(rva=a, row=x, new=n)
    res.append(r)
    if r['cls'] != '같음':
        s, t = r['seqs']
        with open(os.path.join(DD, '%x.txt' % a), 'w', encoding='utf-8') as f:
            f.write('%s  구 %x (%d명령 %dB) → 신 %x (%d명령 %dB)  %s\n짝 근거 %s · 레지스터 %d · 스택 %d · 프레임 %s\n구역 %s · %s\n' % (
                r['cls'], a, r['n_old'], O.size(a), n, r['n_new'], N.size(n), x['파일'], how[a], r['reg'], r['stack'], r['frame'], x['구역'], x['이름']))
            for nt in r['notes']:
                f.write('* %s | - %s | + %s | %s\n' % (nt[0], fm(nt[1]), fm(nt[2]), nt[3]))
            for tag, i1, i2, j1, j2 in r['hard']:
                f.write('--- %s 구[%d:%d] 신[%d:%d]\n' % (tag, i1, i2, j1, j2))
                for z in s[max(0, i1 - 3):i1]: f.write('      %s\n' % fm(z))
                for z in s[i1:i2]: f.write('  -   %s\n' % fm(z))
                for z in t[j1:j2]: f.write('  +   %s\n' % fm(z))
    r.pop('seqs', None)

sf = collections.Counter((z[2], z[3][:z[2] * 2]) for r in res for z in r.get('soft', []))
print('앞부분만 같은 lea 데이터(이웃 데이터가 다름):', sf)
cnt = collections.Counter(r['cls'] for r in res)
print(cnt)
print('짝 근거', collections.Counter(re.sub(r'\(.*', '', how[a]) for a in spec if a in pm))
gbad = {hex(k): {hex(u): c for u, c in v.items()} for k, v in glb.items() if len(v) > 1}
grev = collections.defaultdict(set)
for k, v in glb.items():
    for u in v: grev[u].add(k)
gbad2 = {hex(u): [hex(z) for z in k] for u, k in grev.items() if len(k) > 1}
print('.data 전역 1:1 위반', len(gbad), list(gbad.items())[:5], len(gbad2), list(gbad2.items())[:5])
with open(os.path.join(HERE, 'spec_table.csv'), 'w', encoding='utf-8-sig', newline='') as f:
    w = csv.writer(f)
    w.writerow(['rva_0.7.3', 'rva_0.7.4', '판정', '구 명령', '신 명령', '레지스터', '스택', '짝 근거', '파일', '구역', '이름', '실행대조_0.7.3', '다른 점'])
    for r in res:
        x = r['row']
        w.writerow(['%x' % r['rva'], '%x' % r['new'] if r['new'] else '', r['cls'], r.get('n_old', ''), r.get('n_new', ''), r.get('reg', ''), r.get('stack', ''),
                    how.get(r['rva'], ''), x['파일'], x['구역'], x['이름'], x['실행대조_0.7.3'],
                    ' '.join('%s×%d' % kv for kv in collections.Counter(nt[0] for nt in r.get('notes', [])).items()) + (' 블록%d' % len(r['hard']) if r.get('hard') else '')])
json.dump({'%x' % o: '%x' % n for o, n in pm.items()}, open(os.path.join(HERE, 'pairs.json'), 'w'))
print('내용 바뀜:')
for r in res:
    if r['cls'] in ('내용 바뀜', '짝 없음'):
        print('  %x→%s %s %s/%s notes %s hard %d | %s | %s' % (r['rva'], r['new'] and '%x' % r['new'], r['row']['구역'], r.get('n_old'), r.get('n_new'),
              dict(collections.Counter(nt[0] for nt in r.get('notes', []))), len(r.get('hard', [])), how.get(r['rva']), r['row']['이름'][:60]))
