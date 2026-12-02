# -*- coding: utf-8 -*-
"""0.8.0b: 함수 하나 디스어셈(o|n rva [최대줄])."""
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
from common import *  # noqa
img = io_ if sys.argv[1] == 'o' else inn
r = int(sys.argv[2], 16)
mx = int(sys.argv[3]) if len(sys.argv) > 3 else 400
k = img.owner(r)
print('함수 %#x-%#x %dB' % (k[0], k[1], k[1] - k[0]))
for n, i in enumerate(dis(img, k)):
    if n >= mx: break
    print('%x  %s %s' % (i.address - BASE, i.mnemonic, i.op_str))
