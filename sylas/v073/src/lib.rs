//! 사일러스 궁 강탈 (게임 0.8.0 베타 · 공식 stable API · 게임 함수 훅 0개)
//!  - sylas:take   : 대상 챔피언 이름을 버프(sylas_src_<챔피언>)로 기억하고, 그 궁 칸을 복사해 보관(주인이 죽어도 유지)하고,
//!                   sylas_stolen(HOLD_TICKS) 을 붙이고 궁 쿨을 돌려준다.
//!  - sylas:use    : 보관한 궁을 사일러스 이름으로 실행하고, 궁 자체에 후속 입력이 있으면 그 입력까지 유지한다.
//!  - sylas:motion : 매 틱, 훔친 궁의 겹침 그림 버프.
//!    + 화면만: 훔친 궁이 건 원본 동작 이름(ult, ult_loop…)을 사일러스 전용 이름(<챔피언>_<동작>)으로, 변신 궁 동안은 색판 이름으로 바꿔 재생한다(화면만).
//!  동작 재생 = 화면 이벤트(코드 13 CasterAnimation · 코드 3 SetAnimation)를 이번 틱 수집기에 직접 넣는다(화면 전용 · 전투 상태 무변경).
//!    데이터의 CasterAnimation 효과는 시전자 행동 상태(+0xd0)를 지우므로 쓰지 않는다. 이름이 run…idle 이면 대기·달리기가 덮지 못한다.
//!  ⚠ 0.8.0 베타의 구조체 오프셋에 기대므로 다른 버전이면 아무것도 하지 않는다(ok()).
use mod_api_stable::*;
mod borrowed;
mod pack_kit;
mod table;
use table::TABLE;
mod sheet_tags;
use sheet_tags::SHEET_TAGS;

const EXE_STAMP: u32 = include!("exe_stamp.in");
/// 0.8.0 베타 엔티티 궁 슬롯(시전 개시 함수 0x1ca68e0).
const E_ARC: usize = 0x5a8;
const E_VT: usize = 0x5b0;
const E_START: usize = 0x5c8;
const E_TGT: usize = 0x5d0;
const E_ATK: usize = 0x5d4;
const E_CAST: usize = 0x5d8;
const ACTION_STRIDE: usize = 0x38;
/// 엔티티 행동 상태(0 없음 1 귀환 2 이동 3 평타 4 스킬 5 스킬2 6 궁) · 경과 틱(이동이면 목표 x,y) · 속도%
const E_KIND: usize = 0xc8;
const E_STATE: usize = 0xd0;
const E_A: usize = 0xd8;
const E_B: usize = 0xe0;
const VT_GET: usize = 0x208;
const VT_QUEUE: usize = 0x260;
const SRC: &str = "sylas_src_";
/// 훔친 궁을 들고 있는 동안 붙는 버프(궁 데이터의 SwitchByBuff 가 이것을 본다). 쓰면 지운다 = 원래 궁으로.
const STOLEN: &str = "sylas_stolen";
/// 훔친 궁 보관 시간(틱 · 60틱 = 1초). 이 안에 안 쓰면 버려진다.
const HOLD_TICKS: usize = 3600;
/// 훔친 궁을 쓰는 동안 사일러스 공격력·마력을 원래 주인 값으로 맞추는 버프(피해량 = 주인 기준 · 유저 지시 11-27)
const POWER: &str = "sylas_owner_power";
/// 주인 스탯 보정 창(이 버프가 있는 동안 POWER 를 켰다 껐다 한다 · 자체 능력치 없음)
const PWWIN: &str = "sylas_owner_power_win";
/// (World, 사일러스 id) -> 공여자의 공격력·주문력. 자기 동작이 끝난 뒤 현재 스탯 기준으로 보정한다.
static PWMAP: std::sync::Mutex<Vec<((usize, usize), (usize, usize))>> = std::sync::Mutex::new(Vec::new());
fn pw_put(key: (usize, usize), d: (usize, usize)) {
    let mut v = PWMAP.lock().unwrap_or_else(|e| e.into_inner());
    v.retain(|(x, _)| *x != key);
    if v.len() >= 4096 { v.remove(0); }
    v.push((key, d));
}
fn pw_get(key: (usize, usize)) -> Option<(usize, usize)> { PWMAP.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|(x, _)| *x == key).map(|x| x.1) }
fn pw_buff(d: (i32, i32), ticks: usize) -> BuffV1 { let mut b = BuffV1::timed(POWER, ticks.max(1)); b.attack = d.0; b.magic_power = d.1; b }

/// 뺏는 순간 복사해 둔 주인의 궁 칸. 효과 Arc 는 우리가 참조 하나를 들고 있어 주인이 죽어도 살아 있다.
#[derive(Clone, Copy)]
struct Kept {
    action: Action,
    owner: usize,
    pw: (usize, usize),
    extra: [Option<Action>; 2],
    follow: borrowed::Follow,
}
#[derive(Clone, Copy)]
struct Action { arc: usize, evt: usize, atk: u32, cast: u32, tgt: u32, start: u64, range: u64 }
/// (World 주소, 사일러스 id) -> 보관한 궁. 경기마다 World 가 다르고 백그라운드 경기는 다른 스레드에서 돈다.
static KEPT: std::sync::Mutex<Vec<((usize, usize), Kept)>> = std::sync::Mutex::new(Vec::new());
fn kept_put(key: (usize, usize), k: Kept) {
    let mut v = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(i) = v.iter().position(|(x, _)| *x == key) { release_kept(v.remove(i).1, true); }
    if v.len() >= 4096 { release_kept(v.remove(0).1, true); }
    v.push((key, k));
}
fn kept_take(key: (usize, usize)) -> Option<Kept> {
    let mut v = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    let i = v.iter().position(|(x, _)| *x == key)?;
    Some(v.remove(i).1)
}
fn kept_get(key: (usize, usize)) -> Option<Kept> {
    KEPT.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|(k, _)| *k == key).map(|(_, value)| *value)
}
fn kept_follow(key: (usize, usize), follow: borrowed::Follow) {
    if let Some((_, value)) = KEPT.lock().unwrap_or_else(|e| e.into_inner()).iter_mut().find(|(k, _)| *k == key) {
        value.follow = follow;
    }
}
fn clear_kept(key: (usize, usize)) {
    if let Some(kept) = kept_take(key) { release_kept(kept, true); }
}
fn release_kept(kept: Kept, primary: bool) {
    for action in primary.then_some(kept.action).into_iter().chain(kept.extra.into_iter().flatten()) {
        // 할당은 게임 소유다. 엔진의 마지막 참조 해제 경로는 호출하지 않는다.
        let strong = unsafe { &*(action.arc as *const std::sync::atomic::AtomicUsize) };
        use std::sync::atomic::Ordering::SeqCst;
        let _ = strong.fetch_update(SeqCst, SeqCst, |count| (count > 1).then(|| count - 1));
    }
}

extern "system" {
    fn GetModuleHandleW(n: *const u16) -> usize;
    fn GetProcessHeap() -> usize;
    fn HeapAlloc(h: usize, f: u32, n: usize) -> usize;
    fn HeapReAlloc(h: usize, f: u32, p: usize, n: usize) -> usize;
}
fn ok() -> bool {
    use std::sync::atomic::{AtomicU8, Ordering::Relaxed};
    static C: AtomicU8 = AtomicU8::new(0);
    match C.load(Relaxed) {
        0 => {
            let good = unsafe {
                let b = GetModuleHandleW(std::ptr::null());
                let pe = b + *((b + 0x3c) as *const u32) as usize;
                *((pe + 8) as *const u32) == EXE_STAMP
            };
            C.store(if good { 1 } else { 2 }, Relaxed);
            good
        }
        x => x == 1,
    }
}
fn row(champ: &str) -> Option<&'static (&'static str, &'static str, &'static [&'static str], u32)> { TABLE.iter().find(|r| r.0 == champ) }

/// (World, World 함수표). 읽기 전용 상태면 None.
unsafe fn world(sim: &mut StableSim<'_>) -> Option<(usize, usize)> {
    if !ok() { return None; }
    let raw: *mut SimCtxV1 = *(sim as *mut StableSim<'_> as *mut *mut SimCtxV1);
    let st = (*raw).state as *const usize;
    if st.is_null() || *((st as usize + 0x18) as *const u8) != 0 { return None; }
    Some((*st, *st.add(1)))
}
unsafe fn ent(w: (usize, usize), id: usize) -> usize {
    let f: unsafe extern "win64" fn(usize, usize) -> usize = std::mem::transmute(*((w.1 + VT_GET) as *const usize));
    f(w.0, id)
}
/// 엔티티 궁 칸을 읽는다(효과 없음 = None). 참조 수는 건드리지 않는다.
unsafe fn slot(e: usize, previous: usize) -> Option<Action> {
    let e = e - previous * ACTION_STRIDE;
    let k = Action {
        arc: *((e + E_ARC) as *const usize),
        evt: *((e + E_VT) as *const usize),
        atk: *((e + E_ATK) as *const u32),
        cast: *((e + E_CAST) as *const u32),
        tgt: *((e + E_TGT) as *const u32),
        start: *((e + E_START) as *const u64),
        range: *((e + E_ARC + 0x10) as *const u64),
    };
    if k.arc < 0x10000 || k.evt < 0x10000 || k.cast == u32::MAX { None } else { Some(k) }
}
/// (공격력, 마력) — 아이템·버프가 반영된 값
fn power(sim: &StableSim<'_>, id: usize) -> (usize, usize) { sim.get_entity(id).map_or((0, 0), |e| { let s = e.stat(); (s.attack, s.magic_power) }) }
unsafe fn arc_inc(arc: usize) { (*(arc as *const std::sync::atomic::AtomicUsize)).fetch_add(1, std::sync::atomic::Ordering::SeqCst); }
/// 궁 효과를 caster 이름으로 대기열에. 참조 하나를 대기열에 넘긴다(호출 전에 그 몫을 들고 있어야 함). inp = 게임 InputTarget 3워드.
unsafe fn queue(w: (usize, usize), k: &Action, delay: usize, caster: usize, inp: [u64; 3]) {
    let q: unsafe extern "win64" fn(usize, usize, usize, usize, u32, usize, *const u64) = std::mem::transmute(*((w.1 + VT_QUEUE) as *const usize));
    q(w.0, delay, k.arc, k.evt, k.atk, caster, inp.as_ptr());
}
/// 이번 틱 화면 이벤트 수집기(Vec: cap, ptr, len · 원소 0x90). 화면 없는 경기·읽기 전용 콜백이면 None.
unsafe fn collector(sim: &mut StableSim<'_>) -> Option<usize> {
    if !ok() || cfg!(feature = "nomotion") { return None; }
    let raw: *mut SimCtxV1 = *(sim as *mut StableSim<'_> as *mut *mut SimCtxV1);
    let st = (*raw).state as usize;
    if st == 0 || *((st + 0x18) as *const u8) != 0 { return None; }
    let f = *((st + 0x10) as *const usize);
    if f == 0 { return None; }
    let e = *(f as *const usize);
    if e == 0 { return None; }
    let (cap, ptr, len) = (*(e as *const usize), *((e + 8) as *const usize), *((e + 16) as *const usize));
    if len > cap || cap > 1 << 24 || (cap != 0 && (ptr < 0x10000 || ptr >= 1 << 47)) { return None; }
    Some(e)
}
unsafe fn heap(words: &[u64]) -> usize {
    let p = HeapAlloc(GetProcessHeap(), 0, words.len() * 8);
    if p != 0 { std::ptr::copy_nonoverlapping(words.as_ptr(), p as *mut u64, words.len()); }
    p
}
/// 이벤트 1개(코드 3 또는 13)를 넣는다. 개체 번호 = 콜백이 준 id 그대로(노드의 raw id). 넣은 것은 게임이 해제한다(같은 프로세스 힙). rest = 이름 뒤에 오는 값들.
fn push(sim: &mut StableSim<'_>, me: usize, code: u64, tag: &str, rest: &[u64]) {
    unsafe {
        if tag.is_empty() { return; }
        let Some(e) = collector(sim) else { return };
        let (cap, ptr, len) = (*(e as *const usize), *((e + 8) as *const usize), *((e + 16) as *const usize));
        let mut ptr = ptr;
        if len == cap {
            let nc = (cap * 2).max(4);
            let np = if cap == 0 { HeapAlloc(GetProcessHeap(), 0, nc * 0x90) } else { HeapReAlloc(GetProcessHeap(), 0, ptr, nc * 0x90) };
            if np == 0 { return; }
            ptr = np;
            *((e + 8) as *mut usize) = np;
            *(e as *mut usize) = nc;
        }
        let n = tag.len();
        let name = HeapAlloc(GetProcessHeap(), 0, n);
        if name == 0 { return; }
        std::ptr::copy_nonoverlapping(tag.as_ptr(), name as *mut u8, n);
        let mut w = [0u64; 8];
        (w[0], w[1], w[2]) = (n as u64, name as u64, n as u64);
        for (i, v) in rest.iter().take(5).enumerate() { w[3 + i] = *v; }
        let pl = heap(&w[..3 + rest.len().min(5)]);
        let node = heap(&[code, pl as u64, me as u64]);
        if pl == 0 || node == 0 { return; }
        let el = ptr + len * 0x90;
        std::ptr::write_bytes(el as *mut u8, 0, 0x90);
        *((el + 8) as *mut usize) = node;
        *((e + 16) as *mut usize) = len + 1;
    }
}
/// 코드 13 : 그 동작을 처음부터(속도 1)
fn play(sim: &mut StableSim<'_>, me: usize, tag: &str) { push(sim, me, 13, tag, &[1]) }
/// 코드 3 : 그 동작을 ticks 안에 맞춰(방향 유지)
fn play_in(sim: &mut StableSim<'_>, me: usize, tag: &str, speed: u64, ticks: u64) { push(sim, me, 3, tag, &[3, 0, 0, speed.max(1), ticks.max(1)]) }
fn buffs(sim: &StableSim<'_>, id: usize) -> Vec<BuffV1> { sim.get_entity(id).map_or(vec![], |e| (0..e.buff_count()).filter_map(|i| e.buff_at(i)).collect()) }
fn source(sim: &StableSim<'_>, id: usize) -> Option<String> { buffs(sim, id).iter().find_map(|b| b.name().strip_prefix(SRC).map(|s| s.to_string())) }

struct Take;
impl StableEffectType for Take {
    fn apply(&self, sim: &mut StableSim<'_>, _seed: u64, caster: usize, input: InputTargetV1) {
        if !ok() { return; }
        let Some(name) = sim.get_entity(input.target_id).and_then(|e| e.name()) else { return };
        // 모드 챔피언도 받는다(그림 표에 없으면 시전 동작만 사일러스 기본 궁 동작 그대로)
        if name.is_empty() || name == "sylas" { return; }
        // 뺏는 순간 주인의 궁 칸을 복사해 둔다(주인이 나중에 죽어도 쓸 수 있게)
        // (World 를 못 읽으면 보관 없이 뺏기만 한다 — 쓸 때 살아 있는 주인에게서 읽는다)
        let kept = unsafe {
            world(sim).and_then(|w| {
                let e = ent(w, input.target_id);
                if e == 0 { return None; }
                let action = slot(e, 0)?;
                arc_inc(action.arc);
                let extra = borrowed::extra_slots(&name).map(|index| {
                    let extra = slot(e, index?)?;
                    arc_inc(extra.arc);
                    Some(extra)
                });
                let k = Kept { action, owner: input.target_id, pw: power(sim, input.target_id), extra, follow: borrowed::Follow::Ready };
                Some((w.0, k))
            })
        };
        match kept { Some((w, k)) => kept_put((w, caster), k), None => { unsafe { if let Some(w) = world(sim) { clear_kept((w.0, caster)); } } } }
        while let Some(old) = source(sim, caster) { if sim.entity_remove_buff(caster, &format!("{SRC}{old}")) == 0 { break; } }
        sim.add_buff(caster, &BuffV1::named(&format!("{SRC}{name}")));
        sim.entity_remove_buff(caster, STOLEN);
        sim.add_buff(caster, &BuffV1::timed(STOLEN, HOLD_TICKS));
        sim.entity_reduce_cooldown(caster, SkillSlotV1::Ult, 1_000_000);
        borrowed::on_take(sim, caster, &name);
    }
}
struct Use;
impl StableEffectType for Use {
    fn apply(&self, sim: &mut StableSim<'_>, _seed: u64, caster: usize, input: InputTargetV1) {
        if !ok() { return; }
        let Some(champ) = source(sim, caster) else { return };
        let r = row(&champ);
        let Some(my_team) = sim.get_entity(caster).map(|e| e.team()) else { return };
        // 살아 있는 주인(같은 이름 챔피언 — 적 우선)은 보관본이 없을 때만 쓴다
        let ids: Vec<usize> = (0..sim.champion_count()).map(|i| sim.champion_id_at(i)).filter(|i| *i != caster).collect();
        let mut owner = None;
        let mut allies: Vec<(usize, usize)> = vec![];
        for id in ids {
            let Some(e) = sim.get_entity(id) else { continue };
            if !e.is_alive() { continue; }
            let enemy = e.team() != my_team;
            if e.name().as_deref() == Some(champ.as_str()) && (enemy || owner.is_none()) { owner = Some(id); }
            if !enemy { let (h, m) = e.hp(); allies.push((h * 1000 / m.max(1), id)); }
        }
        allies.sort();
        let delay;
        let mut pw = owner.map(|o| power(sim, o));
        unsafe {
            let Some(w) = world(sim) else { return };
            let key = (w.0, caster);
            let saved = kept_get(key);
            let live = || -> Option<Action> { let e = ent(w, owner?); if e == 0 { None } else { slot(e, 0) } };
            let Some(k) = saved.map(|saved| saved.action).or_else(live) else { return };
            if let Some(saved) = saved {
                pw = Some(donor_power(sim, saved));
            }
            delay = k.start.min(150) as usize;
            let target = match k.tgt {
                4 => caster,
                3 => match allies.first() { Some(a) => a.1, None => return },
                0..=2 => allies.first().map_or(caster, |a| a.1),
                _ => input.target_id,
            };
            if let Some(saved) = saved {
                match borrowed::prepare(sim, w, caster, input.target_id, &champ, saved, delay) {
                    borrowed::Cast::Wait => return,
                    borrowed::Cast::Keep => arc_inc(k.arc),
                    borrowed::Cast::Finish => release_kept(kept_take(key).unwrap_or(saved), false),
                }
            } else {
                arc_inc(k.arc);
            }
            queue(w, &k, delay, caster, aim(sim, caster, target, k.cast));
        }
        if let Some(r) = r.filter(|r| !r.1.is_empty()) {
            // 시전 동작: 원본 시전 길이 동안(이동·대기가 덮지 못하는 이름)
            let t = (r.3 as usize).max(delay).max(1);
            sim.add_buff(caster, &BuffV1::timed("sylas_cast", t));
            play_in(sim, caster, &format!("run_{}_{}_idle", r.0, r.1), 100, t as u64);
        }
        // 검사의 처치 판정과 사냥꾼의 후속 돌진은 슬롯을 계속 보관한다.
        if !borrowed::keeps_slot(&champ) {
            sim.entity_remove_buff(caster, STOLEN);
        }
        sim.add_buff(caster, &BuffV1::timed("sylas_act", 1200));
        // 피해량은 주인 기준: 궁이 터지는 동안(발사 지연 + 4초, 최소 5초 — 늦게 터지는 효과까지) 사일러스 공격력·마력을 주인 값으로 맞춘다
        // (그동안 사일러스 자기 평타·스킬도 이 값으로 계산된다 · 늦게 터지는 지속 효과의 뒤쪽은 사일러스 값)
        // (사일러스 자기 평타·스킬 동작 중에는 sylas:motion 이 POWER 를 잠깐 뺀다 = 자기 스킬은 사일러스 스탯)
        if let Some(power) = pw { start_owner_power(sim, caster, power, (delay + 240).max(300)); }
    }
}

fn donor_power(sim: &StableSim<'_>, kept: Kept) -> (usize, usize) {
    sim.get_entity(kept.owner).filter(|e| e.is_alive()).map_or(kept.pw, |owner| {
        let stat = owner.stat();
        (stat.attack, stat.magic_power)
    })
}

fn aim(sim: &StableSim<'_>, caster: usize, target: usize, cast: u32) -> [u64; 3] {
    let pos = |id| sim.get_entity(id).map_or((0, 0), |e| e.pos());
    let ((tx, ty), (cx, cy)) = (pos(target), pos(caster));
    match cast {
        1 => [2, tx, ty],
        2 => [1, tx.wrapping_sub(cx), ty.wrapping_sub(cy)],
        // AddCasted 등 대상이 필요한 원본 효과를 위해 남은 방식도 엔티티 대상을 넣는다.
        _ => [0, target as u64, 0],
    }
}

fn start_owner_power(sim: &mut StableSim<'_>, caster: usize, desired: (usize, usize), ticks: usize) {
    sim.entity_remove_buff(caster, POWER);
    sim.entity_remove_buff(caster, PWWIN);
    sim.add_buff(caster, &BuffV1::timed(PWWIN, ticks));
    if let Some(w) = unsafe { world(sim) } { pw_put((w.0, caster), desired); }
    apply_owner_power(sim, caster, desired, ticks);
}

fn apply_owner_power(sim: &mut StableSim<'_>, caster: usize, desired: (usize, usize), ticks: usize) {
    let (sa, sm) = power(sim, caster);
    let delta = |value: usize, stat: usize| (value as i64 - stat as i64).clamp(i32::MIN as i64, i32::MAX as i64) as i32;
    let d = (delta(desired.0, sa), delta(desired.1, sm));
    if d != (0, 0) { sim.add_buff(caster, &pw_buff(d, ticks)); }
}

/// 훔친 궁 버프 -> 사일러스 전용 겹침 그림 버프(진짜 주인에게 겹쳐 그려지지 않게 이름을 따로 둔다)
const FX: [(&str, &str); 3] = [("magic_knight_ult", "sylas_fx_magic_knight"), ("jiangshi_ult", "sylas_fx_jiangshi"), ("gunner_ult", "sylas_fx_gunner")];

/// 궁 동안 몸 전체 그림이 바뀌는 챔피언(원본은 시트 교체) -> 사일러스 색판 run_<챔피언>_<동작>_idle
const FORMS: [(&str, &str); 5] = [("ghost_ult", "ghost"), ("siege_breaker_ult", "siege_breaker"), ("magic_knight_ult", "magic_knight"), ("clown_ult", "clown"), ("jiangshi_ult", "jiangshi")];
/// 사일러스 자기 동작 중 CasterAnimation 으로 나오는 것
const OWN_CC: [&str; 2] = ["unshackled_attack", "skill2_cast"];
/// 행동 상태 3~6 의 동작 이름과 길이(틱) — data_champion 과 같게
const ACT: [(&str, u64); 4] = [("attack", 18), ("skill2_cast", 20), ("skill_dash", 20), ("ult_sylas", 28)];

/// 지금 걸려 있는 동작 CC 가운데 우리가 다루는 것(훔친 궁의 동작 + 자기 동작)
type Row = (&'static str, &'static str, &'static [&'static str], u32);
fn moves(sim: &StableSim<'_>, me: usize, r: Option<&Row>) -> Vec<(String, u64)> {
    sim.get_entity(me).map_or(vec![], |e| (0..e.cc_count()).filter_map(|i| e.cc_at(i)).filter(|c| c.kind == CcKindV1::Animation.code() && (r.map_or(false, |r| r.2.contains(&c.name())) || OWN_CC.contains(&c.name()))).map(|c| (c.name().to_string(), c.tick)).collect())
}
fn stealing(bs: &[BuffV1]) -> Option<&'static Row> {
    if !bs.iter().any(|b| b.name() == "sylas_act") { return None; }
    bs.iter().find_map(|b| b.name().strip_prefix(SRC).map(|s| s.to_string())).and_then(|c| row(&c))
}

/// 전투 쪽(겹침 그림 버프) — 화면이 없는 경기에서도 똑같이 돈다
#[derive(Clone, Default)]
struct Motion {
    seen: Vec<(String, u64)>,
    view: View,
    pw_off_until: usize,
    abduct_ready: Option<BuffV1>,
    stiffness: Vec<borrowed::Stiffness>,
    borrowed_inputs: borrowed::Inputs,
}
impl StablePassive for Motion {
    fn clone_box(&self) -> Box<dyn StablePassive> { Box::new(self.clone()) }
    fn on_spawn(&mut self, sim: &mut StableSim<'_>, _player: usize, me: usize) {
        self.borrowed_inputs.clear(sim, me);
        borrowed::on_spawn(sim, me);
        let abduct_ready = self.abduct_ready;
        *self = Motion { abduct_ready, ..Motion::default() };
        if let Some(buff) = abduct_ready {
            sim.entity_remove_buff(me, pack_kit::ABDUCT);
            sim.entity_stack_buff(me, &buff, 1, false);
        }
    }
    fn on_update(&mut self, sim: &mut StableSim<'_>, _seed: u64, player: usize, me: usize) {
        borrowed::on_update(sim, player, me, &mut self.stiffness, &mut self.borrowed_inputs);
        self.fight(sim, me);
        if unsafe { collector(sim) }.is_none() { return; }
        let t = sim.tick();
        if self.view.tick == 0 || t <= self.view.tick || t > self.view.tick + 2 { self.view = View::default(); } // 새 경기·건너뜀·부활 뒤
        self.view.tick = t;
        self.view.step(sim, me);
    }
    fn on_kill(&mut self, sim: &mut StableSim<'_>, _player: usize, me: usize, victim: usize) {
        borrowed::on_kill(sim, me, victim);
    }
    fn on_assist(&mut self, sim: &mut StableSim<'_>, _player: usize, me: usize) {
        borrowed::on_assist(sim, me);
    }
    fn on_damaged(&mut self, sim: &mut StableSim<'_>, _player: usize, me: usize, _attacker: usize, damage: usize) {
        borrowed::on_damaged(sim, me, damage);
    }
    fn on_attack(&mut self, sim: &mut StableSim<'_>, _player: usize, me: usize, target: usize, _damage: &mut usize) {
        borrowed::on_attack(sim, me, target);
    }
}
impl Motion {
    fn fight(&mut self, sim: &mut StableSim<'_>, me: usize) {
        let bs = buffs(sim, me);
        self.abduct_ready = bs.iter().find(|buff| buff.name() == pack_kit::ABDUCT).copied();
        // 주인 스탯 보정: 창 안에서도 사일러스 자기 평타·스킬1·스킬2 동작(행동 상태 3~5) 중에는 뺀다
        let win = bs.iter().find(|b| b.name() == PWWIN).map(|b| b.duration_tick);
        let has_pw = bs.iter().any(|b| b.name() == POWER);
        match win {
            Some(left) => unsafe {
                if let Some(w) = world(sim) {
                    let e = ent(w, me);
                    // 자기 동작을 시작하면 40틱 동안 계속 뺀다(스킬1 사슬 돌진은 돌진 중 행동 상태가 바뀌고 피해는 도착 순간 스탯으로 난다 · 11-27 실측)
                    let t = sim.tick();
                    if e != 0 && (3..=5).contains(&*((e + E_STATE) as *const u32)) { self.pw_off_until = t + 40; }
                    let own = t < self.pw_off_until;
                    // (지우기만 하면 능력치가 다시 계산되지 않는다 — 버프를 하나 붙여야 다시 계산된다 · 11-27 실측)
                    if own && has_pw { sim.entity_remove_buff(me, POWER); sim.add_buff(me, &BuffV1::timed("sylas_pw_refresh", 1)); }
                    else if !own {
                        if let Some(desired) = pw_get((w.0, me)).filter(|&desired| power(sim, me) != desired) {
                            if has_pw {
                                sim.entity_remove_buff(me, POWER);
                                sim.add_buff(me, &BuffV1::timed("sylas_pw_refresh", 1));
                            }
                            apply_owner_power(sim, me, desired, left);
                        }
                    }
                }
            },
            None => if has_pw { sim.entity_remove_buff(me, POWER); sim.add_buff(me, &BuffV1::timed("sylas_pw_refresh", 1)); },
        }
        let Some(r) = stealing(&bs) else { self.seen.clear(); return };
        for (src, fx) in FX {
            if let Some(b) = bs.iter().find(|b| b.name() == src) {
                if !bs.iter().any(|x| x.name() == fx) { let t = if b.duration_kind == BuffDurationV1::Time.code() { b.duration_tick } else { 30 }; sim.add_buff(me, &BuffV1::timed(fx, t.max(2))); }
            }
        }
        if r.0 != "lancer" { self.seen.clear(); return; }
        let now = moves(sim, me, Some(r));
        if let Some((_, t)) = now.iter().find(|(n, t)| n == "ult" && self.seen.iter().find(|(m, _)| m == n).map_or(true, |(_, o)| t > o)) { sim.add_buff(me, &BuffV1::timed("sylas_fx_lancer", (*t as usize).max(2))); }
        self.seen = now;
    }
}

/// 화면 쪽 — 이름만 덧쓴다(화면 없는 경기는 안 돈다). 행동 시작은 입력 단계라 한 틱 늦게 따라간다.
/// ⚠ 경기 훅(set_match_hook, 틱 끝)으로 옮기면 지연은 0 이지만 등록만 해도 모든 경기의 난수 흐름이 바뀐다(실험실 확인) — 쓰지 말 것.
#[derive(Clone, Default)]
struct View {
    seen: Vec<(String, u64)>,
    /// 지금 화면에 남아 있는 '안 덮이는 이름'(없으면 빈 글자)
    stuck: String,
    act: (u32, u64),
    cast: bool,
    tick: usize,
    /// 표에 없는 챔피언(모드)의 궁이 건, 사일러스 시트에 없는 몸 동작(이름, 남은 틱)
    miss: Vec<(String, u64)>,
}
impl View {
    fn step(&mut self, sim: &mut StableSim<'_>, me: usize) {
        let bs = buffs(sim, me);
        let has = |n: &str| bs.iter().any(|b| b.name() == n);
        let r = stealing(&bs);
        // 그림 표에 없는 챔피언(모드)의 훔친 궁이 건 몸 동작이 사일러스 시트에 없으면 게임은 그동안 몸을 안 그린다
        // -> 비슷한 사일러스 동작(돌진류 = skill_dash · 나머지 = ult_sylas)을 그 길이만큼 대신 튼다
        if r.is_none() && has("sylas_act") && bs.iter().any(|b| b.name().starts_with(SRC)) {
            let un: Vec<(String, u64)> = sim.get_entity(me).map_or(vec![], |e| (0..e.cc_count()).filter_map(|i| e.cc_at(i)).filter(|c| c.kind == CcKindV1::Animation.code() && SHEET_TAGS.binary_search(&c.name()).is_err()).map(|c| (c.name().to_string(), c.tick)).collect());
            let fresh = un.iter().find(|(n, t)| self.miss.iter().find(|(m, _)| m == n).map_or(true, |(_, o)| t > o)).cloned();
            self.miss = un;
            if let Some((n, t)) = fresh {
                let fb = if ["dash", "run", "rush", "jump", "land", "launch", "leap", "fly", "charge"].iter().any(|k| n.contains(k)) { "skill_dash" } else { "ult_sylas" };
                play_in(sim, me, fb, 100, t.max(1)); // (stuck 에 넣지 않는다 — 넣으면 다음 틱 대기 동작으로 바로 덮인다)
                return;
            }
        } else if !self.miss.is_empty() { self.miss.clear(); }
        let stolen = |n: &str| r.map_or(false, |r| r.2.contains(&n));
        let now = moves(sim, me, r);
        // 새로 걸린 동작(이름이 새로 생겼거나 남은 시간이 늘었다)
        let order = |n: &str| r.and_then(|r| r.2.iter().position(|x| *x == n));
        let fresh = now.iter().filter(|(n, t)| self.seen.iter().find(|(m, _)| m == n).map_or(true, |(_, o)| t > o)).max_by_key(|(n, _)| order(n)).map(|x| x.0.clone());
        // 끝난 동작이 있고 다른 동작이 아직 남아 있으면 남은 것을 다시(성직자 ult_heal -> ult_idle)
        let ended = self.seen.iter().any(|(n, _)| !now.iter().any(|(m, _)| m == n));
        let tag = fresh.or(if ended { now.last().map(|x| x.0.clone()) } else { None });
        self.seen = now.clone();
        let (state, a, b, moving) = unsafe {
            let Some(w) = world(sim) else { return };
            let e = ent(w, me);
            if e == 0 || *((e + E_KIND) as *const u32) != 15 { return; }
            let (s, a, b) = (*((e + E_STATE) as *const u32), *((e + E_A) as *const u64), *((e + E_B) as *const u64));
            let moving = s == 2 && sim.get_entity(me).is_some_and(|entity| entity.pos() != (a, b));
            (s, a, b, moving)
        };
        // 시전 동작을 막 넣었다(sylas:use 가 넣은 이름이 화면에 남아 있다)
        let cast = has("sylas_cast");
        if cast && !self.cast { self.stuck = "run_cast".into(); }
        self.cast = cast;
        // 새 행동(평타·스킬·궁)을 시작했으면 게임이 제 이름으로 덮어쓴 것이다
        let acting = (3..=6).contains(&state);
        let started = acting && (self.act.0 != state || a < self.act.1);
        self.act = (state, if acting { a } else { 0 });
        if started { self.stuck.clear(); }
        let form = FORMS.iter().find(|f| has(f.0)).map(|f| f.1);
        if let Some(t) = &tag {
            if stolen(t) { // 훔친 궁이 건 동작
                play(sim, me, &format!("{}_{}", r.map_or("", |r| r.0), t));
                self.stuck.clear();
            } else if let Some(c) = form { // 변신 중 자기 동작
                let n = format!("run_{c}_{t}_idle");
                play(sim, me, &n);
                self.stuck = n;
            } else {
                self.stuck.clear(); // 게임이 이미 제 이름으로 틀었다
            }
            return;
        }
        let holding = cast && self.stuck == "run_cast";
        if let Some(c) = form {
            if started {
                let (t, d) = ACT[state as usize - 3];
                let n = format!("run_{c}_{t}_idle");
                play_in(sim, me, &n, if (10..=1000).contains(&b) { b } else { 100 }, d);
                self.stuck = n;
            } else if (!acting || (state == 6 && self.stuck.is_empty())) && !holding && now.is_empty() {
                // (궁을 쓴 자세 그대로 변신했으면 남은 시전 시간에도 바로 변신 대기로)
                let n = format!("run_{c}_{}_idle", if moving { "move" } else { "stand" });
                if self.stuck != n { play(sim, me, &n); self.stuck = n; }
            }
        } else if !self.stuck.is_empty() && !acting && !holding && now.is_empty() {
            // 변신·시전 동작이 끝났다: 게임 이름으로 돌려준다
            play(sim, me, if moving { "run" } else { "idle" });
            self.stuck.clear();
        }
    }
}
fn init(_host: &StableHost) -> StableMod {
    let mut m = StableMod::new("sylas");
    pack_kit::register(&mut m);
    m.add_native_effect("sylas:take", Take);
    m.add_native_effect("sylas:use", Use);
    borrowed::register(&mut m);
    m.add_native_passive("sylas:motion", Motion::default());
    m
}
declare_stable_mod!(init);
