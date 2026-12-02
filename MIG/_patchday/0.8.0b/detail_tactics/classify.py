# 상세전술 0.7.4→0.8.0b 추적 결과(track.json)를 AI 변경 분석 원문(aiwide W*/U*.md)과 맞대어 전술별 분류표를 만든다.
# 출력: classify.md (전술별 한 줄 + 창별 owner 판정) · classify.json
import glob, json, os, re
HERE = os.path.dirname(os.path.abspath(__file__))
AI = os.path.join(HERE, '..', 'aiwide')
d = json.load(open(os.path.join(HERE, 'track', 'track.json'), encoding='utf-8'))

# W/U 원문 줄 색인: 16진 토큰(0x 없이 소문자) → [(파일, 줄번호, 행동변화?, 줄 요약)]
idx = {}
for p in sorted(glob.glob(os.path.join(AI, 'W*.md')) + glob.glob(os.path.join(AI, 'U*.md'))):
    fn = os.path.basename(p)
    for i, line in enumerate(open(p, encoding='utf-8'), 1):
        toks = set(t.lower().lstrip('0') for t in re.findall(r'(?:0x)?([0-9a-fA-F]{5,8})\b', line))
        beh = ('행동변화' in line) or ('**행동' in line)
        for t in toks:
            idx.setdefault(t, []).append((fn, i, beh, line.strip()[:160]))

def key(rva):
    return rva.lower().replace('0x', '').lstrip('0') if rva else ''

def owner_refs(w):
    o = (w.get('detail') or {}).get('owner') or {}
    old = o.get('old'); new = o.get('new')
    def h(v):
        if isinstance(v, list) and v: v = v[0]
        if isinstance(v, int): return '%x' % v
        if isinstance(v, str): return key(v)
        return ''
    return h(old), h(new), o.get('loc_verdict', ''), o

rows = []
for t in d['tactics']:
    wins = [w for w in d['windows'] if w['tactic'] == t['index']]
    beh = []; refs = set(); verd = set(); owners = []
    for w in wins:
        oo, on, lv, _ = owner_refs(w)
        verd.add(lv)
        owners.append((oo, on, lv))
        for k in (oo, on):
            for (fn, ln, b, s) in idx.get(k, []):
                refs.add('%s:%d' % (fn, ln))
                if b: beh.append('%s:%d' % (fn, ln))
    if t['verdict'] == 'AUTO':
        cls = 'PORT(자동)'
    elif beh:
        cls = 'RE(owner 행동변화)'
    elif t['worst'] in ('SITE_MISSING', 'OWNER_MISSING'):
        cls = 'RE(자리 재탐색)'
    elif t['worst'] == 'LOGIC_CHANGED':
        cls = '검토(로직 의심)'
    else:
        cls = '검토(주체 재지정)'
    rows.append(dict(index=t['index'], id=t['id'], name=t['name'], tab=t['tab'], visible=t['visible'], source=t['source'],
                     verdict=t['verdict'], worst=t['worst'], codes=t['codes'], cls=cls, nwin=len(wins),
                     owners=sorted(set('%s→%s(%s)' % o for o in owners)), beh=sorted(set(beh)), refs=sorted(refs)))

json.dump(rows, open(os.path.join(HERE, 'classify.json'), 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
from collections import Counter
c = Counter(r['cls'] for r in rows); cv = Counter(r['cls'] for r in rows if r['visible'])
out = ['# 상세전술 0.7.4→0.8.0b 전술 분류 (track × aiwide 원문 · 자동 생성 classify.py)', '',
       '| 분류 | 전술 | 그중 화면 표시 |', '|---|---:|---:|']
for k in sorted(c): out.append('| %s | %d | %d |' % (k, c[k], cv[k]))
out += ['', '| # | 전술 | 탭 | 표시 | 추적기 | 창 | 분류 | owner 구→신(Location) | 원문 행동변화 근거 |', '|---|---|---|---|---|---|---|---|---|']
for r in sorted(rows, key=lambda r: (r['cls'], r['index'])):
    out.append('| %d | %s `%s` | %s | %s | %s | %d %s | %s | %s | %s |' % (
        r['index'], r['name'], r['id'], r['tab'], 'O' if r['visible'] else '-', r['worst'], r['nwin'],
        ','.join('%s%d' % (k[:4], v) for k, v in r['codes'].items()), r['cls'], ' · '.join(r['owners']), ' '.join(r['beh'][:4])))
open(os.path.join(HERE, 'classify.md'), 'w', encoding='utf-8', newline='\n').write('\n'.join(out) + '\n')
print('\n'.join(out[:8]))
