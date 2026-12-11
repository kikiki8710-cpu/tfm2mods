# -*- coding: utf-8 -*-
r"""normnames — G20 R1(같은 (base, off) 를 명세마다 다른 이름으로 부름)을 원장에서 정규화한다.

    python MIG\normnames.py [--apply]

대상: sharedchk 가 R1 으로 잡은 그룹만. 그룹의 '깨끗한' 이름(식별자·점·첨자·@ 만) 중 가장 많이 쓰인 것이
2회 이상이고 과반 후보일 때 정본으로 삼는다. 여러 오프셋을 한 칸에 몰아 적은 행(`+0x..` 로 시작)과
enum variant 로 갈리는 이름은 건드리지 않는다. 원래 이름은 note 앞 `(원래 표기: …)` 로 보존.
"""
import collections, datetime, io, json, os, re, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import sharedchk as SH
SPEC = os.path.join(HERE, '_spec', 'specs20.json')
V3 = os.path.join(HERE, '_spec', 'specs20_v3.json')
CLEAN = re.compile(r'^[A-Za-z_][A-Za-z0-9_.@\[\]{}|]*$')


def nf(r):
    return 'name' if 'name' in r else 'field'


def of(r):
    return 'offset' if 'offset' in r else 'off'


def main():
    V = json.load(io.open(V3, encoding='utf-8'))
    err, _ = SH.check(V['specs'] if isinstance(V, dict) else V)
    bad = {k for (rule, k, _, _) in err if rule == 'R1'}
    D = json.load(io.open(SPEC, encoding='utf-8'))
    rows = collections.defaultdict(list)
    for i, s in enumerate(D['specs']):
        for fld in ('reads', 'writes'):
            for r in s.get(fld) or []:
                if isinstance(r, dict) and r.get(nf(r)):
                    k = (SH.norm_base(r.get('base')), SH.norm_off(r.get(of(r))))
                    if k in bad:
                        rows[k].append((i, r))
    n, groups = 0, 0
    for k, lst in sorted(rows.items()):
        c = collections.Counter(r[nf(r)].strip() for _, r in lst)
        clean = [(x, m) for x, m in c.most_common() if CLEAN.match(x)]
        if not clean or clean[0][1] < 2 or (len(clean) > 1 and clean[0][1] == clean[1][1]):
            continue
        canon = clean[0][0]
        groups += 1
        for i, r in lst:
            old = r[nf(r)].strip()
            if old == canon or old.lstrip().startswith('+') or '/' in old:
                continue
            if SH.variant_split(SH.norm_name(old), SH.norm_name(canon)):
                continue
            r[nf(r)] = canon
            r['note'] = (u'(원래 표기: %s) ' % old) + (r.get('note') or '')
            n += 1
            if '-v' in sys.argv:
                print(u'  #%d %s %s: %s → %s' % (i, k[0], k[1], old, canon))
    print(u'R1 그룹 %d · 정규화 그룹 %d · 바뀐 행 %d' % (len(bad), groups, n))
    if '--apply' in sys.argv:
        bak = SPEC.replace('.json', '.bak-%s-normnames.json' % datetime.date.today())
        io.open(bak, 'w', encoding='utf-8', newline='').write(io.open(SPEC, encoding='utf-8').read())
        io.open(SPEC, 'w', encoding='utf-8', newline='').write(json.dumps(D, ensure_ascii=False, indent=1))
        print(u'적용 · 백업 %s' % bak)


if __name__ == '__main__':
    main()
