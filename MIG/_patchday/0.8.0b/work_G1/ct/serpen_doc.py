import io
W='F:/claude/tfm2/.claude/worktrees/counterparty-swap-mechanics-341dd8/mods_report/tfm2_elemental_serpen/'
re_add = '''

## 추가(G1 메인 · 2026-12-02 · 메인 세션 전달 「ui_kit client_db play_cursor 계열은 serpen 이 판정」 처리)
- serpen `capture_live_from_db` 는 ui_kit `cdb::OFF_GAME_VIEW`·`cdb::OFF_REPLAY_PLAYED` 를 직접 쓴다. G3(ui_kit)는 미판정으로 남겼다.
- 0.7.4 값은 맞는 값이었다: game disp 0x960(db 0x948 = RcBox+0x18 기준) = game_view Option, 0x948+0x290(VIEW_TICK_REL) = 0xbd8 = REPLAY_PLAYED. 위 「재생 커서 5종」(SCENE_TAG_OFF·LIVE_PLAYED_OFF·EV_*·VIEW2_TICK_OFF, serpen 로컬 상수)과는 별개다.
- **OFF_GAME_VIEW 0x948 → 0xa40 (HIGH)**: ClientDatabase borrow_mut 사용처 0x976bf0↔0xe28910(head 짝) 에서 `mov qword [rax+0x10],-1; … lea rcx,[rax+0x960]; mov [rbx+..],rcx; call` ↔ `lea rcx,[rax+0xa58]` 같은 꼴 + 신 `cmp dword ptr [rax+0xa58],-1`(Option None 판정). 신 exe 의 `cmp dword [x+0xa58],-1` 25곳(구 `[x+0x960]` 23곳).
- **OFF_REPLAY_PLAYED 0xbd8 → 0xd10 (추정 MED)**: = GAME_VIEW 0xa40 + view.played_tick 0x2d0(VIEW_TICK_REL 0x290→0x2d0, RENDER_STEP 6/6). 0.7.4 항등식 0x948+0x290=0xbd8 에 기댄 도출이고 쓰기 명령 직접 대조는 못 했다(G3 후보 0xe18 은 rbx=스택 프레임 변위라 채택 안 함).
- ★안전장치(serpen lib.rs): ① game_view None 판정을 게임과 같이 **하위 dword** −1 비교로(구 코드는 u64 전체 비교) ② REPLAY_PLAYED 값은 이 프레임 렌더스텝 정밀값(PLAYED_SRC 8)이 있으면 덮어쓰지 않고, 1e7 미만일 때만 받는다. → 0xd10 추정이 틀려도 색/버프 표시는 렌더스텝·game_time 라벨 값을 쓴다.
- 고친 파일: `F:\\claude\\tfm2mods\\ui_kit\\client_db_stable.rs`(2줄 · ui_kit 공용 — 이 두 상수의 다른 소비처 = ui_kit `play_cursor()` 뿐이고 호출 모드 없음) · serpen `src\\lib.rs` capture_live_from_db 6줄.
'''
p=W+'RE/2026-12-02_0.8.0b-재핀판정.md'
s=io.open(p,encoding='utf-8').read(); io.open(p,'w',encoding='utf-8',newline='').write(s.rstrip('\n')+re_add)
t_add = '''
- **ui_kit 공용 상수도 「쓰는 모드」가 판정해야 한다.** client_db 의 GAME_VIEW·REPLAY_PLAYED 는 ui_kit 에 있지만 소비처는 serpen 뿐이라 ui_kit 묶음(G3)이 미판정으로 넘겼다. 0.8.0b 에선 앱 씬 태그(6→7)가 고쳐져 client_db 가 다시 살아나므로, 낡은 GAME_VIEW 로 None 판정이 틀리면 매 프레임 PLAYED_TICK 이 쓰레기로 덮일 수 있었다. GAME_VIEW 0xa40 확정 + REPLAY_PLAYED 0xd10(추정) + 렌더스텝 값 우선 가드로 막았다.
'''
p=W+'03_시행착오.md'
s=io.open(p,encoding='utf-8').read(); io.open(p,'w',encoding='utf-8',newline='').write(s.rstrip('\n')+'\n'+t_add)
for p in (W+'RE/2026-12-02_0.8.0b-재핀판정.md', W+'03_시행착오.md'):
    s=io.open(p,encoding='utf-8').read(); print(p, [hex(ord(c)) for c in s if ord(c)<32 and c not in '\n\r\t'][:5], s.count('claude'+chr(92)+'tfm2mods'))
