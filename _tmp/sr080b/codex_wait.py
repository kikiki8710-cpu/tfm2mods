# -*- coding: utf-8 -*-
"""codex_wait: Codex 세션이 턴을 끝내지 않고 다음 지시를 기다리게 하는 우편함 (2026-11-02, Claude 작성 · 유저 지시).

왜: Codex 가 과제를 끝내고 턴을 마치면 세션이 비워지고 Codex 앱이 권한을 가져가 버린다.
    → 할 일이 없을 때도 턴을 끝내지 말고 이 명령을 반복 실행해 새 지시를 기다린다.

python -X utf8 codex_wait.py [--minutes N]   새 지시가 올 때까지 최대 N분(기본 10) 기다린다.
    새 지시가 있으면 내용을 출력하고 done\ 으로 옮긴 뒤 종료코드 0.
    N분 동안 없으면 「NO_MESSAGE」 출력 · 종료코드 3 → 다시 실행할 것.
    --minutes 0 = 지금 있는지만 확인하고 바로 끝남(진행기 감시 중 상태 확인 때 같이 쓴다).
python -X utf8 codex_wait.py --send "지시 내용"   우편함에 새 지시를 넣는다(유저·Claude 용).

우편함: codex_inbox\new\*.txt(새 지시, UTF-8) → 읽으면 codex_inbox\done\ 으로 옮김.
보고함: codex_inbox\outbox.md (Codex 가 큰 단계마다 한 줄씩 덧붙임).
"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
BOX = os.path.join(HERE, 'codex_inbox')
NEW, DONE = os.path.join(BOX, 'new'), os.path.join(BOX, 'done')

def pending():
    try:
        return sorted(f for f in os.listdir(NEW) if f.endswith('.txt'))
    except FileNotFoundError:
        return []

def take():
    msgs = []
    for f in pending():
        p = os.path.join(NEW, f)
        try:
            text = open(p, encoding='utf-8-sig').read().strip()
        except OSError:
            continue          # 쓰는 중일 수 있다 — 다음 확인 때 다시
        os.replace(p, os.path.join(DONE, f))
        msgs.append((f, text))
    return msgs

def main():
    os.makedirs(NEW, exist_ok=True); os.makedirs(DONE, exist_ok=True)
    if '--send' in sys.argv:
        text = sys.argv[sys.argv.index('--send') + 1]
        name = time.strftime('%Y%m%d_%H%M%S') + '.txt'
        tmp = os.path.join(BOX, name + '.part')
        open(tmp, 'w', encoding='utf-8').write(text + '\n')
        os.replace(tmp, os.path.join(NEW, name))      # 다 쓴 뒤 옮겨서 반쯤 쓴 파일을 읽지 않게
        print('보냄', name); return 0
    minutes = float(sys.argv[sys.argv.index('--minutes') + 1]) if '--minutes' in sys.argv else 10.0
    end = time.time() + minutes * 60
    while True:
        msgs = take()
        if msgs:
            for f, text in msgs:
                print('===== 새 지시 %s =====' % f)
                print(text)
            print('===== 끝 — 이 지시를 수행한 뒤, 턴을 끝내지 말고 다시 codex_wait.py 로 대기할 것 =====')
            return 0
        if time.time() >= end:
            print('NO_MESSAGE %s — 새 지시 없음. 턴을 끝내지 말고 다시 실행할 것.' % time.strftime('%H:%M:%S'))
            return 3
        time.sleep(min(10, max(0.0, end - time.time())))

if __name__ == '__main__':
    sys.exit(main())
