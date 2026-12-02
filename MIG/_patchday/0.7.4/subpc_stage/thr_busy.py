# -*- coding: utf-8 -*-
"""thr_cpu.py 출력에서 10초 단위 바쁜 스레드 수 (2026-12-02)
사용: python thr_busy.py <tsv> <시작 HH:MM:SS> [끝 HH:MM:SS]"""
import collections, sys
def hms(s):
    h, m, x = s.split(':'); return int(h) * 3600 + int(m) * 60 + float(x)
start = None; rows = []
for l in open(sys.argv[1], encoding='utf-8'):
    if l.startswith('# pid'): start = hms(l.split('start')[1].strip()); continue
    if l.startswith('#'): continue
    t, tid, ms = l.split('\t'); rows.append((start + float(t), int(tid), int(ms)))
a = hms(sys.argv[2]); b = hms(sys.argv[3]) if len(sys.argv) > 3 else 1e18
last = {}; per = collections.defaultdict(collections.Counter)
for t, tid, ms in rows:
    if tid in last and a <= t <= b:
        d = ms - last[tid]
        if d > 0: per[int(t - a) // 10][tid] += d
    last[tid] = ms
for k in sorted(per):
    c = per[k]; tot = sum(c.values()) / 1000
    print('%4ds CPU %.1f코어 · 80%%이상 %d · 20%%이상 %d' % (k * 10, tot / 10, sum(1 for v in c.values() if v > 8000), sum(1 for v in c.values() if v > 2000)))
