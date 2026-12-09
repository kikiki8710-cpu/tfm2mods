"""tfm2_battle_lab 0.8.0 RVA 밖 수정 — 격리 사본(F:/cache/g2_080_src) 전용. 원본(다른 세션의 0.8.0b 베타 작업)은 건드리지 않는다.
사용: python -X utf8 edit_bl.py <tfm2_battle_lab 루트> [--write]"""
import os, re, sys

ROOT = sys.argv[1]
WRITE = '--write' in sys.argv

E = {
 'lab/src/main.rs': [
  ("const GAME_IMAGE_SIZE: usize = 0x6149000;", "const GAME_IMAGE_SIZE: usize = 0x6329000; // 0.8.0 정식 SizeOfImage(베타 0x6149000)"),
  ('pub(crate) const DEFAULT_EXE: &str = r"F:\\claude\\tfm2\\tfm2_0.8.0b_run\\TeamfightManager2.exe";',
   'pub(crate) const DEFAULT_EXE: &str = r"C:\\Program Files (x86)\\Steam\\steamapps\\common\\Teamfight Manager2\\TeamfightManager2.exe"; // 0.8.0 정식(2026-12-09 G2). (이전)'),
  ("const EXPECT_SIZE: u64 = 101_949_952; // 0.8.0 beta", "const EXPECT_SIZE: u64 = 103_913_984; // 0.8.0 정식(베타 101_949_952)"),
  ("const EXPECT_STAMP: u32 = 0x6b0f74cf;", "const EXPECT_STAMP: u32 = 0x6b18e30d; // 0.8.0 정식(베타 0x6b0f74cf)"),
  ("const DB_REPLAYS: usize = 0x19468;", "const DB_REPLAYS: usize = 0x194c0; // 0.8.0 추정: DB 의 ChampionInfo(0x7a98->0x7aa0) 뒤 필드 Δ+0x58(DB_PRE 0x195e8->0x19640 실측과 같은 Δ)."),
  ("const NODE_PREV: usize = 0x360;", "const NODE_PREV: usize = 0x370; // 0.8.0 추정: MRD 0x358->0x368 이라 노드 꼬리 +0x10."),
  ("const NODE_KEY: usize = 0x368;", "const NODE_KEY: usize = 0x378;"),
  ("for vec_off in [0x30usize, 0x48] {", "for vec_off in [0x40usize, 0x58] {"),
  ("if i == 0 && vec_off == 0x30 {", "if i == 0 && vec_off == 0x40 {"),
  ("champs(0x30), champs(0x48));", "champs(0x40), champs(0x58));"),
 ],
 'app/src/setup.rs': [
  ("pub const EXE_SIZE: u64 = 101_949_952; // 0.8.0 beta", "pub const EXE_SIZE: u64 = 103_913_984; // 0.8.0 정식(2026-12-09 · 베타 = 101_949_952)"),
  ("게임 {GAME_VER} 베타 전용입니다", "게임 {GAME_VER} 정식 전용입니다"),
 ],
 'lab/src/sim.rs': [
  ("const DB_CHAMP_INFO: usize = 0x9738;", "const DB_CHAMP_INFO: usize = 0x9788; // 0.8.0 추정 Δ+0x50(DB_DECODE 16쌍 0x8468..0xf914 전부 +0x50) · CI 크기 0x7aa0 ·"),
  ("const DB_GAME_SETTING: usize = 0x12748;", "const DB_GAME_SETTING: usize = 0x127a0; // 0.8.0 추정 Δ+0x58(CI +8 뒤) ·"),
  ("const DB_MAP_SETTING: usize = 0x13cc0;", "const DB_MAP_SETTING: usize = 0x13d18; // 0.8.0 추정 Δ+0x58 ·"),
  ("const DB_ITEM_SETTING: usize = 0x13d18;", "const DB_ITEM_SETTING: usize = 0x13d70; // 0.8.0 추정 Δ+0x58 ·"),
  ("const DB_PRE_PATCH: usize = 0x195e8;", "const DB_PRE_PATCH: usize = 0x19640; // 0.8.0 실측(PAST_DC 0x14e7050: 0x19640/0x19658 · 버킷 imul 0x9078) ·"),
  ("let bucket = ctrl - (i + 1) * 0x9070;", "let bucket = ctrl - (i + 1) * 0x9078;"),
  ("const W_SEED: usize = 0x143c8;", "const W_SEED: usize = 0x143e0; // 0.8.0 World Δ+0x18(moba vt 0x48ec848 +0x20/+0x28/+0x258/+0x2b0 게터) ·"),
  ("const W_TICK: usize = 0x143d0;", "const W_TICK: usize = 0x143e8;"),
  ("const W_KILL0: usize = 0x143d8;", "const W_KILL0: usize = 0x143f0;"),
  ("const W_KILL1: usize = 0x143e0;", "const W_KILL1: usize = 0x143f8;"),
  ("for (team, vec_off) in [(0, 0x30usize), (1, 0x48)] {", "for (team, vec_off) in [(0, 0x40usize), (1, 0x58)] { // 0.8.0: MRD 전 필드 +0x10"),
  ("for (team, off) in [(0, 0x2c8usize), (1, 0x2f8)] {", "for (team, off) in [(0, 0x2d8usize), (1, 0x308)] {"),
  ("rstr(mrd + 0x60))", "rstr(mrd + 0x70))"),
  ("ReplayMap::new(0x360);", "ReplayMap::new(0x370); // 0.8.0 실측: PREPARE 0x2761cc0 imul 0x370"),
  ("ReplayMap::new(0x7f8);", "ReplayMap::new(0x800); // 0.8.0 실측: PREPARE 버킷 -0x800"),
  ("replay as *mut u8, 0x358);", "replay as *mut u8, 0x368);"),
  ("for (team, off) in [0x30usize, 0x48].into_iter().enumerate() {", "for (team, off) in [0x40usize, 0x58].into_iter().enumerate() {"),
  ("vec![0u64; 0xfbb0 / 8];", "vec![0u64; 0xfc98 / 8]; // 0.8.0: ClientData 0xba80 이후 Δ+0xe8(PREPARE 0xfba8->0xfc90)"),
  ("(ci, 0x2a70, 0x7a98),", "(ci, 0x2b50, 0x7aa0), // 0.8.0 추정: CI·GS 는 맵(0xbb68 실측) 앞에 붙어 있다고 보고 거꾸로 셈"),
  ("(gs, 0xa508, 0x1578),", "(gs, 0xa5f0, 0x1578),"),
  ("(db + DB_MAP_SETTING, 0xba80, 0x58),", "(db + DB_MAP_SETTING, 0xbb68, 0x58),"),
  ("(db + DB_ITEM_SETTING, 0xbad8, 0x3040),", "(db + DB_ITEM_SETTING, 0xbbc0, 0x3040), // 0.8.0 추정(맵 바로 뒤)"),
  ("replay_map.write_header(cd + 0xf7e0);", "replay_map.write_header(cd + 0xf8c8);"),
  ("athlete_map.write_header(cd + 0xf870);", "athlete_map.write_header(cd + 0xf958);"),
  ("let seed: u64 = rd(mrd + 0x340);", "let seed: u64 = rd(mrd + 0x350);"),
 ],
 'lab/src/lab.rs': [
  ("const DB_LIVE: usize = 0x9738;", "const DB_LIVE: usize = 0x9788; // 0.8.0 추정(sim.rs DB_CHAMP_INFO 와 같음) ·"),
  ("const DB_PRE: usize = 0x195e8;", "const DB_PRE: usize = 0x19640; // 0.8.0 실측 ·"),
  ("const DB_PATCH: usize = 0x195b8;", "const DB_PATCH: usize = 0x19610; // 0.8.0 추정 Δ+0x58 ·"),
  ("const ENTRY: usize = 0xf38;", "const ENTRY: usize = 0xf50; // 0.8.0 실측(CHAMP_LOOKUP·PATCH_ONE·PAST_DC imul 0xf50 · 내부 0xda0->0xdb8) ·"),
  ("*((p + 0x8d0) as *mut usize) = 0; }", "*((p + 0x990) as *mut usize) = 0; } // 0.8.0 Player Δ+0xc0(EXPERIENCE 9쌍)"),
 ],
 'lab/src/replay_patch.rs': [
  ("pub const MRD_SIZE: usize = 0x358;", "// 0.8.0 정식(2026-12-09 G2): MRD 머리에 0x10 필드가 새로 생겨 전 필드 +0x10(clone 0x31d2990) · 선수 0x270 은 그대로(clone 0x2343e90 명령 동일)\npub const MRD_SIZE: usize = 0x368;"),
  ("pub const ROSTERS: [usize; 2] = [0x30, 0x48];", "pub const ROSTERS: [usize; 2] = [0x40, 0x58];"),
  ("pub const VERSION: usize = 0x60;", "pub const VERSION: usize = 0x70;"),
  ("pub const ID: usize = 0x328;", "pub const ID: usize = 0x338;"),
  ("pub const TEAMS: [usize; 2] = [0x330, 0x338];", "pub const TEAMS: [usize; 2] = [0x340, 0x348];"),
  ("pub const SEED: usize = 0x340;", "pub const SEED: usize = 0x350;"),
  ("pub const BRIEF: usize = 0x351;", "pub const BRIEF: usize = 0x361;"),
 ],
}
# main.rs 의 리플레이 노드(MRD) 필드 읽기: 지정 줄 구간에서 (n|m) + <MRD 필드> 를 +0x10
NODE_FIELDS = {0x38, 0x40, 0x58, 0x60, 0xd8, 0x1d0, 0x328, 0x330, 0x338, 0x340, 0x348, 0x350, 0x351}

bad = 0
for rel, subs in E.items():
    p = os.path.join(ROOT, *rel.split('/'))
    s = open(p, 'rb').read().decode('utf-8')
    assert '\r\n' not in s, rel
    for old, new in subs:
        c = s.count(old)
        if c != 1:
            print('FAIL', rel, c, old[:80]); bad += 1; continue
        s = s.replace(old, new)
    if rel == 'lab/src/main.rs':
        lines = s.split('\n')
        nfix = 0
        for k, ln in enumerate(lines):
            if not (370 <= k + 1 <= 420 or 545 <= k + 1 <= 670):
                continue
            def f(m):
                global nfix
                v = int(m.group(2), 16)
                if v in NODE_FIELDS:
                    nfix += 1
                    return '%s + 0x%x' % (m.group(1), v + 0x10)
                return m.group(0)
            if '//' in ln:
                code, cmt = ln.split('//', 1); lines[k] = re.sub(r'\b([nm]) \+ (0x[0-9a-f]+)\b', f, code) + '//' + cmt
            else:
                lines[k] = re.sub(r'\b([nm]) \+ (0x[0-9a-f]+)\b', f, ln)
        s = '\n'.join(lines)
        print('main.rs node fields +0x10:', nfix)
    if WRITE and not bad:
        open(p, 'wb').write(s.encode('utf-8'))
    print(rel, len(subs), 'ok' if not bad else 'stop')
print('bad', bad, 'write' if WRITE and not bad else 'dry')
