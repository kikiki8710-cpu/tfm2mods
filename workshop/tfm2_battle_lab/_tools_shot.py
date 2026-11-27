# -*- coding: utf-8 -*-
"""창작마당용 전투 재생기 영어 화면 찍기 (2026-11-27 · v0.1.3).
전투 재생기 쪽 Edge 헤드리스 CDP 도구(tfm2_battle_lab\_tmp\shots\cdp.py)를 그대로 쓴다.
사용: python -X utf8 _tools_shot.py http://127.0.0.1:<포트>/"""
import os, sys, time
sys.path.insert(0, r'F:\claude\tfm2mods\tfm2_battle_lab\_tmp\shots')
import json, subprocess, urllib.request
import cdp
from cdp import js, shot

PORT = 9343  # cdp.py 의 9333 은 지난 실행이 남긴 소켓이 잡고 있어 피함(11-27)


def start(w=1600, h=900):
    pr = subprocess.Popen([cdp.EDGE, '--headless=new', '--remote-debugging-port=%d' % PORT, r'--user-data-dir=F:\cache\bl_shot_profile_ws',
                           '--window-size=%d,%d' % (w, h), '--hide-scrollbars', '--no-first-run', 'about:blank'])
    for _ in range(60):
        try:
            tabs = json.loads(urllib.request.urlopen('http://127.0.0.1:%d/json' % PORT, timeout=2).read())
            pg = [t for t in tabs if t['type'] == 'page'][0]
            w_ = cdp.WS(pg['webSocketDebuggerUrl'])
            w_.call('Emulation.setDeviceMetricsOverride', width=w, height=h, deviceScaleFactor=1, mobile=False)
            print('Edge 연결', flush=True)
            return pr, w_
        except Exception:
            time.sleep(0.5)
    raise SystemExit('Edge 디버그 포트 연결 실패')


URL = sys.argv[1]
D = os.path.join(r'F:\claude\tfm2mods\workshop\tfm2_battle_lab', 'raw')
os.makedirs(D, exist_ok=True)
P = lambda n: os.path.join(D, n)
p, ws = start()
KO = r'''(() => { const l = []; const w = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT); for (let n; (n = w.nextNode());) { const t = n.nodeValue.trim(); if (/[가-힣]/.test(t) && n.parentElement && n.parentElement.offsetParent !== null) l.push(t.slice(0, 60)); } return [...new Set(l)].slice(0, 15); })()'''


def wait_idle():
    time.sleep(1.5)
    while not js(ws, "document.querySelector('#busy').hidden"):
        time.sleep(1)


def btn(text):
    return js(ws, "(() => { const b = [...document.querySelectorAll('button')].find(b => b.textContent.trim() === %r); if (!b) return false; b.click(); return true; })()" % text)


try:
    # 기본 언어 확인: 저장된 언어를 지우고 열면 영어여야 한다
    ws.call('Page.navigate', url=URL)
    time.sleep(2)
    js(ws, "localStorage.removeItem('bl_lang')")
    ws.call('Page.navigate', url=URL)
    time.sleep(5)
    for _ in range(60):
        if js(ws, "document.querySelectorAll('#tab-replay tr.pick').length"):
            break
        time.sleep(1)
    print('기본 언어:', js(ws, "document.documentElement.lang"), js(ws, "document.querySelector('#lang').value"))
    # 리플레이: 팀 이름에 한글이 없는 경기를 고른다
    idx = js(ws, "[...document.querySelectorAll('#tab-replay tr.pick')].findIndex(r => !/[가-힣]/.test(r.textContent) && /EU|CN/.test(r.textContent))")
    print('고른 경기 줄:', idx, js(ws, "document.querySelectorAll('#tab-replay tr.pick')[%d].textContent" % idx))
    js(ws, "document.querySelector('#rtrace').checked = true")
    js(ws, "document.querySelectorAll('#tab-replay tr.pick')[%d].click()" % idx)
    wait_idle()
    total = js(ws, "V.run ? V.run.off.length : 0")
    print('틱 수:', total)
    for t in (4500, 9000, 13500, 18000, 22500):
        if t >= total:
            break
        js(ws, "gotoTick(%d)" % t)
        js(ws, "document.querySelectorAll('#rngs input')[0].checked = true")
        js(ws, "(() => { const b = document.querySelector('#players .pl, #players button, #players div[data-i]'); if (b) b.click(); })()")
        time.sleep(1.2)
        shot(ws, P('replay_%d.png' % t))
    print('남은 한국어(리플레이):', js(ws, KO))
    js(ws, "document.querySelector('[data-tab=custom]').click()")
    time.sleep(1)
    js(ws, "document.querySelectorAll('#tab-custom details').forEach(d => d.open = true)")
    time.sleep(0.5)
    shot(ws, P('custom.png'))
    js(ws, "document.querySelector('[data-tab=skill]').click()")
    time.sleep(1)
    btn('Place on the map')
    time.sleep(2)
    shot(ws, P('skill_place.png'))
    btn('Done placing')
    btn('Run')
    wait_idle()
    for t in (240, 400):
        js(ws, "gotoTick(%d)" % t)
        time.sleep(1)
        shot(ws, P('skill_run_%d.png' % t))
    js(ws, "document.querySelector('[data-tab=rules]').click()")
    time.sleep(1)
    js(ws, "(() => { const q = document.querySelector('#tab-rules input'); q.value = 'archer'; q.oninput(); })()")
    time.sleep(1.2)
    shot(ws, P('rules.png'))
    js(ws, "document.querySelector('#modsBtn').click()")
    time.sleep(1)
    shot(ws, P('mods.png'))
    print('남은 한국어(마지막):', js(ws, KO))
finally:
    p.terminate()
