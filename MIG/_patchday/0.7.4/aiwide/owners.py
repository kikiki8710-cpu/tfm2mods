# -*- coding: utf-8 -*-
# 상세전술 owner 함수(창이 든 함수) + Caller 사례의 호출자 함수가 명세 대조표 어느 칸인지
import json, csv, collections, bisect, sys, pickle
sys.path.insert(0, r'F:\claude\tfm2mods\MIG')
import aidiff as A
T = json.load(open(r'..\detail_tactics\track.json', encoding='utf-8'))
tab = {int(r['rva_0.7.3'], 16): r for r in csv.DictReader(open('spec_table.csv', encoding='utf-8-sig'))}
O = A.Img(r'F:\claude\tfm2\tfm2_0.7.3\TeamfightManager2.exe')
base = json.load(open(r'F:\claude\tfm2mods\tfm2_detail_tactics\tools\patchday\baseline_0.7.3.json', encoding='utf-8'))
verd = {t['id']: t['verdict'] for t in T['tactics']}
own = collections.defaultdict(set); callers = collections.defaultdict(set)
def walk(o, f):
    if isinstance(o, dict):
        for k, v in o.items():
            if k == 'ret_rva': f.append(int(v, 16))
            else: walk(v, f)
    elif isinstance(o, list):
        for v in o: walk(v, f)
for w in base['windows']:
    f = O.owner(int(w['rva'], 16)) if 'rva' in w else None
    own[f[0]].add(w['tactic_id'])
    r = []; walk({k: v for k, v in w.items() if k not in ('callers',)}, r)
    for x in r:
        g = O.owner(x)
        callers[g[0] if g else x].add(w['tactic_id'])
def st(a): return tab[a]['판정'] if a in tab else '명세에 없음'
for nm, d in (('owner', own), ('호출자', callers)):
    c = collections.Counter(st(a) for a in d)
    print('##', nm, len(d), dict(c))
    for a in sorted(d):
        if st(a) != '같음':
            print('  %x %s %s 전술 %s' % (a, st(a), tab[a]['이름'][:50] if a in tab else '', ['%s(%s)' % (t, verd[t]) for t in sorted(d[a])]))
with open('owner_table.csv', 'w', encoding='utf-8-sig', newline='') as f:
    w = csv.writer(f); w.writerow(['종류', 'rva_0.7.3', 'rva_0.7.4', '대조표 칸', '전술', '이름'])
    for nm, d in (('owner', own), ('호출자', callers)):
        for a in sorted(d): w.writerow([nm, '%x' % a, tab[a]['rva_0.7.4'] if a in tab else '', st(a), ' '.join(sorted(d[a])), tab[a]['이름'] if a in tab else ''])
