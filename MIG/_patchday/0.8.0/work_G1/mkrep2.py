# G1 보충 기록(12-09): ui_kit 판정 파일에 절 추가 + comptest/serpen 03 한 줄 — 파일 끝 줄바꿈 꼴을 따른다
import os
REP = os.path.join('F:' + chr(92), 'claude', 'tfm2', '.claude', 'worktrees', 'counterparty-swap-mechanics-341dd8', 'mods_report')
ADD = {
('banpick_view_plus', 'RE', '2026-12-09_0.8.0-재핀판정-ui_kit.md'): """
## G1 보충 (2026-12-09 · client_db_stable 의 SCENE_TAG·LIVE_*·REPLAY_EV_* 확정 · 메인 세션 경유 요청)
요약: 셋 다 HIGH 로 확정해 고쳤다. G3 후보(게임 disp 0x1768/0x1770→0x17d0/0x17d8)는 쓰지 않았다(아래 꼴과 안 맞음).
⚠옛 값(0x13c0·0x1658·0x1738·0xcb8)은 0.8.0b 가 아니라 **0.7.x 때 이미 낡아 있었다**(0.7.4 실측값과도 다름). `play_cursor` 를 부르는 모드가 없어서 드러나지 않았던 것.
- **SCENE_TAG**: stable client_scene_kind 구현(같은 바이트 꼴을 3개 버전에서 찾음) `mov rcx,[rcx+0x68]; cmp dword [rcx],7; mov rcx,[rcx+0x38]; (borrow 검사); mov rax,[rcx+D]; sub rax,2; 룩업표`
  - 0.7.4 0x34a2d1c D=0x14b0 · 0.8.0b 0x3a637bc D=0x1970 · **0.8.0 0x3c1103c D=0x1a08** ⟹ db 로컬 **0x19f0**(게임 disp−0x18).
  - 룩업표 0x4b4f650 `[tag−2]` = (0,1,2,12,15,13,3,4,14,5,**6**,7,…) ⟹ InGame(6) 태그 = **0xc**(0.8.0b 도 0xc · 0.7.4 = 0xb) → `SCENE_TAG_INGAME` 0xb→0xc.
- **REPLAY_EV**: 이벤트 Vec<Arc<GameFrameData>>(tick 으로 인덱싱, stride 8)를 읽는 꼴 `add rax,[r8+played]; cmp rax,[r8+len]; jae; mov rcx,[r8+ptr]; mov r9,[rcx+rax*8]; lock inc [r9]` 을 전역에서 훑음.
  - DRIVE 리플레이 경로: 0.7.4 0x9f3ea0 (0xbf0/0xc70/0xc68) · 0.8.0b 0xeac9f0 (0xd28/0xda8/0xda0) · **0.8.0 0xc2b2f0 (0xd40/0xdc0/0xdb8)**.
  - ⟹ db 로컬 PTR **0xda0** · LEN **0xda8** · CAP 0xd98(PTR−8). played 0xd28 이 G3 판정과 같은 명령이라 기준 레지스터(db−0x18)가 일치함이 확인된다.
- **LIVE**: 같은 DRIVE 의 라이브 경로 0.8.0 0xc309cd `add rax,[r8+0x1cf8]; cmp rax,[r8+0x1d78]; mov rcx,[r8+0x1d70]; … lock inc`.
  - 앞의 링 0x1a68..0x1a80 이 리플레이 링 0xab0..0xac8 과 같은 꼴(GameClient 내부 played +0x2e8 · events ptr +0x360 이 리플레이 쪽과 같은 거리).
  - ⟹ db 로컬 LIVE_PLAYED **0x1ce0** · EV_PTR **0x1d58** · EV_LEN **0x1d60** · CAP 0x1d50.
  - 교차 확인: 씬 태그 0x19f0 + 8(InGame.client) + 0x2e8 = 0x1ce0 ✓. 0.8.0b 도 0x1958+8+0x2d0 = 0x1c30 = 게임 0x1c48 ✓.
- serpen 은 같은 값을 자체 상수로도 갖고 있어 함께 고쳤다: `SCENE_TAG_OFF` 0x19f0 · `LIVE_PLAYED_OFF` 0x1ce0 · `EV_PTR_OFF` 0x1d58 · `EV_LEN_OFF` 0x1d60.
  - `VIEW2_TICK_OFF`(0.6.0 부터 추정값 MED)는 확정된 라이브 played_tick 칸 0x1ce0 으로 바꿨다. 라벨 ±90 게이트는 그대로.
- dll 에 실제로 들어간 것: `play_cursor` 를 부르는 모드가 없어서 ui_kit 의 이 상수들은 dll 에 컴파일되지 않는다. serpen 자체 상수는 serpen dll 에서 0x19f0 ×1 · 0x1d58 ×2 · 0x1d60 ×2 · 0x1ce0 ×3 확인했고, 옛 0x1658·0x1738·0x1740·0xd10 은 0개다.
""",
('tfm2_comptest_unlock', '03_시행착오.md'): """- (12-09 15:5x) G3 ui_kit 확정 뒤 재빌드 확인: comptest 가 의존하는 ui_kit 파일은 `ui_kit_stable.rs`(09-17 이후 변경 없음) 하나뿐이라 dll 은 바뀌지 않았다(cargo 0.02s no-op · SHA 그대로).
""",
('tfm2_elemental_serpen', '03_시행착오.md'): """- (12-09 15:53) **재빌드 사유**: G3 의 ui_kit(client_db `OFF_REPLAY_PLAYED` 0xd28)와 G1 보충(씬 태그 0x19f0·InGame 0xc·라이브/리플레이 이벤트)을 반영. serpen 자체 라이브 커서 상수 4개도 0.7.x 부터 낡아 있었다 — 씬 태그가 어긋나 라이브 정밀 커서 경로가 통째로 꺼져 있었던 것(추정, 인게임 미확인).
""",
}
for parts, text in ADD.items():
    p = os.path.join(REP, *parts)
    b = open(p, 'rb').read()
    head = text.strip().splitlines()[0].encode('utf-8')
    if head in b.replace(b'\r\n', b'\n'):
        print('skip', p); continue
    assert not [c for c in text if ord(c) < 32 and c not in '\n\t']
    eol = b'\r\n' if b.endswith(b'\r\n') else b'\n'
    open(p, 'wb').write(b + text.lstrip('\n' if parts[-1].startswith('0') else '').encode('utf-8').replace(b'\n', eol))
    print('appended', p, eol)
