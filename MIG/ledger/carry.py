# -*- coding: utf-8 -*-
r"""carry — 분석 지식 버전 승계 판정기 (2026-12-09 신설 · 설계 = REPORT `_분석지식_버전승계_설계.md`)

    python -X utf8 MIG\ledger\carry.py run --base-ver 0.8.0b --new-exe <신exe> --new-label 0.8.1b --out <폴더>
    python -X utf8 MIG\ledger\carry.py affinity --new-exe <신exe>          # 정식·베타 기준 중 어느 쪽에서 갈라졌나

## 무엇을 하나
분석 문서가 기대는 함수(= 주소록 `MIG\patchday\addrbook_<기준>.json` 의 owner — 문서에서 수확한 주소)를
신 exe 로 옮기고, 함수마다 **지식이 그대로 유효한지** 판정한 뒤 문서별 승계 표를 만든다.

## 판정 = 함수 신원(Rust 패닉 Location) — `aidiff.py` 와 같은 원리를 게임 크레이트 전체(`game-`)로 넓힘
  IDENTICAL   소스 무변경 — 그 함수에 기댄 지식 그대로 유효
  SHIFTED     같은 파일 다른 곳이 바뀌어 행만 밀림 — 그대로 유효
  MERGED      다른 함수에 인라인 병합 — 내용은 그대로(주소만 흡수한 쪽)
  EDITED      ★소스가 바뀜 — 그 함수에 기댄 지식 재검증 필요
  CONFLICT    (--addrmap 줄 때) 위 판정은 유효인데 콜그래프 엔진이 채택한 주소와 다름 — 둘 중 하나가 틀림, 재검증
  WEAK        겹친 Location 1개 + 행 밀림(약한 짝)인데 콜그래프 엔진 주소가 같은 곳이 아님/없음 — 재검증
              (--addrmap 없이 돌리면 약한 짝은 전부 WEAK — 패치날엔 map 을 먼저 돌릴 것)
  TWIN        Location 집합이 같은 쌍둥이가 있어 짝을 확정 못 함(골격까지 유일 일치하면 면제) — 재검증
  GONE        사라짐 — 재검증 필요
  SKEL_SAME   Location 이 없는 함수 · 정규화 골격(fnindex skel)이 신 exe 에서 유일하게 같은 것 — 코드 그대로(주소만 이동)
  AMBIG       Location 없음 · 골격이 여러 곳 — 사람 판정
  NOLOC       Location 없음 · 같은 골격 없음 — 바뀌었거나 사라짐(재검증)
⛔유사도 점수는 쓰지 않는다(자매 함수에서 원리적으로 오답 — aidiff 머리말).

## 산출물 (--out 폴더 · 이 폴더 밖에는 쓰지 않는다)
  carry.md    사람용: 요약 · 영역별 · 문서별 승계 표 · 재검증 대기열
  carry.json  기계용: 함수별 {old,new,status,area,names,docs}
"""
import argparse
import collections
import io
import json
import os
import pickle
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
MIGD = os.path.dirname(HERE)
ROOT = os.path.dirname(MIGD)
sys.path.insert(0, MIGD)
import aidiff as AD  # noqa: E402  (모듈 수준 부작용 = stdout utf-8 재포장)

TFM2 = r'F:\claude\tfm2'
PREFIX = 'game-'      # game-core · game-ai · game-view (std·외부 크레이트 제외)
OK = ('IDENTICAL', 'SHIFTED', 'MERGED', 'SKEL_SAME')
RECHECK = ('CONFLICT', 'WEAK', 'EDITED', 'TWIN', 'GONE', 'NOLOC', 'AMBIG')
BASES = {'stable': '0.7.4', 'beta': '0.8.0b'}   # run_patchday.BRANCHES 와 같게 유지


def exe_of(ver):
    return os.path.join(TFM2, 'tfm2_' + ver, 'TeamfightManager2.exe')


def tok(ver):
    return re.sub(r'[^0-9A-Za-z_]', '_', ver.replace('.', ''))


def P(x):
    return int(str(x), 16) if isinstance(x, str) else int(x)


# ───────────────────────────────────────────── 함수 신원 대조
def census(exe):
    img, fn = AD.load(exe, PREFIX)
    by_start = {k[0]: k for k in fn}
    return img, fn, by_start


def diff(fo, fn):
    """aidiff.pair + verdict + MERGED 처리(aidiff.main 과 같은 규칙). 반환 {old_start: (status, new_start|None)}."""
    pairs, gone, added = AD.pair(fo, fn)
    rows = {}
    for ko, (kn, d, n) in pairs.items():
        v, extra = AD.verdict(fo[ko], fn[kn])
        rows[ko] = [v.split('(')[0], kn, extra]
    # 인라인 병합: EDITED 인데 잃은 행 없이 생긴 행이 사라진 함수들의 Location 합과 정확히 같으면 MERGED
    absorbed = {}
    for ko, r in rows.items():
        if r[0] != 'EDITED' or not r[2]:
            continue
        lost, born = r[2]
        if lost or not born:
            continue
        rest, eaten = set(born), []
        for kg in gone:
            g = set()
            for m, ls in fo[kg]['lmods'].items():
                g |= {(m, x) for x in ls}
            if g and g <= rest:
                rest -= g
                eaten.append(kg)
        if eaten and not rest:
            r[0] = 'MERGED'
            for kg in eaten:
                absorbed[kg] = r[1]
    # ★쌍둥이 가드(2026-12-09 리허설 실측: 무표시 오답 1건의 원인).
    #   Location 집합이 **완전히 같은 함수가 한쪽에 둘 이상**이면 Location 은 신원을 못 가른다
    #   (공용 인라인 코드 — 0.8.0b fight_check.rs 306/310 을 가진 함수가 20개+). 그런 쌍은
    #   골격(aidiff skel)+크기가 양쪽에서 유일하게 같을 때만 믿고, 아니면 TWIN(재검증)으로 내린다.
    def sig(v):
        return frozenset((m, x) for m, ls in v['lmods'].items() for x in ls)
    so = collections.Counter(sig(v) for v in fo.values())
    sn = collections.Counter(sig(v) for v in fn.values())
    lk_o = collections.Counter((v['top'], v['skel'], k[1] - k[0]) for k, v in fo.items())
    lk_n = collections.Counter((v['top'], v['skel'], k[1] - k[0]) for k, v in fn.items())
    for ko, r in rows.items():
        if r[0] not in ('IDENTICAL', 'SHIFTED'):
            continue
        s = sig(fo[ko])
        if so[s] > 1 or sn[sig(fn[r[1]])] > 1:
            vo, vn, kn = fo[ko], fn[r[1]], r[1]
            key_o = (vo['top'], vo['skel'], ko[1] - ko[0])
            key_n = (vn['top'], vn['skel'], kn[1] - kn[0])
            if not (key_o == key_n and lk_o[key_o] == 1 and lk_n[key_n] == 1):
                r[0] = 'TWIN'
    out = {ko[0]: (r[0], r[1][0]) for ko, r in rows.items()}
    weak = set()
    for ko, (kn, d, n) in pairs.items():
        # 겹친 Location 이 1개뿐인데 행이 밀린 짝 = 같은 모듈·같은 열의 아무 함수와도 성립하는 약한 짝
        # (2026-12-09 베타 사영 실측: entity.rs 두 함수를 서로 맞바꿔 짝지음 — 교차 검사가 잡음)
        if n <= 1 and (d or 0) != 0 and rows[ko][0] in ('IDENTICAL', 'SHIFTED'):
            weak.add(ko[0])
    for kg in gone:
        out[kg[0]] = ('MERGED', absorbed[kg][0]) if kg in absorbed else ('GONE', None)
    return out, added, weak


def load_fnidx(ver):
    p = os.path.join(ROOT, '_fnidx_%s.pkl' % tok(ver))
    return pickle.load(open(p, 'rb')) if os.path.isfile(p) else None


# ───────────────────────────────────────────── 주소록 → 문서가 기대는 함수
def doc_of(src):
    """'kb:REPORT\\a\\b.md:92' → 'REPORT\\a\\b.md' · 'manifest:mod:name' → 'manifest:mod'."""
    if src.startswith('kb:'):
        return re.sub(r':\d+$', '', src[3:])
    if src.startswith('manifest:'):
        return 'manifest:' + src.split(':')[1]
    return src


def book_functions(book_path):
    b = json.load(io.open(book_path, encoding='utf-8'))
    funcs = collections.OrderedDict()
    for r in b['rows']:
        if r.get('sect') != '.text' or not r.get('owner'):
            continue
        o = P(r['owner'])
        f = funcs.setdefault(o, {'names': [], 'docs': set(), 'rows': 0})
        f['rows'] += 1
        for n in r.get('names') or []:
            if n and n not in f['names'] and len(f['names']) < 3:
                f['names'].append(n[:80])
        for s in r.get('src') or []:
            f['docs'].add(doc_of(s))
    return b, funcs


def load_hints(addrmap_path):
    """addrbook.py map 의 addrmap.json → {구 함수 시작: (신 주소, '채택'|'후보')}.

    ★판정은 바꾸지 않는다 — 재검증 함수에 「어디를 보면 되나」만 붙인다(콜그래프·바이트 사영은
    지식 유효의 근거가 아니다). 같은 구 함수에 행이 여럿이면: 채택된 대응이 한 주소로만 모이면 채택,
    채택끼리 갈리면 힌트 없음, 채택이 없고 후보가 한 주소면 후보. 엔진 cands 가 둘 이상인 행은 등급과
    무관하게 후보로만 센다(바이트 동일 클론 — 아래 multi).
    """
    am = json.load(io.open(addrmap_path, encoding='utf-8'))
    acc = collections.defaultdict(set)
    cand = collections.defaultdict(set)
    for r in am['rows']:
        oo, on = r.get('owner_old'), r.get('owner_new')
        if not oo or not on:
            continue
        o, n = P(oo), P(on)
        owner_conf = any(c and c[0] == 'OWNER' for c in (r.get('conflicts') or []))
        # 엔진 후보가 둘 이상 = 엔진이 골랐을 뿐 → 채택으로 올리지 않는다. 바이트 동일 클론(drop glue)에서
        # SAME 등급이 엉뚱한 사본을 고른다(0.6.3→0.6.4 CTX_DROP 0x23fb940: SAME 0x1d34200, 정답 0x2409520).
        multi = len(set(r.get('cands') or [])) > 1
        if multi:
            cand[o].add(n)
        elif r['kind'] == 'FN_START' and not r.get('leaf') and r['grade'] in ('SAME', 'MOVED_BYTES_CHANGED', 'FN_EDITED'):
            acc[o].add(n)
        elif r['kind'] == 'MID' and not owner_conf and r['grade'] != 'MISSING':
            acc[o].add(n)
        else:
            cand[o].add(n)
    out = {}
    for o in set(acc) | set(cand):
        if acc.get(o):
            if len(acc[o]) == 1:
                out[o] = (next(iter(acc[o])), '채택')
        elif len(cand[o]) == 1:
            out[o] = (next(iter(cand[o])), '후보')
    return out


def area_of(top):
    q = (top or '').replace('\\', '/')
    m = re.match(r'(game-[a-z]+)/src/([^/]+)', q)
    if not m:
        return 'other'
    sub = re.sub(r'\.rs$', '', m.group(2))
    return '%s/%s' % (m.group(1), sub)


# ───────────────────────────────────────────── run
def cmd_run(a):
    base_exe = a.base_exe or exe_of(a.base_ver)
    book = a.book or os.path.join(MIGD, 'patchday', 'addrbook_%s.json' % a.base_ver)
    os.makedirs(a.out, exist_ok=True)
    bk, funcs = book_functions(book)
    print('[book] %s · 함수 %d (문서 기대 함수 = owner)' % (book, len(funcs)))
    print('[census] 기준 %s' % base_exe)
    _, fo, bso = census(base_exe)
    print('[census] 신 %s' % a.new_exe)
    _, fnw, bsn = census(a.new_exe)
    res, added, weak = diff(fo, fnw)
    hints = load_hints(a.addrmap) if a.addrmap else {}
    if a.addrmap:
        print('[hint] %s · 함수 %d (채택 %d)' % (a.addrmap, len(hints), sum(1 for v in hints.values() if v[1] == '채택')))
    oidx, nidx = load_fnidx(a.base_ver), (load_fnidx(a.new_label) if a.new_label else None)
    if a.new_pkl:
        nidx = pickle.load(open(a.new_pkl, 'rb'))
    rows = []
    for o, f in funcs.items():
        if o in res:
            st, nw = res[o]
            area = area_of(fo[bso[o]]['top'])
        else:
            area = 'noloc'
            st, nw = 'NOLOC', None
            if oidx and nidx and o in oidx['idx']:
                sk = oidx['idx'][o]['skel']
                c = nidx['by_skel'].get(sk, [])
                if len(c) == 1:
                    st, nw = 'SKEL_SAME', c[0]
                elif len(c) > 1:
                    st = 'AMBIG'
            elif not nidx:
                st = 'NOLOC'
        row = {'old': '%#x' % o, 'new': ('%#x' % nw) if nw is not None else None, 'status': st,
               'area': area, 'names': f['names'], 'docs': sorted(f['docs']), 'rows': f['rows']}
        # ★교차 검사(정답지 없이 매 패치): 유효 판정인데 콜그래프 엔진이 「채택」한 주소와 다르면
        #   두 독립 방법 중 하나가 틀린 것 → CONFLICT(재검증). 2026-12-09 정식 연습 유효 772 중 불일치 0.
        if st in OK and o in hints and hints[o][1] == '채택' and hints[o][0] != nw:
            st = row['status'] = 'CONFLICT'
        elif o in weak and not (o in hints and hints[o][0] == nw):
            st = row['status'] = 'WEAK'          # 약한 짝은 엔진 주소가 같은 곳을 가리킬 때만 유효
        if st in RECHECK and o in hints:
            row['hint'], row['hint_conf'] = '%#x' % hints[o][0], hints[o][1]
        rows.append(row)
    write_outputs(a, rows, base_exe, len(fo), len(fnw), len(added), nidx is not None)
    return 0


def write_outputs(a, rows, base_exe, nfo, nfn, nadded, have_nidx):
    st = collections.Counter(r['status'] for r in rows)
    json.dump({'tool': 'carry', 'base_ver': a.base_ver, 'new_label': a.new_label, 'base_exe': base_exe,
               'new_exe': a.new_exe, 'census': {'base': nfo, 'new': nfn, 'new_only': nadded},
               'status': dict(st), 'functions': rows},
              io.open(os.path.join(a.out, 'carry.json'), 'w', encoding='utf-8'), ensure_ascii=False, indent=0)
    L = []
    w = L.append
    n = len(rows)
    ok = sum(st[k] for k in OK)
    w('# 분석 지식 승계 — %s → %s' % (a.base_ver, a.new_label or os.path.basename(a.new_exe)))
    w('')
    w('> `MIG\\ledger\\carry.py` 생성. 판정 = Rust 패닉 Location(게임 크레이트 `%s*`) · 없으면 fnindex 골격 유일 일치.' % PREFIX)
    w('> 입력 = 문서에서 수확한 주소록(`addrbook_%s.json`)의 함수(owner). 문서를 고치지 않는다 — 이 표가 「그 문서가 새 버전에서도 맞나」다.' % a.base_ver)
    w('')
    w('## 요약')
    w('')
    w('- 문서가 기대는 함수 **%d개** 중 지식 그대로 유효(그대로·행만 밀림·병합·골격 같음) **%d개(%.1f%%)** · 재검증 필요 **%d개**'
      % (n, ok, 100.0 * ok / max(n, 1), n - ok))
    w('- 판정별: ' + ' · '.join('%s %d' % (k, st[k]) for k in OK + RECHECK if st[k]))
    w('- 함수 신원 대조 범위: 기준 %d · 신 %d 함수(Location 있는 게임 크레이트) · 신에만 있는 함수 %d' % (nfo, nfn, nadded))
    rc = [r for r in rows if r['status'] in RECHECK]
    if any(r.get('hint') for r in rc):
        w('- 재검증 %d개 중 주소 힌트 있음 **%d개**(채택 %d · 후보 %d) — 아래 대기열 표의 「주소 힌트」 열'
          % (len(rc), sum(1 for r in rc if r.get('hint')), sum(1 for r in rc if r.get('hint_conf') == '채택'),
             sum(1 for r in rc if r.get('hint_conf') == '후보')))
    if not have_nidx:
        w('- ⚠신 exe fnindex 가 없어 Location 없는 함수는 전부 NOLOC 로 남았다(`--new-pkl` 또는 `_fnidx_<라벨>.pkl`).')
    w('')
    w('## 영역별')
    w('')
    w('| 영역 | 함수 | 유효 | 재검증 | EDITED | GONE | NOLOC·AMBIG |')
    w('|---|--:|--:|--:|--:|--:|--:|')
    ar = collections.defaultdict(collections.Counter)
    for r in rows:
        ar[r['area']][r['status']] += 1
    for k in sorted(ar, key=lambda k: -sum(ar[k].values())):
        c = ar[k]
        t = sum(c.values())
        okc = sum(c[x] for x in OK)
        w('| %s | %d | %d | %d | %d | %d | %d |' % (k, t, okc, t - okc, c['EDITED'], c['GONE'], c['NOLOC'] + c['AMBIG']))
    w('')
    w('## 문서별 승계 (재검증 필요가 있는 문서 먼저)')
    w('')
    w('| 문서 | 기대 함수 | 유효 | 재검증 | 판정 |')
    w('|---|--:|--:|--:|---|')
    dd = collections.defaultdict(collections.Counter)
    for r in rows:
        for d in r['docs']:
            dd[d][r['status']] += 1
    drows = []
    for d, c in dd.items():
        t = sum(c.values())
        okc = sum(c[x] for x in OK)
        drows.append((t - okc, t, okc, d, c))
    drows.sort(key=lambda x: (-x[0], -x[1], x[3]))
    for bad, t, okc, d, c in drows:
        verdict = '✅ 그대로 유효' if bad == 0 else '⚠ 재검증 %s' % ' '.join('%s %d' % (k, c[k]) for k in RECHECK if c[k])
        w('| `%s` | %d | %d | %d | %s |' % (d, t, okc, bad, verdict))
    w('')
    w('## 재검증 대기열 (EDITED · GONE · NOLOC · AMBIG)')
    w('')
    w('> 「주소 힌트」 = `addrbook.py map`(콜그래프·바이트 사영)이 낸 신 주소. **볼 곳을 알려 줄 뿐 판정은 아니다** — '
      '채택 = 그 엔진이 증거 2갈래로 채택 · 후보 = 한 갈래뿐.')
    w('')
    w('| 판정 | 구 | 신(신원 대조) | 주소 힌트 | 영역 | 이름(문서에서) | 문서 수 |')
    w('|---|---|---|---|---|---|--:|')
    order = {k: i for i, k in enumerate(RECHECK)}
    for r in sorted((r for r in rows if r['status'] in RECHECK), key=lambda r: (order[r['status']], r['area'], r['old'])):
        nm = ' / '.join(x.replace('|', '¦') for x in r['names'][:2])
        hint = ('`%s` %s' % (r['hint'], r['hint_conf'])) if r.get('hint') else '—'
        w('| %s | `%s` | %s | %s | %s | %s | %d |' % (r['status'], r['old'], ('`%s`' % r['new']) if r['new'] else '—',
                                                    hint, r['area'], nm, len(r['docs'])))
    io.open(os.path.join(a.out, 'carry.md'), 'w', encoding='utf-8', newline='\n').write('\n'.join(L) + '\n')
    print('[out] %s · 함수 %d · 유효 %d · 재검증 %d · %s' % (a.out, n, ok, n - ok, dict(st)))


# ───────────────────────────────────────────── affinity
def cmd_affinity(a):
    """신 exe 가 정식·베타 기준 중 어느 쪽과 소스가 더 같은지 — 게임 크레이트 함수의 IDENTICAL+SHIFTED 비율."""
    _, fnw, _ = census(a.new_exe)
    res = {}
    for br, ver in BASES.items():
        ex = exe_of(ver)
        if not os.path.isfile(ex) or os.path.normcase(ex) == os.path.normcase(os.path.abspath(a.new_exe)):
            continue
        _, fo, _ = census(ex)
        d, added, _ = diff(fo, fnw)
        c = collections.Counter(v[0] for v in d.values())
        same = c['IDENTICAL'] + c['SHIFTED'] + c['MERGED']
        res[br] = {'ver': ver, 'base_funcs': len(fo), 'same': same, 'edited': c['EDITED'], 'gone': c['GONE'],
                   'new_only': len(added), 'same_ratio': round(same / max(len(fo), 1), 4)}
        print('%-6s %-7s 기준 함수 %6d · 같음 %6d (%.1f%%) · EDITED %5d · 사라짐 %5d · 신에만 %5d'
              % (br, ver, len(fo), same, 100.0 * same / max(len(fo), 1), c['EDITED'], c['GONE'], len(added)))
    if res:
        best = max(res, key=lambda k: (res[k]['same_ratio'], -res[k]['edited']))
        print('→ 더 가까운 기준 = %s (%s)' % (best, res[best]['ver']))
        res['closest'] = best
    if a.out:
        json.dump(res, io.open(a.out, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    return 0


def main():
    ap = argparse.ArgumentParser(description='분석 지식 버전 승계 판정기')
    sp = ap.add_subparsers(dest='cmd', required=True)
    r = sp.add_parser('run')
    r.add_argument('--base-ver', required=True, help='기준 버전 라벨(주소록·백업 폴더 이름) 예 0.8.0b')
    r.add_argument('--base-exe', default=None, help='기본 = F:\\claude\\tfm2\\tfm2_<기준>\\TeamfightManager2.exe')
    r.add_argument('--book', default=None, help='기본 = MIG\\patchday\\addrbook_<기준>.json')
    r.add_argument('--new-exe', required=True)
    r.add_argument('--new-label', default=None, help='신 버전 라벨(보고 제목 · _fnidx_<라벨>.pkl 찾기)')
    r.add_argument('--new-pkl', default=None, help='신 exe fnindex pkl(Location 없는 함수의 골격 대조용)')
    r.add_argument('--addrmap', default=None,
                   help='addrbook.py map 산출 addrmap.json — 재검증 함수에 주소 힌트(판정은 그대로)')
    r.add_argument('--out', required=True)
    f = sp.add_parser('affinity')
    f.add_argument('--new-exe', required=True)
    f.add_argument('--out', default=None)
    a = ap.parse_args()
    return cmd_run(a) if a.cmd == 'run' else cmd_affinity(a)


if __name__ == '__main__':
    sys.exit(main())
