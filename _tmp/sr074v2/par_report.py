# -*- coding: utf-8 -*-
"""rip_sampler --stackall 결과로 스레드별 상태(실행 모듈 / 대기 + 호출자) 요약 (2026-12-02)
사용: python -I par_report.py <json>"""
import json, sys, collections
sys.stdout.reconfigure(encoding='utf-8')
J = json.load(open(sys.argv[1], encoding='utf-8'))
st = J.get('thr_state', {}); start = J.get('thr_start', {}); per = dict((str(k), v) for k, v in J['per_thread'])
rows = []
for tid, c in st.items():
    tot = sum(c.values())
    run = sum(v for k, v in c.items() if k.startswith('RUN:'))
    rows.append((run, tot, tid, c))
rows.sort(reverse=True)
print('스레드 %d개 · 라운드 %d' % (len(rows), J['rounds']))
for run, tot, tid, c in rows[:24]:
    top = sorted(c.items(), key=lambda x: -x[1])[:3]
    print('tid %6s 시작 %-34s 실행 %5.1f%% | %s' % (tid, start.get(tid, '?'), run * 100.0 / max(tot, 1), ' ; '.join('%s %d' % (k, v) for k, v in top)))
# 대기 호출자 합계(실행 아님)
w = collections.Counter()
for run, tot, tid, c in rows:
    for k, v in c.items():
        if not k.startswith('RUN:'): w[k] += v
print('-- 대기 위치(호출자) 상위')
for k, v in w.most_common(15): print('  %7d %s' % (v, k))
