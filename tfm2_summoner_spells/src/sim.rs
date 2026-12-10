//! 계산기 엔진(engine.rs)이 부르는 `Sim` 을 SDK StableSim 으로 잇는 어댑터.
//! 핸들 규칙(계산기와 같게): 선수 h = 선수 번호(0~9) · 개체 e = 개체 id + 1(0 = 없음).
//! 개체 포인터(사거리 계산·AI 신호 대조용) = SimCtxV1.state 앞 두 칸 = 게임 world fat 포인터(계산기 Sim 과 같은 배치 — ⬜게임에서 검증: hooks::verify_world).
use mod_api_stable::{AttackTypeV1, CcKindV1, CcV1, DamageTypeV1, SimCtxV1, StableSim};

pub struct Sim { p: *mut StableSim<'static> }
impl Sim {
    pub fn new(s: &mut StableSim<'_>) -> Self { Sim { p: s as *mut StableSim<'_> as *mut StableSim<'static> } }
    #[allow(clippy::mut_from_ref)]
    fn s(&self) -> &mut StableSim<'static> { unsafe { &mut *self.p } }
    /// (world 데이터, world vtable) — StableSim 첫 칸 = *mut SimCtxV1 (필드 하나짜리 구조체)
    pub fn world(&self) -> Option<(usize, usize)> {
        unsafe {
            let raw = *(self.p as *const *mut SimCtxV1);
            if raw.is_null() { return None; }
            let st = (*raw).state as *const usize;
            if st.is_null() { return None; }
            let (w, v) = (st.read(), st.add(1).read());
            if w < 0x10000 || v < 0x10000 { None } else { Some((w, v)) }
        }
    }
    pub fn tick_no(&self) -> usize { self.s().tick() }
    pub fn n_players(&self) -> usize { self.s().player_count() }
    pub fn origin(&self) -> Option<mod_api_stable::SimOriginV1> { self.s().sim_origin() }
    pub fn champ_name(&self, h: u64) -> String { self.s().player_at(h as usize).and_then(|p| p.champion()).and_then(|e| e.name()).unwrap_or_default() }

    pub unsafe fn ent(&self, h: u64) -> u64 { self.s().player_at(h as usize).and_then(|p| p.champion()).map_or(0, |e| e.id() as u64 + 1) }
    pub unsafe fn pos(&self, e: u64) -> Option<(u64, u64)> { if e == 0 { return None; } self.s().get_entity(e as usize - 1).map(|x| x.pos()) }
    pub unsafe fn hp(&self, e: u64) -> Option<(usize, usize)> { if e == 0 { return None; } self.s().get_entity(e as usize - 1).map(|x| x.hp()) }
    /// 12-02: 팀 team 이 개체 e(핸들 = id+1)를 지금 볼 수 있나(부쉬·시야 밖이면 false) — 계산기 lab.rs vis 와 같은 칸
    pub unsafe fn vis(&self, team: u64, e: u64) -> bool { e == 0 || self.s().is_visible(team as usize, e as usize - 1) }
    /// 계산기 투사체 기록(조사 전용 · 게임에선 꺼 둠 — projlog false)용 자리
    pub unsafe fn proj_list(&self) -> Vec<(u64, u64, u64, u64, usize, bool)> { vec![] }
    pub unsafe fn team_of(&self, h: u64) -> u64 { self.s().player_at(h as usize).map_or(9, |p| p.team() as u64) }
    pub unsafe fn alive(&self, e: u64) -> bool { e != 0 && self.s().get_entity(e as usize - 1).map_or(false, |x| x.is_alive()) }
    pub unsafe fn cds(&self, h: u64) -> Option<[usize; 4]> { self.s().player_at(h as usize).and_then(|p| p.cooldowns()).map(|(a, b, c, d)| [a, b, c, d]) }
    pub unsafe fn lane(&self, h: u64) -> u64 { self.s().player_at(h as usize).and_then(|p| p.lane()).map_or(9, |l| l.code() as u64) }
    pub unsafe fn towers(&self) -> Vec<(u64, u64, bool)> {
        let s = self.s(); let n = s.tower_count().min(64);
        (0..n).map(|k| { let id = s.tower_id_at(k); let (t, a) = s.get_entity(id).map_or((9, false), |x| (x.team() as u64, x.is_alive())); (id as u64 + 1, t, a) }).collect()
    }
    /// 개체 포인터 — 게임 world vtable +0x208(계산기 Sim::ent_ptr 와 같음 · 0.7.4)
    pub unsafe fn ent_ptr(&self, e: u64) -> usize {
        if e == 0 { return 0; }
        let Some((w, v)) = self.world() else { return 0 };
        let f: unsafe extern "win64" fn(usize, usize) -> usize = std::mem::transmute(*((v + 0x208) as *const usize));
        let p = f(w, e as usize - 1); if p < 0x10000 { 0 } else { p }
    }
    /// 선수 포인터 — world vtable +0x180(계산기 Sim::player_mut · AI 판단 함수 인자 대조용)
    pub unsafe fn player_ptr(&self, h: u64) -> usize {
        let Some((w, v)) = self.world() else { return 0 };
        let f: unsafe extern "win64" fn(usize, usize) -> usize = std::mem::transmute(*((v + 0x180) as *const usize));
        f(w, h as usize)
    }
    pub unsafe fn sp_heal(&self, caster: u64, target: u64, amt: usize) { if caster > 0 && target > 0 { self.s().heal(caster as usize - 1, target as usize - 1, amt); } }
    pub unsafe fn sp_buff(&self, e: u64, b: &crate::engine::BuffV1) {
        const _: () = assert!(std::mem::size_of::<crate::engine::BuffV1>() == std::mem::size_of::<mod_api_stable::BuffV1>());
        if e > 0 { self.s().add_buff(e as usize - 1, &*(b as *const crate::engine::BuffV1 as *const mod_api_stable::BuffV1)); }
    }
    pub unsafe fn sp_pos(&self, e: u64, x: u64, y: u64) -> bool { e > 0 && self.s().entity_set_pos(e as usize - 1, x, y) }
    pub unsafe fn sp_clearcc(&self, e: u64) -> usize { if e == 0 { 0 } else { self.s().entity_clear_cc(e as usize - 1) } }
    pub unsafe fn sp_shield(&self, e: u64, amt: usize, dur: usize) -> bool { e > 0 && self.s().entity_add_shield(e as usize - 1, amt, dur) }
    pub unsafe fn sp_dmg_fixed(&self, src: u64, tgt: u64, amt: usize) -> bool { src > 0 && tgt > 0 && self.s().deal_damage_typed(src as usize - 1, tgt as usize - 1, amt, DamageTypeV1::Fixed, AttackTypeV1::Dot) }
    /// 12-10 텔레포트 채널 중 스킬 금지: 자신에게 짧은 BlockSkill(4) CC — 채널 동안 매 틱 다시 건다(취소·도착하면 몇 틱 안에 저절로 풀림)
    pub unsafe fn sp_block_attack(&self, e: u64, ticks: u64) { if e > 0 { self.s().apply_cc(e as usize - 1, &CcV1::of_kind(CcKindV1::BlockAttack, ticks)); } }
    pub unsafe fn sp_block_skill(&self, e: u64, ticks: u64) { if e > 0 { self.s().apply_cc(e as usize - 1, &CcV1::of_kind(CcKindV1::BlockSkill, ticks)); } }
    pub unsafe fn sp_cc(&self, e: u64) -> Vec<(u32, u64)> {
        let Some(x) = (if e == 0 { None } else { self.s().get_entity(e as usize - 1) }) else { return vec![] };
        (0..x.cc_count().min(16)).filter_map(|k| x.cc_at(k)).map(|c| (c.kind, c.tick)).collect()
    }
    /// 계산기 pget(칸, 개체) — 계산기는 classic SDK vtable 칸을 직접 부른다. 엔진이 쓰는 칸만 옮김:
    ///   136 = 보호막 · 696 = 개체 종류(1 미니언 · 2 정글 · 3 에픽 · 4 세르펜 · 5 포탑 · 6 넥서스 — stable EntityKindV1 코드와 같은 값) · 88 = 팀
    pub unsafe fn pget(&self, o: usize, e: u64) -> u64 {
        if e == 0 { return 0; }
        let Some(x) = self.s().get_entity(e as usize - 1) else { return if o == 696 { 99 } else { 0 } };
        match o { 696 => x.kind().map_or(99, |k| k.code() as u64), 88 => x.team() as u64, _ => x.shield() as u64 }
    }
    /// 계산기 ent_bool(104) = 살아 있나
    pub unsafe fn ent_bool(&self, _o: usize, e: u64) -> bool { self.alive(e) }
    /// 개체 목록(핸들 = id + 1)
    pub unsafe fn entities(&self) -> Vec<u64> { let s = self.s(); (0..s.entity_count().min(4096)).filter_map(|k| s.entity_at(k)).map(|x| x.id()).filter(|&id| id != usize::MAX).map(|id| id as u64 + 1).collect() }
    /// 계산기 player_mut = 선수 포인터
    pub unsafe fn player_mut(&self, h: u64) -> usize { self.player_ptr(h) }
    /// 표시용 버프 떼기(텔레포트 취소·도착)
    pub unsafe fn sp_unbuff(&self, e: u64, name: &str) -> usize { if e == 0 { 0 } else { self.s().entity_remove_buff(e as usize - 1, name) } }
    pub unsafe fn buffs(&self, e: u64) -> usize { if e == 0 { 0 } else { self.s().get_entity(e as usize - 1).map_or(0, |x| x.buff_count()) } }
    /// 이펙트(게임 view effect · 이름은 setting/ssp_view 에 등록) — 대상 개체를 따라가거나 좌표에
    pub fn fx_on(&self, name: &str, caster_e: u64, target_e: u64, time: u64) -> bool {
        if caster_e == 0 || target_e == 0 { return false; }
        self.s().play_view_effect(name, caster_e as usize - 1, &mod_api_stable::InputTargetV1::target(target_e as usize - 1), 0, 0, time)
    }
    pub fn fx_at(&self, name: &str, caster_e: u64, x: u64, y: u64, time: u64) -> bool {
        if caster_e == 0 { return false; }
        self.s().play_view_effect(name, caster_e as usize - 1, &mod_api_stable::InputTargetV1::pos(x, y), 0, 0, time)
    }
}
