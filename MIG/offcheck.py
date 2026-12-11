# -*- coding: utf-8 -*-
r"""offcheck — 소스가 같아도(aidiff IDENTICAL/SHIFTED) 구조체 배치·태그 번호가 바뀌면 명세의 오프셋/상수가 낡는다.
명세의 0.5.8 함수(addr_058)와 0.6.1 함수(addr)의 기계어 displacement·즉치값을 세어 비교하고,
명세 표(reads/writes/constants)가 인용한 값 중 '옛 함수에만 있고 새 함수엔 없는' 것을 적발한다.

    python MIG\offcheck.py [--only 12,13] [-o report.txt]
"""
import argparse, io, json, os, re, sys, collections
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import aidiff as A
SPEC = os.path.join(HERE, '_spec', 'specs20.json')
ARCH = r"C:\Users\jungs\Desktop\claude\tfm2"


def hexi(x):
    try:
        x = str(x).strip().lower()
        return int(x, 16) if x.startswith('0x') else int(x)
    except Exception:
        return None


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--only'); ap.add_argument('-o')
    a = ap.parse_args()
    D = json.load(io.open(SPEC, encoding='utf-8'))
    io_, fo = A.load(os.path.join(ARCH, 'tfm2_0.5.8', 'TeamfightManager2.exe'), 'game-ai')
    in_, fn = A.load(os.path.join(ARCH, 'tfm2_0.6.1', 'TeamfightManager2.exe'), 'game-ai')
    T = [int(x) for x in a.only.split(',')] if a.only else range(len(D['specs']))
    out, nflag = [], 0
    for i in T:
        s = D['specs'][i]; e = s.get('exe') or {}
        if not e.get('addr_058') or not e.get('addr'):
            continue
        ko, kn = io_.owner(int(e['addr_058'], 16)), in_.owner(int(e['addr'], 16))
        if ko not in fo or kn not in fn:
            continue
        Fo, Fn = fo[ko], fn[kn]
        lost_off = {k for k in Fo['offs'] if k not in Fn['offs']}
        born_off = {k for k in Fn['offs'] if k not in Fo['offs']}
        lost_imm = {k for k in Fo['imms'] if k not in Fn['imms'] and 3 <= k < 0x10000}
        rows = []
        for fld in ('reads', 'writes'):
            for r in s.get(fld) or []:
                if not isinstance(r, dict):
                    continue
                o = hexi(r.get('off') or r.get('offset'))
                if o is not None and o in lost_off:
                    rows.append(u'%s %s+0x%x %s' % (fld, r.get('base'), o, r.get('name') or r.get('field')))
        for c in s.get('constants') or []:
            v = hexi(c.get('value')) if isinstance(c, dict) else None
            if v is not None and v in lost_imm:
                rows.append(u'const %s (%s)' % (v, (c.get('role') or '')[:50]))
        if rows:
            nflag += 1
            out.append(u'#%d %s  [%s]  %s' % (i, s['name'], A.verdict(Fo, Fn)[0], (e.get('repin') or '')[-40:]))
            out += [u'    ' + x for x in rows]
            out.append(u'    신규 off: ' + ' '.join('0x%x' % k for k in sorted(born_off) if 0 < k < 0x10000)[:300])
    out.insert(0, u'낡은 인용 의심 명세 %d개' % nflag)
    txt = u'\n'.join(out)
    if a.o:
        io.open(a.o, 'w', encoding='utf-8').write(txt)
    print(txt if not a.o else out[0])


if __name__ == '__main__':
    main()
