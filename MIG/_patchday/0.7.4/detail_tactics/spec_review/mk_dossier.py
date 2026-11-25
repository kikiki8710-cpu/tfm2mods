# -*- coding: utf-8 -*-
r"""전술 ↔ 명세_073 대조 자료(dossier) 만들기 → S1~S4.md (읽기 전용 · 2026-11-25)"""
import csv, glob, json, os, re, sys
HERE = os.path.dirname(os.path.abspath(__file__))
DT = os.path.dirname(HERE)
sys.path.insert(0, os.path.join(DT, 're', 'tools'))
from h import *      # noqa
SPEC = r'F:\claude\tfm2\.claude\worktrees\teamfarmacy2-decompile-c7ab05\mods_report\tfm2_judge_verify\명세_073'
MOD = r'F:\claude\tfm2mods\tfm2_detail_tactics'
B = json.load(open(MOD + r'\tools\patchday\baseline_0.7.3.json', encoding='utf-8'))
TG = {n: json.load(open(MOD + r'\tools\targets\%s_0.7.4.json' % n, encoding='utf-8')) for n in ('knobs', 'extra_lane', 'extra_combat', 'extra_ops', 'extra_verified')}
SEC = {}
for p in sorted(glob.glob(os.path.join(SPEC, '[01][0-9]_*.md'))):
    cur = None
    for i, l in enumerate(open(p, encoding='utf-8'), 1):
        m = re.match(r'### `([0-9a-f]+)`', l)
        if m:
            cur = SEC.setdefault(int(m.group(1), 16), dict(file=os.path.basename(p), line=i, lines=[]))
        elif l.startswith('## '):
            cur = None
        if cur is not None:
            cur['lines'].append(l.rstrip('\n'))
NEW = list(csv.DictReader(open(os.path.join(DT, 'recheck_074.csv'), encoding='utf-8-sig')))


def excerpt(sec, wins, dfl):
    out = []
    for l in sec['lines'][1:]:
        keep = l.startswith(('- 하는 일', '- 반환', '- [인자]', '- 모르는 것'))
        for a in re.findall(r'(?<![0-9a-f])([ef][0-9a-f]{5}|1[0-9a-f]{6})(?![0-9a-f])', l):
            v = int(a, 16)
            if any(w - 0x50 <= v <= w + 0x70 for w in wins): keep = True
        if l.startswith('|') and re.search(r'\| *%s\b' % re.escape(str(dfl)), l): keep = True
        if keep: out.append(l[:1500])
    return out


def asm(o, n=7):
    f = fn('o', o); l = rows('o', *f)
    i = next(k for k, x in enumerate(l) if x.address - A.BASE == o)
    return [fmt('o', x, '>' if k == i else ' ').replace('   ; ->', ' ;->') for k, x in enumerate(l) if i - n <= k <= i + n + 2]


parts = [[], [], [], []]
ts = [t for t in B['tactics'] if t['windows']]
size = sum(len(t['windows']) for t in ts)
acc = 0
for t in ts:
    parts[min(3, acc * 4 // size)].append(t); acc += len(t['windows'])
for k, ps in enumerate(parts, 1):
    L = ['# 전술 ↔ 명세 자료 S%d (전술 %d개)' % (k, len(ps)), '']
    for t in ps:
        L += ['', '## #%d `%s` — %s' % (t['index'], t['id'], t['name']),
              '- 설명: %s' % t['desc'], '- 기본 %s · 낮게 %s · 높게 %s · 범위 %s~%s · 대상 %s · 종류 %s · 탭 %s · 표시 %s · 포지션마스크 %s' % (
                  t['default'], t['low'], t['high'], t['min'], t['max'], t['scope'], t['kind'], t['tab'], t['visible'], t['pos_mask'])]
        own = {}
        for wi in t['windows']:
            w = B['windows'][wi]; ro = int(w['rva'], 16)
            own.setdefault(fn('o', ro)[0], []).append(ro)
            if w['source'] == 'knobs':
                s = TG['knobs']['knobs'][w['t_index']]['sites'][w['s_index']]
                note = {x: s.get(x) for x in ('role', 'operand_meaning', 'branch') if s.get(x)}
            else:
                s = TG[w['source']]['tactics'][w['t_index']]['sites'][w['s_index']]
                note = {x: s.get(x) for x in ('notes', 'tf') if s.get(x)}
            L += ['- 창 0.7.3 `%s` → 0.7.4 `%s` · 변환 %s' % (w['rva'], NEW[wi]['신'], [f['tf'] for f in w['fields']]),
                  '  - 모드 메모: ' + json.dumps(note, ensure_ascii=False)[:900], '```'] + asm(ro) + ['```']
        for o, ws in own.items():
            s = SEC.get(o)
            if s:
                L += ['- 명세 `%x` (%s:%d~%d) — %s' % (o, s['file'], s['line'], s['line'] + len(s['lines']) - 1, s['lines'][0][4:]), '  발췌(전문은 파일에서 읽을 것):'] + ['  > ' + x for x in excerpt(s, ws, t['default'])]
            else:
                L.append('- 명세 `%x` 없음' % o)
    open(os.path.join(HERE, 'S%d.md' % k), 'w', encoding='utf-8', newline='\n').write('\n'.join(L) + '\n')
    print(k, len(ps), sum(len(t['windows']) for t in ps), os.path.getsize(os.path.join(HERE, 'S%d.md' % k)))
