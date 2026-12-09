//! 게임 0.8.0 상수·구조체 접근(2026-12-09 손 재핀 — 값은 tfm2_inhibitor 0.8.0 판정과 같음 · REPORT tfm2_cannon_minion RE 2026-12-09_0.8.0-재핀판정.md) — tfm2_inhibitor v0.2.4 game.rs 에서 대포 미니언이 쓰는 것만 옮겼다(2026-12-05 분리).
//! 근거 = mods_report\tfm2_inhibitor\RE\2026-11-26_*.md · RE\2026-12-02_0.8.0b-재핀판정.md · RE\2026-12-04(모르가드 관문)
//!        · RE\2026-12-05_0.7.4-대포·모르가드-대응값.md · RE\2026-12-05_대포미니언-골드칸.md
//! ⚠RVA·오프셋은 버전 종속 — 0.7.4 값은 tools\build_074.py 의 표(TABLE)가 정본. 여기 값을 바꾸면 그 표도 같이.
#![allow(dead_code)]
use crate::mem::*;

// ── RVA (0.8.0 · 괄호 = 0.8.0b) ─────────────────────────────────────────────────────────
pub const RVA_MOBATICK: usize = 0x1c0da30;     // (0x1ba2ab0) fn(&mut World, &GameContext, &mut Rng, &mut Option<&mut Vec<Event>>)
pub const RVA_SPAWN_MINION: usize = 0x1ba4d20; // (0x1b35690) fn(out, &GameSetting, tutorial u8, tick, team, line u8, buffed u8, is_melee u8)
pub const RVA_ENTITY_CLONE: usize = 0x1c52a30; // (0x1be8880) <Entity as Clone>::clone(out, &src)
pub const RVA_ADD_ENTITY: usize = 0x1c02750;   // (0x1b97630) World::add_entity(World, &mut Entity /*move*/) -> id
pub const RVA_ADD_BUFF: usize = 0x1f42e70;     // (0x1ca6eb0) Entity::add_buff(&mut Entity, &BuffState 0x120)
/// Minion::run_action 안 「대상 중심거리² < imm 이어야 사거리 판정으로 간다」 관문 — `mov r64,imm64`(80000²+1) · `cmp` · `jae`
/// (RE 2026-12-04 §5 · exe 전역 1히트). imm64 만 바꾼다(모르가드 대포가 포탑 밖에서 쏘게).
pub const RVA_MINION_RANGE_GATE: usize = 0x1bc7aba; // (0x1b62517) · 0.8.0 cmp 레지스터 r10 → r8
pub const GATE_ORIG: [u8; 15] = [0x48, 0xb9, 0x01, 0x40, 0x78, 0x7d, 0x01, 0x00, 0x00, 0x00, 0x49, 0x39, 0xc8, 0x0f, 0x83]; // 0.8.0 cmp r8,rcx (0.8.0b 49 39 ca = cmp r10,rcx)
pub const GATE_VANILLA: u64 = 80000;
/// 진입 훅 공통 원본 12B (push rbp,r15,r14,r13,r12,rsi,rdi,rbx — rip 상대 없음)
pub const PRO_PUSH8: [u8; 12] = [0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53];
pub const PRO_MOBATICK_TAIL: [u8; 4] = [0xb8, 0x48, 0x1e, 0x00]; // mov eax,0x1e48 (0.8.0b = b8 78 1e 00 · 0.7.4 = b8 d8 1b 00)
pub const PRO_SPAWN_TAIL: [u8; 4] = [0xb8, 0x18, 0x12, 0x00];    // mov eax,0x1218 (0.7.4 = b8 78 10 00)

// ── World ────────────────────────────────────────────────────────────────
pub const W_DENSE_PTR: usize = 0x800;
pub const W_DENSE_LEN: usize = 0x808;
pub const W_TICK: usize = 0x143E8; // 0.8.0b 0x143D0
pub const W_INIT_DONE: usize = 0x14794; // (0.8.0b 0x1477C) u8 — 포탑·넥서스·챔피언 생성 끝나면 1
pub const ENT_STRIDE: usize = 0x788;

// ── GameContext ──────────────────────────────────────────────────────────
pub const C_MODE: usize = 0x38;      // u8 TutorialType — 0/8 = 5v5 풀맵
pub const C_NO_MINION: usize = 0x3A; // u8 — 0 이 아니면 미니언 단계 건너뜀

// ── Entity ───────────────────────────────────────────────────────────────
pub const E_TEAM: usize = 0x8;
pub const E_KIND: usize = 0xC8;     // u32: 3 Minion 4 Tower 5 Nexus
pub const E_MN_IS_RANGE: usize = 0x178; // Minion is_range bool
pub const E_MN_LINE: usize = 0x17A; // Minion line u8 0 Top 1 Mid 2 Bot
pub const E_MN_GOLD: usize = 0x110; // Minion 처치 골드 u64 — 스폰 때 확정 · 사망 때 그대로 막타 1명에게
pub const E_ID: usize = 0x640;
pub const E_MAX_HP: usize = 0x6A8;
pub const E_HP: usize = 0x6F0;
pub const E_SPAWN_TICK: usize = 0x700; // add_entity 가 현재 틱을 쓴다
pub const E_BUF_PTR: usize = 0x350;  // 버프 목록 Vec<BuffState 0x120>
pub const E_BUF_LEN: usize = 0x358;
pub const E_RANGE_BONUS: usize = 0x4A8; // 버프 합산 사거리(버프 추가·제거 때 Σ BuffState.range 로 덮어씀)
pub const E_ATK_CAST_TAG: usize = 0x530; // 공격 효과 casting tag
pub const E_RADIUS: usize = 0x708;  // 충돌 반지름(미니언 10000)

pub const KIND_MINION: u32 = 3;
pub const KIND_TOWER: u32 = 4;

// ── BuffState (0x120 · 두 버전 같음) ─────────────────────────────────────
pub const BUFF_SIZE: usize = 0x120;
pub const B_NAME_LEN: usize = 0x0;
pub const B_NAME: usize = 0x4;
pub const B_DURATION: usize = 0x48; // 0 Permanent
pub const B_ATTACK_MULT: usize = 0x5C;
pub const B_DEFENCE: usize = 0x68;
pub const B_MR: usize = 0x78;
pub const B_HP_MULT: usize = 0x84;
pub const B_RANGE: usize = 0xC8;    // u64 사거리 가산
pub const B_RADIUS_MULT: usize = 0x100;
pub const EPIC_MINION_BUFF: &[u8] = b"epic_minion_buff"; // 모르가드(Minion::update_buff 가 30틱마다 붙였다 뗌)
/// tfm2_inhibitor 의 슈퍼미니언 버프 이름 — 그 라인 웨이브에 슈퍼미니언이 나왔으면 대포를 넣지 않는다(롤 규칙)
pub const INHIB_SUPER_BUFF: &[u8] = b"inhibitor_super_minion";
/// tfm2_inhibitor v0.2.1~v0.2.4 가 넣던 대포 버프 이름 — 보이면 옛 억제기 모드도 대포를 넣고 있다(두 배)
pub const INHIB_OLD_CANNON_BUFF: &[u8] = b"inhibitor_cannon_minion";

pub type FnClone = extern "win64" fn(*mut u8, *const u8) -> usize;
pub type FnAddEntity = extern "win64" fn(usize, *mut u8) -> u64;
pub type FnAddBuff = extern "win64" fn(usize, *const u8);

/// 살아 있는 엔티티 dense 배열 (ptr, len)
pub unsafe fn dense(w: usize) -> Option<(usize, usize)> {
    let p = rd_u64(w + W_DENSE_PTR)? as usize;
    let n = rd_u64(w + W_DENSE_LEN)? as usize;
    if n > 100_000 || (n > 0 && !ptr_ok(p)) { return None; }
    Some((p, n))
}
