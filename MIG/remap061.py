# -*- coding: utf-8 -*-
r"""remap061 — 소스는 같지만 구조체 배치가 바뀐 명세의 오프셋·상수를 0.6.1 값으로 옮긴다(offmap 정렬 근거).

    python MIG\remap061.py [--only 18,47] [-v]      # 미리보기
    python MIG\remap061.py --apply

1) 함수별 정렬 대응(offmap.pairs) 중 확정(또는 ≥75% 다수)인 disp 대응을 그 명세 표의 같은 오프셋 행에 적용.
2) 그 명세에서 대응을 못 얻었지만 옛 함수에만 있던 오프셋은, 1) 에서 모은 (base, 옛) → 새 전역 대응이 유일하면 적용.
3) logic 의 `+0xOLD`/`@0xOLD` 토큰은 그 명세에서 옮긴 오프셋만, 한 번의 치환으로(연쇄 방지) 바꾼다.
   같은 옛 오프셋이 표에서 base 별로 다른 새 값으로 가면 logic 은 건드리지 않고 보고한다.
4) constants 의 값이 즉치 대응에서 확정이면 값/hex 를 바꾸고 보고(logic 속 숫자는 자동으로 안 바꾼다).
대상: addr_058·addr 가 있고 0.6.1 재작성/신규 이력이 없는 명세(EDITED 대기분 제외).
"""
import argparse, collections, datetime, io, json, os, re, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import offmap as OM
import sharedchk as SH
SPEC = os.path.join(HERE, '_spec', 'specs20.json')
DONE = ('0.6.1 재작성', '0.6.1 재라벨', '0.6.1 재핀', '신규(0.6.1)')


def hexi(x):
    try:
        x = str(x).strip().lower()
        return int(x, 16) if x.startswith('0x') else None
    except Exception:
        return None


def okmap(m):
    out = {}
    for x, c in m.items():
        if x <= 0 or set(c) == {x}:
            continue
        top, n = c.most_common(1)[0]
        if n / float(sum(c.values())) >= 0.75 and top != x:
            out[x] = (top, n)
    return out


def offk(r):
    return 'offset' if 'offset' in r else 'off'


def rows(s):
    for fld in ('reads', 'writes'):
        for r in s.get(fld) or []:
            if isinstance(r, dict) and hexi(r.get(offk(r))) is not None:
                yield fld, r


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--only'); ap.add_argument('--apply', action='store_true'); ap.add_argument('-v', action='store_true')
    ap.add_argument('--old'); ap.add_argument('--new')
    ap.add_argument('--key', default='addr_058', help='구 주소 필드(주간 비교 후에는 addr_prev)')
    a = ap.parse_args()
    if a.old and a.new:
        OM.use(a.old, a.new)
    K = a.key
    D = json.load(io.open(SPEC, encoding='utf-8'))
    T = []
    for i, s in enumerate(D['specs']):
        e = s.get('exe') or {}
        if not e.get(K) or not e.get('addr') or e.get('stale') or e.get(K) == e.get('addr'):
            continue
        if 'EDITED' in (e.get('repin') or '') or (K == 'addr_058' and any(any(m in h for m in DONE) for h in s.get('history') or [])):
            continue
        T.append(i)
    if a.only:
        T = [int(x) for x in a.only.split(',')]
    # 1차: 함수별 대응
    local, lost, imaps, born, lowr = {}, {}, {}, {}, {}
    glob = collections.defaultdict(collections.Counter)
    for i in T:
        e = D['specs'][i]['exe']
        dm, im, ratio = OM.pairs(int(e[K], 16), int(e['addr'], 16))
        if ratio < 0.95:
            lowr[i] = ratio
            continue                                   # 골격이 다르면 코드가 바뀐 것 — 자동 이동 금지(수동 재작성 대상)
        nd = set(OM.pairs_newdisps(int(e['addr'], 16)))
        od = set(OM.pairs_newdisps(int(e[K], 16), '0.5.8'))
        lo, bo = od - nd, nd - od                      # 옛 함수에만 / 새 함수에만 있는 disp
        # ★정렬 대응은 '옛 값이 사라지고 새 값이 생긴' 쌍만 믿는다(명령 재배열로 생긴 순열 대응은 버린다)
        local[i] = {o: nn for o, nn in okmap(dm).items() if o in lo and nn[0] in bo}
        oi, ni = set(OM.imms_of(int(e[K], 16), '0.5.8')), set(OM.imms_of(int(e['addr'], 16)))
        imaps[i] = {o: nn[0] for o, nn in okmap(im).items() if o in oi - ni and nn[0] in ni - oi}
        lost[i] = lo
        born[i] = bo
        for _, r in rows(D['specs'][i]):
            o = hexi(r[offk(r)])
            if o in local[i] and o >= 0x60 and '+' not in str(r.get('base')):
                glob[(SH.norm_base(r.get('base')), o)][local[i][o][0]] += 1
    # 명세마다 다른 새 값으로 가는 (base, 옛) 은 필드 의미가 바뀌었을 수 있다 → 자동 적용 금지, 수동 검토
    C = {k for k, c in glob.items() if len(c) > 1}
    G = {k: c.most_common(1)[0][0] for k, c in glob.items() if len(c) == 1 and sum(c.values()) >= 2}
    rep, nrow, nspec, nconst, nman = [], 0, 0, 0, 0
    today = str(datetime.date.today())
    for i in T:
        if i not in local:
            continue
        s = D['specs'][i]
        moved = {}                                     # old → set(new) (logic 치환용)
        lines = []
        for fld, r in rows(s):
            o = hexi(r[offk(r)])
            b = SH.norm_base(r.get('base'))
            n, how = None, ''
            if u'remap061 제외' in (r.get('note') or ''):
                continue
            if (b, o) in C and o in lost[i]:
                lines.append(u'  ⚠수동 검토 %s %s +0x%x (명세별 대응 갈림 %s)' % (fld, b, o, dict((hex(k), v) for k, v in glob[(b, o)].items())))
                continue
            if o in local[i] and (local[i][o][1] >= 2 or glob[(b, o)][local[i][o][0]] >= 2):
                n, how = local[i][o][0], '함수'
            elif (b, o) in G and o in lost[i] and G[(b, o)] in born[i]:
                n, how = G[(b, o)], '전역'
            if n is None or o < 0x60 or '+' in str(r.get('base')):
                continue                               # 작은 오프셋·중첩 base 는 레지스터 base 가 달라 정렬 대응을 못 믿는다
            r[offk(r)] = '0x%x' % n
            moved.setdefault(o, set()).add(n)
            lines.append(u'  %s %s +0x%x → +0x%x (%s) %s' % (fld, b, o, n, how, r.get('name') or r.get('field') or ''))
        # logic
        L = s.get('logic') or ''
        amb = {o for o, ns in moved.items() if len(ns) > 1}
        sub = {o: ns.pop() for o, ns in moved.items() if o not in amb}
        if sub and isinstance(L, str):
            pat = re.compile(r'(?<=[+@])0x(%s)(?![0-9a-fA-F])' % '|'.join('%x' % o for o in sorted(sub, reverse=True)))
            L2, k = pat.subn(lambda m: '0x%x' % sub[int(m.group(1), 16)], L)
            if k:
                s['logic'] = L2
                lines.append(u'  logic 토큰 %d곳 치환' % k)
        if amb:
            lines.append(u'  ⚠logic 미치환(표에서 base 별로 갈림): ' + ' '.join('0x%x' % o for o in amb))
        # constants
        for c in s.get('constants') or []:
            if not isinstance(c, dict):
                continue
            v = c.get('value')
            if isinstance(v, int) and v in imaps[i] and abs(v) >= 3:
                lines.append(u'  const %d → %d (%s)' % (v, imaps[i][v], (c.get('role') or '')[:40]))
                c['value'] = imaps[i][v]; c['hex'] = hex(imaps[i][v]); nconst += 1
        # 남은 낡은 행(옛 함수에만 있고 대응 못 얻음)
        stale = [u'%s+0x%x' % (SH.norm_base(r.get('base')), hexi(r[offk(r)])) for _, r in rows(s)
                 if hexi(r[offk(r)]) in lost[i] and hexi(r[offk(r)]) not in local[i] and hexi(r[offk(r)]) not in moved.values()]
        if lines:
            nspec += 1; nrow += sum(1 for x in lines if x.startswith('  reads') or x.startswith('  writes'))
            nman += sum(1 for x in lines if x.startswith(u'  ⚠수동'))
            rep.append(u'#%d %s' % (i, s['name'])); rep += lines
            s.setdefault('history', []).append(u'%s 0.6.1 오프셋 재매핑(remap061) — 0.5.8↔0.6.1 명령어 정렬 대응으로 구조체 오프셋·상수 이동 반영' % today)
    rep.append(u'\n== 골격 일치율 < 0.95 (코드 변경 · 수동 재작성 대상) %d개' % len(lowr))
    rep += [u'  #%d %.3f %s' % (i, r, D['specs'][i]['name']) for i, r in sorted(lowr.items(), key=lambda x: x[1])]
    print(u'골격 불일치 %d' % len(lowr))
    print(u'대상 %d · 바뀐 명세 %d · 행 %d · 상수 %d · 수동 검토 %d' % (len(T), nspec, nrow, nconst, nman))
    if a.v or a.only:
        print(u'\n'.join(rep))
    io.open(os.path.join(os.environ.get('TEMP', '.'), 'claude', 'remap061.txt'), 'w', encoding='utf-8').write(u'\n'.join(rep))
    if a.apply:
        bak = SPEC.replace('.json', '.bak-%s-remap061.json' % datetime.datetime.now().strftime('%Y-%m-%d-%H%M%S'))
        io.open(bak, 'w', encoding='utf-8', newline='').write(io.open(SPEC, encoding='utf-8').read())
        io.open(SPEC, 'w', encoding='utf-8', newline='').write(json.dumps(D, ensure_ascii=False, indent=1))
        print(u'적용 · 백업 ' + bak)


if __name__ == '__main__':
    main()
