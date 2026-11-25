# 0.7.3 실행 대조 시험을 0.7.4 exe 로 돌리게 고친다(사본만): 코드 RVA 는 pairs.json 으로 옮긴다
import glob, re, json
need = 'orc073 seh20 _b22 _b3031 _b3435 _c05 _c3_05 _k303 _o2 _o24 _u97 _w414 _x12 _x313 b3233 c91 h36 orc20 x2h'.split()
for p in glob.glob('*.py'):
    if p in ('adapt.py',): continue
    s = open(p, encoding='utf-8').read(); t = s
    t = re.sub(r"sys\.path\.insert\(0, r?['\"]F:[^'\"]*recomp_pilot['\"]\)", 'pass', t)
    t = re.sub(r"sys\.path\.insert\(0, r?['\"]F:[^'\"]*recomp_pilot[^'\"]*['\"]\)", 'pass', t)
    if p == 'orc073.py' and 'TR(' not in t:
        t = t.replace(r"tfm2_0.7.3\TeamfightManager2.exe", r"tfm2_0.7.4\TeamfightManager2.exe")
        t = t.replace("def rd(a, n):", '''import json as _js
_PM = {int(k, 16): int(v, 16) for k, v in _js.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'pairs.json'))).items()}
USED = {}


def TR(rva):
    """0.7.3 코드 RVA → 0.7.4"""
    if rva >= 0x4000000:
        return rva
    if 0x3f59000 <= rva < 0x3f5d000 and rva not in _PM:
        return rva - 0x7ee0
    n = _PM[rva]
    USED[rva] = n
    return n


def rd(a, n):''', 1)
        t = t.replace("def patch(rva, data):", "def patch(rva, data):\n    return _rawpatch(TR(rva), data)\n\n\ndef _rawpatch(rva, data):", 1)
        t = t.replace("        p, s = _thunk(BASE + rva)", "        p, s = _thunk(BASE + TR(rva))")
        t = t.replace("patch(iat + 8 * k,", "_rawpatch(iat + 8 * k,").replace("patch(idxp - BASE,", "_rawpatch(idxp - BASE,")
    if p == 'seh20.py' and 'O.TR' not in t:
        t = t.replace("struct.pack('<Q', O.BASE + rva)", "struct.pack('<Q', O.BASE + O.TR(rva))")
    if t != s: open(p, 'w', encoding='utf-8').write(t)
