# -*- coding: utf-8 -*-
"""cap_dump 로그(2초마다 미종료 경기 원소 0x208B) 분석 (2026-12-02)
사용: python -I dump_diff.py <cap_dump.log> [표본 수]
- 원소 열쇠 = 앞 8바이트. 시간에 따라 각 원소의 8바이트 칸이 어떻게 바뀌는지 요약: 칸별 「값 종류 수」·「작은 정수 값 목록」.
- 마지막에 「미종료 원소 수 / cap」 시계열."""
import sys, collections
path = sys.argv[1]
snaps = []  # (t, cap, [(tag, bytes)])
cur = None
for line in open(path, encoding='utf-8', errors='replace'):
    p = line.split()
    if not p: continue
    if p[0] == 'T':
        cur = (int(p[1]), int(p[3]), []); snaps.append(cur)
    elif p[0] == 'E' and cur is not None:
        cur[2].append((p[1], bytes.fromhex(p[2])))
print('표본 %d개 · 시간 %.0f~%.0f초' % (len(snaps), snaps[0][0] / 1000, snaps[-1][0] / 1000))
print('-- 시계열(10초 간격): 시각 cap 미종료(L/T/S)')
last = -1e9
for t, cap, es in snaps:
    if t - last >= 10000:
        c = collections.Counter(tag for tag, _ in es)
        print('  %6.0f cap %d  L%d T%d S%d' % (t / 1000, cap, c['L'], c['T'], c['S']))
        last = t
# 원소별 추적
hist = collections.defaultdict(list)  # (tag,key) -> [(t, bytes)]
for t, cap, es in snaps:
    for tag, b in es:
        hist[(tag, int.from_bytes(b[:8], 'little'))].append((t, b))
print('-- 원소 수명(초) 상위')
life = sorted(((v[-1][0] - v[0][0]) / 1000, k, len(v)) for k, v in hist.items())
for d, k, n in life[-12:]:
    print('  %s %x 수명 %.0f초 표본 %d' % (k[0], k[1], d, n))
# 칸별 변화: 각 qword 오프셋에서, 원소 안에서 시간에 따라 바뀌는 비율
var = collections.Counter(); tot = collections.Counter()
for k, v in hist.items():
    if len(v) < 3: continue
    for off in range(0, 0x200, 8):
        vals = {int.from_bytes(b[off:off + 8], 'little') for _, b in v}
        tot[(k[0], off)] += 1
        if len(vals) > 1: var[(k[0], off)] += 1
print('-- 시간에 따라 바뀌는 칸(원소 중 비율)')
for tag in 'LTS':
    row = [(off, var[(tag, off)] / tot[(tag, off)]) for off in range(0, 0x200, 8) if tot[(tag, off)]]
    ch = ['%x:%.0f%%' % (o, r * 100) for o, r in row if r > 0]
    if row: print('  %s 변하는 칸: %s' % (tag, ' '.join(ch) if ch else '없음'))
# 작은 정수 칸의 값 분포(단계 후보) — 0..255 범위의 바이트 칸
print('-- 작은 값 바이트 칸(단계 후보): 오프셋 → 값 분포(표본 수)')
for tag in 'LS':
    dist = collections.defaultdict(collections.Counter)
    for k, v in hist.items():
        if k[0] != tag: continue
        for t, b in v:
            for off in range(0, 0x200):
                dist[off][b[off]] += 1
    cands = []
    for off, c in dist.items():
        if 2 <= len(c) <= 6 and sum(c.values()) > 20:
            cands.append((off, dict(c.most_common(6))))
    print('  [%s] %s' % (tag, ' | '.join('%x:%s' % (o, d) for o, d in cands[:40])))
