# G1 보충(12-09): serpen 자체 라이브 커서 상수 — ui_kit client_db 와 같은 판정(client_scene_kind 0x3c11020 · DRIVE 라이브 경로 0xc309cd)
import os
P = os.path.join('F:' + chr(92), 'claude', 'tfm2mods', 'tfm2_elemental_serpen', 'src', 'lib.rs')
S = [
 ("const LIVE_PLAYED_OFF: usize = 0x1658;  // ★0.6.3", "const LIVE_PLAYED_OFF: usize = 0x1ce0;  // ★0.8.0 HIGH(G1 보충 12-09) = cdb::OFF_LIVE_PLAYED · DRIVE 라이브 0xc309cd `add rax,[r8+0x1cf8]` // ★0.6.3"),
 ("const VIEW2_TICK_OFF: usize = 0x16f0;  // ★0.6.3", "const VIEW2_TICK_OFF: usize = 0x1ce0;  // ★0.8.0(G1 보충) 추정값 폐기 → 확정 라이브 played_tick(LIVE_PLAYED_OFF)과 같은 칸 · 라벨 ±90 게이트 유지 // ★0.6.3"),
 ("const EV_PTR_OFF: usize = 0x1738;  // ★0.6.3", "const EV_PTR_OFF: usize = 0x1d58;  // ★0.8.0 HIGH(G1 보충) 게임 [r8+0x1d70] // ★0.6.3"),
 ("const EV_LEN_OFF: usize = 0x1740;  // ★0.6.3", "const EV_LEN_OFF: usize = 0x1d60;  // ★0.8.0 HIGH(G1 보충) 게임 [r8+0x1d78] // ★0.6.3"),
 ("const SCENE_TAG_OFF: usize = 0x13c0;  // ★0.6.3", "const SCENE_TAG_OFF: usize = 0x19f0;  // ★0.8.0 HIGH(G1 보충) client_scene_kind 0x3c11020 `mov rax,[rcx+0x1a08]` · InGame 태그 0xc(cdb::SCENE_TAG_INGAME) // ★0.6.3"),
]
b = open(P, 'rb').read()
for o, n in S:
    assert b.count(o.encode()) == 1, o
    b = b.replace(o.encode(), n.encode())
open(P, 'wb').write(b); print('ok', len(S))
