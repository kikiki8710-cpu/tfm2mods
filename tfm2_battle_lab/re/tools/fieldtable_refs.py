"""'MatchReplayData' 이름 조각(필드표 문자열)과 그 안 필드 조각들을 RIP 상대로 참조하는 함수 전수.
같은 표를 두 곳(0x4100059 · 0x438d390 근처)에 두므로 둘 다 본다. 함수마다 크기·호출처 함수를 붙인다."""
import sys, struct
sys.path.insert(0, sys.path[0])
from pe import PE
p = PE(sys.argv[1])
d = p.d
_, tva, tvs, trp, trs = p.sec('.text')
t = d[trp:trp + trs]
# RIP 상대 disp32 를 쓰는 모든 명령을 대충 훑는다: disp 위치 i, 명령끝 = i+4(+imm 없음 가정)
def riprefs(targets):
    tset = set(targets)
    out = {}
    for i in range(3, len(t) - 4):
        if (t[i - 1] & 0xc7) != 0x05:  # modrm: mod=00 rm=101
            continue
        rel = struct.unpack_from('<i', t, i)[0]
        tgt = tva + i + 4 + rel
        if tgt in tset:
            out.setdefault(tgt, []).append(tva + i)
    return out
names = []
s = d.find(b'MatchReplayDataidblue_team_id')
while s != -1:
    names.append(p.rva_of_off(s)); s = d.find(b'MatchReplayDataidblue_team_id', s + 1)
print('tables', [hex(x) for x in names])
blob = b'MatchReplayDataidblue_team_idred_team_idblue_banred_banblue_teamred_teamblue_strategyred_strategyseedblue_team_winis_briefblue_performancered_performanceversion'
fields = ['MatchReplayData', 'id', 'blue_team_id', 'red_team_id', 'blue_ban', 'red_ban', 'blue_team', 'red_team', 'blue_strategy', 'red_strategy', 'seed', 'blue_team_win', 'is_brief', 'blue_performance', 'red_performance', 'version']
targets = {}
for base in names:
    o = 0
    for f in fields:
        targets[base + o] = f
        o += len(f)
refs = riprefs(list(targets))
byfunc = {}
for tgt, sites in refs.items():
    for a in sites:
        f = p.func_of(a)
        k = f[0] if f else -1
        byfunc.setdefault(k, set()).add(targets[tgt])
for k, fs in sorted(byfunc.items()):
    sz = p.func_of(k)
    cs = p.call_xrefs(k) if k > 0 else []
    print('func 0x%x size %s fields=%d %s callers=%s' % (k, hex(sz[1] - sz[0]) if sz else '?', len(fs), sorted(fs)[:5], [hex(p.func_of(a)[0]) if p.func_of(a) else hex(a) for a, _ in cs[:4]]))
