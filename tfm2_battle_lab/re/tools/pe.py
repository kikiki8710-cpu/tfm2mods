"""PE 헬퍼: 파일오프셋<->RVA, .pdata 함수 경계, 직접 call/jmp xref 스캔."""
import struct, bisect, sys

class PE:
    def __init__(self, path):
        self.d = d = open(path, 'rb').read()
        pe = struct.unpack_from('<I', d, 0x3c)[0]
        n = struct.unpack_from('<H', d, pe + 6)[0]
        opt = struct.unpack_from('<H', d, pe + 20)[0]
        self.base = struct.unpack_from('<Q', d, pe + 24 + 24)[0]
        self.secs = []
        for i in range(n):
            o = pe + 24 + opt + 40 * i
            name = d[o:o + 8].rstrip(b'\0').decode()
            vs, va, rs, rp = struct.unpack_from('<IIII', d, o + 8)
            self.secs.append((name, va, vs, rp, rs))
        dirs = pe + 24 + 112
        pva, psz = struct.unpack_from('<II', d, dirs + 8 * 3)
        po = self.off(pva)
        self.funcs = []
        for i in range(psz // 12):
            b, e, u = struct.unpack_from('<III', d, po + 12 * i)
            self.funcs.append((b, e))
        self.funcs.sort()
        self.fstarts = [f[0] for f in self.funcs]

    def sec(self, name):
        return next(s for s in self.secs if s[0] == name)

    def off(self, rva):
        for _, va, vs, rp, rs in self.secs:
            if va <= rva < va + max(vs, rs):
                return rp + rva - va
        return None

    def rva_of_off(self, o):
        for _, va, vs, rp, rs in self.secs:
            if rp <= o < rp + rs:
                return va + o - rp
        return None

    def func_of(self, rva):
        i = bisect.bisect_right(self.fstarts, rva) - 1
        if i >= 0 and self.funcs[i][0] <= rva < self.funcs[i][1]:
            return self.funcs[i]
        return None

    def call_xrefs(self, target_rva):
        """.text 전역에서 E8 rel32 call / E9 rel32 jmp 로 target 을 부르는 곳."""
        _, va, vs, rp, rs = self.sec('.text')
        t = self.d[rp:rp + rs]
        out = []
        for op in (b'\xe8', b'\xe9'):
            i = t.find(op)
            while i != -1:
                if i + 5 <= len(t):
                    rel = struct.unpack_from('<i', t, i + 1)[0]
                    if va + i + 5 + rel == target_rva:
                        out.append((va + i, op == b'\xe8'))
                i = t.find(op, i + 1)
        return out

    def lea_xrefs(self, target_rva):
        """RIP 상대 4바이트 변위가 target 을 가리키는 명령(대략: lea/mov r, [rip+x]) — 7바이트 명령 가정."""
        _, va, vs, rp, rs = self.sec('.text')
        t = self.d[rp:rp + rs]
        out = []
        # 48/4c 8d (lea) 0x05|0x0d|... modrm rip
        for i in range(len(t) - 7):
            if t[i] in (0x48, 0x4c) and t[i + 1] == 0x8d and (t[i + 2] & 0xc7) == 0x05:
                rel = struct.unpack_from('<i', t, i + 3)[0]
                if va + i + 7 + rel == target_rva:
                    out.append(va + i)
        return out
