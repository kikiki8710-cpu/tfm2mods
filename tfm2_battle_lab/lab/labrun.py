"""실험실 러너: 설정 JSON 한 장 → 변형 × 시드를 병렬로 돌리고 선수별 결과를 표로 낸다.

사용: python -X utf8 labrun.py <설정.json> [--jobs 6] [--out 폴더]
설정 = {
  "save": "세이브 경로", "base": ["시나리오 공통 줄", ...],          # 예: "key 0", "only 0 2"
  "seeds": [1,2,3] 또는 {"n": 20, "start": 1000},                    # 시드(없으면 기록 시드 1개)
  "variants": {"이름": ["추가 줄", ...], ...},
  "watch": [team, pos]                                              # 표에 낼 선수(없으면 전원 합계만)
}
결과: <out>/<변형>_<시드>.ndjson, <out>/summary.json, 화면 표(같은 시드끼리 짝지은 차이의 평균·표준오차).
"""
import json, os, re, statistics as st, subprocess, sys, concurrent.futures as cf

EXE = os.environ.get('LAB_EXE', 'F:/cache/bl_lab/release/battle_lab_host.exe')


def run_one(save, lines, out_dir, name, seed):
    tag = re.sub(r'[^0-9A-Za-z가-힣_-]', '_', name) + '_' + str(seed)
    nd = os.path.join(out_dir, tag + '.ndjson').replace('\\', '/')
    sc = os.path.join(out_dir, tag + '.txt')
    body = list(lines)
    if seed is not None and seed != 'rec':
        body.append('seed %d' % seed)
    body.append('out ' + nd)
    open(sc, 'w', encoding='utf-8').write('\n'.join(body) + '\n')
    env = {k: v for k, v in os.environ.items() if not k.startswith('LAB_')}
    env['LAB_SCENARIO'] = sc.replace('\\', '/')
    r = subprocess.run([EXE, save], env=env, capture_output=True, timeout=1200)
    o = r.stdout.decode('utf-8', 'replace')
    err = [l for l in o.splitlines() if 'LAB FAIL' in l] + [l for l in r.stderr.decode('utf-8', 'replace').splitlines() if 'VEH' in l]
    if r.returncode != 0 or not os.path.exists(nd):
        return {'name': name, 'seed': seed, 'rc': r.returncode, 'err': (err or o.splitlines()[-2:])[:2]}
    last = json.loads(open(nd, encoding='utf-8').read().rstrip('\n').split('\n')[-1])
    head = json.loads(open(nd, encoding='utf-8').readline())
    return {'name': name, 'seed': seed, 'rc': 0, 'ticks': last['ticks'], 'win': last['winner_code'],
            'players': [dict(p, team=h['team'], champ=h['champ']) for p, h in zip(last['p'], head['players'])]}


def metrics(p):
    s = p['stat'] if isinstance(p['stat'], dict) else {}
    return {'kills': p['k'], 'deaths': p['d'], 'assists': p['a'], 'cs': p['cs'],
            'deal': s.get('deal', 0), 'casts_atk': p['casts'][0], 'skill': p['casts'][1], 'skill2': p['casts'][2], 'ult': p['casts'][3]}


def main():
    cfg = json.load(open(sys.argv[1], encoding='utf-8'))
    jobs = int(sys.argv[sys.argv.index('--jobs') + 1]) if '--jobs' in sys.argv else 6
    out = sys.argv[sys.argv.index('--out') + 1] if '--out' in sys.argv else os.path.splitext(sys.argv[1])[0] + '_out'
    os.makedirs(out, exist_ok=True)
    sd = cfg.get('seeds', ['rec'])
    seeds = list(range(sd['start'], sd['start'] + sd['n'])) if isinstance(sd, dict) else sd
    todo = [(v, s) for v in cfg['variants'] for s in seeds]
    with cf.ThreadPoolExecutor(jobs) as ex:
        res = list(ex.map(lambda t: run_one(cfg['save'], cfg['base'] + cfg['variants'][t[0]], out, t[0], t[1]), todo))
    json.dump(res, open(os.path.join(out, 'summary.json'), 'w', encoding='utf-8'), ensure_ascii=False)
    bad = [r for r in res if r['rc'] != 0]
    for r in bad[:5]:
        print('FAIL', r)
    w = cfg.get('watch')
    ids = None
    names = list(cfg['variants'])
    per = {v: [r for r in res if r['name'] == v and r['rc'] == 0] for v in names}
    print('판수 %d (실패 %d)' % (len(res), len(bad)))
    rows = {}
    for v in names:
        agg = []
        for r in per[v]:
            if w is not None:
                cand = [p for p in r['players'] if p['team'] == w[0]]
                p = cand[w[1]] if w[1] < len(cand) else None
                if p:
                    agg.append((r['seed'], metrics(p), r['win'], r['ticks']))
        rows[v] = agg
        n = max(len(agg), 1)
        print('[%s] n=%d 블루승 %d  평균틱 %.0f' % (v, len(per[v]), sum(r['win'] == 1 for r in per[v]), st.mean([r['ticks'] for r in per[v]]) if per[v] else 0))
        if agg:
            print('   ' + '  '.join('%s %.2f' % (k, st.mean(a[1][k] for a in agg)) for k in agg[0][1]))
    base = names[0]
    for v in names[1:]:
        b = {s: m for s, m, _, _ in rows[base]}
        common = [(s, m, b[s]) for s, m, _, _ in rows[v] if s in b]
        if not common:
            continue
        print('차이 %s - %s (같은 시드 %d쌍)' % (v, base, len(common)))
        for k in common[0][1]:
            d = [m[k] - o[k] for _, m, o in common]
            se = st.stdev(d) / len(d) ** .5 if len(d) > 1 else 0
            print('   %-9s %+.2f ± %.2f' % (k, st.mean(d), se))


if __name__ == '__main__':
    main()
