# specdiff 재분석 대상(EDITED/CODECHG/LOST/GUESS) × 명세 원장 layer × judge_verify DIFF=0 기록 → 우선순위 표
import json, re, sys, os, collections
sys.stdout.reconfigure(encoding='utf-8')
H = os.path.dirname(os.path.abspath(__file__))
S = json.load(open(r'C:/tfm2mods/MIG/_spec/specs20.json', encoding='utf-8'))['specs']
rep = open(os.path.join(H, 'specdiff_061_062.md'), encoding='utf-8').read()
led = open(r'C:/Users/jungs/Desktop/claude/tfm2/mods_report/tfm2_judge_verify/00_상태원장.md', encoding='utf-8').read()
# 상태원장 표 행: | i | # | name | ... DIFF 0 ...
diff0 = set()
for l in led.splitlines():
    m = re.match(r'\|\s*(\d+)\s*\|\s*(\d+)\s*\|\s*`([^`]+)`', l)
    if m and 'DIFF 0' in l: diff0.add(m.group(3))
sec = None
rows = []
for l in rep.splitlines():
    m = re.match(r'## (\w+) \((\d+)\)', l)
    if m: sec = m.group(1); continue
    m = re.match(r'- #(\d+) (\S+)\s+(\S+)(?: → (\S+))?', l)
    if m and sec in ('EDITED', 'CODECHG', 'LOST', 'GUESS'):
        i = int(m.group(1)); sp = S[i]
        assert sp['name'].split('::')[-1] in m.group(2) or m.group(2).split('::')[-1] in sp['name'], (i, sp['name'], m.group(2))
        full = sp['id']
        rows.append(dict(i=i, sec=sec, name=m.group(2), layer=sp.get('layer'), knobs=len(sp.get('knobs') or []),
                         diff0=any(k in diff0 for k in (sp['name'], m.group(2), full, full.replace('__', '::'))),
                         bytes=(sp.get('exe') or {}).get('bytes', 0), old=m.group(3), new=m.group(4)))
print('대상', len(rows), collections.Counter(r['sec'] for r in rows))
print('layer 분포', collections.Counter(r['layer'] for r in rows).most_common())
print('DIFF=0 기록 있는 것', sum(r['diff0'] for r in rows))
json.dump(rows, open(os.path.join(H, 'triage.json'), 'w', encoding='utf-8'), ensure_ascii=False, indent=0)
