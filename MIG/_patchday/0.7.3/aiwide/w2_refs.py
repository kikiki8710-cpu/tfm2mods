# python -X utf8 w2_refs.py old|new FILEKEY LINE_LO LINE_HI : 그 Location 행을 참조하는 함수 목록
import sys, pickle, collections
sys.path.insert(0, r'F:\claude\tfm2mods\MIG')
import aidiff as A
from capstone import Cs, CS_ARCH_X86, CS_MODE_64
from capstone.x86 import X86_OP_MEM, X86_REG_RIP
T = r'F:\claude\tfm2mods\MIG\_patchday\0.7.3\detail_tactics\re\tools'
P = {'old': r'F:\claude\tfm2\tfm2_0.7.2\TeamfightManager2.exe', 'new': r'F:\claude\tfm2\tfm2_0.7.3\TeamfightManager2.exe'}
w, key, lo, hi = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
img = A.Img(P[w]); loc = pickle.load(open(T + r'\loc_%s.pkl' % w, 'rb'))
want = {a: v for a, v in loc.items() if v[0].endswith(key) and lo <= v[1] <= hi}
print('targets', {hex(a): v[1:] for a, v in want.items()})
# 텍스트 전체 스캔은 무거우니 census 캐시의 AI 함수 + 전체 pdata 함수 중 rip 상대 참조 검색 (바이트 패턴: disp32 계산)
import struct
d = img.data
res = collections.defaultdict(set)
tx = [s for s in img.secs if s[0] == '.text'][0]
nm, va, sz, pr = tx
blob = d[pr:pr + sz]
tset = set(want)
# 모든 위치 i 에서 disp32 를 읽어 i+4+disp (+0..3 명령 꼬리) 가 대상인지 — 후보를 디스어셈으로 확인
md = Cs(CS_ARCH_X86, CS_MODE_64); md.detail = True
for i in range(0, len(blob) - 4):
    disp = struct.unpack_from('<i', blob, i)[0]
    for tail in (0, 1, 4):
        t = va + i + 4 + tail + disp
        if t in tset:
            f = img.owner(va + i)
            if not f: continue
            # 명령 경계 확인
            for st in range(max(f[0], va + i - 8), va + i):
                for x in md.disasm(img.code(st, 16), A.BASE + st, 1):
                    for op in x.operands:
                        if op.type == X86_OP_MEM and op.mem.base == X86_REG_RIP and x.address + x.size + op.mem.disp - A.BASE == t:
                            res[f].add((st, want[t][1], want[t][2]))
for f, s in sorted(res.items()):
    print('fn %x-%x size %d :' % (f[0], f[1], f[1] - f[0]), sorted(set((x[1], x[2]) for x in s)), [hex(x[0]) for x in sorted(s)][:6])
