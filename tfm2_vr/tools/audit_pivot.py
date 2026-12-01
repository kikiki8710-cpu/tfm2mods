# -*- coding: utf-8 -*-
"""프레임 캔버스 중심 기준으로 발 위치가 일정한지, 기존 프레임별 발 맞춤이 얼마나 흔들리는지 잰다(읽기만)."""
import json, sys
from pathlib import Path
from PIL import Image
import numpy as np
R = Path(__file__).resolve().parents[1]
M = json.loads((R/'_cache/assets/manifest.json').read_text('utf-8'))['sprites']
def path(u): return R/'_cache'/u.replace('/cache/', '').replace('%23', '#').replace('%20', ' ')
def frames(key, tag):
    s = M[key]; im = Image.open(path(s['sheet'])).convert('RGBA'); W, H = im.size
    for f in s['anims'][tag]['frames']:
        d = f['data']; n = d['w'] < 1 and d['h'] < 1
        x, y, w, h = [round(v*(k if n else 1)) for v, k in zip((d['x'], d['y'], d['w'], d['h']), (W, H, W, H))]
        yield np.array(im.crop((x, y, x+w, y+h)))
def foot(a):
    m = a[:, :, 3] >= 128
    if not m.any(): return None
    ys = np.where(m.any(1))[0]; b = ys[-1]
    xs = np.where(m[max(b-1, 0):b+1])[1]
    return xs.mean()+0.5-a.shape[1]/2, b+1-a.shape[0]/2
if __name__ == '__main__':
    keys = sys.argv[1:] or sorted(M)
    odd = tot = 0
    for k in keys:
        for t in M[k]['anims']:
            if t not in ('idle', 'run', 'attack', 'skill', 'skill1', 'skill2', 'ult', 'dead'): continue
            fs = list(frames(k, t)); tot += len(fs); odd += sum(a.shape[0] % 2 and a.shape[1] % 2 for a in fs)
            p = [foot(a) for a in fs]; p = [q for q in p if q]
            if not p: continue
            x = [q[0] for q in p]; y = [q[1] for q in p]
            print(f'{k:28s}{t:8s} n={len(p):2d} 발x {min(x):7.1f}..{max(x):6.1f} 발y {min(y):6.1f}..{max(y):6.1f}')
    print('가로·세로 모두 홀수', odd, '/', tot)
