# python -X utf8 w1_census.py <old_rva> <new_rva> : aidiff census 캐시에서 두 함수의 모듈별 Location 행 출력
import sys, pickle
sys.path.insert(0, r'F:\claude\tfm2mods\MIG')
import aidiff as A
M = r'F:\claude\tfm2mods\MIG'
co = pickle.load(open(M + r'\_aidiff_4b324f3127953a67_8fabeb_v6.pkl', 'rb'))
cn = pickle.load(open(M + r'\_aidiff_629609b59ba96a91_8fabeb_v6.pkl', 'rb'))
def find(c, r):
    for k, v in c.items():
        if k[0] <= r < k[1]:
            return k, v
    return None, None
ko, vo = find(co, int(sys.argv[1], 16)); kn, vn = find(cn, int(sys.argv[2], 16))
print('old', [hex(x) for x in ko], 'n', vo['n'], 'skel', vo['skel'])
print('new', [hex(x) for x in kn], 'n', vn['n'], 'skel', vn['skel'])
for m in sorted(set(vo['lmods']) | set(vn['lmods'])):
    print(m.split(chr(92))[-1], 'old', sorted(vo['lmods'].get(m, ())), '\n   new', sorted(vn['lmods'].get(m, ())))
print(A.verdict(vo, vn))
print('callees old', len(vo['callees']), 'new', len(vn['callees']))
print('imm diff', A.dcount(vo['imms'], vn['imms'])[:40])
print('off diff', A.dcount(vo['offs'], vn['offs'])[:40])
print('vslot diff', A.dcount(vo['vslots'], vn['vslots']))
