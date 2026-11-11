# -*- coding: utf-8 -*-
"""1호기 클릭(호버 뒤) → 대기 → 원본 캡처.  python vc.py X Y <out.png|-> [대기초=1.5] [--key 키]
out 이 '-' 면 캡처 안 함. 캡처마다 반크기 미리보기를 스크래치 h.png 에 남긴다."""
import subprocess, sys, time
sys.path.insert(0, r'F:\claude\sub_pc\tools')
import vnc_ctl as V
H = r'C:\Users\jungs\AppData\Local\Temp\claude\F--claude-tfm2--claude-worktrees-counterparty-swap-mechanics-341dd8\2e959d8b-2719-48b3-a5b5-6082eda42572\scratchpad\h.png'
a = sys.argv[1:]
key = None
if '--key' in a:
    i = a.index('--key'); key = a[i + 1]; del a[i:i + 2]
x, y, out = int(a[0]), int(a[1]), a[2]
wait = float(a[3]) if len(a) > 3 else 1.5
r = V.RFB()
try:
    if key:
        syms = [V.keysym(k) for k in key.split('+')]
        for s in syms: r.key(s, True); time.sleep(0.03)
        for s in reversed(syms): r.key(s, False); time.sleep(0.03)
    elif x >= 0:
        r.pointer(x, y, 0); time.sleep(0.8)
        r.pointer(x, y, 1); time.sleep(0.06); r.pointer(x, y, 0)
finally:
    r.close()
time.sleep(wait)
if out != '-':
    subprocess.run([sys.executable, '-X', 'utf8', r'F:\claude\tfm2mods\workshop\_tools\vshot.py', out, H], check=False,
                   stderr=subprocess.DEVNULL)
    print('shot', out)
