"""tfm2_ingame_lab 0.8.0 RVA 밖 수정(구조체 오프셋·가드 바이트·호출부 rel32). 바이트 치환 · 각 치환 정확히 1회 확인.
사용: python -X utf8 edit_igl.py <tfm2_ingame_lab 루트> [--write]"""
import os, sys

ROOT = sys.argv[1]
WRITE = '--write' in sys.argv

E = {
 'src/arena_native.rs': [
  ("const DRAW_STATE: usize = 0x590;\n", "const DRAW_STATE: usize = 0x4120;\n"),
  ("const DRAW_SIZE: usize = 0x440;\n", "const DRAW_SIZE: usize = 0x458;\n// 0.8.0: 데모 출력 안 sim 위치 = +0x460(BUILD_DEMO: mov r8d,0x458 memcpy 뒤 add rcx,0x460 · 0x1e10 memcpy) — 구 = DRAW_SIZE 바로 뒤\nconst DEMO_SIM: usize = 0x460;\n"),
  ("const SIM: usize = 0x2c50;\n", "const SIM: usize = 0x30;\n"),
  ("const TITLE_SCENE: usize = 0x1e630;\n", "const TITLE_SCENE: usize = 0x267f8;\n"),
  ("const PLAYBACK_LIMIT: usize = 0x4aa8;\n", "const PLAYBACK_LIMIT: usize = 0x4100;\n"),
  ("const TITLE_VIEW_OPTIONS: usize = 0x9b0;\n", "const TITLE_VIEW_OPTIONS: usize = 0x4558;\n"),
  ("const W_SEED: usize = 0x143c8;\n", "// 0.8.0: World 시드·틱 Δ+0x18(moba vt +0x20/+0x28/+0x2c0/+0x2c8 게터 · 0x143e0/0x143e8) · GameSetting 0x1578 그대로(BUILD_DEMO memcpy)\nconst W_SEED: usize = 0x143e0;\n"),
  ("const W_TICK: usize = 0x143d0;\n", "const W_TICK: usize = 0x143e8;\n"),
  ("const PLAYER_COOLDOWN: usize = 0x8f0;\n", "// 0.8.0: Player 필드 Δ+0xc0(EXPERIENCE 9쌍 0x888..0x920 -> 0x948..0x9e0 · SIM_STEP 0x880->0x940·0x910->0x9d0) -> 쿨다운 0x9b0\nconst PLAYER_COOLDOWN: usize = 0x9b0;\n"),
  ("const VIEW_TICK: usize = 0x2d0;\n", "// 0.8.0: view Δ+0x18(DRAW_UPDATE offsets_shifts 18쌍 · 0x2d0->0x2e8 · 0x120->0x138). 개체(Entity) 오프셋은 그대로(시전 개시 3함수 명령·변위 동일)\nconst VIEW_TICK: usize = 0x2e8;\n"),
  ("const VIEW_CAMERA: usize = 0x120;\n", "const VIEW_CAMERA: usize = 0x138;\n"),
  ("struct Demo([u8; DRAW_SIZE + SIM_SIZE]);", "struct Demo([u8; DEMO_SIM + SIM_SIZE]);"),
  ("Box::new(Demo([0; DRAW_SIZE + SIM_SIZE]))", "Box::new(Demo([0; DEMO_SIM + SIM_SIZE]))"),
  ("std::ptr::copy_nonoverlapping(demo.0.as_ptr().add(DRAW_SIZE), controller as *mut u8, SIM_SIZE);",
   "std::ptr::copy_nonoverlapping(demo.0.as_ptr().add(DEMO_SIM), controller as *mut u8, SIM_SIZE);"),
  ("Simulation::from_controller(base, demo_view + DRAW_SIZE)", "Simulation::from_controller(base, demo_view + DEMO_SIM)"),
  ("drop_title_pair(base, demo_view, demo_view + DRAW_SIZE);", "drop_title_pair(base, demo_view, demo_view + DEMO_SIM);"),
  (r'b"\x49\x8b\x86\xa8\x4a\x00\x00"; // 0.8.0b: mov rax,[r14+0x4aa8](재생 한도 · 구 +0x4928)',
   r'b"\x49\x8b\x84\x24\x00\x41\x00\x00"; // 0.8.0: mov rax,[r12+0x4100](재생 한도 · 8B SIB · 0.8.0b = 49 8b 86 a8 4a 00 00)'),
  (r'(BUILD_DEMO, &b"\x55\x41\x57\x41\x56\x41\x55\x41\x54\x56\x57\x53\xb8\xa8\xc2\x01\x00"[..]),',
   r'(BUILD_DEMO, &b"\x55\x41\x57\x41\x56\x41\x55\x41\x54\x56\x57\x53\xb8\x78\xc3\x01\x00"[..]),'),
  (r'(DROP_DRAW_STATE, &b"\x55\x41\x57\x41\x56\x56\x57\x53\x48\x83\xec\x48"[..]),',
   r'(DROP_DRAW_STATE, &b"\x55\x41\x57\x41\x56\x56\x57\x53\x48\x83\xec\x58"[..]),'),
  (r'(MODDED_ROSTER, &b"\x55\x41\x57\x41\x56\x41\x55\x41\x54\x56\x57\x53\xb8\x88\x1d\x00\x00"[..]),',
   r'(MODDED_ROSTER, &b"\x55\x41\x57\x41\x56\x41\x55\x41\x54\x56\x57\x53\xb8\xc8\x1d\x00\x00"[..]),'),
  ("// 0.8.0b 입구 바이트(신 exe 실측)", "// 0.8.0 입구 바이트(신 exe 실측 · G2 guards.py): BUILD_DEMO 스택 0x1c2a8->0x1c378 · DROP_DRAW_STATE sub rsp 0x48->0x58 · MODDED_ROSTER 0x1d88->0x1dc8 · DROP_SIM·EXPERIENCE 그대로\n        // (이전) 0.8.0b 입구 바이트(신 exe 실측)"),
  (r'b"\xe8\x52\x1c\x09\x00"', r'b"\xe8\x0b\xad\xf7\xff"'),
  (r'b"\xe8\x05\xaf\xd1\x01"', r'b"\xe8\x05\x84\x2d\x01"'),
  (r'b"\xe8\x54\x12\xbd\x01"', r'b"\xe8\x64\x27\x6a\x01"'),
  (r'b"\xe8\x5d\x11\x0e\x00"', r'b"\xe8\x4d\x3a\x0e\x00"'),
  (r'b"\xe8\xdd\x0c\x0e\x00"', r'b"\xe8\xcd\x35\x0e\x00"'),
  (r'b"\xe8\x54\xa5\xfb\xff"', r'b"\xe8\x74\x98\xfb\xff"'),
  (r'b"\xe8\xfe\xa0\xfb\xff"', r'b"\xe8\x1e\x94\xfb\xff"'),
  (r'b"\xe8\x59\x01\x2e\x01"', r'b"\xe8\x34\x66\xc3\x00"'),
  (r'b"\xe8\x07\x01\xc8\xff"', r'b"\xe8\x25\x5c\x3b\x00"'),
  ("// 0.8.0b: 기대 바이트 = 신 exe 호출부 실측", "// 0.8.0: 기대 바이트 = 0.8.0 exe 호출부 실측(G2 guards.py · 분기 2개·skip 7B 는 그대로). (이전) 0.8.0b: 기대 바이트 = 신 exe 호출부 실측"),
 ],
 'src/native_replay.rs': [
  ("const PAUSE_STACK: usize = 0x2a40;", "const PAUSE_STACK: usize = 0x2b20; // 0.8.0: 핸들러 변위 0x2a48->0x2b30(len +0x10)"),
  ("const REPLAY_MAP: usize = 0xf7f8;", "const REPLAY_MAP: usize = 0xf8e0; // 0.8.0: ClientData 뒤쪽 Δ+0xe8(짝 함수 4개 0xf7c8/0xf7d0/0xf7e0/0xf7f8 -> 0xf8b0/0xf8b8/0xf8c8/0xf8e0)"),
  ("const MATCH_MAP: usize = 0xf7c8;", "const MATCH_MAP: usize = 0xf8b0;"),
  ("const REPLAY_BUCKET: usize = 0x360;", "const REPLAY_BUCKET: usize = 0x370; // 0.8.0: 키 8 + MRD 0x368"),
  ("let flags = native::word(value + 0x350)?;", "let flags = native::word(value + 0x360)?; // 0.8.0: MRD 전 필드 +0x10"),
  ("let (blue, red) = (native::word(value + 0x330)?, native::word(value + 0x338)?);", "let (blue, red) = (native::word(value + 0x340)?, native::word(value + 0x348)?);"),
  ("text(native::word(value + 0x68)?, native::word(value + 0x70)?)", "text(native::word(value + 0x78)?, native::word(value + 0x80)?)"),
  (r'b"\xe8\x37\xfb\x20\x00\x90\x48\x83\xbd\x40\x1e\x00"', r'b"\xe8\xc7\x6a\x47\xff\x90\x48\x83\xbd\x50\x1e\x00"'),
 ],
 'src/replay.rs': [
  ("const REPLAY_SIZE: usize = 0x358;", "const REPLAY_SIZE: usize = 0x368; // 0.8.0: MRD 머리에 0x10 필드가 새로 생겨 전 필드 +0x10(clone 0x31d2990 · 선수 0x270 그대로)"),
  ("const SEED_OFFSET: usize = 0x340;", "const SEED_OFFSET: usize = 0x350;"),
  ("let blue = word(&bytes, 0x38);", "let blue = word(&bytes, 0x48);"),
  ("let red = word(&bytes, 0x50);", "let red = word(&bytes, 0x60);"),
  ("id: word(&bytes, 0x328),", "id: word(&bytes, 0x338),"),
  ("tick: word(&bytes, 0x348),", "tick: word(&bytes, 0x358),"),
  ("brief: bytes[0x351],", "brief: bytes[0x361],"),
  ("version: read_string(&bytes, 0x68)?,", "version: read_string(&bytes, 0x78)?,"),
  ("blue_team: word(&bytes, 0x330),", "blue_team: word(&bytes, 0x340),"),
  ("red_team: word(&bytes, 0x338),", "red_team: word(&bytes, 0x348),"),
  ("blue: read_roster(blue, word(&bytes, 0x40))?,", "blue: read_roster(blue, word(&bytes, 0x50))?,"),
  ("red: read_roster(red, word(&bytes, 0x58))?,", "red: read_roster(red, word(&bytes, 0x68))?,"),
 ],
}

bad = 0
for rel, subs in E.items():
    p = os.path.join(ROOT, *rel.split('/'))
    raw = open(p, 'rb').read()
    crlf = b'\r\n' in raw
    s = raw.decode('utf-8')
    for old, new in subs:
        if crlf:
            old, new = old.replace('\n', '\r\n'), new.replace('\n', '\r\n')
        c = s.count(old)
        if c != 1:
            print('FAIL', rel, c, old[:70]); bad += 1; continue
        s = s.replace(old, new)
    if WRITE and not bad:
        open(p, 'wb').write(s.encode('utf-8'))
    print(rel, len(subs), 'ok' if not bad else 'stop', 'crlf' if crlf else 'lf')
print('bad', bad, 'write' if WRITE and not bad else 'dry')
