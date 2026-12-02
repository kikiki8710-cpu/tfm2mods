# -*- coding: utf-8 -*-
"""thr_report.py — thr_cpu.py 출력(tsv)을 구간별로 집계 (2026-12-02)
사용: python thr_report.py <tsv> <이름=HH:MM:SS~HH:MM:SS> ...
구간마다: 총 CPU초 · 벽시계초 · 평균 코어 · CPU 를 1초 이상 쓴 스레드 수 · 상위 스레드(CPU초, 활동 시작~끝 초)"""
import sys, collections

def hms(s):
    h, m, x = s.split(':'); return int(h) * 3600 + int(m) * 60 + float(x)

def main():
    path = sys.argv[1]
    rows = []  # (abs_sec, tid, ms)
    start = None
    for line in open(path, encoding='utf-8'):
        if line.startswith('# pid'):
            start = hms(line.split('start')[1].strip()); continue
        if line.startswith('#'): continue
        t, tid, ms = line.split('\t'); rows.append((start + float(t), int(tid), int(ms)))
    # 스레드별 (시각, 누적ms) 계열
    ser = collections.defaultdict(list)
    for a, tid, ms in rows: ser[tid].append((a, ms))
    def cpu_at(s, t):  # t 시각 이전 마지막 누적값
        v = None
        for a, ms in s:
            if a <= t: v = ms
            else: break
        return v
    for spec in sys.argv[2:]:
        name, rng = spec.split('=')
        a, b = [hms(x) for x in rng.split('~')]
        per = []
        for tid, s in ser.items():
            v0 = cpu_at(s, a); v1 = cpu_at(s, b)
            if v1 is None: continue
            if v0 is None: v0 = 0 if s[0][0] > a else s[0][1]
            d = (v1 - v0) / 1000.0
            if d <= 0: continue
            act = [x for x, _ in s if a <= x <= b]
            per.append((d, tid, (min(act) - a) if act else 0, (max(act) - a) if act else 0))
        per.sort(reverse=True)
        tot = sum(p[0] for p in per); wall = b - a
        busy = [p for p in per if p[0] >= 1.0]
        print('== %s  벽 %.0f초 · CPU %.1f초 · 평균 %.2f코어 · 1초 이상 쓴 스레드 %d' % (name, wall, tot, tot / wall if wall else 0, len(busy)))
        for d, tid, s0, s1 in per[:12]:
            print('   tid %6d  CPU %7.1f초  활동 %5.0f~%5.0f초' % (tid, d, s0, s1))

if __name__ == '__main__':
    main()
