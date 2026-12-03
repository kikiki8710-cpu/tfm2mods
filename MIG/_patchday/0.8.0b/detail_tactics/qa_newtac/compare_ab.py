"""다시보기 A/B 결과 비교 (12-03 1호기 QA 실행 세션).

사용: python -X utf8 compare_ab.py [--json out.json]
results/replay_ab/<label>/capture-*.json 의 종료 기록(SDK is_end 블록 last)을 기본 A1 과 비교한다.
- 종료 기록 = tick · score_diff_team0 · kill_log_count · 선수별(kills·deaths·gold_carried·alive·lane·team)
- applied = view_delta 의 그 전술 창 applied 합(프로세스 구간 · 배경 경기 포함 가능)
"""
import glob, json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
RES = os.path.join(HERE, 'results', 'replay_ab')
cases = {c['label']: c for c in json.load(open(os.path.join(HERE, 'cases.json'), encoding='utf-8'))}
if os.path.exists(os.path.join(HERE, 'extra_cases.json')):
    cases.update({c['label']: c for c in json.load(open(os.path.join(HERE, 'extra_cases.json'), encoding='utf-8'))})

def end_record(cap):
    ends = [b for b in cap['sdk']['blocks'] if b['last'].get('is_end') is True]
    if len(ends) != 1:
        return None, len(ends)
    l = ends[0]['last']
    return {'key': ends[0]['key'], 'tick': l['tick'], 'score': l['score_diff_team0'], 'kills_log': l['kill_log_count'],
            'players': [(p['id'], p['team'], p['lane'], p['kills'], p['deaths'], p['gold_carried'], p['alive']) for p in l['players']]}, 1

def runs(label):
    out = []
    for f in sorted(glob.glob(os.path.join(RES, label, 'capture-*.json')), key=lambda p: (int(os.path.basename(p).split('-')[1]), int(os.path.basename(p).split('-')[3].split('.')[0]))):
        cap = json.load(open(f, encoding='utf-8'))
        if cap.get('reason') not in ('ui_hidden', 'extension_left_game'):
            continue
        rec, n = end_record(cap)
        tid = cases.get(label, {}).get('id')
        vdl = cap['counters']['view_delta'] or []
        mine = [x for x in vdl if tid and x.get('tactic') in tid.split('+')]
        out.append({'file': os.path.relpath(f, HERE), 'run': cap['run_number'], 'end': rec, 'end_blocks': n,
                    'ui_last': cap['ui']['last'], 'from_start': cap['ui']['observed_from_start'], 'fp': cap['ui']['fingerprint_fnv1a'],
                    'selection_unchanged': cap['selection_unchanged'], 'value_config_unchanged': cap['value_config_unchanged'],
                    'tactic_calls': sum(x['calls'] for x in mine), 'tactic_mine': sum(x['mine'] for x in mine),
                    'tactic_applied': sum(x['applied'] for x in mine), 'tactic_reject': sum(x['subject_reject'] for x in mine),
                    'all_mine': sum(x['mine'] for x in vdl), 'all_reject': sum(x['subject_reject'] for x in vdl)})
    return out

def short(rec):
    if not rec:
        return '-'
    t0 = sum(p[3] for p in rec['players'] if p[1] == 0); t1 = sum(p[3] for p in rec['players'] if p[1] == 1)
    return 'tick %d kill %d:%d score %d' % (rec['tick'], t0, t1, rec['score'])

def diff(a, b):
    if a is None or b is None:
        return ['기록 없음']
    d = []
    for k in ('key', 'tick', 'score', 'kills_log'):
        if a[k] != b[k]:
            d.append('%s %s→%s' % (k, a[k], b[k]))
    for pa, pb in zip(a['players'], b['players']):
        if pa != pb:
            d.append('p%d %s→%s' % (pa[0], pa[3:], pb[3:]))
    return d

def main():
    labels = [l for l in cases if os.path.isdir(os.path.join(RES, l))]
    refs = {}
    for b in ('Q80_A1', 'Q80S2_A1'):
        rr = runs(b)
        refs[b.split('_')[0]] = rr[0]['end'] if rr else None
    rows = []
    for l in labels:
        ref = refs.get(l.split('_')[0])
        for r in runs(l):
            dd = diff(ref, r['end'])
            c = cases[l]
            rows.append({'label': l, 'id': c.get('id', 'baseline'), 'scope': c.get('scope', ''), 'level': c.get('level', ''), 'value': c.get('value', ''),
                         'default': c.get('default', ''), **{k: v for k, v in r.items() if k != 'end'}, 'end_short': short(r['end']),
                         'same_as_A1': not dd, 'diff': dd})
    for x in rows:
        print('%-14s r%-2s %-36s %-3s %-5s %-28s %-5s applied=%-6s mine=%-6s rej=%-6s from_start=%s sel_ok=%s %s' % (
            x['label'], x['run'], x['id'], x['level'], x['value'], x['end_short'], '동일' if x['same_as_A1'] else '변화',
            x['tactic_applied'], x['tactic_mine'], x['tactic_reject'], x['from_start'], x['selection_unchanged'], '; '.join(x['diff'][:4])))
    if '--json' in sys.argv:
        json.dump(rows, open(sys.argv[sys.argv.index('--json') + 1], 'w', encoding='utf-8'), ensure_ascii=False, indent=1)

main()
