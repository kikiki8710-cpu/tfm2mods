use mod_api_stable::{ClientCtxV1, ServerCtxV1, StableClient, StableServerCtx, UiVtableV1};
use std::{ffi::c_void, mem, ptr};

/// ★v0.2.5(12-03) 게임 빌드별 주소. 한 소스로 0.7.4·0.8.0b 를 모두 빌드한다(실행 파일 TimeDateStamp·SizeOfImage 로 고름).
pub struct Layout {
    stamp: u32,
    size: u32,
    match_get: usize,
    match_set: usize,
    match_lookup: usize,
    match_insert: usize,
    /// MATCH_INSERT 진입부 `cmp byte [rcx+0x73?],2` 의 변위 하위 바이트(GameModeKind 오프셋)
    insert_mode: u8,
    add_days: usize,
    match_table: usize,
    match_id: usize,
    game_date: usize,
    year_list: usize,
    cup_draw_call: usize,
    cup_draw: usize,
    stock_cup_call: [u8; 5],
    ui_find: usize,
    dropdown_set: usize,
    ui_vtable: usize,
    ui_state_get: usize,
    // Database.international_seed_cache: Vec<InternationalSeedCacheEntry> {cap, ptr, len}.
    // Entry 0x58B = cm/ce/cw Vec<SeedSlotEntry>{cap, ptr, len} @0/0x18/0x30, year @0x48, season u8 @0x50.
    // SeedSlotEntry 24B = region_id @0, slots @8, rating i32 @0x10 (RE 2026-12-02 · 0.7.4).
    seed_cache: usize,
    // ★v0.2.5(12-03) 결승 칸 패치(RE 2026-12-03_0.8.0b_결승칸패치_순위훅_설계). 각각 5바이트 `mov reg,[ptr+len*8-8]`(= last()).
    /// 연도별 기록 서버 빌더의 리그 플레이오프 last() 읽기
    league_last: usize,
    /// 같은 빌더의 국제대회판 knockout last() 읽기
    cup_last: usize,
    /// 국제대회 참가팀 순위 기준 시즌 선택 클로저의 last() 읽기
    season_last: usize,
    /// get_final_team_for_rank_with_matches game_core 판과 그 호출 지점(get_real_id)
    rank_core: usize,
    rank_core_calls: &'static [usize],
    /// 같은 함수의 game_view 판(팀 역사 화면 league_final_rank)과 호출 지점
    rank_view: usize,
    rank_view_calls: &'static [usize],
    // ★v0.2.5(12-03 · 인게임 뒤 추가) 「팀 수상 기록」 패널(클라이언트)의 last() 읽기 — RE 2026-12-03_0.8.0b_수상기록패널_준우승0회.
    // 지점 = 5바이트 `mov <출력>,[rcx+rax*8-8]` (rax=len, rcx=ptr, 둘 다 뒤에서 dead). 대조 = 앞 7바이트(ptr 로드) + 그 5바이트.
    /// 리그 우승·준우승 횟수 → 결승 칸 min(len-1,7)
    panel_league: usize,
    panel_league_bytes: [u8; 12],
    /// 국제대회 우승·준우승 횟수 → 결승 칸 min(len,14)-1
    panel_cup: usize,
    panel_cup_bytes: [u8; 12],
    // ★v0.2.6(12-03) 순위 화면 — RE 2026-12-03_0.8.0b_순위화면_빈화면.
    /// rank_ui create 의 리그 플레이오프 len 로드 7바이트 mov reg,[rsi-0xb0] → min(len,8) (8칸 넘으면 노드 못 찾아 화면이 통째로 사라짐)
    rank_len: usize,
    rank_len_bytes: [u8; 7],
    /// 동굴의 cmp reg,8 + mov reg32,8(레지스터가 버전마다 다름)
    rank_clamp: [u8; 10],
    /// rank_ui create 와 그 호출 지점(선택 항목 = 7번째 인자 · 0 = 모름 → 대진표 덮어 그리기 끔)
    rank_create: usize,
    rank_create_call: usize,
}

static LAYOUTS: [Layout; 2] = [
    // 0.8.0 베타 (exe sha256 2EAC6113…)
    Layout {
        stamp: 0x6b0f74cf, size: 0x6149000,
        match_get: 0x3a936c0, match_set: 0x3a94280, match_lookup: 0xa5bd80, match_insert: 0x151ce90,
        insert_mode: 0x3b, // GameModeKind 0x73a→0x73b
        add_days: 0x54f20,
        match_table: 0x19430, // MATCH_INSERT `lea rax,[rsi+0x19430]`
        match_id: 0x19460,    // MATCH_INSERT `inc qword [rsi+0x19460]`
        game_date: 0x19ab8,   // 0x1748dc0 `mov r15d,[r12+0x19ab8]`
        year_list: 0x19530,   // 0x1748dc0 `mov rax,[r12+0x19530]; mov r8,[rax+0x48]`
        cup_draw_call: 0x1454551, cup_draw: 0x1b24070, stock_cup_call: [0xe8, 0x1a, 0xfb, 0x6c, 0x00],
        ui_find: 0x1c4310, dropdown_set: 0x2191d0, ui_vtable: 0x49a4d60, ui_state_get: 0x3a60cd0,
        seed_cache: 0x16e50, // 0x1b2b900 `mov rdi,[rsi+0x16e58]; imul rdx,rdx,0x58`
        league_last: 0x2c22aac, // in 0x2c22920
        cup_last: 0x2c2411c,    // in 0x2c23f90
        season_last: 0x1af8b51, // in 0x1af89c0
        rank_core: 0x1adf710, rank_core_calls: &[0x1ff7ede],
        rank_view: 0x31e31b0, rank_view_calls: &[0x270093a, 0x2700976],
        panel_league: 0x2459aea, // in 0x2459640 — mov rbx,[rcx+rax*8-8]
        panel_league_bytes: [0x48, 0x8b, 0x8f, 0x48, 0xff, 0xff, 0xff, 0x48, 0x8b, 0x5c, 0xc1, 0xf8],
        panel_cup: 0x245a727, // mov rdi,[rcx+rax*8-8]
        panel_cup_bytes: [0x49, 0x8b, 0x8f, 0x68, 0xff, 0xff, 0xff, 0x48, 0x8b, 0x7c, 0xc1, 0xf8],
        rank_len: 0x354d43f, // in rank_ui create 0x354a430 — mov r15,[rsi-0xb0]
        rank_len_bytes: [0x4c, 0x8b, 0xbe, 0x50, 0xff, 0xff, 0xff],
        rank_clamp: [0x49, 0x83, 0xff, 0x08, 0x41, 0xbf, 0x08, 0, 0, 0], // cmp r15,8 · mov r15d,8
        rank_create: 0x354a430, rank_create_call: 0xe25fc3, // 디스패처 0xe24d70 안
    },
    // 0.7.4 — 동결 표(MIG 스캔 제외)
    include!("layout_074.rs"),
];

/// 지금 실행 파일에 맞는 주소 표. 모르는 빌드면 None(모드 기능을 켜지 않는다).
fn layout(base: usize) -> Option<&'static Layout> {
    let header = u32_at(base + 0x3c)? as usize;
    if header >= 0x1000 {
        return None;
    }
    let stamp = u32_at(base + header + 8)?;
    let size = u32_at(base + header + 80)?;
    LAYOUTS.iter().find(|l| l.stamp == stamp && l.size == size)
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> usize;
    fn GetCurrentProcess() -> usize;
    fn ReadProcessMemory(
        process: usize, address: usize, output: *mut c_void, bytes: usize, read: *mut usize,
    ) -> i32;
    fn VirtualAlloc(address: usize, bytes: usize, allocation: u32, protection: u32) -> usize;
    fn VirtualFree(address: usize, bytes: usize, free: u32) -> i32;
    fn VirtualProtect(address: usize, bytes: usize, protection: u32, old: *mut u32) -> i32;
    fn FlushInstructionCache(process: usize, address: usize, bytes: usize) -> i32;
    fn GetProcessHeap() -> usize;
    fn HeapAlloc(heap: usize, flags: u32, size: usize) -> *mut u8;
    fn HeapFree(heap: usize, flags: u32, data: *mut u8) -> i32;
}

fn read<const N: usize>(address: usize) -> Option<[u8; N]> {
    let mut output = [0; N];
    let mut bytes = 0;
    let result = unsafe {
        ReadProcessMemory(GetCurrentProcess(), address, output.as_mut_ptr().cast(), N, &mut bytes)
    };
    (result != 0 && bytes == N).then_some(output)
}

fn usize_at(address: usize) -> Option<usize> {
    read(address).map(usize::from_le_bytes)
}

fn u32_at(address: usize) -> Option<u32> {
    read(address).map(u32::from_le_bytes)
}

#[repr(C)]
struct DropdownItem {
    icon: [u8; 0xd0],
    color: [f32; 4],
    text: [usize; 3],
}

const _: () = assert!(mem::size_of::<DropdownItem>() == 0xf8);

pub struct Dropdowns {
    base: usize,
    l: &'static Layout,
    root: usize,
}

impl Dropdowns {
    pub fn open(client: &StableClient<'_>) -> Option<Self> {
        let base = unsafe { GetModuleHandleW(ptr::null()) };
        let l = layout(base)?;
        if read::<16>(base + l.ui_find) != Some([0x41,0x57,0x41,0x56,0x41,0x55,0x41,0x54,0x56,0x57,0x53,0x48,0x83,0xec,0x20,0x48])
            || read::<16>(base + l.dropdown_set) != Some([0x55,0x41,0x57,0x41,0x56,0x56,0x57,0x53,0x48,0x83,0xec,0x58,0x48,0x8d,0x6c,0x24])
            || mem::size_of::<StableClient<'_>>() != mem::size_of::<usize>()
        {
            return None;
        }
        let raw = usize_at(client as *const StableClient<'_> as usize)?;
        let ui = usize_at(raw + mem::offset_of!(ClientCtxV1, ui))?;
        if ui != base + l.ui_vtable
            || usize_at(ui + mem::offset_of!(UiVtableV1, state_get_json)) != Some(base + l.ui_state_get)
        {
            return None;
        }
        let state = usize_at(raw + mem::offset_of!(ClientCtxV1, state))?;
        let root = usize_at(state + 0x70)?;
        (root != 0).then_some(Self { base, l, root })
    }

    pub fn set(&self, client: &StableClient<'_>, path: &str, labels: &[String], selected: usize) -> bool {
        if client.ui_runner_name(path).as_deref() != Some("dropdown") || labels.is_empty() {
            return false;
        }
        let segments: Vec<_> = path.split('.').map(|p| [p.as_ptr() as usize, p.len()]).collect();
        let find: unsafe extern "system" fn(usize, *const [usize; 2], usize) -> usize =
            unsafe { mem::transmute(self.base + self.l.ui_find) };
        let node = unsafe { find(self.root, segments.as_ptr(), segments.len()) };
        let Some(runner) = usize_at(node + 0x230).filter(|&runner| runner != 0) else { return false; };
        unsafe {
            // The game's setter and destructor release nonzero-capacity buffers with HeapFree.
            let heap = GetProcessHeap();
            let items = HeapAlloc(heap, 0, labels.len() * mem::size_of::<DropdownItem>()).cast::<DropdownItem>();
            if items.is_null() {
                return false;
            }
            for (index, label) in labels.iter().enumerate() {
                let buffer = HeapAlloc(heap, 0, label.len().max(1));
                if buffer.is_null() {
                    for prior in 0..index {
                        HeapFree(heap, 0, (*items.add(prior)).text[1] as *mut u8);
                    }
                    HeapFree(heap, 0, items.cast());
                    return false;
                }
                ptr::copy_nonoverlapping(label.as_ptr(), buffer, label.len());
                items.add(index).write(DropdownItem {
                    icon: [0; 0xd0],
                    color: [0.91, 0.91, 0.91, 1.0],
                    text: [label.len().max(1), buffer as usize, label.len()],
                });
            }
            let input = [labels.len(), items as usize, labels.len()];
            let set: unsafe extern "system" fn(usize, usize, *const [usize; 3]) =
                mem::transmute(self.base + self.l.dropdown_set);
            set(runner, selected, &input);
        }
        true
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TeamSource {
    Normal(usize),
    Winner(usize),
    Loser(usize),
    Rank(usize, u8),
    Pending,
}

impl TeamSource {
    fn words(self) -> [usize; 3] {
        match self {
            Self::Normal(id) => [0, id, 0],
            Self::Winner(id) => [1, id, 0],
            Self::Loser(id) => [2, id, 0],
            Self::Rank(id, rank) => [3, id, usize::from(rank)],
            Self::Pending => [1, usize::MAX, 0],
        }
    }

    pub fn json(self) -> serde_json::Value {
        use serde_json::json;
        match self {
            Self::Normal(id) => json!({"Normal": id}),
            Self::Winner(id) => json!({"WinnerOf": id}),
            Self::Loser(id) => json!({"LoserOf": id}),
            Self::Rank(id, rank) => json!({"CompetitionRank": [id, rank]}),
            Self::Pending => Self::Winner(usize::MAX).json(),
        }
    }
}

#[repr(align(16))]
pub struct NewMatch([u8; 0xa0]);

impl NewMatch {
    fn word(&mut self, offset: usize, value: usize) {
        self.0[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
    }

    pub fn set_fixture(&mut self, sources: [TeamSource; 2], need_win: u8, date: u32, seconds: u32) {
        for (index, source) in sources.into_iter().enumerate() {
            for (i, word) in source.words().into_iter().enumerate() {
                self.word(0x28 + index * 0x20 + i * 8, word);
            }
        }
        self.word(0x88, usize::from(need_win));
        self.0[0x90..0x94].copy_from_slice(&date.to_le_bytes());
        self.0[0x94..0x98].copy_from_slice(&seconds.to_le_bytes());
        self.0[0x98..0x9c].fill(0);
    }
}

pub struct Game {
    base: usize,
    l: &'static Layout,
    db: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct SeedSlot {
    pub region: usize,
    pub slots: usize,
}

/// groups = [Champions·Masters, Challengers Eastern, Challengers Western]
#[derive(Clone, Debug)]
pub struct SeedEntry {
    pub year: usize,
    pub season: u8,
    pub groups: [Vec<SeedSlot>; 3],
}

impl Game {
    pub fn open(ctx: &StableServerCtx<'_>) -> Result<Self, String> {
        let failed = crate::lang::l("현재 실행 파일의 경기 데이터 구조를 확인할 수 없습니다.", "Cannot verify the match data layout of this game build.").to_string();
        let base = unsafe { GetModuleHandleW(ptr::null()) };
        let l = layout(base).ok_or_else(|| failed.clone())?;
        if read::<24>(base + l.match_insert)
                != Some([0x56,0x57,0x53,0x48,0x81,0xec,0x60,0x01,0,0,0x48,0x89,0xce,0x80,0xb9,l.insert_mode,0x07,0,0,0x02,0x75,0x1e,0x80,0xba])
            || read::<16>(base + l.add_days)
                != Some([0x56,0x57,0x55,0x53,0x48,0x83,0xec,0x28,0x41,0x89,0xca,0x41,0xc1,0xea,0x04,0x41])
            || read::<16>(base + l.match_lookup)
                != Some([0x56,0x48,0x83,0x79,0x18,0,0x0f,0x84,0x9f,0,0,0,0x48,0xb8,0xc5,0xa9])
        {
            return Err(failed);
        }
        if mem::size_of::<StableServerCtx>() != mem::size_of::<usize>() {
            return Err(failed);
        }
        let ctx_address = ctx as *const StableServerCtx<'_> as usize;
        let raw = usize_at(ctx_address).ok_or_else(|| failed.clone())?;
        if usize_at(raw) != Some(mem::size_of::<ServerCtxV1>()) {
            return Err(failed);
        }
        let vtable = usize_at(raw + mem::offset_of!(ServerCtxV1, vtable)).ok_or_else(|| failed.clone())?;
        let get = mem::offset_of!(mod_api_stable::ServerVtableV1, record_get_json);
        let set = mem::offset_of!(mod_api_stable::ServerVtableV1, record_set_json);
        if usize_at(vtable + get) != Some(base + l.match_get)
            || usize_at(vtable + set) != Some(base + l.match_set)
        {
            return Err(failed);
        }
        let state = usize_at(raw + mem::offset_of!(ServerCtxV1, state)).ok_or_else(|| failed.clone())?;
        let db = usize_at(state + 0x10).ok_or_else(|| failed.clone())?;
        let game = Self { base, l, db };
        if game.date().is_none() || game.next_match_id().is_none() {
            return Err(failed);
        }
        Ok(game)
    }

    pub fn date(&self) -> Option<u32> {
        u32_at(self.db + self.l.game_date).filter(|&date| {
            (2000..=3000).contains(&(date >> 13)) && (1..=366).contains(&((date >> 4) & 0x1ff))
        })
    }

    pub fn next_match_id(&self) -> Option<usize> {
        usize_at(self.db + self.l.match_id).filter(|id| (1..usize::MAX - 1000).contains(id))
    }

    /// The game's per-season international berth allocation (filled just before each regular season starts).
    pub fn seed_cache(&self) -> Option<Vec<SeedEntry>> {
        let vec = |address: usize, limit: usize| -> Option<(usize, usize)> {
            let cap = usize_at(address)?;
            let data = usize_at(address + 8)?;
            let len = usize_at(address + 16)?;
            let pointer_ok = len == 0 || (0x10000..1 << 48).contains(&data);
            (len <= cap && len <= limit && pointer_ok).then_some((data, len))
        };
        let (data, len) = vec(self.db + self.l.seed_cache, 64)?;
        let mut entries = Vec::with_capacity(len);
        for i in 0..len {
            let entry = data + i * 0x58;
            let mut groups: [Vec<SeedSlot>; 3] = Default::default();
            for (group, slots) in groups.iter_mut().enumerate() {
                let (items, count) = vec(entry + group * 0x18, 16)?;
                for k in 0..count {
                    let region = usize_at(items + k * 24)?;
                    let berths = usize_at(items + k * 24 + 8)?;
                    if region >= 64 || berths > 16 {
                        return None;
                    }
                    slots.push(SeedSlot { region, slots: berths });
                }
            }
            let year = usize_at(entry + 0x48)?;
            let season = read::<1>(entry + 0x50)?[0];
            if !(2000..=3000).contains(&year) || season > 1 {
                return None;
            }
            entries.push(SeedEntry { year, season, groups });
        }
        Some(entries)
    }

    pub fn date_after(&self, date: u32, days: u32) -> Option<u32> {
        // Native chrono::NaiveDate plus Days. Zero is the None niche.
        let add: unsafe extern "C" fn(u32, u64) -> u32 = unsafe { mem::transmute(self.base + self.l.add_days) };
        let date = unsafe { add(date, u64::from(days)) };
        (date != 0).then_some(date)
    }

    pub fn cup_deadline(&self, cup: u8) -> Option<u32> {
        let today = self.date()?;
        let head = usize_at(self.db + self.l.year_list)?;
        let mut node = usize_at(head.checked_add(72)?)?;
        for _ in 0..256 {
            if node == head { return None; }
            if usize_at(node.checked_add(56)?)? == (today >> 13) as usize {
                let events = usize_at(node.checked_add(32)?)?;
                let count = usize_at(node.checked_add(40)?)?;
                if !(1..=4096).contains(&count) { return None; }
                let mut draw = false;
                let mut final_day = None;
                for i in 0..count {
                    let row = read::<10>(events.checked_add(32 * i)?)?;
                    let day = u32::from_le_bytes(row[..4].try_into().ok()?);
                    if row[8] == 10 && row[9] == cup && day >= today { draw = true; }
                    if !draw { continue; }
                    if row[8] == 9 { break; }
                    if row[8] == 8 { final_day = Some(day); }
                }
                let day = final_day?;
                if cup < 2 { return Some(day); }
                return (1..=366).contains(&((day >> 4) & 0x1ff).saturating_sub(3)).then_some(day - 48);
            }
            node = usize_at(node.checked_add(72)?)?;
        }
        None
    }

    pub fn prepare_cup_draw(&self) -> Result<(), String> {
        let mut guard = CUP_HOOK.lock().unwrap_or_else(|error| error.into_inner());
        if guard.is_none() { *guard = Some(CupHook::install(self.base, self.l)?); }
        Ok(())
    }

    pub fn protect_cup(&self, competition: usize) -> Result<(), String> {
        self.prepare_cup_draw()?;
        let mut guard = CUP_HOOK.lock().unwrap_or_else(|error| error.into_inner());
        let hook = guard.as_mut().expect("prepared cup draw hook");
        if hook.db != self.db {
            hook.db = self.db;
            hook.competitions.clear();
        }
        hook.competitions.insert(competition);
        Ok(())
    }

    pub fn template(&self, id: usize) -> Option<NewMatch> {
        let lookup: unsafe extern "C" fn(usize, usize) -> usize =
            unsafe { mem::transmute(self.base + self.l.match_lookup) };
        let value = unsafe { lookup(self.db + self.l.match_table, id) };
        let bytes: [u8; 0xa0] = read(usize_at(value)?)?;
        let word = |offset| usize::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap());
        if word(0) != 0 || word(0x68) != 0 || word(0x70) != 8
            || word(0x78) != 0 || word(0x80) != id || bytes[0x9c..0x9e] != [0, 0] || bytes[0x9f] != 0xff
        {
            return None;
        }
        Some(NewMatch(bytes))
    }

    pub fn insert(&self, mut record: NewMatch) -> usize {
        // Calls the engine path that assigns the id and advances its match counter.
        let insert: unsafe extern "C" fn(usize, *mut u8) -> usize =
            unsafe { mem::transmute(self.base + self.l.match_insert) };
        unsafe { insert(self.db, record.0.as_mut_ptr()) }
    }
}

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

static CUP_HOOK: Mutex<Option<CupHook>> = Mutex::new(None);

struct CupHook {
    call: usize,
    stock: [u8; 5],
    thunk: usize,
    original: usize,
    db: usize,
    competitions: BTreeSet<usize>,
}

extern "system" fn cup_draw(db: usize, calendar: usize, competition: usize) -> i32 {
    let original = {
        let guard = CUP_HOOK.lock().unwrap_or_else(|error| error.into_inner());
        let Some(hook) = guard.as_ref() else { return 0; };
        if hook.db == db && hook.competitions.contains(&competition) { return 0; }
        hook.original
    };
    let draw: unsafe extern "system" fn(usize, usize, usize) -> i32 = unsafe { mem::transmute(original) };
    unsafe { draw(db, calendar, competition) }
}

fn write_call(address: usize, data: [u8; 5]) -> bool {
    unsafe {
        let mut old = 0;
        if VirtualProtect(address, data.len(), 0x40, &mut old) == 0 { return false; }
        ptr::copy_nonoverlapping(data.as_ptr(), address as *mut u8, data.len());
        FlushInstructionCache(GetCurrentProcess(), address, data.len());
        VirtualProtect(address, data.len(), old, &mut old);
        true
    }
}

impl CupHook {
    fn install(base: usize, l: &'static Layout) -> Result<Self, String> {
        let error = || crate::lang::l("국제대회 대진 생성 경로를 확인할 수 없습니다.", "Cannot verify the international draw code of this game build.").to_string();
        let call = base + l.cup_draw_call;
        if read::<5>(call) != Some(l.stock_cup_call) { return Err(error()); }
        let tail = (base + l.size as usize).next_multiple_of(0x10000);
        let thunk = (0..0x4000).find_map(|i| {
            let target = tail + i * 0x10000;
            i32::try_from(target as i64 - (call + 5) as i64).ok()?;
            let allocated = unsafe { VirtualAlloc(target, 4096, 0x3000, 0x04) };
            (allocated != 0).then_some(allocated)
        }).ok_or_else(error)?;
        // This call-site thunk forwards the three Win64 argument registers unchanged.
        let mut stub = [0x48, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0xff, 0xe0];
        stub[2..10].copy_from_slice(&(cup_draw as *const () as usize).to_le_bytes());
        let mut old = 0;
        let executable = unsafe {
            ptr::copy_nonoverlapping(stub.as_ptr(), thunk as *mut u8, stub.len());
            let executable = VirtualProtect(thunk, 4096, 0x20, &mut old) != 0;
            FlushInstructionCache(GetCurrentProcess(), thunk, stub.len());
            executable
        };
        let mut replacement = l.stock_cup_call;
        replacement[1..].copy_from_slice(&((thunk as i64 - (call + 5) as i64) as i32).to_le_bytes());
        if !executable || !write_call(call, replacement) {
            unsafe { VirtualFree(thunk, 0, 0x8000); }
            return Err(error());
        }
        Ok(Self { call, stock: l.stock_cup_call, thunk, original: base + l.cup_draw, db: 0, competitions: BTreeSet::new() })
    }
}

/// ★v0.2.5(12-03) 모드가 바꾼 리그 시즌의 「모양」. 결과는 담지 않는다 — 순위 훅이 그 순간의 경기 결과(게임이
/// 순위 함수에 넘기는 플레이오프 경기 포인터)로 즉석 계산한다. 그래서 결승이 끝난 바로 그 틱에 게임이 보상을
/// 계산해도 순위가 비지 않는다(ranked_teams 는 r≥3 이 None 이면 멈춘다 — RE 2026-12-03 수상기록패널).
pub struct Ranking {
    /// 게임 playoffs 순서 그대로 각 경기의 진행 순서(늦은 라운드일수록 큼). 길이 = playoffs 경기 수.
    pub orders: Vec<usize>,
    /// 플레이오프 참가 팀 수 = 정규시즌 1..=entrants위
    pub entrants: usize,
    /// 정규시즌 순서(모드 근사 — 승·세트 득실·팀 id). 같은 라운드 탈락 팀끼리의 순서와 (entrants, 6]위에 쓴다.
    pub regular: Vec<usize>,
}

static RANKINGS: Mutex<BTreeMap<usize, Ranking>> = Mutex::new(BTreeMap::new());

pub fn publish_rankings(fresh: BTreeMap<usize, Ranking>) {
    RANKINGS.lock().unwrap_or_else(|error| error.into_inner()).extend(fresh);
}

pub fn reset_rankings() {
    RANKINGS.lock().unwrap_or_else(|error| error.into_inner()).clear();
}

/// 최종 순위(1위부터). results = (경기 진행 순서, 승자, 패자). 늦은 라운드에서 마지막 경기를 한 팀이 위 →
/// 같은 라운드면 그 경기를 이긴 팀이 위 → 그래도 같으면 정규시즌 순위가 높은 팀이 위.
pub(crate) fn place(results: &[(usize, usize, usize)], regular: &[usize]) -> Vec<usize> {
    let mut last: BTreeMap<usize, (usize, bool)> = BTreeMap::new();
    for &(order, winner, loser) in results {
        for (team, won) in [(winner, true), (loser, false)] {
            let entry = last.entry(team).or_insert((order, won));
            if order >= entry.0 {
                *entry = (order, won);
            }
        }
    }
    let seed = |team: usize| regular.iter().position(|&t| t == team).unwrap_or(usize::MAX);
    let mut teams: Vec<_> = last.into_iter().collect();
    teams.sort_by_key(|&(team, (order, won))| (std::cmp::Reverse(order), std::cmp::Reverse(won), seed(team), team));
    teams.into_iter().map(|(team, _)| team).collect()
}

/// 리그 시즌 `competition` 의 `rank`위 팀. None = 게임 원래 함수에 맡긴다, Some(None) = 아직 안 정해짐.
/// `playoffs` = 게임이 넘긴 플레이오프 MatchInfo 포인터(playoffs 순서) — state u32 @0(2=끝남), winner @8, loser @0x10.
fn ranked_team(competition: usize, playoff_len: usize, rank: usize, playoffs: &[usize]) -> Option<Option<usize>> {
    // 게임 스레드에서 불린다 — 서버 틱이 표를 갈아 끼우는 중이면 원래 함수로 넘긴다.
    let table = RANKINGS.try_lock().ok()?;
    let ranking = table.get(&competition)?;
    if rank == 0 || playoff_len != ranking.orders.len() || playoffs.len() != ranking.orders.len() {
        return None;
    }
    if rank <= ranking.entrants {
        let mut results = Vec::with_capacity(playoffs.len());
        for (&m, &order) in playoffs.iter().zip(&ranking.orders) {
            if u32_at(m)? != 2 {
                return Some(None);
            }
            results.push((order, usize_at(m.wrapping_add(8))?, usize_at(m.wrapping_add(0x10))?));
        }
        return Some(place(&results, &ranking.regular).get(rank - 1).copied());
    }
    // 원래 함수는 7위 이하를 정규시즌 표로 답한다 — 그 범위는 게임 값(동률 처리 포함)을 그대로 쓴다.
    if rank > 6 {
        return None;
    }
    Some(ranking.regular.get(rank - 1).copied())
}
pub fn reset_cups() {
    if let Some(hook) = CUP_HOOK.lock().unwrap_or_else(|error| error.into_inner()).as_mut() {
        hook.competitions.clear();
    }
}

pub fn unload_cups() {
    let mut guard = CUP_HOOK.lock().unwrap_or_else(|error| error.into_inner());
    if let Some(hook) = guard.as_ref() {
        if write_call(hook.call, hook.stock) {
            unsafe { VirtualFree(hook.thunk, 0, 0x8000); }
            *guard = None;
        }
    }
}

// ───────────── ★v0.2.5(12-03) 결승 칸·최종 순위 패치 ─────────────
// 게임이 플레이오프 「결승」을 세 가지로 읽는다(RE 2026-12-03): last() / min(len-1,7) / 순위 함수의 고정 칸.
// 모드는 결승을 [7](국제대회 [13])에 두므로 last() 5곳(연도별 기록 리그·국제, 국제대회 순위 기준 시즌, 팀 수상 기록 패널 리그·국제)을
// 결승 칸으로 돌리고, 순위 함수는 모드가 바꾼 시즌에 한해 그 순간의 경기 결과로 즉석 계산해 답한다.
// 원래 대진(리그 ≤8 · 국제대회 ≤14 경기)에서는 패치 전과 결과가 같다.

/// 모듈에서 rel32 로 닿는 곳에 실행 페이지 하나를 잡는다.
fn alloc_near(base: usize, l: &Layout) -> Option<usize> {
    let tail = (base + l.size as usize).next_multiple_of(0x10000);
    (0..0x4000).find_map(|i| {
        let target = tail + i * 0x10000;
        i32::try_from(target as i64 - base as i64).ok()?;
        let allocated = unsafe { VirtualAlloc(target, 4096, 0x3000, 0x04) };
        (allocated != 0).then_some(allocated)
    })
}

fn rel32(from_end: usize, to: usize) -> Option<[u8; 4]> {
    i32::try_from(to as i64 - from_end as i64).ok().map(i32::to_le_bytes)
}

/// 순위 썽크가 부르는 판정. 0 = 원래 함수, 1 = None, 2 = Some(*out).
/// po_begin..po_end = 게임이 순위 함수에 넘긴 플레이오프 `&[&MatchInfo]`(5·6번째 인자).
extern "C" fn decide_rank(lc: usize, rank: usize, out: *mut usize, po_begin: usize, po_end: usize) -> u32 {
    std::panic::catch_unwind(|| {
        // LeagueCompetition: playoffs len +0x28, id +0xc8 (0.7.4·0.8.0b · 서버·클라이언트 같음)
        let (Some(id), Some(len)) = (usize_at(lc.wrapping_add(0xc8)), usize_at(lc.wrapping_add(0x28))) else { return 0 };
        if po_end < po_begin || (po_end - po_begin) % 8 != 0 || (po_end - po_begin) / 8 > 64 {
            return 0;
        }
        let Some(playoffs) = (0..(po_end - po_begin) / 8).map(|i| usize_at(po_begin + i * 8)).collect::<Option<Vec<_>>>() else { return 0 };
        match ranked_team(id, len, rank, &playoffs) {
            None => 0,
            Some(team) => {
                unsafe { out.write(team.unwrap_or(0)); }
                if team.is_some() { 2 } else { 1 }
            }
        }
    }).unwrap_or(0)
}

/// call 지점용 썽크: 인자(rcx·rdx·r8·r9·스택 2개)를 보존한 채 decide_rank(lc, rank, out, po_begin, po_end) 를 묻고,
/// 답이 있으면 rax=태그 0/1 · rdx=팀(Rust ScalarPair 반환)으로 돌아가고, 없으면 원래 함수로 그대로 점프한다.
/// 진입 때 스택: [rsp]=복귀 · [rsp+0x28]=po_begin · [rsp+0x30]=po_end → push 4 + sub 0x38 뒤 [rsp+0x80]/[rsp+0x88].
fn rank_thunk(original: usize) -> Vec<u8> {
    let mut code = vec![
        0x51, 0x52, 0x41, 0x50, 0x41, 0x51,             // push rcx/rdx/r8/r9
        0x48, 0x83, 0xec, 0x38,                         // sub rsp,0x38 (그림자 0x20 · 5번째 인자 · out · 16B 정렬)
        0x4c, 0x8b, 0x8c, 0x24, 0x80, 0x00, 0x00, 0x00, // mov r9,[rsp+0x80]   po_begin
        0x48, 0x8b, 0x84, 0x24, 0x88, 0x00, 0x00, 0x00, // mov rax,[rsp+0x88]  po_end
        0x48, 0x89, 0x44, 0x24, 0x20,                   // mov [rsp+0x20],rax  (5번째 인자)
        0x4c, 0x8d, 0x44, 0x24, 0x28,                   // lea r8,[rsp+0x28]   out
        0x48, 0xb8,                                     // mov rax, decide_rank
    ];
    code.extend_from_slice(&(decide_rank as *const () as usize).to_le_bytes());
    code.extend_from_slice(&[
        0xff, 0xd0,                         // call rax
        0x85, 0xc0,                         // test eax,eax
        0x74, 0x0c,                         // je original
        0x48, 0x8b, 0x54, 0x24, 0x28,       // mov rdx,[rsp+0x28]
        0x48, 0x83, 0xc4, 0x58,             // add rsp,0x58
        0xff, 0xc8,                         // dec eax (1→0 None · 2→1 Some)
        0xc3,                               // ret
        0x48, 0x83, 0xc4, 0x38,             // original: add rsp,0x38
        0x41, 0x59, 0x41, 0x58, 0x5a, 0x59, // pop r9/r8/rdx/rcx
        0x48, 0xb8,                         // mov rax, original
    ]);
    code.extend_from_slice(&original.to_le_bytes());
    code.extend_from_slice(&[0xff, 0xe0]); // jmp rax
    code
}
/// ★v0.2.6 순위 화면이 마지막으로 만들어진 선택 항목(rank_ui create 7번째 인자 16B: tag u8 @0 · id u64 @8).
/// RANK_SELECTION_TAG = tag+1 (0 = 아직 없음). 리그 플레이오프 = tag 1 · id = LC id.
static RANK_SELECTION_TAG: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static RANK_SELECTION_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// 순위 화면의 현재 선택(tag, id). 썽크가 설치되지 않았으면(0.7.4 등) None.
pub fn rank_selection() -> Option<(u8, usize)> {
    use std::sync::atomic::Ordering::Relaxed;
    let tag = RANK_SELECTION_TAG.load(Relaxed);
    (tag != 0).then(|| ((tag - 1) as u8, RANK_SELECTION_ID.load(Relaxed) as usize))
}

extern "C" fn note_rank_selection(selection: usize) {
    use std::sync::atomic::Ordering::Relaxed;
    let _ = std::panic::catch_unwind(|| {
        let (Some(head), Some(id)) = (read::<1>(selection), usize_at(selection.wrapping_add(8))) else { return };
        RANK_SELECTION_ID.store(id as u64, Relaxed);
        RANK_SELECTION_TAG.store(u32::from(head[0]) + 1, Relaxed);
    });
}

/// rank_ui create 호출 지점용 썽크: 인자를 보존한 채 7번째 인자(진입 때 [rsp+0x38])를 note_rank_selection 에 넘기고 원래 함수로 점프.
fn selection_thunk(original: usize) -> Vec<u8> {
    let mut code = vec![
        0x51, 0x52, 0x41, 0x50, 0x41, 0x51,             // push rcx/rdx/r8/r9
        0x48, 0x83, 0xec, 0x28,                         // sub rsp,0x28 (그림자 · 16B 정렬)
        0x48, 0x8b, 0x8c, 0x24, 0x80, 0x00, 0x00, 0x00, // mov rcx,[rsp+0x80]  (= 진입 rsp+0x38)
        0x48, 0xb8,                                     // mov rax, note_rank_selection
    ];
    code.extend_from_slice(&(note_rank_selection as *const () as usize).to_le_bytes());
    code.extend_from_slice(&[
        0xff, 0xd0,                         // call rax
        0x48, 0x83, 0xc4, 0x28,             // add rsp,0x28
        0x41, 0x59, 0x41, 0x58, 0x5a, 0x59, // pop r9/r8/rdx/rcx
        0x48, 0xb8,                         // mov rax, original
    ]);
    code.extend_from_slice(&original.to_le_bytes());
    code.extend_from_slice(&[0xff, 0xe0]); // jmp rax
    code
}

fn write_code(address: usize, data: &[u8]) -> bool {
    unsafe {
        let mut old = 0;
        if VirtualProtect(address, data.len(), 0x40, &mut old) == 0 { return false; }
        ptr::copy_nonoverlapping(data.as_ptr(), address as *mut u8, data.len());
        FlushInstructionCache(GetCurrentProcess(), address, data.len());
        VirtualProtect(address, data.len(), old, &mut old);
        true
    }
}

struct FinalPatch {
    page: usize,
    /// (주소, 원래 바이트)
    sites: Vec<(usize, Vec<u8>)>,
}

static FINAL_PATCH: Mutex<Option<FinalPatch>> = Mutex::new(None);

/// 결승 칸·순위·순위 화면 패치를 한 번 설치한다. 하나라도 바이트가 예상과 다르면 아무것도 바꾸지 않는다.
pub fn install_final_patches() -> Result<(), String> {
    let mut guard = FINAL_PATCH.lock().unwrap_or_else(|error| error.into_inner());
    if guard.is_some() {
        return Ok(());
    }
    let error = || crate::lang::l("연도별 기록·최종 순위 보정 코드를 이 게임 빌드에서 확인할 수 없습니다.", "Cannot verify the season-record and final-ranking code of this game build.").to_string();
    let base = unsafe { GetModuleHandleW(ptr::null()) };
    let l = layout(base).ok_or_else(error)?;
    // ① 모든 지점 대조
    const LEAGUE: [u8; 9] = [0x48, 0x8b, 0x50, 0x20, 0x48, 0x8b, 0x4c, 0xca, 0xf8]; // mov rdx,[rax+0x20]; mov rcx,[rdx+rcx*8-8]
    const SEASON: [u8; 9] = [0x4c, 0x8b, 0x53, 0x20, 0x4b, 0x8b, 0x5c, 0xf2, 0xf8]; // mov r10,[rbx+0x20]; mov rbx,[r10+r14*8-8]
    const PROLOGUE: [u8; 12] = [0x55, 0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x53];
    for (site, expected) in [(l.league_last, LEAGUE), (l.cup_last, LEAGUE), (l.season_last, SEASON)] {
        if read::<9>(base + site - 4) != Some(expected) {
            return Err(error());
        }
    }
    let calls_to = |target: usize, sites: &[usize]| {
        read::<12>(base + target) == Some(PROLOGUE)
            && sites.iter().all(|&site| read::<5>(base + site).is_some_and(|b| {
                b[0] == 0xe8 && (base + site + 5).wrapping_add(i32::from_le_bytes([b[1], b[2], b[3], b[4]]) as isize as usize) == base + target
            }))
    };
    if !calls_to(l.rank_core, l.rank_core_calls) || !calls_to(l.rank_view, l.rank_view_calls) {
        return Err(error());
    }
    // 수상 기록 패널: 앞 7바이트 ptr 로드 + `mov <출력>,[rcx+rax*8-8]` (REX 8B modrm(mod=01 rm=100) C1 F8)
    for (site, expected) in [(l.panel_league, l.panel_league_bytes), (l.panel_cup, l.panel_cup_bytes)] {
        let insn = &expected[7..];
        if read::<12>(base + site - 7) != Some(expected) || insn[1] != 0x8b || insn[2] & 0xc7 != 0x44 || insn[3] != 0xc1 || insn[4] != 0xf8 {
            return Err(error());
        }
    }
    // 순위 화면: len 로드 7바이트(앞 3바이트 = add rsi,r9) · create 호출 지점(있으면)
    if read::<7>(base + l.rank_len) != Some(l.rank_len_bytes) || read::<3>(base + l.rank_len - 3) != Some([0x4c, 0x01, 0xce]) {
        return Err(error());
    }
    let selection_hook = l.rank_create_call != 0;
    if selection_hook && !calls_to(l.rank_create, &[l.rank_create_call]) {
        return Err(error());
    }
    // ② 동굴·썽크를 한 페이지에 조립
    let page = alloc_near(base, l).ok_or_else(error)?;
    let mut code: Vec<u8> = vec![];
    let mut sites: Vec<(usize, Vec<u8>)> = vec![];
    // site 의 insn_len 바이트를 `jmp 동굴`(+nop)로 덮고, 동굴 = body + `jmp site+insn_len`
    let cave = |code: &mut Vec<u8>, site: usize, insn_len: usize, body: &[u8]| -> Option<Vec<u8>> {
        let start = page + code.len();
        code.extend_from_slice(body);
        let back = rel32(page + code.len() + 5, base + site + insn_len)?;
        code.push(0xe9);
        code.extend_from_slice(&back);
        let jump = rel32(base + site + 5, start)?;
        let mut patch = vec![0xe9, jump[0], jump[1], jump[2], jump[3]];
        patch.resize(insn_len, 0x90);
        Some(patch)
    };
    let mut planned: Vec<(usize, Vec<u8>)> = vec![];
    // 리그: rcx=len rdx=ptr → rcx = ptr[min(len-1,7)] (r8 = scratch)
    let league_body = [0x4c, 0x8d, 0x41, 0xff, 0x49, 0x83, 0xf8, 0x07, 0x76, 0x06, 0x41, 0xb8, 0x07, 0, 0, 0, 0x4a, 0x8b, 0x0c, 0xc2];
    // 국제대회: rcx=len rdx=ptr → rcx = ptr[min(len,14)-1]
    let cup_body = [0x41, 0xb8, 0x0e, 0, 0, 0, 0x4c, 0x39, 0xc1, 0x4c, 0x0f, 0x42, 0xc1, 0x4a, 0x8b, 0x4c, 0xc2, 0xf8];
    // 시즌 선택: r14=len r10=ptr → rbx = ptr[min(len-1,7)] (r15 = scratch)
    let season_body = [0x4d, 0x8d, 0x7e, 0xff, 0x49, 0x83, 0xff, 0x07, 0x76, 0x06, 0x41, 0xbf, 0x07, 0, 0, 0, 0x4b, 0x8b, 0x1c, 0xfa];
    // 수상 기록 패널 리그: rax=len rcx=ptr → <출력> = ptr[min(len-1,7)] (rax = scratch)
    let li = &l.panel_league_bytes[7..];
    let panel_league_body = [0x48, 0xff, 0xc8, 0x48, 0x83, 0xf8, 0x07, 0x76, 0x05, 0xb8, 0x07, 0, 0, 0, li[0], 0x8b, li[2] & 0x3f, 0xc1];
    // 수상 기록 패널 국제대회: rax=len rcx=ptr → <출력> = ptr[min(len,14)-1] (원래 명령 그대로 재사용)
    let ci = &l.panel_cup_bytes[7..];
    let panel_cup_body = [0x48, 0x83, 0xf8, 0x0e, 0x76, 0x05, 0xb8, 0x0e, 0, 0, 0, ci[0], ci[1], ci[2], ci[3], ci[4]];
    // 순위 화면: 원래 len 로드 + `cmp reg,8; jbe +6; mov reg32,8` → 8칸 넘는 대진도 화면을 만든다(모드가 덮어 그림)
    let c = l.rank_clamp;
    let mut rank_body = l.rank_len_bytes.to_vec();
    rank_body.extend_from_slice(&[c[0], c[1], c[2], c[3], 0x76, 0x06, c[4], c[5], c[6], c[7], c[8], c[9]]);
    for (site, insn_len, body) in [
        (l.league_last, 5, &league_body[..]), (l.cup_last, 5, &cup_body[..]), (l.season_last, 5, &season_body[..]),
        (l.panel_league, 5, &panel_league_body[..]), (l.panel_cup, 5, &panel_cup_body[..]),
        (l.rank_len, 7, &rank_body[..]),
    ] {
        let patch = cave(&mut code, site, insn_len, body).ok_or_else(error)?;
        planned.push((site, patch));
    }
    for (target, calls) in [(l.rank_core, l.rank_core_calls), (l.rank_view, l.rank_view_calls)] {
        while code.len() % 16 != 0 { code.push(0xcc); }
        let start = page + code.len();
        code.extend(rank_thunk(base + target));
        for &site in calls {
            let rel = rel32(base + site + 5, start).ok_or_else(error)?;
            planned.push((site, vec![0xe8, rel[0], rel[1], rel[2], rel[3]]));
        }
    }
    if selection_hook {
        while code.len() % 16 != 0 { code.push(0xcc); }
        let start = page + code.len();
        code.extend(selection_thunk(base + l.rank_create));
        let rel = rel32(base + l.rank_create_call + 5, start).ok_or_else(error)?;
        planned.push((l.rank_create_call, vec![0xe8, rel[0], rel[1], rel[2], rel[3]]));
    }
    let mut old = 0;
    let executable = code.len() <= 4096 && unsafe {
        ptr::copy_nonoverlapping(code.as_ptr(), page as *mut u8, code.len());
        let ok = VirtualProtect(page, 4096, 0x20, &mut old) != 0;
        FlushInstructionCache(GetCurrentProcess(), page, code.len());
        ok
    };
    if !executable {
        unsafe { VirtualFree(page, 0, 0x8000); }
        return Err(error());
    }
    // ③ 지점 덮어쓰기(실패하면 덮은 것을 되돌린다)
    for (site, patch) in planned {
        let address = base + site;
        let mut original = vec![0u8; patch.len()];
        let mut got = 0;
        let ok = unsafe { ReadProcessMemory(GetCurrentProcess(), address, original.as_mut_ptr().cast(), patch.len(), &mut got) } != 0;
        if !ok || got != patch.len() || !write_code(address, &patch) {
            for (done, bytes) in sites.iter().rev() { write_code(*done, bytes); }
            unsafe { VirtualFree(page, 0, 0x8000); }
            return Err(error());
        }
        sites.push((address, original));
    }
    *guard = Some(FinalPatch { page, sites });
    Ok(())
}

pub fn unload_final_patches() {
    let mut guard = FINAL_PATCH.lock().unwrap_or_else(|error| error.into_inner());
    if let Some(patch) = guard.as_ref() {
        if patch.sites.iter().rev().all(|(site, bytes)| write_code(*site, bytes)) {
            unsafe { VirtualFree(patch.page, 0, 0x8000); }
            *guard = None;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    /// 게임 MatchInfo 흉내: state u32 @0 · winner @8 · loser @0x10
    fn fake(state: u32, winner: usize, loser: usize) -> Box<[u64; 4]> {
        Box::new([u64::from(state), winner as u64, loser as u64, 0])
    }

    #[test]
    fn hook_ranks_from_live_results_and_waits_for_unfinished_matches() {
        // 6팀 싱글: 8강 2경기(순서 1) → 준결승 2경기(순서 2) → 결승(순서 3), playoffs 에는 결승이 맨 끝
        reset_rankings();
        let mut table = BTreeMap::new();
        table.insert(77, Ranking { orders: vec![1, 1, 2, 2, 3], entrants: 6, regular: vec![101, 102, 103, 104, 105, 106] });
        publish_rankings(table);
        let mut matches = vec![fake(2, 103, 106), fake(2, 104, 105), fake(2, 101, 104), fake(2, 102, 103), fake(0, 0, 0)];
        let ptrs = |m: &Vec<Box<[u64; 4]>>| m.iter().map(|b| b.as_ptr() as usize).collect::<Vec<_>>();
        // 결승 전: 참가 팀 순위는 아직 안 정해짐, 7위 이하는 원래 함수
        assert_eq!(ranked_team(77, 5, 1, &ptrs(&matches)), Some(None));
        assert_eq!(ranked_team(77, 5, 7, &ptrs(&matches)), None);
        // 경기 수가 다르면(다른 시즌·원래 대진) 원래 함수
        assert_eq!(ranked_team(77, 8, 1, &ptrs(&matches)), None);
        // 모르는 시즌은 원래 함수
        assert_eq!(ranked_team(78, 5, 1, &ptrs(&matches)), None);
        // 결승 끝(2번 시드 우승) — 그 즉시 계산된다
        matches[4] = fake(2, 102, 101);
        let ranks: Vec<_> = (1..=6).map(|r| ranked_team(77, 5, r, &ptrs(&matches)).unwrap().unwrap()).collect();
        assert_eq!(ranks, [102, 101, 103, 104, 105, 106]);
        reset_rankings();
    }
}