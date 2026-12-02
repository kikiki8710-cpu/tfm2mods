# -*- coding: utf-8 -*-
"""1호기 VNC 상시 접속 데몬 — 접속 하나를 유지하며 화면을 계속 받고, 로컬 5912 로 명령(JSON 한 줄)을 받는다.
새 접속마다 첫 프레임이 검게 오는 TightVNC 문제를 피하려고 만들었다(vnc_ctl.py shot 은 커서만 그려진 검은 프레임을 정상으로 본다).
명령: {"op":"shot","out":..} {"op":"move|click|down|up","x":..,"y":..} {"op":"key","k":"alt+f4"} {"op":"type","t":..} {"op":"scroll","x","y","d","n"}"""
import json, socketserver, struct, sys, threading, time
sys.path.insert(0, r'F:\claude\sub_pc\tools')
import vnc_ctl
from PIL import Image, ImageStat

class Conn:
    def __init__(self):
        self.lock = threading.RLock(); self.v = None; self.img = None; self.n = 0; self.t = 0
        threading.Thread(target=self.loop, daemon=True).start()
    def loop(self):
        while True:
            try:
                v = vnc_ctl.RFB(timeout=60)
                img = Image.new('RGB', (v.w, v.h))
                with self.lock:
                    self.v, self.img, self.n = v, img, 0
                inc = 0
                while True:
                    with self.lock:
                        v.s.sendall(struct.pack('>BBHHHH', 3, inc, 0, 0, v.w, v.h))
                    self.read(v, img)
                    self.n += 1; self.t = time.time(); inc = 1
                    time.sleep(0.25)
            except (Exception, SystemExit) as e:
                print(time.strftime('%H:%M:%S'), 'reconnect', repr(e), flush=True)
                try:
                    v.close()
                except Exception:
                    pass
                time.sleep(2)
    def read(self, v, img):
        tmp = []
        while True:
            t = v._recv(1)[0]
            if t == 0: break
            if t == 1:
                _, _, n = struct.unpack('>BHH', v._recv(5)); v._recv(n * 6)
            elif t == 3:
                v._recv(3); v._recv(struct.unpack('>I', v._recv(4))[0])
        v._recv(1)
        for _ in range(struct.unpack('>H', v._recv(2))[0]):
            rx, ry, rw, rh, enc = struct.unpack('>HHHHi', v._recv(12))
            d = v._recv(rw * rh * 4)
            tmp.append((Image.frombuffer('RGBX', (rw, rh), d, 'raw', 'BGRX', 0, 1).convert('RGB'), (rx, ry)))
        with self.lock:
            for tile, p in tmp:
                img.paste(tile, p)
    def send(self, fn):
        for _ in range(5):
            try:
                with self.lock:
                    return fn(self.v)
            except (Exception, SystemExit):
                time.sleep(2)
C = Conn()

def do(c):
    op = c['op']
    if op == 'shot':
        t0 = time.time(); time.sleep(0.6)
        while True:
            with self_img() as im:
                m = ImageStat.Stat(im.convert('L')).mean[0]
                if m > 1.5 or time.time() - t0 > 20:
                    im.save(c['full'])
                    im.resize((im.width // 2, im.height // 2), Image.LANCZOS).save(c['out'])
                    return 'mean %.1f age %.1fs' % (m, time.time() - C.t)
            time.sleep(0.5)
    if op == 'move':
        C.send(lambda v: v.pointer(c['x'], c['y'], 0)); return 'ok'
    if op == 'click':
        b = {'left': 1, 'right': 4}[c.get('b', 'left')]
        C.send(lambda v: v.pointer(c['x'], c['y'], 0)); time.sleep(0.6)
        C.send(lambda v: v.pointer(c['x'], c['y'], b)); time.sleep(0.12)
        C.send(lambda v: v.pointer(c['x'], c['y'], 0)); time.sleep(0.6); return 'ok'
    if op == 'down':
        C.send(lambda v: v.pointer(c['x'], c['y'], 1)); return 'ok'
    if op == 'key':
        s = [vnc_ctl.keysym(k) for k in c['k'].split('+')]
        for k in s: C.send(lambda v, k=k: v.key(k, True)); time.sleep(0.04)
        for k in reversed(s): C.send(lambda v, k=k: v.key(k, False)); time.sleep(0.04)
        return 'ok'
    if op == 'type':
        for ch in c['t']:
            k = vnc_ctl.keysym(ch)
            C.send(lambda v: v.key(k, True)); time.sleep(0.02); C.send(lambda v: v.key(k, False)); time.sleep(0.02)
        return 'ok'
    if op == 'scroll':
        b = 8 if c['d'] == 'up' else 16
        for _ in range(c['n']):
            C.send(lambda v: v.pointer(c['x'], c['y'], b)); time.sleep(0.05)
            C.send(lambda v: v.pointer(c['x'], c['y'], 0)); time.sleep(0.08)
        return 'ok'

import contextlib
@contextlib.contextmanager
def self_img():
    with C.lock:
        im = C.img.copy() if C.img else Image.new('RGB', (1920, 1080))
    yield im

class H(socketserver.StreamRequestHandler):
    def handle(self):
        try:
            r = do(json.loads(self.rfile.readline().decode('utf-8')))
        except Exception as e:
            r = 'ERR ' + repr(e)
        self.wfile.write((str(r) + '\n').encode('utf-8'))

if __name__ == '__main__':
    with socketserver.ThreadingTCPServer(('127.0.0.1', 5912), H) as s:
        s.daemon_threads = True
        s.serve_forever()
