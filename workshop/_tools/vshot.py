# -*- coding: utf-8 -*-
"""1호기 원본 해상도 스크린샷(1920x1080).
vnc_ctl.shot 은 정지 화면에서 검은 판을 줄 수 있어(0.7.1 vs.py 주석), 한 연결에서 전체 요청을 반복해 판을 모은다.
python vshot.py <out.png> [반크기 미리보기 png]"""
import struct, sys, time
sys.path.insert(0, r'F:\claude\sub_pc\tools')
import vnc_ctl as V
from PIL import Image


def grab(secs=4.0):
    r = V.RFB()
    try:
        w, h = r.w, r.h
        img = Image.new('RGB', (w, h))
        end = time.time() + secs
        got = 0
        while time.time() < end:
            r.s.sendall(struct.pack('>BBHHHH', 3, 0, 0, 0, w, h))
            got = max(got, r._read_update(img, 0, 0))
            small = img.resize((96, 54))
            black = sum(1 for p in small.getdata() if p == (0, 0, 0))
            if black < 96 * 54 * 0.25 and got >= w * h // 2:
                break
            time.sleep(0.25)
        return img
    finally:
        r.close()


out = sys.argv[1]
for i in range(4):
    try:
        im = grab(); break
    except (OSError, SystemExit):
        time.sleep(2)
else:
    raise SystemExit('VNC 실패')
im.save(out)
if len(sys.argv) > 2:
    im.resize((960, 540)).save(sys.argv[2])
blk = sum(1 for q in im.resize((96, 54)).getdata() if q == (0, 0, 0)) * 100 // (96 * 54)
print(out, im.size, 'black%%=%d' % blk)
