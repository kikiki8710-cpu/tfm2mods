//! 0.8.0 베타 리플레이 생성기와 틱 실행기.
use crate::{rd, rstr};

// ── 0.8.0 베타 RVA ──
const AI_FACTORY_FN_SLOT: usize = 0x5fd05d0;
const AI_FACTORY_STATE: usize = 0x5fd05d8;
const AI_FACTORY: usize = 0x12cc5d0;
const PREPARE_REPLAY: usize = 0x2761cc0;
const HASH_KEY: usize = 0x1d3f50;
const ORACLE: usize = 0x15af8d0;
const FRAME_DROP: usize = 0x34fe940;
const ORACLE_SENTINEL: usize = 0x5fd0008;
const OBSERVER_FLAG: usize = 0x60bb148; // 0.8.0b(구 0x58010e0 · 참조 함수 오라클·0x201a3a0·0x201b170 대조)
// ── Database(0x180d0 → 0.8.0b 0x19ac8) 오프셋 — 0.8.0b 근거 = 신 0x1494c80(구 0x1357d30)·DataTable 사용 함수 변위 대조 ──
const DB_CHAMP_INFO: usize = 0x9788; // 0.8.0 확정(12-09 PATCH_ONE 콜러 lea rcx,[r14+0x97a8] = +0x20 래퍼) Δ+0x50(DB_DECODE 16쌍 0x8468..0xf914 전부 +0x50) · CI 크기 0x7aa0 · // 0x7a98 (구 0x9308)
const DB_GAME_SETTING: usize = 0x127a0; // 0.8.0 확정(12-09 disp32 144↔149) Δ+0x58(CI +8 뒤) · // 0x1578 (구 0x122d8 · 0x1538)
const DB_MAP_SETTING: usize = 0x13d18; // 0.8.0 확정(12-09 disp32 91↔91) Δ+0x58 · // 0x58 (구 0x13810)
const DB_ITEM_SETTING: usize = 0x13d70; // 0.8.0 확정(12-09 게임 콜러 0x3c1ea2a add rsi,0x13d70) Δ+0x58 · // 0x3040 (구 0x13868)
const DB_PRE_PATCH: usize = 0x19640; // 0.8.0 실측(PAST_DC 0x14e7050: 0x19640/0x19658 · 버킷 imul 0x9078) · // HashMap<String, PrePatchData> 버킷 0x9070 (구 0x17cb0 · 버킷 0x9030 — 신 0x151f400 imul)
// ── World / ctrl ──
const CTRL_WORLD: usize = 0x1b40;
const CTRL_WORLD_VT: usize = 0x1b48;
const W_SEED: usize = 0x143e0; // 0.8.0 World Δ+0x18(moba vt 0x48ec848 +0x20/+0x28/+0x258/+0x2b0 게터) · // 0.8.0b World Δ+0xd0(moba vt +0x20/+0x28/+0x258/+0x2b0 게터 대조)
const W_TICK: usize = 0x143e8;
const DI_PARSE: usize = 0x3f0b00; // 0.8.0 data_item 파서(serde_json · "struct DataItemInfo with 10 elements" visitor 0x51fb60) · RE 2026-12-10
const DI_ATTACH: usize = 0x2104b60; // 0.8.0 아이템 설정에 DataItem 부착(0x21055c0 의 본체)
const W_KILL0: usize = 0x143f0;
const W_KILL1: usize = 0x143f8;
const WVT_IS_END: usize = 0x138;
const ATH_STRIDE: usize = 0x270;
const ATH_POS: usize = 0x268;
const ATH_ID: usize = 0x238;
const FRAME_SIZE: usize = 0x128;

type PrepareReplay = unsafe extern "win64" fn(*mut u8, usize, usize, usize, usize, usize);
type HashKey = unsafe extern "win64" fn(*const u64, *const usize) -> u64;
type Oracle = unsafe extern "win64" fn(out: *mut u8, ctrl: *mut u8, ctx: *mut u8, rec: u8, b: u8) -> *mut u8;
type Drop1 = unsafe extern "win64" fn(p: *mut u8);
type WorldBool = unsafe extern "win64" fn(world: usize) -> u8;

fn alloc16(size: usize) -> *mut u8 {
    unsafe { std::alloc::alloc_zeroed(std::alloc::Layout::from_size_align(size, 16).unwrap()) }
}

/// Rust ABI 팻포인터 반환(rax:rdx)을 받는 3인자 호출.
pub unsafe fn call3_ret2(f: usize, a: usize, b: usize, c: usize) -> (usize, usize) {
    let (r0, r1): (usize, usize);
    // ⚠Windows x64: 호출 직전 rsp 는 16 정렬(+ shadow 0x20). 처음 `sub rsp,0x28` 로 써서 8 어긋났고,
    //   게임 함수 머리의 `movaps [rbp+..],xmm6` 가 GP 예외(접근 주소 -1)로 죽었다(실측 2026-11-23).
    //   ⟹ 현재 rsp 를 r15(비휘발)에 보관하고 명시적으로 16 정렬한 뒤 shadow 0x20 을 둔다.
    std::arch::asm!(
        "mov r15, rsp",
        "and rsp, -16",
        "sub rsp, 0x20",
        "call {f}",
        "mov rsp, r15",
        f = in(reg) f,
        in("rcx") a, in("rdx") b, in("r8") c,
        lateout("rax") r0, lateout("rdx") r1, out("r15") _,
        clobber_abi("win64"),
    );
    (r0, r1)
}

/// pre_patch_data 에서 버전 키를 찾는다 → (GameSetting*, ChampionInfo*) · 없으면 None.
unsafe fn pre_patch_lookup(db: usize, ver: &str) -> Option<(usize, usize)> {
    let ctrl: usize = rd(db + DB_PRE_PATCH);
    let mask: usize = rd(db + DB_PRE_PATCH + 8);
    let items: usize = rd(db + DB_PRE_PATCH + 0x18);
    if ctrl == 0 || items == 0 { return None; }
    for i in 0..=mask {
        let c: u8 = rd(ctrl + i);
        if c & 0x80 != 0 { continue; }
        let bucket = ctrl - (i + 1) * 0x9078;
        if rstr(bucket) == ver {
            let val = bucket + 0x18;
            return Some((val, val + 0x1578));
        }
    }
    None
}

/// 진단: 선수 기록 items · 팀 개인 전술 · World 선수 상태 안의 "items 와 같은 usize 배열 Vec" 위치를 찍는다.
unsafe fn dump_builds(mrd: usize, world: usize) {
    // 1) 선수 기록 items(Vec<usize> 추정: cap@+0x18 ptr@+0x20 len@+0x28)
    let mut first_items: Vec<u64> = Vec::new();
    for (team, vec_off) in [(0, 0x40usize), (1, 0x58)] { // 0.8.0: MRD 전 필드 +0x10
        let ptr: usize = rd(mrd + vec_off + 8);
        let len: usize = rd(mrd + vec_off + 16);
        for i in 0..len {
            let a = ptr + i * ATH_STRIDE;
            let ip: usize = rd(a + 0x20);
            let il: usize = rd(a + 0x28);
            let items: Vec<u64> = if ip != 0 && il < 64 { (0..il).map(|k| rd::<u64>(ip + k * 8)).collect() } else { vec![] };
            if team == 0 && i == 0 { first_items = items.clone(); }
            println!("      [빌드] team{team} pos{} {:?} 기록 items={items:?}", rd::<u32>(a + ATH_POS), rstr(a));
        }
    }
    // 2) 개인 전술 HashMap<String,[ItemBuildOverride;3]> @+0x2c8(blue)/+0x2f8(red) — 버킷 크기 0x20 가정 (0.8.0b MatchReplayData 0x78 이후 Δ+0x30 · 구 0x298/0x2c8)
    for (team, off) in [(0, 0x2d8usize), (1, 0x308)] {
        let ctrl: usize = rd(mrd + off);
        let mask: usize = rd(mrd + off + 8);
        let items: usize = rd(mrd + off + 0x18);
        let mut ents = Vec::new();
        if ctrl != 0 && items > 0 && mask < 4096 {
            for i in 0..=mask {
                if rd::<u8>(ctrl + i) & 0x80 != 0 { continue; }
                let b = ctrl - (i + 1) * 0x20;
                ents.push(format!("{}={:?}", rstr(b), [rd::<u8>(b + 0x18), rd::<u8>(b + 0x19), rd::<u8>(b + 0x1a)]));
            }
        }
        println!("      [개인전술] team{team} 항목 {items} : {}", ents.join(" · "));
    }
    // 3) World vt+0x220 = 선수 슬라이스 (rax=시작, rdx=마지막 원소 주소 · SimVtableV1 player_count 가 (rdx-rax-8)/8+1 로 셈)
    let wvt: usize = rd(world + 0); // 사용 안 함(자리표시)
    let _ = wvt;
    let (s, e) = call3_ret2(rd::<usize>(WORLD_VT.with(|c| c.get()) + 0x220), world, 0, 0);
    let n = if e >= s { (e - s) / 8 } else { 0 };
    println!("      [World] 선수 슬라이스 시작=0x{s:x} 끝=0x{e:x} → {n}명");
    if n == 0 || n > 32 { return; }
    let s8: Vec<String> = (0..n).map(|i| format!("0x{:x}", srd(s + i * 8).unwrap_or(0))).collect();
    println!("      [World] 원소 8B 값: {}", s8.join(" "));
    // 원소가 포인터면 따라가서 "기록 items 와 같은 usize Vec" 을 찾는다(안전 읽기)
    for i in 0..n.min(10) {
        let Some(el) = srd(s + i * 8).map(|v| v as usize) else { continue };
        let mut hit = String::new();
        if el > 0x10000 && el < 0x7fff_ffff_ffff {
            for off in (0..0x1800usize).step_by(8) {
                let (Some(cap), Some(vp), Some(vl)) = (srd(el + off), srd(el + off + 8), srd(el + off + 16)) else { break };
                let (cap, vp, vl) = (cap as usize, vp as usize, vl as usize);
                if vl < 2 || vl > 16 || cap < vl || cap > 64 || vp < 0x10000 || vp > 0x7fff_ffff_ffff { continue; }
                let v: Vec<u64> = (0..vl).filter_map(|k| srd(vp + k * 8)).collect();
                if v.len() == vl && v.iter().all(|x| *x < 200) {
                    hit.push_str(&format!(" +0x{off:x}={v:?}{}", if i == 0 && v == first_items { "★" } else { "" }));
                }
            }
        }
        println!("      [World] 선수{i} 원소=0x{el:x}{hit}");
    }
}
thread_local! { static WORLD_VT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

#[link(name = "kernel32")]
extern "system" {
    fn ReadProcessMemory(p: usize, addr: usize, buf: *mut u8, n: usize, got: *mut usize) -> i32;
    fn GetCurrentProcess() -> usize;
}
/// 진단용 안전 읽기(잘못된 주소면 None) — 직접 역참조는 AV 로 프로세스가 죽는다.
pub fn srd(addr: usize) -> Option<u64> {
    let mut v = 0u64;
    let mut got = 0usize;
    let ok = unsafe { ReadProcessMemory(GetCurrentProcess(), addr, &mut v as *mut u64 as *mut u8, 8, &mut got) };
    if ok != 0 && got == 8 { Some(v) } else { None }
}

/// 모드 API 함수표 SimVtableV1.strategy_get_json(+536) 으로 팀 전술 문서 전체를 JSON 으로.
unsafe fn strategy_json(base: usize, fat: &[usize; 2], team: usize) -> Option<String> {
    type F = unsafe extern "C" fn(state: *const u8, team: usize, path: *const u8, plen: usize, buf: *mut u8, cap: usize, out: *mut usize) -> bool;
    let f: F = std::mem::transmute(rd::<usize>(base + 0x4b52f68 + 536));
    let st = fat.as_ptr() as *const u8;
    let mut len = 0usize;
    if !f(st, team, b"".as_ptr(), 0, std::ptr::null_mut(), 0, &mut len) { return None; }
    let mut buf = vec![0u8; len + 16];
    let mut full = 0usize;
    if !f(st, team, b"".as_ptr(), 0, buf.as_mut_ptr(), buf.len(), &mut full) { return None; }
    buf.truncate(full.min(len));
    String::from_utf8(buf).ok()
}

pub struct SimResult {
    pub ticks: usize,
    /// 선수별 킬 합(팀 0, 팀 1) — 기록 performance.kills 합과 같은 기준
    pub pkills: (u64, u64),
    pub world_tick: usize,
    pub kills: (u64, u64),
    pub seed_ok: bool,
    pub wall: std::time::Duration,
}

/// 실험실용: 경기를 만들기만 하고(런처→로스터→전략) 틱은 호출자가 진행한다.
pub struct Game { base: usize, ctrl: *mut u8, ctx: *mut u8, out: *mut u8, pub world: usize, pub wvt: usize, pub gs: usize, pub mode: u8 }
impl Game {
    /// 1틱. rec=1 이면 프레임 이벤트가 채워진다. 끝났으면 None. 프레임은 drop_frame 으로 해제.
    pub unsafe fn step(&self, rec: u8) -> Option<usize> {
        let oracle: Oracle = std::mem::transmute(self.base + ORACLE);
        let b: u8 = std::env::var("LAB_ORB").ok().and_then(|v| v.parse().ok()).unwrap_or(1); // 진단 12-09
        oracle(self.out, self.ctrl, self.ctx, rec, b);
        if rd::<u64>(self.out as usize) == u64::MAX { None } else { Some(self.out as usize) }
    }
    pub unsafe fn drop_frame(&self, f: usize) { let d: Drop1 = std::mem::transmute(self.base + FRAME_DROP); d(f as *mut u8) }
    /// 승패 코드: 1 = 블루 승, 0 = 레드 승, 그 밖 = 안 끝남(게임 함수 값 그대로)
    pub unsafe fn winner(&self) -> u8 { let f: WorldBool = std::mem::transmute(rd::<usize>(self.wvt + WVT_IS_END)); f(self.world) }
    pub fn ctrl_addr(&self) -> usize { self.ctrl as usize }
    pub unsafe fn blue_win(&self) -> bool { self.winner() == 1 }
}
// The 16 hashbrown control bytes follow the backwards-growing buckets.
struct ReplayMap {
    words: Vec<u64>,
    stride: usize,
    count: usize,
}

impl ReplayMap {
    const BUCKETS: usize = 16;

    fn new(stride: usize) -> Self {
        let mut words = vec![0; (Self::BUCKETS * stride + 32) / 8];
        let end = words.len();
        words[end - 4..].fill(u64::MAX);
        Self { words, stride, count: 0 }
    }

    fn controls(&mut self) -> *mut u8 {
        unsafe { self.words.as_mut_ptr().cast::<u8>().add(Self::BUCKETS * self.stride) }
    }

    unsafe fn insert(&mut self, hash_key: HashKey, id: usize) -> Result<*mut u8, String> {
        let hash = hash_key([0u64; 2].as_ptr(), &id);
        let ctrl = self.controls();
        let mask = Self::BUCKETS - 1;
        let tag = (hash >> 57) as u8;
        for step in 0..Self::BUCKETS {
            let index = (hash as usize).wrapping_add(step) & mask;
            let bucket = ctrl.sub((index + 1) * self.stride);
            if *ctrl.add(index) == u8::MAX {
                *ctrl.add(index) = tag;
                // Mirror the control bytes for grouped lookups that wrap.
                *ctrl.add(index + Self::BUCKETS) = tag;
                bucket.cast::<usize>().write(id);
                self.count += 1;
                return Ok(bucket.add(8));
            }
            if bucket.cast::<usize>().read() == id { return Ok(bucket.add(8)); }
        }
        Err("리플레이 선수 표의 용량을 넘었습니다".into())
    }

    unsafe fn write_header(&mut self, dest: usize) {
        let ptr = dest as *mut usize;
        ptr.write(self.controls() as usize);
        ptr.add(1).write(Self::BUCKETS - 1);
        ptr.add(2).write(Self::BUCKETS - self.count);
        ptr.add(3).write(self.count);
        // The remaining two words hold the zero keys used by HashKey.
    }
}

pub unsafe fn start(base: usize, db: usize, mrd: usize, mode: u8, keep: &[(u64, u32)]) -> Result<Game, String> {
    start_replay(base, db, mrd, mode, keep, None)
}

unsafe fn start_replay(
    base: usize, db: usize, mrd: usize, mode: u8, keep: &[(u64, u32)], swaps: Option<&str>,
) -> Result<Game, String> {
    let live = std::env::var("LAB_LIVE").is_ok(); // 진단(12-09): 버전 시트 대신 현행 시트 강제
    let (gs, ci) = (if live { None } else { pre_patch_lookup(db, &std::env::var("LAB_VER").unwrap_or_else(|_| rstr(mrd + 0x70))) })
        .unwrap_or((db + DB_GAME_SETTING, db + DB_CHAMP_INFO));

    let mut replay_map = ReplayMap::new(0x370); // 0.8.0 실측: PREPARE 0x2761cc0 imul 0x370
    let mut athlete_map = ReplayMap::new(0x800); // 0.8.0 실측: PREPARE 버킷 -0x800
    let hash_key: HashKey = std::mem::transmute(base + HASH_KEY);
    let key = rd(mrd + crate::NODE_KEY);
    let replay = replay_map.insert(hash_key, key)? as usize;
    std::ptr::copy_nonoverlapping(mrd as *const u8, replay as *mut u8, 0x368);

    let mut names = Vec::new();
    let mut rosters = [Vec::<u64>::new(), Vec::<u64>::new()];
    for (team, off) in [0x40usize, 0x58].into_iter().enumerate() {
        let (ptr, len): (usize, usize) = (rd(mrd + off + 8), rd(mrd + off + 16));
        if len > 5 { return Err(format!("팀 {team} 선수 수 {len}")); }
        let mut players: Vec<usize> = (0..len).map(|i| ptr + i * ATH_STRIDE).collect();
        players.sort_by_key(|p| rd::<u32>(*p + ATH_POS));
        let roster = &mut rosters[team];
        for player in players {
            let pos: u32 = rd(player + ATH_POS);
            if !keep.is_empty() && !keep.contains(&(team as u64, pos)) { continue; }
            let id: usize = rd(player + ATH_ID);
            let entry = athlete_map.insert(hash_key, id)?.cast::<usize>();
            names.push(format!("athlete_{id}"));
            let name = names.last().unwrap();
            // The replay builder clones the display name at Athlete +0x30.
            // 진단(12-09): LAB_ATHFILL=<바이트> → 이름 말고 나머지 항목을 그 값으로 채워 PREPARE 가 읽는지 본다.
            if let Some(b) = std::env::var("LAB_ATHFILL").ok().and_then(|s| u8::from_str_radix(&s, 16).ok()) {
                std::ptr::write_bytes(entry.cast::<u8>(), b, 0x800 - 8);
            }
            entry.add(6).write(0);
            entry.add(7).write(name.as_ptr() as usize);
            entry.add(8).write(name.len());

            let start = roster.len();
            roster.resize(start + ATH_STRIDE / 8, 0);
            std::ptr::copy_nonoverlapping(player as *const u64, roster.as_mut_ptr().add(start), ATH_STRIDE / 8);
            if let Some(champ) = swaps.into_iter().flat_map(|s| s.split(';')).find_map(|row| {
                let mut fields = row.split(',');
                let (t, p, c) = (fields.next()?, fields.next()?, fields.next()?);
                (t.parse() == Ok(team) && p.parse() == Ok(pos) && fields.next().is_none()).then_some(c)
            }) {
                roster[start..start + 3].copy_from_slice(&[0, champ.as_ptr() as u64, champ.len() as u64]);
            }
        }
        let count = roster.len() * 8 / ATH_STRIDE;
        ((replay + off) as *mut [usize; 3]).write([count, roster.as_ptr() as usize, count]);
    }

    // The native builder clones the borrowed settings and scenario fields.
    let mut client = vec![0u64; 0xfc98 / 8]; // 0.8.0: ClientData 0xba80 이후 Δ+0xe8(PREPARE 0xfba8->0xfc90)
    let cd = client.as_mut_ptr() as usize;
    *((cd + 0x74b) as *mut u8) = mode;
    *((cd + 0x750) as *mut u8) = std::env::var("LAB_SPECT").ok().and_then(|s| s.parse().ok()).unwrap_or(3); // spectator (LAB_SPECT = 진단 12-09)
    if let Ok(s) = std::env::var("LAB_MODE") { *((cd + 0x74b) as *mut u8) = s.parse().unwrap_or(mode); }
    attach_data_items_once(base, db + DB_ITEM_SETTING); // 0.8.0 data_item — 아래 설명
    for (src, dest, size) in [
        (ci, 0x2b50, 0x7aa0), // 0.8.0 확정(12-09): ClientData 빌더/해제 구 [rdi+0x2a70/0xa508/0xba80/0xbad8] 0x3053085 ↔ 신 [rdi+0x2b50/0xa5f0/0xbb68/0xbbc0] 0x366b8c5 · 0x311adeb↔0x3755c91
        (gs, 0xa5f0, 0x1578),
        (db + DB_MAP_SETTING, 0xbb68, 0x58),
        (db + DB_ITEM_SETTING, 0xbbc0, 0x3040), // 0.8.0 확정(위와 같은 근거 · PREPARE 0x2762379 가 [r15+0xbbc8]/[r15+0xbbd0] 직접 읽음)
    ] {
        std::ptr::copy_nonoverlapping(src as *const u8, (cd + dest) as *mut u8, size);
    }
    // 0.8.0(12-10): data_item 부착 — 게임은 설정 일괄 세팅 0x366b7b0 → 0x21055c0(CD+0xbbc0, assets) 로 번들 data_item 을 아이템 설정에 붙인다.
    // 안 붙이면 확장 원소 +0x190 Box 가 None = 비활성 → 구매 판단이 그 칸을 건너뛰어 첫 구매부터 갈라진다(0/25 의 원인 · RE 2026-12-10_0.8.0-data_item-부착).
    // 붙이면 모드 0개 0.8.0 기록 25/25 틱·킬 일치(12-10). ⚠CD 는 DB 아이템 설정의 얕은 사본(확장 Vec 공유)이라 DB 쪽에 DB 당 한 번만 붙인다(위 복사 전 · attach_data_items_once).
    // 진단(12-09): LAB_CDPATCH=<게임 CD 덤프> → 양쪽 모두 포인터가 아닌데 값이 다른 qword 를 게임 값으로 덮는다(영역 = LAB_CDREG: c=CI헤더 g=GS m=map i=item e=CI원소).
    if let Ok(path) = std::env::var("LAB_CDPATCH") {
        let gb = std::fs::read(&path).unwrap_or_default();
        let reg = std::env::var("LAB_CDREG").unwrap_or_else(|_| "cgmie".into());
        let ptrish = |v: u64| (0x10000..0x8000_0000_0000).contains(&v) || matches!(v >> 32, 0x7ff6 | 0x7ff9 | 0x7ffa);
        let mut n = 0usize;
        let mut patch = |dst: usize, src_off: usize, size: usize| {
            for o in (0..size.saturating_sub(7)).step_by(8) {
                if src_off + o + 8 > gb.len() { break; }
                let y = u64::from_le_bytes(gb[src_off + o..src_off + o + 8].try_into().unwrap());
                let x: u64 = rd(dst + o);
                if x != y && !ptrish(x) && !ptrish(y) { *((dst + o) as *mut u64) = y; n += 1; }
            }
        };
        for (c, off, size) in [('c', 0x2b50usize, 0x7aa0usize), ('g', 0xa5f0, 0x1578), ('m', 0xbb68, 0x58), ('i', 0xbbc0, 0x3040)] {
            if reg.contains(c) { patch(cd + off, off, size); }
        }
        if reg.contains('e') {
            let (cptr, clen): (usize, usize) = (rd(cd + 0x2b50 + 8), rd(cd + 0x2b50 + 16));
            for i in 0..clen.min(50) { patch(cptr + i * 0xf50, 0xfca0 + i * 0xf50, 0xf50); }
        }
        println!("CDPATCH {path} 영역 {reg} → {n} qword 덮음");
    }
    // 진단(12-09): LAB_CDDUMP=<경로> → 계산기가 만든 ClientData(0xfc98) + CI 챔피언 원소 배열을 파일로.
    if let Ok(path) = std::env::var("LAB_CDDUMP") {
        let mut out = std::slice::from_raw_parts(cd as *const u8, 0xfc98).to_vec();
        let (cptr, clen): (usize, usize) = (rd(cd + 0x2b50 + 8), rd(cd + 0x2b50 + 16));
        out.extend_from_slice(&(clen as u64).to_le_bytes());
        if clen < 512 { out.extend_from_slice(std::slice::from_raw_parts(cptr as *const u8, clen * 0xf50)); }
        let _ = std::fs::write(&path, &out);
        println!("CDDUMP {path} CI len={clen} gs=0x{gs:x} ci=0x{ci:x} db=0x{db:x}");
    }
    replay_map.write_header(cd + 0xf8c8);
    athlete_map.write_header(cd + 0xf958);

    *((base + AI_FACTORY_FN_SLOT) as *mut usize) = base + AI_FACTORY;
    *((base + AI_FACTORY_STATE) as *mut u32) = 0;
    let ctrl = alloc16(0x1ea0); // 0.8.0 확정(12-09): PREPARE 가 out+0x1e90 까지 1B 씀(27670e9) · 구 0x1e90 은 1B 넘침
    let prepare: PrepareReplay = std::mem::transmute(base + PREPARE_REPLAY);
    // 진단(12-09): 게임 재생 핸들러는 PREPARE(r9=1, a5=씬 스택 top+0x10 — 3115 에서 0x4c1)로 부른다(RE 2026-12-09_0.8.0-챔피언정의출처). LAB_PR9·LAB_PA5·LAB_PA6 로 바꿔 본다.
    let pe = |k: &str| std::env::var(k).ok().and_then(|v| if let Some(h) = v.strip_prefix("0x") { usize::from_str_radix(h, 16).ok() } else { v.parse().ok() }).unwrap_or(0);
    prepare(ctrl, cd, key, pe("LAB_PR9"), pe("LAB_PA5"), pe("LAB_PA6"));
    if rd::<u64>(ctrl as usize) == u64::MAX {
        return Err(format!("리플레이 {key}의 참가자나 챔피언을 조립하지 못했습니다"));
    }
    // 진단(12-09): LAB_K=<k> → ctrl+0x1e00(경기 종류 코드) 강제. 게임은 PREPARE 가 CD+0xf898 대회 원소 +0xae 로 쓴다.
    if let Some(k) = std::env::var("LAB_K").ok().and_then(|v| v.parse::<u8>().ok()) { *((ctrl as usize + 0x1e00) as *mut u8) = k; }
    let (world, wvt): (usize, usize) = (rd(ctrl as usize + CTRL_WORLD), rd(ctrl as usize + CTRL_WORLD_VT));
    let setting: usize = rd(ctrl as usize + 0x1dd0);
    if world == 0 || wvt == 0 || setting == 0 { return Err("리플레이 World 생성 실패".into()); }
    let ctx = alloc16(0x40);
    *((ctx as usize + 0x10) as *mut usize) = base + ORACLE_SENTINEL;
    Ok(Game { base, ctrl, ctx, out: alloc16(FRAME_SIZE + 0x40), world, wvt, gs: setting + 0x10, mode })
}

/// 게임 exe 경로(main.rs 가 불러오기 직전에 넣는다) — 옆의 bundle.game_data 에서 data_item 을 읽는다.
pub static GAME_EXE: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// data_item 원본 바이트(에셋 경로 오름차순 = 게임 0x21055c0 의 정렬). LAB_DI=<폴더> 면 그 폴더의 파일(이름 순). 한 번만 읽는다.
fn data_items() -> &'static Vec<(String, Vec<u8>)> {
    static C: std::sync::OnceLock<Vec<(String, Vec<u8>)>> = std::sync::OnceLock::new();
    C.get_or_init(|| {
        let mut v: Vec<(String, Vec<u8>)> = Vec::new();
        if let Ok(dir) = std::env::var("LAB_DI") {
            if let Ok(r) = std::fs::read_dir(&dir) { for e in r.flatten() { if let Ok(b) = std::fs::read(e.path()) { v.push((e.file_name().to_string_lossy().into_owned(), b)); } } }
        } else if let Some(exe) = GAME_EXE.get() {
            let bp = std::path::Path::new(exe).with_file_name("bundle.game_data");
            if let Err(e) = read_bundle_kind(&bp, "data_item", &mut v) { println!("WARN data_item 을 못 읽음({}): {e} — 0.8.0 기록 재현이 어긋난다", bp.display()); }
        }
        v.sort_by(|a, b| a.0.cmp(&b.0));
        v
    })
}

/// bundle.game_data = [u32 개수] + 항목마다 [u32+종류][u32+키][u32 길이][바이트] (app/src/setup.rs 와 같은 형식)
fn read_bundle_kind(p: &std::path::Path, want: &str, out: &mut Vec<(String, Vec<u8>)>) -> std::io::Result<()> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = std::io::BufReader::new(std::fs::File::open(p)?);
    let mut u32le = |f: &mut std::io::BufReader<std::fs::File>| -> std::io::Result<usize> { let mut b = [0u8; 4]; f.read_exact(&mut b)?; Ok(u32::from_le_bytes(b) as usize) };
    let n = u32le(&mut f)?;
    if n > 1_000_000 { return Err(std::io::Error::other("번들 형식이 다릅니다")); }
    for _ in 0..n {
        let mut text = |f: &mut std::io::BufReader<std::fs::File>| -> std::io::Result<String> { let mut b = [0u8; 4]; f.read_exact(&mut b)?; let k = u32::from_le_bytes(b) as usize; if k > 4096 { return Err(std::io::Error::other("번들 형식이 다릅니다")); } let mut s = vec![0u8; k]; f.read_exact(&mut s)?; Ok(String::from_utf8_lossy(&s).into_owned()) };
        let (kind, key) = (text(&mut f)?, text(&mut f)?);
        let len = u32le(&mut f)?;
        if kind == want && len < 16 << 20 { let mut b = vec![0u8; len]; f.read_exact(&mut b)?; out.push((key, b)); } else { f.seek(SeekFrom::Current(len as i64))?; }
    }
    Ok(())
}

/// DB 아이템 설정마다 한 번만 붙인다(재부착 = 옛 Box drop·next_tier 재할당 · 확장 Vec 이 push 로 재할당되면 사본들이 해제된 포인터를 들게 되므로 원본에만 붙이고 사본은 그 뒤에 뜬다).
unsafe fn attach_data_items_once(base: usize, items: usize) {
    static DONE: std::sync::Mutex<Vec<usize>> = std::sync::Mutex::new(Vec::new());
    let mut d = DONE.lock().unwrap_or_else(|e| e.into_inner());
    if d.contains(&items) { return; }
    d.push(items);
    attach_data_items(base, items);
}

/// data_item 을 아이템 설정(DB 아이템 설정 = CD+0xbbc0 의 원본)에 붙인다: 파서 0x3f0b00(out 0x1C8, rdr{ptr,len,pos}) → 0x2104b60(items, DataItem*). (RE 2026-12-10)
unsafe fn attach_data_items(base: usize, items: usize) {
    type DiParse = unsafe extern "win64" fn(*mut u8, *const usize);
    type DiAttach = unsafe extern "win64" fn(usize, *mut u8) -> usize;
    let parse: DiParse = std::mem::transmute(base + DI_PARSE);
    let attach: DiAttach = std::mem::transmute(base + DI_ATTACH);
    let list = data_items();
    let mut ok = 0usize;
    for (key, bytes) in list {
        let buf = alloc16(0x1d0); // DataItem 0x1C8 — 0x2104b60 이 필드를 복제해 가므로 원본은 그대로 둔다(작은 누수)
        let rdr = [bytes.as_ptr() as usize, bytes.len(), 0usize];
        parse(buf, rdr.as_ptr());
        if rd::<u64>(buf as usize) == u64::MAX { println!("WARN data_item 파싱 실패 {key}"); continue; }
        attach(items, buf);
        ok += 1;
    }
    if std::env::var("LAB_DI_LOG").is_ok() {
        let (ep, en): (usize, usize) = (rd(items + 0x3030), rd(items + 0x3038));
        let act: Vec<String> = (0..en).map(|i| { let e = ep + i * 0x1a8; format!("{}:{}{}", 30 + i, rstr(e), if rd::<usize>(e + 0x190) != 0 { "" } else { "(비활성)" }) }).collect();
        println!("DI {ok}/{} 부착 · {}", list.len(), act.join(" "));
    }
}

/// 진단(12-09): World 와 선수 객체를 파일로. 형식 = [u64 틱][World 0x15000][u64 n][선수 i 주소 차이 무시하고 0x1800 씩 n 개]
unsafe fn world_dump(world: usize, wvt: usize, path: &str) {
    let mut out = (rd::<u64>(world + W_TICK)).to_le_bytes().to_vec();
    out.extend_from_slice(std::slice::from_raw_parts(world as *const u8, 0x15000));
    let (s, e) = call3_ret2(rd::<usize>(wvt + 0x220), world, 0, 0);
    let n = if e >= s { (e - s) / 8 + 1 } else { 0 };
    println!("WDUMP tick {} 선수 슬라이스 0x{s:x}..0x{e:x} n={n} · world+0x920..0x938 = {:x} {:x} {:x} {:x}", rd::<u64>(world + W_TICK), rd::<u64>(world + 0x920), rd::<u64>(world + 0x928), rd::<u64>(world + 0x930), rd::<u64>(world + 0x938));
    out.extend_from_slice(&(n as u64).to_le_bytes());
    for i in 0..n.min(16) {
        let el: usize = rd(s + i * 8);
        let mut b = vec![0u8; 0x1800];
        if el > 0x10000 { crate::read_bytes(el, &mut b); }
        out.extend_from_slice(&b);
    }
    // Vec 내용: World 본문에서 {cap,ptr,len} 모양을 찾아 [off][len][n][바이트 n] (n = min(len*0x100, 0x10000), 읽을 수 있는 데까지)
    let mut o = 0usize;
    while o + 0x18 <= 0x14cc0 {
        let (c, p, l): (u64, u64, u64) = (rd(world + o), rd(world + o + 8), rd(world + o + 16));
        if l > 0 && l <= c && c < 0x100000 && (0x10000..0x8000_0000_0000).contains(&p) {
            let want = if o == 0x7f8 { (l as usize) * 0x788 } else { ((l as usize) * 0x100).min(0x10000) }; // +0x7f8 = entity Container data(원소 0x788 · RE 12-09)
            let mut buf = vec![0u8; want];
            let mut got = 0usize;
            while got < want { let k = (want - got).min(0x1000); if !crate::read_bytes(p as usize + got, &mut buf[got..got + k]) { break; } got += k; }
            out.extend_from_slice(&(o as u64).to_le_bytes()); out.extend_from_slice(&l.to_le_bytes()); out.extend_from_slice(&(got as u64).to_le_bytes()); out.extend_from_slice(&buf[..got]);
            o += 0x18;
        } else { o += 8; }
    }
    let _ = std::fs::write(path, &out);
}

/// 리플레이 노드(MatchReplayData*) 1건을 재시뮬.
pub unsafe fn simulate(base: usize, db: usize, mrd: usize, log: bool) -> Result<SimResult, String> {
    let swaps = std::env::var("LAB_SWAP").ok();
    let g = start_replay(base, db, mrd, 0, &[], swaps.as_deref())?;
    let (world, wvt) = (g.world, g.wvt);
    let seed: u64 = rd(mrd + 0x350);
    let wseed: u64 = rd(world + W_SEED);
    if log {
        println!("    World vt = game+0x{:x} · seed 0x{wseed:016x} · observer_flag={}", wvt - base, rd::<u8>(base + OBSERVER_FLAG));
        WORLD_VT.with(|c| c.set(wvt));
        dump_builds(mrd, world);
        let fat = [world, wvt];
        for team in 0..2 {
            let strategy = strategy_json(base, &fat, team).unwrap_or_default();
            println!("      [팀전술] team{team} {}B: {}", strategy.len(), strategy.chars().take(600).collect::<String>());
        }
    }
    let t0 = std::time::Instant::now();
    // 진단(12-09): LAB_WDUMP=<틱>:<경로> → 그 틱 직후 World(0x15000)·선수 객체(각 0x1800)를 파일로(게임 RPM 덤프와 비교용).
    let wdump: Option<(usize, String)> = std::env::var("LAB_WDUMP").ok().and_then(|v| { let (t, p) = v.split_once(':')?; Some((t.parse().ok()?, p.to_string())) });
    if let Some((0, path)) = wdump.as_ref() { world_dump(world, g.wvt, path); }
    let kt = std::env::var("LAB_KT").is_ok(); // 진단 12-09: 킬 변화 틱 출력
    let mut last_k = (0u64, 0u64);
    let mut n = 0usize;
    while n <= 0x927bf {
        let Some(frame) = g.step(std::env::var("LAB_REC").ok().and_then(|v| v.parse().ok()).unwrap_or(0)) else { break; }; // LAB_REC 진단 12-09
        g.drop_frame(frame);
        n += 1;
        if let Some((t, path)) = wdump.as_ref() { if n == *t { world_dump(world, g.wvt, path); } }
        if kt { let k: (u64, u64) = (rd(world + W_KILL0), rd(world + W_KILL1)); if k != last_k { println!("      [KT] tick {n} 킬 {}:{}", k.0, k.1); last_k = k; } }
    }
    // 선수별 킬 합(기록 performance.kills 와 같은 기준) — SimVtableV1 player_count(+192)/player_at(+200)/player_team(+248)/player_kills(+272)
    let fat2: [usize; 2] = [world, wvt];
    let st = fat2.as_ptr() as *const u8;
    let tbl = base + 0x4b52f68;
    let pc: unsafe extern "C" fn(*const u8) -> usize = std::mem::transmute(rd::<usize>(tbl + 192));
    let pat: unsafe extern "C" fn(*const u8, usize) -> u64 = std::mem::transmute(rd::<usize>(tbl + 200));
    let pteam: unsafe extern "C" fn(*const u8, u64) -> usize = std::mem::transmute(rd::<usize>(tbl + 248));
    let pk: unsafe extern "C" fn(*const u8, u64) -> usize = std::mem::transmute(rd::<usize>(tbl + 272));
    let mut pkills = (0u64, 0u64);
    for i in 0..pc(st) {
        let h = pat(st, i);
        let k = pk(st, h) as u64;
        if pteam(st, h) == 0 { pkills.0 += k } else { pkills.1 += k }
    }
    Ok(SimResult {
        ticks: n,
        pkills,
        world_tick: rd(world + W_TICK),
        kills: (rd(world + W_KILL0), rd(world + W_KILL1)),
        seed_ok: wseed == seed,
        wall: t0.elapsed(),
    })
}
