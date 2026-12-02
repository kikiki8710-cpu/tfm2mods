# comptest RVA 밖 수정(§2a) — 바이트 치환(줄바꿈 보존) · 각 치환 정확히 1회 assert
P = 'F:/claude/tfm2mods/tfm2_comptest_unlock/src/tfm2_comptest_unlock.rs'
b = open(P, 'rb').read()
R = [
 ('const G_SCORE0: usize = 0x14308; //', 'const G_SCORE0: usize = 0x143d8; // ★0.8.0b World +0xd0(구0.7.4=0x14308 · 전역 disp 0x14308 21→1 · 0x143d8 2→25) //'),
 ('const G_SCORE1: usize = 0x14310; //', 'const G_SCORE1: usize = 0x143e0; // ★0.8.0b World +0xd0(구0.7.4=0x14310) //'),
 ('const G_TICK: usize = 0x14300;   //', 'const G_TICK: usize = 0x143d0;   // ★0.8.0b World +0xd0(구0.7.4=0x14300 · 전역 disp 89→89) //'),
 ('const G_SEED: usize = 0x142f8;   //', 'const G_SEED: usize = 0x143c8;   // ★0.8.0b World +0xd0(구0.7.4=0x142f8 · serpen SEED_OFF 와 같은 이동) //'),
 ('const CMD_TAG: usize = 0x8000_0000_0000_0014;  //', 'const CMD_TAG: usize = 0x8000_0000_0000_0018;  // ★0.8.0b RUN 0x280e767·CSEND movabs 0x8000000000000014→…18(커맨드 enum 판별자 +4 · 안 고치면 순차 발사 시드 추적 실패) // ~~0.7.4=…14~~ //'),
 ('const CD_RC_OFF: usize = 0x2138;  //', 'const CD_RC_OFF: usize = 0x2360;  // ★0.8.0b 러너 +0x228(CGATE·REFRESH·RPLY3·TAKE owner `[reg+0x2138]`→`[reg+0x2360]` 정렬 일관) //'),
 ('const LIVE_SEED_OFF: usize = 0x258;         // request+0x258 = 시드', 'const LIVE_SEED_OFF: usize = 0x2e8;         // ★0.8.0b request+0x2e8 = 시드(LIVEB 0x307bd20 +0xc0 `mov r14,[rdi+0x2e8]`(rdi=r8) ↔ 구 0x2287ae0 +0xbf `mov r14,[r12+0x258]` · RESULT 0x228~0x264→+0x90) // ~~0.7.4=0x258~~'),
 ('let seed = if readable(r8 + 0x258, 8) { qw(r8 + 0x258) } else { 0 };', 'let seed = if readable(r8 + LIVE_SEED_OFF, 8) { qw(r8 + LIVE_SEED_OFF) } else { 0 };   // ★0.8.0b 리터럴 0x258 → 상수'),
 ('const R_STATE: usize = 0x217f;  //', 'const R_STATE: usize = 0x23a8;  // ★0.8.0b 러너 꼬리 이동(ARRIVE·CSEND·RPLY2 `mov byte [r14+0x217f],4`→`[r14+0x23a8]` · 러너 크기 0x2180→0x23b0 · RUNNER_VT [1]) //'),
 ('const PAGE_SIG: [u8; 7] = [0x41, 0xc6, 0x86, 0x7f, 0x21, 0x00, 0x00];  //', 'const PAGE_SIG: [u8; 7] = [0x41, 0xc6, 0x86, 0xa8, 0x23, 0x00, 0x00];  // ★0.8.0b R_STATE 0x23a8(신 0x27f82f5 실측) //'),
 ('const DRIVE_ORIG: [u8; 19] = [0x48,0xc7,0x85,0x50,0x6c,0x01,0x00,0xff,0xff,0xff,0xff,  //', 'const DRIVE_ORIG: [u8; 19] = [0x48,0xc7,0x85,0xc8,0x6d,0x01,0x00,0xff,0xff,0xff,0xff,  // ★0.8.0b: 프레임 0x17ff8→0x181d8 ⟹ [rbp+0x16dc8] + [rbp+0x18](신 0xeab7ea 19B 실측) //'),
 ('                              0x48,0xc7,0x45,0x10,0xff,0xff,0xff,0xff];   //', '                              0x48,0xc7,0x45,0x18,0xff,0xff,0xff,0xff];   // ★0.8.0b [rbp+0x18] //'),
 ('const OUT_SZ: usize = 0x740;', 'const OUT_SZ: usize = 0x748;   // ★0.8.0b 패킷 0x740→0x748(RUN·CSEND mov r8d,0x748) · 할당만(사용처 없음)'),
 ('core::ptr::write_unaligned((runner + 0x217a) as *mut u8, 1);', 'core::ptr::write_unaligned((runner + 0x23a2) as *mut u8, 1);   /* ★0.8.0b 0x217a→0x23a2 */'),
 ('core::ptr::write_unaligned((runner + 0x2174) as *mut f32, 0.0);', 'core::ptr::write_unaligned((runner + 0x239c) as *mut f32, 0.0); /* ★0.8.0b 0x2174→0x239c */'),
 ('"mov r8, [rbp+0x17ff0]",  //', '"mov r8, [rbp+0x181d0]",  // ★0.8.0b frame 0x181d8 → p4 [rbp+0x181d0](frame−8 슬롯 사용 10=10) //'),
 ('"mov qword ptr [rbp+0x16c50], -1",  //', '"mov qword ptr [rbp+0x16dc8], -1",  // ★0.8.0b 0x16c50→0x16dc8 //'),
 ('"mov qword ptr [rbp+0x10], -1",      //', '"mov qword ptr [rbp+0x18], -1",      // ★0.8.0b 0x10→0x18 //'),
]
for o, n in R:
    ob = o.encode('utf-8'); c = b.count(ob)
    assert c == 1, (o, c)
    b = b.replace(ob, n.encode('utf-8'))
open(P, 'wb').write(b)
print('OK', len(R))
