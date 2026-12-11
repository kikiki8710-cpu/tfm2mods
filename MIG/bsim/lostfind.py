# -*- coding: utf-8 -*-
"""lostfind — specdiff 의 LOST/GUESS(구 주소만 있고 짝 없음)를 BSim 결과로 역조회한다.
    python -X utf8 MIG\\bsim\\lostfind.py <specdiff리포트.md> <bsim_out.tsv> <truth.json>
bsim_out.tsv 는 「신 함수 → 구 top3」 방향이라, 구 주소마다 그것을 top3 에 둔 신 함수를 모아 유사도 순으로 보인다.
판정 기준(0.6.1→0.6.2 실측): >=0.9 = 채택 후보 · 0.7~0.9 = 확인 필요 · 동률 1.0 다수 = 쌍둥이(BSim 으로 못 가름).
「이미짝」 = aidiff 가 다른 구 함수와 이미 짝지은 신 주소(=오답 가능성 높음).
"""
import collections, json, re, sys
sys.stdout.reconfigure(encoding='utf-8')
rep, tsv, truth = sys.argv[1:4]
T = json.load(open(truth))
used = set(int(v['new'], 16) for v in T['pairs'].values())
cand = collections.defaultdict(list)
for l in open(tsv).read().splitlines()[1:]:
    p = l.split('\t')
    n = int(p[0], 16)
    for rk, (oi, si) in enumerate(((2, 3), (5, 6), (7, 8)), 1):
        cand[int(p[oi], 16)].append((float(p[si]), n, rk))
sec = None
for l in open(rep, encoding='utf-8').read().splitlines():
    m = re.match(r'## (\w+) \(', l)
    if m:
        sec = m.group(1)
        continue
    m = re.match(r'- #(\d+) (\S+)\s+0x([0-9a-f]+)', l)
    if m and sec in ('LOST', 'GUESS'):
        o = int(m.group(3), 16)
        c = sorted(cand.get(o, []), reverse=True)[:3]
        s = ' ; '.join('%s %.3f(순위%d%s)' % (hex(n), sim, rk, ' 이미짝' if n in used else '') for sim, n, rk in c)
        print('%-5s #%s %-40s 0x%x → %s' % (sec, m.group(1), m.group(2)[:40], o, s or '후보없음'))
