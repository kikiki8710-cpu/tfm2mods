# 0.8.0 정식 G3 — RVA 밖 상수 바이트 단위 치환(newline 보존). 각 치환은 정확히 기대 횟수여야 적용.
import sys, os
R = 'F:/claude/tfm2mods/'
E = [
 # ---- ui_kit team_sync / training_plan (서버 루프 프레임) ----
 ('ui_kit/team_sync_stable.rs', 'const OFF_SERVER_IN_LOOP: usize = 0x1eb0;  // ', 'const OFF_SERVER_IN_LOOP: usize = 0x1ec0;  // ★0.8.0 서버 루프 0x30f4bb0 대핸들러(0x311c4d0) 유일 콜사이트 0x30fc508 `lea rdx,[rbx+0x1ec0]` // ', 1),
 ('ui_kit/team_sync_stable.rs', 'const OFF_SENDER_IN_LOOP: usize = 0x470;  // ', 'const OFF_SENDER_IN_LOOP: usize = 0x430;  // ★0.8.0 같은 콜사이트 `lea r9,[rbx+0x430]` · 초기화 `mov qword [rbx+0x430],1` @0x30f79cc // ', 1),
 ('ui_kit/team_sync_stable.rs', 'const OFF_ADDR_IN_LOOP: usize = 0x190;  // ', 'const OFF_ADDR_IN_LOOP: usize = 0x140;  // ★0.8.0 수신 원소 `movaps [rbx+0x140/0x150]` @0x30fc035 → 콜 직전 [rbx+0x140] 복사 @0x30fc4a2 // ', 1),
 ('ui_kit/team_sync_stable.rs', 'const OFF_STATE_IN_LOOP: usize = 0xa0;  // ', 'const OFF_STATE_IN_LOOP: usize = 0x50;  // ★0.8.0 진입부 `mov [rbx+0x50],r9` @0x30f4c6b · 콜 직전 `mov rcx,[rbx+0x50]` // ', 1),
 ('ui_kit/training_plan_stable.rs', 'const OFF_SERVER_IN_LOOP: usize = 0x1eb0;  // ', 'const OFF_SERVER_IN_LOOP: usize = 0x1ec0;  // ★0.8.0 서버 루프 0x30f4bb0 대핸들러(0x311c4d0) 유일 콜사이트 0x30fc508 `lea rdx,[rbx+0x1ec0]` // ', 1),
 ('ui_kit/training_plan_stable.rs', 'const OFF_SENDER_IN_LOOP: usize = 0x470;  // ', 'const OFF_SENDER_IN_LOOP: usize = 0x430;  // ★0.8.0 같은 콜사이트 `lea r9,[rbx+0x430]` · 초기화 `mov qword [rbx+0x430],1` @0x30f79cc // ', 1),
 ('ui_kit/training_plan_stable.rs', 'const OFF_ADDR_IN_LOOP: usize = 0x190;  // ', 'const OFF_ADDR_IN_LOOP: usize = 0x140;  // ★0.8.0 수신 원소 `movaps [rbx+0x140/0x150]` @0x30fc035 → 콜 직전 [rbx+0x140] 복사 @0x30fc4a2 // ', 1),
 ('ui_kit/training_plan_stable.rs', 'const OFF_STATE_IN_LOOP: usize = 0xa0;  // ', 'const OFF_STATE_IN_LOOP: usize = 0x50;  // ★0.8.0 진입부 `mov [rbx+0x50],r9` @0x30f4c6b · 콜 직전 `mov rcx,[rbx+0x50]` // ', 1),
 ('ui_kit/training_plan_stable.rs', 'const OFF_TRAINING_PLANS: usize = 0x19270; // ', 'const OFF_TRAINING_PLANS: usize = 0x192c8; // ★0.8.0 Database +0x58(SANITIZE 0x3199370 직후 `lea r14,[rdi+0x192c8]` @0x312d46e · 전역 disp 쌍 0x19270→0x192c8 33표 · 센티널 [db+0x192e8]→[+0x290] 0x30ab890) // ', 1),
 # ---- ui_kit draft_scene (씬 낮은 영역 +0x18 · 높은 영역 +0x48 · 크기 0x490→0x4d8) ----
 ('ui_kit/draft_scene_stable.rs', 'pub const OFF_RULE: usize = 0xce;', 'pub const OFF_RULE: usize = 0xe6; // ★0.8.0 +0x18(UPDATE 0x253da70 · SELECT_SWAP 0x24125d0 adiff · 생성자 0x24f4540 `mov r8d,0x4d8`)', 1),
 ('ui_kit/draft_scene_stable.rs', 'pub const OFF_PICK1: usize = 0x168;', 'pub const OFF_PICK1: usize = 0x180; // ★0.8.0 +0x18(UPDATE pick1/pick2/T1 분기 0x2549bb1)', 1),
 ('ui_kit/draft_scene_stable.rs', 'pub const OFF_PICK2: usize = 0x180;', 'pub const OFF_PICK2: usize = 0x198; // ★0.8.0 +0x18', 1),
 ('ui_kit/draft_scene_stable.rs', 'pub const OFF_ORDER_A: usize = 0x198;', 'pub const OFF_ORDER_A: usize = 0x1b0; // ★0.8.0 +0x18', 1),
 ('ui_kit/draft_scene_stable.rs', 'pub const OFF_ORDER_B: usize = 0x1b0;', 'pub const OFF_ORDER_B: usize = 0x1c8; // ★0.8.0 +0x18', 1),
 ('ui_kit/draft_scene_stable.rs', 'pub const OFF_PHASE: usize = 0x3c0; // ', 'pub const OFF_PHASE: usize = 0x408; // ★0.8.0 +0x48(phase 즉치 1,2,4..9 그대로 → 스왑=7) // ', 1),
 ('ui_kit/draft_scene_stable.rs', 'pub const OFF_T1_ID: usize = 0x410; // ', 'pub const OFF_T1_ID: usize = 0x458; // ★0.8.0 +0x48(FX_SET 0x2429c90 `mov rax,[rcx+0x458]`) // ', 1),
 ('ui_kit/draft_scene_stable.rs', 'pub const OFF_T2_ID: usize = 0x418; // ', 'pub const OFF_T2_ID: usize = 0x460; // ★0.8.0 +0x48 // ', 1),
 ('ui_kit/draft_scene_stable.rs', 'pub const OFF_SENT: usize = 0x47e; // ', 'pub const OFF_SENT: usize = 0x4c6; // ★0.8.0 +0x48(SELECT_SWAP `cmp byte [rcx+0x4c9],0` 옆 · 0x47e→0x4c6) // ', 1),
 ('ui_kit/draft_scene_stable.rs', 'if !readable(s, 0x490) { return None } core::slice::from_raw_parts(s as *const u8, 0x490).to_vec()', 'if !readable(s, 0x4d8) { return None } core::slice::from_raw_parts(s as *const u8, 0x4d8).to_vec() /* ★0.8.0 씬 0x490→0x4d8 */', 1),
 ('ui_kit/draft_scene_stable.rs', 'if !readable(s, 0x490) { return None; } // ', 'if !readable(s, 0x4d8) { return None; } // ★0.8.0 씬 0x490→0x4d8(생성자 0x24f4540 `mov r8d,0x4d8`) // ', 1),
 # ---- ui_kit client_db ----
 ('ui_kit/client_db_stable.rs', 'pub const OFF_PLAYER_TEAM: usize = 0xfba8; // ', 'pub const OFF_PLAYER_TEAM: usize = 0xfc90; // ★0.8.0 +0xe8(game disp 0xfbc0→0xfca8 · player_team 0x3c0c570 `mov rcx,[rcx+0xfca8]` · 전역 disp 쌍 188표) // ', 1),
 ('ui_kit/client_db_stable.rs', 'pub const OFF_AVAIL_CHAMPS: usize = 0xefd8; // ', 'pub const OFF_AVAIL_CHAMPS: usize = 0xf0c0; // ★0.8.0 +0xe8(game cap/ptr/len 0xeff0/0xeff8/0xf000→0xf0d8/0xf0e0/0xf0e8 · 전역 disp 쌍 23표씩) // ', 1),
 # ---- pos_lock ----
 ('tfm2_champ_pos_lock/src/auto_swap.rs', 'const PROL: [u8; 12] = [0x48, 0x83, 0xec, 0x28, 0x80, 0xb9, 0x81, 0x04, 0x00, 0x00, 0x00, 0x0f];', 'const PROL: [u8; 12] = [0x48, 0x83, 0xec, 0x28, 0x80, 0xb9, 0xc9, 0x04, 0x00, 0x00, 0x00, 0x0f]; // ★0.8.0 `cmp byte [rcx+0x4c9],0`(구 0x481 · 씬 +0x48)', 1),
 ('tfm2_champ_pos_lock/src/auto_swap.rs', 'const OFF_SENT: usize = 0x47e; // ', 'const OFF_SENT: usize = 0x4c6; // ★0.8.0 +0x48(SELECT_SWAP 0x24125d0 adiff) // ', 1),
 ('tfm2_champ_pos_lock/src/auto_swap.rs', 'if !readable(scene, 0x490) { return None; } // ', 'if !readable(scene, 0x4d8) { return None; } // ★0.8.0 씬 0x490→0x4d8 // ', 1),
 ('tfm2_champ_pos_lock/src/lib.rs', 'const OFF_AVAIL_CAP: usize = 0xefd8; // ', 'const OFF_AVAIL_CAP: usize = 0xf0c0; // ★0.8.0 +0xe8(game 0xeff0→0xf0d8) // ', 1),
 ('tfm2_champ_pos_lock/src/lib.rs', 'const OFF_AVAIL_LEN: usize = 0xefe8; // ', 'const OFF_AVAIL_LEN: usize = 0xf0d0; // ★0.8.0 +0xe8(game 0xf000→0xf0e8) // ', 1),
 ('tfm2_champ_pos_lock/src/lib.rs', 'const OFF_BAN_COUNT: usize = 0x730; // ', 'const OFF_BAN_COUNT: usize = 0x730; // ★0.8.0 불변(클로저 0x2410210↔0x330b540 skel · `mov [rax+0x748],r14` 그대로) // ', 1),
 ('tfm2_champ_pos_lock/src/legacy_assign.rs', 'const PROL_POS_MASK: [u8; 13] = [0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xec, 0xb0, 0x00, 0x00, 0x00];', '// ★0.8.0: 0x16bae80 진입 = push5 + `sub rsp,0xd0` — 경계 13B 그대로, 프레임만 0xb0→0xd0(RE 2026-12-09_0.8.0-재핀판정.md)\nconst PROL_POS_MASK: [u8; 13] = [0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xec, 0xd0, 0x00, 0x00, 0x00];', 1),
 # ---- banpick_view_plus showcase (FX_SET self = 씬) ----
 ('banpick_view_plus/src/showcase.rs', 'let blue_id = *((self_ + 0x410) as *const u64);', 'let blue_id = *((self_ + 0x458) as *const u64); // ★0.8.0 0x410→0x458(FX_SET 0x2429c90 `mov rax,[rcx+0x458]` · 씬 높은 영역 +0x48)', 1),
 # ---- champion_exclude ----
 ('tfm2_champion_exclude/src/avail.rs', 'pub const OFF_AVAIL_CAP: usize = 0xefd8; // ', 'pub const OFF_AVAIL_CAP: usize = 0xf0c0; // ★0.8.0 +0xe8(game 0xeff0→0xf0d8 · 전역 disp 쌍 23표) // ', 1),
]
write = '--write' in sys.argv
files = {}
bad = 0
for f, a, b, n in E:
    p = R + f
    if p not in files: files[p] = open(p, 'rb').read()
    d = files[p]
    ab, bb = a.encode('utf-8'), b.encode('utf-8')
    # 원본 줄바꿈이 CRLF 면 치환문 안의 \n 도 CRLF 로
    if b'\r\n' in d: bb = bb.replace(b'\n', b'\r\n')
    c = d.count(ab)
    if c != n:
        print('MISMATCH', f, c, a[:60]); bad += 1; continue
    files[p] = d.replace(ab, bb)
    print('ok', f, a[:50])
if bad: print('중단: 불일치', bad); sys.exit(1)
if write:
    for p, d in files.items():
        open(p, 'wb').write(d)
        ctl = [i for i, ch in enumerate(d.decode('utf-8')) if ord(ch) < 32 and ch not in '\r\n\t']
        print('written', p, 'ctl', len(ctl))
