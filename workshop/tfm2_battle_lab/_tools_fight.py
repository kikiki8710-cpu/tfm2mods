# -*- coding: utf-8 -*-
"""창작마당용: 리플레이에서 한타 장면을 찾아 확대해서 찍기 (2026-11-27).
전투 재생기 _tmp\shots\s2.py 의 한타 찾기를 옮김. 사용: python -u -X utf8 _tools_fight.py <URL> <줄 번호>"""
import json, os, subprocess, sys, time, urllib.request
sys.path.insert(0, r'F:\claude\tfm2mods\tfm2_battle_lab\_tmp\shots')
import cdp
from cdp import js, shot

PORT = 9343
URL, ROW = sys.argv[1], int(sys.argv[2])
D = r'F:\claude\tfm2mods\workshop\tfm2_battle_lab\raw'


def start(w=1600, h=900):
    pr = subprocess.Popen([cdp.EDGE, '--headless=new', '--remote-debugging-port=%d' % PORT, r'--user-data-dir=F:\cache\bl_shot_profile_ws2',
                           '--window-size=%d,%d' % (w, h), '--hide-scrollbars', '--no-first-run', 'about:blank'])
    for _ in range(60):
        try:
            tabs = json.loads(urllib.request.urlopen('http://127.0.0.1:%d/json' % PORT, timeout=2).read())
            pg = [t for t in tabs if t['type'] == 'page'][0]
            w_ = cdp.WS(pg['webSocketDebuggerUrl'])
            w_.call('Emulation.setDeviceMetricsOverride', width=w, height=h, deviceScaleFactor=1, mobile=False)
            return pr, w_
        except Exception:
            time.sleep(0.5)
    raise SystemExit('Edge 연결 실패')


FIND = r'''(() => {
  const n = V.run.off.length; let best = null;
  for (let i = Math.floor(n * 0.2); i < n * 0.75; i += 20) {
    const f = frame(i), cs = f.es.filter(e => e.kind === 0 && e.alive && e.hp > 0);
    for (const c of cs) {
      const near = cs.filter(e => Math.hypot(e.x - c.x, e.y - c.y) < 110000);
      const t0 = near.filter(e => e.team === 0).length, t1 = near.length - t0;
      const mid = Math.abs(c.x - c.y) < 250000 && c.x > 200000 && c.x < 760000; const sc = Math.min(t0, t1) * 10 + near.length + (mid ? 15 : 0);
      if (!best || sc > best.sc) best = { sc, i, x: near.reduce((a, e) => a + e.x, 0) / near.length, y: near.reduce((a, e) => a + e.y, 0) / near.length, id: c.id, t0, t1 };
    }
  }
  return best;
})()'''
p, ws = start()
try:
    ws.call('Page.navigate', url=URL)
    time.sleep(5)
    print('줄:', js(ws, "document.querySelectorAll('#tab-replay tr.pick')[%d].textContent" % ROW), flush=True)
    js(ws, "document.querySelector('#rtrace').checked = true")
    t0 = time.time()
    js(ws, "document.querySelectorAll('#tab-replay tr.pick')[%d].click()" % ROW)
    time.sleep(2)
    while not js(ws, "document.querySelector('#busy').hidden"):
        time.sleep(1)
    print('계산 %.0f초' % (time.time() - t0), flush=True)
    b = js(ws, FIND)
    print(b, flush=True)
    i = b['i'] - 10
    js(ws, "gotoTick(V.run.tick[%d])" % i)
    js(ws, "V.sel = V.run.entPl[%d]" % b['id'])
    js(ws, "document.querySelectorAll('#rngs input')[0].checked = true; document.querySelectorAll('#rngs input')[3].checked = true")
    js(ws, "V.zoom = V.zoom * 2.3; V.cx = mp(%f); V.cy = mp(%f)" % (b['x'], b['y']))
    for k in (0, 40, 90, 150):
        js(ws, "gotoTick(V.run.tick[%d])" % (i + k))
        time.sleep(1.3)
        shot(ws, os.path.join(D, 'fight_%d_%d.png' % (ROW, k)))
finally:
    p.terminate()
