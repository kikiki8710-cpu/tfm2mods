# -*- coding: utf-8 -*-
"""계산기 엔진(tfm2_battle_lab/lab/src/spells.rs · spcfg.rs) → 게임 모드(src/engine.rs · src/spcfg.rs) 옮기기.
   계산기 쪽을 고치면 이걸 다시 돌린다(정확히 맞는 치환만 — 하나라도 안 맞으면 쓰지 않는다).
   python -X utf8 tools/port_engine.py"""
import io, os, sys
D = os.path.dirname(os.path.dirname(os.path.abspath(__file__))).replace(chr(92), '/')
LAB = D + '/../tfm2_battle_lab/lab/src/'

# 게임 주소 표(2026-12-09 · 모드 = 0.8.0 정식 · 계산기 원본 = 아직 0.8.0b): 원본에 옛 값이 정확히 n 곳이면 새 값으로,
# 옛 값이 0 곳이고 새 값이 있으면(원본도 이미 마이그됨) 건너뜀, 그 밖이면 중단. 근거 = REPORT tfm2_summoner_spells\RE\2026-12-09_0.8.0-재핀판정.md.
# ⚠hooks.rs RVAS 와 같은 값이어야 한다(엔진은 신호를 그 주소로 구분). 계산기 원본이 0.8.0 으로 옮겨지면 이 표는 지워도 된다.
ADDR = [
    ('base + 0x17f1750)', 'base + 0x1e89010)', 1),   # SLOT_RANGE_OK
    ('0x117a580 => {', '0xf79e40 => {', 1),          # AI_ESCAPE_DMG
    ('0xfdff00 => {', '0xfbd7f0 => {', 1),           # AI_FLEE_DECIDE
    ('0x1222580 => {', '0x1052070 => {', 1),         # AI_CANT_CATCH
    ('0x118ccb0 => {', '0x121f070 => {', 1),         # AI_KILL_TARGET
    ('0x12217b0 => {', '0x1051290 => {', 1),         # 합류 이득
    ('0xfca570 => {', '0xfa8780 => {', 1),           # 큰 플랜 처리
]

def port(src, dst, R, head, addr=()):
    s = io.open(LAB + src, encoding='utf-8').read()
    bad = 0
    for a, b, n in R:
        k = s.count(a)
        if k != n:
            print(src, '맞는 곳', k, '(기대', n, '):', a[:80]); bad += 1
        else:
            s = s.replace(a, b)
    for a, b, n in addr:
        k = s.count(a)
        if k == n:
            s = s.replace(a, b)
        elif k == 0 and s.count(b) >= 1:
            print(src, '주소 이미 새 값:', b)
        else:
            print(src, '주소 맞는 곳', k, '(기대', n, '):', a); bad += 1
    if bad:
        sys.exit('중단 — 안 씀')
    io.open(D + '/src/' + dst, 'w', encoding='utf-8', newline='').write(head + s)
    print('ok', dst, len(R), '곳')

HEAD = '// ⚠자동 생성(tools/port_engine.py) — 원본 = tfm2_battle_lab/lab/src/{}. 여기서 고치지 말고 원본을 고친 뒤 다시 돌릴 것.\n'

port('spcfg.rs', 'spcfg.rs', [
    ('let path = std::env::var("LAB_SPELLS_CFG").ok().filter(|p| !p.is_empty());',
     'let path = crate::hooks::mod_file("spells_config.jsonc").filter(|p| std::path::Path::new(p).exists()); // 게임: 모드 폴더의 설정 파일', 1),
], HEAD.format('spcfg.rs'))

port('spells.rs', 'engine.rs', [
    ('use crate::lab::Sim;', 'use crate::sim::Sim;', 1),
    ('crate::probe::TICK.load(std::sync::atomic::Ordering::Relaxed)', 'crate::hooks::tick()', 1),
    ('crate::probe::ENT[k & 15].load(std::sync::atomic::Ordering::Relaxed)', 'crate::hooks::ent(k)', 1),
    ('crate::probe::', 'crate::hooks::', 22),  # AIREACH_T·AIREACH(진단 전용) · take_sig · take_casts·Cast(12-02 점멸 회피) · TPSUB·FIN·FINX·FINY·FINRAW(12-09 텔레포트) · TPIN·TPINX·TPINY·TPSEEN·TPINJ·TPKEEP(12-10 텔포 오는 아군 — 모드 hooks.rs 는 스레드별 칸)
    ('projlog: std::env::var("LAB_PROJLOG").is_ok()', 'projlog: false', 1),  # 투사체 기록은 계산기 조사 전용
    ('crate::read_word(a)', 'crate::hooks::read_word(a)', 1),
    ('crate::read_word(sm.ctx[1] + 0x1368).unwrap_or(0) as i64', '120 /* 귀환 시전 틱 = 게임 설정 +0x1368 · 모드에선 설정 포인터가 없어 0.8.0b 계산기 실측값(300경기 모두 120) */', 1),
    ('crate::read_word(p + 0xf8 + k * 8)', 'crate::hooks::read_word(p + 0xf8 + k * 8)', 1),  # 12-09 선수 능력치(선수 구조체 +0xF8)
    ('unsafe { crate::rd(a) }', 'unsafe { crate::hooks::rd(a) }', 1),
    ('crate::GAME_BASE.load', 'crate::hooks::GAME_BASE.load', 1),
    ('let on = std::env::var("LAB_SPELLS").is_ok();', 'let on = true; // 게임: 늘 켬', 1),
    ('let team = std::env::var("LAB_SPELLS_TEAM").ok().and_then(|x| x.parse().ok());', 'let team: Option<u64> = None;', 1),
    ('dbg: std::env::var("LAB_SPELLDBG").is_ok()', 'dbg: false', 1),
    ('let Ok(p) = std::env::var("LAB_DASH") else { return Default::default() };', 'let Some(p) = crate::hooks::mod_file("dash.txt") else { return Default::default() };', 1),
    ('std::env::var("LAB_MAP").ok().and_then(|p| std::fs::read_to_string(p).ok())', 'crate::hooks::mod_file("map.txt").and_then(|p| std::fs::read_to_string(p).ok())', 1),
    ('let set = std::env::var("LAB_SPELLS_SET").unwrap_or_else(|_| crate::spcfg::c().loadout.join(","));', 'let set = crate::spcfg::c().loadout.join(",");', 1),
    # 12-02 2차: 우리 팀 주문 = (포지션, 챔피언) 표. 챔피언은 경기 첫 틱 이후에야 알 수 있어 setup 은 포지션 기본값만 넣고,
    #   경기 훅(matchhook)이 챔피언을 안 뒤 assign 으로 덮는다(실제 경기·화면 재생·다시보기 모두 같은 규칙 → 같은 결과).
    ('    pub fn slot_view(&self, i: usize) -> Vec<(Sp, usize)> {',
     '    /// 선수 i 의 주문 2개를 덮는다(게임 모드 전용 · 경기 훅이 (포지션, 챔피언) 표로) — 둘 다 알아볼 수 있을 때만\n'
     '    pub fn assign(&mut self, i: usize, p: &[String], why: &str, out: &mut String) {\n'
     '        let v: Vec<(Sp, usize)> = p.iter().filter_map(|x| parse(x)).map(|s| (s, 0)).collect();\n'
     '        if v.len() != 2 || i >= self.slots.len() { return; }\n'
     '        self.slots[i] = v;\n'
     '        let _ = writeln!(out, "{{\\"t\\":\\"loadout\\",\\"i\\":{i},\\"by\\":\\"{why}\\",\\"sp\\":\\"{:?}\\"}}", self.slots[i].iter().map(|x| x.0).collect::<Vec<_>>());\n'
     '    }\n'
     '    pub fn slot_view(&self, i: usize) -> Vec<(Sp, usize)> {', 1),
], HEAD.format('spells.rs'), ADDR)
