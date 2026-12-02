import sys, numpy as np
from PIL import Image
im = np.asarray(Image.open(sys.argv[1]).convert('L'), float)
d5 = np.asarray(Image.open('shots/_tpl_d5.png'), float); d6 = np.asarray(Image.open('shots/_tpl_d6.png'), float); mo = np.asarray(Image.open('shots/_tpl_mo.png'), float)
for y in range(100, 440):
    m = abs(im[y:y+16, 360:374] - mo).mean()
    if m > 3: continue
    a = abs(im[y:y+16, 374:383] - d5).mean(); b = abs(im[y:y+16, 374:383] - d6).mean()
    if a < 3 and a < b - 3:
        print(y + 8); break
else:
    print(-1)