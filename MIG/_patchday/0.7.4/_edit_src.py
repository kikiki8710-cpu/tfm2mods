# 0.7.4 RVA 외 소스 수정 (바이트 치환 · 각 패턴 횟수 확인 · 줄바꿈 보존)
import os, sys
sys.stdout.reconfigure(encoding='utf-8')
R = r'F:\claude\tfm2mods'
DRY = '--write' not in sys.argv
bad = 0


def ed(rel, pairs):
    global bad
    p = os.path.join(R, rel)
    b = open(p, 'rb').read()
    o = b
    for a, c, n in pairs:
        a = a.encode('utf-8'); c = c.encode('utf-8')
        k = b.count(a)
        if k != n:
            bad += 1
            print('!! %s: %r 기대 %d 실제 %d' % (rel, a[:70], n, k))
            continue
        b = b.replace(a, c)
    print('%-60s %s' % (rel, '변경' if b != o else '그대로'))
    if not DRY and not bad and b != o:
        open(p, 'wb').write(b)


REF = 'RE 2026-11-25_0.7.4-재핀판정'
ed(r'tfm2_comptest_unlock\src\tfm2_comptest_unlock.rs', [
    ('const DRIVE_ORIG: [u8; 19] = [0x48,0xc7,0x85,0x60,0x6c,0x01,0x00,0xff,0xff,0xff,0xff,  // ',
     'const DRIVE_ORIG: [u8; 19] = [0x48,0xc7,0x85,0x50,0x6c,0x01,0x00,0xff,0xff,0xff,0xff,  // ★0.7.4: 프레임 0x18008→0x17ff8(−0x10) ⟹ [rbp+0x16c50] (%s) // ' % REF, 1),
    ('"mov r8, [rbp+0x18000]",  // ', '"mov r8, [rbp+0x17ff0]",  // ★0.7.4 frame 0x17ff8(−0x10) → p4 [rbp+0x17ff0] (인자 슬롯 사용 10=10) // ', 1),
    ('"mov qword ptr [rbp+0x16c60], -1",  // ', '"mov qword ptr [rbp+0x16c50], -1",  // ★0.7.4 0x16c60→0x16c50 // ', 1),
])
for f in (r'ui_kit\team_sync_stable.rs', r'ui_kit\training_plan_stable.rs'):
    ed(f, [
        ('const OFF_SERVER_IN_LOOP: usize = 0xc60;  // ', 'const OFF_SERVER_IN_LOOP: usize = 0xce0;  // ★0.7.4 서버 루프 재배치: 신 루프 0x27584d0 대핸들러 콜사이트 3곳(0x275eccc·0x275ee27·0x275f047) `lea rdx,[rbx+0xce0]` (구0.7.3=0xc60 · RE 2026-11-25_0.7.4-재핀판정-view_plus_ui_kit) // ', 1),
        ('const OFF_SENDER_IN_LOOP: usize = 0x450;  // ', 'const OFF_SENDER_IN_LOOP: usize = 0x490;  // ★0.7.4 같은 3곳 `lea r9,[rbx+0x490]` · 초기화 `mov qword [rbx+0x490],1` @0x275ad31 (구0.7.3=0x450) // ', 1),
        ('const OFF_ADDR_IN_LOOP: usize = 0x290;  // ', 'const OFF_ADDR_IN_LOOP: usize = 0x2c0;  // ★0.7.4 수신 패킷 `movaps [rbx+0x2c0/0x2d0]` @0x275ebe9~0x275ebf0 (구0.7.3=0x290) // ', 1),
        ('const OFF_STATE_IN_LOOP: usize = 0x68;  // ', 'const OFF_STATE_IN_LOOP: usize = 0xa8;  // ★0.7.4 콜사이트 `mov rcx,[rbx+0xa8]` · 진입부 `mov [rbx+0xa8],r9` @0x2758595 (구0.7.3=0x68) // ', 1),
    ])
ed(r'tfm2_transfer_fix\src\lib.rs', [
    ('const GAME_VER: &str = "0.7.3";', 'const GAME_VER: &str = "0.7.4";', 1),
    ('(0.7.3 · 0.7.2 와 바이트 동일 · c 레지스터 xmm6)', '(0.7.4 · 0.7.2·0.7.3 과 바이트 동일 · c 레지스터 xmm6)', 1),
    ('(0.7.3 · 0.7.2 와 바이트 동일)', '(0.7.4 · 0.7.2·0.7.3 과 바이트 동일)', 1),
    ('# tfm2_transfer_fix 설정 (게임 0.7.3)', '# tfm2_transfer_fix 설정 (게임 0.7.4)', 1),
])
ed(r'tfm2_transfer_fix\Cargo.toml', [('게임 0.7.3 전용', '게임 0.7.4 전용', 1)])
ed(r'tfm2_transfer_fix\README.txt', [('Teamfight Manager 2  0.7.3 (', 'Teamfight Manager 2  0.7.4 (', 1), ('게임 0.7.3 전용', '게임 0.7.4 전용', 1)])
ed(r'tfm2_level_cap\README.txt', [('Teamfight Manager 2  0.7.3 (', 'Teamfight Manager 2  0.7.4 (', 1), ('게임 0.7.3 전용입니다. 게임이 0.7.4 이상', '게임 0.7.4 전용입니다. 게임이 0.7.5 이상', 1)])
print('불일치', bad, '(dry)' if DRY else '(write)')
sys.exit(1 if bad else 0)
