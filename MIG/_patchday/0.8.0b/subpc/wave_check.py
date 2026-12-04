# -*- coding: utf-8 -*-
"""inhibitor_diag.log 의 WAVE 줄로 대포 주기를 검사한다(v0.2.3).
기대: tick < mid → n % e0 == 0 / mid <= tick < late → n % e1 == 0 / 그 뒤 → n % e2 == 0 (why=0 대포 · 1 주기 아님 · 2 슈퍼 대신 · 3 앞 대포 대기)
python -X utf8 wave_check.py <log> [mid_min late_min e0 e1 e2]"""
import collections, re, sys
a = sys.argv
mid, late = float(a[2]) if len(a) > 2 else 5.0, float(a[3]) if len(a) > 3 else 8.0
ev = [int(x) for x in a[4:7]] if len(a) > 6 else [3, 2, 1]
mt, lt = round(mid * 3600), round(late * 3600)
pat = re.compile(r'WAVE w=(\S+) tick=(\d+) team=(\d) lane=(\d) n=(\d+) cannon=(\d) why=(\d)')
rows = [m.groups() for m in map(pat.search, open(a[1], encoding='utf-8', errors='replace')) if m]
print('WAVE lines', len(rows), 'worlds', len({r[0] for r in rows}))
phase_name = ['early(<%gm)' % mid, 'mid(<%gm)' % late, 'late']
# 구간별: 주기에 맞아 대포여야 하는 웨이브 수 / 실제 대포 / 주기 아닌데 대포(오류) / 주기인데 안 나옴(이유별)
st = collections.defaultdict(collections.Counter)
bad = []
last_tick = collections.Counter()
for w, t, team, lane, n, c, why in rows:
    t, n, c, why = int(t), int(n), int(c), int(why)
    last_tick[w] = max(last_tick[w], t)
    ph = 2 if t >= lt else 1 if t >= mt else 0
    e = ev[ph]
    due = e != 0 and n % e == 0
    s = st[phase_name[ph]]
    s['waves'] += 1
    s['due'] += due
    s['cannon'] += c
    if c and not due:
        bad.append(('cannon-not-due', w, t, team, lane, n))
    if due and not c:
        s['due_but_no(why=%d)' % why] += 1
        if why == 1:
            bad.append(('due-but-why1', w, t, team, lane, n))
    if not due and why not in (1, 2, 3):
        bad.append(('odd-why', w, t, team, lane, n, why))
for k in phase_name:
    print(k, dict(st[k]))
print('errors', len(bad))
for b in bad[:12]:
    print('  ', b)
# 경기 길이(마지막 WAVE 틱) 분포 — 5분·8분 구간에 실제로 닿았는지
lens = sorted(v / 3600 for v in last_tick.values())
print('last WAVE minute per world: min %.2f  median %.2f  max %.2f' % (lens[0], lens[len(lens) // 2], lens[-1]))
print('worlds reaching mid', sum(1 for v in last_tick.values() if v >= mt), ' reaching late', sum(1 for v in last_tick.values() if v >= lt))
# 예시: 가장 긴 world 의 한 라인 타임라인
w = max(last_tick, key=last_tick.get)
print('timeline world', w, 'team 0 lane 1')
for r in rows:
    if r[0] == w and r[2] == '0' and r[3] == '1':
        t = int(r[1])
        print('  %d:%02d tick %6d n=%2s cannon=%s why=%s' % (t // 3600, (t // 60) % 60, t, r[4], r[5], r[6]))
