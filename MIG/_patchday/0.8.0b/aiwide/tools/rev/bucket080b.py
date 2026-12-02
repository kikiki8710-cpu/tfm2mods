# -*- coding: utf-8 -*-
"""재검 후보를 묶음으로 나눠 aiwide\\lists\\W*.txt 를 만든다(EDITED·review·weak·common·H·BLIND·ORPH·사라짐·새로 생김 전부).

0.8.0b: 다음 단계 에이전트 수 상한이 8 이라 묶음을 **game-ai 6 + game-core 2(W9a·W9b, mkw9.py)** 로 줄였다.
  · W1 = plan\\handler*
  · W2 = big_plan 전투(battle·fight_model·defense_nexus·single_*·death_battle) · fight_check · finish_race · game_finish
  · W3 = plan\\sub_plan · small_action
  · W4 = 그 밖 game-ai(score_parameter·action_score·tick_memo·relocation·ai_utils·tower_discipline …)
  · W5 = path_field · path_finder · free_dist · rl
  · W6 = plan 운영 나머지(team_plan* · big_plan 운영 · plan\lane* · lane_*)   ← 0.7.2 W3+W5
  · 위치정보 없는 보조 함수(H 짝·BLIND-H·짝 없는 피호출 ORPH)는 따로 묶지 않는다(아래). 호출자를 못 찾으면 W4.
  0.7.2 는 보조 함수를 통째로 W8a·W8b 에 몰았는데, 이번엔 보조 함수를 **호출하는 game-ai 함수의 모듈 묶음**에 붙인다
  (콜그래프 _cg_074/_cg_080b · 1단계 호출자 다수결, 없으면 2단계). 뜻을 읽을 때 호출자와 같이 읽게 하려는 것.
  행 끝 `@호출:<모듈>` = 그 근거. 붙일 곳이 없으면 W4(`@호출:-`).
표시: `| [약함] …` = cmp ±1 짝뿐 · `| [공통:G] …`/`[공통:E]` = 공통 진짜 변화(공통원인.md §2-6)만 남은 행.
"""
import collections
import os
import pickle
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from semlib import *

T = pickle.load(open(os.path.join(HERE2, 'triage080b.pkl'), 'rb'))
FO, FN = full()
OUT = os.path.join(HERE2, '..', '..', 'lists')
os.makedirs(OUT, exist_ok=True)
B = chr(92)


def bucket(m):
    bp = 'plan' + B + 'big_plan' + B
    if any(m.startswith(bp + x) for x in ('battle', 'fight_model', 'defense_nexus', 'single_battle', 'single_line', 'death_battle')) \
            or m.startswith(('fight_check', 'finish_race', 'game_finish')):
        return 'W2'
    if m.startswith('plan' + B + 'handler'):
        return 'W1'
    if m.startswith(('plan' + B + 'team_plan', 'plan' + B + 'big_plan', 'plan' + B + 'lane', 'lane_')):
        return 'W6'
    if m.startswith(('plan' + B + 'sub_plan', 'small_action')):
        return 'W3'
    if m.startswith(('path_field', 'path_finder', 'free_dist', 'rl.rs')):
        return 'W5'
    return 'W4'


def caller_bucket(rva, old):
    """보조 함수 rva 를 부르는 game-ai(Location) 함수들의 모듈 다수결 → (묶음, 모듈). 1단계 없으면 2단계."""
    cg = cgo if old else cgn
    F = fo if old else fn
    img = io_ if old else inn
    seen = {rva}
    front = [rva]
    for depth in (1, 2):
        c = collections.Counter()
        nxt = []
        for t in front:
            for cl in cg['caller'].get(t, []):
                if cl in seen:
                    continue
                seen.add(cl)
                nxt.append(cl)
                k = img.owner(cl)
                if k in F:
                    c[short(F[k]['top'])] += 1
        if c:
            m = c.most_common(1)[0][0]
            return bucket(m), m
        front = nxt[:200]
    return 'W4', ''


L = collections.defaultdict(list)
for key in ('EDITED', 'review', 'weak', 'common'):
    for ko, kn, cat, rest, j in T.get(key, []):
        m = short(FO[ko]['top'])
        tag = ''
        if key == 'weak':
            tag = '[약함] '
        elif key == 'common':
            tag = '[%s] ' % ','.join(x[0] for x in rest if x[0].startswith('공통'))
        L[bucket(m)].append('%s %#x->%#x %s %dB->%dB jcc %d->%d | %s%s' % (
            cat, ko[0], kn[0], m, ko[1] - ko[0], kn[1] - kn[0], j[0], j[1], tag,
            '; '.join('%s %s %s->%s' % x for x in rest)[:300]))
for k in gone:
    m = short(fo[k]['top'])
    L[bucket(m)].append('GONE %#x %s %dB' % (k[0], m, k[1] - k[0]))
for k in added:
    m = short(fn[k]['top'])
    L[bucket(m)].append('NEW %#x %s %dB' % (k[0], m, k[1] - k[0]))
for key in ('H-review', 'H-common'):
    for ko, kn, cat, rest, j in T.get(key, []):
        a = short(FO[ko]['top']) if ko in FO else 'no-loc'
        w, cm = caller_bucket(ko[0], True)
        tag = '[%s] ' % ','.join(x[0] for x in rest if x[0].startswith('공통')) if key == 'H-common' else ''
        L[w].append('H %#x->%#x %s %dB->%dB jcc %d->%d | %s%s @호출:%s' % (ko[0], kn[0], a, ko[1] - ko[0], kn[1] - kn[0], j[0], j[1], tag,
                                                                      '; '.join('%s %s %s->%s' % x for x in rest)[:300], cm or '-'))
# 0.8.0b: aidiff 표 밖 판단 관련 짝(extra080b.py) — X 행. 형식 = `X 0x..->0x.. <판단 모듈> <크기> jcc | [aidiff판정 · 최다모듈] 남은 차이`.
#   mix = game-ai Location 을 참조하지만 최다 모듈이 밖인 함수 · spec = 명세_074 에 있는 Location 함수 · leaf = .pdata 없는 명세 함수.
pe = os.path.join(HERE2, 'extra080b.pkl')
if os.path.exists(pe):
    E = pickle.load(open(pe, 'rb'))

    def xb(mod, rva, old=True):
        if mod.startswith('spec?:'):          # game-ai 경로가 아닌 명세 함수(공용 헬퍼) → 호출자 묶음
            w, cm = caller_bucket(rva, old)
            return w, cm or mod[6:]
        m = mod[5:] if mod.startswith('spec:') else mod
        return bucket(m), m
    for ko, e in sorted(E['out'].items()):
        if e['lab'] in ('clean', 'noise'):
            continue
        w, m = xb(e['mod'], ko[0])
        tag = '[약함] ' if e['lab'] == 'weak' else ('[%s] ' % ','.join(x[0] for x in e['rest'] if x[0].startswith('공통')) if e['lab'] == 'common' else '')
        kn, j = e['kn'], e['j']
        L[w].append('X %#x->%#x %s %dB->%dB jcc %d->%d | %s[%s·%s·최다 %s] %s' % (
            ko[0], kn[0], m, ko[1] - ko[0], kn[1] - kn[0], j[0], j[1], tag, e['why'], e['verdict'], e['top'],
            '; '.join('%s %s %s->%s' % x for x in e['rest'])[:300]))
    for o, e in sorted(E['leaf'].items()):
        if e['lab'] in ('clean', 'noise'):
            continue
        w, m = xb(e['mod'], o)
        L[w].append('X %#x->%#x %s 잎함수(명세 바이트 %dB) jcc %d->%d | [leaf] %s' % (
            o, e['kn'][0], m, e['kn'][1] - e['kn'][0], e['j'][0], e['j'][1], '; '.join('%s %s %s->%s' % x for x in e['rest'])[:300]))
    for o, e in sorted(E.get('v2', {}).items()):
        if e['lab'] in ('clean', 'noise'):
            continue
        w, m = xb(e['mod'], o)
        kn = e['kn']
        L[w].append('X %#x->%#x %s %dB->%dB jcc %d->%d | [vote2 %s] %s' % (
            o, kn[0], m, io_.owner(o)[1] - o, kn[1] - kn[0], e['j'][0], e['j'][1], e['votes'],
            '; '.join('%s %s %s->%s' % x for x in e['rest'])[:300]))
    for k, m, top in E['added']:
        L[bucket(m)].append('NEW %#x %s %dB | [mix·최다 %s]' % (k[0], m, k[1] - k[0], top))
    for k, m, top in E['gone']:
        L[bucket(m)].append('GONE %#x %s %dB | [mix·최다 %s]' % (k[0], m, k[1] - k[0], top))
# 사각지대(rbpv080b → blind.txt): 자동 제거한 짝 중 rbp 간접호출·작은 즉치·분기 방향이 다른 것. R 은 모듈 묶음, H 는 호출자 묶음.
pb = os.path.join(HERE2, 'blind.txt')
if os.path.exists(pb):
    for line in open(pb, encoding='utf-8'):
        f = line.split()
        if not f:
            continue
        if f[0] == 'H':
            w, cm = caller_bucket(int(f[1].split('->')[0], 16), True)
            L[w].append('BLIND ' + line.rstrip()[2:] + ' @호출:%s' % (cm or '-'))
        else:
            L[bucket(f[2])].append('BLIND ' + line.rstrip()[2:])
# 짝 없는 피호출(orph.py → lists\orphans.txt) — 호출자 묶음에 붙인다(구 = o 는 0.7.4 호출자, 신 = n 은 0.8.0b 호출자).
po = os.path.join(OUT, 'orphans.txt')
if os.path.exists(po):
    for x in open(po, encoding='utf-8'):
        if not x.startswith('  '):
            continue
        f = x.split()
        w, cm = caller_bucket(int(f[1], 16), f[0] == 'o')
        L[w].append('ORPH ' + x.strip() + ' @호출:%s' % (cm or '-'))
for old in os.listdir(OUT):
    if old.startswith('W') and old.endswith('.txt') and old[:-4] not in L and not old.startswith('W9'):
        os.remove(os.path.join(OUT, old))   # 이전 실행에서 나눴던 낡은 묶음 파일


def rkey(line):
    f = line.split()
    order = {'EDITED': 0, 'SHIFTED': 1, 'IDENTICAL': 1, 'GONE': 2, 'NEW': 3, 'BLIND': 4, 'H': 5, 'ORPH': 6}
    return (order.get(f[0], 9), f[2] if f[0] not in ('ORPH',) else f[3], line)


for w in sorted(L):
    L[w].sort(key=rkey)
    p = os.path.join(OUT, w + '.txt')
    open(p, 'w', encoding='utf-8', newline='\n').write('\n'.join(L[w]) + '\n')
    c = collections.Counter(x.split()[0] for x in L[w])
    c2 = collections.Counter('약함' if '[약함]' in x else ('공통' if '[공통' in x else '') for x in L[w])
    print(w, len(L[w]), dict(c), {k: v for k, v in c2.items() if k})
print('합계', sum(len(v) for v in L.values()))
