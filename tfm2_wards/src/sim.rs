//! 와드 엔진(wards.rs)이 부르는 `Sim` 을 SDK StableSim 으로 잇는 어댑터 — tfm2_summoner_spells `src/sim.rs` 에서 와드가 쓰는 것만.
//! 핸들 규칙(계산기와 같게): 선수 h = 선수 번호(0~9) · 개체 e = 개체 id + 1(0 = 없음).
use mod_api_stable::{SimCtxV1, StableSim};

pub struct Sim { p: *mut StableSim<'static> }
impl Sim {
    pub fn new(s: &mut StableSim<'_>) -> Self { Sim { p: s as *mut StableSim<'_> as *mut StableSim<'static> } }
    #[allow(clippy::mut_from_ref)]
    fn s(&self) -> &mut StableSim<'static> { unsafe { &mut *self.p } }
    /// world 데이터 포인터 — StableSim 첫 칸 = *mut SimCtxV1 · state 앞 칸 = world(계산기 Sim::world 와 같은 것) · 0 = 모름
    pub fn world(&self) -> usize {
        unsafe {
            let raw = *(self.p as *const *mut SimCtxV1);
            if raw.is_null() { return 0; }
            let st = (*raw).state as *const usize;
            if st.is_null() { return 0; }
            let w = st.read();
            if w < 0x10000 { 0 } else { w }
        }
    }
    pub fn tick_no(&self) -> usize { self.s().tick() }
    pub fn n_players(&self) -> usize { self.s().player_count() }
    pub fn origin(&self) -> Option<mod_api_stable::SimOriginV1> { self.s().sim_origin() }
    pub fn ent(&self, h: u64) -> u64 { self.s().player_at(h as usize).and_then(|p| p.champion()).map_or(0, |e| e.id() as u64 + 1) }
    pub fn pos(&self, e: u64) -> Option<(u64, u64)> { if e == 0 { return None; } self.s().get_entity(e as usize - 1).map(|x| x.pos()) }
    pub fn hp(&self, e: u64) -> Option<(usize, usize)> { if e == 0 { return None; } self.s().get_entity(e as usize - 1).map(|x| x.hp()) }
    /// 팀 team 이 개체 e 를 지금 볼 수 있나
    pub fn vis(&self, team: u64, e: u64) -> bool { e == 0 || self.s().is_visible(team as usize, e as usize - 1) }
    pub fn team_of(&self, h: u64) -> u64 { self.s().player_at(h as usize).map_or(9, |p| p.team() as u64) }
    pub fn team_of_ent(&self, e: u64) -> u64 { if e == 0 { return 9; } self.s().get_entity(e as usize - 1).map_or(9, |x| x.team() as u64) }
    pub fn alive(&self, e: u64) -> bool { e != 0 && self.s().get_entity(e as usize - 1).map_or(false, |x| x.is_alive()) }
    /// 개체 종류(1 미니언 · 2 정글 · 3 에픽 · 4 세르펜 · 5 포탑 · 6 넥서스 · 99 모름)
    pub fn kind(&self, e: u64) -> u32 { if e == 0 { return 99; } self.s().get_entity(e as usize - 1).and_then(|x| x.kind()).map_or(99, |k| k.code() as u32) }
    pub fn entities(&self) -> Vec<u64> { let s = self.s(); (0..s.entity_count().min(4096)).filter_map(|k| s.entity_at(k)).map(|x| x.id()).filter(|&id| id != usize::MAX).map(|id| id as u64 + 1).collect() }
    /// 이펙트를 좌표에(게임 view effect · 이름은 setting/ward_view 에 등록)
    /// `ticks` = LoopAnimation 이펙트가 떠 있을 틱 수(0 이면 게임이 만들지 않음)
    pub fn fx_at(&self, name: &str, caster_e: u64, x: u64, y: u64, ticks: u64) -> bool {
        if caster_e == 0 { return false; }
        self.s().play_view_effect(name, caster_e as usize - 1, &mod_api_stable::InputTargetV1::pos(x, y), 0, 0, ticks)
    }
}
