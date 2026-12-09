# -*- coding: utf-8 -*-
r"""rehearse — 지나간 버전 쌍으로 「분석 지식 승계」를 한 번에 리허설하고 채점해 경험 기록에 한 줄 남긴다.

    python -X utf8 MIG\ledger\rehearse.py --old 0.7.2 --new 0.7.3            # 정답지 자동(repin_map_<신tok>.final.json)
    python -X utf8 MIG\ledger\rehearse.py --chain 0.6.1 0.6.2 0.6.3 ...      # 연속 쌍을 차례로
    (--force = 이미 있는 산출물도 다시 · --no-log = REHEARSALS.md 에 안 적음)

한 회차가 하는 일 (실제 패치날 절차와 같은 순서 — `MIG\ledger\README.md`):
  ① 그 시점 매니페스트: 신 버전 설치 시각 직전 커밋의 `MIG\manifest` (버전 태그로 걸러 쓰이므로 시점이 조금 어긋나도 안전)
  ② 기준 주소록: kb_harvest(기준 버전 태그 문서) + addrbook build
  ③ addrbook map(콜그래프 엔진) → ④ carry run --addrmap → ⑤ grade_repin(사람 확정 재핀 맵)
  ⑥ `MIG\ledger\REHEARSALS.md` 에 한 줄 + 산출 폴더 `MIG\_patchday\_rehearsals\<구>_to_<신>\`
설치 시각 = 백업 폴더 `F:\claude\tfm2\tfm2_<버전>\` 생성 시각(설치 때 만든다).
"""
import argparse
import ast
import datetime
import io
import json
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
MIGD = os.path.dirname(HERE)
ROOT = os.path.dirname(MIGD)
TFM2 = r'F:\claude\tfm2'
PY = [sys.executable, '-X', 'utf8']
OUTROOT = os.path.join(MIGD, '_patchday', '_rehearsals')
LOG = os.path.join(HERE, 'REHEARSALS.md')
sys.path.insert(0, os.path.join(MIGD, 'patchday'))


def tok(v):
    return v.replace('.', '')


def exe_of(v):
    return os.path.join(TFM2, 'tfm2_' + v, 'TeamfightManager2.exe')


def installed_at(v):
    return datetime.datetime.fromtimestamp(os.path.getctime(os.path.dirname(exe_of(v))))


def versions():
    """백업 폴더의 정식 버전 목록(설치 순) — `_2`·`_hotfix`·`_b` 꼬리 폴더(같은 버전 재설치·옛 베타)는 뺀다."""
    out = []
    for d in os.listdir(TFM2):
        m = re.fullmatch(r'tfm2_(\d+\.\d+\.\d+b?)', d)
        if m and os.path.isfile(exe_of(m.group(1))):
            out.append(m.group(1))
    return sorted(out, key=installed_at)


def run(cmd, ok=(0,), tail=3):
    p = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, encoding='utf-8', errors='replace')
    lines = (p.stdout + p.stderr).strip().splitlines()
    for ln in lines[-tail:]:
        print('    ' + ln[:220])
    if p.returncode not in ok:
        raise SystemExit('실패(rc=%d): %s' % (p.returncode, ' '.join(cmd[3:6])))
    return lines


def truth_maps(new):
    t = tok(new)
    one = os.path.join(MIGD, 'repin_map_%s.final.json' % t)
    if os.path.isfile(one):
        return [one]
    many = sorted(os.path.join(MIGD, f) for f in os.listdir(MIGD) if re.fullmatch(r'repin_map_%s_G\d+\.final\.json' % t, f))
    return many


def rehearse(old, new, force=False, log=True, live=False):
    vs = versions()
    if old not in vs or new not in vs:
        raise SystemExit('백업 없음: %s / %s' % (old, new))
    prev = vs[vs.index(old) - 1] if vs.index(old) > 0 else None
    to, tn = tok(old), tok(new)
    need = ['_fnidx_%s.pkl' % to, '_fnidx_%s.pkl' % tn, '_cg_%s.pkl' % to, '_cg_%s.pkl' % tn]
    miss = [n for n in need if not os.path.isfile(os.path.join(ROOT, n))]
    if miss:
        raise SystemExit('캐시 없음: %s (fnindex.py / callgraph 로 먼저 만든다)' % miss)
    out = (os.path.join(MIGD, '_patchday', new, 'carry_from_' + old) if live
           else os.path.join(OUTROOT, '%s_to_%s' % (old, new)))
    os.makedirs(out, exist_ok=True)
    t_old, t_new = installed_at(old), installed_at(new)
    print('=== %s → %s  (설치 %s → %s · prev %s)' % (old, new, t_old.strftime('%m-%d %H:%M'), t_new.strftime('%m-%d %H:%M'), prev))

    # ① 그 시점 매니페스트
    rev = subprocess.run(['git', 'rev-list', '-1', '--before=%s' % t_new.strftime('%Y-%m-%d %H:%M'), 'HEAD'],
                         cwd=ROOT, capture_output=True, text=True).stdout.strip()
    import run_patchday as R
    mdir = R.materialize_manifests(rev, old)
    print('  ① 매니페스트 %s @ %s' % (mdir, rev[:9]))

    # ② 기준 주소록
    rows = os.path.join(out, 'kb_rows_%s.json' % old)
    book = os.path.join(out, 'addrbook_%s.json' % old)
    if force or not os.path.isfile(book):
        cmd = PY + [os.path.join(MIGD, 'patchday', 'kb_harvest.py'), '--ver', old, '--exe', exe_of(old),
                    '--since', (t_old - datetime.timedelta(minutes=5)).strftime('%Y-%m-%dT%H:%M'),
                    '--manifest-dir', mdir, '--out', rows]
        if prev:
            cmd[cmd.index('--since'):cmd.index('--since')] = ['--prev-exe', exe_of(prev)]
        print('  ② kb_harvest'); run(cmd, tail=1)
        env = dict(os.environ, MIG_MANIFEST_DIR=mdir)
        print('  ② addrbook build')
        p = subprocess.run(PY + [os.path.join(MIGD, 'patchday', 'addrbook.py'), 'build', '--ver', old, '--exe', exe_of(old),
                                 '--pkl', os.path.join(ROOT, need[0]), '--cg', os.path.join(ROOT, need[2]),
                                 '--extra', rows, '--out', book], cwd=ROOT, env=env, capture_output=True, text=True,
                           encoding='utf-8', errors='replace')
        print('    ' + ((p.stdout + p.stderr).strip().splitlines() or [''])[-1][:220])
        if p.returncode != 0:
            raise SystemExit('addrbook build 실패')

    # ③ map
    amap = os.path.join(out, 'addrmap', 'addrmap.json')
    if force or not os.path.isfile(amap):
        print('  ③ addrbook map')
        run(PY + [os.path.join(MIGD, 'patchday', 'addrbook.py'), 'map', '--book', book, '--old-exe', exe_of(old),
                  '--new-exe', exe_of(new), '--new-ver', new, '--old-pkl', os.path.join(ROOT, need[0]),
                  '--new-pkl', os.path.join(ROOT, need[1]), '--old-cg', os.path.join(ROOT, need[2]),
                  '--new-cg', os.path.join(ROOT, need[3]), '--out', os.path.dirname(amap)], ok=(0, 1), tail=1)

    # ④ carry
    print('  ④ carry')
    run(PY + [os.path.join(HERE, 'carry.py'), 'run', '--base-ver', old, '--book', book, '--new-exe', exe_of(new),
              '--new-label', new, '--addrmap', amap, '--out', out], tail=1)
    cj = json.load(io.open(os.path.join(out, 'carry.json'), encoding='utf-8'))

    # ⑤ grade
    tm = truth_maps(new)
    g = {}
    if tm:
        print('  ⑤ grade (%d 정답 맵)' % len(tm))
        lines = run(PY + [os.path.join(HERE, 'grade_repin.py'), os.path.join(out, 'carry.json')] + tm +
                    ['--truth-old', os.path.join(ROOT, need[0]), '--truth-new', os.path.join(ROOT, need[1])], ok=(0, 1), tail=4)
        for ln in lines:
            if ln.startswith('{'):
                g = ast.literal_eval(ln)
        g['_wrong_list'] = [ln.strip() for ln in lines if ln.strip().startswith(('✗', '힌트✗'))]
    else:
        print('  ⑤ 정답지 없음 — 교차 검사만')

    st = cj['status']
    n = len(cj['functions'])
    okn = sum(st.get(k, 0) for k in ('IDENTICAL', 'SHIFTED', 'MERGED', 'SKEL_SAME'))
    res = {'old': old, 'new': new, 'rev': rev[:9], 'functions': n, 'valid': okn, 'status': st, 'grade': g,
           'when': datetime.datetime.now().strftime('%Y-%m-%d %H:%M')}
    json.dump(res, io.open(os.path.join(out, 'rehearsal.json'), 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    hint_ok = sum(v for k, v in g.items() if k.startswith('hint_') and k.endswith('_right'))
    hint_bad = sum(v for k, v in g.items() if k.startswith('hint_') and k.endswith('WRONG'))
    line = '| %s → %s%s | %d | %d (%.0f%%) | %s | %s | %s | %s | %s | %s |' % (
        old, new, ' (실전)' if live else '', n, okn, 100.0 * okn / max(n, 1),
        st.get('CONFLICT', 0), st.get('WEAK', 0), st.get('TWIN', 0),
        ('%d / %d / %d' % (g.get('graded', 0), g.get('correct', 0), g.get('flagged', 0))) if g else '정답지 없음',
        ('**%d**' % g.get('WRONG_silent', 0)) if g else '—',
        ('%d / %d' % (hint_ok, hint_bad)) if g else '—')
    print('  →', line)
    if log:
        append_log(line, res)
    return res


HEAD = ('| 쌍 | 문서 기대 함수 | 그대로 유효 | CONFLICT | WEAK | TWIN | 채점 쌍 / 맞음 / 재검증 표시 | **무표시 오답** | 힌트 맞음 / 틀림 |\n'
        '|---|--:|--:|--:|--:|--:|---|--:|---|')


def append_log(line, res):
    if not os.path.isfile(LOG):
        io.open(LOG, 'w', encoding='utf-8', newline='\n').write(
            '# 승계 리허설 경험 기록\n\n'
            '> `MIG\\ledger\\rehearse.py` 가 회차마다 한 줄을 붙인다. **무표시 오답이 0이 아닌 줄이 나오면 그 회차의 '
            '`MIG\\_patchday\\_rehearsals\\<쌍>\\` 를 보고 원인을 아래 「배운 것」에 적은 뒤 도구를 고치고 다시 돌린다.**\n'
            '> 실제 패치(0.7.5 등)도 같은 표에 「(실전)」 표시로 붙인다 — 정답지는 그 회차 재핀이 끝난 뒤 채점.\n\n'
            '## 회차\n\n' + HEAD + '\n\n## 배운 것\n\n')
    s = io.open(LOG, encoding='utf-8').read()
    key = line.split('|')[1].join('||')                                     # 「| 쌍 |」 머리 (실전 표시 포함)
    body = [ln for ln in s.split('\n') if not ln.startswith(key)]           # 같은 쌍은 최신 한 줄만
    i = body.index(HEAD.split('\n')[1]) + 1
    while i < len(body) and body[i].startswith('|'):
        i += 1
    body.insert(i, line + ' <!-- %s -->' % res['when'])
    io.open(LOG, 'w', encoding='utf-8', newline='\n').write('\n'.join(body))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--old')
    ap.add_argument('--new')
    ap.add_argument('--chain', nargs='+', help='연속 버전 목록 — 인접 쌍마다 리허설')
    ap.add_argument('--force', action='store_true')
    ap.add_argument('--no-log', action='store_true')
    ap.add_argument('--live', action='store_true', help='실제 패치 회차 — 산출 MIG\\_patchday\\<신>\\carry_from_<구> · 기록에 (실전)')
    a = ap.parse_args()
    pairs = list(zip(a.chain, a.chain[1:])) if a.chain else [(a.old, a.new)]
    bad = 0
    for o, n in pairs:
        try:
            r = rehearse(o, n, a.force, not a.no_log, a.live)
            bad += r['grade'].get('WRONG_silent', 0)
        except SystemExit as e:
            print('  ✗ %s → %s : %s' % (o, n, e))
            bad += 1000
    return 1 if bad else 0


if __name__ == '__main__':
    sys.exit(main())
