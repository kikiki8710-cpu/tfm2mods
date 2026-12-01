# -*- coding: utf-8 -*-
"""bridge v2 의 frame_*.bin(그리기 명령) · tex_*.bin(텍스처) 해석."""
import glob, io, os, struct, sys
from collections import Counter
NAMES = {0:'rect상태',1:'불투명도',2:'Svg',3:'Sprite',4:'NinePatch',5:'Mesh',6:'SpriteInst',7:'Text',8:'Line',9:'Points',10:'RoundBox',11:'Mask',12:'Circle',13:'Ring',14:'Path',15:'정렬시작',16:'정렬시작1',17:'정렬끝',18:'save',19:'restore'}
class R:
    def __init__(s, b): s.b, s.p = b, 0
    def take(s, n): v = s.b[s.p:s.p+n]; s.p += n; return v
    def u8(s): s.p += 1; return s.b[s.p-1]
    def u32(s): return struct.unpack('<I', s.take(4))[0]
    def blob(s): return s.take(s.u32())
    def string(s): return s.blob().decode('utf-8', 'replace')
def tag(c):
    v = struct.unpack('<Q', c[:8])[0]
    return (v & 0xff) if v >> 63 else 7
class Cmd:
    __slots__ = ('raw','tag','key','tex','shader','style','text','font','data')
def load(path):
    r = R(open(path, 'rb').read()); assert r.take(4) == b'TVF2'; r.u32()
    frame, now = struct.unpack('<2Q', r.take(16))
    layers = [(r.take(112), r.string()) for _ in range(r.u32())]
    sizes = {}
    for _ in range(r.u32()): n = r.string(); sizes[n] = struct.unpack('<2f', r.take(8))
    lists = {}
    for _ in range(r.u32()):
        n = r.string(); out = []
        for _ in range(r.u32()):
            c = Cmd(); c.raw = r.take(208); c.tag = t = tag(c.raw); c.key = c.shader = c.text = c.font = ''; c.tex = 0; c.style = {}; c.data = b''
            if t == 2: c.key = r.string()
            elif t in (3, 4):
                c.key = r.string(); c.tex = r.u32(); c.shader = r.string()
                for _ in range(r.u8()): k = r.string(); c.style[k] = r.blob()
            elif t in (5, 6): c.key = r.string(); c.tex = r.u32(); c.data = r.blob()
            elif t == 7: c.text = r.string(); c.font = r.string()
            elif t in (9, 11, 14): c.data = r.blob()
            out.append(c)
        lists[n] = out
    assert r.p == len(r.b), (r.p, len(r.b))
    return frame, now, layers, sizes, lists
def f(c, o, n=1): v = struct.unpack('<%df' % n, c.raw[o:o+4*n]); return v if n > 1 else v[0]
def i(c, o): return struct.unpack('<i', c.raw[o:o+4])[0]
def texture(path):
    b = open(path, 'rb').read(); assert b[:4] == b'TVTX'
    _, id, unique, w, h, kind, _ = struct.unpack('<7I', b[4:32]); n = struct.unpack('<I', b[32:36])[0]
    return id, b[36:36+n].decode(), w, h, kind, b[36+n:]
def textures(folder):
    out = {}
    for p in glob.glob(os.path.join(folder, 'tex_*.bin')): t = texture(p); out[t[0]] = t
    return out
def image(t):
    from PIL import Image
    if t[4] == 0: return Image.open(io.BytesIO(t[5])).convert('RGBA')
    return Image.frombytes('RGBA', (t[2], t[3]), t[5], 'raw', 'BGRA' if t[4] == 6 else 'RGBA')
if __name__ == '__main__':
    frame, now, layers, sizes, lists = load(sys.argv[1])
    print('프레임', frame, '크기', sizes)
    for raw, n in layers: print('  층', repr(n), struct.unpack('<q', raw[:8])[0])
    for n, cs in lists.items(): print(repr(n), len(cs), dict(Counter(NAMES.get(c.tag, c.tag) for c in cs)))
