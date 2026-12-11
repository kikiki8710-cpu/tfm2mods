import json, collections, sys, os
sys.stdout.reconfigure(encoding='utf-8')
H = os.path.dirname(os.path.abspath(__file__))
T = json.load(open(os.path.join(H, 'truth.json')))
rows = {}
for l in open(os.path.join(H, 'bsim_out.tsv')).read().splitlines()[1:]:
    p = l.split('\t')
    rows[int(p[0], 16)] = dict(nlen=int(p[1]), o1=int(p[2], 16), s1=float(p[3]), g1=float(p[4]),
                               o2=int(p[5], 16), s2=float(p[6]), o3=int(p[7], 16), s3=float(p[8]))
print('벡터 생성된 신 함수', len(rows))
inv = {int(v['new'], 16): (int(k, 16), v) for k, v in T['pairs'].items()}
def vk(v):
    x = v['verdict']
    return 'IDENTICAL' if x.startswith('IDENT') else 'EDITED' if x.startswith('EDIT') else 'SHIFTED'
stat = collections.defaultdict(lambda: [0, 0, 0])   # 맞음, 틀림, 벡터없음
wrong = []
for nn, (oo, v) in inv.items():
    k = vk(v)
    r = rows.get(nn)
    if r is None: stat[k][2] += 1; continue
    if r['o1'] == oo: stat[k][0] += 1
    else:
        stat[k][1] += 1
        wrong.append((k, hex(nn), hex(oo), hex(r['o1']), r['s1'], r['nlen'], v['mod'].split('\\')[-1],
                      'top3안' if oo in (r['o2'], r['o3']) else ''))
print('\n[1] Location 정답쌍 top-1 정확도')
for k in ('IDENTICAL', 'SHIFTED', 'EDITED'):
    a, b, c = stat[k]
    print(f'  {k:9s} 맞음 {a} / 틀림 {b} / 벡터없음 {c}  → {a / max(1, a + b):.1%}')
print('  틀린 예(최대 15):')
for w in sorted(wrong, key=lambda x: -x[4])[:15]: print('   ', w)
# 신뢰 규칙: s1 >= TH and s1 - s2 >= M
for th, m in ((0.95, 0.02), (0.9, 0.05), (0.8, 0.1)):
    ok = bad = 0
    for nn, (oo, v) in inv.items():
        r = rows.get(nn)
        if not r or r['s1'] < th or r['s1'] - r['s2'] < m: continue
        if r['o1'] == oo: ok += 1
        else: bad += 1
    print(f'  규칙 s1>={th} & 격차>={m}: 채택 {ok + bad}/{len(inv)} · 정밀도 {ok / max(1, ok + bad):.1%}')
locn = set(int(x, 16) for x in T['loc_new']); loco = set(int(x, 16) for x in T['loc_old'])
print('\n[2] Location 없는 신 함수')
nol = {k: r for k, r in rows.items() if k not in locn}
print('  대상', len(nol))
# 상호 최선
best_old = {}
for k, r in rows.items():
    o = r['o1']
    if o not in best_old or r['s1'] > rows[best_old[o]]['s1']: best_old[o] = k
for th, m in ((0.95, 0.02), (0.9, 0.05), (0.8, 0.1)):
    c = [k for k, r in nol.items() if r['s1'] >= th and r['s1'] - r['s2'] >= m and best_old.get(r['o1']) == k]
    big = [k for k in c if nol[k]['nlen'] >= 40]
    print(f'  s1>={th} & 격차>={m} & 상호최선: {len(c)} (벡터 큰 것 {len(big)})')
sz = collections.Counter('tiny<10' if r['nlen'] < 10 else '<40' if r['nlen'] < 40 else '<200' if r['nlen'] < 200 else '>=200' for r in nol.values())
print('  벡터크기 분포', dict(sz))
print('\n[3] NEW(aidiff 신규) 38개 → BSim top1')
for a in T['added']:
    k = int(a, 16); r = rows.get(k)
    if not r: print('  ', a, '벡터없음'); continue
    tag = 'Loc있는구' if r['o1'] in loco else 'Loc없는구'
    print(f"   {a} → {hex(r['o1'])} sim {r['s1']:.3f} (2위 {r['s2']:.3f}) {tag} nlen {r['nlen']}")
print('\n[4] aidiff 사라짐', T['gone'])
