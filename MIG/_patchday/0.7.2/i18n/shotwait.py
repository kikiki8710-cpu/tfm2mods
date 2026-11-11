# -*- coding: utf-8 -*-
"""1호기 화면이 기준 영역에서 바뀔 때까지(또는 안정될 때까지) 기다렸다가 찍는다.
python shotwait.py <out.png> [최대초=60] [stable]  — stable 을 주면 2회 연속 같은 화면이 될 때까지."""
import subprocess, sys, time
from PIL import Image, ImageChops, ImageStat
OUT = sys.argv[1]; LIMIT = float(sys.argv[2]) if len(sys.argv) > 2 else 60; STABLE = 'stable' in sys.argv
SHOT = [sys.executable, '-X', 'utf8', r'F:\claude\sub_pc\tools\vnc_ctl.py', 'shot', OUT, '--scale', '0.5']
def grab():
    subprocess.run(SHOT, capture_output=True); return Image.open(OUT).convert('L')
first = grab(); prev = first; t0 = time.time()
while time.time() - t0 < LIMIT:
    time.sleep(3)
    cur = grab()
    d_first = sum(ImageStat.Stat(ImageChops.difference(first, cur)).mean)
    d_prev = sum(ImageStat.Stat(ImageChops.difference(prev, cur)).mean)
    if STABLE and d_first > 8 and d_prev < 1.5:
        print('stable', round(time.time() - t0)); sys.exit(0)
    if not STABLE and d_first > 8:
        print('changed', round(d_first, 1), round(time.time() - t0)); sys.exit(0)
    prev = cur
print('timeout'); sys.exit(1)
