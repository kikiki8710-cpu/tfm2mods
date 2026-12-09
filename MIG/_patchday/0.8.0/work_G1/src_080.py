# G1 0.8.0 RVA 밖 수정(구조체 오프셋·스틸 바이트·shim 프레임 슬롯·커맨드 stride) — 바이트 치환, 줄바꿈 보존, 각 1회 assert
# 근거 = work_G1 s1~s15 출력(신 exe 실측). 2026-12-09.
import os, sys
ROOT = os.path.join('F:' + chr(92), 'claude', 'tfm2mods')
CT = os.path.join(ROOT, 'tfm2_comptest_unlock', 'src', 'tfm2_comptest_unlock.rs')
SP = os.path.join(ROOT, 'tfm2_elemental_serpen', 'src', 'lib.rs')

CT_SUB = [
 ("const DRIVE_ORIG: [u8; 19] = [0x48,0xc7,0x85,0xc8,0x6d,0x01,0x00,0xff,0xff,0xff,0xff,  // ★0.8.0b:",
  "const DRIVE_ORIG: [u8; 19] = [0x48,0xc7,0x85,0x10,0x6e,0x01,0x00,0xff,0xff,0xff,0xff,  // ★0.8.0: 프레임 0x181d8→0x18298 ⟹ [rbp+0x16e10] + [rbp+0x20](신 0xc2a08a 19B 실측) // ★0.8.0b:"),
 ("0x48,0xc7,0x45,0x18,0xff,0xff,0xff,0xff];   // ★0.8.0b [rbp+0x18]",
  "0x48,0xc7,0x45,0x20,0xff,0xff,0xff,0xff];   // ★0.8.0 [rbp+0x20] // ★0.8.0b [rbp+0x18]"),
 ('"mov r8, [rbp+0x181d0]",  // ★0.8.0b',
  '"mov r8, [rbp+0x18290]",  // ★0.8.0 frame 0x18298 → p4 [rbp+0x18290](frame−8 · 구 [rbp+0x181d0] 은 신에서 movaps xmm7 저장칸) // ★0.8.0b'),
 ('"mov qword ptr [rbp+0x16dc8], -1",  // ★0.8.0b',
  '"mov qword ptr [rbp+0x16e10], -1",  // ★0.8.0 0x16dc8→0x16e10 // ★0.8.0b'),
 ('"mov qword ptr [rbp+0x18], -1",      // ★0.8.0b',
  '"mov qword ptr [rbp+0x20], -1",      // ★0.8.0 0x18→0x20 · 바로 뒤 신규 `mov [rbp+0x17fa0],-1` 은 RESUME(=DRIVE+0x13)에서 게임이 실행 // ★0.8.0b'),
 ("const CMD_STRIDE: usize = 0x1e90;  // ★0.7.1",
  "const CMD_STRIDE: usize = 0x1ea0;  // ★0.8.0 RUN·CSEND imul/mov r8d 0x1e90→0x1ea0(전역 imul 0x1e90 434→0 · 0x1ea0 0→447) // ★0.7.1"),
 ("const G_SCORE0: usize = 0x143d8; // ★0.8.0b",
  "const G_SCORE0: usize = 0x143f0; // ★0.8.0 World 고대역 +0x18(serpen KILLS·SEED 와 같은 이동) // ★0.8.0b"),
 ("const G_SCORE1: usize = 0x143e0; // ★0.8.0b",
  "const G_SCORE1: usize = 0x143f8; // ★0.8.0 World +0x18 // ★0.8.0b"),
 ("const G_TICK: usize = 0x143d0;   // ★0.8.0b",
  "const G_TICK: usize = 0x143e8;   // ★0.8.0 World +0x18(MOBATICK `[+0x143e8]` 16=16) // ★0.8.0b"),
 ("const G_SEED: usize = 0x143c8;   // ★0.8.0b",
  "const G_SEED: usize = 0x143e0;   // ★0.8.0 World +0x18 // ★0.8.0b"),
]
SP_SUB = [
 ("const SEED_OFF: usize = 0x143c8;  // ★0.8.0b",
  "const SEED_OFF: usize = 0x143e0;  // ★0.8.0 World 고대역 Δ+0x18 // ★0.8.0b"),
 ("const SIM_TICK_OFF: usize = 0x143d0;  // ★0.8.0b",
  "const SIM_TICK_OFF: usize = 0x143e8;  // ★0.8.0 Δ+0x18(MOBATICK 0x1c0da30 `[+0x143e8]` 16=16 · 구 값 0) // ★0.8.0b"),
 ("const CAMP_SPAWN_TICK: usize = 0x149b0;  // ★0.8.0b",
  "const CAMP_SPAWN_TICK: usize = 0x149c8;  // ★0.8.0 Δ+0x18(World init 0x1b90620 · MOBATICK 1=1) // ★0.8.0b"),
 ("const CAMP_WAVE_IDX: usize = 0x149b8;  // ★0.8.0b",
  "const CAMP_WAVE_IDX: usize = 0x149d0;  // ★0.8.0 Δ+0x18(World init 0x1b90620) // ★0.8.0b"),
 ("const P_TEAM: usize = 0x880;  // ★0.8.0b",
  "const P_TEAM: usize = 0x940;  // ★0.8.0 Player Δ+0xc0(MOBATICK·DMGB·ORACLE) // ★0.8.0b"),
 ("const P_CHAMP_TAG: usize = 0x918;  // ★0.8.0b",
  "const P_CHAMP_TAG: usize = 0x9d8;  // ★0.8.0 Δ+0xc0(MOBATICK 16=16) // ★0.8.0b"),
 ("const P_CHAMP_KEY: usize = 0x920;  // ★0.8.0b",
  "const P_CHAMP_KEY: usize = 0x9e0;  // ★0.8.0 Δ+0xc0(MOBATICK 16) // ★0.8.0b"),
 ("const KILLS_BLUE_OFF: usize = 0x14a30;  // ★0.8.0b",
  "const KILLS_BLUE_OFF: usize = 0x14a48;  // ★0.8.0 Δ+0x18(MOBATICK `inc qword [r9+rcx*8+0x14a48]`) // ★0.8.0b"),
 ("const KILLS_RED_OFF: usize = 0x14a38;  // ★0.8.0b",
  "const KILLS_RED_OFF: usize = 0x14a50;  // ★0.8.0 Δ+0x18(`mov r12d,[r14+0x14a48]; sub r12d,[r14+0x14a50]`) // ★0.8.0b"),
 ("const KILLS_PTR_OFF: usize = 0x14a00;  // ★0.8.0b",
  "const KILLS_PTR_OFF: usize = 0x14a18;  // ★0.8.0 Δ+0x18(`mov rax,[rdx+0x14a18]`) // ★0.8.0b"),
 ("const KILLS_LEN_OFF: usize = 0x14a08;  // ★0.8.0b",
  "const KILLS_LEN_OFF: usize = 0x14a20;  // ★0.8.0 Δ+0x18(`mov rsi,[r9+0x14a20]; cmp rsi,[r9+0x14a10]`) // ★0.8.0b"),
 ("const VIEW_TICK_REL: usize = 0x2d0; // ★0.8.0b",
  "const VIEW_TICK_REL: usize = 0x2e8; // ★0.8.0 game_view Δ+0x18(RENDER_STEP 0xd2f130 `[rbx+0x2e8]` 6/6) // ★0.8.0b"),
]

def apply(path, subs, write):
    b = open(path, 'rb').read()
    for old, new in subs:
        ob, nb = old.encode('utf-8'), new.encode('utf-8')
        n = b.count(ob)
        assert n == 1, (path, old, n)
        b = b.replace(ob, nb)
    if write:
        open(path, 'wb').write(b)
    print(os.path.basename(path), len(subs), 'subs', 'WRITTEN' if write else 'dry')

w = '--write' in sys.argv
apply(CT, CT_SUB, w)
apply(SP, SP_SUB, w)
