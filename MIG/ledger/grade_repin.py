# -*- coding: utf-8 -*-
r"""carry 판정 채점 — 사람이 확정한 재핀 맵(구→신 함수 시작)을 정답지로 carry.json 의 대응을 맞춰 본다.

    python -X utf8 MIG\ledger\grade_repin.py <carry.json> <정답 맵.final.json ...> --truth-old <구pkl> --truth-new <신pkl> [--reverse]

정답 맵 = MIG\repin_map_<tok>*.final.json ({mod: {구rva: {new, …}}}) 중 **양쪽이 함수 시작**인 쌍만 쓴다.
--reverse = carry 가 정답 맵의 반대 방향(예: 정답 0.7.4→0.8.0b · carry 0.8.0b→0.7.4)일 때.
채점 대상 = carry 의 함수(old) 중 정답 쌍이 있는 것.
  정답      carry 판정이 유효(IDENTICAL·SHIFTED·MERGED·SKEL_SAME)이고 new 가 정답과 같다
  오답      carry 가 new 를 냈는데 정답과 다르다  ← 가장 나쁜 것(조용히 틀린 주소)
  재검표시  carry 가 EDITED·GONE·NOLOC·AMBIG 로 표시(주소를 냈어도 사람에게 넘어감)
"""
import argparse
import collections
import io
import json
import pickle
import sys


def P(x):
    return int(str(x), 16)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('carry')
    ap.add_argument('maps', nargs='+')
    ap.add_argument('--truth-old', required=True, help='정답 맵 구버전 fnindex pkl')
    ap.add_argument('--truth-new', required=True, help='정답 맵 신버전 fnindex pkl')
    ap.add_argument('--reverse', action='store_true')
    a = ap.parse_args()
    io_ = pickle.load(open(a.truth_old, 'rb'))['idx']
    in_ = pickle.load(open(a.truth_new, 'rb'))['idx']
    truth = {}
    for mp in a.maps:
        for mod, ents in json.load(io.open(mp, encoding='utf-8')).items():
            for old, e in ents.items():
                nw = e.get('new') if isinstance(e, dict) else None
                if not nw:
                    continue
                o, n = P(old), P(nw)
                if o in io_ and n in in_:
                    if a.reverse:
                        truth[n] = o
                    else:
                        truth[o] = n
    cj = json.load(io.open(a.carry, encoding='utf-8'))
    ok_set = ('IDENTICAL', 'SHIFTED', 'MERGED', 'SKEL_SAME')
    c = collections.Counter()
    bad = []
    bad_hint = []
    for r in cj['functions']:
        o = P(r['old'])
        if o not in truth:
            continue
        c['graded'] += 1
        nw = P(r['new']) if r['new'] else None
        if r['status'] in ok_set:
            if nw == truth[o]:
                c['correct'] += 1
            else:
                c['WRONG_silent'] += 1
                bad.append((r['old'], r['status'], r['new'], '%#x' % truth[o], r['names'][:1]))
        else:
            c['flagged'] += 1
            c['flagged_' + r['status']] += 1
            if nw is not None and nw == truth[o]:
                c['flagged_but_addr_right'] += 1
            # 주소 힌트(carry --addrmap) 정확도 — 채택/후보 별로
            if r.get('hint'):
                k = 'hint_%s_%s' % (r.get('hint_conf'), 'right' if P(r['hint']) == truth[o] else 'WRONG')
                c[k] += 1
                if k.endswith('WRONG'):
                    bad_hint.append((r['old'], r['status'], r['hint'], r.get('hint_conf'), '%#x' % truth[o]))
            else:
                c['hint_none'] += 1
    print('정답 쌍(함수 시작) %d · carry 와 겹침 %d' % (len(truth), c['graded']))
    print(dict(c))
    for b in bad[:30]:
        print('  ✗', b)
    for b in bad_hint[:30]:
        print('  힌트✗', b)
    return 1 if c['WRONG_silent'] else 0


if __name__ == '__main__':
    sys.exit(main())
