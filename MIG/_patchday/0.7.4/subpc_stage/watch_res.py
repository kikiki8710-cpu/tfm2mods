import sys,time,json,socket,os
sys.argv=['x']; sys.path.insert(0,r'F:/claude/tfm2mods/MIG/_patchday/0.7.2/subpc')
import drive072 as d
from PIL import Image
here=os.path.dirname(os.path.abspath(__file__)); n=0; last=0; t0=time.time()
while time.time()-t0<1500:
    s=socket.create_connection(('127.0.0.1',5912),timeout=60); o=os.path.join(here,'shots','_w.png')
    s.sendall((json.dumps(dict(op='shot',out=o,full=os.path.join(here,'shots','_wf.png')))+chr(10)).encode()); s.makefile().readline(); s.close()
    nm,df=d.classify(Image.open(o).convert('RGB'))
    if nm=='RESULT' and time.time()-last>15:
        Image.open(o).save(os.path.join(here,'shots','res%02d.png'%n)); n+=1; last=time.time()
    time.sleep(0.5)
