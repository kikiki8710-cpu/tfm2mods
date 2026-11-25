import json,socket,sys,time
def run(**c):
    s=socket.create_connection(('127.0.0.1',5912),timeout=60); s.sendall((json.dumps(c)+chr(10)).encode()); r=s.makefile().readline(); s.close()
x1,y1,x2,y2=map(int,sys.argv[1:5])
for dx in (200,100,40,0): run(op='move',x=x1+dx,y=y1); time.sleep(0.4)
run(op='move',x=x1,y=y1); time.sleep(0.8)
run(op='down',x=x1,y=y1); time.sleep(0.5)
N=24
for i in range(1,N+1): run(op='down',x=x1+(x2-x1)*i//N,y=y1+(y2-y1)*i//N); time.sleep(0.08)
time.sleep(0.8); run(op='move',x=x2,y=y2); time.sleep(0.5); run(op='move',x=x2+300,y=y2)
