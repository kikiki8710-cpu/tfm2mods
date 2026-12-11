# -*- coding: utf-8 -*-
r"""vtremap — vtable 슬롯 행 전용 재매핑. remap061 은 disp 가 다른 구조체 필드와 수치가 겹치면(옛 값이 새 함수에도 남음) 옮기지 못한다.
여기서는 **call [reg+disp] 명령만** 정렬해 슬롯 대응을 뽑는다(구 슬롯이 새 함수의 call 에서 사라지고 새 슬롯이 생긴 쌍만).
    python MIG\vtremap.py [--apply]
"""
import collections, datetime, difflib, io, json, os, re, sys
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import offmap as OM
SPEC = os.path.join(HERE, '_spec', 'specs20.json')
SKIP = {53}   # #53: get_game_mode 0x40→0x38 은 오짝(0.6.1 AbstractGame vt+0x40 확정) — 수동 확인


def callslots(ver, rva):
    out = []
    for sh, ds, _ in OM.insns(OM.img(ver), rva):
        if sh.startswith('call ') and ds and '[' in sh:
            out.append((OM._REG.sub('R', sh), ds[0]))
    return out


def smap(o, n):
    a, b = callslots('0.5.8', o), callslots('0.6.1', n)
    sm = difflib.SequenceMatcher(None, [x[0] for x in a], [x[0] for x in b], autojunk=False)
    m = collections.defaultdict(collections.Counter)
    for i, j, k in sm.get_matching_blocks():
        for t in range(k):
            m[a[i + t][1]][b[j + t][1]] += 1
    olds, news = {x[1] for x in a}, {x[1] for x in b}
    out = {}
    for x, c in m.items():
        y, cnt = c.most_common(1)[0]
        if y != x and x not in news and y not in olds and cnt / float(sum(c.values())) >= 0.75:
            out[x] = y
    return out


def main():
    D = json.load(io.open(SPEC, encoding='utf-8'))
    today = str(datetime.date.today()); nrow = 0; rep = []
    for i, s in enumerate(D['specs']):
        e = s.get('exe') or {}
        if not e.get('addr_058') or not e.get('addr') or e.get('removed_in') or i in SKIP:
            continue
        rows = [r for f in ('reads', 'writes') for r in (s.get(f) or []) if isinstance(r, dict) and 'vtable' in str(r.get('base', '')).lower()]
        if not rows:
            continue
        try:
            mp = smap(int(e['addr_058'], 16), int(e['addr'], 16))
        except Exception:
            continue
        moved = {}
        for r in rows:
            k = 'offset' if 'offset' in r else 'off'
            try:
                o = int(str(r.get(k)), 16)
            except Exception:
                continue
            if o in mp:
                r[k] = '0x%x' % mp[o]; moved[o] = mp[o]; nrow += 1
                rep.append('#%d %s vt+0x%x → +0x%x %s' % (i, s['name'], o, mp[o], (r.get('name') or r.get('field') or '')[:40]))
        if moved and isinstance(s.get('logic'), str):
            pat = re.compile(r'((?:vt|vtable)\s*\+\s*)0x(%s)(?![0-9a-f])' % '|'.join('%x' % o for o in moved))
            s['logic'] = pat.sub(lambda m: m.group(1) + '0x%x' % moved[int(m.group(2), 16)], s['logic'])
            s.setdefault('history', []).append('%s vtable 슬롯 재매핑(vtremap) — call 명령 정렬로 0.6.1 슬롯 반영' % today)
    print('\n'.join(rep)); print('행 %d' % nrow)
    if '--apply' in sys.argv:
        bak = SPEC.replace('.json', '.bak-%s-vtremap.json' % datetime.datetime.now().strftime('%Y-%m-%d-%H%M%S'))
        io.open(bak, 'w', encoding='utf-8', newline='').write(io.open(SPEC, encoding='utf-8').read())
        io.open(SPEC, 'w', encoding='utf-8', newline='').write(json.dumps(D, ensure_ascii=False, indent=1))
        print('적용 · 백업 ' + bak)


if __name__ == '__main__':
    main()
