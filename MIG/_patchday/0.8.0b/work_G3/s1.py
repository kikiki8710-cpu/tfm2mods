from h import *
from util import *
import sys
for f in [0x27741e0,0x27584d0,0x27c6860,0x26b56f0,0x2728b80,0x2728a40,0x21e78a0,0x27d07f0,0x27eb9c0,0x2277890,0x364880,0x352620,0xbafe90,0x217080,0x219a6f0,0x27d3940]:
    p=PO.get(f)
    print(info('o',f), 'skelpeers',[hex(x) for x in FN['by_skel'].get(p['skel'],[])][:6] if p else '', 'headpeers',[hex(x) for x in FN['by_head'].get(p['head'],[])][:6] if p else '')
