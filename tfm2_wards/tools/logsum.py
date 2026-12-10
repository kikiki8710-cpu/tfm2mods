# -*- coding: utf-8 -*-
"""와드 모드 기록 요약: 경기(출처) 별 준비(selfcheck)·실패 이유·요약(wardsum·wardfx)
   실행: & F:\\claude\\tfm2mods\\tfm2_inhibitor\\art\\py310\\python.exe -X utf8 tools/logsum.py <tfm2_wards.log>"""
import json, sys, collections
p = sys.argv[1]
per = collections.OrderedDict(); first = []
for line in open(p, encoding='utf-8', errors='replace'):
    line = line.rstrip('\n')
    if not first: first.append(line)
    i = line.find(' {')
    if i < 0: continue
    head, body = line[:i], line[i + 1:]
    key = head.split(' ')[0]
    try: o = json.loads(body)
    except Exception: continue
    d = per.setdefault(key, {'kinds': collections.Counter()})
    d['kinds'][o.get('t')] += 1
    if o.get('t') in ('wardsetup', 'wardfail', 'wardsum', 'wardfx'): d[o['t']] = o
print('첫 줄:', first[0] if first else '-')
print('경기 수', len(per))
by_origin = collections.Counter(k.split('/')[0] for k in per)
print('출처 종류(1 서버 미리 계산 · 2 화면 재생 · 3 관전 · 4 다시보기):', dict(by_origin))
sc = collections.Counter(); fails = collections.Counter()
for k, d in per.items():
    if 'wardsetup' in d: sc[str(d['wardsetup']['selfcheck'])] += 1
    if 'wardfail' in d: fails[d['wardfail']['why']] += 1
print('selfcheck 분포:', dict(sc)); print('실패 이유:', dict(fails))
for k, d in per.items():
    if k.split('/')[0] in ('2', '3', '4') or 'wardfail' in d:
        print(k, 'setup=', d.get('wardsetup', {}).get('selfcheck'), 'sum=', {x: d['wardsum'][x] for x in ('ok', 'placed', 'write_fail')} if 'wardsum' in d else None, 'fx=', d.get('wardfx'), 'fail=', d.get('wardfail'))
