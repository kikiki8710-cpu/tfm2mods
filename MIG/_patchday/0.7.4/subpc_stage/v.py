# -*- coding: utf-8 -*-
"""vd.py 데몬을 부르는 조작 묶음(호버→클릭→대기→스샷).
python v.py <이름> [c:X,Y | r:X,Y | m:X,Y | w:초 | k:키 | t:글자 | s:X,Y,up|down,n | p:이름] ... → shots/<이름>.png (반 해상도)"""
import json, os, socket, sys, time
here = os.path.dirname(os.path.abspath(__file__))
os.makedirs(os.path.join(here, 'shots'), exist_ok=True)
def run(**c):
    s = socket.create_connection(('127.0.0.1', 5912), timeout=90)
    s.sendall((json.dumps(c) + chr(10)).encode()); r = s.makefile().readline().strip(); s.close()
    if r.startswith('ERR') or c['op'] == 'shot':
        print(r)
    return r
def shot(n):
    run(op='shot', out=os.path.join(here, 'shots', n + '.png'), full=os.path.join(here, 'shots', '_full.png'))
for a in sys.argv[2:]:
    k, _, v = a.partition(':')
    if k in ('c', 'r'):
        x, y = v.split(','); run(op='click', x=int(x), y=int(y), b='left' if k == 'c' else 'right'); time.sleep(0.5)
    elif k == 'm':
        x, y = v.split(','); run(op='move', x=int(x), y=int(y)); time.sleep(0.8)
    elif k == 'w':
        time.sleep(float(v))
    elif k == 'k':
        run(op='key', k=v); time.sleep(0.5)
    elif k == 't':
        run(op='type', t=v); time.sleep(0.3)
    elif k == 's':
        x, y, d, n = v.split(','); run(op='scroll', x=int(x), y=int(y), d=d, n=int(n)); time.sleep(0.6)
    elif k == 'p':
        shot(v)
shot(sys.argv[1])
