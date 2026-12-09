# G3 0.8.0 정식 — 03_시행착오 절 추가 + 02 검증 항목(워크트리 mods_report) · LF 원본 유지
import os
W = os.path.join('F:' + chr(92), 'claude', 'tfm2', '.claude', 'worktrees', 'counterparty-swap-mechanics-341dd8', 'mods_report')
ADD03 = {
'banpick_view_plus': '''
## [2026-12-09 / 0.8.0 정식] 게임 layout 에 `#pending_pick` 이 생겼다(선택 확인) + 씬 높은 영역 +0x48
- 증상(정적): 게임 번들 banpick/layout 이 70818→72937B. 노드 차집합 = `header` 아래 `#pending_pick`(icon_slot/icon · name · confirm · cancel · timer). exe 가 `header.pending_pick.*` 를 찾는다. 모드 layout.ui 는 전체 오버라이드라 이 노드가 없었다.
- 조치: 게임 원본 블록 99줄을 #desc 뒤·#next_turn 앞에 그대로 이식(좌표도 원본). 주석은 .ui 문법 미확인이라 넣지 않았다.
- 같은 회차: showcase FX_SET 의 blue team id 를 씬+0x410 에서 읽던 것이 0x458 로(게임 `mov rax,[rcx+0x458]`). 드래프트 씬 낮은 영역 +0x18 · 높은 영역 +0x48 이동은 ui_kit draft_scene 과 같은 원인. 28 RVA 는 엔진값 그대로 맞았다(IMG_COLOR 콜슬롯 확인).
- 교훈: **패치마다 번들 layout sha1 비교 → 바뀌면 노드 차집합**(0.8.0b `#broadcast_skip` 에 이어 두 번째). 화면 기능이 추가된 패치노트(선택 확인 등)는 거의 항상 layout 노드를 동반한다.
''',
'tfm2_level_cap': '''
## [2026-12-09 / 0.8.0 정식] UI_CMP 엔진 FAIL — 방법②로 바로 확정 · LEN_LOAD 베이스 r14 유지
- 엔진이 RVA_UI_CMP 를 FAIL, 정렬값 0xd26f2b 를 방법②(.text 전수 `cmp r,[reg+0xd10]` · 스택 제외) 유일 1건으로 확정. LEN_LOAD 0x1bce2ca 는 엔진값=방법① 유일, `49 8b 96 10 0d 00 00` 그대로(r14) → ORIG_LEN_LOAD·스텁 무수정.
- 실수 1: 사이트 스캐너가 명령 경계를 1B 어긋나게 보고했다 → 디스어셈으로 진짜 명령 시작을 확인한 뒤 판정.
- 교훈: 0.8.0b 교훈(엔진 불신·방법①② 양쪽 실행)이 그대로 통했다. 스캐너 주소는 항상 디스어셈 경계로 재확인.
''',
'tfm2_champion_exclude': '''
## [2026-12-09 / 0.8.0 정식] 클론 2 — callee 로 가름 · AVAIL +0xe8
- HOOK_RVA 0x226e0d0(엔진값). 형제 0x226c5c0 은 다른 callee(0x22ead20)를 부르고, 우리 쪽은 구 callee 의 skel 짝 0x360a5b0 을 부른다. 진입 17B 동일.
- ClientDatabase 출시분 챔피언 Vec 0xefd8→0xf0c0(+0xe8). 놓치면 avail 판정이 빈 목록/쓰레기를 읽는다.
- 교훈: ClientDatabase 로컬 오프셋은 RVA 매니페스트 밖이라 check PASS 로 안 잡힌다 — dm 전역 disp 쌍으로 매 패치 확인.
''',
'tfm2_champ_pos_lock': '''
## [2026-12-09 / 0.8.0 정식] POS_MASK 프레임만 0xb0→0xd0 · 씬 +0x48 · 선택 확인 경로
- POS_MASK 엔진값 0x16bae80 은 바이트가 달라 「검증 필요」였다. adiff 차이는 프레임(sub rsp 0xb0→0xd0 · xmm 저장 슬롯 · 인자 사본 1곳)뿐이고 진입 판정 시퀀스 동일 → 맞음. 명령 경계 13B 그대로 → PROL_POS_MASK byte9 만 고침(0.8.0b 의 13B 교훈 유지).
- SELECT_SWAP 진입 `cmp byte [rcx+0x4c9],0` → PROL byte6 0x81→0xc9 · OFF_SENT 0x4c6 · readable 0x4d8. AVAIL cap/len 0xf0c0/0xf0d0. 규칙 영역(0x730/0x743/0x74a)은 불변 — 근거 클로저의 skel 짝에서 disp 그대로.
- 패치노트 「선택 확인」: 설정 ON 이면 PICK_CLICK 이 대기 저장만 하고 새 확정 처리(0x32b56c0)가 송신한다. 우리 진입 차단은 대기 전이라 유효(추정). 대기 후 차단 집합이 바뀌는 경우는 확정 처리를 훅하지 않아 통과 — 인게임 확인 후 필요하면 다음 과제.
- 교훈: 프롤로그 상수가 있는 엔트리는 「엔진값 바이트 다름」이어도 adiff 가 프레임 크기만이면 프롤로그 즉치만 고치면 된다 — 명령 경계 재확인은 필수.
''',
}
ADD02 = {
'banpick_view_plus': '| 28 | 0.8.0 「선택 확인」 ON 에서 픽 클릭 → 헤더에 대기 챔프·확정·취소·타이머가 보이고 확정 시 픽됨(모드 layout 에 이식한 `#pending_pick` · 겹침 없음) · 0.8.0 | 옵션 선택 확인 ON → 밴/픽 | ⬜ 미검증 |\n',
'tfm2_champ_pos_lock': '| 20 | 0.8.0 「선택 확인」 ON 에서 회색(금지) 챔프 클릭이 대기 단계로도 안 들어감 · 허용 챔프는 대기→확정 정상 | 옵션 선택 확인 ON → 내 픽 차례에 회색 카드 클릭 | ⬜ 미검증 |\n',
}
for m, s in ADD03.items():
    p = os.path.join(W, m, '03_시행착오.md')
    d = open(p, 'rb').read()
    assert b'2026-12-09 / 0.8.0 \xec\xa0\x95\xec\x8b\x9d' not in d, m
    if not d.endswith(b'\n'): d += b'\n'
    open(p, 'wb').write(d + s.encode('utf-8'))
    print('03', m)
# 02 검증표: 표의 마지막 행 뒤에 삽입(섹션 제목으로 위치 찾기)
for m, row in ADD02.items():
    p = os.path.join(W, m, '02_구현정보.md')
    L = open(p, 'rb').read().decode('utf-8').split('\n')
    h = next(i for i, l in enumerate(L) if l.startswith('## ') and '검증 항목' in l)
    j = h + 1
    while j < len(L) and not L[j].startswith('|'): j += 1
    while j < len(L) and L[j].startswith('|'): j += 1
    L.insert(j, row.rstrip('\n'))
    open(p, 'wb').write('\n'.join(L).encode('utf-8'))
    print('02', m, 'row at', j + 1, 'prev:', L[j - 1][:40])
for m in list(ADD03) :
    for f in ('03_시행착오.md', '02_구현정보.md'):
        t = open(os.path.join(W, m, f), encoding='utf-8').read()
        bad = [c for c in t if ord(c) < 32 and c not in '\n\t\r']
        if bad: print('CTL', m, f, len(bad))
