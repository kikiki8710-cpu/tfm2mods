//! 게임 0.8.0b 상수·구조체 접근 (근거 = mods_report\tfm2_inhibitor\RE\2026-11-26_*.md · 0.8.0b 재핀/오프셋 = RE\2026-12-02_0.8.0b-재핀판정.md · 정적 RE).
//! ⚠RVA·오프셋은 버전 종속 — 패치 때 MIG 매니페스트(tfm2_inhibitor.json)로 재핀.
//! 0.8.0b 엔티티 배치(0.7.4 대비): 앞 0x10~0x68 사이 +0x48 · 변형 블록(kind 포함 0x1D8B) +0x60 · 0x2C8 뒤 +0x78 · 0x5B8~0x668 +0x88
//!   · 0x670/0x678 +0x90 · 0x680~0x698 +0xB8 · 0x6A8~0x6B0 +0xD0 · can_target 0x6B1 → 0x784 · stride 0x6B8 → 0x788.
#![allow(dead_code)]
use crate::mem::*;

// ── RVA (0.8.0b) ─────────────────────────────────────────────────────────
pub const RVA_MOBATICK: usize = 0x1ba2ab0;     // game.rs L2082 · fn(&mut World, &GameContext, &mut Rng, &mut Option<&mut Vec<Event>>)
pub const RVA_TOWER_UPDATE: usize = 0x20130d0; // tower.rs L210 · fn(World, &vt, &mut Rng, &GameContext, [rsp+28] id, [rsp+30] events)
pub const RVA_SPAWN_MINION: usize = 0x1b35690; // fn(out, &GameSetting, tutorial u8, tick, team, line u8, buffed u8, is_melee u8)
pub const RVA_ENTITY_CLONE: usize = 0x1be8880; // <Entity as Clone>::clone(out, &src)
pub const RVA_ADD_ENTITY: usize = 0x1b97630;   // World::add_entity(World, &mut Entity /*move*/) -> id
pub const RVA_ADD_BUFF: usize = 0x1ca6eb0;     // Entity::add_buff(&mut Entity, &BuffState 0x120)
pub const RVA_RECALC: usize = 0x1c9b7b0;       // 계산 스탯 재계산(+0x780 dirty 일 때만)
pub const RVA_VT_MOBA_A: usize = 0x479dc50;    // Moba World vtable(내부 &dyn) — 타워 update rdx 대조 (+0x1A8 add_entity · +0x1C0 MOBATICK · +0x208 get)
/// v0.2.2 Minion::run_action(0x1b61ab0) 안 「대상 중심거리² < imm 이어야 사거리 판정으로 간다」 관문 — `mov rcx,imm64`(80000²+1)
/// · `cmp r10,rcx` · `jae` (RE 2026-12-04 §5 · exe 전역 1히트). imm64 만 바꾼다(모르가드 대포가 포탑 밖에서 쏘게).
pub const RVA_MINION_RANGE_GATE: usize = 0x1b62517;
pub const GATE_ORIG: [u8; 15] = [0x48, 0xb9, 0x01, 0x40, 0x78, 0x7d, 0x01, 0x00, 0x00, 0x00, 0x49, 0x39, 0xca, 0x0f, 0x83];
pub const GATE_VANILLA: u64 = 80000;
/// 위 세 진입 훅 공통 원본 12B (push rbp,r15,r14,r13,r12,rsi,rdi,rbx — rip 상대 없음)
pub const PRO_PUSH8: [u8; 12] = [0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53];
pub const PRO_MOBATICK_TAIL: [u8; 4] = [0xb8, 0x78, 0x1e, 0x00]; // mov eax,0x1e78 (0.7.4 = b8 d8 1b 00)
pub const PRO_TOWER_TAIL: [u8; 4] = [0x48, 0x81, 0xec, 0x78];    // sub rsp,0x178 (0.7.4 와 같음)
pub const PRO_SPAWN_TAIL: [u8; 4] = [0xb8, 0x18, 0x12, 0x00];    // mov eax,0x1218 (0.7.4 = b8 78 10 00)

// ── World (0.8.0b · 크기 0x14AC0 → 0x14BD0 · 아래 필드 전부 +0xD0) ──────────
pub const W_DENSE_PTR: usize = 0x800;
pub const W_DENSE_LEN: usize = 0x808;
pub const W_SLOTS_PTR: usize = 0x818; // u32 dense idx, u32::MAX = 빈칸
pub const W_SLOTS_LEN: usize = 0x820;
pub const W_TICK: usize = 0x143D0;
// kind 별 id 목록 Vec<u64>(insert L72 가 push · RE-C §4) — 타워 / 넥서스
pub const W_TOWERS_PTR: usize = 0x10700;
pub const W_TOWERS_LEN: usize = 0x10708;
pub const W_NEXUS_PTR: usize = 0x10748;
pub const W_NEXUS_LEN: usize = 0x10750;
pub const W_INIT_DONE: usize = 0x1477C; // u8 — L2053(포탑·넥서스·챔피언 생성) 끝나면 1
pub const ENT_STRIDE: usize = 0x788;

// ── GameContext ──────────────────────────────────────────────────────────
pub const C_SETTING: usize = 0x8;
pub const C_MAPDEF: usize = 0x20;
pub const C_MODE: usize = 0x38;      // u8 TutorialType — 0/8 = 5v5 풀맵(쌍둥이 있음)
pub const C_NO_MINION: usize = 0x3A; // u8 — 0 이 아니면 미니언 단계 건너뜀(추정)
// MapDef.towers Vec<TowerDef{pos:[(u64,u64);2], ty:u8}> (0x28B)
pub const M_TOWERS_PTR: usize = 0x50;
pub const M_TOWERS_LEN: usize = 0x58;
pub const TD_SIZE: usize = 0x28;
pub const TD_TY: usize = 0x20;

// ── Entity ───────────────────────────────────────────────────────────────
pub const E_FACTION: usize = 0x0;  // u8 0 = Team (0.8.0b 그대로 — 언락 단계 `cmp qword [e],0`)
pub const E_TEAM: usize = 0x8;     // (그대로 — `cmp qword [e+8],team`)
pub const E_LAST_ATK_TAG: usize = 0x70;   // 0.7.4 0x28 → 0.8.0b 0x70 (Option 태그 + id +0x78 · MOBATICK `cmp byte [e+0x70],0; mov [e+0x78]`)
pub const E_KIND: usize = 0xC8;    // u32: 3 Minion 4 Tower 5 Nexus (0.7.4 0x68 · 변형 블록 0x1D8B 시작)
pub const E_TW_STATE: usize = 0xD0;   // Tower: 0 Idle / 1 Attacking (0.7.4 0x70)
pub const E_TW_NEAREST: usize = 0xE8; // Tower: nearest_enemy 태그 0 = None (0.7.4 0x88)
pub const E_TW_LASTHIT: usize = 0x108; // Tower: last_hit 태그 −1 = None (0.7.4 0xA8)
pub const E_TW_STAT_HP: usize = 0x138; // Tower stat 사본(+0x128) 의 hp (0.7.4 0xD8 · 변형 블록 +0x60 승계 — 추정)
pub const E_TW_CD: usize = 0x170;      // (0.7.4 0x110)
pub const E_TW_TY: usize = 0x188;  // u8 TowerType (0.7.4 0x128)
pub const E_MN_LINE: usize = 0x17A; // Minion line u8 0 Top 1 Mid 2 Bot (0.7.4 0x11A)
pub const E_MN_IS_RANGE: usize = 0x178; // Minion is_range bool (0.7.4 0x118)
pub const E_MN_GOLD: usize = 0x110;  // Minion 처치 골드 u64 — 스폰 때 확정 · 사망 때 그대로 막타 1명에게(0.7.4 0xB0 · RE 2026-12-05 골드칸)
pub const E_ID: usize = 0x640;      // (0.7.4 0x5B8)
pub const E_BASE_HP: usize = 0x660; // (0.7.4 0x5D8)
pub const E_MAX_HP: usize = 0x6A8;  // (0.7.4 0x620)
pub const E_POS_X: usize = 0x6E0;   // (0.7.4 0x658)
pub const E_POS_Y: usize = 0x6E8;   // (0.7.4 0x660)
pub const E_HP: usize = 0x6F0;      // (0.7.4 0x668)
pub const E_SPAWN_TICK: usize = 0x700; // (0.7.4 0x670)
pub const E_BUF_PTR: usize = 0x350;  // 버프 목록 Vec<BuffState 0x120> (cap +0x348 · len +0x358)
pub const E_BUF_LEN: usize = 0x358;
pub const E_RANGE_BONUS: usize = 0x4A8; // 버프 합산 사거리(합산 0x1c986b0 이 버프 추가·제거 때 Σ BuffState.range 로 덮어씀)
pub const E_ATK_CAST_TAG: usize = 0x530; // 공격 효과 casting tag(0 = 자기 반지름 더함)
pub const E_RADIUS: usize = 0x708;  // 충돌 반지름(미니언 10000)
pub const E_DMG_WIN: usize = 0x738; // +team*8 (0x738/0x740), +0x748/+0x750(block) (0.7.4 0x680)
pub const E_ATK_TYPE: usize = 0x778; // (0.7.4 0x6A8)
pub const E_DIRTY: usize = 0x780;    // (0.7.4 0x6B0)
pub const E_CAN_TARGET: usize = 0x784; // (0.7.4 0x6B1 — 바로 뒤가 아니다: 0x781~0x783 은 다른 u8)

pub const KIND_MINION: u32 = 3;
pub const KIND_TOWER: u32 = 4;
pub const KIND_NEXUS: u32 = 5;
pub const TY_TWIN_A: u8 = 3;
pub const TY_TWIN_B: u8 = 4;

// ── BuffState (0x120) ────────────────────────────────────────────────────
pub const BUFF_SIZE: usize = 0x120;
pub const B_NAME_LEN: usize = 0x0;
pub const B_NAME: usize = 0x4;
pub const B_DURATION: usize = 0x48; // 0 Permanent
pub const B_ATTACK: usize = 0x58;
pub const B_ATTACK_MULT: usize = 0x5C;
pub const B_DEFENCE: usize = 0x68;
pub const B_HP: usize = 0x70;
pub const B_MR: usize = 0x78;
pub const B_HP_MULT: usize = 0x84;
pub const B_RANGE: usize = 0xC8;    // u64 사거리 가산(RE 2026-12-04 §1)
pub const B_RADIUS_MULT: usize = 0x100;
pub const EPIC_MINION_BUFF: &[u8] = b"epic_minion_buff"; // 모르가드(Minion::update_buff 0x1b63370 가 30틱마다 붙였다 뗌)

/// 미니언 스폰점(하드코딩 · MapDef lanes 를 안 봄) [team][line] = (x, y)
pub const MINION_SPAWN: [[(u64, u64); 3]; 2] = [
    [(80000, 820000), (144000, 817000), (144000, 880000)],
    [(820000, 80000), (817000, 144000), (880000, 144000)],
];

pub type FnClone = extern "win64" fn(*mut u8, *const u8) -> usize;
pub type FnAddEntity = extern "win64" fn(usize, *mut u8) -> u64;
pub type FnAddBuff = extern "win64" fn(usize, *const u8);
pub type FnRecalc = extern "win64" fn(usize);

/// id → 엔티티 포인터 (get_entity 0.8.0b 0x1b9b6a0 · vtable +0x208 과 같은 식, 유령 슬롯 폴백 제외)
pub unsafe fn entity_by_id(w: usize, id: u64) -> Option<usize> {
    let slen = rd_u64(w + W_SLOTS_LEN)?;
    if id >= slen { return None; }
    let sptr = rd_u64(w + W_SLOTS_PTR)? as usize;
    let idx = rd_u32(sptr + 4 * id as usize)?;
    if idx == u32::MAX { return None; }
    let dlen = rd_u64(w + W_DENSE_LEN)?;
    if idx as u64 >= dlen { return None; }
    let dptr = rd_u64(w + W_DENSE_PTR)? as usize;
    if !ptr_ok(dptr) { return None; }
    Some(dptr + ENT_STRIDE * idx as usize)
}

/// 살아 있는 엔티티 dense 배열 (ptr, len)
pub unsafe fn dense(w: usize) -> Option<(usize, usize)> {
    let p = rd_u64(w + W_DENSE_PTR)? as usize;
    let n = rd_u64(w + W_DENSE_LEN)? as usize;
    if n > 100_000 || (n > 0 && !ptr_ok(p)) { return None; }
    Some((p, n))
}

/// MapDef 에서 ty 의 첫 TowerDef pos[team]
pub unsafe fn mapdef_tower_pos(ctx: usize, ty: u8, team: usize) -> Option<(u64, u64)> {
    let m = rd_u64(ctx + C_MAPDEF)? as usize;
    if !ptr_ok(m) { return None; }
    let p = rd_u64(m + M_TOWERS_PTR)? as usize;
    let n = rd_u64(m + M_TOWERS_LEN)? as usize;
    if n == 0 || n > 64 || !ptr_ok(p) { return None; }
    for i in 0..n {
        let td = p + i * TD_SIZE;
        if rd_u8(td + TD_TY)? == ty {
            let x = rd_u64(td + team * 16)?;
            let y = rd_u64(td + team * 16 + 8)?;
            return Some((x, y));
        }
    }
    None
}
