import json, os, re, sys, math, collections
D = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'out')
END = re.compile(r'"t":"end","ticks":(\d+),"ended":(\w+),"winner_code":(\d)')
res = {}
extra = collections.defaultdict(lambda: collections.Counter())
for f in os.listdir(D):
    if not re.match(r'^([AO]?[A-Z])_\d+_\d+', f): continue
    txt = open(os.path.join(D, f), encoding='utf-8', errors='replace').read()
    m = END.search(txt)
    name = f[:-7]
    if not m: res[name] = None; continue
    res[name] = (int(m.group(1)), m.group(2) == 'true', int(m.group(3)))
    c = name.split('_')[0]
    for l in txt.splitlines():
        if '"t":"tpsum"' in l:
            o = json.loads(l)
            for i, v in enumerate(o['tp']): extra[c]['tp%d' % i] += v
            for i, v in enumerate(o['ghost']): extra[c]['gh%d' % i] += v
        elif '"t":"spellsum"' in l:
            o = json.loads(l); extra[c]['dodge'] += o.get('dodge', 0)
            u = o.get('used', [])
            for row in u:
                for i, v in enumerate(row): extra[c]['used%d' % i] += v
    extra[c]['games'] += 1
missing = [k for k, v in res.items() if v is None]
print('games', len(res), 'missing end', len(missing), missing[:10])

def ci(w, n):
    if n == 0: return (0, 0, 0)
    p = w / n; se = math.sqrt(p * (1 - p) / n)
    return p, p - 1.96 * se, p + 1.96 * se

# 기준: 주문 없음에서 팀0 승률
nn = [v for k, v in res.items() if k.startswith('N_') and v]
w0 = sum(1 for v in nn if v[2] == 1)  # winner_code 1 = team0(blue) win (lab.rs winner_code)
print('N (no spells): blue win %.3f (%d/%d) avg ticks %.0f' % (w0 / len(nn), w0, len(nn), sum(v[0] for v in nn) / len(nn)))

CS = sorted(set(k.split('_')[0] for k in res if k[0] != 'N'))
for c in CS:
    w = n = 0; flips_g = flips_l = 0; tsum = 0
    for k, v in res.items():
        if not k.startswith(c + '_') or not v: continue
        _, key, seed, team = k.split('_'); team = int(team)
        n += 1; tsum += v[0]
        win = v[2] == 1 - team; w += win
        base = res.get('N_%s_%s' % (key, seed))
        if base:
            bw = base[2] == 1 - team
            if win and not bw: flips_g += 1
            if bw and not win: flips_l += 1
    p, lo, hi = ci(w, n)
    print('%s: spell-team win %.3f [%.3f, %.3f] n=%d  vs N same seed: +%d -%d  avg ticks %.0f' % (c, p, lo, hi, n, flips_g, flips_l, tsum / max(n, 1)))

# 짝 비교: 같은 key·seed·team
def pair(a, b):
    same = aw = bw = 0
    for k, v in res.items():
        if not k.startswith(a + '_') or not v: continue
        rest = k[len(a)+1:]; vb = res.get(b + '_' + rest)
        if not vb: continue
        team = int(rest.split('_')[2])
        x, y = v[2] == 1 - team, vb[2] == 1 - team
        if x == y: same += 1
        elif x: aw += 1
        else: bw += 1
    # 부호 검정(정규 근사)
    m = aw + bw; z = (aw - bw) / math.sqrt(m) if m else 0
    print('pair %s vs %s: same %d, only %s wins %d, only %s wins %d, z=%.2f' % (a, b, same, a, aw, b, bw, z))
pair('G', 'I'); pair('T', 'G'); pair('T', 'I'); pair('U', 'T'); pair('OT', 'OP')

for c in CS:
    e = extra[c]; g = e['games']
    print(c, 'games', g, 'tp[start,arrive,cancelCC,cancelDead,cancelLand,cancelOther,joinCand,condFail]', [e['tp%d' % i] for i in range(8)], 'ghost[late,far,def]', [e['gh%d' % i] for i in range(3)], 'dodge', e['dodge'], 'used', [e['used%d' % i] for i in range(8)])
