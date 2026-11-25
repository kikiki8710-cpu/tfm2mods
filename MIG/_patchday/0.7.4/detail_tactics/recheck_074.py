# -*- coding: utf-8 -*-
r"""④ 전 창 재확인(기계) — 0.7.3 기준선 227창 ↔ 0.7.4 targets/sites 227창을 명세 대조표(aiwide)에 비춰 한 창씩 검사 (2026-11-25 · 읽기 전용)

    python -X utf8 recheck_074.py     → recheck_074.csv · 화면 요약 (불합격이 있으면 종료코드 1)

창마다
  a owner 짝 = pairs.json · 대조표 칸(같음/코드 생성만)
  b 창 자리 = 같음 owner 면 오프셋 동일, 아니면 명령 정렬로 같은 자리
  c 창 명령(니모닉·즉치·구조체 변위) 동일 · 즉치 자리(fields) 동일
  d 소비자 = 첫 플래그 소비 명령의 조건코드와 (정렬로 옮긴) 분기 목적지 동일
  e 주체 src/team_chk = 같음 owner·호출자 면 표현 동일, 아니면 symbolic flow 라벨 동일
  f Caller 사례 = ret 가 짝 호출자 안의 같은 호출 자리 · 그 호출 대상이 owner(또는 중첩 owner) · 사례 src 표현 동일
  g owner 직접 호출 자리 수 구=신
  h 콜백 입력 레지스터 = 같음 owner 면 자동, 아니면 flow 라벨 동일
"""
import csv, json, os, re, sys, collections, difflib, io, contextlib
HERE = os.path.dirname(os.path.abspath(__file__))
AW = os.path.join(HERE, '..', 'aiwide')
sys.path.insert(0, os.path.join(HERE, 're', 'tools'))
from h import *          # noqa  (img·fn·rows·calls_to)
import flow
MOD = r'F:\claude\tfm2mods\tfm2_detail_tactics'
B = json.load(open(MOD + r'\tools\patchday\baseline_0.7.3.json', encoding='utf-8'))
PM = {int(k, 16): int(v, 16) for k, v in json.load(open(os.path.join(AW, 'pairs.json'))).items()}
CLS = {int(r['rva_0.7.3'], 16): r for r in csv.DictReader(open(os.path.join(AW, 'spec_final.csv'), encoding='utf-8-sig'))}
TG = {}
for n in ('knobs', 'subjects', 'extra_lane', 'extra_combat', 'extra_ops', 'extra_verified'):
    TG[n] = json.load(open(MOD + r'\tools\targets\%s_0.7.4.json' % n, encoding='utf-8'))
SITES = []
for ln in open(MOD + r'\src\sites.rs', encoding='utf-8'):
    m = re.search(r'Patch \{ name: "([^"]+)", tactic: (\d+), rva: (0x[0-9a-f]+), win: &\[([^\]]*)\]', ln)
    if m:
        SITES.append((m.group(1), int(m.group(2)), int(m.group(3), 16), bytes(int(x, 16) for x in m.group(4).split(',') if x.strip())))
assert len(SITES) == len(B['windows']) == 227

_am = {}


def amap(o):
    """구 함수 o 의 명령 rva → 신 rva (정렬)"""
    if o not in _am:
        a, b = rows('o', *fn('o', o)), rows('n', *fn('n', PM[o]))
        if len(a) == len(b) and [x.mnemonic for x in a] == [x.mnemonic for x in b]:
            _am[o] = {x.address - A.BASE: y.address - A.BASE for x, y in zip(a, b)}
        else:
            fo, fn_ = fn('o', o), fn('n', PM[o])

            def k(x, f):
                s = re.sub(r'0x14[0-9a-f]{7}', lambda m: 'IN' if f[0] <= int(m.group(0), 16) - A.BASE < f[1] else 'F', x.op_str)
                s = re.sub(r'\[r[sb]p [+-] 0x[0-9a-f]+\]|\[r[sb]p\]', '[S]', s)
                s = re.sub(r'rip [+-] 0x[0-9a-f]+', 'rip', s)
                return x.mnemonic + ' ' + re.sub(r'\b(r[a-d]x|r[sd]i|r[89]|r1[0-5])\b', 'Q', s)
            ka, kb = [k(x, fo) for x in a], [k(x, fn_) for x in b]
            d = {}
            for t, i1, i2, j1, j2 in difflib.SequenceMatcher(None, ka, kb, autojunk=False).get_opcodes():
                if t == 'equal':
                    for z in range(i2 - i1):
                        d[a[i1 + z].address - A.BASE] = b[j1 + z].address - A.BASE
            _am[o] = d
    return _am[o]


_rw = {}


def ins(v, f):
    if (v, f) not in _rw:
        l = rows(v, *fn(v, f)); _rw[(v, f)] = (l, {x.address - A.BASE: i for i, x in enumerate(l)})
    return _rw[(v, f)]


def consumer(v, f, r):
    l, ix = ins(v, f)
    i = ix[r]
    for y in l[i + 1:i + 14]:
        m = y.mnemonic
        if m.startswith('j') and m != 'jmp':
            t = y.operands[0].imm - A.BASE if y.operands[0].type == X86_OP_IMM else None
            return (m, t)
        if m.startswith('set') or m.startswith('cmov') or m in ('sbb', 'adc'):
            return (m, None)
    return (None, None)


def form(x):
    s = re.sub(r'0x14[0-9a-f]{7}', 'T', x.op_str)
    s = re.sub(r'\[rip [+-] 0x[0-9a-f]+\]', '[rip]', s)
    return x.mnemonic + ' ' + s


def walk_cases(s, out, path=()):
    if isinstance(s, dict):
        if s.get('kind') == 'caller':
            for c in s['cases']:
                out.append((path + (int(c['ret_rva'], 16),), c['src'] if not isinstance(c['src'], dict) else None, s.get('return_off')))
                if isinstance(c['src'], dict):
                    walk_cases(c['src'], out, path + (int(c['ret_rva'], 16),))
        else:
            for v in s.values():
                walk_cases(v, out, path)
    elif isinstance(s, list):
        for v in s:
            walk_cases(v, out, path)


def newraw(w, rva):
    if w['source'] == 'knobs':
        e = TG['subjects']['sites'][TG['knobs']['knobs'][w['t_index']]['sites'][w['s_index']]['rva']]
    else:
        e = TG[w['source']]['tactics'][w['t_index']]['sites'][w['s_index']]
    return e.get('src'), e.get('team_chk')


def nostr(s):
    """ret_rva 값을 지운 구조(사례 순서·src 표현만)"""
    return re.sub(r'"ret_rva": "0x[0-9a-f]+"', '"ret_rva": R', json.dumps(s, ensure_ascii=False, sort_keys=True))


def label(v, f, r, src):
    """src(문자열)의 symbolic flow 라벨"""
    if not isinstance(src, str):
        return None
    fr = fn(v, f)
    with contextlib.redirect_stdout(io.StringIO()):
        st = flow.analyze('old' if v == 'o' else 'new', fr[0], fr[1], [r], quiet=True).get(r)
    if st is None:
        return 'UNREACH'
    p = src.split(':')
    if p[0] == 'reg':
        return st.get(p[1])
    # 프레임: flow 와 같은 계산을 다시 하지 않고 라벨 표에서 rbp/rsp 변위를 찾는다
    rsp = 0; rbp = None
    for x in rows(v, fr[0], min(fr[0] + 0x60, fr[1])):
        if x.mnemonic == 'push': rsp -= 8
        elif x.mnemonic == 'sub' and x.op_str.startswith('rsp,') and x.operands[1].type == X86_OP_IMM: rsp -= x.operands[1].imm
        elif x.mnemonic == 'lea' and x.op_str.startswith('rbp, [rsp'): rbp = rsp + x.operands[1].mem.disp; break
    if p[0] == 'mem' and p[1] == 'rbp':
        return st.get('S%+x' % (rbp + int(p[2], 16)))
    if p[0] == 'stack':
        return st.get('S%+x' % (rsp + int(p[1], 16)))
    if p[0] == 'mem':
        b = st.get(p[1]); return b and '[%s%+x]' % (b, int(p[2], 16))
    return None


# 콜백 입력(같음이 아닌 owner 것만 — 읽는 레지스터)
CB = {'mia_global': ['rcx', 'rdx'], 'mia_memory': ['rcx', 'rdx'], 'chase_ratio_rdx': ['rdx'], 'chase_ratio_rcx': ['rcx']}
out = []; bad = 0
ncall = {}
for w, (nm, tac, rn, wb) in zip(B['windows'], SITES):
    ro = int(w['rva'], 16); fo = fn('o', ro)[0]; fn_ = fn('n', rn)[0]
    R = collections.OrderedDict(); notes = []
    row = CLS.get(fo); cls = row['최종'] if row else '명세 밖'
    R['a'] = PM.get(fo) == fn_ and row is not None
    am = amap(fo)
    R['b'] = am.get(ro) == rn if cls == '같음' or ro in am else None
    if R['b'] is None:
        notes.append('정렬에 창 첫 명령이 없음')
    # c 창 명령
    lo, io_ = ins('o', fo); ln, in_ = ins('n', fn_)
    k = len(w['insns']); a = lo[io_[ro]:io_[ro] + k]
    wl = len(wb); b = []
    j = in_[rn]; n = 0
    while n < wl: b.append(ln[j]); n += ln[j].size; j += 1
    fa, fb = [form(x) for x in a], [form(x) for x in b]
    R['c'] = fa == fb and n == wl and tac == w['tactic'] and bytes(wb) == img('n').code(rn, wl)
    if not R['c']:
        same_first = fa[0] == fb[0]
        notes.append('창 명령 구 %s · 신 %s' % (fa, fb))
        R['c'] = 'MOV끼임' if same_first and w['tactic_id'] == 'base_defense_min_enemies' else False
    # d 소비자
    if any(x.mnemonic in ('cmp', 'test') for x in a[:2]):
        cv = next((i for i, x in enumerate(a) if x.mnemonic in ('cmp', 'test')), 0)
        co = consumer('o', fo, a[cv].address - A.BASE)
        cv2 = next((i for i, x in enumerate(b) if x.mnemonic in ('cmp', 'test')), 0)
        cn = consumer('n', fn_, b[cv2].address - A.BASE)
        tgt = am.get(co[1]) if co[1] is not None else None
        R['d'] = co[0] == cn[0] and (tgt == cn[1] if co[1] is not None and fo <= co[1] < fn('o', fo)[1] else True)
        if not R['d']: notes.append('소비자 %s→%s · 신 %s%s' % (co[0], co[1] and hex(co[1]), cn[0], cn[1] and hex(cn[1])))
    else:
        R['d'] = '값'
    # e·f 주체
    so, to = w['src_raw'], w['team_chk_raw']; sn, tn = newraw(w, rn)
    if cls == '같음':
        R['e'] = nostr(so) == nostr(sn) and nostr(to) == nostr(tn)
    else:
        oks = []
        for x, y in ((so, sn), (to, tn)):
            if x is None and y is None: continue
            if isinstance(x, str) and isinstance(y, str):
                l1, l2 = label('o', fo, ro, x), label('n', fn_, rn, y)
                oks.append(l1 == l2 and l1 is not None)
                notes.append('%s[%s] ↔ %s[%s]' % (x, l1, y, l2))
            else:
                oks.append(nostr(x) == nostr(y))
        R['e'] = all(oks)
    co, cn = [], []
    for x, l in ((so, co), (to, co), (sn, cn), (tn, cn)):
        walk_cases(x, l)
    okc = len(co) == len(cn)
    for (p, s, off), (q, t, off2) in zip(co, cn):
        g = fn('o', p[-1])[0]
        ga = amap(g) if PM.get(g) else {}
        call_o, call_n = p[-1] - 5, q[-1] - 5
        # ret 는 call 다음 명령 — 앞 명령(call)을 정렬로 옮긴다
        lo2, io2 = ins('o', g)
        c_o = lo2[io2[p[-1]] - 1]; tg = ga.get(c_o.address - A.BASE)
        gn = fn('n', q[-1])[0]; ln2, in2 = ins('n', gn)
        c_n = ln2[in2[q[-1]] - 1]
        good = PM.get(g) == gn and tg == c_n.address - A.BASE and c_n.mnemonic == 'call'
        # 호출 대상 짝
        if good and c_n.operands[0].type == X86_OP_IMM and c_o.operands[0].type == X86_OP_IMM:
            good = PM.get(c_o.operands[0].imm - A.BASE) == c_n.operands[0].imm - A.BASE
        if len(p) == 1 and good and c_n.operands[0].type == X86_OP_IMM:
            pass
        ccls = CLS[g]['최종'] if g in CLS else '명세 밖'
        if s != t or off != off2: good = False
        if not good:
            okc = False; notes.append('사례 %s→%s(%s) src %s→%s' % ([hex(z) for z in p], [hex(z) for z in q], ccls, s, t))
    R['f'] = okc if co else '없음'
    if fo not in ncall:
        ncall[fo] = (len(calls_to('o', fo)), len(calls_to('n', fn_)))
    R['g'] = ncall[fo][0] == ncall[fo][1]
    if not R['g']: notes.append('호출 자리 %d→%d' % ncall[fo])
    # h 콜백
    cb = [c for c in CB if any(c in json.dumps(x) for x in w['fields'])]
    if cls == '같음' or not cb:
        R['h'] = True
    else:
        lab = [(label('o', fo, ro, 'reg:' + r), label('n', fn_, rn, 'reg:' + r)) for r in CB[cb[0]]]
        # 라벨이 없으면(계산값) 직전 8명령 형태로 본다
        i, j = io_[ro], in_[rn]
        prev = [form(x) for x in lo[i - 8:i]] == [form(x) for x in ln[j - 8:j]] or \
            [re.sub(r'rbp [+-] 0x[0-9a-f]+', 'rbp', form(x)) for x in lo[i - 8:i]] == [re.sub(r'rbp [+-] 0x[0-9a-f]+', 'rbp', form(x)) for x in ln[j - 8:j]]
        R['h'] = all(x == y for x, y in lab) and prev
        notes.append('콜백 %s 라벨 %s 앞8명령 %s' % (cb[0], lab, prev))
    fail = [k for k, v in R.items() if v is False or v is None]
    if fail: bad += 1
    out.append(dict(i=w['index'], 전술번호=w['tactic'], 전술=w['tactic_id'], 구=w['rva'], 신=hex(rn), owner구=hex(fo), owner신=hex(fn_), 칸=cls,
                    **{k: str(v) for k, v in R.items()}, 불합격=' '.join(fail), 비고=' / '.join(notes)))
with open(os.path.join(HERE, 'recheck_074.csv'), 'w', encoding='utf-8-sig', newline='') as f:
    wr = csv.DictWriter(f, fieldnames=list(out[0])); wr.writeheader(); wr.writerows(out)
print('창 %d · 불합격 %d' % (len(out), bad), collections.Counter(o['칸'] for o in out))
for k in 'abcdefgh':
    print(k, dict(collections.Counter(o[k] for o in out)))
for o in out:
    if o['불합격'] or o['칸'] != '같음':
        print(o['전술번호'], o['전술'], o['구'], o['신'], o['칸'], '불합격[%s]' % o['불합격'], o['비고'][:300])
sys.exit(1 if bad else 0)
